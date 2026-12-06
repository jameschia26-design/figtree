"""Minimal PE resource reader (RT_DIALOG / RT_MENU / RT_STRING / custom types).

Read-only. Produces structured facts, never binary payloads.
"""
from __future__ import annotations

import struct

RT = {
    1: "CURSOR",
    2: "BITMAP",
    3: "ICON",
    4: "MENU",
    5: "DIALOG",
    6: "STRING",
    9: "ACCEL",
    10: "RCDATA",
    12: "GROUP_CURSOR",
    14: "GROUP_ICON",
    16: "VERSION",
    23: "HTML",
    24: "MANIFEST",
    240: "DLGINIT",
}


class ResourceFile:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        d = self.data
        pe = struct.unpack_from("<I", d, 0x3C)[0]
        nsec = struct.unpack_from("<H", d, pe + 6)[0]
        osz = struct.unpack_from("<H", d, pe + 20)[0]
        opt = pe + 24
        magic = struct.unpack_from("<H", d, opt)[0]
        dd = opt + (96 if magic == 0x10B else 112)
        rva, _size = struct.unpack_from("<II", d, dd + 2 * 8)
        self.secs = [
            struct.unpack_from("<8sIIII", d, pe + 24 + osz + i * 40) for i in range(nsec)
        ]
        self.base = self.offset(rva)

    def offset(self, rva):
        for _n, vsize, va, rsize, raw in self.secs:
            if va <= rva < va + max(vsize, rsize):
                return rva - va + raw
        raise ValueError(f"rva {rva:#x} not mapped")

    def _entries(self, off):
        d = self.data
        base = self.base
        _c, _t, _maj, _min, named, ids = struct.unpack_from("<IIHHHH", d, base + off)
        for i in range(named + ids):
            yield struct.unpack_from("<II", d, base + off + 16 + i * 8)

    def _name(self, n):
        d = self.data
        if n & 0x80000000:
            o = self.base + (n & 0x7FFFFFFF)
            ln = struct.unpack_from("<H", d, o)[0]
            return d[o + 2 : o + 2 + 2 * ln].decode("utf-16le")
        return n

    def types(self):
        return [self._name(t) for t, _ in self._entries(0)]

    def resources(self, type_name):
        """Yield (name, bytes) for a resource type (name or numeric id)."""
        d = self.data
        for t, to in self._entries(0):
            tn = self._name(t)
            if tn != type_name:
                continue
            for n, no in self._entries(to & 0x7FFFFFFF):
                for _lang, lo in self._entries(no & 0x7FFFFFFF):
                    rva, size = struct.unpack_from("<II", d, self.base + lo)[:2]
                    o = self.offset(rva)
                    yield self._name(n), d[o : o + size]


def _sz(data, p):
    """DLGTEMPLATE zero-terminated UTF-16 string, or ordinal."""
    if struct.unpack_from("<H", data, p)[0] == 0xFFFF:
        return struct.unpack_from("<H", data, p + 2)[0], p + 4
    e = p
    while struct.unpack_from("<H", data, e)[0]:
        e += 2
    return data[p:e].decode("utf-16le"), e + 2


CLASSES = {
    0x80: "Button",
    0x81: "Edit",
    0x82: "Static",
    0x83: "ListBox",
    0x84: "ScrollBar",
    0x85: "ComboBox",
}


