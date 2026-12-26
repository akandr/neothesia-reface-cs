use midi_file::midly::{MidiMessage, num::u4};

use crate::{
    output_manager::OutputConnection,
    song::{PlayerConfig, Song},
};
use neothesia_core::piano_layout;
use std::{
    collections::{HashMap, HashSet},
    time::{Duration, Instant},
};

pub struct MidiPlayer {
    playback: midi_file::PlaybackState,
    output: OutputConnection,
    song: Song,
    play_along: PlayAlong,
    separate_channels: bool,
}

impl MidiPlayer {
    pub fn new(
        output: OutputConnection,
        song: Song,
        user_keyboard_range: piano_layout::KeyboardRange,
        separate_channels: bool,
    ) -> Self {
        Self::new_with_lead_in(
            output,
            song,
            user_keyboard_range,
            separate_channels,
            Duration::from_secs(3),
        )
    }

    pub fn new_with_lead_in(
        output: OutputConnection,
        song: Song,
        user_keyboard_range: piano_layout::KeyboardRange,
        separate_channels: bool,
        lead_in: Duration,
    ) -> Self {
        let mut player = Self {
            playback: midi_file::PlaybackState::new(lead_in, song.file.tracks.clone()),
            output,
            play_along: PlayAlong::new(user_keyboard_range),
            song,
            separate_channels,
        };
        // Let's reset programs,
        // for timestamp 0 most likely all programs will be 0, so this should clean any leftovers
        // from previous songs
        player.send_midi_programs_for_timestamp(&player.playback.time());
        player.update(Duration::ZERO);

        player
    }

    pub fn song(&self) -> &Song {
        &self.song
    }

    /// When playing: returns midi events
    ///
    /// When paused: returns None
    pub fn update(&mut self, delta: Duration) -> Vec<&midi_file::MidiEvent> {
        self.play_along.update();

        let events = self.playback.update(delta);

        events.iter().for_each(|event| {
            let config = &self.song.config.tracks[event.track_id];

            let channel = if self.separate_channels {
                event.track_color_id as u8
            } else {
                event.channel
            };
            match config.player {
                PlayerConfig::Auto => {
                    self.output // TODO: Send to multiple outputs
                        .midi_event(u4::new(channel), event.message);
                }
                PlayerConfig::Human => {
                    self.play_along
                        .midi_event(MidiEventSource::File, &event.message);

                    // In Human mode note events from the file are targets for the player,
                    // not notes to be played by the synthesizer. Keep forwarding controller
                    // and other non-note events so the track still sounds as intended.
                    if should_forward_human_event(&event.message) {
                        self.output.midi_event(u4::new(channel), event.message);
                    }
                }
                PlayerConfig::Mute => {}
            }
        });

        events
    }

    fn clear(&mut self) {
        self.output.stop_all();
    }
}

impl Drop for MidiPlayer {
    fn drop(&mut self) {
        self.clear();
    }
}

impl MidiPlayer {
    pub fn pause_resume(&mut self) {
        if self.playback.is_paused() {
            self.resume();
        } else {
            self.pause();
        }
    }

    pub fn pause(&mut self) {
        self.clear();
        self.playback.pause();
    }

    pub fn resume(&mut self) {
        self.playback.resume();
        self.play_along.clear();
    }

    fn send_midi_programs_for_timestamp(&self, time: &Duration) {
        for (&channel, &p) in self.song.file.program_track.program_for_timestamp(time) {
            self.output.midi_event(
                u4::new(channel),
                midi_file::midly::MidiMessage::ProgramChange {
                    program: midi_file::midly::num::u7::new(p),
                },
            );
        }
    }

    pub fn set_time(&mut self, time: Duration) {
        self.playback.set_time(time);
        // Notes from the previous position would block the song forever
        self.play_along.clear();

        // Discard all of the events till that point
        let events = self.playback.update(Duration::ZERO);
        std::mem::drop(events);

        self.clear();
        self.send_midi_programs_for_timestamp(&time);
    }

    pub fn rewind(&mut self, delta: i64) {
        let mut time = self.playback.time();

        if delta < 0 {
            let delta = Duration::from_millis((-delta) as u64);
            time = time.saturating_sub(delta);
        } else {
            let delta = Duration::from_millis(delta as u64);
            time = time.saturating_add(delta);
        }

        self.set_time(time);
    }

    pub fn percentage_to_time(&self, p: f32) -> Duration {
        Duration::from_secs_f32((p * self.playback.length().as_secs_f32()).max(0.0))
    }

    pub fn time_to_percentage(&self, time: &Duration) -> f32 {
        time.as_secs_f32() / self.playback.length().as_secs_f32()
    }

