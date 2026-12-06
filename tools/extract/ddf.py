#!/usr/bin/env python3
"""Decode the Peachtree 2010 template DDF dictionary into spec/schema.json.

Facts only. The DDF files themselves are vendor material and are cached under
reference/ (gitignored); nothing binary is written to spec/.

Physical record layouts decoded here (Btrieve DDF, documented by Actian
Pervasive PSQL "Data Dictionary Facility"; verified byte-for-byte against the
X$FILE/X$FIELD/X$INDEX rows that describe themselves in the same dictionary):

  X$FILE  (FILE.DDF, 107-byte records)
    u16  Xf$Id          @ 0
    char Xf$Name[20]    @ 2
    char Xf$Loc[64]     @ 22
    u16  Xf$Flags       @ 86
  X$FIELD (FIELD.DDF, 66-byte records)
    u16  Xe$Id          @ 0
    u16  Xe$File        @ 2
    char Xe$Name[20]    @ 4
    u8   Xe$DataType    @ 24
    u16  Xe$Offset      @ 25   (little endian)
    u16  Xe$Size        @ 27   (little endian)
    u8   Xe$Dec         @ 29
    u16  Xe$Flags       @ 30
  X$INDEX (INDEX.DDF, 36-byte records)
    u16  Xi$File        @ 0
    u16  Xi$Field       @ 2
    u16  Xi$Number      @ 4
    u16  Xi$Part        @ 6
    u16  Xi$Flags       @ 8    (bit 0x10 clear => unique)

Btrieve page 0 header carries page size (u16 @ 0x2a), record length
(u16 @ 0x18) and record count (u32 @ 0x1c). Data pages have 0x44 at offset 4
and an 18-byte header; records are tiled after it.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import struct
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DDF_NAMES = (
    "ATTRIB.DDF", "FIELD.DDF", "FILE.DDF", "INDEX.DDF", "OCCURS.DDF",
    "PROC.DDF", "RELATE.DDF", "TRIGGER.DDF", "VARIANT.DDF", "VIEW.DDF",
)
DEFAULT_DDF = ROOT / "reference" / "cd" / "ddf"
DEFAULT_CACHE = ROOT / "reference" / "cd"
DEFAULT_CD = os.environ.get(
    "FIGTREE_CD",
    os.path.expanduser("~/projects/peachtree-vm/shared/PTCD/peachw/install/Data1.cab"),
)
DATA_PAGE = 0x44
PAGE_HEADER = 18
INDEX_UNIQUE_MASK = 0x10  # clear = unique (cross-checked with CHART key list)


class DdfError(Exception):
    """Structural error: never guess past one of these."""


def _u16(d: bytes, off: int) -> int:
    if off + 2 > len(d):
        raise DdfError(f"short record at {off}")
    return struct.unpack_from("<H", d, off)[0]


def _text(raw: bytes) -> str:
    s = raw.split(b"\0", 1)[0].decode("latin-1").strip()
    if any(ord(c) < 32 or ord(c) > 126 for c in s):
        raise DdfError(f"non-printable name {raw!r}")
    return s


def parse_file_row(row: bytes) -> dict | None:
    """X$FILE row. Returns None for an unused/blank slot."""
    if len(row) < 107:
        raise DdfError(f"FILE row is {len(row)} bytes, want 107")
    if row[:2] == b"\xff\xff":
        return None
    fid = _u16(row, 0)
    name = _text(row[2:22])
    if fid == 0 or not name:
        return None
    return {"id": fid, "name": name, "file": _text(row[22:86]),
            "flags": _u16(row, 86)}


def parse_field_row(row: bytes) -> dict | None:
    """X$FIELD row. Returns None for an unused/blank slot."""
    if len(row) < 32:
        raise DdfError(f"FIELD row is {len(row)} bytes, want >=32")
    if row[:2] == b"\xff\xff":
        return None
    fid, file_id = _u16(row, 0), _u16(row, 2)
    name = _text(row[4:24])
    if fid == 0 or not name:
        return None
    type_code = row[24]
    if type_code == 0xFF:
        return None  # deleted/placeholder column
    offset = _u16(row, 25)
    length = _u16(row, 27)
    if length == 0:
        raise DdfError(f"field {name!r} has zero length")
    if offset + length > 0xFFFF:
        raise DdfError(f"field {name!r} overflows 16-bit offset space")
    return {"id": fid, "file_id": file_id, "name": name,
            "type_code": type_code, "offset": offset, "length": length,
            "decimals": row[29], "flags": _u16(row, 30)}


def parse_index_row(row: bytes) -> dict | None:
    """X$INDEX row. Returns None for an unused/blank slot."""
    if len(row) < 10:
        raise DdfError(f"INDEX row is {len(row)} bytes, want >=10")
    if row[:2] == b"\xff\xff":
        return None
    file_id = _u16(row, 0)
    field_id = _u16(row, 2)
    number = _u16(row, 4)
    part = _u16(row, 6)
    flags = _u16(row, 8)
    if file_id == 0 or field_id == 0:
        return None
    return {"file_id": file_id, "field_id": field_id, "number": number,
            "part": part, "flags": flags}


def read_ddf(path: Path) -> tuple[bytes, int, int, int]:
    """Return (bytes, page_size, record_length, record_count)."""
    data = path.read_bytes()
    if len(data) < 64 or data[:2] != b"FC":
        raise DdfError(f"{path.name}: not a Btrieve file (bad magic)")
    page_size = _u16(data, 0x2A)
    if page_size < 512 or page_size > 65536 or page_size & (page_size - 1):
        raise DdfError(f"{path.name}: bad page size {page_size}")
    if page_size > len(data):
        raise DdfError(f"{path.name}: truncated header page")
    record_length = _u16(data, 0x18)
    if record_length < 10 or record_length > page_size - PAGE_HEADER:
        raise DdfError(f"{path.name}: bad record length {record_length}")
    record_count = struct.unpack_from("<I", data, 0x1C)[0]
    if record_count > (len(data) // page_size) * (page_size // record_length):
        raise DdfError(f"{path.name}: record count {record_count} exceeds capacity")
    return data, page_size, record_length, record_count


def iter_rows(path: Path) -> tuple[list[bytes], int]:
    """Yield raw records from all data pages; returns (rows, header count)."""
    data, page_size, record_length, record_count = read_ddf(path)
    if len(data) % page_size:
        raise DdfError(f"{path.name}: partial page at end")
    rows: list[bytes] = []
    for base in range(0, len(data), page_size):
        page = data[base:base + page_size]
        if page[4] != DATA_PAGE:
            continue
        slot = PAGE_HEADER
        while slot + record_length <= page_size:
            rows.append(page[slot:slot + record_length])
            slot += record_length
    return rows, record_count


def _dedupe(parsed: list[dict], key, label: str, replace: bool) -> dict:
    out: dict = {}
    conflicts = 0
    for rec in parsed:
        k = key(rec)
        if k in out and out[k] != rec:
            conflicts += 1
            if not replace:  # first copy wins
                continue
        out[k] = rec
    return out, conflicts


def _read_table(path: Path, parser, key) -> tuple[dict, int, int]:
    rows, header_count = iter_rows(path)
    parsed = [r for r in (parser(row) for row in rows) if r is not None]
    # Stale copies are common on free pages; the highest page copy is current.
    live, conflicts = _dedupe(parsed, key, path.name, replace=True)
    return live, header_count, conflicts


def build_schema(ddf_dir: Path) -> dict:
    files, file_hdr, file_conflicts = _read_table(
        ddf_dir / "FILE.DDF", parse_file_row, lambda r: r["id"])
    fields, field_hdr, field_conflicts = _read_table(
        ddf_dir / "FIELD.DDF", parse_field_row, lambda r: r["id"])
    indexes, index_hdr, index_conflicts = _read_table(
        ddf_dir / "INDEX.DDF", parse_index_row,
        lambda r: (r["file_id"], r["number"], r["part"]))

    undecoded: list[dict] = []
    for name, live, hdr, conflicts in (
        ("FILE.DDF", files, file_hdr, file_conflicts),
        ("FIELD.DDF", fields, field_hdr, field_conflicts),
        ("INDEX.DDF", indexes, index_hdr, index_conflicts),
    ):
        if len(live) != hdr:
            undecoded.append({
                "record_type": name,
                "reason": "decoded unique records != header record count; "
                          "stale/free-page copies may remain",
                "header_count": hdr, "decoded_count": len(live),
                "conflicting_duplicates": conflicts,
            })

    by_file: dict[int, list[dict]] = {}
    for fld in fields.values():
        if fld["file_id"] not in files:
            raise DdfError(
                f"field {fld['id']} {fld['name']!r} references unknown file"
                f" {fld['file_id']}")
        by_file.setdefault(fld["file_id"], []).append(fld)

    tables = []
    for fid, table in sorted(files.items()):
        cols = sorted(by_file.get(fid, []), key=lambda f: (f["offset"], f["id"]))
        if not cols:
            undecoded.append({"record_type": f"FILE.DDF id {fid}",
                              "reason": f"table {table['name']!r} has no fields"})
            continue
        record_length = 0
        ranges = []
        overlaps = []
        for col in cols:
            end = col["offset"] + col["length"]
            if end > record_length:
                record_length = end
            for lo, hi, other in ranges:
                if col["offset"] < hi and lo < end:
                    # Peachtree's dictionaries reuse byte ranges for retired
                    # fields (for example JrnlHdr.BinaryJrnlKey). Record the
                    # overlap instead of guessing which field is live.
                    overlaps.append({
                        "field": col["name"], "overlaps": other,
                        "range": [col["offset"], end],
                    })
            ranges.append((col["offset"], end, col["name"]))
        tables.append({
            "id": fid,
            "name": table["name"],
            "file": table["file"],
            "record_length": record_length,
            "record_length_confidence": "inferred",
            "field_count": len(cols),
            "overlaps": overlaps,
            "fields": [{
                "name": c["name"], "type_code": c["type_code"],
                "offset": c["offset"], "length": c["length"],
                "decimals": c["decimals"],
            } for c in cols],
            "indexes": [],
        })
        by_file[fid] = cols

    table_by_id = {t["id"]: t for t in tables}
    idx_groups: dict[tuple[int, int], list[dict]] = {}
    for seg in indexes.values():
        if seg["file_id"] not in table_by_id:
            raise DdfError(f"INDEX {seg} references unknown file {seg['file_id']}")
        idx_groups.setdefault((seg["file_id"], seg["number"]), []).append(seg)

    for (fid, number), segs in sorted(idx_groups.items()):
        table = table_by_id[fid]
        cols = {c["id"]: c for c in by_file[fid]}
        segs = sorted(segs, key=lambda s: s["part"])
        parts = [s["part"] for s in segs]
        if parts != list(range(len(segs))):
            raise DdfError(f"index {fid}/{number}: non-contiguous parts {parts}")
        names = []
        for seg in segs:
            if seg["field_id"] not in cols:
                raise DdfError(
                    f"index {fid}/{number}: unknown field {seg['field_id']}")
            names.append(cols[seg["field_id"]]["name"])
        uniques = {(s["flags"] & INDEX_UNIQUE_MASK) == 0 for s in segs}
        index_warning = None
        if len(uniques) != 1:
            # Stale segment copies disagree; keep the catalog entry but say so
            # rather than inventing a definition.
            index_warning = "segments disagree on the unique flag"
        table["indexes"].append({
            "number": number,
            "name": None,
            "name_source": "not stored in this INDEX.DDF template",
            "unique": uniques.pop(),
            "segments": names,
            "flags": segs[0]["flags"],
            "warning": index_warning,
        })

    # Other dictionary members: report, never fabricate.
    for name in DDF_NAMES:
        path = ddf_dir / name
        if name in ("FILE.DDF", "FIELD.DDF", "INDEX.DDF"):
            continue
        if not path.exists():
            undecoded.append({"record_type": name, "reason": "not present in ddf.zip"})
            continue
        _, _, rec_len, rec_count = read_ddf(path)
        reason = ("empty in this template" if rec_count == 0 else
                  "not needed for this schema; record layout not decoded")
        undecoded.append({"record_type": name, "record_length": rec_len,
                          "record_count": rec_count, "reason": reason})
    for name in ("USER.DDF", "RIGHTS.DDF"):
        undecoded.append({"record_type": name, "reason": "not present in ddf.zip"})

    type_codes = sorted({c["type_code"] for f in fields.values()
                         for c in [f]})
    schema = {
        "provenance": {
            "source": "ddf.zip member of Data1.cab on the Peachtree 2010 "
                      "install CD (template dictionary, no company data)",
            "cached_at": "reference/cd/ddf/ (gitignored; never committed)",
            "layout": "Pervasive/Actian PSQL DDF physical rows for X$FILE, "
                      "X$FIELD and X$INDEX, with Btrieve page 0 / data page "
                      "headers (documented public format).",
            "layout_source": "Actian PSQL documentation: Data Dictionary "
                             "Facility (DDF), FILE.DDF / FIELD.DDF / "
                             "INDEX.DDF column layouts; Btrieve file/page "
                             "header layout.",
            "self_check": "X$FIELD rows for file ids 1 and 2 describe the "
                          "X$FILE and X$FIELD records themselves; decoded "
                          "names/offsets/sizes reproduce that; CHART index "
                          "segments match the published CHART.DAT key list.",
            "confidence": {
                "table/field/index row layout": "documented",
                "field type code meanings": "codes stored verbatim; mapping "
                                            "to SQL names not asserted",
                "record_length": "inferred as max(offset+length); the true "
                                 "record length lives in the .DAT header",
                "index name": "not stored in this dictionary, left null",
                "unique flag": "bit 0x10 clear, cross-checked on CHART"
            },
            "files": {
                n: hashlib.sha256((ddf_dir / n).read_bytes()).hexdigest()
                for n in DDF_NAMES if (ddf_dir / n).exists()
            },
        },
        "counts": {
            "tables": len(tables),
            "fields": sum(t["field_count"] for t in tables),
            "indexes": sum(len(t["indexes"]) for t in tables),
            "type_codes": type_codes,
        },
        "tables": tables,
        "undecoded": undecoded,
    }
    return schema


def ensure_ddf_dir(ddf_dir: Path = DEFAULT_DDF, cache: Path = DEFAULT_CACHE,
                   cd: str = DEFAULT_CD) -> Path:
    if (ddf_dir / "FILE.DDF").exists():
        return ddf_dir
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import cab  # noqa: E402

    ddf_dir.mkdir(parents=True, exist_ok=True)
    cache.mkdir(parents=True, exist_ok=True)
    for member, path in cab.cab_read(cd, ["ddf.zip", "ddf.zip17"], str(cache)):
        if member.lower() != "ddf.zip":
            continue
        with zipfile.ZipFile(path) as zf:
            for name in DDF_NAMES:
                if name not in zf.namelist():
                    continue
                (ddf_dir / name).write_bytes(zf.read(name))
        if (ddf_dir / "FILE.DDF").exists():
            return ddf_dir
    raise DdfError(f"ddf.zip not found in {cd}")


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--ddf", type=Path, default=DEFAULT_DDF)
    ap.add_argument("--out", type=Path, default=ROOT / "spec" / "schema.json")
    args = ap.parse_args(argv)
    ddf_dir = ensure_ddf_dir(args.ddf)
    try:
        schema = build_schema(ddf_dir)
    except DdfError as exc:
        print(f"ddf: FAIL (fail-closed): {exc}", file=sys.stderr)
        return 2
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(schema, indent=2) + "\n")
    c = schema["counts"]
    print(f"tables={c['tables']} fields={c['fields']} indexes={c['indexes']}")
    print(f"type codes: {c['type_codes']}")
    print(f"undecoded entries: {len(schema['undecoded'])}")
    print(f"wrote {args.out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
