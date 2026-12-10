#!/usr/bin/env python3
"""Check a QEMU `screendump` (PPM) of the ZenoOS framebuffer console.

Usage: screen_check.py <file.ppm> rows>=N | scroll
Prints "ok" or "FAIL: <reason>" and exits 0 / 1.

The console draws 8-pixel-high glyph rows with a 2-pixel gap on a 0x0F1016 background inside a
16-pixel margin, so every text line is a contiguous "band" of rows that contain non-background
pixels. Counting bands counts text lines without needing OCR.
"""
import sys

BG = bytes((0x0F, 0x10, 0x16))
MARGIN = 16


def load(path):
    data = open(path, "rb").read()
    tokens, pos = [], 0
    while len(tokens) < 4:  # P6 <w> <h> <maxval>
        while data[pos:pos + 1].isspace():
            pos += 1
        if data[pos:pos + 1] == b"#":
            pos = data.index(b"\n", pos) + 1
            continue
        end = pos
        while not data[end:end + 1].isspace():
            end += 1
        tokens.append(data[pos:end])
        pos = end
    pos += 1  # single whitespace after maxval
    if tokens[0] != b"P6":
        raise SystemExit("FAIL: not a P6 PPM")
    w, h = int(tokens[1]), int(tokens[2])
    return w, h, data[pos:pos + w * h * 3]


def bands(w, h, px):
    """(start, end) pixel-row ranges of text lines, using only the area inside the margins."""
    x0, x1 = MARGIN, w - MARGIN
    blank = BG * (x1 - x0)
    out, start = [], None
    for y in range(h):
        row = px[(y * w + x0) * 3:(y * w + x1) * 3]
        text = row != blank
        if text and start is None:
            start = y
        elif not text and start is not None:
            out.append((start, y))
            start = None
    if start is not None:
        out.append((start, h))
    return out


def margins_clean(w, h, px):
    for y in list(range(0, MARGIN - 2)) + list(range(h - MARGIN, h)):
        if px[y * w * 3:(y + 1) * w * 3] != BG * w:
            return False, f"non-background pixels in the horizontal margin at row {y}"
    for y in range(h):
        row = px[y * w * 3:(y + 1) * w * 3]
        if row[:MARGIN * 3] != BG * MARGIN or row[(w - MARGIN) * 3:] != BG * MARGIN:
            return False, f"non-background pixels in the vertical margin at row {y}"
    return True, ""


def main():
    if len(sys.argv) != 3:
        print("FAIL: usage: screen_check.py <file.ppm> rows>=N | scroll")
        return 1
    w, h, px = load(sys.argv[1])
    b = bands(w, h, px)
    mode = sys.argv[2]
    if mode.startswith("rows>="):
        need = int(mode[6:])
        if len(b) >= need:
            print("ok")
            return 0
        print(f"FAIL: only {len(b)} text lines on screen, expected at least {need}")
        return 1
    if mode == "scroll":
        capacity = (h - 2 * MARGIN) // 10
        if len(b) < capacity - 6:
            print(f"FAIL: screen not full after scrolling: {len(b)} lines, capacity about {capacity}")
            return 1
        if not (MARGIN <= b[0][0] <= MARGIN + 2):
            print(f"FAIL: first text line starts at row {b[0][0]}, expected {MARGIN}")
            return 1
        if b[-1][1] > h - MARGIN:
            print(f"FAIL: text runs into the bottom margin (ends at row {b[-1][1]})")
            return 1
        ok, why = margins_clean(w, h, px)
        if not ok:
            print("FAIL: " + why)
            return 1
        print("ok")
        return 0
    print(f"FAIL: unknown mode {mode}")
    return 1


if __name__ == "__main__":
    sys.exit(main())
