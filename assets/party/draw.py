#!/usr/bin/env python3
"""Draws the party stage crew (original characters) and renders it with rsvg-convert."""
import subprocess
from pathlib import Path
HERE = Path(__file__).parent
INK = "#1b1436"

def svg(name, body):
    s = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512"><g stroke="{INK}" stroke-width="9" stroke-linejoin="round" stroke-linecap="round">{body}</g></svg>'
    subprocess.run(["rsvg-convert", "-w", "512", "-h", "512", "-o", HERE / f"{name}.png"], input=s.encode(), check=True)

def p(d, fill="none", **k):
    k = "".join(f' {a.replace("_", "-")}="{v}"' for a, v in k.items())
    return f'<path d="{d}" fill="{fill}"{k}/>'
def e(x, y, rx, ry, fill, **k):
    k = "".join(f' {a.replace("_", "-")}="{v}"' for a, v in k.items())
    return f'<ellipse cx="{x}" cy="{y}" rx="{rx}" ry="{ry}" fill="{fill}"{k}/>'
def limb(d, colour, w=30):
    return p(d, stroke_width=w + 16) + p(d, stroke=colour, stroke_width=w)

def eyes(x1, x2, y, r, happy):
    if happy:
        return "".join(p(f"M{x-r} {y+6} Q{x} {y-r*1.5} {x+r} {y+6}", stroke_width=12) for x in (x1, x2))
    return "".join(e(x, y, r * .85, r * 1.15, "#fff") + e(x + 4, y + 4, r * .45, r * .65, INK, stroke="none")
                   + e(x + 9, y - 6, r * .18, r * .2, "#fff", stroke="none") for x in (x1, x2))

def zipek(happy):
    fur, light, scarf, boot = "#36d9b4", "#eafff6", "#ff3d8b", "#ffb52e"
    b = p("M232 130 C150 110 70 60 58 16 C120 8 230 50 270 112Z", fur) + p("M222 108 C170 90 115 58 94 34 C140 38 205 68 240 100Z", "#ffb3cf", stroke_width=0)
    b += p("M280 122 C240 60 200 20 222 4 C275 4 322 60 326 118Z", fur) + p("M292 104 C268 62 244 34 246 24 C276 32 302 70 308 104Z", "#ffb3cf", stroke_width=0)
    b += p("M224 268 C150 252 110 306 28 270 C46 316 20 328 34 352 C110 372 150 318 232 304Z", scarf)
    if happy:
        b += limb("M206 312 Q130 300 112 222", fur) + limb("M318 312 Q400 296 414 214", fur)
        b += e(110, 212, 25, 25, "#fff") + e(416, 204, 25, 25, "#fff")
        b += limb("M232 390 Q196 420 170 408", fur) + limb("M292 390 Q330 424 352 404", fur)
        b += p("M190 380 Q124 372 112 420 Q132 452 192 434Z", boot) + p("M334 376 Q404 366 418 412 Q400 450 338 432Z", boot)
    else:
        b += limb("M206 312 Q164 340 190 372", fur) + limb("M318 312 Q362 336 338 370", fur)
        b += e(196, 374, 23, 23, "#fff") + e(334, 372, 23, 23, "#fff")
        b += limb("M234 390 L226 446", fur) + limb("M290 390 L298 446", fur)
        b += p("M250 440 L250 484 L160 484 Q158 446 206 440Z", boot) + p("M274 440 L274 484 L372 484 Q370 446 322 440Z", boot)
    b += e(262, 340, 68, 74, fur) + e(262, 354, 43, 50, light, stroke_width=0)
    b += p("M196 280 Q262 322 330 280 L334 300 Q262 346 194 302Z", scarf)
    b += e(268, 198, 100, 92, fur) + e(276, 232, 66, 48, light, stroke_width=0)
    b += eyes(238, 306, 194, 25, happy)
    b += e(274, 224, 13, 9, "#ff6f9f", stroke_width=6)
    if happy: b += p("M236 238 Q274 254 314 238 Q306 284 274 284 Q242 284 236 238Z", "#7a1646") + p("M258 246 h32 v15 h-32Z", "#fff", stroke_width=4)
    else: b += p("M246 244 Q274 264 304 244")
    b += p("M170 164 Q268 96 366 164", stroke_width=26) + p("M170 164 Q268 96 366 164", stroke="#5b45c9", stroke_width=13)
    for x in (230, 306): b += e(x, 132, 37, 29, "#ff8a1f") + e(x, 132, 24, 18, "#9ff0ff", stroke_width=5) + p(f"M{x-11} 134 L{x+2} 121", stroke="#fff", stroke_width=6)
    svg("zipek_" + ("cheer" if happy else "idle"), b)

