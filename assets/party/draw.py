#!/usr/bin/env python3
"""Draws the party stage crew (original characters) and renders it with rsvg-convert."""
import subprocess
from pathlib import Path
HERE = Path(__file__).parent
INK = "#1b1436"

NAMES = {False: "idle", True: "cheer"}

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

def zipek(happy, bare=False):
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
    if not bare: b += p("M170 164 Q268 96 366 164", stroke_width=26) + p("M170 164 Q268 96 366 164", stroke="#5b45c9", stroke_width=13)
    for x in () if bare else (230, 306): b += e(x, 132, 37, 29, "#ff8a1f") + e(x, 132, 24, 18, "#9ff0ff", stroke_width=5) + p(f"M{x-11} 134 L{x+2} 121", stroke="#fff", stroke_width=6)
    svg("zipek_" + bare * "bare_" + NAMES[happy], b)

def bum(happy, bare=False):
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
    if not bare: b += p("M160 128 Q196 30 330 34 Q392 40 414 96 Q360 78 350 130 Q256 92 160 128Z", "#ff3d5e") + e(416, 104, 23, 23, "#fff") + p("M152 134 Q256 86 360 134", stroke_width=44) + p("M152 134 Q256 86 360 134", stroke="#fff", stroke_width=28)
    svg("bum_" + bare * "bare_" + NAMES[happy], b)

def nutka(happy, bare=False):
    f, wing = "#ffd83d", "#ff9d2e"
    b = p("M222 424 l-14 52 m-24 4 l24 -4 l22 10 M290 424 l14 52 m-22 10 l22 -10 l24 4", stroke="#ff7a1f", stroke_width=13)
    if happy: b += p("M146 280 C70 262 34 190 44 122 C86 150 110 146 172 220Z", wing) + p("M366 280 C442 262 478 190 468 122 C426 150 402 146 340 220Z", wing)
    b += p("M236 112 Q206 52 232 34 Q250 60 256 104 Q262 40 296 28 Q306 66 278 112Z", wing)
    b += e(256, 272, 148, 160, f) + e(256, 338, 90, 82, "#fff4bd", stroke_width=0)
    if not happy: b += p("M116 270 Q70 340 128 382 Q172 350 164 288Z", wing) + p("M396 270 Q442 340 384 382 Q340 350 348 288Z", wing)
    b += eyes(204, 308, 230, 29, happy) + e(162, 276, 21, 13, "#ff9aa8", stroke_width=0) + e(350, 276, 21, 13, "#ff9aa8", stroke_width=0)
    b += (p("M218 268 Q256 236 294 268 L256 286Z", "#ff7a1f") + p("M224 276 L256 326 L288 276 L256 288Z", "#d9402b")) if happy else p("M218 270 Q256 242 294 270 L256 302Z", "#ff7a1f")
    if not bare: b += p("M112 236 Q112 96 256 96 Q400 96 400 236", stroke_width=32) + p("M112 236 Q112 96 256 96 Q400 96 400 236", stroke="#2ec5ff", stroke_width=16)
    for x in () if bare else (106, 406): b += f'<rect x="{x-24}" y="204" width="48" height="84" rx="21" fill="#2ec5ff"/>'
    svg("nutka_" + bare * "bare_" + NAMES[happy], b)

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

def kotek(happy):
    fur, light, dark = "#ffa24d", "#fff1dc", "#d96a1c"
    b = limb("M352 410 Q462 416 436 306" if happy else "M352 420 Q448 440 442 366", fur, 30)
    b += e(200, 468, 50, 26, light) + e(312, 468, 50, 26, light) + e(256, 366, 104, 104, fur) + e(256, 384, 62, 72, light, stroke_width=0)
    for x0, side in ((170, -1), (342, 1)):
        hand = (256 + side * 176, 226) if happy else (256 + side * 60, 382)
        b += limb(f"M{x0} 338 Q{256 + side * (150 if happy else 128)} {310 if happy else 372} {hand[0]} {hand[1]}", fur, 34) + e(*hand, 24, 24, light)
    b += p("M142 178 L132 62 L226 116Z", fur) + p("M370 178 L380 62 L286 116Z", fur) + p("M154 146 L150 90 L200 122Z", "#ffb3cf", stroke_width=0) + p("M358 146 L362 90 L312 122Z", "#ffb3cf", stroke_width=0)
    b += e(256, 200, 128, 104, fur) + p("M232 104 L240 138 M256 100 L256 140 M280 104 L272 138", stroke=dark, stroke_width=12)
    b += e(256, 246, 62, 42, light, stroke_width=0) + eyes(204, 308, 196, 27, happy)
    b += p("M242 226 L270 226 L256 242Z", "#ff6f9f", stroke_width=6)
    b += p("M210 252 Q256 270 302 252 Q292 298 256 298 Q220 298 210 252Z", "#7a1646") if happy else p("M226 254 Q242 268 256 248 Q270 268 286 254")
    b += p("M170 232 L104 220 M170 248 L106 256 M342 232 L408 220 M342 248 L406 256", stroke_width=6)
    b += p("M178 292 Q256 336 334 292", stroke_width=34) + p("M178 292 Q256 336 334 292", stroke="#36a3ff", stroke_width=18) + e(256, 326, 20, 20, "#ffd83d")
    svg("kotek_" + NAMES[happy], b)

