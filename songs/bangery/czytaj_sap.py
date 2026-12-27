"""Notes of Atari 8-bit tunes, out of POKEY registers written by their own players"""
import math, subprocess, tempfile, pathlib
HERE = pathlib.Path(__file__).resolve().parent
_exe = None
def frames(path, song, seconds):
    global _exe
    if _exe is None:
        _exe = pathlib.Path(tempfile.mkdtemp()) / "pokey"
        subprocess.run(["cc", "-O2", "-w", "-o", str(_exe), str(HERE / "pokey.c")], check=True)
    out = subprocess.run([str(_exe), str(path), str(song), str(seconds)], capture_output=True, text=True).stdout
    return [list(map(int, l.split())) for l in out.splitlines()]
def voice(f, ch):
    """(pitch, volume, is it a tone) of the channel"""
    au, ac, ctl = f[ch * 2], f[ch * 2 + 1], f[8]
    vol, dist = ac & 15, ac >> 5
    if ac & 16: return None, vol, False
    joined = ctl & (16 if ch < 2 else 8)
    if joined and ch in (0, 2): return None, 0, False
    clk, add = (15700, 1) if ctl & 1 else (63337, 1)
    n = au
    if joined:
        n = au * 256 + f[ch * 2 - 2]
        if ctl & (64 if ch == 1 else 32): clk, add = 1773447, 7
    elif ch in (0, 2) and ctl & (64 if ch == 0 else 32): clk, add = 1773447, 4
    hz = clk / 2 / (n + add)
    if dist == 6: hz *= 2 / 15 if (n + add) % 3 and (n + add) % 5 else 2 / 5 if (n + add) % 5 else 2 / 3
    elif dist in (1, 3): hz *= 2 / 31
    elif dist in (0, 2, 4): return None, vol, False
    return 69 + 12 * math.log2(hz / 440), vol, True
def read(path, song=0, seconds=120):
    """[(start, length, pitch, volume, channel, tone)], in seconds; pitch of noise is None"""
    fr = frames(path, song, seconds); notes = []
    for ch in range(4):
        v = [voice(f, ch) for f in fr]; i = 0
        while i < len(v):
            p, vol, tone = v[i]
            if vol == 0: i += 1; continue
            j = i + 1; ps = [p]; last = vol
            while j < len(v):
                q, w, t = v[j]
                if w == 0 or w > last + 2: break
                last = w
                if t and ps[0] is not None and tone:
                    # Vibrato and arpeggios stay within a note, anything that lasts is a new one
                    if abs(q - ps[0]) > .7 and all(x[0] is not None and abs(x[0] - ps[0]) > .7 for x in v[j:j + 3]): break
                elif t != tone and all(x[2] != tone for x in v[j:j + 2]): break
                ps.append(q); j += 1
            good = sorted(x for x in ps if x is not None)
            notes.append((i / 50, (j - i) / 50, round(good[len(good) // 2]) if good else None, max(x[1] for x in v[i:j]), ch, tone))
            i = j
    return sorted(notes, key=lambda n: (n[0], n[4]))
