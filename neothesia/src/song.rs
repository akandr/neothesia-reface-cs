use std::time::Duration;

use midi_file::{MidiEvent, MidiNote, MidiTrack, midly::MidiMessage};

use crate::context::Context;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum PlayerConfig {
    Mute,
    Auto,
    Human,
}

#[derive(Debug, Clone)]
pub struct TrackConfig {
    pub track_id: usize,
    pub player: PlayerConfig,
    pub visible: bool,
    /// Accompaniment that is only heard, and how well one has to play to hear it
    pub band: Option<u8>,
}

#[derive(Default, Debug, Clone)]
pub struct SongConfig {
    pub tracks: Box<[TrackConfig]>,
}

impl SongConfig {
    fn new(tracks: &[MidiTrack]) -> Self {
        let tracks: Vec<_> = tracks
            .iter()
            .map(|t| {
                let is_drums = t.has_drums && !t.has_other_than_drums;
                let band = band_tier(t);
                TrackConfig {
                    track_id: t.track_id,
                    player: PlayerConfig::Auto,
                    visible: !is_drums && band.is_none(),
                    band,
                }
            })
            .collect();
        Self {
            tracks: tracks.into(),
        }
    }
}

impl SongConfig {
    fn play_along(&mut self, tracks: &[MidiTrack]) {
        let average_pitch =
            |t: &&MidiTrack| t.notes.iter().map(|n| n.note as usize).sum::<usize>() / t.notes.len();
        let melody = tracks
            .iter()
            .filter(|t| !t.notes.is_empty() && !t.has_drums && band_tier(t).is_none())
            .max_by_key(average_pitch)
            .map(|t| t.track_id);

        if let Some(id) = melody {
            self.tracks[id].player = PlayerConfig::Human;
            // What falls is what has to be played, the rest is only heard
            for track in self.tracks.iter_mut() {
                track.visible &= track.track_id == id;
            }
        }
    }

    fn both_hands(&mut self, tracks: &[MidiTrack]) {
        let has_player = self.tracks.iter().any(|t| t.player == PlayerConfig::Human);
        let other: Vec<usize> = self
            .tracks
            .iter()
            .filter(|t| t.player == PlayerConfig::Auto && t.band.is_none())
            .map(|t| t.track_id)
            .filter(|id| !tracks[*id].notes.is_empty() && !tracks[*id].has_drums)
            .collect();

        // More parts than that are a band, not a hand
        if let ([id], true) = (&other[..], has_player) {
            self.tracks[*id].player = PlayerConfig::Human;
            self.tracks[*id].visible = true;
        }
    }
}

/// Tracks of the band are named "band:<tier> <name>"
fn band_tier(track: &MidiTrack) -> Option<u8> {
    let tier = track.name.as_deref()?.strip_prefix("band:")?;
    tier.split(' ').next()?.parse().ok()
}

#[derive(Debug, Clone)]
pub struct Song {
    pub file: midi_file::MidiFile,
    pub config: SongConfig,
}

impl Song {
    pub fn new(file: midi_file::MidiFile) -> Self {
        let config = SongConfig::new(&file.tracks);
        Self { file, config }
    }

    /// Same as `new`, but the melody is already assigned to the player
    pub fn new_play_along(file: midi_file::MidiFile) -> Self {
        let mut song = Self::new(file);
        song.config.play_along(&song.file.tracks);
        song
    }

    /// The other hand is left to the player as well, if the song has one
    pub fn both_hands(&self) -> Self {
        let mut song = self.clone();
        song.config.both_hands(&song.file.tracks);
        song
    }

    pub fn has_band(&self) -> bool {
        self.config.tracks.iter().any(|t| t.band.is_some())
    }

