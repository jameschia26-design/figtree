#!/usr/bin/env python3
"""Build parity/matrix.csv from the extracted spec and the local captures.

Status vocabulary (PLAN.md §5):
  spec      extracted facts exist, no behaviour check yet
  captured  a synthetic-fixture capture exists for the screen
  built     Figtree renders it
  pass      VM side-by-side + behaviour + golden numbers verified
  gap       known difference, reason in notes

The captures live outside the repo (vendor screenshots are never committed);
only their file names are cited.
"""
from __future__ import annotations

import csv
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SPEC = os.path.join(ROOT, "spec")
CAPTURES = os.path.expanduser("~/projects/peachtree-vm/captures")
OUT = os.path.join(ROOT, "parity", "matrix.csv")


def rows():
    dialogs = json.load(open(os.path.join(SPEC, "dialogs.json")))
    for key, d in sorted(dialogs.items()):
        dll, _, ident = key.partition(":")
        yield [f"dlg:{dll}:{ident}", "dialog", dll, ident, d["title"], "spec",
               f"{d['cx']}x{d['cy']}, {len(d['controls'])} controls"]
    views = json.load(open(os.path.join(SPEC, "views.json")))
    for name, v in sorted(views.items()):
        yield [f"view:{name}", "view", "Pchapp32.dll", name, v.get("title", ""), "spec",
               f"{len(v.get('fields', []))} fields, {len(v.get('filters', []))} filters"]
    forms_path = os.path.join(SPEC, "forms.json")
    if os.path.exists(forms_path):
        for name, f in sorted(json.load(open(forms_path)).items()):
            yield [f"form:{name}", "form", "Data1.cab", name,
                   f.get("description", "")[:60], "spec",
                   f"{len(f.get('items', []))} items"]
    for name in sorted(os.listdir(CAPTURES)) if os.path.isdir(CAPTURES) else []:
        if not name.startswith("p-") or not name.endswith(".png"):
            continue
        label = re.sub(r"^p-\d+-", "", name[:-4]).replace("-", " ")
        yield [f"cap:{name}", "capture", "vm", name, label, "captured", ""]


def main():
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    data = list(rows())
    with open(OUT, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["id", "kind", "source", "ref", "name", "status", "notes"])
        w.writerows(data)
    counts = {}
    for r in data:
        counts[r[5]] = counts.get(r[5], 0) + 1
    print(f"{len(data)} rows: {counts}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
