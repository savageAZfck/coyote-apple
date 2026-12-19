#!/usr/bin/env python3
"""Render a 4K head-to-head battle video: Coyote-Apple vs Anthropic Rattle.

Fact sources:
  - https://github.com/anthropics/rattle (README, fetched Dec 2026)
  - coyote-apple README.md and PROOF.md (measured local proof runs)
Verdicts are editorial, based on the public facts shown in each round.
"""
import math
import os
import subprocess
import sys
import tempfile
import time
import wave
from PIL import Image, ImageDraw, ImageFont, ImageFilter, ImageChops
import numpy as np

SCALE = float(os.environ.get("H2H_SCALE", "2.0"))  # 2.0 => 3840x2160 (4K)
FPS = int(os.environ.get("H2H_FPS", "30"))
OUT = os.environ.get("H2H_OUT", "/Users/adamclark/coyote-apple/demo/h2h_coyote_vs_rattle_4k.mp4")
POSTER = os.environ.get("H2H_POSTER", "/Users/adamclark/coyote-apple/demo/h2h_coyote_vs_rattle_4k.png")

LW, LH = 1920, 1080
W, H = int(round(LW * SCALE)), int(round(LH * SCALE))

FONT_BOLD = "/System/Library/Fonts/Supplemental/Arial Bold.ttf"
FONT_REG = "/System/Library/Fonts/Supplemental/Arial.ttf"
F_TITLE = "/System/Library/Fonts/Supplemental/Futura.ttc"

BG = (5, 8, 16)
CYAN = (48, 210, 255)
CYAN_SOFT = (132, 228, 255)
CYAN_DARK = (7, 27, 42)
MAGENTA = (255, 72, 152)
MAGENTA_SOFT = (255, 160, 198)
MAGENTA_DARK = (36, 10, 28)
GOLD = (255, 202, 84)
WHITE = (238, 244, 255)
DIM = (146, 166, 198)
PANEL_DIM = (36, 48, 72)

_font_cache = {}


def sc(v):
    return int(round(v * SCALE))


def get_font(size, kind="reg"):
    key = (int(round(size * SCALE)), kind)
    if key not in _font_cache:
        path = {"bold": FONT_BOLD, "reg": FONT_REG, "title": F_TITLE}[kind]
        _font_cache[key] = ImageFont.truetype(path, max(6, key[0]))
    return _font_cache[key]


def tlen(d, s, size, kind="reg"):
    return d.textlength(s, font=get_font(size, kind))


def txt(d, x, y, s, size, color, kind="reg", anchor="la"):
    d.text((sc(x), sc(y)), s, font=get_font(size, kind), fill=color, anchor=anchor)


def wrap(d, s, size, max_w, kind="reg"):
    words = s.split()
    lines, cur = [], ""
    for w in words:
        test = (cur + " " + w).strip()
        if tlen(d, test, size, kind) <= sc(max_w) or not cur:
            cur = test
        else:
            lines.append(cur)
            cur = w
    if cur:
        lines.append(cur)
    return lines


def rrect(d, box, radius, fill=None, outline=None, width=1):
    d.rounded_rectangle(
        [sc(box[0]), sc(box[1]), sc(box[2]), sc(box[3])],
        radius=sc(radius),
        fill=fill,
        outline=outline,
        width=max(1, sc(width)),
    )


def lerp(a, b, p):
    p = max(0.0, min(1.0, p))
    return tuple(int(round(a[i] + (b[i] - a[i]) * p)) for i in range(3))


def clamp(x):
    return max(0.0, min(1.0, x))