    pub fn set_percentage_time(&mut self, p: f32) {
        self.set_time(self.percentage_to_time(p));
    }

    pub fn leed_in(&self) -> &Duration {
        self.playback.leed_in()
    }

    pub fn length(&self) -> Duration {
        self.playback.length()
    }

    pub fn percentage(&self) -> f32 {
        self.playback.percentage()
    }

    pub fn is_finished(&self) -> bool {
        self.playback.is_finished()
    }

    pub fn time(&self) -> Duration {
        self.playback.time()
    }

    pub fn time_without_lead_in(&self) -> f32 {
        self.playback.time().as_secs_f32() - self.playback.leed_in().as_secs_f32()
    }

    pub fn is_paused(&self) -> bool {
        self.playback.is_paused()
    }
}

impl MidiPlayer {
    pub fn play_along(&self) -> &PlayAlong {
        &self.play_along
    }

    pub fn play_along_mut(&mut self) -> &mut PlayAlong {
        &mut self.play_along
    }

    pub fn user_midi_event(&mut self, channel: u8, message: &MidiMessage) {
        self.output.midi_event(u4::new(channel), *message);
        self.play_along.midi_event(MidiEventSource::User, message);
    }
}

pub enum MidiEventSource {
    File,
    User,
}

fn should_forward_human_event(message: &MidiMessage) -> bool {
    !matches!(
        message,
        MidiMessage::NoteOn { .. } | MidiMessage::NoteOff { .. }
    )
}

type NoteId = u8;

/// What the player just did, in Human tracks
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Feedback {
    Hit(NoteId),
    Miss(NoteId),
}

#[derive(Debug, Default)]
struct PlayerStats {
    /// User notes that expired, or were simply wrong
    wrong_notes: usize,
    /// List of deltas of notes played early
    played_early: Vec<Duration>,
    /// List of deltas of notes played late
    played_late: Vec<Duration>,
}

impl PlayerStats {
    #[allow(unused)]
    fn timing_acurracy(&self) -> f64 {
        let all = self.played_early.len() + self.played_late.len();
        let early_count = self.count_too_early();
        let late_count = self.count_too_late();
        (early_count + late_count) as f64 / all as f64
    }

    fn count_too_early(&self) -> usize {
        // 500 is the same as expire time, so this does not make much sense, but we can chooses
        // better threshold later down the line
        Self::count_with_threshold(&self.played_early, Duration::from_millis(500))
    }

    fn count_too_late(&self) -> usize {
        // 160 to forgive touching the bottom
        Self::count_with_threshold(&self.played_late, Duration::from_millis(160))
    }

    fn count_with_threshold(events: &[Duration], threshold: Duration) -> usize {
        events
            .iter()
            .filter(|delta| **delta > threshold)
            .fold(0, |n, _| n + 1)
    }
}

#[derive(Debug)]
struct NotePress {
    timestamp: Instant,
}

#[derive(Debug)]
pub struct PlayAlong {
    user_keyboard_range: piano_layout::KeyboardRange,

    /// Notes required to proggres further in the song
    required_notes: HashMap<NoteId, NotePress>,
    /// List of user key press events that happened in last 500ms,
    /// used for play along leeway logic
    user_pressed_recently: HashMap<NoteId, NotePress>,
    /// File notes that had NoteOn event, but no NoteOff yet
    in_proggres_file_notes: HashSet<NoteId>,

    stats: PlayerStats,
    feedback: Vec<Feedback>,
    last_file_note: Option<NoteId>,
}

impl PlayAlong {
    fn new(user_keyboard_range: piano_layout::KeyboardRange) -> Self {
        Self {
            user_keyboard_range,
            required_notes: Default::default(),
            user_pressed_recently: Default::default(),
            in_proggres_file_notes: Default::default(),
            stats: PlayerStats::default(),
            feedback: Vec::new(),
            last_file_note: None,
        }
    }

    fn update(&mut self) {
        // Instead of calling .elapsed() per item let's fetch `now` once, and subtract it ourselves
        let now = Instant::now();
        let threshold = Duration::from_millis(500);

        // Notes pressed too long ago did not match anything in the song
        let expired = self
            .user_pressed_recently
            .extract_if(|_, item| now.duration_since(item.timestamp) > threshold);

        for (note_id, _) in expired {
            self.stats.wrong_notes += 1;
            // Tapping the right key too early, or once too many, is not worth a scolding,
            // and neither is trying the keys out before the first note.
            if self.last_file_note.is_some_and(|last| last != note_id) {
                self.feedback.push(Feedback::Miss(note_id));
            }
        }
    }

    pub fn take_feedback(&mut self) -> Vec<Feedback> {
        std::mem::take(&mut self.feedback)
    }

