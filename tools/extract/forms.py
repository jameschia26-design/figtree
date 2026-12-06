"""Extract form-template (*.FRM) layout facts from the install CD.

The .FRM files are OLE2 / Compound File Binary (CFB) documents.  This module
contains a dependency-free CFB reader and a layout-fact extractor that writes
``spec/forms.json``.  Only decoded facts are written; raw vendor bytes never
leave ``reference/`` (gitignored).
"""
from __future__ import annotations

import json
import os
import re
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
CACHE = os.path.join(ROOT, "reference", "cd", "forms")
OUT = os.path.join(ROOT, "spec", "forms.json")
CAB = os.path.expanduser(
    "~/projects/peachtree-vm/shared/PTCD/peachw/install/Data1.cab"
)

MAGIC = b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"
FREESECT = 0xFFFFFFFF
ENDOFCHAIN = 0xFFFFFFFE
FATSECT = 0xFFFFFFFD
DIFSECT = 0xFFFFFFFC
MAXREGSECT = 0xFFFFFFFA


class CFBError(ValueError):
    """Malformed compound file."""


# --------------------------------------------------------------------------
# CFB (MS-CFB) reader
# --------------------------------------------------------------------------
class CFB:
    """Minimal read-only OLE2 / Compound File Binary reader."""

    def __init__(self, data: bytes):
        if len(data) < 512 or data[:8] != MAGIC:
            raise CFBError("not a CFB document")
        self.data = data
        (self.major,) = struct.unpack_from("<H", data, 26)
        (self.sector_shift,) = struct.unpack_from("<H", data, 30)
        (self.mini_shift,) = struct.unpack_from("<H", data, 32)
        if self.sector_shift not in (9, 12):
            raise CFBError(f"bad sector shift {self.sector_shift}")
        if self.mini_shift != 6:
            raise CFBError(f"bad mini sector shift {self.mini_shift}")
        self.sector_size = 1 << self.sector_shift
        self.mini_size = 1 << self.mini_shift
        (self.n_fat,) = struct.unpack_from("<I", data, 44)
        (self.first_dir,) = struct.unpack_from("<I", data, 48)
        (self.mini_cutoff,) = struct.unpack_from("<I", data, 56)
        (self.first_minifat,) = struct.unpack_from("<I", data, 60)
        (self.n_minifat,) = struct.unpack_from("<I", data, 64)
        (self.first_difat,) = struct.unpack_from("<I", data, 68)
        (self.n_difat,) = struct.unpack_from("<I", data, 72)
        self.fat = self._read_fat()
        self.directory = self._read_directory()
        self._mini_loaded = False
        self.minifat = self._read_minifat()

    # -- low level ---------------------------------------------------------
    def sector(self, n: int) -> bytes:
        off = self._sector_offset(n)
        if off < 0 or off + self.sector_size > len(self.data):
            raise CFBError(f"sector {n} out of range")
        return self.data[off : off + self.sector_size]

    def _sector_offset(self, n: int) -> int:
        # Sector 0 starts at 512 even for 4096-byte sectors.
        return (n + 1) * self.sector_size if self.sector_shift == 12 else 512 + n * self.sector_size

    def _read_fat(self) -> list[int]:
        difat = list(struct.unpack_from("<109I", self.data, 76))
        # Follow DIFAT chain for FAT sectors beyond the header array.
        nxt, guard = self.first_difat, 0
        while nxt not in (FREESECT, ENDOFCHAIN) and guard < 100000:
            sec = struct.unpack(f"<{self.sector_size // 4}I", self.sector(nxt))
            difat.extend(sec[:-1])
            nxt = sec[-1]
            guard += 1
        fat_secs = [s for s in difat if s <= MAXREGSECT][: self.n_fat]
        if len(fat_secs) < self.n_fat:
            raise CFBError("truncated DIFAT")
        fat: list[int] = []
        per = self.sector_size // 4
        for s in fat_secs:
            fat.extend(struct.unpack(f"<{per}I", self.sector(s)))
        return fat

    def chain(self, start: int) -> list[int]:
        out, seen, s = [], set(), start
        while s not in (ENDOFCHAIN, FREESECT):
            if s > MAXREGSECT or s in seen or s >= len(self.fat):
                raise CFBError("bad sector chain")
            seen.add(s)
            out.append(s)
            s = self.fat[s]
        return out

    def read_chain(self, start: int) -> bytes:
        return b"".join(self.sector(s) for s in self.chain(start))

    def _read_directory(self) -> list[dict]:
        raw = self.read_chain(self.first_dir)
        entries = []
        for i in range(0, len(raw) - 127, 128):
            e = raw[i : i + 128]
            (name_len,) = struct.unpack_from("<H", e, 64)
            if name_len < 2 or name_len > 64:
                entries.append(None)
                continue
            name = e[: name_len - 2].decode("utf-16-le", "replace")
            (kind,) = struct.unpack_from("<B", e, 66)
            (left, right, child) = struct.unpack_from("<III", e, 68)
            (start,) = struct.unpack_from("<I", e, 116)
            (size,) = struct.unpack_from("<Q", e, 120)
            if self.major == 3:
                size &= 0xFFFFFFFF
            entries.append(
                dict(name=name, kind=kind, left=left, right=right, child=child,
                     start=start, size=size)
            )
        return entries

    def _read_minifat(self) -> list[int]:
        if self.first_minifat in (FREESECT, ENDOFCHAIN) or not self.n_minifat:
            return []
        raw = self.read_chain(self.first_minifat)
        return list(struct.unpack(f"<{len(raw) // 4}I", raw))

    def _load_mini(self):
        self._mini_loaded = True
        root = self.directory[0]
        self.ministream = (
            self.read_chain(root["start"])[: root["size"]]
            if root and root["start"] not in (FREESECT, ENDOFCHAIN)
            else b""
        )

    def _read_mini_chain(self, start: int, size: int) -> bytes:
        if not self._mini_loaded:
            self._load_mini()
        out, seen, s = bytearray(), set(), start
        while s not in (ENDOFCHAIN, FREESECT) and len(out) < size:
            if s in seen or s >= len(self.minifat):
                raise CFBError("bad mini chain")
            seen.add(s)
            off = s * self.mini_size
            out += self.ministream[off : off + self.mini_size]
            s = self.minifat[s]
        return bytes(out[:size])

    # -- public ------------------------------------------------------------
    def stream(self, entry: dict) -> bytes:
        if entry["kind"] != 2:
            raise CFBError("not a stream")
        if entry["size"] == 0:
            return b""
        if entry["size"] < self.mini_cutoff:
            return self._read_mini_chain(entry["start"], entry["size"])
        return self.read_chain(entry["start"])[: entry["size"]]

    def entries(self) -> list[dict]:
        return [e for e in self.directory if e]

    def streams(self) -> dict[str, bytes]:
        """Return {stream name: bytes} for every stream, first hit wins."""
        out = {}
        for e in self.entries():
            if e["kind"] == 2 and e["name"] not in out:
                out[e["name"]] = self.stream(e)
        return out