def bit(happy):
    shell, dark, lamp = "#dfe8f7", "#8fa3c7", "#3df2ff"
    b = limb("M210 420 L206 456", dark, 24) + limb("M302 420 L306 456", dark, 24) + p("M160 486 Q160 446 206 446 Q250 446 250 486Z", "#ff5b8a") + p("M262 486 Q262 446 306 446 Q352 446 352 486Z", "#ff5b8a")
    for x0, side in ((168, -1), (344, 1)):
        hand = (256 + side * 178, 214) if happy else (256 + side * 146, 414)
        b += limb(f"M{x0} 334 Q{256 + side * 170} {330 if happy else 350} {hand[0]} {hand[1]}", dark, 22) + e(*hand, 27, 27, "#ff5b8a")
    b += f'<rect x="160" y="296" width="192" height="136" rx="34" fill="{shell}"/>'
    # Keyboard on the chest
    b += '<rect x="190" y="334" width="132" height="62" rx="8" fill="#fff"/>' + "".join(p(f"M{x} 336 V394", stroke_width=5) for x in (216, 242, 270, 296)) + "".join(f'<rect x="{x}" y="334" width="14" height="34" fill="{INK}" stroke="none"/>' for x in (209, 235, 289))
    b += p("M256 100 V62", stroke_width=12) + e(256, 50, 19, 19, "#ffd83d" if happy else "#ff5b8a")
    b += "".join(f'<rect x="{x}" y="166" width="38" height="74" rx="14" fill="{dark}"/>' for x in (104, 370))
    b += f'<rect x="126" y="100" width="260" height="196" rx="52" fill="{shell}"/><rect x="154" y="130" width="204" height="136" rx="34" fill="#1d2350"/>'
    if happy:
        b += "".join(p(f"M{x-24} 200 Q{x} 154 {x+24} 200", stroke=lamp, stroke_width=14) for x in (208, 304)) + p("M216 222 Q256 262 296 222Z", lamp, stroke=lamp, stroke_width=8)
    else:
        b += "".join(f'<rect x="{x-16}" y="164" width="32" height="46" rx="12" fill="{lamp}" stroke="none"/>' for x in (208, 304)) + p("M232 236 H280", stroke=lamp, stroke_width=10)
    svg("bit_" + NAMES[happy], b)

def dino(happy):
    skin, light, spike = "#5fce4a", "#e9ffc4", "#ff8a3d"
    b = p("M320 400 Q440 440 486 352 Q492 474 340 474Z", skin)
    b += "".join(p(f"M{x} {y} L{x+44} {y-24} L{x+22} {y+38}Z", spike) for x, y in ((352, 130), (368, 196), (356, 262), (358, 330)))
    b += e(200, 468, 54, 28, skin) + e(314, 468, 54, 28, skin) + e(256, 362, 112, 112, skin) + p("M190 316 Q256 292 322 316 L322 428 Q256 474 190 428Z", light, stroke_width=0)
    b += p("M194 346 Q256 330 318 346 M190 382 Q256 370 322 382 M196 418 Q256 410 316 418", stroke="#a5d982", stroke_width=6)
    b += e(262, 196, 122, 102, skin) + e(236, 244, 112, 60, skin) + e(236, 246, 98, 48, light, stroke_width=0)
    b += eyes(204, 304, 172, 28, happy) + e(204, 226, 6, 8, INK, stroke="none") + e(262, 226, 6, 8, INK, stroke="none")
    if happy: b += p("M150 246 Q236 268 322 246 Q314 306 236 306 Q160 306 150 246Z", "#7a1646") + p("M172 252 l12 20 l12 -17 M276 256 l12 19 l12 -23", "#fff", stroke_width=5)
    else: b += p("M156 254 Q236 288 318 252") + p("M182 264 l9 17 l10 -13", "#fff", stroke_width=5)
    for x0, side in ((176, -1), (338, 1)):
        hand = (256 + side * 158, 254 if side > 0 else 280) if happy else (256 + side * 66, 372)
        b += limb(f"M{x0} 338 Q{256 + side * 130} {330 if happy else 372} {hand[0]} {hand[1]}", skin, 28)
    svg("dino_" + NAMES[happy], b)