    fn user_press_key(&mut self, note_id: u8, active: bool) {
        let timestamp = Instant::now();

        if active {
            // Check if note has already been played by a file
            if let Some(required_press) = self.required_notes.remove(&note_id) {
                self.stats
                    .played_late
                    .push(timestamp.duration_since(required_press.timestamp));
                self.feedback.push(Feedback::Hit(note_id));
            } else if !self.required_notes.is_empty() {
                // The song is waiting for a different key
                self.stats.wrong_notes += 1;
                self.feedback.push(Feedback::Miss(note_id));
            } else {
                // This note was not played by file yet, place it in recents
                let got_replaced = self
                    .user_pressed_recently
                    .insert(note_id, NotePress { timestamp })
                    .is_some();

                if got_replaced {
                    self.stats.wrong_notes += 1;
                }
            }
        }
    }

    fn file_press_key(&mut self, note_id: u8, active: bool) {
        let timestamp = Instant::now();
        if active {
            self.last_file_note = Some(note_id);

            // Check if note got pressed earlier 500ms (user_pressed_recently)
            if let Some(press) = self.user_pressed_recently.remove(&note_id) {
                self.stats
                    .played_early
                    .push(timestamp.duration_since(press.timestamp));
                self.feedback.push(Feedback::Hit(note_id));
            } else {
                // Player never pressed that note, let it reach required_notes

                // Ignore overlapping notes
                if self.in_proggres_file_notes.contains(&note_id) {
                    return;
                }

                self.required_notes.insert(note_id, NotePress { timestamp });
            }

            self.in_proggres_file_notes.insert(note_id);
        } else {
            self.in_proggres_file_notes.remove(&note_id);
        }
    }

    fn press_key(&mut self, src: MidiEventSource, note_id: u8, active: bool) {
        if !self.user_keyboard_range.contains(note_id) {
            return;
        }

        match src {
            MidiEventSource::User => self.user_press_key(note_id, active),
            MidiEventSource::File => self.file_press_key(note_id, active),
        }
    }

    pub fn midi_event(&mut self, source: MidiEventSource, message: &MidiMessage) {
        match message {
            MidiMessage::NoteOn { key, .. } => self.press_key(source, key.as_int(), true),
            MidiMessage::NoteOff { key, .. } => self.press_key(source, key.as_int(), false),
            _ => {}
        }
    }

    pub fn clear(&mut self) {
        self.required_notes.clear();
        self.user_pressed_recently.clear();
        self.in_proggres_file_notes.clear();
    }

    pub fn required_keys(&self) -> impl Iterator<Item = u8> {
        self.required_notes.keys().copied()
    }

    pub fn are_required_keys_pressed(&self) -> bool {
        self.required_notes.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play_along() -> PlayAlong {
        PlayAlong::new(piano_layout::KeyboardRange::new(48..=84))
    }

    /// Pretend that the pressed keys were pressed a second ago
    fn expire(play: &mut PlayAlong) {
        for press in play.user_pressed_recently.values_mut() {
            press.timestamp -= Duration::from_secs(1);
        }
        play.update();
    }

    #[test]
    fn hits_early_and_late() {
        let mut play = play_along();
        play.press_key(MidiEventSource::User, 60, true);
        play.press_key(MidiEventSource::File, 60, true);
        play.press_key(MidiEventSource::File, 60, false);
        play.press_key(MidiEventSource::File, 62, true);
        play.press_key(MidiEventSource::User, 62, true);
        assert_eq!(play.take_feedback(), [Feedback::Hit(60), Feedback::Hit(62)]);
    }

    #[test]
    fn wrong_key_is_a_miss_right_away_when_song_waits() {
        let mut play = play_along();
        play.press_key(MidiEventSource::File, 60, true);
        play.press_key(MidiEventSource::User, 61, true);
        assert_eq!(play.take_feedback(), [Feedback::Miss(61)]);
        assert!(!play.are_required_keys_pressed());
    }

    #[test]
    fn only_wrong_keys_are_misses_after_they_expire() {
        let mut play = play_along();
        play.press_key(MidiEventSource::File, 60, true);
        play.press_key(MidiEventSource::User, 60, true);
        play.take_feedback();

        play.press_key(MidiEventSource::User, 60, true);
        expire(&mut play);
        assert_eq!(play.take_feedback(), []);

        play.press_key(MidiEventSource::User, 67, true);
        expire(&mut play);
        assert_eq!(play.take_feedback(), [Feedback::Miss(67)]);
    }

    #[test]
    fn trying_keys_out_before_the_song_is_not_a_miss() {
        let mut play = play_along();
        play.press_key(MidiEventSource::User, 67, true);
        expire(&mut play);
        assert_eq!(play.take_feedback(), []);
    }
}
