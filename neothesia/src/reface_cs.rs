//! Sounds for Yamaha reface CS, a small virtual analog synthesizer.
//!
//! It has no preset memory, but all of the panel can be set over MIDI. Whatever was set on the
//! panel before is brought back once we are done.

use std::{
    sync::{LazyLock, mpsc},
    time::Duration,
};

use crate::locals;

const PORT_NAME: &str = "reface CS";
/// Next to the settings
const USER_FILE: &str = "reface-cs.txt";
/// The first of the panel controls, right after the volume, which is not ours to touch
const FIRST_ADDRESS: u8 = 0x02;
const PARAMS_LEN: usize = 17;
/// Give up on learning the current sound after that long
const REPLY_TIMEOUT: Duration = Duration::from_millis(500);

const DUMP_REQUEST: [u8; 10] = [0xf0, 0x43, 0x20, 0x7f, 0x1c, 0x03, 0x0e, 0x0f, 0x00, 0xf7];
/// Header of the block with panel controls, up to and including its address
const DUMP_BLOCK: [u8; 11] = [
    0xf0, 0x43, 0x00, 0x7f, 0x1c, 0x00, 0x1a, 0x03, 0x30, 0x00, 0x00,
];

/// LFO: target, depth, speed, then portamento,
/// oscillator: type, texture, mod,
/// filter: cutoff, resonance,
/// envelope: balance, attack, decay, sustain, release,
/// effect: type, depth, rate
type Params = [u8; PARAMS_LEN];

pub struct Sound {
    /// Used in the config and in MIDI files, never change those
    pub id: String,
    pub name: String,
    params: Params,
}

struct BuiltIn {
    id: &'static str,
    name_en: &'static str,
    name_pl: &'static str,
    params: Params,
}

impl From<&BuiltIn> for Sound {
    fn from(sound: &BuiltIn) -> Self {
        let name = if locals::is_polish() {
            sound.name_pl
        } else {
            sound.name_en
        };
        Self {
            id: sound.id.to_string(),
            name: name.to_string(),
            params: sound.params,
        }
    }
}

