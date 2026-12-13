#!/usr/bin/env python3
"""Render The Backward Universe video from life_rev snapshot output."""
import re, sys
from PIL import Image, ImageDraw, ImageFont, ImageFilter, ImageChops
import numpy as np

SRC = sys.argv[1] if len(sys.argv) > 1 else "/tmp/life_full.out"  # stdout of `coyote-apple run examples/life_rev.cy`
OUT_GIF = "/Users/adamclark/coyote-apple/demo/backward_universe.gif"
OUT_MP4 = "/Users/adamclark/coyote-apple/demo/backward_universe.mp4"
MASK = (1 << 64) - 1
ROWS = 64
CELL = 11
GRID = ROWS * CELL
GX, GY = 64, 32
W, H = GRID + 128, GRID + 232
TEXT_Y = GY + GRID + 26

FONT_CANDIDATES = [
    "/System/Library/Fonts/SFNS.ttf",
    "/System/Library/Fonts/Supplementary/Arial Bold.ttf",
    "/System/Library/Fonts/Helvetica.ttc",
]
def font(size):
    for p in FONT_CANDIDATES:
        try:
            return ImageFont.truetype(p, size)
        except Exception:
            continue
    return ImageFont.load_default()

F_TITLE, F_BIG, F_MED, F_SMALL = font(52), font(40), font(24), font(19)

snaps = {}
for line in open(SRC):
    m = re.match(r'^([FB]) (\d+) (\d+) (-?\d+)$', line.strip())
    if m:
        t, g, r, v = m.groups()
        snaps.setdefault((t, int(g)), [0] * ROWS)[int(r)] = int(v) & MASK
assert snaps[("F", 0)] == snaps[("B", 0)], "endpoint mismatch!"
assert snaps[("F", 5000)] == snaps[("B", 5000)], "midpoint mismatch!"
print(f"snapshots: F={sum(1 for k in snaps if k[0]=='F')} B={sum(1 for k in snaps if k[0]=='B')}")

def grid_frame(rows, core, glow_color):
    img = Image.new("RGB", (W, H), (4, 4, 8))
    glow = Image.new("RGB", (W, H), (0, 0, 0))
    gd = ImageDraw.Draw(glow)
    for r in range(ROWS):
        bits = rows[r]
        y = GY + r * CELL
        c = 0
        while bits:
            if bits & 1:
                x = GX + c * CELL
                gd.rectangle([x, y, x + CELL - 1, y + CELL - 1], fill=glow_color)
            bits >>= 1; c += 1
    img = ImageChops.screen(img, glow.filter(ImageFilter.GaussianBlur(5)))
    d = ImageDraw.Draw(img)
    for r in range(ROWS):
        bits = rows[r]
        y = GY + r * CELL
        c = 0
        while bits:
            if bits & 1:
                x = GX + c * CELL
                d.rectangle([x + 1, y + 1, x + CELL - 2, y + CELL - 2], fill=core)
            bits >>= 1; c += 1
    return img

FWD_CORE, FWD_GLOW = (225, 248, 255), (25, 150, 240)
BWD_CORE, BWD_GLOW = (255, 238, 196), (240, 130, 10)
WHITE, DIM = (235, 240, 248), (150, 165, 190)

def caption(img, left, right=None, color=WHITE, big=True):
    d = ImageDraw.Draw(img)
    d.text((GX, TEXT_Y), left, font=F_BIG if big else F_MED, fill=color)
    if right:
        tw = d.textlength(right, font=F_SMALL)
        d.text((W - GX - tw, TEXT_Y + 46), right, font=F_SMALL, fill=DIM)

def card(lines, sub=None):
    img = Image.new("RGB", (W, H), (4, 4, 8))
    d = ImageDraw.Draw(img)
    y = H // 2 - 90
    for ln in lines:
        tw = d.textlength(ln, font=F_TITLE)
        d.text(((W - tw) / 2, y), ln, font=F_TITLE, fill=WHITE)
        y += 68
    if sub:
        tw = d.textlength(sub, font=F_MED)
        d.text(((W - tw) / 2, y + 6), sub, font=F_MED, fill=DIM)
    return img

frames = []  # (image, hold_ms)
frames.append((card(["THE BACKWARD UNIVERSE"],
                     "run it forward 10,000 generations — then run it back"), 1800))

fwd_gens = sorted(g for (t, g) in snaps if t == "F")
for g in fwd_gens:
    im = grid_frame(snaps[("F", g)], FWD_CORE, FWD_GLOW)
    caption(im, f"GENERATION {g:,}", "FORWARD · rev host fn life_step")
    frames.append((im, 90))

im = grid_frame(snaps[("F", 10000)], FWD_CORE, FWD_GLOW)
caption(im, "10,000 generations.", "nothing recorded · no tape · no replay buffer")
d = ImageDraw.Draw(im)
d.text((GX, TEXT_Y + 52), "Now run it backward.", font=F_MED, fill=(255, 196, 110))
frames.append((im, 1400))

bwd_gens = sorted((g for (t, g) in snaps if t == "B"), reverse=True)
for g in bwd_gens:
    im = grid_frame(snaps[("B", g)], BWD_CORE, BWD_GLOW)
    caption(im, f"GENERATION {g:,}", "BACKWARD · uncall life_step (derived inverse)")
    frames.append((im, 90))

im = grid_frame(snaps[("F", 0)], FWD_CORE, FWD_GLOW)
caption(im, "GENERATION 0 — BIT-IDENTICAL", "xor_diff = 0 · revcheck max|Δ| = 0")
frames.append((im, 1800))

frames.append((card(["No tape. No replay buffer.",
                      "The inverse was never written."],
                     "coyote-apple · rev host fn life_step · uncall"), 2400))

total_ms = sum(h for _, h in frames)
print(f"frames={len(frames)} runtime={total_ms/1000:.1f}s canvas={W}x{H}")

# GIF (downscaled, subsampled every 5th snapshot, per-frame durations)
gif_frames = []
snap_i = 0
for im, hold in frames:
    if hold >= 1000:
        dur = int(hold)
    else:
        snap_i += 1
        if snap_i % 5 != 1:
            continue
        dur = 450
    small = im.resize((480, round(480 * H / W)), Image.LANCZOS)
    p = small.convert("P", palette=Image.ADAPTIVE, colors=96)
    p.info["duration"] = dur
    gif_frames.append(p)
gif_frames[0].save(OUT_GIF, save_all=True, append_images=gif_frames[1:],
                   loop=0, optimize=True)
print("gif written:", OUT_GIF)

# MP4 at 30fps
import imageio
writer = imageio.get_writer(OUT_MP4, fps=30, codec="libx264",
                            pixelformat="yuv420p", ffmpeg_params=["-crf", "19", "-preset", "medium"])
for im, hold in frames:
    n = max(1, round(hold / 1000 * 30))
    arr = np.asarray(im)
    for _ in range(n):
        writer.append_data(arr)
writer.close()
print("mp4 written:", OUT_MP4)
