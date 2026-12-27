"""Backing band for the songs: bass, chords, drums and bells made from chords.

A tune is a list of (start, length, pitch) in beats. Chords are (start, length, root 0-11, minor).
Tracks of the band are named "band:N ...", where N says how well one has to play to hear them:
0 always, 1 after a few good notes, 2 when it goes really well. Neothesia plays them, but does not
show them, so they may use any notes.
"""
import struct
from pathlib import Path

TPQ = 480
LO, HI = 48, 84
DRUMS = 9
KICK, STICK, SNARE, CLAP, HAT, OPEN_HAT, CRASH, TAMB, SHAKER, SLEIGH, TAIKO = 36, 37, 38, 39, 42, 46, 49, 54, 70, 83, 41


# --- MIDI files ---------------------------------------------------------------------------------

def vlq(n):
    b = [n & 127]
    while n := n >> 7:
        b.append(n & 127 | 128)
    return bytes(reversed(b))


def text(kind, s):
    return b"\0\xff" + bytes([kind]) + vlq(len(s.encode())) + s.encode()


def track(name, events, sound=None):
    """events: (tick, order, message)"""
    data = text(3, name) + (text(4, "reface-cs:" + sound) if sound else b"")
    last = 0
    for t, _, msg in sorted(events, key=lambda e: e[:2]):
        data += vlq(t - last) + msg
        last = t
    data += b"\0\xff\x2f\0"
    return b"MTrk" + struct.pack(">I", len(data)) + data


