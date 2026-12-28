use midi_file::midly::{
    MidiMessage,
    num::{u4, u7},
};

use crate::{
    output_manager::OutputConnection,
    song::{PlayerConfig, Song},
};
use midi_file::MidiEvent;
use neothesia_core::piano_layout;
use std::{
    collections::{HashMap, HashSet},
    ops::Range,
    time::{Duration, Instant},
};

pub struct MidiPlayer {
    playback: midi_file::PlaybackState,
    output: OutputConnection,
    song: Song,
    play_along: PlayAlong,
    separate_channels: bool,
    band: Band,
    /// Notes that sound together with the one that the song waits for
    held_back: Vec<(u4, MidiMessage)>,
    /// Only notes that start in this part of the song are for the player
    play_range: Range<Duration>,
}

/// Accompaniment that grows when the player does well
struct Band {
    /// 0..=1
    volume: f32,
    level: u8,
    hits_in_row: u32,
    /// Channel 9 is used, so it is fine to tap the rhythm on it
    has_drums: bool,
    beat: Duration,
    waiting_for: Duration,
}

impl Band {
    const MAX_LEVEL: u8 = 2;
    const HITS_PER_LEVEL: u32 = 6;
    /// Taps while waiting, do not annoy anyone who went to have some tea
    const MAX_TAPS: u32 = 8;

    fn new(song: &Song) -> Self {
        let mut tracks = song.config.tracks.iter();
        let has_player = tracks.any(|t| t.player == PlayerConfig::Human);
        let has_drums = song
            .config
            .tracks
            .iter()
            .any(|t| t.band.is_some() && song.file.tracks[t.track_id].has_drums);
        let beat = match song.file.measures[..] {
            [first, second, ..] => (second - first) / 4,
            _ => Duration::from_millis(500),
        };
        Self {
            volume: 1.0,
            level: if has_player { 0 } else { Self::MAX_LEVEL },
            hits_in_row: 0,
            has_drums,
            beat: beat.max(Duration::from_millis(200)),
            waiting_for: Duration::ZERO,
        }
    }

    fn feedback(&mut self, feedback: &Feedback) {
        match feedback {
            Feedback::Hit(_) => {
                self.hits_in_row += 1;
                if self.hits_in_row.is_multiple_of(Self::HITS_PER_LEVEL) {
                    self.level = (self.level + 1).min(Self::MAX_LEVEL);
                }
            }
            Feedback::Miss(_) => {
                self.hits_in_row = 0;
                self.level = self.level.saturating_sub(1);
            }
        }
    }

    /// Returns `None` if this should not be heard now
    fn filter(&self, tier: u8, message: MidiMessage) -> Option<MidiMessage> {
        let MidiMessage::NoteOn { key, vel } = message else {
            return Some(message);
        };
        let vel = (vel.as_int() as f32 * self.volume).round() as u8;
        (tier <= self.level && vel > 0).then_some(MidiMessage::NoteOn {
            key,
            vel: vel.into(),
        })
    }

    /// Velocity of a tap that keeps the rhythm while the song waits
    fn wait(&mut self, delta: Duration) -> Option<u8> {
        let taps = |time: Duration| (time.as_secs_f32() / self.beat.as_secs_f32()) as u32;
        let before = taps(self.waiting_for);
        self.waiting_for += delta;
        let now = taps(self.waiting_for);
        let vel = (46.0 * self.volume) as u8;
        (self.has_drums && vel > 0 && now > before && now <= Self::MAX_TAPS).then_some(vel)
    }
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
            band: Band::new(&song),
            held_back: Vec::new(),
            play_range: Duration::ZERO..Duration::MAX,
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
        self.band.waiting_for = Duration::ZERO;
        self.release_held_back();

        let lead_in = *self.playback.leed_in();
        let time = match self.playback.is_paused() {
            true => self.playback.time(),
            false => self.playback.time() + delta,
        };
        let events = self.playback.update(delta);
        let mut messages = Vec::new();

