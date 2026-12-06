#!/usr/bin/env python3
"""Tests build their own synthetic ZIP; no vendor or company file is used."""
from __future__ import annotations

import io
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
SCRIPT = HERE / "inspect.py"


def run(blob: bytes) -> subprocess.CompletedProcess:
    with tempfile.TemporaryDirectory() as d:
        path = Path(d) / "fixture.ptb"
        path.write_bytes(blob)
        return subprocess.run([sys.executable, str(SCRIPT), str(path)],
                              capture_output=True, text=True)


def make_zip() -> bytes:
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as zf:
        zf.writestr("COMPANY.DAT", b"FC" + bytes(4094))
        zf.writestr("~PVSW~.LOC", b"locator")
        zf.comment = b"FIGTREE-SYNTHETIC-COMMENT"
    return buf.getvalue()


class InspectTests(unittest.TestCase):
    def test_prints_proven_container_fields_then_refuses(self):
        p = run(make_zip())
        self.assertEqual(p.returncode, 2, p.stderr)
        out = p.stdout
        self.assertIn("container: ZIP (PKZIP)", out)
        self.assertIn("504b0304", out)
        self.assertIn("COMPANY.DAT", out)
        self.assertIn("~PVSW~.LOC", out)
        self.assertIn("FIGTREE-SYNTHETIC-COMMENT", out)
        self.assertIn("REFUSED: outer container printed above", p.stderr)

    def test_rejects_non_zip(self):
        p = run(b"not a backup")
        self.assertEqual(p.returncode, 2)
        self.assertIn("REFUSED", p.stderr)
        self.assertNotIn("container: ZIP", p.stdout)

    def test_rejects_trailing_bytes(self):
        blob = make_zip() + b"junk"
        p = run(blob)
        self.assertEqual(p.returncode, 2)
        self.assertIn("EOCD comment length does not end at EOF", p.stderr)


if __name__ == "__main__":
    unittest.main()
