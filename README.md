# Neothesia for the Yamaha reface CS, Christmas edition

This is a fork of [Neothesia](https://github.com/PolyMeilex/Neothesia), the open source program by PolyMeilex
that shows the notes of a MIDI file falling onto a piano keyboard and waits until they are played. The original
works with any MIDI keyboard. This fork adapts it to one instrument, the Yamaha reface CS, a small synthesizer
with 37 mini keys and no preset memory, and turns it into a game for kids learning their first songs.

It is not an official version of Neothesia and is not affiliated with Yamaha. For any other keyboard, use the
original. The licence is the same, GPL-3.0.

![A carol, a demo backdrop, the boss fight and the stars at the end](assets/screenshots/game.webp)

## What is different

The fork is based on the `master` branch of the original from December 2026, after v0.5.1. Everything the
original does is still there, see its [README](https://github.com/PolyMeilex/Neothesia#readme) for the basics.
What was added:

### Keyboard

- Presets for 37 and 49 keys in the settings.
- Unplugging the keyboard does no harm. The app notices it within a second, releases the held notes and
  connects again when the keyboard is back.
- When the right note is played an octave away, or outside of the 37 keys, the app says to check the octave
  switch.
- The display does not go to sleep in the middle of a song (macOS).
- If the system does not let the sound out, the app says so and goes on without the band.

### One hand or both

Only the notes for the player fall and light up the keys. The other parts are heard, not shown. The song waits
for every note of the player, but not at once: it goes on for up to 0.15 s, or half of a shorter note, so that
playing a little late does not stop the band. Some songs, the carols among them, have a left hand. The
computer plays it, until Both Hands is switched on in the menu. Then it falls in its own colour and the song
waits for it as well.

### Sounds of the reface CS

The reface CS has no preset memory, but its whole panel can be set over MIDI. A song can name a sound. The app
sets it when the song starts and puts the panel back as it was when the song is over. The arrows in the top bar
switch between 25 built-in sounds and the one on the sliders, and the choice is remembered for the song.

Ten of the sounds were made for this fork. Fifteen come from
[Yamaha Soundmondo](https://soundmondo.yamahasynth.com), where owners of the synthesizer share theirs. They keep
their names, and their authors are credited in `neothesia/src/reface_cs.rs`.

More sounds can be put in `reface-cs.txt` next to `settings.ron`, one in a line: `id; name; 17 panel values`.
The order of the values is described in `neothesia/src/reface_cs.rs`.

### Party stage

It can be switched off in the settings, and then the app looks like the original.

- A good note is worth 10 points, times the combo: x2 after 10 notes in a row, up to x4.
- Finishing a song gives one star, 60% of good notes two, 90% three.
- Two wrong notes in a row bring Professor Fałsz, a grumpy metronome with a thunderstorm.
- Tracks named `band:` in the file are a backing band. It is heard but not shown, and it grows when the
  playing goes well: every 6 good notes in a row add a part of the band, every wrong note takes one away.

Carols are played on a winter stage. Other songs can ask for one of ten backdrops drawn in a shader. Some are
single scenes: a desert, a black hole, a city in the rain, a ship at sea, a campfire. Others go through
old demo effects, a new one every eight bars: copper bars, a rotozoomer, a tunnel, metaballs, a flight over
blocks. The title of the song scrolls over them, and four wrong notes in a row end in a Guru Meditation.

![A demo backdrop](assets/screenshots/demo.jpg)

### Songs and players

Songs come from a folder chosen in the app. They are grouped by a tag in the file, with a difficulty from one to
five dots that is counted from the notes, and with the stars and the best score of the current player.

Every player has a name, a character and a hat. Up to six players can be added on the "Who is playing?" page,
and removed there with everything they have earned. Stars unlock three more characters (at 6, 20 and 40) and
six hats (the first one at 3).

Speed under the song list slows all songs down to 30% or speeds them up to 150%, in steps of 10%. The setting
stays until it is changed back and is shown on the screen while a song plays. Stars count the same at any speed.

![Songs](assets/screenshots/songs.jpg)

### Practice

The app remembers where the player pressed a wrong key or needed more than 1.5 seconds to find the right one.
After the song, Practice repeats up to three such parts at 50%, 70%, 85% and 100% of the speed. A clean pass
goes faster, a bad one slower. Only the notes of the part fall, and every pass starts three seconds before its
first note. The whole song follows at the end. Hard parts on the tile of a song starts the same practice later.

### Games

- Repeat the Tune: the crew plays a short melody and waits for the same one. It starts with two notes on three
  neighbouring keys and gets longer. After two failed attempts the keys are shown.
- Two Players: the keyboard is split in the middle and the players take turns of a few notes, each with
  their own colour and points. No stars are given in this mode.
- Boss Fight: every good note takes energy from the professor, every wrong one gives half of it back. He is
  beaten when less than 35% is left at the end.

![Boss fight](assets/screenshots/boss.jpg)

## Songs

The [`songs`](songs) folder has seven warm-up songs, nine carols and 52 tunes from games, demos and films, all
within the 37 keys. See [`songs/README.md`](songs/README.md) for where they come from and how the files are
made. Choose the folder in the app: Songs, then "Choose a folder with songs".

## Running

Linux:

```sh
cargo run --release
```

macOS keeps the settings and the SoundFont inside the app bundle, so the binary has to be put into one:

```sh
cargo build --release
cp -R .github/app/Neothesia.app /Applications/
cp target/release/neothesia /Applications/Neothesia.app/Contents/MacOS/
open /Applications/Neothesia.app
```

Then pick the reface CS as the input in the settings and choose the 37 keys preset.

The interface is in English or Polish, following the language of the system.

Tested on macOS only. The Linux and Windows builds have not been tried.

Edition by Artur Andrzejczak, assisted by Claude.
