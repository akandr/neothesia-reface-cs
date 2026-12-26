//! Repeat after the crew: they play a short melody, and wait for the same one.
//! Every success makes it longer, every slip means hearing it once more.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use midi_file::midly::{MidiMessage, num::u4};
use neothesia_core::render::{Backdrop, HeldKey, QuadRenderer, TextRenderer};
use winit::{
    event::WindowEvent,
    keyboard::{Key, NamedKey},
};

use crate::{
    NeothesiaEvent,
    context::Context,
    icons,
    input_manager::InputChange,
    locals,
    reface_cs::RefaceCs,
    scene::{
        MouseToMidiEventState, NuonRenderer, Scene,
        playing_scene::{
            Keyboard,
            midi_player::Feedback,
            party::{KeyInfo, Party, SongPosition},
            sounds::SongSounds,
            toast_manager::ToastManager,
        },
    },
    song::Song,
    utils::{keep_awake::KeepAwake, window::WinitEvent},
};

/// A music box, suits short melodies
const SOUND: &str = "sm-69865";
const IDLE_BEFORE_REPLAY: Duration = Duration::from_secs(8);
/// Nobody is playing, so stop bothering them
const MAX_REPLAYS: u32 = 2;
/// Show which keys to press after that many failed attempts
const ATTEMPTS_BEFORE_HELP: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase {
    /// Before the melody starts, or starts again
    Pause,
    Show,
    Listen,
    /// The melody was repeated
    Success,
}

/// The rules, without any drawing
struct Game {
    random: u32,
    first_key: u8,
    round: u32,
    melody: Vec<u8>,
    phase: Phase,
    time: Duration,
    /// How many notes were already repeated
    repeated: usize,
    failed: u32,
    replays: u32,
    /// Key that sounds now
    sounding: Option<u8>,
}

/// White keys above the first one
const SCALE: [u8; 8] = [0, 2, 4, 5, 7, 9, 11, 12];

impl Game {
    fn new(first_key: u8, seed: u32) -> Self {
        let mut game = Self {
            random: seed | 1,
            first_key,
            round: 0,
            melody: Vec::new(),
            phase: Phase::Pause,
            time: Duration::ZERO,
            repeated: 0,
            failed: 0,
            replays: 0,
            sounding: None,
        };
        game.next_round();
        game
    }

    fn random(&mut self, below: u32) -> u32 {
        // xorshift
        self.random ^= self.random << 13;
        self.random ^= self.random >> 17;
        self.random ^= self.random << 5;
        (self.random >> 8) % below
    }

    fn next_round(&mut self) {
        self.round += 1;
        let len = 2 + (self.round as usize - 1) / 2;
        // Three neighbouring keys at first, whole octave later
        let keys = match self.round {
            1..=3 => 3,
            4..=8 => 5,
            _ => SCALE.len(),
        } as i32;

        let mut at = self.random(keys as u32) as i32;
        let mut melody = vec![at];
        while melody.len() < len {
            // Mostly small steps, as they are easier to hear
            let step = [-2, -1, -1, 0, 1, 1, 2][self.random(7) as usize];
            let next = at + step;
            let is_boring = step == 0 && melody.len() >= 2 && melody[melody.len() - 2] == at;
            if (0..keys).contains(&next) && !is_boring {
                at = next;
                melody.push(at);
            }
        }
        // A single note repeated is not a melody
        if melody.iter().all(|note| *note == melody[0]) {
            melody[len - 1] = if melody[0] == 0 { 1 } else { melody[0] - 1 };
        }

        self.melody = melody
            .into_iter()
            .map(|id| self.first_key + SCALE[id as usize])
            .collect();
        self.failed = 0;
        self.replays = 0;
        self.start(Phase::Pause);
    }

    fn start(&mut self, phase: Phase) {
        self.phase = phase;
        self.time = Duration::ZERO;
        self.repeated = 0;
    }

    fn note_time(&self) -> Duration {
        Duration::from_millis(if self.round <= 3 { 650 } else { 500 })
    }

    fn needs_help(&self) -> bool {
        self.failed >= ATTEMPTS_BEFORE_HELP
    }

    fn awaited(&self) -> Option<u8> {
        (self.phase == Phase::Listen)
            .then(|| self.melody.get(self.repeated).copied())
            .flatten()
    }