#[rustfmt::skip]
static BUILT_IN: &[BuiltIn] = &[
    // From Yamaha Soundmondo, under the number they have there. English names and authors are theirs
    BuiltIn { id: "sm-10197", name_en: "Christmassy Melody", name_pl: "Świąteczny dzwonek", // by No Name
        params: [2, 51, 0, 1, 4, 0, 0, 127, 63, 0, 0, 127, 53, 122, 4, 127, 127] },
    BuiltIn { id: "sm-69865", name_en: "Toy Piano Music Box", name_pl: "Pozytywka", // by Antler Branching
        params: [0, 0, 0, 0, 4, 0, 0, 93, 0, 0, 0, 127, 0, 88, 4, 0, 0] },
    BuiltIn { id: "sm-53394", name_en: "Celesta-Ish", name_pl: "Iskierki", // by liam geron
        params: [0, 0, 0, 0, 4, 0, 0, 127, 0, 50, 32, 127, 27, 60, 4, 15, 78] },
    BuiltIn { id: "sm-3705", name_en: "Magic Bells", name_pl: "Magiczne dzwonki", // by André Mehmari
        params: [4, 60, 11, 0, 4, 61, 67, 68, 116, 0, 0, 71, 0, 89, 1, 62, 30] },
    BuiltIn { id: "sm-71989", name_en: "Space Bells Clean", name_pl: "Kosmiczne dzwony", // by Richard Gothesson
        params: [1, 92, 75, 0, 4, 0, 0, 112, 0, 0, 0, 127, 127, 90, 4, 108, 72] },
    BuiltIn { id: "sm-35633", name_en: "Fairydust", name_pl: "Pył wróżki", // by joshua arthur mcmahon
        params: [4, 0, 0, 0, 4, 17, 0, 119, 85, 56, 35, 89, 78, 77, 1, 16, 0] },
    BuiltIn { id: "sm-91006", name_en: "Snowfall", name_pl: "Padający śnieg", // by mitch britton
        params: [0, 16, 0, 0, 4, 0, 110, 93, 0, 0, 0, 33, 53, 77, 1, 7, 0] },
    BuiltIn { id: "sm-129557", name_en: "Playful Pluck", name_pl: "Skoczek", // by Mikhail Elfimov
        params: [4, 0, 30, 0, 4, 54, 0, 127, 65, 67, 39, 47, 19, 51, 3, 45, 29] },
    BuiltIn { id: "sm-110108", name_en: "Bubbles", name_pl: "Bąbelki", // by Nicordan
        params: [2, 91, 90, 0, 4, 62, 0, 127, 92, 101, 0, 93, 55, 79, 2, 46, 18] },
    BuiltIn { id: "sm-98135", name_en: "NES", name_pl: "Gra wideo", // by Allan V
        params: [3, 0, 32, 0, 1, 0, 37, 113, 0, 55, 6, 76, 37, 7, 3, 70, 83] },
    BuiltIn { id: "sm-88200", name_en: "SID Chiptune", name_pl: "Stary komputer", // by Tom
        params: [3, 14, 81, 0, 1, 0, 0, 103, 0, 58, 0, 58, 40, 0, 4, 0, 0] },
    BuiltIn { id: "sm-18359", name_en: "FM Whistle", name_pl: "Gwizdek", // by No Name
        params: [3, 0, 37, 0, 4, 0, 65, 79, 35, 3, 50, 51, 52, 68, 4, 33, 21] },
    BuiltIn { id: "sm-21668", name_en: "Celestial Syn Choir", name_pl: "Niebiański chór", // by Vimana
        params: [4, 0, 48, 0, 0, 0, 127, 77, 69, 0, 28, 127, 0, 80, 1, 34, 34] },
    BuiltIn { id: "sm-105983", name_en: "Space Pluck", name_pl: "Kosmiczna struna", // by hamish mcnally
        params: [0, 0, 40, 0, 1, 127, 52, 90, 0, 47, 0, 47, 45, 84, 1, 83, 46] },
    BuiltIn { id: "sm-5358", name_en: "UFO", name_pl: "UFO", // by No Name
        params: [4, 63, 47, 0, 4, 29, 0, 44, 73, 28, 5, 19, 127, 0, 4, 0, 0] },
    // Made here
    BuiltIn { id: "sparks", name_en: "Ice Sparks", name_pl: "Lodowe iskierki",
        params: [0, 0, 64, 0, 4, 0, 70, 127, 0, 20, 0, 80, 0, 75, 3, 30, 50] },
    BuiltIn { id: "cloud", name_en: "Snow Cloud", name_pl: "Śnieżna chmurka",
        params: [0, 0, 40, 0, 0, 30, 50, 80, 10, 64, 45, 80, 100, 70, 1, 80, 40] },
    BuiltIn { id: "console", name_en: "Game Console", name_pl: "Pegazus",
        params: [0, 0, 64, 0, 1, 0, 0, 127, 0, 64, 0, 60, 90, 15, 4, 0, 0] },
    BuiltIn { id: "bubbles", name_en: "Gurgles", name_pl: "Bulgotki",
        params: [2, 45, 80, 0, 1, 0, 30, 80, 50, 20, 0, 60, 40, 40, 3, 25, 40] },
    BuiltIn { id: "laser", name_en: "Laser", name_pl: "Laser",
        params: [0, 0, 64, 0, 2, 0, 127, 127, 30, 40, 0, 60, 70, 35, 2, 40, 50] },
    BuiltIn { id: "robot", name_en: "Robot", name_pl: "Robot",
        params: [4, 50, 100, 0, 1, 0, 40, 100, 40, 10, 0, 70, 90, 20, 1, 90, 90] },
    BuiltIn { id: "whistle", name_en: "Space Whistle", name_pl: "Kosmiczny gwizdek",
        params: [3, 12, 85, 20, 1, 0, 0, 60, 10, 64, 15, 60, 110, 40, 3, 40, 60] },
    BuiltIn { id: "giant", name_en: "Giant", name_pl: "Olbrzym",
        params: [0, 0, 64, 0, 1, 0, 20, 60, 40, 40, 0, 75, 100, 30, 4, 0, 0] },
    BuiltIn { id: "rocket", name_en: "Rocket", name_pl: "Rakieta",
        params: [0, 0, 64, 0, 0, 0, 30, 90, 30, 10, 0, 80, 100, 30, 2, 70, 60] },
    BuiltIn { id: "aurora", name_en: "Aurora", name_pl: "Zorza",
        params: [4, 40, 30, 0, 1, 0, 40, 90, 20, 64, 30, 80, 100, 75, 2, 80, 30] },
];