def make_background():
    # Vertical gradient + glow + subtle grid.
    top = np.array((8, 11, 24), dtype=np.float32)
    bot = np.array((2, 4, 10), dtype=np.float32)
    ramp = np.linspace(0, 1, H, dtype=np.float32)[:, None]
    arr = (top[None, None, :] * (1 - ramp[:, :, None]) + bot[None, None, :] * ramp[:, :, None])
    arr = np.broadcast_to(arr, (H, W, 3)).astype(np.uint8)
    img = Image.fromarray(arr.copy(), "RGB")
    glow = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    gd.ellipse([sc(-140), sc(120), sc(780), sc(980)], fill=(0, 110, 210, 44))
    gd.ellipse([sc(1140), sc(80), sc(2060), sc(1010)], fill=(210, 20, 120, 42))
    gd.ellipse([sc(760), sc(280), sc(1160), sc(780)], fill=(255, 190, 60, 16))
    glow = glow.filter(ImageFilter.GaussianBlur(radius=sc(110)))
    base = Image.alpha_composite(img.convert("RGBA"), glow).convert("RGB")
    d = ImageDraw.Draw(base)
    # Fine grid.
    for x in range(0, LW + 1, 60):
        col = (16, 23, 40) if x % 240 else (22, 31, 52)
        d.line([(sc(x), 0), (sc(x), H)], fill=col, width=1)
    for y in range(0, LH + 1, 60):
        col = (16, 23, 40) if y % 240 else (22, 31, 52)
        d.line([(0, sc(y)), (W, sc(y))], fill=col, width=1)
    # Center split seam.
    d.line([(sc(960), sc(92)), (sc(960), sc(1000))], fill=(52, 64, 92), width=max(1, sc(1)))
    return base


BG_IMG = make_background()

