use std::{collections::BTreeMap, path::PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Model {
    #[serde(default)]
    pub waterfall: WaterfallConfig,
    #[serde(default)]
    pub playback: PlaybackConfig,
    #[serde(default)]
    pub history: History,
    #[serde(default)]
    pub synth: SynthConfig,
    #[serde(default)]
    pub keyboard_layout: LayoutConfig,
    #[serde(default)]
    pub devices: DevicesConfig,
    #[serde(default)]
    pub appearance: AppearanceConfig,
    #[serde(default)]
    pub pc_keyboard: PcKeyboardConfig,
    #[serde(default)]
    pub players: PlayersConfig,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct WaterfallConfigV1 {
    #[serde(default = "default_animation_speed")]
    pub animation_speed: f32,

    #[serde(default = "default_animation_offset")]
    pub animation_offset: f32,

    #[serde(default = "default_note_labels")]
    pub note_labels: bool,

    #[serde(default)]
    pub note_naming: NoteNaming,
}

#[derive(Serialize, Deserialize)]
pub enum WaterfallConfig {
    V1(WaterfallConfigV1),
}

impl Default for WaterfallConfig {
    fn default() -> Self {
        Self::V1(WaterfallConfigV1 {
            animation_speed: default_animation_speed(),
            animation_offset: default_animation_offset(),
            note_labels: default_note_labels(),
            note_naming: NoteNaming::default(),
        })
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct PlaybackConfigV1 {
    #[serde(default = "default_speed_multiplier")]
    pub speed_multiplier: f32,
}

#[derive(Serialize, Deserialize)]
pub enum PlaybackConfig {
    V1(PlaybackConfigV1),
}

impl Default for PlaybackConfig {
    fn default() -> Self {
        Self::V1(PlaybackConfigV1 {
            speed_multiplier: default_speed_multiplier(),
        })
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct HistoryV1 {
    pub last_opened_song: Option<PathBuf>,

    /// The most notes repeated correctly in the echo game
    #[serde(default)]
    pub echo_record: u32,
    /// Folder with folders of songs
    #[serde(default)]
    pub library: Option<PathBuf>,
}

#[derive(Serialize, Deserialize)]
pub enum History {
    V1(HistoryV1),
}

impl Default for History {
    fn default() -> Self {
        Self::V1(HistoryV1 {
            last_opened_song: None,
            echo_record: 0,
            library: None,
        })
    }
}

/// The best result of a player in a song
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq)]
pub struct SongRecord {
    /// 1..=3
    pub stars: u32,
    pub points: u32,
    #[serde(default)]
    pub plays: u32,
    /// Parts to practice, in seconds of the song
    #[serde(default)]
    pub trouble: Vec<(f32, f32)>,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
pub struct Player {
    pub name: String,
    /// Ids, empty for the default ones
    #[serde(default)]
    pub character: String,
    #[serde(default)]
    pub hat: String,
    /// By the name of the file
    #[serde(default)]
    pub songs: BTreeMap<String, SongRecord>,
}

impl Player {
    pub fn stars(&self) -> u32 {
        self.songs.values().map(|song| song.stars).sum()
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct PlayersConfigV1 {
    /// Never empty after `Config` was loaded
    #[serde(default)]
    pub players: Vec<Player>,
    #[serde(default)]
    pub current: usize,
}

impl PlayersConfigV1 {
    /// The last one stays, somebody has to play
    pub fn remove(&mut self, id: usize) {
        if id >= self.players.len() || self.players.len() == 1 {
            return;
        }
        self.players.remove(id);
        if id < self.current {
            self.current -= 1;
        }
        self.current = self.current.min(self.players.len() - 1);
    }
}

#[derive(Serialize, Deserialize)]
pub enum PlayersConfig {
    V1(PlayersConfigV1),
}

impl Default for PlayersConfig {
    fn default() -> Self {
        Self::V1(PlayersConfigV1 {
            players: Vec::new(),
            current: 0,
        })
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SynthConfigV1 {
    pub soundfont_path: Option<PathBuf>,
    #[serde(default = "default_audio_gain")]
    pub audio_gain: f32,

    /// 0..=3, how loud the backing band is
    #[serde(default = "default_band_volume")]
    pub band_volume: u8,
}

#[derive(Serialize, Deserialize)]
pub enum SynthConfig {
    V1(SynthConfigV1),
}

impl Default for SynthConfig {
    fn default() -> Self {
        Self::V1(SynthConfigV1 {
            soundfont_path: None,
            audio_gain: default_audio_gain(),
            band_volume: default_band_volume(),
        })
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct LayoutConfigV1 {
    #[serde(default = "default_piano_range")]
    pub range: (u8, u8),
}

#[derive(Serialize, Deserialize)]
pub enum LayoutConfig {
    V1(LayoutConfigV1),
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self::V1(LayoutConfigV1 {
            range: default_piano_range(),
        })
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct DevicesConfigV1 {
    #[serde(default = "default_output")]
    pub output: Option<String>,
    pub input: Option<String>,

    #[serde(default = "default_separate_channels")]
    pub separate_channels: bool,

    #[serde(default = "default_input_velocity_range")]
    pub input_velocity_range: (u8, u8),

    /// Sounds picked for songs, by the name of the file
    #[serde(default)]
    pub song_sounds: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize)]
pub enum DevicesConfig {
    V1(DevicesConfigV1),
}

impl Default for DevicesConfig {
    fn default() -> Self {
        Self::V1(DevicesConfigV1 {
            output: default_output(),
            input: None,
            separate_channels: default_separate_channels(),
            input_velocity_range: default_input_velocity_range(),
            song_sounds: BTreeMap::new(),
        })
    }
}

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct ColorSchemaV1 {
    pub base: (u8, u8, u8),
    pub dark: (u8, u8, u8),
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteNaming {
    #[default]
    Octaves,
    Letters,
    Solfege,
    Latin,
}

impl NoteNaming {
    pub fn note_name(self, note_id: u8) -> &'static str {
        let names = match self {
            Self::Octaves | Self::Letters => [
                "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
            ],
            Self::Solfege => [
                "Do", "Di", "Re", "Ri", "Mi", "Fa", "Fi", "Sol", "Si", "La", "Li", "Ti",
            ],
            Self::Latin => [
                "Do", "", "Re", "", "Mi", "Fa", "", "Sol", "", "La", "", "Si",
            ],
        };
        names[note_id as usize]
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct AppearanceConfigV1 {
    #[serde(default = "default_color_schema")]
    pub color_schema: Vec<ColorSchemaV1>,

    #[serde(default)]
    pub background_color: (u8, u8, u8),

    #[serde(default = "default_vertical_guidelines")]
    pub vertical_guidelines: bool,

    #[serde(default = "default_horizontal_guidelines")]
    pub horizontal_guidelines: bool,

    #[serde(default = "default_glow")]
    pub glow: bool,

    #[serde(default)]
    pub chord_identifier: bool,

    #[serde(default = "default_party_stage")]
    pub party_stage: bool,

    #[serde(default)]
    pub note_naming: NoteNaming,
}

#[derive(Serialize, Deserialize)]
pub enum AppearanceConfig {
    V1(AppearanceConfigV1),
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self::V1(AppearanceConfigV1 {
            color_schema: default_color_schema(),
            background_color: Default::default(),
            vertical_guidelines: default_vertical_guidelines(),
            horizontal_guidelines: default_horizontal_guidelines(),
            glow: default_glow(),
            chord_identifier: false,
            party_stage: default_party_stage(),
            note_naming: NoteNaming::default(),
        })
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct PcKeyboardConfigV1 {
    #[serde(default = "default_octave_shift")]
    pub octave_shift: u8,
}

#[derive(Serialize, Deserialize)]
pub enum PcKeyboardConfig {
    V1(PcKeyboardConfigV1),
}

impl Default for PcKeyboardConfig {
    fn default() -> Self {
        Self::V1(PcKeyboardConfigV1 {
            octave_shift: default_octave_shift(),
        })
    }
}

fn default_piano_range() -> (u8, u8) {
    (21, 108)
}

fn default_speed_multiplier() -> f32 {
    1.0
}

fn default_animation_speed() -> f32 {
    400.0
}

fn default_animation_offset() -> f32 {
    0.0
}

fn default_note_labels() -> bool {
    false
}

fn default_audio_gain() -> f32 {
    0.2
}

fn default_band_volume() -> u8 {
    2
}

fn default_vertical_guidelines() -> bool {
    true
}

fn default_horizontal_guidelines() -> bool {
    true
}

fn default_glow() -> bool {
    true
}

fn default_party_stage() -> bool {
    true
}

fn default_separate_channels() -> bool {
    false
}

fn default_input_velocity_range() -> (u8, u8) {
    (1, 100)
}

fn default_color_schema() -> Vec<ColorSchemaV1> {
    vec![
        ColorSchemaV1 {
            base: (210, 89, 222),
            dark: (125, 69, 134),
        },
        ColorSchemaV1 {
            base: (93, 188, 255),
            dark: (48, 124, 255),
        },
        ColorSchemaV1 {
            base: (255, 126, 51),
            dark: (192, 73, 0),
        },
        ColorSchemaV1 {
            base: (51, 255, 102),
            dark: (0, 168, 2),
        },
        ColorSchemaV1 {
            base: (255, 51, 129),
            dark: (192, 0, 77),
        },
        ColorSchemaV1 {
            base: (210, 89, 222),
            dark: (125, 69, 134),
        },
    ]
}

fn default_output() -> Option<String> {
    Some("Buildin Synth".into())
}

fn default_octave_shift() -> u8 {
    5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removing_players_keeps_the_current_one() {
        let player = |name: &str| Player {
            name: name.into(),
            ..Default::default()
        };
        let mut config = PlayersConfigV1 {
            players: ["a", "b", "c"].map(player).into(),
            current: 1,
        };
        let state = |config: &PlayersConfigV1| {
            let names: Vec<_> = config.players.iter().map(|p| p.name.clone()).collect();
            (names.concat(), config.current)
        };

        config.remove(0);
        assert_eq!(state(&config), ("bc".into(), 0));
        config.remove(7);
        assert_eq!(state(&config), ("bc".into(), 0));
        config.current = 1;
        config.remove(1);
        assert_eq!(state(&config), ("b".into(), 0));
        config.remove(0);
        assert_eq!(state(&config), ("b".into(), 0));
    }
}