/// Sounds from the user's file, followed by the built in ones
pub fn sounds() -> &'static [Sound] {
    static SOUNDS: LazyLock<Vec<Sound>> = LazyLock::new(|| {
        let file = crate::utils::resources::settings_ron()
            .and_then(|path| std::fs::read_to_string(path.with_file_name(USER_FILE)).ok())
            .unwrap_or_default();

        let mut sounds = parse_sounds(&file);
        for built_in in BUILT_IN {
            if sounds.iter().all(|s| s.id != built_in.id) {
                sounds.push(built_in.into());
            }
        }
        sounds
    });
    &SOUNDS
}

/// One sound per line: `id; name; params separated with spaces; anything else`
fn parse_sounds(file: &str) -> Vec<Sound> {
    let parse = |line: &str| {
        let mut columns = line.split(';').map(str::trim);
        let id = columns.next()?.to_string();
        let name = columns.next()?.to_string();
        let params: Vec<u8> = columns
            .next()?
            .split_whitespace()
            .map(|p| p.parse().ok())
            .collect::<Option<_>>()?;
        let params: Params = params.try_into().ok()?;
        (!id.is_empty() && is_valid(&params)).then_some(Sound { id, name, params })
    };

    let mut sounds: Vec<Sound> = Vec::new();
    for line in file.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match parse(line) {
            Some(sound) if sounds.iter().all(|s| s.id != sound.id) => sounds.push(sound),
            _ => log::warn!("Ignoring reface CS sound: {line}"),
        }
    }
    sounds
}

fn is_valid(params: &Params) -> bool {
    // LFO target, oscillator and effect types
    params.iter().all(|p| *p < 128) && [0, 4, 14].iter().all(|i| params[*i] < 5)
}

pub fn sound(id: &str) -> Option<&'static Sound> {
    sounds().iter().find(|s| s.id == id)
}

/// The sound picked by the author of the file, or one that suits the tempo
pub fn sound_for_song(file: &midi_file::MidiFile) -> &'static Sound {
    if let Some(sound) = file
        .instrument_name
        .as_deref()
        .and_then(|name| name.strip_prefix("reface-cs:"))
        .and_then(sound)
    {
        return sound;
    }

    let notes = || file.tracks.iter().flat_map(|t| t.notes.iter());
    let count = notes().count().max(1);
    let average = notes().map(|n| n.duration.as_secs_f32()).sum::<f32>() / count as f32;

    let ids: &[&str] = if average > 0.6 {
        &["cloud", "aurora", "whistle"]
    } else {
        &["sparks", "console", "bubbles", "laser"]
    };
    sound(ids[count % ids.len()]).unwrap_or(&sounds()[0])
}

fn parse_dump(message: &[u8]) -> Option<Params> {
    let start = DUMP_BLOCK.len() + FIRST_ADDRESS as usize;
    message
        .starts_with(&DUMP_BLOCK)
        .then(|| message.get(start..start + PARAMS_LEN)?.try_into().ok())?
}

fn param_change(index: usize, value: u8) -> [u8; 11] {
    let address = FIRST_ADDRESS + index as u8;
    [
        0xf0, 0x43, 0x10, 0x7f, 0x1c, 0x03, 0x30, 0x00, address, value, 0xf7,
    ]
}

pub fn is_reface_cs(port: &midi_io::MidiInputPort) -> bool {
    port.to_string().contains(PORT_NAME)
}

pub struct RefaceCs {
    output: midi_io::MidiOutputConnection,
    _input: midi_io::MidiInputConnection,
    replies: mpsc::Receiver<Params>,

    /// Set on the panel, before we have changed anything
    original: Option<Params>,
    inherited: Option<Params>,
    waiting_for: Option<Duration>,
    /// `None` is what was set on the panel
    selected: Option<&'static Sound>,
}

