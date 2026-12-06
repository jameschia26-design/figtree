"""Read-only extractors for the Peachtree 2010 install CD.

Produces spec/ JSON facts only. Never copies vendor binaries or artwork.
Source of truth: ~/projects/peachtree-vm/shared/PTCD/peachw/install/Data1.cab
"""
from __future__ import annotations

import struct
import zlib

CAB = "Data1.cab"


def _read_cstr(f):
    out = b""
    while True:
        c = f.read(1)
        if not c or c == b"\0":
            return out
        out += c


def _header(f):
    """Return (c_folders, c_files) from a cabinet header (MS-CAB)."""
    f.seek(26)
    return struct.unpack("<HH", f.read(4))


def cab_members(path):
    """Yield (name, folder_index, size, offset) for each CAB member."""
    with open(path, "rb") as f:
        if f.read(4) != b"MSCF":
            raise ValueError("not a cabinet")
        c_folders, c_files = _header(f)
        f.seek(36 + 8 * c_folders)
        for _ in range(c_files):
            size, off, folder, _date, _time, _attr = struct.unpack("<IIHHHH", f.read(16))
            name = _read_cstr(f).decode("latin-1")
            yield name, folder, size, off


def cab_read(path, wanted, out_dir):
    """Extract the members named in `wanted` into out_dir."""
    import os

    wanted = {w.lower() for w in wanted}
    with open(path, "rb") as f:
        if f.read(4) != b"MSCF":
            raise ValueError("not a cabinet")
        c_folders, c_files = _header(f)
        f.seek(36)
        folders = [struct.unpack("<IHH", f.read(8)) for _ in range(c_folders)]
        members = []
        for _ in range(c_files):
            size, off, folder, _d, _t, _a = struct.unpack("<IIHHHH", f.read(16))
            name = _read_cstr(f).decode("latin-1")
            if name.lower() in wanted:
                members.append((name, size, off, folder))
        done = set()
        for folder in sorted({m[3] for m in members}):
            if folder in done:
                continue
            done.add(folder)
            pos, blocks, _type = folders[folder]
            f.seek(pos)
            data = bytearray()
            prev = b""
            for _ in range(blocks):
                _checksum, csize, usize = struct.unpack("<IHH", f.read(8))
                comp = f.read(csize)
                if comp[:2] != b"CK":
                    raise ValueError(f"bad block header in folder {folder}")
                if prev:
                    dec = zlib.decompressobj(-15, zdict=prev)
                else:
                    dec = zlib.decompressobj(-15)
                chunk = dec.decompress(comp[2:]) + dec.flush()
                if len(chunk) != usize:
                    raise ValueError(f"size mismatch in folder {folder}")
                data.extend(chunk)
                prev = (prev + chunk)[-32768:]
            for name, size, off, fi in members:
                if fi == folder:
                    os.makedirs(out_dir, exist_ok=True)
                    dest = os.path.join(out_dir, name)
                    with open(dest, "wb") as g:
                        g.write(data[off : off + size])
                    yield name, dest
