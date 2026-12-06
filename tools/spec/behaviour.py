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


def mnemonic(text):
    """The Alt key letter the label advertises, ignoring an escaped ampersand."""
    i = 0
    while i < len(text) - 1:
        if text[i] == "&":
            if text[i + 1] == "&":
                i += 2
                continue
            letter = text[i + 1].upper()
            return letter if letter.isalnum() else None
        i += 1
    return None


CAPTIONED = {"STATIC", "CPTCHECKBOX", "ABD_CHECK", "BUTTON"}
CAPTION_WORDS = {
    "close", "help", "ok", "new", "save", "delete", "print", "cancel", "list", "post",
    "reports", "add", "edit", "done", "next", "back", "finish", "yes", "no", "apply",
    "search", "find", "clear", "lookup", "zoom", "undo", "view", "refresh", "select",
    "copy", "up", "down", "enable", "disable", "apply", "restore", "remove",
}


def drawn_label(text):
    """True when the template text is a caption rather than a resource name."""
    plain = text.replace("&", "").strip()
    if not plain:
        return False
    if " " in plain or ":" in plain or plain.lower() in CAPTION_WORDS:
        return True
    # A resource name such as NewEdit or PostGLS has capitals after the first
    # letter; a caption such as Close or Cancel does not.
    return plain[0].isupper() and plain[1:].islower()


def keyboard(controls):
    default = None
    escape = None
    mnemonics = {}
    for c in controls:
        cls = c["class"].upper()
        text = c.get("text", "")
        is_button = "BUTTON" in cls
        if is_button or cls in CAPTIONED:
            if (
                is_button
                and c.get("style", 0) & 0x1
                and c["id"] not in (1, 2, 7)
                and drawn_label(text)
            ):
                default = default or rebranded(text.replace("&", ""))
            if is_button and (c["id"] in (2, 7) or text.replace("&", "").lower() == "cancel"):
                escape = escape or rebranded(text.replace("&", ""))
        if cls in CAPTIONED and drawn_label(text):
            letter = mnemonic(text)
            if letter:
                mnemonics.setdefault(letter, []).append(rebranded(text.replace("&", "")))
    return {
        "enter": default or "no default button",
        "escape": escape or "no cancel button",
        "mnemonics": dict(sorted(mnemonics.items())),
        "unlabelled_buttons": [
            c["text"]
            for c in controls
            if "BUTTON" in c["class"].upper() and c.get("text") and not drawn_label(c["text"])
        ],
        "source": "captions and button styles in the template; a button whose text is a "
        "resource name draws its caption at run time, so its wording comes from the capture",
    }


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
        "keyboard": keyboard(controls),
        "defaults": "gap: template carries no default values",
        "validation": "gap: wording lives in spec/strings.json; which message each field raises is not proven yet",
        "posting": "gap: posting effect per dialog is not proven yet",
        "source": f"{dialog_id} template, control order",
    }

(ROOT / "spec/behaviour").mkdir(exist_ok=True)
(ROOT / "spec/behaviour/dialogs.json").write_text(json.dumps(out, indent=1))
print(f"behaviour for {len(out)} dialogs")