# --------------------------------------------------------------------------
# .FRM layout facts
# --------------------------------------------------------------------------
def rebrand(text: str, rules: list[dict]) -> str:
    import re

    for r in rules:
        text = re.sub(r["pattern"], r["replace"], text)
    return text


def load_rules() -> list[dict]:
    p = os.path.join(ROOT, "spec", "rebrand.json")
    try:
        with open(p, encoding="utf-8") as f:
            return json.load(f).get("rules", [])
    except FileNotFoundError:
        return []


# Fixed-schema record facts (see note in spec/forms.json).
FONT_RE = re.compile(rb"[\x03\x07]\x02\x01.([\x20-\x7e]{2,30})\x00")
ALIGN_RE = re.compile(rb"\x04(Left|Center|Right)")
BOX_RE = re.compile(rb"\x80([\x00-\xff]{16})")


def pascal_strings(data: bytes, limit: int) -> list[str]:
    """Read length-prefixed (1-byte) strings from the start of data."""
    out, p = [], 0
    while p < limit and p < len(data):
        n = data[p]
        if n == 0 or p + 1 + n > len(data):
            break
        s = data[p + 1 : p + 1 + n]
        if not all(0x20 <= c < 0x7F for c in s):
            break
        out.append(s.decode("latin-1"))
        p += 1 + n
    return out


def page_facts(stream: bytes, after_header: int) -> dict:
    """Page extent candidates, in the file's own units (unit unconfirmed)."""
    vals = [struct.unpack_from("<i", stream, i)[0]
            for i in range(after_header, min(after_header + 260, len(stream) - 3), 4)]
    for i in range(len(vals) - 1):
        w, h = vals[i], vals[i + 1]
        if 100 < w < 10**6 and -10**6 < h < -100 and abs(w) > 0.3 * abs(h):
            return {"width_units": w, "height_units": -h,
                    "orientation": "landscape" if w > -h else "portrait",
                    "unit_note": "raw form units; 1/100 inch for Letter forms like 849x1099"}
    return {}


def _pstr(data: bytes, p: int):
    """One length-prefixed string; returns (text, next_offset) or (None, p)."""
    if p >= len(data):
        return None, p
    n = data[p]
    raw = data[p + 1 : p + 1 + n]
    if n == 0 or len(raw) != n or not all(0x20 <= c < 0x7F for c in raw):
        return None, p
    return raw.decode("latin-1"), p + 1 + n


