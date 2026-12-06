#!/usr/bin/env python3
"""Extract Peachtree 2010 UI facts into spec/ (clean-room facts only).

Usage:
  python3 tools/extract/specgen.py --out spec --matrix parity/matrix.csv

Reads the install CD cabinet at $FIGTREE_CD (default
~/projects/peachtree-vm/shared/PTCD/peachw/install/Data1.cab), caches the two
resource DLLs under reference/ (gitignored), and writes:

  spec/dialogs.json   every window template with control geometry
  spec/menus.json     every menu tree
  spec/strings.json   the string table, rebranded
  spec/rebrand.json   the one rewrite table
  parity/matrix.csv   one row per dialog, menu and string for tracking

No vendor binary, bitmap or help text is copied into spec/.
"""
from __future__ import annotations

import argparse
import csv
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cab  # noqa: E402
import pe  # noqa: E402

DEFAULT_CD = os.path.expanduser(
    "~/projects/peachtree-vm/shared/PTCD/peachw/install/Data1.cab"
)
# The two modules that carry the Win32 UI resources. Both are checked in Phase 1.
SOURCES = ("sppeachw.dll", "pawlegacy.dll", "Pchapp32.dll")
# Report and list definitions live in Pchapp32.dll as text resources.
VIEW_DLL = "Pchapp32.dll"

REBRAND = [
    [r"Peachtree Accounting", "Figtree"],
    [r"Peachtree Complete Accounting", "Figtree"],
    [r"Peachtree Premium Accounting", "Figtree"],
    [r"Peachtree Quantum", "Figtree"],
    [r"Peachtree", "Figtree"],
    [r"Sage Software", "Figtree"],
    [r"\bSage\b", "Figtree"],
    [r"www\.figtree\.com", ""],
    [r"\bfigtree\.com\b", ""],
]


def rebrand_text(s) -> str:
    if not isinstance(s, str):
        return str(s)
    for pat, rep in REBRAND:
        s = re.sub(pat, rep, s)
    return s


def ensure_sources(cd: str, cache: str) -> list[str]:
    paths = []
    for name in SOURCES:
        p = os.path.join(cache, name)
        if not os.path.exists(p):
            print(f"extracting {name} from {os.path.basename(cd)}")
            for _n, dest in cab.cab_read(cd, [name], cache):
                p = dest
        paths.append(p)
    return paths


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--cd", default=os.environ.get("FIGTREE_CD", DEFAULT_CD))
    ap.add_argument("--cache", default="reference/cd")
    ap.add_argument("--out", default="spec")
    ap.add_argument("--matrix", default="parity/matrix.csv")
    args = ap.parse_args()

    if not os.path.exists(args.cd):
        print(f"install CD cabinet not found: {args.cd}", file=sys.stderr)
        return 2

    os.makedirs(args.out, exist_ok=True)
    os.makedirs(os.path.dirname(args.matrix) or ".", exist_ok=True)
    with open(os.path.join(args.out, "rebrand.json"), "w") as f:
        json.dump(
            {
                "note": "Single rewrite table for user-visible vendor naming.",
                "rules": [{"pattern": p, "replace": r} for p, r in REBRAND],
            },
            f,
            indent=2,
        )
        f.write("\n")

    dialogs, menus, strings, views = {}, {}, [], {}
    rows = []
    for dll in ensure_sources(args.cd, args.cache):
        rf = pe.ResourceFile(dll)
        tag = os.path.basename(dll)
        for kind, key in ((5, "dialogs"), (4, "menus")):
            for name, blob in rf.resources(kind):
                ident = f"{tag}:{name}"
                try:
                    if key == "dialogs":
                        d = pe.parse_dialog(blob)
                        for c in d["controls"]:
                            c["class"] = str(c["class"])
                        d["title"] = rebrand_text(d["title"])
                        for c in d["controls"]:
                            c["text"] = rebrand_text(c["text"])
                        dialogs[ident] = d
                        rows.append(
                            [f"dlg:{name}", "dialog", tag, str(name), d["title"], "spec", f"{d['cx']}x{d['cy']}"]
                        )
                    else:
                        m = pe.parse_menu(blob)
                        _rebrand_tree(m["items"])
                        menus[ident] = m
                        rows.append([f"menu:{name}", "menu", tag, str(name), str(name), "spec", ""])
                except Exception as e:  # noqa: BLE001 - report and continue
                    print(f"skip {ident} ({kind}): {e}", file=sys.stderr)
        if tag == VIEW_DLL:
            for name, blob in rf.resources("VIEW"):
                try:
                    views[str(name)] = parse_view(blob)
                    rows.append(
                        [
                            f"view:{name}",
                            "view",
                            tag,
                            str(name),
                            views[str(name)]["title"],
                            "spec",
                            f"{len(views[str(name)]['fields'])} fields",
                        ]
                    )
                except Exception as e:  # noqa: BLE001
                    print(f"skip VIEW {name}: {e}", file=sys.stderr)
        for name, blob in rf.resources(6):
            for s in pe.parse_stringtable(name, blob):
                s["text"] = rebrand_text(s["text"])
                strings.append(s)

    strings.sort(key=lambda s: s["id"])
    with open(os.path.join(args.out, "dialogs.json"), "w") as f:
        json.dump(dialogs, f, indent=1, sort_keys=True)
        f.write("\n")
    with open(os.path.join(args.out, "menus.json"), "w") as f:
        json.dump(menus, f, indent=1, sort_keys=True)
        f.write("\n")
    with open(os.path.join(args.out, "strings.json"), "w") as f:
        json.dump(strings, f, indent=1)
        f.write("\n")

    with open(args.matrix, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["id", "kind", "source", "ref", "name", "status", "notes"])
        w.writerows(rows)

    with open(os.path.join(args.out, "views.json"), "w") as f:
        json.dump(views, f, indent=1, sort_keys=True)
        f.write("\n")

    print(
        f"{len(dialogs)} dialogs, {len(menus)} menus, {len(strings)} strings,"
        f" {len(views)} views,"
        f" {len(rows)} matrix rows"
    )
    return 0


