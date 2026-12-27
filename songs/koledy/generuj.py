#!/usr/bin/env python3
"""Easy Christmas carols for a 37-key keyboard (Yamaha reface CS, MIDI 48-84).

Everything is in C major, one note at a time per hand: melody on the right, single root notes on
the left. The band behind them comes from ../zespol.py. Tunes are traditional and in the public
domain, the Polish ones follow the scores in the Polish Wikipedia articles.
"""
import re, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import zespol

ROOT = {"C": 48, "D": 50, "E": 52, "F": 53, "G": 55, "A": 57}
TRIAD = {"C": {0, 4, 7}, "F": {5, 9, 0}, "G": {7, 11, 2}}
STEP = dict(c=0, d=2, e=4, f=5, g=7, a=9, b=11)

def lily(text, shift):
    """LilyPond absolute pitches -> [(midi or None, beats)]"""
    out = []
    for n, acc, octv, d, dot in re.findall(r"([a-gr])(is|es|s)?('*)(\d+)(\.?)", text):
        beats = 4 / int(d) * (1.5 if dot else 1)
        p = None if n == "r" else 48 + STEP[n] + {"is": 1, "es": -1, "s": -1, "": 0}[acc] + 12 * len(octv) + shift
        out.append((p, beats))
    return out

def simple(text):
    """'E4:2 r:1' (C4 = 60, default 1 beat)"""
    out = []
    for tok in text.replace("|", " ").split():
        n, _, d = tok.partition(":")
        out.append((None if n == "r" else 12 * (int(n[-1]) + 1) + STEP[n[0].lower()], float(d or 1)))
    return out

def harmonise(mel, bar, pickup=0):
    """Pick C, F or G for each bar by how well it fits the melody."""
    total = sum(d for _, d in mel); chords = [(None, pickup)] if pickup else []; t = pickup
    while t < total - 1e-6:
        score = dict(C=.3, F=0, G=.1); pos = 0
        for p, d in mel:
            ov = min(pos + d, t + bar) - max(pos, t)
            if p is not None and ov > 0:
                for c in TRIAD:
                    if p % 12 in TRIAD[c]: score[c] += ov + (.5 if abs(pos - t) < 1e-6 else 0)
            pos += d
        chords.append((max(score, key=score.get), bar)); t += bar
    chords[-1] = ("C", bar)
    # cadence: a second-to-last bar with a D or B in it resolves better from G
    pos = 0
    for p, d in mel:
        if p is not None and p % 12 in (2, 11) and total - 2 * bar - 1e-6 <= pos < total - bar - 1e-6: chords[-2] = ("G", bar)
        pos += d
    return chords

def notes(seq, vel):
    """[(pitch or None, beats)] -> [(start, length, pitch, velocity)]"""
    t, out = 0, []
    for p, d in seq:
        if p is not None: out.append((t, d, p, vel))
        t += d
    return out

# Suggested sound of the reface CS, by its id in neothesia/src/reface_cs.rs. sm-* are the ones from Yamaha Soundmondo.
SOUND = {"00-1": "robot", "00-2": "sm-110108", "00-3": "sm-98135", "00-4": "sm-18359", "00-5": "sm-129557", "00-6": "rocket", "00-7": "sm-69865",
         "01 J": "sm-10197", "02 P": "sm-3705", "03 L": "sm-21668", "04 C": "sm-71989", "05 W": "sm-35633", "06 G": "sm-91006",
         "07 W": "sm-53394", "08 D": "sm-105983", "09 J": "giant"}

# Rhythm of the band, "sleigh" unless said otherwise
STYLE = {"00-1": "disco", "00-2": "soft", "00-3": "rock", "00-4": "soft", "00-5": "soft", "00-6": "rock", "00-7": "soft",
         "01 J": "sleigh", "03 L": "soft", "04 C": "soft", "07 W": "sleigh", "09 J": "rock"}

TITLES = {"00-3": "Trzy klawisze", "00-4": "Wlazł kotek na płotek", "00-6": "Oda do radości", "00-7": "Gwiazdka", "02 P": "Przybieżeli do Betlejem",
          "03 L": "Lulajże Jezuniu", "05 W": "Wśród nocnej ciszy", "06 G": "Gdy śliczna Panna"}

def tags(name):
    out = {"group": "1 Rozgrzewka" if name.startswith("00") else "2 Kolędy"}
    if name[:4] in TITLES: out["title"] = TITLES[name[:4]]
    return out

