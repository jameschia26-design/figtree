#!/usr/bin/env python3
"""Which dialog templates a user can actually open.

A dialog is counted reachable when its title's own words appear in a captured
menu item, a hub tile or a captured window title. Everything else is an internal
template: a prompt, a wizard page or a picker that only a running window raises,
so it has no menu path of its own. The list is evidence of what the VM has shown,
not a guess at what exists.
"""
import glob
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SPEC = ROOT / "spec"


def words(text):
    plain = re.sub(r"[^a-z0-9 ]", " ", text.lower())
    return [w for w in plain.split() if len(w) > 3]


known = []
app = json.loads((SPEC / "menus" / "app.json").read_text())


def walk(node):
    if node.get("text"):
        known.append(re.sub(r"[^a-z0-9 ]", " ", node["text"].lower()))
    for item in node.get("items", []):
        walk(item)


for top in app["menubar"]:
    walk(top)
for path in glob.glob(str(SPEC / "screens" / "*.json")):
    doc = json.loads(Path(path).read_text())
    known.extend(t.lower() for t in doc.get("tiles", []))
    if doc.get("title"):
        known.append(re.sub(r"[^a-z0-9 ]", " ", doc["title"].lower()))

out = {}
for key, dialog in json.loads((SPEC / "dialogs.json").read_text()).items():
    title = dialog.get("title", "")
    target = words(title)
    # A title that is only the brand name names nothing: every capture would
    # match it, so those prompts count as unreachable until one is seen.
    generic = {"figtree", "addon"}
    reachable = (
        bool(target)
        and not set(target).issubset(generic)
        and any(all(w in k for w in target) for k in known)
    )
    out[key] = {
        "title": dialog.get("title", ""),
        "reachable": reachable,
        "reason": "a captured menu, hub tile or window title names it"
        if reachable
        else "no captured menu, hub tile or window opens this template directly",
    }

(SPEC / "behaviour" / "reachability.json").write_text(json.dumps(out, indent=1))
reachable = sum(1 for v in out.values() if v["reachable"])
print(f"reachable {reachable} of {len(out)} dialog templates")
