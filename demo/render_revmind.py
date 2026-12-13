#!/usr/bin/env python3
"""Render Reversible Mind video from revmind snapshot output."""
import math, re, sys
from PIL import Image, ImageDraw, ImageFont, ImageChops
import numpy as np

SRC = sys.argv[1] if len(sys.argv) > 1 else "/tmp/revmind.out"
OUT_GIF = "/Users/adamclark/coyote-apple/demo/reversible_mind.gif"
OUT_MP4 = "/Users/adamclark/coyote-apple/demo/reversible_mind.mp4"
W, H = 960, 720
PX0, PX1 = 90, 910          # plot x: step 0..10000
PY0, PY1 = 70, 520          # plot y: log10(loss+1) 0..6 (top=6)
TX, TY = 90, 560            # text block

def font(size):
    for p in ["/System/Library/Fonts/SFNS.ttf",
              "/System/Library/Fonts/Supplementary/Arial Bold.ttf",
              "/System/Library/Fonts/Helvetica.ttc"]:
        try:
            return ImageFont.truetype(p, size)
        except Exception:
            continue
    return ImageFont.load_default()

F_TITLE, F_BIG, F_MED, F_SMALL = font(46), font(36), font(23), font(19)
CYAN, AMBER, WHITE, DIM, GRID = (60, 200, 255), (255, 170, 40), (235, 240, 248), (150, 165, 190), (52, 60, 78)

F, U = [], []
trained_str = ""
for line in open(SRC):
    m = re.match(r'^([FU]) (\d+) (\d+) (-?\d+) (-?\d+)$', line.strip())
    if m:
        tag, step, loss, w1, b = m.groups()
        rec = (int(step), int(loss), int(w1), 0, int(b))
        (F if tag == "F" else U).append(rec)
    m = re.match(r'^TRAINED (.*)$', line.strip())
    if m:
        trained_str = m.group(1)
BIRTH_LOSS = U[-1][1]  # loss at birth weights (U last record is step 0)
F = [(0, BIRTH_LOSS, 0, 0, 0)] + F
print(f"F={len(F)} U={len(U)}")

def xy(step, loss):
    x = PX0 + (PX1 - PX0) * step / 10000
    y = PY1 - (PY1 - PY0) * math.log10(loss + 1) / 6
    return (x, y)

def base():
    img = Image.new("RGB", (W, H), (4, 4, 8))
    d = ImageDraw.Draw(img)
    for e in range(7):
        y = PY1 - (PY1 - PY0) * e / 6
        d.line([PX0, y, PX1, y], fill=GRID, width=1)
        d.text((PX0 - 58, y - 10), ["1", "10", "100", "1k", "10k", "100k", "1M"][e], font=F_SMALL, fill=DIM)
    for s in range(0, 10001, 2500):
        x = PX0 + (PX1 - PX0) * s / 10000
        d.line([x, PY0, x, PY1], fill=GRID, width=1)
        d.text((x - 24, PY1 + 8), f"{s//1000}k", font=F_SMALL, fill=DIM)
    return img, d

def poly(d, pts, color, width=4):
    if len(pts) > 1:
        d.line(pts, fill=color, width=width, joint="curve")

def header(d, left, right, sub=None, color=WHITE):
    d.text((TX, TY), left, font=F_BIG, fill=color)
    tw = d.textlength(right, font=F_MED)
    d.text((W - TX - tw, TY + 8), right, font=F_MED, fill=DIM)
    if sub:
        d.text((TX, TY + 52), sub, font=F_MED, fill=DIM)

def card(lines, sub=None):
    img = Image.new("RGB", (W, H), (4, 4, 8))
    d = ImageDraw.Draw(img)
    y = H // 2 - 110
    for ln in lines:
        tw = d.textlength(ln, font=F_TITLE)
        d.text(((W - tw) / 2, y), ln, font=F_TITLE, fill=WHITE)
        y += 62
    if sub:
        tw = d.textlength(sub, font=F_MED)
        d.text(((W - tw) / 2, y + 4), sub, font=F_MED, fill=DIM)
    return img