    /// Two players take turns, one on each half of the keyboard.
    /// Returns `None` if there is nothing to play, or there are not enough keys to share.
    pub fn duet(&self, first_key: u8, last_key: u8) -> Option<Self> {
        let split = duet_split(first_key, last_key)?;
        let is_human = |id: usize| self.config.tracks[id].player == PlayerConfig::Human;

        let mut notes: Vec<MidiNote> = self
            .file
            .tracks
            .iter()
            .filter(|t| is_human(t.track_id))
            .flat_map(|t| t.notes.iter().cloned())
            .collect();
        notes.sort_by_key(|n| (n.start, n.note));
        if notes.is_empty() {
            return None;
        }

        let mut players = [Vec::new(), Vec::new()];
        for (turn, phrase) in split_phrases(&notes).into_iter().enumerate() {
            let player = turn % 2;
            let (low, high) = [(first_key, split - 1), (split, last_key)][player];
            players[player].extend(move_between(phrase, low, high));
        }

        let mut song = self.clone();
        for track in song.config.tracks.iter_mut() {
            track.visible = false;
            if track.player == PlayerConfig::Human {
                track.player = PlayerConfig::Mute;
            }
        }

        let mut tracks = song.file.tracks.to_vec();
        let mut configs = song.config.tracks.to_vec();
        for (player, notes) in players.into_iter().enumerate() {
            let track_id = tracks.len();
            // The colors next to the one that single player has
            tracks.push(new_track(track_id, player + 1, notes));
            configs.push(TrackConfig {
                track_id,
                player: PlayerConfig::Human,
                visible: true,
                band: None,
            });
        }
        song.file.tracks = tracks.into();
        song.config.tracks = configs.into();
        Some(song)
    }

    pub fn from_env(ctx: &Context) -> Option<Self> {
        let args: Vec<String> = std::env::args().collect();
        let midi_file = if args.len() > 1 {
            midi_file::MidiFile::new(&args[1]).ok()
        } else if let Some(last) = ctx.config.last_opened_song() {
            midi_file::MidiFile::new(last).ok()
        } else {
            None
        };

        Some(Self::new_play_along(midi_file?))
    }
}

/// First key of the second player
pub fn duet_split(first_key: u8, last_key: u8) -> Option<u8> {
    let keys = last_key.checked_sub(first_key)? + 1;
    let middle = first_key + keys / 2;
    // White key, so that it is clear where the border is
    let is_black = matches!(middle % 12, 1 | 3 | 6 | 8 | 10);
    // Each of them needs an octave
    (keys >= 24).then_some(middle - u8::from(is_black))
}

/// Short turns that end on a long note or a rest, if there is any nearby
fn split_phrases(notes: &[MidiNote]) -> Vec<&[MidiNote]> {
    const MIN: usize = 4;
    const MAX: usize = 10;

    // Notes that start together have to stay together
    let mut onsets: Vec<usize> = (0..notes.len())
        .filter(|&i| i == 0 || notes[i].start > notes[i - 1].start + Duration::from_millis(30))
        .collect();
    let len = onsets.len();
    onsets.push(notes.len());

    let gap = |i: usize| match i + 1 {
        next if next < len => notes[onsets[next]].start - notes[onsets[i]].start,
        _ => Duration::MAX,
    };

    let mut phrases = Vec::new();
    let mut from = 0;
    while from < len {
        let left = len - from;
        let size = if left < MIN * 2 {
            left
        } else {
            // The longest note, the later the better, but leave something for the next turn
            (MIN..=MAX.min(left - MIN))
                .max_by_key(|size| gap(from + size - 1))
                .unwrap_or(left)
        };
        phrases.push(&notes[onsets[from]..onsets[from + size]]);
        from += size;
    }
    phrases
}

/// Moves the phrase by octaves into the range, single notes that still stick out are folded
fn move_between(phrase: &[MidiNote], low: u8, high: u8) -> Vec<MidiNote> {
    let (low, high) = (low as i16, high as i16);
    let outside = |shift: i16| {
        phrase
            .iter()
            .filter(|n| !(low..=high).contains(&(n.note as i16 + shift)))
            .count()
    };
    let shift = (-10..=10)
        .map(|octave| octave * 12)
        .min_by_key(|shift| (outside(*shift), shift.abs()))
        .unwrap_or_default();

    phrase
        .iter()
        .map(|n| {
            let mut note = n.note as i16 + shift;
            while note < low {
                note += 12;
            }
            while note > high {
                note -= 12;
            }
            MidiNote {
                note: note as u8,
                ..n.clone()
            }
        })
        .collect()
}

