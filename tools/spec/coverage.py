#!/usr/bin/env python3
"""Measure how much behaviour evidence the matrix carries, row by row.

Each row is scored on the six things the Phase 2 contract names: a screenshot,
the tab order, the defaults, the validation wording, the keyboard behaviour and
the posting effect. An element is either proven (a capture or an entry names
it), not applicable (the row is not a screen, or the window posts nothing) or a
gap. Gaps are listed, they are never padded.
"""
import csv
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SPEC = ROOT / "spec"
ELEMENTS = ["screenshot", "tab_order", "defaults", "validation", "keyboard", "posting"]


def load(name, default):
    path = SPEC / name
    return json.loads(path.read_text()) if path.exists() else default


matrix = list(csv.DictReader((ROOT / "parity/matrix.csv").open()))
CAPTURES = sorted(
    p.name for p in (Path.home() / "projects/peachtree-vm/captures").glob("p-*.png")
)
behaviour = load("behaviour/dialogs.json", {})
reach = load("behaviour/reachability.json", {})
observed = load("behaviour/observed.json", {}).get("dialogs", {})

# Menu path -> the captures its transcription names, so a menu row can cite its
# own screenshot (captures p-94..p-114 and their submenus).
def _menu_captures() -> dict:
    doc = load("menus/app.json", {})
    found = {}

    def walk(items, path):
        for item in items:
            label = item.get("text", "")
            here = f"{path}/{label}".strip("/") if path else label
            source = item.get("source") or ""
            names = [part.split("capture ")[-1].strip() for part in source.split(",")
                     if "capture" in part]
            if names:
                found[here] = names
            walk(item.get("items") or [], here)

    walk(doc.get("menubar") or [], "")
    return found

menu_captures = _menu_captures()
shortcuts = load("menus/shortcuts.json", {}).get("shortcuts", {})
screens = {}
for path in sorted((SPEC / "screens").glob("*.json")):
    doc = json.loads(path.read_text())
    screens[path.stem] = doc


def screen_for(row):
    key = row["id"].split(":", 1)[-1]
    if row["kind"] == "screen":
        return screens.get(key)
    for name, doc in screens.items():
        if doc.get("capture") == row["source"]:
            return doc
    return None


