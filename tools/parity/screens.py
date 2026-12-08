#!/usr/bin/env python3
"""Measures each rendered shell screen against its own VM capture.

The result is evidence, not a gate: the reference draws with its own fonts and
its hub screens are built from artwork we deliberately do not copy, so the pixel
mismatch is recorded beside the measurement and never used to judge layout. The
layout gate stays the control inventory and the behaviour tests, as PLAN.md
section 5 says.

    python3 tools/parity/screens.py [--write]

Writes spec/behaviour/screen-alignments.json with, per screen, the capture file
and the alignment the parity tool finds (scale, offset, mean absolute diff).
"""
import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
CAPTURES = ROOT.parent / "peachtree-vm" / "captures"
OUT = ROOT / "spec" / "behaviour" / "screen-alignments.json"

# screen slug -> capture file. Only pairs whose window is certainly the same one
# are listed; a wrong pairing would produce a meaningless number.
PAIRS = {
    "startup": "p-361-startup-screen.png",
    "business-status": "p-115-hub-business-status.png",
    "hub-business-status": "p-115-hub-business-status.png",
    "hub-customers-sales": "p-117-hub-customers-sales.png",
    "hub-vendors-purchases": "p-116-hub-vendors-purchases.png",
    "hub-inventory-services": "p-122-hub-inventory-services.png",
    "hub-employees-payroll": "p-118-hub-employees-payroll.png",
    "hub-banking": "p-119-hub-banking.png",
    "hub-company": "p-121-hub-company.png",
    "sales-orders": "p-658-sales-orders-window.png",
    "credit-memos": "p-209-credit-memos.png",
    "select-for-deposit": "p-208-select-for-deposit.png",
    "inventory-adjustments": "p-215-inventory-adjustments.png",
    "assemblies": "p-322-build-unbuild-assemblies.png",
    "account-reconciliation": "p-207-account-reconciliation.png",
    "account-register": "p-206-account-register.png",
    "maintain-budgets": "p-217-maintain-budgets.png",
    "write-checks": "p-189-write-checks.png",
    "jobs": "p-43-maintain-jobs.png",
    "sales-invoice": "p-160-sales-invoicing-invoice.png",
    "purchase-invoice": "p-161-purchases-receive-inventory.png",
    "customer-list": "p-01-customers-list.png",
    "vendor-list": "p-09-vendor-list.png",
    "account-list": "p-133-account-list.png",
    "general-journal-list": "p-16-general-journal-list.png",
    "action-items": "p-34-action-items.png",
    "daily-register": "p-371-daily-register.png",
    "maintain-employees": "p-387-maintain-employees-general.png",
    "payroll-entry": "p-404-payroll-entry.png",
    "open-company": "p-360-open-company.png",
    "about": "p-344-about.png",
    "data-verification": "p-346-data-verification.png",
    "internet-setup": "p-342-internet-connection-setup.png",
    "backup": "p-349-back-up-company.png",
    "auto-backup": "p-647-peachtree-automatic-backup.png",
    "import-export": "p-554-select-import-export.png",
    "restore": "p-561-restore-wizard-select-backup-file.png",
}

LINE = re.compile(
    r"best scale (?P<scale>[\d.]+) at \((?P<x>\d+), (?P<y>\d+)\), mean abs diff (?P<mae>[\d.]+)"
)


def measure(ours: pathlib.Path, theirs: pathlib.Path):
    run = subprocess.run(
        [
            "cargo",
            "run",
            "-q",
            "-p",
            "figtree-parity",
            "--",
            "align",
            "--figtree",
            str(ours),
            "--vm",
            str(theirs),
        ],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    match = LINE.search(run.stdout or "")
    if not match:
        return None
    return {
        "scale": float(match["scale"]),
        "offset": [int(match["x"]), int(match["y"])],
        "mean_abs_diff": float(match["mae"]),
    }


def main() -> int:
    screens = ROOT / "out" / "screens"
    result = {
        "note": (
            "evidence only: the reference's fonts and its hub artwork cannot be copied, "
            "so a screen's pixel mismatch is never the layout gate"
        ),
        "screens": {},
    }
    missing = []
    for slug, capture in sorted(PAIRS.items()):
        ours = screens / f"{slug}.png"
        theirs = CAPTURES / capture
        if not ours.exists():
            missing.append(f"{slug}: no render (run the render_screens test)")
            continue
        if not theirs.exists():
            missing.append(f"{slug}: capture {capture} is missing")
            continue
        found = measure(ours, theirs)
        if found is None:
            missing.append(f"{slug}: the parity tool returned no alignment")
            continue
        result["screens"][slug] = {"capture": capture, **found}
        print(f"{slug:<20} {capture:<48} {found}")
    if missing:
        print("not measured:")
        for line in missing:
            print("  " + line)
    if "--write" in sys.argv:
        OUT.write_text(json.dumps(result, indent=1, sort_keys=True) + "\n")
        print(f"wrote {OUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