def bum(happy):
    fur, light = "#8d5cf0", "#e2d2ff"
    b = "".join(e(x, 150, 38, 38, fur) + e(x, 150, 19, 19, "#ffb3cf", stroke_width=0) for x in (164, 348))
    b += e(190, 462, 52, 28, fur) + e(322, 462, 52, 28, fur) + e(256, 344, 128, 118, fur)
    b += e(256, 200, 116, 98, fur) + e(256, 236, 52, 38, light, stroke_width=0) + eyes(210, 302, 194, 24, happy) + e(256, 220, 20, 13, INK)
    b += p("M214 246 Q256 262 298 246 Q288 290 256 290 Q224 290 214 246Z", "#7a1646") if happy else p("M230 248 Q256 266 282 248")
    b += p("M156 326 L164 428 Q256 466 348 428 L356 326Z", "#ff4f5e") + p("M166 340 L206 440 L256 346 L306 440 L346 340", stroke="#ffe27a", stroke_width=8) + e(256, 326, 100, 27, "#fff6df")
    hands = ((92, 226, 178, 118), (420, 226, 334, 118)) if happy else ((158, 306, 224, 322), (354, 306, 288, 322))
    for (hx, hy, sx, sy), x0 in zip(hands, (142, 370)):
        tip = (hx + (30 if x0 < 256 else -30), hy - 96) if happy else (sx, sy)
        b += p(f"M{hx} {hy} L{tip[0]} {tip[1]}", stroke_width=20) + p(f"M{hx} {hy} L{tip[0]} {tip[1]}", stroke="#ffcf87", stroke_width=9) + e(*tip, 13, 13, "#ffcf87", stroke_width=6)
        b += limb(f"M{x0} 306 Q{(x0+hx)/2+(-26 if x0<256 else 26)} {(306+hy)/2+20} {hx} {hy}", fur, 38)
    b += p("M160 128 Q196 30 330 34 Q392 40 414 96 Q360 78 350 130 Q256 92 160 128Z", "#ff3d5e") + e(416, 104, 23, 23, "#fff") + p("M152 134 Q256 86 360 134", stroke_width=44) + p("M152 134 Q256 86 360 134", stroke="#fff", stroke_width=28)
    svg("bum_" + ("cheer" if happy else "idle"), b)

def nutka(happy):
    f, wing = "#ffd83d", "#ff9d2e"
    b = p("M222 424 l-14 52 m-24 4 l24 -4 l22 10 M290 424 l14 52 m-22 10 l22 -10 l24 4", stroke="#ff7a1f", stroke_width=13)
    if happy: b += p("M146 280 C70 262 34 190 44 122 C86 150 110 146 172 220Z", wing) + p("M366 280 C442 262 478 190 468 122 C426 150 402 146 340 220Z", wing)
    b += p("M236 112 Q206 52 232 34 Q250 60 256 104 Q262 40 296 28 Q306 66 278 112Z", wing)
    b += e(256, 272, 148, 160, f) + e(256, 338, 90, 82, "#fff4bd", stroke_width=0)
    if not happy: b += p("M116 270 Q70 340 128 382 Q172 350 164 288Z", wing) + p("M396 270 Q442 340 384 382 Q340 350 348 288Z", wing)
    b += eyes(204, 308, 230, 29, happy) + e(162, 276, 21, 13, "#ff9aa8", stroke_width=0) + e(350, 276, 21, 13, "#ff9aa8", stroke_width=0)
    b += (p("M218 268 Q256 236 294 268 L256 286Z", "#ff7a1f") + p("M224 276 L256 326 L288 276 L256 288Z", "#d9402b")) if happy else p("M218 270 Q256 242 294 270 L256 302Z", "#ff7a1f")
    b += p("M112 236 Q112 96 256 96 Q400 96 400 236", stroke_width=32) + p("M112 236 Q112 96 256 96 Q400 96 400 236", stroke="#2ec5ff", stroke_width=16)
    for x in (106, 406): b += f'<rect x="{x-24}" y="204" width="48" height="84" rx="21" fill="#2ec5ff"/>'
    svg("nutka_" + ("cheer" if happy else "idle"), b)

def falsz(laugh):
    wood, dark, metal = "#a3532d", "#6d2f1c", "#c9d3e6"
    b = "".join(e(x, y, rx, ry, "#54507e") for x, y, rx, ry in ((130, 432, 66, 44), (382, 432, 66, 44), (200, 446, 74, 50), (312, 446, 74, 50)))
    b += p("M196 474 l-22 28 h24 l-12 10 M330 474 l-22 28 h24 l-12 10", stroke="#ffe23d", stroke_width=10)
    b += limb("M160 300 Q84 288 70 " + ("196" if laugh else "350"), metal, 14) + limb("M352 300 Q428 288 442 " + ("196" if laugh else "350"), metal, 14)
    for x in (70, 442):
        y = 176 if laugh else 366
        b += e(x, y, 24, 24, "#ff4d4d")
    b += p("M200 84 L312 84 L380 420 L132 420Z", wood) + p("M190 90 Q256 44 322 90Z", dark) + p("M214 120 L298 120 L318 218 L194 218Z", "#fff0cf")
    b += p("M256 214 L" + ("332 40" if laugh else "196 34"), stroke=metal, stroke_width=11) + e(*((311, 88) if laugh else (212, 80)), 20, 16, "#ffcc33")
    b += e(214, 262, 28, 30, "#f6ffd9") + e(298, 262, 36, 38, "#d8fff0") + e(298, 262, 36, 38, "none", stroke="#ffcc33", stroke_width=7) + p("M330 284 Q352 330 336 372", stroke="#ffcc33", stroke_width=5)
    b += e(220, 268, 10, 13, "#c4162e", stroke_width=0) + e(292, 268, 12, 15, "#c4162e", stroke_width=0)
    b += p("M178 222 L238 244 M340 212 L270 240", stroke_width=17)
    b += (p("M186 322 Q256 338 330 322 Q318 398 256 398 Q196 398 186 322Z", "#3a0b1d") + p("M206 330 l14 22 l14 -19 l14 20 l14 -20 l14 19 l16 -22", "#fff", stroke_width=5)) if laugh else p("M196 362 Q256 322 318 362", stroke_width=13)
    svg("falsz_" + ("laugh" if laugh else "grump"), b)

for pose in (False, True):
    zipek(pose); bum(pose); nutka(pose); falsz(pose)
