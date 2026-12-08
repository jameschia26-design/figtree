#!/usr/bin/env python3
"""Measure a window frame in a VM capture and in our render, and print both.

The measure comes from the window's own title bar: in the captures it is the
saturated blue band (a looser blue also catches the drop shadow, which is why
the loose threshold read every window 26 px too wide), and in our renders it is
the border colour the theme uses. The bottom edge is the last row of the
continuous side border.

    python3 tools/parity/frames.py               # every pair
    python3 tools/parity/frames.py receipts      # one pair

Widths and heights are pixels. A difference is reported, not asserted: the
reference resizes some windows at runtime, so its capture is evidence rather
than a target.
"""
import sys
from pathlib import Path

from PIL import Image

CAPTURES = Path.home() / "projects/peachtree-vm/captures"
RENDERS = Path(__file__).resolve().parents[2] / "out/screens"
DARK = (0x71, 0x6F, 0x64)

HAND = {"receipts": (44, 74, 839, 549), "terms-information": (76, 210, 340, 345)}

PAIRS = [
    ("company-information", "p-259-maintain-company-information"),
    ("void-checks", "p-321-void-existing-checks"),
    ("gl-defaults", "p-277-general-ledger-defaults"),
    ("find-transactions", "p-261-find-transactions"),
    ("receipts", "p-205-receipts"),
    ("payments", "p-623-payments-window"),
    ("write-checks", "p-622-write-checks-window"),
    ("change-accounting-period", "p-58-change-accounting-period"),
    ("job-defaults", "p-287-job-defaults"),
    ("statement-defaults", "p-288-statements-invoices-defaults"),
    ("terms-information", "p-636-terms-information"),
    ("select-for-purchase-orders", "p-323-select-for-purchase-orders"),
    ("inventory-adjustments", "p-215-inventory-adjustments"),
    ("account-reconciliation", "p-207-account-reconciliation"),
    ("account-register", "p-206-account-register"),
    ("finance-charge", "p-320-calculate-finance-charges"),
]


def title_blue(p):
    """The saturated title-bar blue, tight enough to exclude the shadow."""
    r, g, b = p
    return b > 200 and r < 90 and 50 <= g <= 130


def side_border(p):
    """The 3 px blue frame down the window's sides."""
    r, g, b = p
    return r < 70 and b >= 120


def run(px, width, y, test):
    best = (0, -1)
    start = None
    for x in range(width):
        if test(px[x, y]):
            if start is None:
                start = x
        else:
            if start is not None:
                if x - 1 - start > best[1] - best[0]:
                    best = (start, x - 1)
                start = None
    if start is not None and width - 1 - start > best[1] - best[0]:
        best = (start, width - 1)
    return best


def capture_frame(path):
    im = Image.open(path).convert("RGB")
    width, height = im.size
    px = im.load()
    rows = []
    for y in range(40, height - 120):
        start, end = run(px, width, y, title_blue)
        length = end - start + 1
        if 250 <= length <= 950:
            rows.append((y, start, end, length))
    if not rows:
        return None
    groups = [[rows[0]]]
    for row in rows[1:]:
        if row[0] == groups[-1][-1][0] + 1:
            groups[-1].append(row)
        else:
            groups.append([row])
    groups = [g for g in groups if 8 <= len(g) <= 40]
    if not groups:
        return None
    band = max(groups, key=lambda g: (len(g), max(r[3] for r in g)))
    middle = band[3:-3] or band
    left = min(r[1] for r in middle)
    right = max(r[2] for r in middle)
    if left <= 4 or right >= 1012:
        return None  # the application window's own edge, not a dialog
    top = band[0][0]
    bottom = top
    gap = 0
    for y in range(top, height):
        if side_border(px[left + 1, y]) or side_border(px[left, y]):
            bottom = y
            gap = 0
        else:
            gap += 1
            if gap > 25 and y > top + 60:
                break
    return left, top, right, bottom


def render_frame(path):
    im = Image.open(path).convert("RGB")
    width, height = im.size
    px = im.load()
    rows = []
    for y in range(height):
        start, end = run(px, width, y, lambda p: p == DARK)
        if end - start > 50:
            rows.append((y, start, end))
    if not rows:
        return None
    top, left, right = rows[0]
    return left, top, right, rows[-1][0]


def size(frame):
    left, top, right, bottom = frame
    return right - left + 1, bottom - top + 1


def main():
    wanted = sys.argv[1:]
    print(f"{'window':26} {'capture':>10} {'ours':>10} {'difference':>12}")
    for name, stem in PAIRS:
        if wanted and name not in wanted:
            continue
        capture = CAPTURES / f"{stem}.png"
        render = RENDERS / f"{name}.png"
        if not capture.exists() or not render.exists():
            print(f"{name:26} {'missing':>10}")
            continue
        # Two captures carry no saturated title bar (Receipts and Terms are
        # drawn with a low-contrast gradient), so their frames were read by eye
        # off p-205 and p-636.
        theirs = HAND.get(name) or capture_frame(capture)
        ours = render_frame(render)
        if ours is None or theirs is None:
            print(f"{name:26} {'no frame':>10}")
            continue
        tw, th = size(theirs)
        ow, oh = size(ours)
        print(f"{name:26} {f'{tw}x{th}':>10} {f'{ow}x{oh}':>10} {f'{ow - tw:+d}x{oh - th:+d}':>12}")


if __name__ == "__main__":
    main()
