import struct
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import ddf  # noqa: E402

PAGE = 4096


def file_row(fid, name, loc, flags=0):
    row = bytearray(107)
    struct.pack_into("<H", row, 0, fid)
    row[2:22] = name.encode().ljust(20, b" ")
    row[22:86] = loc.encode().ljust(64, b" ")
    struct.pack_into("<H", row, 86, flags)
    return bytes(row)


def field_row(fid, file_id, name, type_code, offset, length, dec=0, flags=0):
    row = bytearray(66)
    struct.pack_into("<HH", row, 0, fid, file_id)
    row[4:24] = name.encode().ljust(20, b" ")
    row[24] = type_code
    struct.pack_into("<H", row, 25, offset)
    struct.pack_into("<H", row, 27, length)
    row[29] = dec
    struct.pack_into("<H", row, 30, flags)
    return bytes(row)


def index_row(file_id, field_id, number, part, unique):
    row = bytearray(36)
    struct.pack_into("<HHHHH", row, 0, file_id, field_id, number, part,
                     0 if unique else 0x10)
    return bytes(row)


def ddf_file(rows, record_length):
    header = bytearray(PAGE)
    header[0:2] = b"FC"
    struct.pack_into("<H", header, 0x2A, PAGE)
    struct.pack_into("<H", header, 0x18, record_length)
    struct.pack_into("<I", header, 0x1C, len(rows))
    page = bytearray(PAGE)
    page[4] = 0x44
    for i, row in enumerate(rows):
        start = 18 + i * record_length
        page[start:start + record_length] = row
    return bytes(header + page)


class RowTests(unittest.TestCase):
    def test_file_row(self):
        got = ddf.parse_file_row(file_row(30, "Chart", ".\\CHART.DAT"))
        self.assertEqual(got, {"id": 30, "name": "Chart",
                               "file": ".\\CHART.DAT", "flags": 0})

    def test_field_row(self):
        got = ddf.parse_field_row(
            field_row(1000, 30, "AccountID", 11, 2, 16, dec=0))
        self.assertEqual(got["name"], "AccountID")
        self.assertEqual(got["type_code"], 11)
        self.assertEqual((got["offset"], got["length"]), (2, 16))

    def test_index_row(self):
        got = ddf.parse_index_row(index_row(30, 1000, 0, 0, unique=True))
        self.assertTrue(got["flags"] & 0x10 == 0)
        self.assertEqual((got["file_id"], got["field_id"]), (30, 1000))

    def test_blank_slots_skipped(self):
        self.assertIsNone(ddf.parse_file_row(b"\xff" * 107))
        self.assertIsNone(ddf.parse_field_row(b"\xff" * 66))
        self.assertIsNone(ddf.parse_index_row(b"\xff" * 36))

    def test_short_row_rejected(self):
        with self.assertRaises(ddf.DdfError):
            ddf.parse_file_row(b"\x01\x00Chart")
        with self.assertRaises(ddf.DdfError):
            ddf.parse_field_row(b"\x01\x00")

    def test_zero_length_field_rejected(self):
        with self.assertRaises(ddf.DdfError):
            ddf.parse_field_row(field_row(1, 2, "Bad", 0, 0, 0))

    def test_non_printable_name_rejected(self):
        row = bytearray(field_row(1, 2, "Ok", 0, 0, 1))
        row[4] = 0x01
        with self.assertRaises(ddf.DdfError):
            ddf.parse_field_row(bytes(row))


class SchemaTests(unittest.TestCase):
    def make_dir(self):
        tmp = tempfile.TemporaryDirectory()
        d = Path(tmp.name)
        (d / "FILE.DDF").write_bytes(ddf_file(
            [file_row(30, "Chart", ".\\CHART.DAT")], 107))
        (d / "FIELD.DDF").write_bytes(ddf_file([
            field_row(1000, 30, "AccountID", 11, 2, 16),
            field_row(1001, 30, "Description", 0, 18, 31),
        ], 66))
        (d / "INDEX.DDF").write_bytes(ddf_file([
            index_row(30, 1000, 0, 0, unique=True),
        ], 36))
        return tmp, d

    def test_synthetic_schema(self):
        tmp, d = self.make_dir()
        with tmp:
            schema = ddf.build_schema(d)
        self.assertEqual(schema["counts"]["tables"], 1)
        table = schema["tables"][0]
        self.assertEqual(table["name"], "Chart")
        self.assertEqual(table["record_length"], 49)
        self.assertEqual([f["name"] for f in table["fields"]],
                         ["AccountID", "Description"])
        self.assertEqual(table["indexes"][0]["segments"], ["AccountID"])
        self.assertTrue(table["indexes"][0]["unique"])

    def test_bad_magic_rejected(self):
        tmp, d = self.make_dir()
        with tmp:
            (d / "FILE.DDF").write_bytes(b"XX" + b"\0" * 4094)
            with self.assertRaises(ddf.DdfError):
                ddf.build_schema(d)

    def test_dangling_field_file_rejected(self):
        tmp, d = self.make_dir()
        with tmp:
            (d / "FIELD.DDF").write_bytes(ddf_file(
                [field_row(1, 99, "Ghost", 0, 0, 1)], 66))
            # read_ddf is the raw reader; referential checks belong to the
            # schema builder.
            with self.assertRaises(ddf.DdfError):
                ddf.build_schema(d)

    def test_index_unknown_field_rejected(self):
        tmp, d = self.make_dir()
        with tmp:
            (d / "INDEX.DDF").write_bytes(ddf_file(
                [index_row(30, 9999, 0, 0, unique=True)], 36))
            with self.assertRaises(ddf.DdfError):
                ddf.build_schema(d)


if __name__ == "__main__":
    unittest.main()
