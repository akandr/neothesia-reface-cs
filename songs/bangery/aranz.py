#!/usr/bin/env python3
"""Bangery: demoscene, 8-bit, films and campfire, arranged for 37 keys with a band.

The tunes come from files in zrodla/: modules, V2 and Atari files from modland.com, MIDI files from
bitmidi.com and Guitar Pro files from gtptabs.com. Only the lead is left for the player. Most of
this music is under copyright and belongs to its authors.
"""
import sys
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent), str(HERE)]
import czytaj_gp, czytaj_mid, czytaj_mod, czytaj_sap, czytaj_v2m, zespol
from zespol import DRUMS, KICK, SNARE, HAT, CLAP

GROUPS = {"2": "3 Gry", "7": "4 Atari", "6": "5 Amiga", "5": "6 Farbrausch", "1": "7 Demoscena", "3": "8 Filmy", "4": "9 Ognisko", "8": "9 Kazik"}
STAGES = {"1": "demo", "2": "atari", "4": "campfire", "5": "farbrausch", "6": "amiga", "7": "atari", "8": "city", "84": "synthwave", "86": "desert", "88": "campfire", "89": "campfire", "31": "sea", "32": "desert", "33": "space",
          "34": "desert", "35": "desert", "36": "desert", "37": "synthwave", "38": "synthwave", "39": "city", "67": "synthwave"}
TITLES = {"34": "Dobry, zły i brzydki", "36": "Za kilka dolarów więcej", "42": "Wehikuł czasu", "44": "Hej sokoły", "87": "Po co wolność", "89": "Dziewczyna bez zęba na przedzie"}

def tags(name):
    out = {"group": GROUPS[name[0]], "stage": STAGES.get(name[:2]) or STAGES[name[0]]}
    if name[:2] in TITLES: out["title"] = TITLES[name[:2]]
    if name[0] == "4": out["author"] = "Dżem, akordy do śpiewania" if "Dzem" in name else "Akordy do śpiewania"
    if name[0] == "8": out["author"] = "Kult, akordy do śpiewania" if "akordy" in name else "Kult"
    return out