    /// Returns keys that were pressed and released by the crew
    fn update(&mut self, delta: Duration) -> Vec<(u8, bool)> {
        self.time += delta;

        let mut sounding = None;
        match self.phase {
            Phase::Pause => {
                if self.time > Duration::from_millis(900) {
                    self.start(Phase::Show);
                }
            }
            Phase::Show => {
                let note = self.note_time();
                let id = (self.time.as_secs_f32() / note.as_secs_f32()) as usize;
                if id >= self.melody.len() {
                    self.start(Phase::Listen);
                } else if self.time - note * (id as u32) < note.mul_f32(0.8) {
                    sounding = Some(self.melody[id]);
                }
            }
            Phase::Listen => {
                if self.time > IDLE_BEFORE_REPLAY && self.replays < MAX_REPLAYS {
                    self.replays += 1;
                    self.start(Phase::Pause);
                }
            }
            Phase::Success => {
                if self.time > Duration::from_millis(1400) {
                    self.next_round();
                }
            }
        }

        let mut events = Vec::new();
        if sounding != self.sounding {
            events.extend(self.sounding.map(|key| (key, false)));
            events.extend(sounding.map(|key| (key, true)));
            self.sounding = sounding;
        }
        events
    }

    fn press(&mut self, key: u8) -> Option<Feedback> {
        let awaited = self.awaited()?;
        self.time = Duration::ZERO;
        self.replays = 0;

        // Octave switch of a mini keyboard is easy to move, and the melody is still right
        if key % 12 == awaited % 12 {
            self.repeated += 1;
            if self.repeated == self.melody.len() {
                self.start(Phase::Success);
            }
            Some(Feedback::Hit(awaited))
        } else {
            self.failed += 1;
            self.start(Phase::Pause);
            Some(Feedback::Miss(key))
        }
    }
}

pub struct EchoScene {
    keyboard: Keyboard,
    text_renderer: TextRenderer,
    quad_renderer: QuadRenderer,
    nuon_renderer: NuonRenderer,
    nuon: nuon::Ui,
    mouse_to_midi_state: MouseToMidiEventState,
    toast_manager: ToastManager,

    party: Party,
    game: Game,
    feedback: Vec<Feedback>,
    /// Longest melody so far, and if it is a new record
    best: u32,
    is_record: bool,

    reface: Option<RefaceCs>,
    song: Option<Song>,

    since_input_check: Duration,
    since_last_note: Duration,
    keep_awake: Option<KeepAwake>,
}

impl EchoScene {
    pub fn new(ctx: &mut Context, song: Option<Song>) -> Self {
        let keyboard = Keyboard::new(ctx, Default::default());

        // Middle C, or the first one if the keyboard does not have it
        let range = keyboard.range();
        let octave = SCALE[SCALE.len() - 1];
        let first_key = if range.contains(60) && range.contains(60 + octave) {
            60
        } else {
            range.start().next_multiple_of(12)
        };

        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(1, |time| time.subsec_nanos());

        Self {
            keyboard,
            text_renderer: ctx.text_renderer_factory.new_renderer(),
            quad_renderer: ctx.quad_renderer_factory.new_renderer(),
            nuon_renderer: NuonRenderer::new(ctx),
            nuon: nuon::Ui::new(),
            mouse_to_midi_state: MouseToMidiEventState::default(),
            toast_manager: ToastManager::default(),

            party: Party::new(ctx, true, Backdrop::Winter),
            game: Game::new(first_key, seed),
            feedback: Vec::new(),
            best: ctx.config.echo_record(),
            is_record: false,

            reface: SongSounds::reface(ctx, SOUND),
            song,

            since_input_check: Duration::ZERO,
            since_last_note: Duration::ZERO,
            keep_awake: None,
        }
    }

    fn play(&mut self, ctx: &Context, key: u8, is_on: bool) {
        // The crew plays on the same synthesizer, so that both melodies sound the same
        if let Some(reface) = &mut self.reface {
            reface.note(key, is_on);
        } else {
            let key = key.into();
            let message = if is_on {
                MidiMessage::NoteOn {
                    key,
                    vel: 90.into(),
                }
            } else {
                MidiMessage::NoteOff { key, vel: 0.into() }
            };
            ctx.output_manager
                .connection()
                .midi_event(u4::new(0), message);
        }

        let color = &ctx.config.color_schema()[1 % ctx.config.color_schema().len()];
        self.keyboard
            .set_pressed_by_file(key, is_on.then_some(color));
    }

    fn update_input_connection(&mut self, ctx: &mut Context, delta: Duration) {
        self.since_input_check += delta;
        if self.since_input_check < Duration::from_secs(1) {
            return;
        }
        self.since_input_check = Duration::ZERO;

        match ctx.input_manager.refresh_connection() {
            Some(InputChange::Lost) => {
                self.keyboard.release_user_notes();
                self.toast_manager.hint(locals::playing::input_lost());
            }
            Some(InputChange::Restored) => {
                let old = self.reface.take();
                self.reface = SongSounds::reface(ctx, SOUND);
                if let Some(reface) = &mut self.reface {
                    reface.continue_from(old.as_ref());
                }
                self.toast_manager.hint(locals::playing::input_restored());
            }
            None => {}
        }
    }

