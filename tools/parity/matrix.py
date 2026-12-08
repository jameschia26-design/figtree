#!/usr/bin/env python3
"""Build parity/matrix.csv from the extracted spec and the local captures.

Status vocabulary (PLAN.md §5):
  spec      extracted facts exist, no behaviour check yet
  captured  a synthetic-fixture capture exists for the screen
  evidence  a VM screenshot kept as proof; not itself a parity target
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


REPORT_FILES = ["report-selector.json", "report-categories.json"]
CATEGORY_KEYS = ["financial_statements", "general_ledger", "inventory"]

LISTS = [
    ("Customers", "p-157-maintain-customers-tab-1.png", "customer list window, spec/screens/customers-list.json"),
    ("Vendors", "p-171-maintain-vendors-tab-1.png", "vendor list window, spec/screens/vendors-list.json"),
    ("Chart of Accounts", "p-172-accounts-list.png", "accounts list, spec/screens/accounts-list.json"),
    ("General Journal", "p-168-general-journal-list.png", "journal list, spec/screens/general-journal-list.json"),
    ("Employees", "p-170-maintain-employees.png", "employee list, spec/screens/maintain-employees-general.json"),
    ("Inventory Items", "p-167-maintain-inventory-items.png", "item list, spec/screens/maintain-inventory-items-general.json"),
    ("Action Items", "p-165-action-items.png", "task list, spec/screens/action-items.json"),
    ("Sales Invoice List", "p-573-sales-invoice-list.png", "list window, crates/figtree-app/src/lists_window.rs"),
    ("Payment List", "p-559-payment-list.png", "list window, crates/figtree-app/src/lists_window.rs"),
    ("Write Checks List", "p-582-write-checks-list.png", "list window, crates/figtree-app/src/lists_window.rs"),
]


def load_report_categories():
    """Every report the Select a Report or Form window lists, by category."""
    out = []
    for filename in REPORT_FILES:
        path = os.path.join(SPEC, "goldens", filename)
        if not os.path.exists(path):
            continue
        doc = json.load(open(path))
        keys = ["categories"] if filename == "report-categories.json" else CATEGORY_KEYS
        for key in keys:
            block = doc.get(key)
            if isinstance(block, list):
                block = {key.replace("_", " ").title(): block}
            if not isinstance(block, dict):
                continue
            for category, reports in block.items():
                for entry in reports:
                    if isinstance(entry, dict):
                        name, description = entry.get("name", ""), entry.get("description", "")
                    elif isinstance(entry, list):
                        name, description = entry[0], entry[1]
                    else:
                        name, description = str(entry), ""
                    out.append([f"report:{category}/{name}", "report", "vm", category,
                                name, "spec", description[:80]])
    return out


def workflows():
    """Behaviour documents: each one is a workflow a user performs."""
    path = os.path.join(SPEC, "behaviour")
    listing = os.path.join(path, "workflows.json")
    if os.path.exists(listing):
        for entry in json.load(open(listing)).get("workflows", []):
            yield (entry["name"].lower().replace(" ", "-"), entry.get("capture", ""),
                   f"{len(entry.get('steps', []))} steps, {len(entry.get('checks', []))} checks",
                   entry.get("status", "spec"))
        return
    if not os.path.isdir(path):
        return
    for name in sorted(os.listdir(path)):
        if not name.endswith(".json") or name in {"messages.json", "dialogs.json"}:
            continue
        doc = json.load(open(os.path.join(path, name)))
        source = doc.get("capture") or doc.get("source") or ""
        note = doc.get("title") or doc.get("summary") or ""
        yield name[:-5], source, str(note)[:80], "spec"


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
    appmenu = os.path.join(SPEC, "menus", "app.json")
    if os.path.exists(appmenu):
        doc = json.load(open(appmenu))
        for top in doc["menubar"]:
            path = top["text"]
            yield [f"menu:{path}", "menu", "capture", path, path,
                   "captured" if top.get("captured") else "spec",
                   f"{len(top.get('items', []))} items" if top.get("items") else "not transcribed"]
            stack = [(path, top)]
            while stack:
                parent, node = stack.pop()
                for item in node.get("items", []):
                    if item.get("kind") == "separator" or not item.get("text"):
                        continue
                    full = f"{parent}/{item['text']}"
                    yield [f"menu:{full}", "menu", "capture", full, item["text"],
                           "captured" if node.get("captured") else "spec",
                           item.get("kind", "item") + (", disabled" if item.get("disabled") else "")]
                    stack.append((full, item))
    selector = os.path.join(SPEC, "goldens", "report-selector.json")
    if os.path.exists(selector):
        for name in json.load(open(selector)).get("categories", []):
            yield [f"report-category:{name}", "report-category", "vm", "Select a Report or Form",
                   name, "spec", "left-hand category list"]
    for row in load_report_categories():
        yield row
    for name, source, note in LISTS:
        yield [f"list:{name}", "list", "capture", source, name, "built", note]
    for name, source, note, status in workflows():
        yield [f"workflow:{name}", "workflow", f"spec/behaviour/{name}.json", source,
               name, status, note]
    shortcut_path = os.path.join(SPEC, "menus", "shortcuts.json")
    if os.path.exists(shortcut_path):
        doc = json.load(open(shortcut_path))
        for path, keys in doc.get("shortcuts", {}).items():
            # Read off the menu capture and held by a test that fails if the
            # menu stops advertising it, so the row is built rather than a
            # picture waiting for work.
            yield [f"shortcut:{path}", "shortcut", "capture", path, keys, "built",
                   "accelerator read off the menu capture; drawn on the item and "
                   "held by menu_wiring.rs every_captured_shortcut_is_shown"]
    screen_dir = os.path.join(SPEC, "screens")
    if os.path.isdir(screen_dir):
        for name in sorted(os.listdir(screen_dir)):
            if not name.endswith(".json"):
                continue
            doc = json.load(open(os.path.join(screen_dir, name)))
            yield [f"screen:{name[:-5]}", "screen", "capture", doc.get("capture", ""),
                   doc.get("title", ""), "captured",
                   f"{len(doc.get('fields', []))} fields, {len(doc.get('buttons', []))} buttons"]
    for name in sorted(os.listdir(CAPTURES)) if os.path.isdir(CAPTURES) else []:
        if not name.startswith("p-") or not name.endswith(".png"):
            continue
        label = re.sub(r"^p-\d+-", "", name[:-4]).replace("-", " ")
        # A screenshot is evidence for a screen, dialog, menu or report row; the
        # parity gate counts those rows, not the pictures.
        yield [f"cap:{name}", "evidence", "vm", name, label, "evidence", ""]


def apply_overrides(data):
    """Statuses and notes proven by evidence, kept outside the generator.

    `parity/status.json` maps a matrix id to `{"status": ..., "notes": ...}`.
    Regenerating the matrix must never lose a verified row.
    """
    path = os.path.join(os.path.dirname(OUT), "status.json")
    if not os.path.exists(path):
        return data
    overrides = json.load(open(path))
    for row in data:
        fix = overrides.get(row[0])
        if not fix:
            continue
        if fix.get("status"):
            row[5] = fix["status"]
        if fix.get("notes"):
            row[6] = fix["notes"]
    return data


def annotate_unreachable(data):
    """Say, on every extracted-only dialog row, why it has no behaviour check.

    `spec/behaviour/reachability.json` records whether any captured menu, hub
    tile or window opens each template. A row that no captured path reaches can
    never be observed in the reference, so its note says so instead of leaving
    the row unexplained.
    """
    path = os.path.join(SPEC, "behaviour", "reachability.json")
    if not os.path.exists(path):
        return data
    reach = json.load(open(path))
    for row in data:
        if row[1] != "dialog" or row[5] != "spec" or row[6]:
            continue
        found = reach.get(f"{row[2]}:{row[3]}")
        if found and not found.get("reachable"):
            row[6] = (
                "extracted layout only; "
                + found.get("reason", "no captured path opens it")
            )
    return data


def main():
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    data = annotate_unreachable(apply_overrides(list(rows())))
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