ROUNDS = [
    {
        "title": "THE MISSION",
        "sub": "Five substrates versus one target",
        "left": [
            "One .cy language, five substrates: CPU, Metal GPU, ANE, ciphertext, reversible",
            "Gate lowering: NOT / CNOT / Toffoli netlists with zero garbage",
            "9 exact-reversible physics and aerospace projects ship on this toolchain",
        ],
        "right": [
            "Rust-like, dependently typed language",
            "requires / ensures contracts written in AnTT",
            "Target: x86-64 Linux only, research preview",
        ],
        "winner": "left",
        "verdict": "COYOTE-APPLE TAKES ROUND 1",
        "reason": "Five execution substrates versus one x86-64 Linux target.",
        "stat_l": ("5", "EXECUTION SUBSTRATES"),
        "stat_r": ("1", "X86-64 LINUX TARGET"),
        "pre": (0, 0),
        "post": (1, 0),
    },
    {
        "title": "PROOF TRUST",
        "sub": "What is checked, and what must you trust?",
        "left": [
            "equiv_forward + reversing_restores_every_wire: all inputs",
            "CNF miter + lifted RUP proof + tiny kernel (src/rup.rs)",
            "CDCL solver and netlist emitter are untrusted",
        ],
        "right": [
            "Contracts run from MIR to x86 bytes",
            "Frontend source -> MIR is trusted, not proved",
            "AnTT bootstrap unverified; proofs end at tested x86/Linux model",
        ],
        "winner": "left",
        "verdict": "COYOTE-APPLE TAKES ROUND 2",
        "reason": "All-input gate proofs with a tiny checked kernel and untrusted solver.",
        "stat_l": ("ALL INPUTS", "CNF MITER + RUP KERNEL"),
        "stat_r": ("TRUSTED", "FRONTEND + AnTT BOOTSTRAP"),
        "pre": (1, 0),
        "post": (2, 0),
    },
    {
        "title": "PROOF SPEED",
        "sub": "Seconds on the clock vs stated goals",
        "left": [
            "seal 2.9 s · arx8 3.1 s · guarded nested nest 10.4 s",
            "Every prove and stored-proof check stays under 15 s",
            "seal: 31,615 lemmas · arx8: 40,454 lemmas",
        ],
        "right": [
            "Goal: 10x faster debug builds than Rust",
            "Goal: under 100 ms incremental edit to binary",
            "zlib demo compares runtime, not proof throughput",
        ],
        "winner": "left",
        "verdict": "COYOTE-APPLE TAKES ROUND 3",
        "reason": "Three full all-input proofs close under 15 seconds.",
        "stat_l": ("< 15 s", "PROVE + STORED CHECK"),
        "stat_r": ("GOALS", "10x / <100 ms"),
        "pre": (2, 0),
        "post": (3, 0),
    },
    {
        "title": "HARDWARE & SITES",
        "sub": "Where the code runs",
        "left": [
            "Apple silicon: CPU, Metal GPU, Neural Engine, ciphertext, reversible",
            "Treaty'd mesh, attested remote nodes, multi-rank ANE serving",
            "One .cy source reaches all five substrates and every site",
        ],
        "right": [
            "Target: x86-64 Linux only, no glibc",
            "Currently verifies one userspace Linux process",
            "Monorepo plus Bazel; no package registry yet",
        ],
        "winner": "left",
        "verdict": "COYOTE-APPLE TAKES ROUND 4",
        "reason": "Five substrates and federated sites versus one Linux target.",
        "stat_l": ("5 + SITES", "CPU · GPU · ANE · CIPHER · REVERSIBLE"),
        "stat_r": ("1 TARGET", "X86-64 LINUX, NO GLIBC"),
        "pre": (3, 0),
        "post": (4, 0),
    },
    {
        "title": "VERIFICATION STACK",
        "sub": "What ships beyond the gate proof?",
        "left": [
            "certify: 15 claims, re-derived from source by --check",
            "Model, noninterference, DP, sessions, lineage, xlate, policy, referee",
            "Tiny RUP kernel; solver and emitter untrusted",
        ],
        "right": [
            "Known holes; not security audited; research preview",
            "Trusted frontend; unverified AnTT bootstrap",
            "Apache 2.0; not maintained; not accepting contributions",
        ],
        "winner": "left",
        "verdict": "COYOTE-APPLE TAKES ROUND 5",
        "reason": "A full proof-carrying toolchain with re-derived certificates.",
        "stat_l": ("15 CLAIMS", "RE-DERIVED BY --CHECK"),
        "stat_r": ("PREVIEW", "NOT MAINTAINED · KNOWN HOLES"),
        "pre": (4, 0),
        "post": (5, 0),
    },
    {
        "title": "REAL-WORLD DOMAINS",
        "sub": "Physics and aerospace versus research demos",
        "left": [
            "9 exact-reversible physics + aerospace projects ship on this engine",
            "Grid · tokamak · fission · quantum · hologram · reentry · orbit · sonar · ANASTASIS",
            "All-integer kernels, bit-exact rewinds, zero-garbage gate lowering",
        ],
        "right": [
            "Research demos: verified zlib, ray tracer, expression compiler",
            "x86 model boots Linux; >230,000 Mathlib theorems checked",
            "x86-64 Linux only; not maintained; not taking contributions",
        ],
        "winner": "left",
        "verdict": "COYOTE-APPLE TAKES ROUND 6",
        "reason": "Nine physics and aerospace projects ship on the engine.",
        "stat_l": ("9 PROJECTS", "PHYSICS + AEROSPACE"),
        "stat_r": ("PREVIEW", "RESEARCH ONLY · X86 LINUX"),
        "pre": (5, 0),
        "post": (6, 0),
    },
]

INTRO_DUR = 3.6
ROUND_DUR = 4.0
OUTRO_DUR = 4.6
TOTAL_DUR = INTRO_DUR + len(ROUNDS) * ROUND_DUR + OUTRO_DUR
ROUND_VERDICT_AT = 2.15


def draw_topbar(d, r_idx, scores, t=0.0):
    # score and names
    lname = "COYOTE-APPLE"
    rname = "RATTLE"
    lw = tlen(d, lname, 30, "bold")
    rw = tlen(d, rname, 30, "bold")
    txt(d, 64, 24, lname, 30, CYAN, "bold")
    txt(d, 64 + lw / SCALE + 18, 20, str(scores[0]), 40, WHITE, "bold")
    rscore = str(scores[1])
    rsw = tlen(d, rscore, 40, "bold")
    txt(d, 1856 - rsw / SCALE - 18, 24, rname, 30, MAGENTA, "bold", anchor="ra")
    txt(d, 1856, 20, rscore, 40, WHITE, "bold", anchor="ra")
    center = "H2H // 4K" if r_idx == 0 else f"H2H // 4K  ·  ROUND {r_idx} / 6"
    txt(d, 960, 33, center, 20, GOLD, "bold", anchor="mm")
    d.line([(sc(64), sc(86)), (sc(1856), sc(86))], fill=(42, 54, 82), width=max(1, sc(1.5)))


