#!/usr/bin/env python3
"""Reads Guitar Pro 3-5 files into notes counted in beats.

Reading needs pyguitarpro, so the notes are kept in a .json file next to the original: czytaj_gp.py zrodla/*.gp
"""
import json, sys
from pathlib import Path

def load(path):
    """What read() has found, no libraries needed"""
    tracks, tempo, bars = json.loads(Path(path).with_suffix(".json").read_text())
    return {int(k): [tuple(n) for n in v] for k, v in tracks.items()}, tempo, bars

def read(path):
    """Tracks by number: [(start, length, pitch, velocity)], tempo, and the beat where each bar begins"""
    import guitarpro
    song = guitarpro.parse(str(path))
    zero = song.measureHeaders[0].start
    beats = lambda ticks: ticks / guitarpro.Duration.quarterTime
    tracks = {}
    for track in song.tracks:
        notes, last = [], {}
        for measure in track.measures:
            for voice in measure.voices:
                for beat in voice.beats:
                    t, d = beats(beat.start - zero), beats(beat.duration.time)
                    for n in beat.notes:
                        if n.type == guitarpro.NoteType.tie and n.string in last:
                            i = last[n.string]; o = notes[i]
                            notes[i] = (o[0], t + d - o[0], o[2], o[3])
                        elif n.type == guitarpro.NoteType.normal:
                            last[n.string] = len(notes)
                            notes.append((t, d, track.strings[n.string - 1].value + n.value, n.velocity))
        tracks[track.number] = sorted(notes)
    return tracks, song.tempo, [beats(h.start - zero) for h in song.measureHeaders]

if __name__ == "__main__":
    for path in map(Path, sys.argv[1:]):
        path.with_suffix(".json").write_text(json.dumps(read(path)))