frames = []
frames.append((card(["THE REVERSIBLE MIND"],
                     "a mind you can run backwards"), 1700))

for i, (step, loss, w1, w2, b) in enumerate(F):
    img, d = base()
    pts = [xy(s, l) for (s, l, *_r) in F[:i + 1]]
    poly(d, pts, CYAN)
    x, y = xy(step, loss)
    d.ellipse([x - 6, y - 6, x + 6, y + 6], fill=CYAN)
    header(d, f"STEP {step:,}", f"LOSS {loss:,}",
           f"a0={w1} b0={b}")
    frames.append((img, 230))

img, d = base()
poly(d, [xy(s, l) for (s, l, *_r) in F], CYAN)
d.text((TX, TY), "TRAINED 10,000 steps. Loss -> 0.", font=F_MED, fill=WHITE)
d.text((TX, TY + 34), f"weights ({trained_str}) · teacher (160,-96,64,224,-128,80,192,-64)", font=F_SMALL, fill=DIM)
d.text((TX, TY + 68), "No copy of the starting weights was kept. Now unlearn.", font=F_MED, fill=(255, 196, 110))
frames.append((img, 1900))

Fpts = [xy(s, l) for (s, l, *_r) in F]
for i, (step, loss, w1, w2, b) in enumerate(U):
    img, d = base()
    poly(d, Fpts, (70, 80, 100), width=2)
    upts = [xy(s, l) for (s, l, *_r) in U[:i + 1]]
    # amber path from trained end back to current step
    poly(d, list(reversed(upts)) + [xy(10000, F[-1][1])], AMBER)
    x, y = xy(step, loss)
    d.ellipse([x - 6, y - 6, x + 6, y + 6], fill=AMBER)
    header(d, f"UNLEARNING · STEP {step:,}", f"LOSS {loss:,}",
           f"a0={w1} b0={b}", color=(255, 220, 170))
    frames.append((img, 230))

img, d = base()
poly(d, Fpts, (70, 80, 100), width=2)
poly(d, [xy(s, l) for (s, l, *_r) in U], AMBER)
x0, y0 = xy(0, BIRTH_LOSS)
d.ellipse([x0 - 7, y0 - 7, x0 + 7, y0 + 7], fill=AMBER)
d.text((TX, TY), "STEP 0 — BIRTH STATE, BIT-IDENTICAL", font=F_BIG, fill=WHITE)
d.text((TX, TY + 52), "xor_diff = 0 · rewind_to_best = 1 · exact_factory_reset = 1", font=F_MED, fill=DIM)
frames.append((img, 2000))

frames.append((card(["Poke one weight mid-unlearn:"],
                     "tamper_detected = 1 — it really inverts, it does not replay tapes"), 2400))
frames.append((card(["A mind you can run backwards.",
                      "Episode-level unlearning, proven at gate level."],
                     "coyote-apple · rev host fn train_step · uncall · 50,326 gates"), 2600))

print(f"frames={len(frames)} runtime={sum(h for _, h in frames)/1000:.1f}s")

gif_frames = []
for im, hold in frames:
    small = im.resize((640, round(640 * H / W)), Image.LANCZOS)
    p = small.convert("P", palette=Image.ADAPTIVE, colors=128)
    p.info["duration"] = int(hold)
    gif_frames.append(p)
gif_frames[0].save(OUT_GIF, save_all=True, append_images=gif_frames[1:], loop=0, optimize=True)
print("gif written:", OUT_GIF)

import imageio
writer = imageio.get_writer(OUT_MP4, fps=30, codec="libx264",
                            pixelformat="yuv420p", ffmpeg_params=["-crf", "19", "-preset", "medium"])
for im, hold in frames:
    arr = np.asarray(im)
    for _ in range(max(1, round(hold / 1000 * 30))):
        writer.append_data(arr)
writer.close()
print("mp4 written:", OUT_MP4)
