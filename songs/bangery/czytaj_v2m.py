"""Notes of Farbrausch V2 synthesizer files"""
import struct
def read(path):
    """[(start, length, pitch, velocity, channel, program)] in beats, [(beat, bpm)]"""
    d = open(path, "rb").read(); u = lambda o: struct.unpack_from("<I", d, o)[0]
    div, gn, o = u(0), u(8), 12
    def times(p, n):
        t, out = 0, []
        for i in range(n): t += d[p + i] | d[p + n + i] << 8 | d[p + 2 * n + i] << 16; out.append(t / div)
        return out
    tempo = [(t, 60e6 / u(o + 3 * gn + 4 * i)) for i, t in enumerate(times(o, gn))]; o += 10 * gn
    notes = []
    for ch in range(16):
        n = u(o); o += 4
        if not n: continue
        nt = times(o, n); key = vel = 0; ev = []
        for i in range(n):
            key = key + d[o + 3 * n + i] & 255; vel = vel + d[o + 4 * n + i] & 255; ev.append((nt[i], key, vel))
        o += 5 * n
        pn = u(o); o += 4; pt = times(o, pn); pg = 0; ps = []
        for i in range(pn): pg = pg + d[o + 3 * pn + i] & 255; ps.append((pt[i], pg))
        o += 4 * pn
        bn = u(o); o += 4 + 5 * bn
        for _ in range(7): cn = u(o); o += 4 + 4 * cn
        on = {}
        for t, k, v in ev:
            if k in on:
                t0, v0 = on.pop(k); prog = next((p for a, p in reversed(ps) if a <= t0), 0)
                notes.append((t0, t - t0, k, v0, ch, prog))
            if v: on[k] = (t, v)
    return sorted(notes), tempo