# Hats are drawn as if the top of the head was at (256, 400), and the head was 230 wide
def hats():
    svg("hat_party", p("M146 404 L256 90 L366 404 Q256 446 146 404Z", "#ff4f9a") + p("M178 312 Q256 350 334 312 L316 262 Q256 292 196 262Z", "#ffe23d", stroke_width=6) + p("M214 208 Q256 230 298 208 L282 162 Q256 176 230 162Z", "#3dd6ff", stroke_width=6) + "".join(e(256 + x, 84 + y, 21, 21, c) for x, y, c in ((-24, 0, "#ffe23d"), (24, 0, "#3dd6ff"), (0, -22, "#fff"), (0, 16, "#7dff6b"))))
    svg("hat_cowboy", p("M20 372 Q60 312 150 356 Q256 396 362 356 Q452 312 492 372 Q440 456 256 456 Q72 456 20 372Z", "#a8632b") + p("M146 372 Q150 190 200 196 Q256 236 312 196 Q362 190 366 372 Q256 420 146 372Z", "#c47a38") + p("M146 372 Q256 420 366 372 L364 330 Q256 376 148 330Z", "#5b2f17", stroke_width=6) + e(256, 372, 24, 22, "#ffd83d"))
    svg("hat_crown", p("M126 410 L108 212 L186 296 L256 170 L326 296 L404 212 L386 410 Q256 446 126 410Z", "#ffcf33") + "".join(e(x, y, 19, 19, "#ff4f5e") for x, y in ((108, 206), (256, 162), (404, 206))) + p("M126 410 Q256 446 386 410 L382 368 Q256 404 130 368Z", "#ffe88a", stroke_width=6) + e(256, 392, 21, 17, "#36a3ff", stroke_width=6) + e(180, 384, 15, 14, "#ff4f9a", stroke_width=6) + e(332, 384, 15, 14, "#5fce4a", stroke_width=6))
    star = lambda x, y, r: p("M" + " L".join(f"{x + (r if i % 2 == 0 else r * .45) * __import__('math').sin(i * .6283):.0f} {y - (r if i % 2 == 0 else r * .45) * __import__('math').cos(i * .6283):.0f}" for i in range(10)) + "Z", "#ffe23d", stroke_width=5)
    svg("hat_wizard", p("M150 392 Q190 190 214 120 Q240 40 352 52 Q300 84 306 150 Q316 260 362 392Z", "#5b3fd1") + e(256, 404, 206, 44, "#7657ee") + p("M156 372 Q256 408 356 372 L350 334 Q256 366 164 334Z", "#ffcf33", stroke_width=6) + star(232, 270, 30) + star(286, 196, 22) + star(248, 136, 15))
    svg("hat_cap", p("M128 400 Q128 216 256 216 Q384 216 384 400 Q256 440 128 400Z", "#ff3d5e") + p("M256 216 V414 M180 240 Q170 320 180 408 M332 240 Q342 320 332 408", stroke_width=6) + e(256, 214, 18, 13, "#fff") + p("M130 398 Q256 352 382 398 Q470 412 488 452 Q380 432 256 440 Q180 440 130 398Z", "#c4203f") + e(256, 312, 44, 40, "#fff") + p("M246 334 V292 L276 286 V326", stroke_width=9) + e(238, 334, 11, 9, INK) + e(268, 326, 11, 9, INK))
    svg("hat_cosmo", p("M136 420 Q92 180 256 172 Q420 180 376 420 Q256 462 136 420Z", "#eef3ff") + p("M160 414 Q150 292 256 288 Q362 292 352 414 Q256 446 160 414Z", "#ffb52e") + p("M184 392 Q184 324 238 316", stroke="#fff", stroke_width=14) + e(120, 356, 24, 40, "#ff4f5e") + e(392, 356, 24, 40, "#ff4f5e") + p("M330 200 L364 116", stroke_width=11) + e(368, 106, 17, 17, "#3dff8a"))

for pose in (False, True):
    falsz(pose); kotek(pose); bit(pose); dino(pose)
    for bare in (False, True):
        zipek(pose, bare); bum(pose, bare); nutka(pose, bare)
hats()