def build_round_canvas(r_idx, r):
    im = BG_IMG.copy()
    d = ImageDraw.Draw(im)
    # header
    txt(d, 960, 114, f"ROUND {r_idx} / 6", 20, GOLD, "bold", anchor="mm")
    txt(d, 960, 156, r["title"], 54, WHITE, "bold", anchor="mm")
    txt(d, 960, 220, r["sub"], 23, DIM, "reg", anchor="mm")
    # panels
    rrect(d, (64, 268, 938, 882), 26, fill=CYAN_DARK, outline=(34, 150, 196), width=2.5)
    rrect(d, (982, 268, 1856, 882), 26, fill=MAGENTA_DARK, outline=(196, 46, 114), width=2.5)
    # panel headers
    txt(d, 102, 304, "COYOTE-APPLE", 37, CYAN, "bold")
    txt(d, 102, 354, "APPLE-SILICON LANGUAGE + TOOLCHAIN", 18, CYAN_SOFT, "reg")
    txt(d, 1020, 304, "RATTLE", 47, MAGENTA, "bold")
    txt(d, 1020, 358, "ANTHROPIC VERIFIED LANGUAGE · RESEARCH PREVIEW", 18, MAGENTA_SOFT, "reg")
    d.line([(sc(102), sc(388)), (sc(900), sc(388))], fill=(34, 112, 144), width=max(1, sc(1.5)))
    d.line([(sc(1020), sc(388)), (sc(1818), sc(388))], fill=(144, 42, 94), width=max(1, sc(1.5)))
    # VS badge
    cx, cy, rr = 960, 470, 62
    d.ellipse([sc(cx - rr), sc(cy - rr), sc(cx + rr), sc(cy + rr)], fill=(15, 18, 30), outline=GOLD, width=max(2, sc(4)))
    d.ellipse([sc(cx - rr + 10), sc(cy - rr + 10), sc(cx + rr - 10), sc(cy + rr - 10)], outline=(120, 92, 36), width=max(1, sc(1.5)))
    txt(d, cx, cy - 2, "VS", 41, GOLD, "bold", anchor="mm")
    # bottom source strip
    txt(d, 960, 1024, "SOURCES: github.com/anthropics/rattle (README, Dec 2026)  ·  coyote-apple README / PROOF.md  ·  measured proof runs on this Mac  ·  verdicts are editorial",
        14, (112, 127, 154), "reg", anchor="mm")
    return im


def draw_bullets(d, t, bullets, x0, panel_fill, accent, panel_w):
    y = 414.0
    line_h = 34.0
    for i, b in enumerate(bullets):
        start = 0.35 + i * 0.30
        p = clamp((t - start) / 0.30)
        if p <= 0:
            # reserve vertical space even before reveal
            lines = wrap(d, b, 26, panel_w - 86, "reg")
            y += len(lines) * line_h + 25
            continue
        lines = wrap(d, b, 26, panel_w - 86, "reg")
        col = lerp(panel_fill, WHITE, p)
        acc = lerp(panel_fill, accent, p)
        slide = (1 - p) * -18
        # marker
        d.rounded_rectangle(
            [sc(x0 + slide - 2), sc(y + 9), sc(x0 + slide + 10), sc(y + 21)],
            radius=sc(3), fill=acc,
        )
        for ln in lines:
            txt(d, x0 + 26 + slide, y, ln, 26, col, "reg")
            y += line_h
        y += 25