def parse_dialog(data):
    """Return a dict for a DLGTEMPLATE/DLGTEMPLATEEX blob."""
    ex = struct.unpack_from("<HH", data, 0) == (1, 0xFFFF)
    if ex:
        _v, _s, _help, exstyle, style, count, x, y, cx, cy = struct.unpack_from(
            "<HHIIIHhhhh", data, 0
        )
        p = 26
    else:
        style, exstyle, count, x, y, cx, cy = struct.unpack_from("<IIHhhhh", data, 0)
        p = 18
    _menu, p = _sz(data, p)
    _cls, p = _sz(data, p)
    title, p = _sz(data, p)
    if style & 0x40:  # DS_SETFONT
        p += 6 if ex else 2
        _font, p = _sz(data, p)
    controls = []
    for _ in range(count):
        p = (p + 3) & ~3
        if ex:
            _h, cexstyle, cstyle, cx_, cy_, cw, ch, cid = struct.unpack_from(
                "<IIIhhhhI", data, p
            )
            p += 24
        else:
            cstyle, cexstyle, cx_, cy_, cw, ch, cid = struct.unpack_from(
                "<IIhhhhH", data, p
            )
            p += 18
        cls, p = _sz(data, p)
        text, p = _sz(data, p)
        extra = struct.unpack_from("<H", data, p)[0]
        p += 2 + extra
        controls.append(
            {
                "class": CLASSES.get(cls, cls),
                "id": cid,
                "x": cx_,
                "y": cy_,
                "w": cw,
                "h": ch,
                "text": text,
                "style": cstyle,
                "exstyle": cexstyle,
            }
        )
    return {
        "title": title,
        "cx": cx,
        "cy": cy,
        "x": x,
        "y": y,
        "style": style,
        "exstyle": exstyle,
        "controls": controls,
    }


def _run(data, i):
    """Length of a printable UTF-16LE run starting at i."""
    n = 0
    while i + 1 < len(data):
        ch = data[i] | (data[i + 1] << 8)
        if ch == 0:
            return n
        if not (32 <= ch < 0x3000):
            return 0
        n += 1
        i += 2
    return 0


def _is_shortcut(data, j):
    """True for accelerators stored as their own string ("Ctrl+O", "F7")."""
    n = _run(data, j)
    text = data[j : j + 2 * n].decode("utf-16le", "replace")
    if text.startswith("\t"):
        return True
    import re

    return bool(re.fullmatch(r"(Ctrl\+\w+|Shift\+\w+|Alt\+\w+|F\d{1,2}|Del)", text))


def parse_menu(data):
    """Return the menu tree as nested items.

    Peachtree's MENU resources are not byte-exact MENUITEMTEMPLATEs: between
    items they carry extra padding and a help id. Items are therefore located
    by structure: a word whose bits are all valid menu flags, followed within
    eight bytes by a printable UTF-16 text run. Hierarchy comes from MF_POPUP
    and MF_END.
    """
    if len(data) < 6:
        return {"format": "menu", "items": []}
    valid = 0x01FF
    i = 4
    depth = 0
    levels = [[]]
    while i + 3 < len(data):
        flags = int.from_bytes(data[i : i + 2], "little")
        if flags & ~valid:
            i += 2
            continue
        popup = bool(flags & 0x10)
        text_at = None
        if popup:
            for shift in (4, 2, 6, 8):
                j = i + shift
                if j + 2 <= len(data) and _run(data, j) > 0:
                    text_at = j
                    break
        else:
            # Non-popup items carry an id word after the flags.
            for shift in (4, 6):
                j = i + shift
                if j + 2 > len(data):
                    break
                idw = int.from_bytes(data[j - 2 : j], "little")
                if idw and _run(data, j) > 0 and not _is_shortcut(data, j):
                    text_at = j
                    break
        if text_at is None:
            i += 2
            continue
        mid = None
        if not popup and text_at == i + 4:
            mid = int.from_bytes(data[i + 2 : i + 4], "little")
        n = _run(data, text_at)
        text = data[text_at : text_at + 2 * n].decode("utf-16le")
        i = text_at + 2 * n + 2
        item = {
            "text": text,
            "flags": flags,
            "greyed": bool(flags & 0x01),
            "checked": bool(flags & 0x08),
            "popup": popup,
        }
        if mid is not None:
            item["id"] = mid
        if popup:
            item["items"] = []
        while len(levels) > depth + 1:
            levels.pop()
        levels[depth].append(item)
        if popup:
            depth += 1
            levels.append(item["items"])
        if flags & 0x80:
            depth = max(0, depth - 1)
    return {"format": "menu", "items": levels[0]}


def parse_stringtable(name, data):
    """RT_STRING block holds 16 counted UTF-16 strings; ids are (name-1)*16+i."""
    out = []
    p = 0
    base = (int(name) - 1) * 16
    for i in range(16):
        ln = struct.unpack_from("<H", data, p)[0]
        p += 2
        if ln:
            out.append({"id": base + i, "text": data[p : p + 2 * ln].decode("utf-16le")})
        p += 2 * ln
    return out