    fn update_keep_awake(&mut self, delta: Duration) {
        self.since_last_note += delta;
        if self.since_last_note > Duration::from_secs(3 * 60) {
            self.keep_awake = None;
        } else if self.keep_awake.is_none() {
            self.keep_awake = Some(KeepAwake::new());
        }
    }

    fn update_party(&mut self, ctx: &Context, delta: Duration) {
        let layout = self.keyboard.layout();
        let key_info = |note: u8| {
            let key = layout
                .keys
                .get(note.checked_sub(layout.range.start())? as usize)?;
            Some(KeyInfo {
                x: key.x() + key.width() / 2.0,
                color: [0.36, 0.74, 1.0],
            })
        };
        self.party
            .feedback(std::mem::take(&mut self.feedback), key_info);

        let help = self.game.awaited().filter(|_| self.game.needs_help());
        let held: Vec<_> = help
            .and_then(key_info)
            .map(|key| HeldKey {
                x: key.x,
                is_awaited: true,
            })
            .into_iter()
            .collect();

        self.party.update(
            ctx,
            delta,
            self.keyboard.pos().y,
            layout.width / layout.range.white_count() as f32,
            &held,
            false,
            SongPosition {
                bar: 0.0,
                bar_time: 1.0,
            },
            &mut self.nuon,
        );
    }

    fn ui(&mut self, ctx: &Context) {
        let ui = &mut self.nuon;
        let win_w = ctx.window_state.logical_size.width;

        if nuon::button()
            .icon(icons::left_arrow_icon())
            .pos(10.0, 10.0)
            .size(50.0, 50.0)
            .border_radius([10.0; 4])
            .color([24, 14, 62, 200])
            .hover_color([87, 87, 87])
            .preseed_color([97, 97, 97])
            .build(ui)
        {
            ctx.proxy
                .send_event(NeothesiaEvent::MainMenu(self.song.clone()))
                .ok();
        }

        let mut line = |y: f32, size: f32, color: [u8; 3], text: String| {
            for (offset, color) in [(2.0, [10, 6, 30]), (0.0, color)] {
                nuon::label()
                    .text(text.clone())
                    .font_size(size)
                    .pos(offset, y + offset)
                    .size(win_w, size * 1.3)
                    .color(color)
                    .bold(true)
                    .build(ui);
            }
        };

        line(
            18.0,
            24.0,
            [190, 220, 255],
            locals::echo::round(self.game.round),
        );
        if self.best > 0 {
            line(46.0, 16.0, [190, 220, 255], locals::echo::record(self.best));
        }

        let (color, text) = match self.game.phase {
            Phase::Pause | Phase::Show if self.game.failed > 0 || self.game.replays > 0 => {
                ([255, 205, 90], locals::echo::listen_again())
            }
            Phase::Pause | Phase::Show => ([255, 205, 90], locals::echo::listen()),
            Phase::Listen => ([120, 255, 160], locals::echo::your_turn()),
            Phase::Success if self.is_record => {
                ([255, 255, 255], locals::echo::new_record(self.best))
            }
            Phase::Success => ([255, 255, 255], locals::party::finished()),
        };
        line(140.0, 40.0, color, text);

        // One dot per note, so that it is clear how much is left
        let len = self.game.melody.len();
        let done = match self.game.phase {
            Phase::Success => len,
            _ => self.game.repeated,
        };
        let (size, gap) = (22.0, 12.0);
        let full_w = len as f32 * (size + gap) - gap;
        for i in 0..len {
            let is_shown = self.game.phase == Phase::Show
                && self.game.time >= self.game.note_time() * i as u32;
            let color: [u8; 3] = if i < done {
                [120, 255, 160]
            } else if is_shown {
                [255, 205, 90]
            } else {
                [90, 78, 140]
            };
            nuon::quad()
                .pos(
                    (win_w - full_w) / 2.0 + i as f32 * (size + gap),
                    140.0 + 62.0,
                )
                .size(size, size)
                .color(color)
                .border_radius([size / 2.0; 4])
                .build(ui);
        }
    }
}

impl Scene for EchoScene {
    #[profiling::function]
    fn update(&mut self, ctx: &mut Context, delta: Duration) {
        self.quad_renderer.clear();

        self.update_keep_awake(delta);
        self.update_input_connection(ctx, delta);
        if let Some(reface) = &mut self.reface {
            reface.update(delta);
        }
        for (key, is_on) in self.game.update(delta) {
            self.play(ctx, key, is_on);
        }

        self.keyboard
            .update(&mut self.quad_renderer, &mut self.text_renderer);
        self.update_party(ctx, delta);
        self.ui(ctx);
        self.toast_manager
            .update(&mut self.nuon, ctx.window_state.logical_size.width);

        super::render_nuon(&mut self.nuon, &mut self.nuon_renderer, ctx);
        self.quad_renderer.prepare();
        self.text_renderer.update(
            ctx.window_state.physical_size,
            ctx.window_state.scale_factor as f32,
        );
    }