fn new_track(track_id: usize, track_color_id: usize, mut notes: Vec<MidiNote>) -> MidiTrack {
    let mut events = Vec::with_capacity(notes.len() * 2);
    for note in notes.iter_mut() {
        note.track_id = track_id;
        note.track_color_id = track_color_id;

        let key = note.note.into();
        for (timestamp, message) in [
            (
                note.start,
                MidiMessage::NoteOn {
                    key,
                    vel: note.velocity.into(),
                },
            ),
            (note.end, MidiMessage::NoteOff { key, vel: 0.into() }),
        ] {
            events.push(MidiEvent {
                channel: note.channel,
                timestamp,
                message,
                track_id,
                track_color_id,
            });
        }
    }
    // Release the keys first, so that they can be pressed again
    events.sort_by_key(|e| {
        let is_on = matches!(e.message, MidiMessage::NoteOn { .. });
        (e.timestamp, is_on)
    });

    MidiTrack {
        notes: notes.into(),
        events: events.into(),
        track_id,
        track_color_id,
        name: None,
        programs: Default::default(),
        has_drums: false,
        has_other_than_drums: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notes(list: &[(u64, u64, u8)]) -> Vec<MidiNote> {
        let ms = Duration::from_millis;
        list.iter()
            .map(|&(start, duration, note)| MidiNote {
                start: ms(start),
                end: ms(start + duration),
                duration: ms(duration),
                note,
                velocity: 90,
                channel: 0,
                track_id: 0,
                track_color_id: 0,
            })
            .collect()
    }

    fn tracks(list: &[(&str, u8)]) -> Vec<MidiTrack> {
        list.iter()
            .enumerate()
            .map(|(id, (name, note))| MidiTrack {
                name: Some(name.to_string()),
                ..new_track(id, id, notes(&[(0, 400, *note)]))
            })
            .collect()
    }

    fn roles(config: &SongConfig) -> Vec<(PlayerConfig, bool)> {
        let tracks = config.tracks.iter();
        tracks.map(|t| (t.player, t.visible)).collect()
    }

    #[test]
    fn only_the_melody_falls_until_both_hands_are_asked_for() {
        use PlayerConfig::{Auto, Human};
        let play_along = |tracks: &[MidiTrack]| {
            let mut config = SongConfig::new(tracks);
            config.play_along(tracks);
            let mut both = config.clone();
            both.both_hands(tracks);
            (roles(&config), roles(&both))
        };

        let carol = tracks(&[("Right", 72), ("Left", 48), ("band:0 Bass", 36)]);
        let (one_hand, both_hands) = play_along(&carol);
        assert_eq!(one_hand, [(Human, true), (Auto, false), (Auto, false)]);
        assert_eq!(both_hands, [(Human, true), (Human, true), (Auto, false)]);

        let lead_only = tracks(&[("Lead", 72), ("band:0 Bass", 36)]);
        let (one_hand, both_hands) = play_along(&lead_only);
        assert_eq!(one_hand, both_hands);

        let orchestra = tracks(&[("Flute", 80), ("Viola", 60), ("Cello", 40)]);
        let (one_hand, both_hands) = play_along(&orchestra);
        assert_eq!(one_hand, [(Human, true), (Auto, false), (Auto, false)]);
        assert_eq!(one_hand, both_hands);
    }

    #[test]
    fn turns_end_on_long_notes() {
        let notes = notes(&[
            (0, 400, 60),
            (500, 400, 62),
            (1000, 400, 64),
            (1500, 400, 65),
            (2000, 1900, 67),
            (4000, 400, 60),
            (4500, 400, 62),
            (5000, 400, 64),
            (5500, 400, 65),
            (6000, 400, 67),
        ]);
        let sizes: Vec<_> = split_phrases(&notes).iter().map(|p| p.len()).collect();
        assert_eq!(sizes, [5, 5]);
    }

    #[test]
    fn no_note_is_lost_and_chords_stay_together() {
        let list: Vec<_> = (0..40u64)
            .flat_map(|i| [(i * 500, 400, 60), (i * 500, 400, 64)])
            .collect();
        let notes = notes(&list);
        let phrases = split_phrases(&notes);
        assert_eq!(phrases.iter().map(|p| p.len()).sum::<usize>(), notes.len());
        assert!(phrases.iter().all(|p| p.len() % 2 == 0 && p.len() >= 8));
        assert_eq!(split_phrases(&notes[..1]).len(), 1);
    }

    #[test]
    fn each_player_stays_on_their_half() {
        let split = duet_split(48, 84).unwrap();
        assert_eq!(split, 65);
        assert_eq!(duet_split(60, 72), None);

        let phrase = notes(&[(0, 1, 60), (1, 1, 81), (2, 1, 67)]);
        for (low, high) in [(48, split - 1), (split, 84)] {
            for (moved, original) in move_between(&phrase, low, high).iter().zip(&phrase) {
                assert!((low..=high).contains(&moved.note));
                assert_eq!(moved.note % 12, original.note % 12);
            }
        }
    }
}