impl RefaceCs {
    /// `port` is the one that notes come from
    pub fn connect(port: &midi_io::MidiInputPort) -> Option<Self> {
        let name = port.to_string();
        if !is_reface_cs(port) {
            return None;
        }

        let output = midi_io::MidiOutputManager::new()
            .ok()?
            .outputs()
            .into_iter()
            .find(|output| output.to_string() == name)?;
        let mut output = midi_io::MidiOutputManager::connect_output(output)?;

        let (tx, replies) = mpsc::channel();
        let (_, input) = midi_io::MidiInputManager::connect_input(port.clone(), move |message| {
            if let Some(params) = parse_dump(message) {
                tx.send(params).ok();
            }
        })?;

        output.send(&DUMP_REQUEST).ok()?;

        Some(Self {
            output,
            _input: input,
            replies,
            original: None,
            inherited: None,
            waiting_for: Some(Duration::ZERO),
            selected: None,
        })
    }

    pub fn selected(&self) -> Option<&'static Sound> {
        self.selected
    }

    pub fn select(&mut self, sound: Option<&'static Sound>) {
        self.selected = sound;
        if self.waiting_for.is_none() {
            self.send_selected();
        }
    }

    /// Plays a note as if someone pressed the key
    pub fn note(&mut self, key: u8, is_on: bool) {
        let (status, velocity) = if is_on { (0x90, 90) } else { (0x80, 0) };
        self.output.send(&[status, key, velocity]).ok();
    }

    /// Takes over from a connection that broke, when `self` could only see what we have set
    pub fn continue_from(&mut self, old: Option<&Self>) {
        self.inherited = old.and_then(|old| old.original);
    }

    pub fn update(&mut self, delta: Duration) {
        let Some(waiting_for) = &mut self.waiting_for else {
            return;
        };
        *waiting_for += delta;

        // Never change anything before we know what to bring back
        self.original = self
            .replies
            .try_recv()
            .ok()
            .map(|p| self.inherited.unwrap_or(p));
        if self.original.is_some() || *waiting_for > REPLY_TIMEOUT {
            self.waiting_for = None;
            if self.selected.is_some() {
                self.send_selected();
            }
        }
    }

    fn send_selected(&mut self) {
        let params = self.selected.map(|s| s.params).or(self.original);
        for (index, value) in params.iter().flatten().enumerate() {
            self.output.send(&param_change(index, *value)).ok();
        }
    }
}

impl Drop for RefaceCs {
    fn drop(&mut self) {
        if self.waiting_for.is_none() && self.selected.is_some() {
            self.selected = None;
            self.send_selected();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_panel_from_a_real_dump() {
        let mut dump = DUMP_BLOCK.to_vec();
        dump.extend([
            0x7f, 0x40, 0x00, 0x33, 0x53, 0x00, 0x01, 0x00, 0x6c, 0x7f, 0x1f, 0x51, 0x00, 0x65,
            0x52, 0x31, 0x03, 0x08, 0x3f, 0x00, 0x00, 0x00, 0x7a, 0xf7,
        ]);
        let params = parse_dump(&dump).unwrap();
        assert_eq!(params[..5], [0x00, 0x33, 0x53, 0x00, 0x01]);
        assert_eq!(params[14..], [0x03, 0x08, 0x3f]);

        assert_eq!(parse_dump(&dump[..20]), None);
        assert_eq!(parse_dump(&DUMP_REQUEST), None);
    }

    #[test]
    fn built_in_sounds_are_valid() {
        for (i, s) in BUILT_IN.iter().enumerate() {
            assert!(is_valid(&s.params), "{}", s.id);
            assert!(BUILT_IN[..i].iter().all(|other| other.id != s.id));
        }
    }

    #[test]
    fn skips_broken_lines_of_the_user_file() {
        let good = "a; Toy; 0 0 0 0 4 0 0 93 0 0 0 127 0 88 4 0 0; someone";
        let file = format!(
            "# comment\n\n{good}\n{good}\nb; Short; 1 2 3\n\
             c; Bad type; 9 0 0 0 4 0 0 93 0 0 0 127 0 88 4 0 0\n\
             d; Too big; 0 200 0 0 4 0 0 93 0 0 0 127 0 88 4 0 0\nnonsense"
        );
        let sounds = parse_sounds(&file);
        assert_eq!(sounds.len(), 1);
        assert_eq!((sounds[0].id.as_str(), sounds[0].params[11]), ("a", 127));
    }
}