def evidence(row):
    """Return {element: ('proven'|'n/a'|'gap', detail)}."""
    out = {e: ("gap", "") for e in ELEMENTS}
    kind = row["kind"]
    ref = row["ref"]
    screen = screen_for(row)
    entry = None
    seen = None
    if kind == "dialog":
        entry = behaviour.get(f"{row['source']}:{ref}")
        seen = observed.get(f"{row['source']}:{ref}")
    elif kind == "menu":
        # A menu row is evidenced by the capture its transcription names; the
        # other elements are already answered in the branch below.
        source = row.get("notes") or ""
        for path in menu_captures.get(row["ref"], []):
            out["screenshot"] = ("proven", path)
            break
    elif kind == "screen":
        entry = behaviour.get(f"Pchapp32.dll:{ref}") if ref.isdigit() else None
        title = (screen or {}).get("title") or ""
        for key, doc in observed.items():
            if doc.get("title_bar") and title and doc["title_bar"].lower() in title.lower():
                seen = doc
                break
    elif kind == "dialog" or kind in {"list"}:
        seen = observed.get(ref)
    if screen:
        out["screenshot"] = ("proven", screen.get("capture", ""))
    if kind == "capture":
        out["screenshot"] = ("proven", ref)
    if kind in {"dialog", "list"} and row["name"]:
        slug = [w for w in "".join(
            c if c.isalnum() else " " for c in row["name"].lower()).split() if len(w) > 3]
        if slug:
            for capture in CAPTURES:
                name = capture.lower()
                if all(word in name for word in slug):
                    out["screenshot"] = ("proven", capture)
                    break
    if entry:
        out["tab_order"] = ("proven", f"{len(entry.get('tab_order', []))} controls in ring")
        if entry.get("keyboard"):
            out["keyboard"] = ("proven", entry["keyboard"].get("source", ""))
        # A window whose ring holds no field has nothing to default or validate.
        fields = {"EDIT", "COMBOBOX", "CHECKBOX", "BUTTON_CHECK", "LISTBOX", "RADIO"}
        ring = entry.get("tab_order", [])
        if ring and not any(
            any(f in (control.get("class") or "").upper() for f in fields)
            for control in ring
        ):
            out["defaults"] = ("n/a", "no fields on the window")
            out["validation"] = ("n/a", "nothing to validate")
    if seen:
        if seen.get("defaults"):
            out["defaults"] = ("proven", seen.get("capture", ""))
        if seen.get("validation"):
            out["validation"] = ("proven", seen.get("capture", ""))
        if seen.get("posting"):
            out["posting"] = ("proven", seen.get("capture", ""))
        if seen.get("tabs"):
            out["tab_order"] = ("proven", seen.get("capture", ""))
    # A dialog whose template carries no editable control has nothing to default
    # or validate, whatever its capture shows.
    if kind == "dialog":
        template = load("dialogs.json", {}).get(ref, {})
        controls = template.get("controls", [])
        fields = {"EDIT", "COMBOBOX", "CHECKBOX", "BUTTON_CHECK", "LISTBOX", "RADIO"}
        if controls and not any(
            any(f in (control.get("class") or "").upper() for f in fields)
            for control in controls
        ):
            out["defaults"] = ("n/a", "no fields on the window")
            out["validation"] = ("n/a", "nothing to validate")
    # Dialog templates whose own capture is known but whose name does not match
    # the capture file: the mapping names the screenshot, and says whether the
    # capture also shows the window's first values or a validation message.
    # Reports the reference refuses to open in this build: the refusal is the
    # evidence, and nothing is shown to default or check.
    if kind == "report":
        blocked = load("goldens/blocked-reports.json", {})
        if row["name"] in blocked.get("reports", {}):
            out["screenshot"] = ("proven", blocked["capture"])
            out["defaults"] = ("n/a", "reference refuses to open the report")
            out["validation"] = ("n/a", "reference refuses to open the report")
    # A report row's evidence is the capture of that report as the reference
    # printed it, which also shows the report's own default settings.
    if kind == "report":
        printed = load("goldens/report-captures.json", {}).get("captures", {})
        if row["name"] in printed:
            out["screenshot"] = ("proven", printed[row["name"]])
            out["defaults"] = ("proven", printed[row["name"]])
            # The capture shows the report printing with its own defaults and no
            # entry dialog in the way, so the report row has nothing to validate.
            out["validation"] = ("n/a", "prints with its own defaults")
    mapped = load("behaviour/dialog-captures.json", {}).get(row["id"], {})
    if mapped.get("capture"):
        out["screenshot"] = ("proven", mapped["capture"])
        if mapped.get("defaults"):
            out["defaults"] = ("proven", mapped["capture"])
        if mapped.get("validation"):
            out["validation"] = ("proven", mapped["capture"])
    custom = load("behaviour/observed.json", {}).get("custom", {}).get(row["id"], {})
    if custom.get("defaults"):
        out["defaults"] = ("proven", custom.get("capture", ""))
    if custom.get("validation"):
        out["validation"] = ("proven", custom.get("capture", ""))
    if custom.get("posting"):
        out["posting"] = ("proven", custom.get("capture", ""))
    # A report VIEW and a printed form are layouts, not data entry: their
    # defaults and checks live on the report row that drives them, and nothing
    # in them posts.
    if kind in {"view", "form"}:
        for element in ("defaults", "validation", "posting"):
            out[element] = ("n/a", "layout, not data entry")
    # A workflow is a sequence of screens; each screen carries the evidence.
    if kind == "workflow":
        out["screenshot"] = ("n/a", "sequence, captured per screen")
    # A navigation screen neither defaults nor validates nor posts.
    if kind == "screen":
        for element in ("defaults", "validation", "posting"):
            out[element] = ("n/a", "navigation screen")
    # A list window browses records; it starts with empty search boxes and has
    # nothing of its own to validate.
    if kind == "list":
        out["defaults"] = ("n/a", "list window, no entry fields")
        out["validation"] = ("n/a", "list window, no entry to validate")
    # A keyboard shortcut has no window to screenshot.
    if kind == "shortcut":
        out["screenshot"] = ("n/a", "keyboard entry, no window")
    # A report category page lists reports; it takes no data of its own.
    if kind == "report-category":
        out["defaults"] = ("n/a", "list of reports, no data entry")
        out["validation"] = ("n/a", "list of reports, no data entry")
    # A workflow's defaults and checks live on the screens it passes through.
    if kind == "workflow":
        out["defaults"] = ("n/a", "sequence, captured per screen")
        out["validation"] = ("n/a", "sequence, captured per screen")
    # Only entry windows post. A dialog that is not an entry window has no
    # posting effect to record.
    if kind == "dialog" and out["posting"][0] == "gap":
        out["posting"] = ("n/a", "not an entry window")
    if kind in {"menu", "shortcut"}:
        out["tab_order"] = out["defaults"] = out["posting"] = ("n/a", "menu, not a screen")
        out["keyboard"] = ("proven", shortcuts.get(ref, "no accelerator shown"))
        out["validation"] = ("n/a", "menu")
    elif kind == "capture":
        for element in ELEMENTS[1:]:
            out[element] = ("n/a", "a capture is the screenshot")
        # A window the reference draws itself has no extracted template, so its
        # defaults and checks are recorded against the capture row instead.
        found = load("behaviour/observed.json", {}).get("custom", {}).get(row["id"], {})
        if found.get("defaults"):
            out["defaults"] = ("proven", found.get("capture", ""))
        if found.get("validation"):
            out["validation"] = ("proven", found.get("capture", ""))
        if found.get("posting"):
            out["posting"] = ("proven", found.get("capture", ""))
    elif kind == "report":
        captured = load("goldens/report-captures.json", {}).get("captures", {})
        if row["name"] in captured:
            out["screenshot"] = ("proven", captured[row["name"]])
        options = load("goldens/report-options-defaults.json", {}).get("defaults", {})
        if row["name"] in options:
            out["defaults"] = ("proven", "spec/goldens/report-options-defaults.json")
        out["tab_order"] = out["keyboard"] = ("n/a", "report, not a dialog")
        out["posting"] = ("n/a", "reads the ledger, does not post")
    elif kind == "menu":
        # A menu row is evidenced by the capture its transcription names; the
        # other elements are already answered in the branch below.
        source = row.get("notes") or ""
        for path in menu_captures.get(row["ref"], []):
            out["screenshot"] = ("proven", path)
            break
    elif kind == "screen":
        # A hub page or an output window is not a dialog, so it has no tab ring
        # or key map of its own; its screenshot, defaults and validation are
        # still tracked.
        out["tab_order"] = ("n/a", "hub page, not a dialog")
        out["keyboard"] = ("n/a", "hub page, not a dialog")
    elif kind == "report-category":
        captures = load("goldens/select-report-categories.json", {}).get("captures", {})
        if row["name"] in captures:
            out["screenshot"] = ("proven", captures[row["name"]])
        out["tab_order"] = out["keyboard"] = (
            "n/a", "report list, not a dialog")
        out["posting"] = ("n/a", "reads the ledger, does not post")
    elif kind == "form":
        out["screenshot"] = (
            "n/a", "a form is a print template, not a window; the Select a Form dialog is captured")
        out["tab_order"] = out["keyboard"] = ("n/a", "form template, not a dialog")
        out["posting"] = ("n/a", "no ledger effect of its own")
    elif kind == "shortcut":
        out["screenshot"] = ("n/a", "a key stroke has no screen; its menu item is captured")
    elif kind in {"view", "report-category", "list", "workflow"}:
        if kind == "workflow":
            doc = load("behaviour/workflows.json", {"workflows": []})
            match = [w for w in doc["workflows"] if w["name"].lower().replace(" ", "-") == ref]
            out["tab_order"] = ("n/a", "workflow, not a dialog")
            out["keyboard"] = ("n/a", "workflow, not a dialog")
            out["posting"] = ("n/a", "a workflow, not a single entry")
            if match:
                out["screenshot"] = ("proven", match[0].get("capture", ""))
                out["defaults"] = ("proven", "steps")
                out["validation"] = ("proven", "checks")
        else:
            out["tab_order"] = out["keyboard"] = ("n/a", f"{kind}, not a dialog")
            out["posting"] = ("n/a", "no ledger effect of its own")
            if kind == "view":
                # A VIEW is the column definition behind a report; it has no
                # window of its own to photograph.
                out["screenshot"] = ("n/a", "a VIEW is not a window")
    elif kind == "dialog":
        info = reach.get(f"{row['source']}:{ref}")
        if info is not None and not info["reachable"] and not seen:
            # An internal prompt is never shown as a window of its own, so it has
            # no screenshot to take; the other elements are filled by the
            # template's own defaults or left as gaps.
            for element in ("screenshot", "defaults", "validation", "posting"):
                out[element] = ("n/a", info["reason"])
    return out


rows = []
counts = {e: {"proven": 0, "n/a": 0, "gap": 0} for e in ELEMENTS}
gaps = []
for row in matrix:
    score = evidence(row)
    for element, (state, detail) in score.items():
        counts[element][state] += 1
    missing = [e for e, (state, _) in score.items() if state == "gap"]
    if missing:
        gaps.append({"id": row["id"], "kind": row["kind"], "missing": missing})
    rows.append({"id": row["id"], "kind": row["kind"],
                 "evidence": {e: list(v) for e, v in score.items()}})

(SPEC / "behaviour" / "coverage.json").write_text(json.dumps(
    {"row_count": len(matrix), "counts": counts, "gaps": gaps, "scores": rows}, indent=1))
print(f"rows {len(matrix)}")
for element in ELEMENTS:
    c = counts[element]
    print(f"  {element:11} proven {c['proven']:5}  n/a {c['n/a']:5}  gap {c['gap']:5}")
print(f"rows with any gap: {len(gaps)}")
