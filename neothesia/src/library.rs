//! Songs from a folder and the folders in it, sorted into groups

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use midi_file::MidiFile;

use crate::song::{PlayerConfig, Song};

#[derive(Debug)]
pub struct Group {
    pub name: String,
    pub songs: Vec<Entry>,
}

#[derive(Debug)]
pub struct Entry {
    pub path: PathBuf,
    /// Results are saved under this name
    pub file_name: String,
    pub title: String,
    /// Author or a version
    pub subtitle: String,
    pub is_easy: bool,
    /// 1..=5
    pub level: u8,
}

/// Text in the file that starts with "<key>:"
pub fn tag<'a>(file: &'a MidiFile, key: &str) -> Option<&'a str> {
    file.texts
        .iter()
        .find_map(|text| text.strip_prefix(key)?.strip_prefix(':'))
}

/// "05 Title (Author) - latwe.mid" -> title, author, is it the easy version
pub fn split_name(file_name: &str) -> (String, String, bool) {
    let name = file_name
        .rsplit_once('.')
        .map_or(file_name, |(name, _)| name);
    let name = match name.split_once(' ') {
        Some((number, rest)) if number.starts_with(|c: char| c.is_ascii_digit()) => {
            let is_number = number.chars().all(|c| c.is_ascii_digit() || c == '-');
            if is_number { rest } else { name }
        }
        _ => name,
    };
    let easy = [" - latwe", " - łatwe", " - easy"]
        .iter()
        .find_map(|suffix| name.strip_suffix(suffix));
    let is_easy = easy.is_some();
    let name = easy.unwrap_or(name);

    let (title, subtitle) = match name.split_once(" (") {
        Some((title, rest)) => (title, rest.replacen(')', "", 1)),
        None => (name, String::new()),
    };
    (title.trim().into(), subtitle.trim().into(), is_easy)
}

/// Numbers in front of a group are only there to sort them
fn group_name(name: &str) -> &str {
    name.trim_start_matches(|c: char| c.is_ascii_digit() || c == ' ')
}

fn level(song: &Song) -> u8 {
    let mut starts = Vec::new();
    let mut black = 0;
    let mut hands = 0;
    for track in song.config.tracks.iter() {
        if track.player != PlayerConfig::Human {
            continue;
        }
        let notes = &song.file.tracks[track.track_id].notes;
        hands += 1;
        starts.extend(notes.iter().map(|n| n.start.as_secs_f32()));
        black += notes
            .iter()
            .filter(|n| matches!(n.note % 12, 1 | 3 | 6 | 8 | 10))
            .count();
    }
    level_of(&starts, black, hands)
}

fn level_of(starts: &[f32], black: usize, hands: usize) -> u8 {
    let mut gaps: Vec<f32> = starts
        .windows(2)
        .map(|n| n[1] - n[0])
        .filter(|gap| *gap > 0.02)
        .collect();
    if gaps.is_empty() {
        return 1;
    }
    gaps.sort_by(f32::total_cmp);
    // Faster than this for one fifth of the song
    let fast = gaps[gaps.len() / 5];
    let speed = [0.7, 0.42, 0.29, 0.19]
        .iter()
        .filter(|limit| fast < **limit)
        .count() as u8;
    let has_black = black * 10 > starts.len();
    (1 + speed + u8::from(has_black) + u8::from(hands > 1)).min(5)
}

fn midi_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(dir) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<_> = dir
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| crate::scene::menu_scene::is_midi_file(path))
        .collect();
    files.sort();
    files
}

/// Files of the folder itself come as well, but there is no going deeper than one level
pub fn scan(dir: &Path) -> Vec<Group> {
    let mut dirs: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    dirs.sort();
    dirs.insert(0, dir.to_path_buf());

    let mut groups: BTreeMap<String, Vec<Entry>> = BTreeMap::new();
    for dir in dirs {
        let dir_name = dir
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        for path in midi_files(&dir) {
            let file = match MidiFile::new(&path) {
                Ok(file) => file,
                Err(err) => {
                    log::warn!("Ignoring {path:?}: {err}");
                    continue;
                }
            };
            let group = tag(&file, "group").unwrap_or(&dir_name).to_owned();
            let (title, subtitle, is_easy) = split_name(&file.name);
            let song = Song::new_play_along(file);
            groups.entry(group).or_default().push(Entry {
                title: tag(&song.file, "title").map_or(title, str::to_owned),
                level: level(&song),
                path,
                subtitle: tag(&song.file, "author").map_or(subtitle, str::to_owned),
                is_easy,
                file_name: song.file.name,
            });
        }
    }

    groups
        .into_iter()
        .map(|(name, songs)| Group {
            name: group_name(&name).to_owned(),
            songs,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_split() {
        let split = |name| {
            let (title, subtitle, is_easy) = split_name(name);
            format!("{title}|{subtitle}|{is_easy}")
        };
        assert_eq!(
            split("77 Boulder Dash (Peter Liepa) - latwe.mid"),
            "Boulder Dash|Peter Liepa|true"
        );
        assert_eq!(split("75 M.U.L.E..mid"), "M.U.L.E.||false");
        assert_eq!(split("00-1 Jeden klawisz.mid"), "Jeden klawisz||false");
        assert_eq!(
            split("41 Whisky (Dzem) - akordy.mid"),
            "Whisky|Dzem - akordy|false"
        );
        assert_eq!(split("Song.mid"), "Song||false");
        assert_eq!(group_name("10 Atari"), "Atari");
    }

    #[test]
    fn level_grows_with_speed() {
        let song = |gap: f32| (0..40).map(|i| i as f32 * gap).collect::<Vec<_>>();
        assert_eq!(level_of(&song(1.0), 0, 1), 1);
        assert_eq!(level_of(&song(0.4), 0, 1), 3);
        assert_eq!(level_of(&song(0.4), 20, 1), 4);
        assert_eq!(level_of(&song(0.1), 20, 2), 5);
        assert_eq!(level_of(&[], 0, 1), 1);
    }
}