def _box(seg: bytes):
    """Last 0x80-tagged int32 quad in a record; treated as the item rect."""
    best = None
    for m in BOX_RE.finditer(seg):
        a, b, c, d = struct.unpack("<4i", m.group(1))
        w, h = abs(a - c), abs(b - d)
        if 0 < w < 5000 and 0 < h < 5000 and -5000 < b < 5000 and -5000 < d < 5000:
            best = (min(a, c), min(b, d), w, h)
    return best


def parse_item(seg: bytes) -> dict | None:
    kind, p = _pstr(seg, 0)
    name, p = _pstr(seg, p)
    if not kind or not name:
        return None
    p += 4  # i32 field between name and layer
    layer, p = _pstr(seg, p)
    code, p = _pstr(seg, p)
    text, p = _pstr(seg, p)
    item = {"kind": "text" if kind == "Text" else "data", "name": name,
            "layer": layer, "code": code}
    if item["kind"] == "text":
        item["text"] = text
    else:
        item["format"] = text
    m = ALIGN_RE.search(seg)
    if m:
        item["align"] = (m.group(1) or b"Right").decode()
    fm = FONT_RE.search(seg)
    if fm:
        item["font"] = fm.group(1).decode("latin-1")
    # lfHeight: negative int32 followed by 12 zero bytes and a weight (400/700)
    hm = re.search(rb"([\x00-\xff]{4})\x00{12}(?:\x90\x01|\xbc\x02)\x00\x00\x00\x00", seg)
    if hm:
        h = struct.unpack("<i", hm.group(1))[0]
        if -200 < h < 0:
            item["font_height"] = -h
    box = _box(seg)
    if box:
        item["rect"] = {"x": box[0], "y": box[1], "w": box[2], "h": box[3],
                        "unit": "raw form units (Y negative; origin unconfirmed)"}
    item["confidence"] = "hypothesis"
    return item


def extract(path: str, rules: list[dict]) -> dict:
    with open(path, "rb") as f:
        data = f.read()
    cfb = CFB(data)
    streams = cfb.streams()
    body = streams.get("Contents", b"")
    hdr = pascal_strings(body, 600)
    name = hdr[2] if len(hdr) >= 4 else os.path.basename(path)
    fact = {
        "source": f"Data1.cab!{os.path.basename(path)}",
        "streams": [{"name": k, "size": len(v)} for k, v in streams.items()],
        "description": rebrand(hdr[0], rules) if hdr else None,
        "form_type": name,
        "version": hdr[3] if len(hdr) >= 4 else None,
        "items": [],
        "page": page_facts(body, sum(1 + len(s) for s in hdr)),
        "confidence": "hypothesis",
        "note": "CFB stream 'Contents' is a fixed-order record serialisation. "
                "Header: 4 Pascal strings (description, 13.00, form name, 13.00). "
                "Objects start with 0x04 'Text'/'Data', name, i32, layer, code, "
                "text/format, colour, alignment, font height/weight/face, then "
                "0x80-tagged int32 geometry. Coordinates are negative in Y and "
                "probably measured from the page bottom or a 1/100-inch canvas. "
                "font_height is a LOGFONT-style negative pixel height; the exact "
                "font header bytes (e.g. 03 02 01 22) are not fully decoded.",
    }
    starts = [m.start() for m in re.finditer(rb"\x04(?:Text|Data)", body)]
    for i, start in enumerate(starts):
        end = starts[i + 1] if i + 1 < len(starts) else len(body)
        seg = body[start:end]
        item = parse_item(seg)
        if item:
            fact["items"].append(item)
    return fact


def main() -> int:
    if not os.path.isdir(CACHE):
        print(f"missing form cache: {CACHE} (run cab_read first)", file=sys.stderr)
        return 1
    rules = load_rules()
    forms = {}
    for fn in sorted(os.listdir(CACHE)):
        if not fn.lower().endswith(".frm"):
            continue
        try:
            fact = extract(os.path.join(CACHE, fn), rules)
        except CFBError as exc:
            print(f"{fn}: {exc}", file=sys.stderr)
            continue
        forms[fn.upper()] = fact
        print(f"{fn:14} items={len(fact['items']):3} page={fact['page']}")
    with open(OUT, "w", encoding="utf-8") as f:
        json.dump(forms, f, indent=1, ensure_ascii=False)
        f.write("\n")
    print(f"wrote {OUT}: {len(forms)} forms")
    return 0


if __name__ == "__main__":
    sys.exit(main())