def note_events(notes, ch, gap=60):
    """notes: (start, length, pitch, velocity)"""
    ev, busy = [], {}
    for t, d, p, v in sorted(notes):
        a, n = round(t * TPQ), max(20, round(d * TPQ))
        # The same key can not be pressed twice
        if p in busy and busy[p][0] > a:
            i = busy[p][1]
            ev[i] = (a, 0, ev[i][2])
        busy[p] = (a + n - min(gap, n // 4), len(ev) + 1)
        ev += [(a, 1, bytes([0x90 | ch, p, max(1, min(127, round(v)))])),
               (a + n - min(gap, n // 4), 0, bytes([0x80 | ch, p, 0]))]
    return ev


def write(path, bpm, bar, tunes, band, sound, tags={}):
    """tunes: [(track name, notes)], band: [(tier, name, program or None for drums, notes)],
    tags: group (the number is only for sorting), title and stage, see library.rs and DemoStyle in Neothesia"""
    meta = [(0, 0, b"\xff\x51\x03" + round(60e6 / bpm).to_bytes(3, "big")),
            (0, 0, bytes([0xff, 0x58, 4, round(bar), 2, 24, 8]))]
    # Without the leading zero, which is the delta time
    meta += [(0, 1, text(1, f"{key}:{value}")[1:]) for key, value in tags.items()]
    tracks = [track(Path(path).stem, meta)]
    for i, (name, notes) in enumerate(tunes):
        assert all(LO <= n[2] <= HI for n in notes), (path, name)
        tracks.append(track(name, note_events(notes, i), sound if i == 0 else None))
    ch = len(tunes)
    for tier, name, program, notes in band:
        if not notes:
            continue
        if program is None:
            c, ev = DRUMS, []
        else:
            ch += ch == DRUMS
            c, ev = ch, [(0, 0, bytes([0xc0 | ch, program]))]
            ch += 1
            assert c < 15, "too many channels"
        tracks.append(track(f"band:{tier} {name}", ev + note_events(notes, c, 10)))
    Path(path).write_bytes(b"MThd" + struct.pack(">IHHH", 6, 1, len(tracks), TPQ) + b"".join(tracks))


# --- Harmony ------------------------------------------------------------------------------------

def find_chords(notes, length, step, bass=(), penalty=.6):
    """The best major or minor chord for every `step` beats. notes: (start, length, pitch, ...)"""
    out, last = [], None
    # Chords made of notes that the song uses a lot are more likely
    used = [0.0] * 12
    for n in [*notes, *bass]:
        used[n[2] % 12] += n[1]
    used = [min(1, u / (max(used) or 1) * 4) for u in used]
    t = 0
    while t < length - 1e-6:
        weight = [0.0] * 12
        first = min((n for n in bass if n[0] + n[1] > t + .1 and n[0] < t + step - .1), default=None, key=lambda n: (max(n[0], t), n[2]))
        for src in (notes, bass):
            for n in src:
                ov = min(n[0] + n[1], t + step) - max(n[0], t)
                if ov > 0:
                    weight[n[2] % 12] += ov
        total = sum(weight) or 1
        best = None
        for root in range(12):
            for minor in (False, True):
                tones = (root, (root + (3 if minor else 4)) % 12, (root + 7) % 12)
                s = sum(w if i in tones else -penalty * w for i, w in enumerate(weight)) / total
                s += .35 * min(used[x] for x in tones) + (.02 if last == (root, minor) else 0)
                if first:
                    s += .4 if first[2] % 12 == root else .15 if first[2] % 12 in tones else 0
                if best is None or s > best[0]:
                    best = (s, root, minor)
        if sum(weight) == 0 and last:
            best = (0, *last)
        last = best[1:]
        out.append((t, min(step, length - t), *last))
        t += step
    return out


def voicing(root, minor, around=60):
    """Three notes of the chord, as close to `around` as possible"""
    tones = (root, root + (3 if minor else 4), root + 7)
    return sorted(min((p for p in range(24, 100) if p % 12 == t % 12), key=lambda p: (abs(p - around), p)) for t in tones)


# --- Band ---------------------------------------------------------------------------------------

def drums(length, bar, style, start=0):
    """start: length of the pickup"""
    kick, back, soft = [], [], []
    t = start
    n = 0
    while t < length - 1e-6:
        hits = {
            # Lullabies and first songs
            "soft": {3: ([0], [], [1, 2]), 4: ([0, 2], [], [1, 3]), 2: ([0], [], [1])},
            "sleigh": {3: ([0], [2], [0, 1, 2]), 4: ([0, 2], [1, 3], [0, .5, 1, 1.5, 2, 2.5, 3, 3.5]), 2: ([0], [1], [0, .5, 1, 1.5])},
            "rock": {3: ([0], [1, 2], [0, .5, 1, 1.5, 2, 2.5]), 4: ([0, 1.5, 2], [1, 3], [i / 2 for i in range(8)]), 2: ([0], [1], [0, .5, 1, 1.5])},
            "ballad": {3: ([0], [2], [0, 1, 2]), 4: ([0, 2.5], [2], [i / 2 for i in range(8)]), 2: ([0], [1], [0, .5, 1, 1.5])},
            "disco": {4: ([0, 1, 2, 3], [1, 3], [.5, 1.5, 2.5, 3.5])},
            "epic": {3: ([0, 1, 1.5, 2.5], [0], [0, .5, 1, 1.5, 2, 2.5]), 4: ([0, 1.5, 3], [0], [0, 1, 2, 3])},
        }[style][round(bar)]
        for x in hits[0]:
            kick.append((t + x, .2, TAIKO if style == "epic" else KICK, 88 if x == 0 else 70))
        for x in hits[1]:
            p = {"soft": STICK, "sleigh": STICK, "epic": CRASH if n % 4 == 0 else TAIKO, "ballad": STICK}.get(style, SNARE)
            back.append((t + x, .2, p, 62 if style in ("soft", "sleigh") else 78))
        for x in hits[2]:
            p = {"soft": SHAKER, "sleigh": SLEIGH, "epic": SNARE, "disco": OPEN_HAT}.get(style, HAT)
            soft.append((t + x, .2, p, (62 if x == int(x) else 44) * (.6 if style == "epic" else 1)))
        t += bar
        n += 1
    ok = lambda notes: [x for x in notes if x[0] < length - 1e-6]
    return ok(kick + back + soft)


def bass(chords, style, low=33):
    out = []
    for t, d, root, _ in chords:
        p = low + (root - low) % 12
        fifth = p + 7 if p + 7 < low + 14 else p - 5
        if style in ("rock", "disco"):
            x = 0
            while x < d - 1e-6:
                up = 12 if style == "disco" and x % 1 else 0
                out.append((t + x, min(.45, d - x), p + up, 84))
                x += .5
        elif d >= 3:
            out += [(t, d / 2 if d == 4 else 2, p, 86), (t + (d / 2 if d == 4 else 2), d - (d / 2 if d == 4 else 2), fifth, 74)]
        else:
            out.append((t, d, p, 84))
    return out


def comp(chords, style, around=62):
    """Chords: long ones, or strummed"""
    out = []
    for t, d, root, minor in chords:
        v = voicing(root, minor, around)
        if style == "pad":
            out += [(t, d, p, 60) for p in v]
        elif style == "strum":
            x = 0
            while x < d - 1e-6:
                for i, p in enumerate(v + [v[0] + 12]):
                    out.append((t + x + i * .02, .45, p, 66 if x % 2 == 0 else 50))
                x += 1 if x % 2 == 0 else .5
        elif style == "arp":
            x, i = 0, 0
            up = v + [v[0] + 12]
            seq = [up[0], up[1], up[2], up[3], up[2], up[1]]
            while x < d - 1e-6:
                out.append((t + x, .5, seq[i % len(seq)], 58))
                x += .5
                i += 1
    return out


def bells(chords, around=84):
    out = []
    for t, d, root, minor in chords:
        v = voicing(root, minor, around)
        x, i = 0, 0
        while x < d - 1e-6:
            out.append((t + x, 1, v[i % 3], 96 if x == 0 else 78))
            x += 1
            i += 1
    return out


# --- Making a tune fit the keyboard -------------------------------------------------------------

def best_shift(pitches, black=1.0):
    """Transposition with the fewest black keys that fits into the range"""
    def cost(s):
        p = [x + s for x in pitches]
        return (sum(not LO <= x <= HI for x in p) * 100 + black * sum(x % 12 in (1, 3, 6, 8, 10) for x in p)
                + abs((min(p) + max(p)) / 2 - 66) * len(p) * .01 + abs(s) * .001)
    return min(range(-30, 31), key=cost)


def single_line(notes, grid=.25, shortest=.25):
    """The highest note at a time, quantised"""
    at = {}
    for n in notes:
        t = round(n[0] / grid) * grid
        if t not in at or n[2] > at[t][2]:
            at[t] = (t, max(shortest, round(n[1] / grid) * grid), n[2])
    out = [at[t] for t in sorted(at)]
    return [(t, min(d, out[i + 1][0] - t) if i + 1 < len(out) else d, p) for i, (t, d, p) in enumerate(out)]


def easier(notes):
    """Leaves out short notes in between"""
    at = {round(n[0] * 4) for n in notes}
    out = [n for n in notes if round(n[0] * 4) % 2 == 0 or not at & {round(n[0] * 4) - 1, round(n[0] * 4) + 1}]
    return [(t, out[i + 1][0] - t if i + 1 < len(out) and out[i + 1][0] - t <= .5 else d, p) for i, (t, d, p) in enumerate(out)]
