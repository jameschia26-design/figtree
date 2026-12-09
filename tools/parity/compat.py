#!/usr/bin/env python3
"""Diff two imports of the same backup, field by field.

Called by the compatibility check once the fixture is out of the VM: both
applications export the same shape (see spec/compat/expected.json — company,
accounts, journals, journal_totals), and this prints every disagreement in
cents rather than the first one, so one run shows the whole gap.

    python3 tools/parity/compat.py left.json right.json
    python3 tools/parity/compat.py --self-check

Exit status is 0 only when nothing differs.
"""
import json
import sys
from decimal import Decimal


def cents(text):
    return int((Decimal(str(text).replace(",", "")) * 100).to_integral_value())


def rows(doc):
    """Account totals and journal lines as comparable plain dicts."""
    accounts = {
        a["number"]: (cents(a.get("debit", 0)), cents(a.get("credit", 0)))
        for a in doc.get("accounts", [])
    }
    journals = {}
    for entry in doc.get("journals", []):
        key = (entry.get("date", ""), entry.get("reference", ""))
        journals[key] = [
            (line.get("account", ""), cents(line.get("debit", 0)), cents(line.get("credit", 0)))
            for line in entry.get("lines", [])
        ]
    return accounts, journals


def compare(left, right):
    problems = []
    la, lj = rows(left)
    ra, rj = rows(right)
    for number in sorted(set(la) | set(ra)):
        if number not in ra:
            problems.append(f"account {number} only on the left")
        elif number not in la:
            problems.append(f"account {number} only on the right")
        elif la[number] != ra[number]:
            problems.append(
                f"account {number}: left debit {la[number][0]} credit {la[number][1]}, "
                f"right debit {ra[number][0]} credit {ra[number][1]}"
            )
    for key in sorted(set(lj) | set(rj)):
        if key not in rj:
            problems.append(f"journal {key} only on the left")
        elif key not in lj:
            problems.append(f"journal {key} only on the right")
        elif lj[key] != rj[key]:
            problems.append(f"journal {key}: left {lj[key]} right {rj[key]}")
    lt = left.get("journal_totals", {})
    rt = right.get("journal_totals", {})
    for side in ("debit", "credit"):
        if cents(lt.get(side, 0)) != cents(rt.get(side, 0)):
            problems.append(f"journal total {side}: left {lt.get(side)} right {rt.get(side)}")
    if left.get("company") != right.get("company"):
        problems.append(f"company: left {left.get('company')!r} right {right.get('company')!r}")
    return problems


def self_check():
    doc = json.load(open("spec/compat/expected.json"))
    assert compare(doc, doc) == [], "a document must not differ from itself"
    changed = json.loads(json.dumps(doc))
    changed["accounts"][0]["debit"] = "3000.01"
    problems = compare(doc, changed)
    assert len(problems) == 1 and problems[0].startswith("account 1010"), problems
    changed = json.loads(json.dumps(doc))
    changed["journals"][1]["lines"][0]["debit"] = "1251.00"
    assert any("journal" in p for p in compare(doc, changed)), "a changed line must be reported"
    print("self-check ok")


def main(argv):
    if len(argv) == 2 and argv[1] == "--self-check":
        self_check()
        return 0
    if len(argv) != 3:
        print(__doc__)
        return 2
    left = json.load(open(argv[1]))
    right = json.load(open(argv[2]))
    problems = compare(left, right)
    for problem in problems:
        print(problem)
    print(f"{len(problems)} difference(s)")
    return 0 if not problems else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