        events.iter().for_each(|event| {
            let config = &self.song.config.tracks[event.track_id];

            let channel = if self.separate_channels {
                event.track_color_id as u8
            } else {
                event.channel
            };
            match config.player {
                PlayerConfig::Auto => {
                    let message = match config.band {
                        Some(tier) => self.band.filter(tier, event.message),
                        None => Some(event.message),
                    };
                    messages.extend(message.map(|message| (u4::new(channel), message)));
                }
                PlayerConfig::Human => {
                    let is_on = matches!(event.message, MidiMessage::NoteOn { .. });
                    if !is_on || self.play_range.contains(&event.timestamp) {
                        let wait_from = event.timestamp + lead_in + patience(&self.song, event);
                        self.play_along.file_midi_event(&event.message, wait_from);
                    }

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

        if !self.play_along.is_waiting(time) {
            for (channel, message) in messages {
                // TODO: Send to multiple outputs
                self.output.midi_event(channel, message);
            }
        } else {
            self.held_back = messages;
        }

        events
    }

    /// Call instead of `update` when the song waits for the player
    pub fn wait(&mut self, delta: Duration) {
        if self.playback.is_paused() {
            return;
        }
        if let Some(vel) = self.band.wait(delta) {
            const DRUMS: u4 = u4::new(9);
            const SHAKER: u7 = u7::new(70);
            for vel in [vel, 0] {
                let vel = u7::new(vel);
                let message = match vel.as_int() {
                    0 => MidiMessage::NoteOff { key: SHAKER, vel },
                    _ => MidiMessage::NoteOn { key: SHAKER, vel },
                };
                self.output.midi_event(DRUMS, message);
            }
        }
    }

    fn release_held_back(&mut self) {
        for (channel, message) in self.held_back.drain(..) {
            self.output.midi_event(channel, message);
        }
    }

    /// The player does not have to play anything that starts outside of this part of the song
    pub fn set_play_range(&mut self, range: Range<Duration>) {
        self.play_range = range;
    }

    pub fn play_range(&self) -> &Range<Duration> {
        &self.play_range
    }

    pub fn band_feedback(&mut self, feedback: &[Feedback]) {
        for feedback in feedback {
            self.band.feedback(feedback);
        }
    }

    /// 0..=1
    pub fn set_band_volume(&mut self, volume: f32) {
        self.band.volume = volume;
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
        self.held_back.clear();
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
        // The last note has to be played as well
        self.playback.is_finished() && self.play_along.are_required_keys_pressed()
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

    /// The song stands still until the player finds the key
    pub fn is_waiting(&self) -> bool {
        self.play_along.is_waiting(self.playback.time())
    }
}

/// How long the song goes on after a note is due. Playing with a band is never exact,
/// and stopping for every late note makes the tempo jump.
fn patience(song: &Song, event: &MidiEvent) -> Duration {
    const PATIENCE: Duration = Duration::from_millis(150);

    let MidiMessage::NoteOn { key, .. } = event.message else {
        return Duration::ZERO;
    };
    let mut notes = song.file.tracks[event.track_id].notes.iter();
    let note = notes.find(|n| n.start == event.timestamp && n.note == key.as_int());
    // A short note is still there to be seen when the song stops
    note.map_or(PATIENCE, |note| PATIENCE.min(note.duration / 2))
}

impl MidiPlayer {
    pub fn play_along(&self) -> &PlayAlong {
        &self.play_along
    }

    pub fn play_along_mut(&mut self) -> &mut PlayAlong {
        &mut self.play_along
    }

    /// `echo` is for keyboards that make no sound on their own
    pub fn user_midi_event(&mut self, channel: u8, message: &MidiMessage, echo: bool) {
        if echo {
            self.output.midi_event(u4::new(channel), *message);
        }
        self.play_along.midi_event(MidiEventSource::User, message);
    }
}

#[derive(Clone, Copy)]
pub enum MidiEventSource {
    /// With the time of the song at which it stops to wait for the note
    File(Duration),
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
struct RequiredNote {
    timestamp: Instant,
    /// Time of the song at which it stops to wait for this note
    wait_from: Duration,
}

#[derive(Debug)]
pub struct PlayAlong {
    user_keyboard_range: piano_layout::KeyboardRange,

    /// Notes required to proggres further in the song
    required_notes: HashMap<NoteId, RequiredNote>,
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

    fn file_press_key(&mut self, note_id: u8, active: bool, wait_from: Duration) {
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

                // The same key again does not buy more time
                self.required_notes.entry(note_id).or_insert(RequiredNote {
                    timestamp,
                    wait_from,
                });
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
            MidiEventSource::File(wait_from) => self.file_press_key(note_id, active, wait_from),
        }
    }

    pub fn midi_event(&mut self, source: MidiEventSource, message: &MidiMessage) {
        match message {
            MidiMessage::NoteOn { key, .. } => self.press_key(source, key.as_int(), true),
            MidiMessage::NoteOff { key, .. } => self.press_key(source, key.as_int(), false),
            _ => {}
        }
    }

    /// A note of the song for the player, `wait_from` is when the song stops to wait for it
    pub fn file_midi_event(&mut self, message: &MidiMessage, wait_from: Duration) {
        self.midi_event(MidiEventSource::File(wait_from), message);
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

    /// `time` is the time of the song
    pub fn is_waiting(&self, time: Duration) -> bool {
        let mut required = self.required_notes.values();
        required.any(|note| time >= note.wait_from)
    }

    /// The song waits for this note, but in another octave
    pub fn is_octave_off(&self, key: u8) -> bool {
        let mut required = self.required_notes.keys();
        !self.required_notes.contains_key(&key) && required.any(|r| r % 12 == key % 12)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play_along() -> PlayAlong {
        PlayAlong::new(piano_layout::KeyboardRange::new(48..=84))
    }

    fn band() -> Band {
        Band {
            volume: 0.5,
            level: 0,
            hits_in_row: 0,
            has_drums: true,
            beat: Duration::from_millis(500),
            waiting_for: Duration::ZERO,
        }
    }

    #[test]
    fn band_grows_with_hits_and_shrinks_with_misses() {
        let mut band = band();
        let on = MidiMessage::NoteOn {
            key: 60.into(),
            vel: 80.into(),
        };
        let off = MidiMessage::NoteOff {
            key: 60.into(),
            vel: 0.into(),
        };
        assert_eq!(band.filter(1, on), None);
        // Whatever sounds has to be possible to stop
        assert_eq!(band.filter(1, off), Some(off));

        for _ in 0..30 {
            band.feedback(&Feedback::Hit(60));
        }
        assert_eq!(band.level, 2);
        let quieter = MidiMessage::NoteOn {
            key: 60.into(),
            vel: 40.into(),
        };
        assert_eq!(band.filter(2, on), Some(quieter));

        band.feedback(&Feedback::Miss(61));
        assert_eq!(
            (band.filter(2, on), band.filter(1, on)),
            (None, Some(quieter))
        );

        band.volume = 0.0;
        assert_eq!(band.filter(0, on), None);
    }

    #[test]
    fn band_taps_for_a_while_when_waiting() {
        let mut band = band();
        let frame = Duration::from_millis(10);
        let taps = (0..2000).filter(|_| band.wait(frame).is_some()).count();
        assert_eq!(taps as u32, Band::MAX_TAPS);
        band.waiting_for = Duration::ZERO;
        assert!((0..49).all(|_| band.wait(frame).is_none()));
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
        play.press_key(MidiEventSource::File(Duration::ZERO), 60, true);
        play.press_key(MidiEventSource::File(Duration::ZERO), 60, false);
        play.press_key(MidiEventSource::File(Duration::ZERO), 62, true);
        play.press_key(MidiEventSource::User, 62, true);
        assert_eq!(play.take_feedback(), [Feedback::Hit(60), Feedback::Hit(62)]);
    }

    #[test]
    fn octave_is_off_only_for_the_awaited_note_played_elsewhere() {
        let mut play = play_along();
        assert!(!play.is_octave_off(48));

        // Both hands
        play.file_press_key(64, true, Duration::ZERO);
        play.file_press_key(48, true, Duration::ZERO);
        assert!(play.is_octave_off(60));
        assert!(play.is_octave_off(76));
        assert!(!play.is_octave_off(48));
        assert!(!play.is_octave_off(64));
        assert!(!play.is_octave_off(62));

        play.user_press_key(48, true);
        assert!(!play.is_octave_off(60));
    }

    #[test]
    fn song_goes_on_for_a_moment_after_a_note_is_due() {
        let ms = Duration::from_millis;
        let mut play = play_along();
        assert!(!play.is_waiting(ms(5000)));

        play.file_press_key(60, true, ms(1150));
        assert!(!play.is_waiting(ms(1100)));
        assert!(play.is_waiting(ms(1150)));

        // The same key again does not buy more time
        play.file_press_key(60, false, ms(1150));
        play.file_press_key(60, true, ms(1400));
        assert!(play.is_waiting(ms(1200)));

        play.user_press_key(60, true);
        assert!(!play.is_waiting(ms(5000)));
        assert_eq!(play.take_feedback(), [Feedback::Hit(60)]);
    }

    #[test]
    fn wrong_key_is_a_miss_right_away_when_song_waits() {
        let mut play = play_along();
        play.press_key(MidiEventSource::File(Duration::ZERO), 60, true);
        play.press_key(MidiEventSource::User, 61, true);
        assert_eq!(play.take_feedback(), [Feedback::Miss(61)]);
        assert!(!play.are_required_keys_pressed());
    }

    #[test]
    fn only_wrong_keys_are_misses_after_they_expire() {
        let mut play = play_along();
        play.press_key(MidiEventSource::File(Duration::ZERO), 60, true);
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
