"""Tests for the CFB reader and .FRM fact extractor (stdlib unittest only)."""
import os
import struct
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.abspath(os.path.join(HERE, "..")))

import forms  # noqa: E402

FREE, END, FATSECT = 0xFFFFFFFF, 0xFFFFFFFE, 0xFFFFFFFD


def _dir_entry(name, kind, start, size, child=FREE):
    e = bytearray(128)
    raw = name.encode("utf-16-le") + b"\0\0"
    e[:len(raw)] = raw
    struct.pack_into("<H", e, 64, len(raw))
    struct.pack_into("<B", e, 66, kind)
    e[67] = 1  # black
    struct.pack_into("<III", e, 68, FREE, FREE, child)
    struct.pack_into("<I", e, 116, start)
    struct.pack_into("<Q", e, 120, size)
    return bytes(e)


def make_cfb(stream_name="Contents", payload=b"", n_sectors=8):
    """Tiny v3 CFB: 1 FAT sector, 1 dir sector, data in FAT sectors."""
    assert len(payload) <= n_sectors * 512
    h = bytearray(512)
    h[:8] = forms.MAGIC
    struct.pack_into("<HH", h, 24, 0x3E, 3)          # minor, major
    struct.pack_into("<H", h, 28, 0xFFFE)             # byte order
    struct.pack_into("<HH", h, 30, 9, 6)              # sector, mini shifts
    struct.pack_into("<I", h, 44, 1)                  # n FAT sectors
    struct.pack_into("<I", h, 48, 1)                  # first dir sector
    struct.pack_into("<I", h, 56, 4096)               # mini cutoff
    struct.pack_into("<I", h, 60, END)                # first miniFAT
    struct.pack_into("<I", h, 64, 0)
    struct.pack_into("<I", h, 68, END)                # first DIFAT
    struct.pack_into("<I", h, 72, 0)
    struct.pack_into("<I", h, 76, 0)                  # DIFAT[0] = FAT sector 0
    for i in range(1, 109):
        struct.pack_into("<I", h, 76 + 4 * i, FREE)

    fat = [FREE] * 128
    fat[0] = FATSECT
    fat[1] = END
    for i in range(n_sectors):
        s = 2 + i
        fat[s] = 2 + i + 1 if i + 1 < n_sectors else END

    directory = (
        _dir_entry("Root Entry", 5, END, 0, child=1)
        + _dir_entry(stream_name, 2, 2, len(payload))
        + b"\0" * 256
    )
    data = payload.ljust(n_sectors * 512, b"\0")
    return bytes(h) + struct.pack("<128I", *fat) + directory + data


class CFBTest(unittest.TestCase):
    def test_header_fat_and_stream(self):
        payload = b"\x04Text\x07INVOICE"
        payload += b"\x00" * (4096 - len(payload))
        doc = make_cfb(payload=payload)
        cfb = forms.CFB(doc)
        self.assertEqual(cfb.sector_size, 512)
        self.assertEqual(cfb.n_fat, 1)
        self.assertEqual(cfb.fat[0], FATSECT)
        self.assertEqual(cfb.chain(2), [2, 3, 4, 5, 6, 7, 8, 9])
        self.assertEqual(cfb.streams()["Contents"], payload)
        names = [(e["name"], e["kind"]) for e in cfb.entries()]
        self.assertIn(("Contents", 2), names)

    def test_rejects_non_cfb(self):
        with self.assertRaises(forms.CFBError):
            forms.CFB(b"not a compound file at all" + b"\0" * 600)

    def test_parse_item_record(self):
        def pstr(s):
            b = s.encode("latin-1")
            return bytes([len(b)]) + b

        seg = (pstr("Text") + pstr("INVOICE") + struct.pack("<i", 35)
               + pstr("Invoices/Pkg. Slips") + pstr("INV") + pstr("INVOICE")
               + b"\x00" * 8 + b"\x04Left" + b"\x00" * 12
               + b"\x00\x00\x00\x80" + struct.pack("<4i", 330, -312, 49, -492))
        item = forms.parse_item(seg)
        self.assertEqual(item["kind"], "text")
        self.assertEqual(item["name"], "INVOICE")
        self.assertEqual(item["layer"], "Invoices/Pkg. Slips")
        self.assertEqual(item["code"], "INV")
        self.assertEqual(item["align"], "Left")
        self.assertEqual(item["rect"]["w"], 281)
        self.assertEqual(item["confidence"], "hypothesis")


@unittest.skipUnless(os.path.isdir(forms.CACHE), "form cache from install CD absent")
class SmokeTest(unittest.TestCase):
    def test_all_cached_forms_parse(self):
        rules = forms.load_rules()
        seen = 0
        for fn in sorted(os.listdir(forms.CACHE)):
            if not fn.lower().endswith(".frm"):
                continue
            fact = forms.extract(os.path.join(forms.CACHE, fn), rules)
            self.assertTrue(fact["streams"], fn)
            self.assertIn("Contents", [s["name"] for s in fact["streams"]], fn)
            self.assertTrue(fact["page"].get("width_units"), fn)
            seen += 1
        self.assertGreater(seen, 0)


if __name__ == "__main__":
    unittest.main()