    #[profiling::function]
    fn render<'pass>(&'pass mut self, rpass: &mut wgpu_jumpstart::RenderPass<'pass>) {
        self.party.render_background(rpass);
        self.quad_renderer.render(rpass);
        self.party.render_foreground(rpass);
        self.text_renderer.render(rpass);
        self.nuon_renderer.render(rpass);
    }

    fn window_event(&mut self, ctx: &mut Context, event: &WindowEvent) {
        if event.back_mouse_pressed() || event.key_released(Key::Named(NamedKey::Escape)) {
            ctx.proxy
                .send_event(NeothesiaEvent::MainMenu(self.song.clone()))
                .ok();
        }

        super::handle_pc_keyboard_to_midi_event(ctx, event);
        super::handle_mouse_to_midi_event(
            &mut self.keyboard,
            &mut self.mouse_to_midi_state,
            ctx,
            event,
        );

        if event.window_resized() || event.scale_factor_changed() {
            self.keyboard.resize(ctx);
        }

        super::handle_nuon_window_event(&mut self.nuon, event, ctx);
    }

    fn midi_event(&mut self, ctx: &mut Context, channel: u8, message: &MidiMessage) {
        self.since_last_note = Duration::ZERO;
        self.keyboard.user_midi_event(message);
        if !ctx.input_manager.plays_by_itself() {
            ctx.output_manager
                .connection()
                .midi_event(channel.into(), *message);
        }

        let MidiMessage::NoteOn { key, .. } = message else {
            return;
        };
        let Some(feedback) = self.game.press(key.as_int()) else {
            return;
        };
        self.feedback.push(feedback);

        if self.game.phase == Phase::Success {
            self.party.dash();
            let len = self.game.melody.len() as u32;
            self.is_record = len > self.best;
            if self.is_record {
                self.best = len;
                ctx.config.set_echo_record(len);
            }
        }
    }
}

impl Drop for EchoScene {
    fn drop(&mut self) {
        if let (Some(reface), Some(key)) = (&mut self.reface, self.game.sounding) {
            reface.note(key, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Duration = Duration::from_millis(8);

    fn wait_for(game: &mut Game, phase: Phase) -> Vec<(u8, bool)> {
        let mut events = Vec::new();
        for _ in 0..5000 {
            if game.phase == phase {
                return events;
            }
            events.extend(game.update(FRAME));
        }
        panic!("{phase:?} never came");
    }

    #[test]
    fn crew_plays_the_whole_melody_and_releases_it() {
        let mut game = Game::new(60, 7);
        for _ in 0..20 {
            let events = wait_for(&mut game, Phase::Listen);
            let on: Vec<_> = events.iter().filter(|e| e.1).map(|e| e.0).collect();
            assert_eq!(on, game.melody);
            assert_eq!(events.len(), on.len() * 2);
            for key in on {
                assert_eq!(game.press(key), Some(Feedback::Hit(key)));
            }
            assert_eq!(game.phase, Phase::Success);
            wait_for(&mut game, Phase::Pause);
        }
        assert_eq!(game.round, 21);
        assert_eq!(game.melody.len(), 12);
    }

    #[test]
    fn slip_replays_the_same_melody_and_help_comes() {
        let mut game = Game::new(60, 99);
        let melody = game.melody.clone();
        for _ in 0..ATTEMPTS_BEFORE_HELP {
            assert!(!game.needs_help());
            wait_for(&mut game, Phase::Listen);
            assert_eq!(game.press(melody[0]), Some(Feedback::Hit(melody[0])));
            assert_eq!(game.press(71), Some(Feedback::Miss(71)));
            // Too late, the crew is about to play again
            assert_eq!(game.press(melody[1]), None);
        }
        wait_for(&mut game, Phase::Listen);
        assert!(game.needs_help());
        assert_eq!((&game.melody, game.round), (&melody, 1));
        // Another octave is fine as well
        assert!(matches!(game.press(melody[0] - 12), Some(Feedback::Hit(_))));
    }

    #[test]
    fn melodies_are_never_a_single_repeated_note() {
        for seed in 0..2000 {
            let mut game = Game::new(60, seed);
            for _ in 0..6 {
                assert!(game.melody.iter().any(|note| *note != game.melody[0]));
                assert!(game.melody.iter().all(|note| (60..=72).contains(note)));
                game.next_round();
            }
        }
    }

    #[test]
    fn replays_stop_when_nobody_plays() {
        let mut game = Game::new(60, 5);
        let mut shown = 0;
        for _ in 0..(120_000 / 8) {
            let before = game.phase;
            game.update(FRAME);
            shown += u32::from(before != Phase::Show && game.phase == Phase::Show);
        }
        assert_eq!(shown, 1 + MAX_REPLAYS);
    }
}
