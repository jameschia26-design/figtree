#!/usr/bin/env python3
"""Build spec/behaviour/dialogs.json from the extracted dialog templates.

The template order of the controls is the reference's tab order: Win32 adds
controls to the tab ring in creation order, and the extractor preserves the
order the resources list them. Defaults and validation wording cannot be read
from a template, so they are marked as gaps rather than invented.
"""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
dialogs = json.loads((ROOT / "spec/dialogs.json").read_text())
rebrand = json.loads((ROOT / "spec/rebrand.json").read_text())


def rebranded(text):
    for old, new in rebrand.get("words", {}).items():
        text = text.replace(old, new)
    return text


def focusable(control):
    cls = control["class"].upper()
    if control.get("style", 0) & 0x08000000:  # WS_DISABLED
        return False
    return cls not in {"STATIC", "PAW_FOLDERBORDER", "ABD_TOOLBACKGND", "ABD_LINE"}


out = {}
for dialog_id, dialog in dialogs.items():
    controls = dialog["controls"]
    out[dialog_id] = {
        "title": rebranded(dialog.get("title", "")),
        "size_dlu": [dialog["cx"], dialog["cy"]],
        "controls": len(controls),
        "tab_order": [
            {
                "id": c["id"],
                "class": c["class"],
                "label": rebranded(c.get("text", "").replace("&", "")),
            }
            for c in controls
            if focusable(c)
        ],
        "defaults": "gap: template carries no default values",
        "validation": "gap: wording lives in spec/strings.json; which message each field raises is not proven yet",
        "posting": "gap: posting effect per dialog is not proven yet",
        "source": f"{dialog_id} template, control order",
    }

(ROOT / "spec/behaviour").mkdir(exist_ok=True)
(ROOT / "spec/behaviour/dialogs.json").write_text(json.dumps(out, indent=1))
print(f"behaviour for {len(out)} dialogs")