def save(name, bpm, bar, mel, chords):
    a, b = sum(d for _, d in mel), sum(d for _, d in chords)
    assert abs(a - b) < 1e-6, (name, a, b)
    left = [(ROOT[c] if c else None, d) for c, d in chords]
    t, harmony = 0, []
    for c, d in chords:
        if c: harmony.append((t, d, ROOT[c] % 12, False))
        t += d
    style = STYLE.get(name[:4], "sleigh"); slow = style == "soft"; pickup = harmony[0][0]
    band = [(0, "Bas", 32 if slow else 33, zespol.bass(harmony, "slow" if slow else style)),
            (0, "Akordy", 48 if slow else 24, zespol.comp(harmony, "pad" if slow else "strum")),
            (1, "Perkusja", None, zespol.drums(a, bar, style, pickup)),
            (2, "Dzwonki", 9, zespol.bells(harmony)),
            (2, "Smyczki", 48, zespol.comp(harmony, "pad", 72))]
    zespol.write(Path(__file__).with_name(name + ".mid"), bpm, bar,
                 [("Prawa reka", notes(mel, 90)), ("Lewa reka", notes(left, 60))], band, SOUND[name[:4].strip()], tags(name))
    ps = [p for p, _ in mel if p]
    print(f"{name:34} {bpm:3} bpm  melodia {min(ps)}-{max(ps)}  czarne: {sum(p % 12 in (1,3,6,8,10) for p in ps)}  "
          + " ".join(c or "-" for c, _ in chords))

def ch(s, bar): return [(c.split(":")[0].replace("-", "") or None, float(c.split(":")[1]) if ":" in c else bar) for c in s.split()]

# Warm-up: one, three and five neighbouring keys, slow
save("00-1 Jeden klawisz", 70, 4, simple("""
 C4 C4 C4:2 | C4 C4 C4:2 | C4 C4 C4 C4 | C4:4 | C4 C4 C4:2 | C4 C4 C4:2 | C4 C4 C4 C4 | C4:4"""), ch("C F C C C F G C", 4))
save("00-2 Do re mi - schodki", 60, 4, simple("""
 C4:2 D4:2 | E4:4 | C4:2 D4:2 | E4:4 | E4:2 F4:2 | G4:4 | G4:2 F4:2 | E4:4 | C4 D4 E4 F4 | G4:4 | G4 F4 E4 D4 | C4:4"""), ch("C C C C C C G C C G G C", 4))
save("00-3 Trzy klawisze (Hot Cross Buns)", 70, 4, simple("""
 E4 D4 C4:2 | E4 D4 C4:2 | C4 C4 C4 C4 | D4 D4 D4 D4 | E4 D4 C4:2 | E4 D4 C4:2 | C4 C4 D4 D4 | E4 D4 C4:2"""), ch("C C C G C C C C", 4))
save("00-4 Wlazl kotek na plotek", 60, 3, simple("""
 G4 E4 E4 | F4 D4 D4 | C4 E4 G4 | G4:3 | G4 E4 E4 | F4 D4 D4 | C4 E4 C4 | C4:3"""), ch("C G C C C G C C", 3))
save("00-5 Mary Had a Little Lamb", 75, 4, simple("""
 E4 D4 C4 D4 | E4 E4 E4:2 | D4 D4 D4:2 | E4 G4 G4:2 | E4 D4 C4 D4 | E4 E4 E4 E4 | D4 D4 E4 D4 | C4:4"""), ch("C C G C C C G C", 4))
save("00-6 Oda do radosci", 75, 4, simple("""
 E4 E4 F4 G4 | G4 F4 E4 D4 | C4 C4 D4 E4 | E4:1.5 D4:.5 D4:2 | E4 E4 F4 G4 | G4 F4 E4 D4 | C4 C4 D4 E4 | D4:1.5 C4:.5 C4:2"""), ch("C G C G C G C C", 4))
save("00-7 Gwiazdka (Twinkle)", 75, 4, simple("""
 C4 C4 G4 G4 | A4 A4 G4:2 | F4 F4 E4 E4 | D4 D4 C4:2 | G4 G4 F4 F4 | E4 E4 D4:2 | G4 G4 F4 F4 | E4 E4 D4:2
 C4 C4 G4 G4 | A4 A4 G4:2 | F4 F4 E4 E4 | D4 D4 C4:2"""), ch("C F F G C C C G C F F G", 4))

save("01 Jingle Bells", 90, 4, simple("""
 E4 E4 E4:2 | E4 E4 E4:2 | E4 G4 C4:1.5 D4:.5 | E4:4 | F4 F4 F4:1.5 F4:.5 | F4 E4 E4 E4:.5 E4:.5 | E4 D4 D4 E4 | D4:2 G4:2
 E4 E4 E4:2 | E4 E4 E4:2 | E4 G4 C4:1.5 D4:.5 | E4:4 | F4 F4 F4:1.5 F4:.5 | F4 E4 E4 E4:.5 E4:.5 | G4 G4 F4 D4 | C4:4"""),
 ch("C C C C F C G G C C C C F C G C", 4))

m = lily("""es'8 d'8 es'8 f'8 g'8 f'8 g'8 as'8 bes'4 c''4 bes'2 es'8 d'8 es'8 f'8 g'8 f'8 g'8 as'8 bes'4 c''4 bes'2""", -3)
r = lily("""es''4 bes'8 bes'8 c''8 bes'8 as'8 g'8 as'4 as'8 as'8 bes'8 as'8 g'8 f'8 g'4 as'4 bes'2 g'4 f'4 es'2""", -3)
save("02 Przybiezeli do Betlejem", 75, 2, m + r + r, harmonise(m + r + r, 2))

