use midi_file::midly::{self, MidiMessage, live::LiveEvent};
use winit::event_loop::EventLoopProxy;

use crate::NeothesiaEvent;

pub struct InputManager {
    input: midi_io::MidiInputManager,
    tx: EventLoopProxy<NeothesiaEvent>,
    current_connection: Option<(midi_io::MidiInputPort, midi_io::MidiInputConnection)>,
    /// Port that got unplugged while in use
    lost_port: Option<midi_io::MidiInputPort>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputChange {
    Lost,
    Restored,
}

impl InputManager {
    pub fn new(tx: EventLoopProxy<NeothesiaEvent>) -> Self {
        let input = midi_io::MidiInputManager::new().unwrap();
        Self {
            input,
            tx,
            current_connection: None,
            lost_port: None,
        }
    }

    /// Notices when the keyboard gets unplugged, and connects to it again once it is back.
    /// Lists all of the ports, so there is no need to call it on every frame.
    pub fn refresh_connection(&mut self) -> Option<InputChange> {
        if let Some((port, _)) = self.current_connection.as_ref() {
            if self.inputs().contains(port) {
                return None;
            }
            self.lost_port = self.current_connection.take().map(|(port, _)| port);
            return Some(InputChange::Lost);
        }

        let port = self.lost_port.clone()?;
        if !self.inputs().contains(&port) {
            return None;
        }
        self.connect_input(port);
        self.current_connection
            .is_some()
            .then_some(InputChange::Restored)
    }

    pub fn connected_port(&self) -> Option<&midi_io::MidiInputPort> {
        self.current_connection.as_ref().map(|(port, _)| port)
    }

    /// The keyboard has its own voice, so there is no need to double what is played on it
    pub fn plays_by_itself(&self) -> bool {
        self.connected_port()
            .is_some_and(crate::reface_cs::is_reface_cs)
    }

    pub fn inputs(&self) -> Vec<midi_io::MidiInputPort> {
        self.input.inputs()
    }

    pub fn connect_input(&mut self, port: midi_io::MidiInputPort) {
        let tx = self.tx.clone();

        if let Some((current, _)) = self.current_connection.as_ref()
            && current == &port
        {
            return;
        }

        // Close the connection first, as Windows does not like it when we hold 2 connections
        self.current_connection = None;
        self.lost_port = None;

        self.current_connection = midi_io::MidiInputManager::connect_input(port, move |message| {
            let Ok(event) = LiveEvent::parse(message) else {
                log::warn!("Ignoring malformed MIDI message: {message:02x?}");
                return;
            };

            if let LiveEvent::Midi { channel, message } = event {
                match message {
                    // Some keyboards send NoteOn event with vel 0 instead of NoteOff
                    midly::MidiMessage::NoteOn { key, vel } if vel == 0 => {
                        tx.send_event(NeothesiaEvent::MidiInput {
                            channel: channel.as_int(),
                            message: MidiMessage::NoteOff { key, vel },
                        })
                        .ok();
                    }
                    message => {
                        tx.send_event(NeothesiaEvent::MidiInput {
                            channel: channel.as_int(),
                            message,
                        })
                        .ok();
                    }
                }
            }
        });
    }
}