# Observed column order of a VIEW field line (see spec/views.json note).
FIELD_COLUMNS = {
    "index": 0,
    "type": 1,
    "width": 14,
    "decimals": 15,
    "title": 16,
    "name": 20,
}


def parse_view(blob: bytes) -> dict:
    """Parse a VIEW text resource: header, filters, fields."""
    text = blob.decode("latin-1")
    section = None
    out = {"title": "", "version": "", "filters": [], "fields": [], "raw_note": ""}
    for line in text.splitlines():
        line = line.strip("\r")
        if line.startswith("START_OF_"):
            section = line[9:]
            continue
        if line.startswith("END_OF_"):
            section = None
            continue
        if not line:
            continue
        if section == "HEADER":
            if line.startswith("Version="):
                out["version"] = line.split("=", 1)[1].strip()
            continue
        if "," not in line:
            continue
        tokens = [t.strip() for t in line.split(",")]
        if section == "FILTERS":
            out["filters"].append(
                {
                    "index": tokens[0],
                    "kind": tokens[1] if len(tokens) > 1 else "",
                    "operator": tokens[2] if len(tokens) > 2 else "",
                    "field": tokens[3] if len(tokens) > 3 else "",
                    "title": tokens[4] if len(tokens) > 4 else "",
                    "choices": tokens[7:] if len(tokens) > 7 else [],
                    "raw": tokens,
                }
            )
        elif section == "FIELDS":
            def col(key):
                i = FIELD_COLUMNS[key]
                return tokens[i] if len(tokens) > i else ""

            out["fields"].append(
                {
                    "index": col("index"),
                    "type": col("type"),
                    "width": col("width"),
                    "decimals": col("decimals"),
                    "title": rebrand_text(col("title")),
                    "name": col("name"),
                    "raw": tokens,
                }
            )
    if out["fields"]:
        out["title"] = out["fields"][0]["title"]
    return out


def _rebrand_tree(items):
    for it in items:
        it["text"] = rebrand_text(it["text"])
        if "items" in it:
            _rebrand_tree(it["items"])


if __name__ == "__main__":
    raise SystemExit(main())