def save(name, bpm, bar, lead, band, sound, black=1.0, shift=None, grid=.25, vel=95, full=True, loop=0):
    """lead: [(start, length, pitch)], everything else moves with it"""
    if loop:
        # Short ones are played twice
        lead = lead + [(n[0] + loop, *n[1:]) for n in lead]
        band = [(*b[:3], b[3] + [(n[0] + loop, *n[1:]) for n in b[3]]) for b in band]
    lead = zespol.single_line(lead, grid, max(grid, .25))
    if shift is None: shift = zespol.best_shift([n[2] for n in lead], black)
    if full:
        quick = [b[0] - a[0] for a, b in zip(lead, lead[1:])]
        if sum(q * 60 / bpm < .2 for q in quick) > len(quick) * .15:
            simple = zespol.easier(lead)
            if len(simple) < len(lead): save(name + " - latwe", bpm, bar, simple, band, sound, black, shift, grid, vel, False)
    t0 = int(min(n[0] for n in lead) // bar * bar)
    mel = [(t - t0, d, p + shift, vel) for t, d, p in lead]
    end = max(n[0] + n[1] for n in mel); end = -(-end // bar) * bar
    out = []
    for tier, title, program, notes in band:
        s = 0 if program is None else shift
        # Keep the register, only the key matters
        s = (s + 6) % 12 - 6 if program is not None else 0
        notes = [(max(0, t - t0), min(d, end - t + t0) if t >= t0 else t + d - t0, p + s, v) for t, d, p, v in notes if t - t0 < end - 1e-6 and t + d > t0 + 1e-6 and (t >= t0 - 1e-6 or d > 1)]
        out.append((tier, title, program, [n for n in notes if n[1] > .01 and 0 <= n[2] < 128]))
    # Everybody gets one bar to find the first key, the song itself has a lead-in as well
    zespol.write(HERE / (name + ".mid"), bpm, bar, [("Melodia", mel)], out, sound, tags(name))
    ps = [n[2] for n in mel]; gaps = sorted(b[0] - a[0] for a, b in zip(mel, mel[1:]))
    print(f"{name:38} {bpm:5.0f} bpm {end * 60 / bpm:4.0f} s  nut {len(mel):3}  {min(ps)}-{max(ps)}  przes {shift:+3}  czarne {sum(p % 12 in (1,3,6,8,10) for p in ps) * 100 // len(ps):2}%"
          f"  najszybciej {gaps[len(gaps) // 10] * 60 / bpm:.2f} s  zespol " + " ".join(f"{b[1]}:{len(b[3])}" for b in out))

# --- Demoscene -----------------------------------------------------------------------------------

def module(file, rows, lead, parts, bpm):
    """rows: [(first position, last)], lead: {sample: semitones}, parts: {sample: (part, what it plays)}
    Every sample was recorded at its own pitch, which has been measured from the module."""
    out, *_ = czytaj_mod.readmod(HERE / "zrodla" / file)
    mel, got = [], {}
    now, playing = 0.0, {}
    def stop(ch, t):
        if ch in playing:
            t0, n, s = playing.pop(ch)
            d = min(t - t0, 4)
            if s in lead: mel.append((t0, d, n + lead[s]))
            if s in parts:
                part, what = parts[s]
                if isinstance(what, int): got.setdefault(part, []).append((t0, d if part != "drums" else .2, what + (n if part != "drums" else 0), 80))
                else: got.setdefault(part, []).extend((t0, d, n + x, 58) for x in what)
    for a, b in rows:
        for _, _, pos, row, cells in out:
            if a <= pos <= b:
                for ch, (n, s, _, _) in enumerate(cells):
                    if n is not None and s:
                        stop(ch, now); playing[ch] = (now, n, s)
                now += .25
    for ch in list(playing): stop(ch, now)
    return mel, got

MAJ, MIN, SUS = (0, 4, 7), (0, 3, 7), (0, 5, 7)
def octave(notes, low):
    return [(t, d, low + (p - low) % 12, v) for t, d, p, v in notes]

m, g = module("space_debris.mod", [(23, 24), (36, 39)], {17: 12, 18: 12}, {1: ("bass", 0), 2: ("drums", KICK), 3: ("drums", SNARE), 8: ("drums", HAT), 5: ("chord", MIN), 6: ("chord", MAJ), 10: ("chord", SUS), 7: ("extra", 12)}, 125)
save("11 Space Debris (Captain)", 125, 4, m, [(0, "Bas", 38, octave(g["bass"], 31)), (0, "Bebny", None, [(t, d, p, 45 if p == HAT else 88) for t, d, p, _ in g["drums"]]), (0, "Akordy", 89, g["chord"]), (1, "Hup", 81, [(t, d, p, 50) for t, d, p, _ in g.get("extra", [])])], "laser")
m, g = module("elysium.mod", [(11, 12), (17, 18)], {2: 0}, {9: ("bass", 0), 6: ("bass", 0), 1: ("drums", KICK), 3: ("drums", HAT), 21: ("drums", HAT), 22: ("drums", SNARE), 12: ("stab", MAJ), 13: ("stab", MIN), 24: ("chord", MAJ), 25: ("chord", MIN)}, 125)
save("12 Elysium (Jester)", 125, 4, m, [(0, "Bas", 38, octave(g["bass"], 31)), (0, "Bebny", None, [(t, d, p, 42 if p == HAT else 88) for t, d, p, _ in g["drums"]]), (0, "Akordy", 89, g["chord"]), (1, "Stab", 5, g["stab"])], "sm-105983")
m, g = module("stardust.mod", [(7, 11)], {16: 12}, {5: ("bass", 0), 1: ("drums", KICK), 3: ("drums", HAT), 4: ("drums", HAT), 12: ("drums", HAT), 15: ("drums", SNARE), 6: ("chord", MIN), 8: ("chord", MIN), 9: ("chord", MAJ)}, 125)
save("13 Stardust Memories (Jester)", 125, 4, m, [(0, "Bas", 38, octave(g["bass"], 31)), (0, "Bebny", None, [(t, d, p, 42 if p == HAT else 88) for t, d, p, _ in g["drums"]]), (0, "Akordy", 89, g["chord"])], "sm-88200")
m, g = module("klisje.mod", [(6, 7), (14, 17)], {12: 12}, {5: ("bass", 0), 8: ("drums", KICK), 9: ("drums", HAT), 11: ("drums", SNARE)}, 150)
save("14 Klisje paa klisje (Walkman)", 150, 4, m, [(0, "Bas", 33, octave([(t, d, p - 3, v) for t, d, p, v in g["bass"]], 28)), (0, "Bebny", None, [(t, d, p, 42 if p == HAT else 88) for t, d, p, _ in g["drums"]])], "sm-105983")

# --- MIDI files ----------------------------------------------------------------------------------

def midi(file, a, b, lead, low=0):
    """lead: channel of the tune, or a function of the note. Returns tune, other notes by channel, and tempo"""
    ev, tempo, _ = czytaj_mid.read(HERE / "zrodla" / file)
    ev = [e for e in ev if a - 1e-3 <= round(e[0] * 24) / 24 < b - 1e-3]
    is_lead = lead if callable(lead) else (lambda e: e[4] == lead)
    ch = {}
    for t, d, p, v, c, _ in ev:
        ch.setdefault(c, []).append((t - a, d, p, v))
    return [(t - a, d, p) for t, d, p, _, c, x in ev if is_lead((t, d, p, 0, c, x))], ch, tempo[0][1] if tempo else 120

def level(notes, vel, shift=0, most=None):
    """The same loudness for everybody, and no more than `most` notes at once"""
    out, at = [], {}
    for t, d, p, _ in notes:
        k = round(t * 8); at[k] = at.get(k, 0) + 1
        if most is None or at[k] <= most: out.append((t, d, p + shift, vel))
    return out

def drum(notes, vel=80):
    return [(t, .2, p, vel * (.55 if p in (42, 44, 46, 70, 82) else 1)) for t, d, p, _ in notes]

def made_up(lead, others, length, step, bar, style, chords="pad", bass=None, prog=(33, 48), known=None):
    """A band for tunes that come without one"""
    h = zespol.find_chords([(t, d, p) for t, d, p in lead], length, step, bass or others)
    if known:
        h = [(i * step, step, names.index(c.rstrip("m")), c[-1] == "m") for i, c in enumerate(known.split())]
    return [(0, "Bas", prog[0], zespol.bass(h, style)), (0, "Akordy", prog[1], zespol.comp(h, chords)),
            (0, "Bebny", None, zespol.drums(length, bar, style)), (1, "Smyczki", 48, zespol.comp(h, "pad", 72))], h

names = "C C# D D# E F F# G G# A A# B".split()
show = lambda h: print("    akordy:", " ".join(names[r] + ("m" if m else "") for _, _, r, m in h[:24]))

# 8-bit
m, c, _ = midi("100444.mid", 0, 64, lambda e: e[2] >= 67 and e[0] % 1 < .1 or e[2] >= 69 or (e[2] in (68,) and e[1] > 1))
low = [n for n in c[0] if n[2] < 65]
b, h = made_up(m, [], 64, 4, 4, "disco", "strum", low, (38, 80), "E Am E Am Dm C E Am " + "Am E " * 4); show(h)
save("21 Tetris (Korobiejniki)", 140, 4, m, b, "sm-98135", grid=.5)
m, c, _ = midi("72257.mid", 0, 52, lambda e: e[2] >= 64 or e[2] >= 60 and e[0] >= 20)
b, h = made_up(m, [], 52, 2, 4, "rock", "strum", c[0], (33, 80)); show(h)
save("22 Super Mario", 100, 4, m, b, "console")
m, c, bpm = midi("25277.mid", 0, 96, 0)
save("23 Commando (Rob Hubbard)", bpm, 4, m, [(0, "Bas", 38, level(c[2], 80)), (0, "Drugi glos", 81, level(c[1], 45)), (0, "Bebny", None, drum(c[9], 60))], "sm-88200", grid=1/12)
m, c, _ = midi("22424.mid", 0, 64, lambda e: e[2] >= 60)
b, h = made_up(m, [], 64, 2, 4, "rock", "pad", [n for n in c[0] if n[2] < 55], (38, 81)); show(h)
save("24 Vampire Killer (Castlevania)", 120, 4, m, b, "sm-98135")
m, c, _ = midi("20360.mid", 16, 80, lambda e: e[2] >= 67)
b, h = made_up(m, [], 64, 2, 4, "rock", "strum", [n for n in c[0] if n[2] < 60], (33, 80)); show(h)
save("25 Bubble Bobble", 125, 4, m, b, "sm-110108", grid=.25)

# Films
m, c, _ = midi("85261.mid", 18, 114, 2)
b, h = made_up(m, [], 96, 3, 3, "epic", "pad", c[1], (43, 48)); show(h)
b.append((0, "Kotly", 47, level(c[1], 55)))
save("31 He's a Pirate (Zimmer, Badelt)", 170, 3, m, b, "giant", grid=.5)
m, c, _ = midi("54916.mid", 0, 124, lambda e: e[2] > 60)
b, h = made_up(m, [], 124, 4, 4, "ballad", "pad", [n for n in c[0] if n[2] < 60], (32, 48)); show(h)
save("32 Now We Are Free - Gladiator (Zimmer)", 120, 4, m, b, "sm-21668", grid=.5)
m, c, _ = midi("40126.mid", 0, 64, lambda e: e[2] >= 60)
b, h = made_up(m, [], 64, 8, 4, "epic", "pad", [n for n in c[0] if n[2] < 60], (43, 48)); show(h)
b[2] = (1, "Bebny", None, b[2][3])
save("33 Time - Incepcja (Zimmer)", 62, 4, m, b, "sm-71989")
m, c, bpm = midi("102489.mid", 24, 92, lambda e: e[4] in (0, 2))
save("34 Dobry, zly i brzydki (Morricone)", bpm, 4, m, [(0, "Bas", 33, level(c[1], 85)), (0, "Gitara", 28, level(c[3], 50)), (0, "Bebny", None, drum(c[9], 75)), (1, "Harmonijka", 22, level(c.get(5, []), 55))], "sm-18359", full=False)
m, c, bpm = midi("82335.mid", 102, 162, 3)
save("35 Dawno temu na Dzikim Zachodzie (Morricone)", 80, 3, m, [(0, "Smyczki", 48, level(c[2], 55, most=4)), (0, "Niskie smyczki", 49, level(c[4], 55, most=3)), (0, "Rog", 60, level(c.get(5, []), 45, most=3))], "whistle", grid=.5)
m, c, bpm = midi("47240.mid", 36, 100, 3)
save("36 Za kilka dolarow wiecej (Morricone)", bpm, 4, m, [(0, "Bas", 33, level(c[1], 85)), (0, "Gitara", 25, level(c[4], 48, most=4)), (0, "Bebny", None, drum(c[9], 70)), (0, "Smyczki", 50, level(c[2], 45))], "sm-18359", grid=.5)
m, c, bpm = midi("100390.mid", 12, 60, 1)
save("37 Terminator (Fiedel)", bpm, 3, m, [(0, "Werbel", None, [(t, .2, 41, 90) for t, d, p, v in c[6] if p == 38] + [(t, .2, 38, 55) for t, d, p, v in c[4] if p == 38]), (0, "Niskie smyczki", 48, zespol.bass([(t, 3, 2, True) for t in range(0, 48, 3)], "slow"))], "sm-5358")
m, c, bpm = midi("8686.mid", 72, 88, 8)
twice = lambda notes: [(n[0] + k, *n[1:]) for k in (0, 16, 32) for n in notes]
m, c = twice(m), {k: twice(v) for k, v in c.items()}
save("38 Axel F (Faltermeyer)", bpm, 4, m, [(0, "Bas", 38, level(c[1], 85)), (0, "Bebny", None, drum(c[9], 72)), (1, "Akordy", 81, level(c.get(6, []), 38, most=3))], "rocket")
m, c, bpm = midi("107687.mid", 48, 112, 11)
save("39 Blade Runner (Vangelis)", bpm, 4, m, [(0, "Bas", 38, [(t, .22, p + 12 * (p < 28), 72) for t, d, p, v in c[2]]), (0, "Bebny", None, drum(c[9], 60)), (0, "Akordy", 50, level(c[12], 50))], "aurora", grid=.5)

# --- Campfire: play the chords, sing yourself ----------------------------------------------------

def campfire(name, bpm, bar, line, key, style, sound, beats=None):
    """line: chords, a bar each ("G/2" lasts two beats). H is B, lower case is minor, as in Polish songbooks"""
    roots = dict(C=0, D=2, E=4, F=5, G=7, A=9, B=10, H=11)
    t, h = 0, []
    for tok in line.replace("|", " ").split():
        tok, _, d = tok.partition("/"); d = float(d or bar)
        root = roots[tok[0].upper()] + ("is" in tok)
        h.append((t, d, (root + key) % 12, tok[0].islower())); t += d
    mel = []
    for at, d, root, minor in h:
        for p in zespol.voicing(root, minor, 64):
            mel.append((at, d, p, 90))
    band = [(0, "Bas", 33, zespol.bass(h, "slow")), (0, "Gitara", 25, zespol.comp(h, "strum")), (1, "Bebny", None, zespol.drums(t, bar, style)), (2, "Organy", 16, [(a, d, p, 42) for a, d, p, _ in zespol.comp(h, "pad", 67)])]
    zespol.write(HERE / (name + ".mid"), bpm, bar, [("Akordy do spiewania", mel)], band, sound, tags(name))
    print(f"{name:38} {bpm:5} bpm {t * 60 / bpm:4.0f} s  akordow {len(h)}  czarne {sum(n[2] % 12 in (1,3,6,8,10) for n in mel) * 100 // len(mel)}%")

verse = "G/2 C/2 G/2 C/2 " * 4 + "D D C/2 e/2 a/2 D/2 C/2 e/2 a D/2 G/2 C/2 G/2 " + "G/2 C/2 " * 2
campfire("41 Whisky (Dzem) - akordy", 72, 4, "G/2 C/2 " * 4 + verse * 2 + "F C G", 0, "rock", "sm-69865")
wers = "A/2 E/2 fis/2 D/2 A/2 E/2 D/2 A/2 "
campfire("42 Wehikul czasu (Dzem) - akordy", 76, 4, wers * 5 + "E/2 fis/2 D/2 A/2 " * 3 + "E/2 fis/2 D D " + wers, 3, "rock", "sm-105983")
campfire("43 Sen o Victorii (Dzem) - akordy", 68, 4, "C/2 F/2 " * 3 + "d/1 F/1 C/2 " + "C/2 F/2 C/2 F/2 C/2 F/2 d/1 F/1 C/2 " + "C/1 e/1 F/2 " * 3 + "d/1 F/1 C/2 " + "C/1 e/1 F/2 " * 3 + "d/1 F/1 C/2", 0, "ballad", "sm-71989")
campfire("44 Hej sokoly - akordy", 120, 4, "e H H e e H H e " + "G D H e G D H e", 5, "rock", "sm-53394")

# --- Farbrausch: notes straight from the V2 synthesizer files ------------------------------------

def v2(file, a, b, scale=1):
    """Notes between beats a and b by channel. scale: when the tempo in the file is not the one that is heard"""
    notes, tempo = czytaj_v2m.read(HERE / "zrodla" / (file + ".v2m"))
    ch = defaultdict(list)
    for t, d, p, v, c, _ in notes:
        if a <= t * scale < b - 1e-3: ch.setdefault(c, []).append((t * scale - a, max(d * scale, .1), p, v))
    return ch, tempo[0][1] * scale

def tune(*parts): return [(t, d, p) for part in parts for t, d, p, _ in part]
def hits(**parts):
    """Drums out of lists of notes"""
    kinds = dict(kick=(KICK, 88), snare=(SNARE, 80), clap=(CLAP, 70), hat=(HAT, 40))
    return [(t, .2, *kinds[k]) for k, notes in parts.items() for t, *_ in notes]
def low(notes, vel=82, around=31): return octave(level(notes, vel), around)

c, bpm = v2("the_product", 252, 324)
save("51 The Product (Farbrausch, fr-08)", bpm, 4, tune(c[15]), [(0, "Arpeggio", 81, level(c[4], 48)), (0, "Tlo", 89, level(c[5], 50)), (0, "Bas", 38, zespol.bass(zespol.find_chords(tune(c[4]), 72, 8), "ballad")), (1, "Bebny", None, zespol.drums(72, 4, "disco")), (2, "Iskry", 80, level(c.get(11, []), 30, most=1))], "aurora")
c, bpm = v2("candytron", 112, 184)
save("52 Candytron - Josie (Farbrausch, fr-030)", bpm, 4, tune(c[15]), [(0, "Bas", 38, low(c[9])), (0, "Akordy", 81, level(c[4], 42)), (0, "Bebny", None, hits(kick=c[0], snare=c[6], hat=c[5]))], "bubbles")
c, bpm = v2("poem_to_a_horse", 208, 272)
save("53 Poem to a Horse (Farbrausch, fr-019)", bpm, 4, tune(c[4]), [(0, "Bas", 38, low(c[15])), (0, "Tlo", 89, [(t, d, p + 12 * (p < 55), 58) for t, d, p, _ in c[3]]), (0, "Bebny", None, hits(kick=c[7], snare=c[8], hat=c[10]))], "sm-105983")
c, bpm = v2("debris", 134.4, 172.8, .6)
save("54 Debris (Farbrausch, fr-041)", bpm, 4, tune(c[10]), [(0, "Bas", 38, low(c[0])), (0, "Bebny", None, hits(kick=c[14], clap=c[1], hat=[]) + [(t / 2, .2, HAT, 38) for t in range(77)]), (1, "Akordy", 89, zespol.comp(zespol.find_chords(tune(c[10]), 38.4, 9.6, c[0]), "pad"))], "sm-98135", loop=0)
c, bpm = v2("flybye", 112, 236)
save("55 Flybye (Farbrausch, fr-013)", bpm, 4, tune(c[9], c[12]), [(0, "Bas", 38, low(c[8])), (0, "Akordy", 81, level(c[4], 40)), (0, "Bebny", None, hits(kick=c[5], snare=c[6], hat=c[7]))], "laser")
c, bpm = v2("welcome_to", 176, 224)
save("56 Welcome to Breakpoint (Farbrausch, fr-024)", bpm, 4, tune(c[7]), [(0, "Bas", 38, low(c[4])), (0, "Akordy", 89, level(c[0], 48)), (0, "Arpeggio", 81, level(c[5], 38)), (0, "Bebny", None, hits(kick=c[1], snare=c[2], hat=c[3]))], "sm-88200", loop=48)

# --- Amiga ---------------------------------------------------------------------------------------

def amiga(name, file, rows, lead, parts, bpm, sound, style=None, step=4, chords="pad", grid=.25, only=None, half=False, black=1.0):
    """Bass and drums from the module, or made up when `style` is given. half: the module counts twice as fast"""
    m, g = module(file + ".mod", rows, lead, parts, bpm)
    if half: m, g, bpm = [(t / 2, d / 2, p) for t, d, p in m], {k: [(t / 2, d / 2, p, v) for t, d, p, v in n] for k, n in g.items()}, bpm / 2
    length = 16 * sum(b - a + 1 for a, b in rows) / (2 if half else 1)
    if only: m = [n for n in m if only(n)]
    h = zespol.find_chords(m, length, step, g.get("bass", ())); show(h)
    bas = octave(g["bass"], 31) if "bass" in g else zespol.bass(h, style)
    beat = [(t, d, p, 42 if p == HAT else 88) for t, d, p, _ in g["drums"]] if "drums" in g else zespol.drums(length, 4, style)
    save(name, bpm, 4, m, [(0, "Bas", 38, bas), (0, "Bebny", None, beat), (0, "Akordy", 89, zespol.comp(h, chords)), (1, "Arpeggio", 81, level(g.get("arp", []), 34)), (2, "Smyczki", 48, zespol.comp(h, "pad", 72))], sound, grid=grid, black=black)

amiga("61 Lotus 2 (Barry Leitch)", "lotus2", [(2, 8), (13, 15)], {11: 12, 12: 12}, {5: ("bass", 0), 1: ("drums", KICK), 10: ("drums", SNARE), 2: ("drums", HAT), 8: ("drums", HAT)}, 125, "sm-88200")
# Every note of the lead is there twice, as an echo
def no_echo(notes, by=.5):
    """Leaves out notes that repeat the previous one right after it"""
    out = []
    for n in sorted(notes):
        if not (out and n[2] == out[-1][2] and n[0] - out[-1][0] <= by + .01): out.append(n)
    return out
m, g = module("turrican2.mod", [(2, 11)], {2: 12}, {3: ("bass", 0), 1: ("arp", 12)}, 157)
m = no_echo(m); h = zespol.find_chords(m, 160, 4, g["bass"]); show(h)
save("62 Turrican II (Chris Huelsbeck)", 157, 4, m, [(0, "Bas", 38, zespol.bass(h, "rock")), (0, "Arpeggio", 81, level(g["arp"], 36)), (0, "Bebny", None, zespol.drums(160, 4, "rock")), (1, "Smyczki", 48, zespol.comp(h, "pad"))], "laser")
amiga("63 Desert Dream (Kefrens)", "desert_dream", [(15, 22)], {6: 9}, {}, 150, "sm-105983", "disco")
amiga("64 Hyperbased (Firefox i Tip)", "hyperbased", [(16, 17), (28, 29), (38, 39)], {14: 12, 24: 12}, {8: ("bass", -14), 2: ("drums", KICK), 3: ("drums", SNARE), 9: ("drums", SNARE), 4: ("drums", HAT)}, 125, "laser")
amiga("65 Mental Hangover (Scoopex)", "hangover", [(1, 8)], {2: 15}, {}, 250, "sm-88200", "disco", half=True, only=lambda n: n[0] * 4 % 1 < .01 and n[2] % 12 != 5 or n[0] * 2 % 1 < .01 and n[2] > 60)
amiga("66 DNA Dream (4-Mat)", "dna_dream", [(3, 4), (7, 9)], {6: 2}, {}, 107, "sm-53394", "ballad")
amiga("67 Crockett's Theme (4-Mat)", "crockett", [(4, 9)], {8: 12}, {5: ("bass", 0), 7: ("drums", HAT), 6: ("drums", KICK)}, 94, "aurora")

# --- Atari 8-bit: what POKEY was told to play ----------------------------------------------------

def atari(file, row, a, b, song=0, late=0):
    """Notes by voice, noise is in "noise". row: frames per 1/4 of a beat, late: beats that the tune is behind the grid"""
    ch = {}
    for t, d, p, v, c, tone in czytaj_sap.read(HERE / "zrodla" / (file + ".sap"), song, int(b * row * 4 / 50) + 2):
        t, d = t * 50 / row / 4 + late, d * 50 / row / 4
        at = round(t * 4) / 4
        if a <= at < b and (p is None or 20 < p < 108): ch.setdefault(c if tone and p else "noise", []).append((at - a, max(.2, d), p or HAT, v))
    return ch, 3000 / (row * 4)

def pokey(name, file, row, a, b, lead, sound, song=0, late=0, bass=None, arp=(), style="disco", step=4, fix=lambda p: p, echo=0, grid=.25, twice=False):
    c, bpm = atari(file, row, a, b, song, late)
    m = [(t, d, fix(p)) for t, d, p, _ in c[lead] if d >= .2]
    if echo: m = no_echo(m, echo)
    h = zespol.find_chords(m, b - a, step, c.get(bass, ())); show(h)
    band = [(0, "Bas", 38, low(c[bass]) if bass is not None else zespol.bass(h, style)), (0, "Bebny", None, zespol.drums(b - a, 4, style)), (0, "Akordy", 80, zespol.comp(h, "strum"))]
    band += [(1, "Glos", 81, level(c.get(x, []), 36)) for x in arp] + [(2, "Smyczki", 48, zespol.comp(h, "pad", 72))]
    save(name, bpm, 4, m, band, sound, grid=grid, loop=b - a if twice else 0)

pokey("71 Draconus (Adam Gilmore)", "draconus", 5, 72, 200, 2, "sm-88200", bass=1)
pokey("72 Zybex (Adam Gilmore)", "zybex", 6, 160, 256, 2, "sm-98135", song=4, bass=1)
pokey("73 The Last V8 (Rob Hubbard)", "last_v8", 8, 56, 96, 2, "laser", bass=1, arp=(0,), style="rock", twice=True)
pokey("74 International Karate (Rob Hubbard)", "ik", 6.614, 64, 124, 2, "sm-18359", late=.25, bass=1, style="rock", echo=.25)
pokey("75 M.U.L.E.", "mule", 6, 32, 80, 1, "sm-98135", bass=0, arp=(2,), style="rock", twice=True)
pokey("76 Hans Kloss", "hans_kloss", 5, 0, 64, 0, "sm-5358", fix=lambda p: p - 24 if p > 80 else p, style="rock")
pokey("77 Boulder Dash (Peter Liepa)", "boulder_dash", 8, 0, 32, 1, "console", style="rock", twice=True)
pokey("78 Ballblazer (Lucasfilm)", "ballblazer", 6, 32, 96, 3, "laser", bass=0, style="rock")

# --- Kazik: Guitar Pro files ----------------------------------------------------------------------

def tab(file, *parts):
    """Notes by track from the given (first beat, last beat) one after another, their length, and tempo"""
    tracks, bpm, _ = czytaj_gp.load(HERE / "zrodla" / ("kult_" + file + ".gp"))
    out, now = {}, 0
    for a, b in parts:
        for k, notes in tracks.items():
            out.setdefault(k, []).extend((t - a + now, min(d, b - t), p, v) for t, d, p, v in notes if a <= t < b - 1e-3)
        now += b - a
    return out, now, bpm

def lift(notes, below):
    """Low notes an octave higher, so that everything fits under the hands"""
    return [(t, d, p + 12 * (p < below), v) for t, d, p, v in notes]

def slower(notes):
    """Only what is played on the beat, for tunes made of quick notes"""
    out = [n for n in sorted(notes) if n[0] % 1 < .01]
    return [(t, min(max(d, 1), out[i + 1][0] - t) if i + 1 < len(out) else d, p) for i, (t, d, p) in enumerate(out)]

c, n, bpm = tab("lewe_lewe_loff", (80, 272))
for name, f in (("", tune), (" - latwe", lambda x: slower(tune(x)))): save("81 Lewe lewe loff (Kult)" + name, bpm, 4, f(c[1]), [(0, "Bas", 33, level(c[4], 88)), (0, "Bebny", None, drum(c[6], 78)), (0, "Gitara", 27, level(c[2], 40, most=3)), (0, "Klawisze", 4, level(c[3], 42)), (1, "Trabka", 56, level(c[5], 50))], "sm-53394", grid=.5)
c, n, bpm = tab("baranek", (3, 111))
beat = [(t + x, .2, p, v) for t in range(0, n, 3) for x, p, v in [(0, KICK, 84), (1.5, SNARE, 66)] + [(i / 2, HAT, 34) for i in range(6)]]
save("82 Baranek (Kult)", bpm, 3, tune(c[1]), [(0, "Bas", 33, level(c[3], 88)), (0, "Gitara", 25, level(c[2], 58)), (0, "Bebny", None, beat), (1, "Akordeon", 21, zespol.comp(zespol.find_chords(tune(c[2]), n, 3, c[3]), "pad"))], "sm-18359")
c, n, bpm = tab("krew_boga", (8, 88), (184, 264))
for name, f in (("", tune), (" - latwe", lambda x: slower(tune(x)))): save("83 Krew Boga (Kult)" + name, bpm, 4, f(c[3]), [(0, "Bas", 33, level(c[4], 86)), (0, "Bebny", None, drum(c[5], 74)), (0, "Gitara", 27, level(c[2], 40, most=3)), (1, "Gitara 2", 27, level(c[1], 34, most=2))], "sm-105983", grid=.5)
c, n, bpm = tab("do_ani", (80, 184), (208, 272))
save("84 Do Ani (Kult)", bpm, 4, tune(c[4]), [(0, "Bas", 33, level(c[1], 88)), (0, "Bebny", None, drum(c[2], 74)), (0, "Pianino", 0, level(c[3], 66)), (1, "Saksofon", 66, level(c[5], 46))], "aurora")
c, n, bpm = tab("gdy_nie_ma_dzieci", (16, 128))
save("85 Gdy nie ma dzieci (Kult)", bpm, 4, tune(lift(c[1], 55)), [(0, "Bas", 33, level(c[4], 88)), (0, "Bebny", None, drum(c[3], 76)), (0, "Dete", 61, level(c[2], 56))], "sm-88200")
c, n, bpm = tab("celina", (25, 61), (212, 242))
save("86 Celina (Kult)", bpm, 3, tune(lift([x for x in c[1] if x[0] < 36] + [x for x in c[2] if x[0] >= 36], 52)), [(0, "Bas", 33, level(c[4], 88)), (0, "Bebny", None, drum(c[3], 76)), (0, "Gitara", 29, level([x for x in c[1] if x[0] >= 36], 44))], "sm-18359", loop=n)
c, n, bpm = tab("po_co_wolnosc", (176, 272))
save("87 Po co wolnosc (Kult)", bpm, 4, tune(c[4]), [(0, "Bas", 33, level(c[3], 88)), (0, "Bebny", None, drum(c[2], 76)), (0, "Gitara", 27, level(c[1], 36, most=3))], "sm-105983")
# The songbook has the chords only, their length is a guess
campfire("88 Arahja (Kult) - akordy", 92, 4, "d a E a/2 A/2 " * 8 + "d a E a", 0, "rock", "sm-71989")
zwrotka, refren = "d/2 B/2 " * 3 + "g/2 A/2 ", "d/1 B/1 g/2 " * 4
campfire("89 Dziewczyna bez zeba na przedzie (Kult) - akordy", 84, 4, zwrotka * 2 + refren + zwrotka * 2 + refren + zwrotka + refren + "d", 7, "rock", "sm-69865")
