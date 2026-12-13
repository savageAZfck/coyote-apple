#!/usr/bin/env python3
"""Render ballistic-computer showcase video from ballistic_gas snapshots."""
import re, sys
from PIL import Image, ImageDraw, ImageFont
import numpy as np

SRC = sys.argv[1] if len(sys.argv) > 1 else "/tmp/ballistic2.out"
OUT_MP4 = "/Users/adamclark/coyote-apple/demo/ballistic_computer.mp4"
OUT_GIF = "/Users/adamclark/coyote-apple/demo/ballistic_computer.gif"
R = 24
CELL = 30
GRID = R * CELL
W, H = GRID + 160, GRID + 230
GX, GY = 80, 36

def font(size):
    for p in ["/System/Library/Fonts/SFNS.ttf",
              "/System/Library/Fonts/Supplementary/Arial Bold.ttf",
              "/System/Library/Fonts/Helvetica.ttc"]:
        try:
            return ImageFont.truetype(p, size)
        except Exception:
            continue
    return ImageFont.load_default()

F_TITLE, F_BIG, F_MED, F_SMALL = font(48), font(34), font(23), font(19)
WHITE, DIM = (235, 240, 248), (150, 165, 190)
COL = {"ne": (80, 220, 255), "nw": (255, 110, 220), "se": (120, 255, 150), "sw": (255, 200, 80)}

snaps = {}
for line in open(SRC):
    m = re.match(r'^S (\d+) (\d+) (\w+) (\d+) (-?\d+)$', line.strip())
    if m:
        tag, gen, ch, r, v = m.groups()
        snaps.setdefault((int(tag), int(gen)), {})[(ch, int(r))] = int(v) % (1 << 64)
for k in snaps:
    if k[0] == 1:
        assert snaps[k] == snaps[(0, k[1])], f"bwd mismatch {k}"

def positions(snap, ch):
    pts = []
    for r in range(R):
        bits = snap[(ch, r)]
        c = 0
        while bits:
            if bits & 1:
                pts.append((c, r))
            bits >>= 1
            c += 1
    return pts

def draw(snap, gen, backward):
    img = Image.new("RGB", (W, H), (4, 4, 8))
    d = ImageDraw.Draw(img)
    d.rectangle([GX - 6, GY - 6, GX + GRID + 6, GY + GRID + 6], outline=(52, 62, 82), width=2)
    for ch, col in COL.items():
        r_ = 9
        for (c, r) in positions(snap, ch):
            x, y = GX + c * CELL + CELL // 2, GY + r * CELL + CELL // 2
            d.ellipse([x - r_, y - r_, x + r_, y + r_], fill=col)
            lite = tuple(min(255, v + (255 - v) * 55 // 100) for v in col)
            d.ellipse([x - 5, y - 6, x + 1, y], fill=lite)
    d.text((80, H - 150), f"GENERATION {gen:,}", font=F_BIG, fill=WHITE)
    sub = "unfolding · uncall step_gas" if backward else "colliding · elastic billiard balls, 29 balls conserved"
    d.text((80, H - 100), sub, font=F_MED, fill=DIM)
    # legend
    lx = 80
    for ch in ["ne", "nw", "se", "sw"]:
        d.ellipse([lx, H - 62, lx + 14, H - 48], fill=COL[ch])
        d.text((lx + 20, H - 64), ch.upper(), font=F_SMALL, fill=DIM)
        lx += 96
    return img

def card(lines, sub=None):
    img = Image.new("RGB", (W, H), (4, 4, 8))
    d = ImageDraw.Draw(img)
    y = H // 2 - 130
    for ln in lines:
        tw = d.textlength(ln, font=F_TITLE)
        d.text(((W - tw) / 2, y), ln, font=F_TITLE, fill=WHITE)
        y += 64
    if sub:
        tw = d.textlength(sub, font=F_MED)
        d.text(((W - tw) / 2, y + 4), sub, font=F_MED, fill=DIM)
    return img

frames = []
frames.append((card(["THE BALLISTIC COMPUTER"],
                     "Fredkin & Toffoli, 1982 — now running, and reversible"), 1900))

fwd = sorted(g for (t, g) in snaps if t == 0)
for i, g in enumerate(fwd):
    frames.append((draw(snaps[(0, g)], g, False), 150 if g < 40 else 110))
frames.append((card(["600 generations."],
                     "29 balls in, 29 balls out — every collision elastic"), 1600))

bwd = sorted((g for (t, g) in snaps if t == 1), reverse=True)
for g in bwd:
    frames.append((draw(snaps[(1, g)], g, True), 150 if g < 40 else 110))

frames.append((card(["GEN 0 — BIT-IDENTICAL"],
                     "the inverse was derived, never written · coyote-apple rev host fn"), 2100))

print(f"frames={len(frames)} runtime={sum(h for _, h in frames)/1000:.1f}s")

import imageio
writer = imageio.get_writer(OUT_MP4, fps=30, codec="libx264",
                            pixelformat="yuv420p", ffmpeg_params=["-crf", "19", "-preset", "medium"])
for im, hold in frames:
    arr = np.asarray(im)
    for _ in range(max(1, round(hold / 1000 * 30))):
        writer.append_data(arr)
writer.close()
print("mp4:", OUT_MP4)

gif_frames = []
for im, hold in frames:
    small = im.resize((640, round(640 * H / W)), Image.LANCZOS)
    p = small.convert("P", palette=Image.ADAPTIVE, colors=128)
    p.info["duration"] = int(hold)
    gif_frames.append(p)
gif_frames[0].save(OUT_GIF, save_all=True, append_images=gif_frames[1:], loop=0, optimize=True)
print("gif:", OUT_GIF)
