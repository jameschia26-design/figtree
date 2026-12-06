#!/usr/bin/env python3
"""Classify the extracted message strings into spec/behaviour/messages.json.

The reference's strings carry a one-letter severity prefix (`*|` error,
`@|` warning, `%|` information) before the text. Classification is by that
prefix where present, and by wording otherwise. Nothing is invented: every
entry keeps its resource id and original text, rebranded through
spec/rebrand.json only.
"""
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
strings = json.loads((ROOT / "spec/strings.json").read_text())
rebrand = json.loads((ROOT / "spec/rebrand.json").read_text())["rules"]

PREFIX = {"*": "error", "@": "warning", "%": "information", "!": "question"}


def rewrite(text):
    for rule in rebrand:
        pattern = rule["pattern"]
        replacement = rule["replace"]
        text = re.sub(pattern, replacement, text)
    return text


def classify(text):
    for mark, kind in PREFIX.items():
        if text.startswith(f"{mark}|"):
            return kind, text[2:]
    low = text.lower()
    if low.endswith("?") or "do you want" in low or "are you sure" in low:
        return "question", text
    if re.search(r"\b(cannot|can not|is not allowed|must be|is required|invalid)\b", low):
        return "error", text
    return "text", text


buckets = {}
for entry in strings:
    kind, body = classify(entry["text"])
    if kind == "text":
        continue
    body = rewrite(body).strip()
    if not body or body.startswith("Edit->"):
        continue
    key = f"{kind}:{body}"
    buckets.setdefault(key, {"kind": kind, "text": body, "ids": []})["ids"].append(entry["id"])

messages = sorted(buckets.values(), key=lambda m: (m["kind"], m["text"]))
out = {
    "source": "spec/strings.json, classified by severity prefix and wording; rebranded through spec/rebrand.json",
    "status": "help-derived: wording comes from the extracted string table; which control raises it is not proven yet",
    "counts": {k: sum(1 for m in messages if m["kind"] == k)
               for k in ("error", "warning", "information", "question")},
    "messages": messages,
}
(ROOT / "spec/behaviour/messages.json").write_text(json.dumps(out, indent=1))
print(out["counts"], len(messages))