def render_round(r_idx, t):
    r = ROUNDS[r_idx - 1]
    im = build_round_canvas(r_idx, r)
    d = ImageDraw.Draw(im)
    post_verdict = t >= ROUND_VERDICT_AT
    scores = r["post"] if post_verdict else r["pre"]
    draw_topbar(d, r_idx, scores)
    draw_bullets(d, t, r["left"], 142, (7, 27, 42), CYAN, 938 - 64)
    draw_bullets(d, t, r["right"], 1060, (36, 10, 28), MAGENTA, 1856 - 982)
    # stat plates at the bottom of each panel
    for px0, px1, accent, st in [(102, 900, CYAN, r["stat_l"]), (1020, 1818, MAGENTA, r["stat_r"])]:
        d.line([(sc(px0), sc(736)), (sc(px1), sc(736))], fill=lerp((22, 34, 52), accent, 0.35), width=max(1, sc(1.2)))
        txt(d, px0, 756, st[0], 34, accent, "bold")
        txt(d, px0, 806, st[1], 16, DIM, "bold")
    # verdict banner
    p = clamp((t - ROUND_VERDICT_AT) / 0.28)
    if p > 0:
        win = r["winner"]
        accent = GOLD if win == "draw" else (CYAN if win == "left" else MAGENTA)
        fill = (20, 19, 20) if win == "draw" else ((6, 26, 37) if win == "left" else (32, 12, 27))
        y_off = (1 - p) * 24
        rrect(d, (146, 898 + y_off, 1774, 996 + y_off), 20, fill=lerp((12, 14, 22), fill, p), outline=lerp((20, 25, 38), accent, p), width=3)
        txt(d, 960, 916 + y_off, "ROUND VERDICT", 15, lerp(DIM, accent, p), "bold", anchor="mm")
        txt(d, 960, 945 + y_off, r["verdict"], 31, lerp(DIM, WHITE, p), "bold", anchor="mm")
        txt(d, 960, 979 + y_off, r["reason"], 18, lerp(DIM, DIM, p), "reg", anchor="mm")
    # progress bar
    d.rounded_rectangle([sc(64), sc(1054), sc(1856), sc(1062)], radius=sc(4), fill=(26, 35, 54))
    frac = min(1.0, t / ROUND_DUR)
    if frac > 0:
        d.rounded_rectangle([sc(64), sc(1054), sc(64 + 1792 * frac), sc(1062)], radius=sc(4), fill=GOLD)
    return im


