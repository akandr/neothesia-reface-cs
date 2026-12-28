# Songs for 37 keys

Everything fits between MIDI notes 48 and 84, mostly on white keys. Folder and script names are Polish.

- `koledy` (carols): seven warm-up songs and nine carols. The tunes are traditional, the arrangements were made
  for this fork. `koledy/generuj.py` writes the files.
- `bangery`: 52 tunes from games, the Atari, the Amiga, demos, films, campfire songs and Kult, 26 of them also
  in an easy version. Only the lead is left for the player, the rest goes to the band. This music belongs to
  its authors and is not covered by the licence of this repository. `bangery/aranz.py` writes the files from the
  originals in `bangery/zrodla`, which are not included.
- `zespol.py` (band): makes the backing band out of the chords and writes the MIDI files.

## What the app reads from a file

File name `05 Title (Author) - latwe.mid`: the number is only for sorting, `- latwe` or `- easy` marks the easy
version.

Text events:

- `group:<number> <name>`: where the song goes on the list, the number sets the order of the groups.
  Without it the group is the folder.
- `title:<text>` and `author:<text>`: shown in place of what the file name says
- `stage:<name>`: the backdrop, one of `demo`, `farbrausch`, `amiga`, `atari`, `synthwave`, `city`, `space`,
  `desert`, `sea`, `campfire`. Without it the song gets the winter stage.

Track names:

- `band:<0-2> <name>`: a track of the band. It is heard but not shown. 0 plays always, 1 and 2 only when the
  playing goes well.
- Of the other tracks the highest one is the melody for the player. If there is exactly one more, it is the
  left hand, played by the computer or, with Both Hands on, by the player.

Instrument name `reface-cs:<id>`: the sound to set on the reface CS, one of those in `neothesia/src/reface_cs.rs`.
Ids with `sm-` are sounds from Yamaha Soundmondo. A song without it, or with an id the app does not know, gets
a sound that suits the length of its notes.