a = lily("a'4 a'4 a'4 bes'4 bes'4. a'8 g'4 g'4 g'4 bes'4 a'4 r4 f'4 f'4 f'4 g'4 g'4. f'8 e'4 d'4 e'4 g'4 f'4 r4", 7)
b = lily("c''4 c''4 c''4 d''4 d''4. c''8 bes'4 bes'4 d''4 d''4 c''4 r4 a'4 a'4 a'4 bes'4 bes'4. a'8 g'4 c''4. bes'8 bes'4 a'4 r4", 7)
save("03 Lulajze Jezuniu", 75, 3, a + b + b, harmonise(a + b + b, 3))

save("04 Cicha noc", 80, 3, simple("""
 G4:1.5 A4:.5 G4 | E4:3 | G4:1.5 A4:.5 G4 | E4:3 | D5:2 D5 | B4:3 | C5:2 C5 | G4:3
 A4:2 A4 | C5:1.5 B4:.5 A4 | G4:1.5 A4:.5 G4 | E4:3 | A4:2 A4 | C5:1.5 B4:.5 A4 | G4:1.5 A4:.5 G4 | E4:3
 D5:2 D5 | F5:1.5 D5:.5 B4 | C5:3 | E5:3 | C5 G4 E4 | G4:1.5 F4:.5 D4 | C4:3 | C4:2 r"""),
 ch("C C C C G G C C F F C C F F C C G G C C C G C C", 3))

a = lily("bes'4 c''8 a'8 bes'4 f'4 d''8 d''8 es''8 c''8 d''4 r4", 2)
b = lily("bes'8 d''8 bes'8 d''8 es''8. c''16 a'8 f'8 bes'8 d''8 bes'8 d''8 es''8. c''16 a'8 f'8 bes'8 bes'8 c''8 c''8 bes'4 r4", 2)
save("05 Wsrod nocnej ciszy", 65, 2, a + a + b + b, harmonise(a + a + b + b, 2))

a = lily("d'4 e'8 fis'8 g'4 g'4 a'8 c''8 b'8 a'8 a'4 g'4", 5)
b = lily("b'8 a'8 b'8 g'8 a'2 fis'8 a'8 g'8 fis'8 e'4 d'4 b'8 a'8 b'8 g'8 c''2 b'8 d''8 c''8 b'8 a'4 g'4", 5)
save("06 Gdy sliczna Panna", 65, 4, a + a + b, harmonise(a + a + b, 2))

save("07 We Wish You a Merry Christmas", 110, 3, simple("""
 G4 | C5 C5:.5 D5:.5 C5:.5 B4:.5 | A4 A4 A4 | D5 D5:.5 E5:.5 D5:.5 C5:.5 | B4 G4 G4 | E5 E5:.5 F5:.5 E5:.5 D5:.5 | C5 A4 G4:.5 G4:.5 | A4 D5 B4 | C5:2
 G4 | C5 C5 C5 | B4:2 B4 | C5 B4 A4 | G4:2 D5 | E5 D5 C5 | G5 G4 G4:.5 G4:.5 | A4 D5 B4 | C5:2"""),
 ch("-:1 C F D G E A G C C G A G C C G C:2", 3))

a = lily("g'4 g'8 d'8 g'8 a'8 b'4 b'8 a'8 b'8 c''8 d''8 e''8 d''4 c''4 b'4 a'4 r4", 5)
b = lily("""d''4 d''8 c''8 b'8 a'8 g'4 g'8 d'8 g'8 b'8 d''4 d''8 c''8 b'8 a'8 g'4 g'8 d'8 g'8 b'8 c''8 e''8 d''8 c''8 b'8 c''8
 c''8 e''8 d''8 c''8 b'8 c''8 d''8 d''8 e''4 d''4 c''4 b'4 a'4 g'2 r4""", 5)
save("08 Dzisiaj w Betlejem", 85, 3, a + a + b + b, harmonise(a + a + b + b, 3))

save("09 Joy to the World", 85, 4, simple("""
 C5:2 B4:1.5 A4:.5 | G4:3 F4 | E4:2 D4:2 | C4:3 G4 | A4:3 A4 | B4:3 B4 | C5:3 C5 | C5 B4 A4 G4 | G4:1.5 F4:.5 E4 C5 | C5 B4 A4 G4
 G4:1.5 F4:.5 E4 E4 | E4 E4 E4 E4:.5 F4:.5 | G4:3 F4:.5 E4:.5 | D4 D4 D4 D4:.5 E4:.5 | F4:3 E4:.5 D4:.5 | C4 C5:2 A4 | G4:1.5 F4:.5 E4 F4 | E4:2 D4:2 | C4:4"""),
 ch("C C C:2 G:2 C F G C C C C C C C G G C C C:2 G:2 C", 4))