def render_intro(t):
    im = BG_IMG.copy()
    d = ImageDraw.Draw(im)
    p = clamp(t / 0.55)
    ease = 1 - (1 - p) ** 3
    off = int((1 - ease) * 360)
    # decorative circuit left / proof tree right
    pulse = 0.5 + 0.5 * math.sin(t * 4.5)
    for i in range(4):
        y = 240 + i * 38
        d.line([(sc(160), sc(y)), (sc(700), sc(y))], fill=(20, 94, 126), width=max(1, sc(2)))
        for j in range(5):
            x = 200 + j * 112 + (i * 22) % 44
            active = (j == i % 5)
            rr = 7 + (2.5 * pulse if active else 0)
            d.ellipse([sc(x - rr), sc(y - rr), sc(x + rr), sc(y + rr)],
                      fill=(CYAN if active else (16, 66, 92)), outline=CYAN, width=max(1, sc(1.2)))
    for i in range(5):
        y = 240 + i * 30
        x1 = 1230 + (i % 3) * 60
        x2 = 1530 - (i % 2) * 70
        d.line([(sc(x1), sc(y)), (sc(x2), sc(y))], fill=(124, 34, 80), width=max(1, sc(2)))
        d.line([(sc((x1 + x2) / 2), sc(y)), (sc((x1 + x2) / 2), sc(y + 30))], fill=(150, 42, 96), width=max(1, sc(2)))
        rr = 6 + (2 * pulse if i == 2 else 0)
        d.ellipse([sc(x2 - rr), sc(y - rr), sc(x2 + rr), sc(y + rr)],
                  fill=(MAGENTA if i == 2 else (94, 28, 62)), outline=MAGENTA, width=max(1, sc(1.2)))
    # top badge
    txt(d, 960, 126, "4K HEAD-TO-HEAD  //  FACT-CHECKED", 22, GOLD, "bold", anchor="mm")
    # left/right titles
    lx = 480 - off
    rx = 1440 + off
    txt(d, lx, 430, "COYOTE-APPLE", 63, CYAN, "bold", anchor="mm")
    txt(d, lx, 492, "5 SUBSTRATES · 9 PHYSICS/AEROSPACE PROJECTS · ALL-INPUT PROOFS", 18, CYAN_SOFT, "reg", anchor="mm")
    txt(d, rx, 430, "RATTLE", 78, MAGENTA, "bold", anchor="mm")
    txt(d, rx, 494, "CONTRACTS TO X86 MACHINE CODE", 18, MAGENTA_SOFT, "reg", anchor="mm")
    # VS badge
    cy = 430
    rr = 76 + 5 * pulse
    d.ellipse([sc(960 - rr), sc(cy - rr), sc(960 + rr), sc(cy + rr)], fill=(13, 16, 28), outline=GOLD, width=max(2, sc(4)))
    d.ellipse([sc(960 - rr + 13), sc(cy - rr + 13), sc(960 + rr - 13), sc(cy + rr - 13)], outline=(126, 94, 34), width=max(1, sc(1.5)))
    txt(d, 960, cy - 3, "VS", 56, GOLD, "bold", anchor="mm")
    # bottom copy
    p2 = clamp((t - 0.35) / 0.45)
    col = lerp(BG, WHITE, p2)
    txt(d, 960, 670, "FIVE SUBSTRATES ENTER.", 34, col, "bold", anchor="mm")
    txt(d, 960, 730, "ONE X86-64 LINUX TARGET ANSWERS.", 34, lerp(BG, GOLD, p2), "bold", anchor="mm")
    txt(d, 960, 806, "Six rounds. Nine physics and aerospace projects. Every number checked.", 19, lerp(BG, DIM, p2), "reg", anchor="mm")
    return im


def render_outro(t):
    im = BG_IMG.copy()
    d = ImageDraw.Draw(im)
    p = clamp(t / 0.45)
    # header
    txt(d, 960, 104, "FINAL SCORE", 24, GOLD, "bold", anchor="mm")
    col = lerp(BG, GOLD, p)
    txt(d, 960, 158, "COYOTE-APPLE SWEEPS THE MATCH", 48, col, "bold", anchor="mm")
    # names
    txt(d, 470, 260, "COYOTE-APPLE", 42, CYAN, "bold", anchor="mm")
    txt(d, 1450, 260, "RATTLE", 47, MAGENTA, "bold", anchor="mm")
    # huge scores
    d.text((sc(730), sc(392)), "6", font=get_font(176, "bold"), fill=lerp(BG, CYAN, p), anchor="mm")
    d.text((sc(960), sc(392)), "—", font=get_font(110, "bold"), fill=lerp(BG, GOLD, p), anchor="mm")
    d.text((sc(1190), sc(392)), "0", font=get_font(176, "bold"), fill=lerp(BG, MAGENTA, p), anchor="mm")
    txt(d, 960, 548, "6 ROUND WINS  ·  0 ROUND WINS  ·  CLEAN SWEEP", 23, DIM, "bold", anchor="mm")
    # tally lines
    txt(d, 960, 618, "R1 COYOTE-APPLE  ·  R2 COYOTE-APPLE  ·  R3 COYOTE-APPLE", 21, WHITE, "reg", anchor="mm")
    txt(d, 960, 656, "R4 COYOTE-APPLE  ·  R5 COYOTE-APPLE  ·  R6 COYOTE-APPLE", 21, WHITE, "reg", anchor="mm")
    # closing copy
    txt(d, 960, 744, "Rattle proves contracts to a tested x86/Linux model.", 28, WHITE, "reg", anchor="mm")
    txt(d, 960, 790, "Coyote-Apple proves reversible gates across five substrates and ships nine physics and aerospace projects.", 27, WHITE, "reg", anchor="mm")
    txt(d, 960, 854, "Five substrates. Nine projects. One machine-checked proof layer.", 27, GOLD, "bold", anchor="mm")
    # sources
    txt(d, 960, 968, "Sources: github.com/anthropics/rattle (README, Dec 2026)  ·  coyote-apple README / PROOF.md  ·  github.com/savageAZfck physics + aerospace repos  ·  measured runs on this Mac.",
        14, (112, 127, 154), "reg", anchor="mm")
    txt(d, 960, 994, "Verdicts are editorial. Rattle is an Anthropic research preview. Coyote-Apple is a source-available distribution; public Coyote is MIT.",
        14, (112, 127, 154), "reg", anchor="mm")
    return im


def frame_at(t):
    if t < INTRO_DUR:
        return render_intro(t)
    t -= INTRO_DUR
    if t < len(ROUNDS) * ROUND_DUR:
        idx = int(t // ROUND_DUR) + 1
        return render_round(idx, t - (idx - 1) * ROUND_DUR)
    t -= len(ROUNDS) * ROUND_DUR
    return render_outro(t)


def make_soundtrack(path):
    """Simple synthesized 120 BPM battle soundtrack, aligned to scene cuts."""
    sr = 48000
    n = int(round(TOTAL_DUR * sr))
    mix = np.zeros(n, dtype=np.float64)
    rng = np.random.default_rng(7)

    def add(sig, start, gain=1.0):
        i0 = int(round(start * sr))
        if i0 >= n or i0 + len(sig) <= 0:
            return
        if i0 < 0:
            sig = sig[-i0:]
            i0 = 0
        m = min(len(sig), n - i0)
        mix[i0:i0 + m] += sig[:m] * gain

    def kick(dur=0.30):
        t = np.arange(int(sr * dur)) / sr
        f = 46 + 90 * np.exp(-t * 38)
        phase = 2 * np.pi * np.cumsum(f) / sr
        env = np.exp(-t * 16) * np.minimum(1.0, t * 600)
        return np.sin(phase) * env

    def noise_hit(dur=0.10, decay=30):
        t = np.arange(int(sr * dur)) / sr
        return rng.standard_normal(len(t)) * np.exp(-t * decay) * np.minimum(1.0, t * 900)

    # 120 BPM: kick, bass, snare, hats.
    bpm = 120.0
    beat = 60.0 / bpm
    bass_notes = [55.0, 55.0, 65.41, 49.0]
    nbeats = int(TOTAL_DUR / beat) + 1
    for b in range(nbeats):
        bt = b * beat
        add(kick(), bt, 0.55 if b % 4 == 0 else 0.42)
        if b % 2 == 1:
            add(noise_hit(0.10, 26), bt, 0.16)
        # bass: two eighth notes per beat
        for k in range(2):
            f = bass_notes[(b * 2 + k) % len(bass_notes)]
            dur = beat * 0.46
            t = np.arange(int(sr * dur)) / sr
            env = np.minimum(1.0, t * 80) * np.exp(-t * 5.5)
            sig = (np.sin(2 * np.pi * f * t) + 0.35 * np.sin(2 * np.pi * 2 * f * t)) * env
            add(sig, bt + k * beat / 2, 0.16)
        # hat on off-beat
        t = np.arange(int(sr * 0.045)) / sr
        hat = rng.standard_normal(len(t))
        hat = np.diff(hat, prepend=0.0)
        hat *= np.exp(-t * 85)
        add(hat, bt + beat / 2, 0.05)

    # Transition risers and impacts.
    scene_starts = [0.0, INTRO_DUR] + [INTRO_DUR + i * ROUND_DUR for i in range(1, len(ROUNDS))] + [INTRO_DUR + len(ROUNDS) * ROUND_DUR]
    for st in scene_starts:
        add(kick(0.45), st, 0.55)
        add(noise_hit(0.22, 14), st, 0.18)
        # short riser before each transition
        prev = st
        if st > 0.8:
            dur = 0.55
            t = np.arange(int(sr * dur)) / sr
            env = (t / dur) ** 2
            riser = rng.standard_normal(len(t)) * env
            riser += 0.25 * np.sin(2 * np.pi * (180 + 420 * (t / dur) ** 2) * t)
            add(riser, st - dur, 0.11)
    # Verdict hit sounds.
    for i in range(len(ROUNDS)):
        vt = INTRO_DUR + i * ROUND_DUR + ROUND_VERDICT_AT
        add(noise_hit(0.16, 18), vt, 0.14)
        t = np.arange(int(sr * 0.22)) / sr
        add(np.sin(2 * np.pi * 440 * t) * np.exp(-t * 18), vt, 0.08)

    # Outro pad chord (A minor) with slow attack.
    outro_t = INTRO_DUR + len(ROUNDS) * ROUND_DUR
    dur = TOTAL_DUR - outro_t
    t = np.arange(int(sr * dur)) / sr
    env = np.minimum(1.0, t / 0.5) * np.minimum(1.0, (dur - t) / 0.6)
    pad = np.zeros_like(t)
    for f in (220.0, 261.63, 329.63, 440.0):
        pad += np.sin(2 * np.pi * f * t + 0.2 * np.sin(2 * np.pi * 0.7 * t))
    add(pad * env, outro_t, 0.065)

    # Master gain, fades, soft clipping.
    fade_in = np.minimum(1.0, np.arange(n) / (0.05 * sr))
    fade_out = np.minimum(1.0, (n - 1 - np.arange(n)) / (0.45 * sr))
    mix *= fade_in * fade_out
    peak = max(1e-6, np.max(np.abs(mix)))
    mix = np.tanh(mix / peak * 1.15) * 0.86
    pcm = np.int16(np.clip(mix, -1.0, 1.0) * 32767)
    with wave.open(path, "wb") as wf:
        wf.setnchannels(1)
        wf.setsampwidth(2)
        wf.setframerate(sr)
        wf.writeframes(pcm.tobytes())


def mux_audio(video_path, wav_path, out_path):
    import imageio_ffmpeg
    ff = imageio_ffmpeg.get_ffmpeg_exe()
    subprocess.run(
        [ff, "-y", "-i", video_path, "-i", wav_path, "-c:v", "copy", "-c:a", "aac", "-b:a", "192k", "-shortest", out_path],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )


def main():
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    os.makedirs(os.path.dirname(POSTER), exist_ok=True)
    print(f"canvas {W}x{H} @ {FPS} fps · duration {TOTAL_DUR:.1f}s · {int(TOTAL_DUR*FPS)} frames")
    import imageio
    use_audio = os.environ.get("H2H_AUDIO", "1") != "0"
    silent_path = OUT if not use_audio else OUT + ".silent.mp4"
    writer = imageio.get_writer(
        silent_path, fps=FPS, codec="libx264", pixelformat="yuv420p",
        macro_block_size=1,
        ffmpeg_params=["-preset", "veryfast", "-crf", "22"],
    )
    t0 = time.time()
    total_frames = int(round(TOTAL_DUR * FPS))
    for i in range(total_frames):
        t = i / FPS
        im = frame_at(t)
        writer.append_data(np.asarray(im))
        if i % 120 == 0:
            print(f"  frame {i}/{total_frames}  ({time.time()-t0:.1f}s)", flush=True)
    writer.close()
    if use_audio:
        wav_path = OUT + ".wav"
        make_soundtrack(wav_path)
        mux_audio(silent_path, wav_path, OUT)
        try:
            os.remove(silent_path)
            os.remove(wav_path)
        except OSError:
            pass
    # Save a poster frame from the outro.
    poster = render_outro(2.6)
    poster.save(POSTER)
    print(f"written: {OUT} ({os.path.getsize(OUT)/1e6:.1f} MB)")
    print(f"poster:  {POSTER}")
    print(f"elapsed: {time.time()-t0:.1f}s")


if __name__ == "__main__":
    main()
