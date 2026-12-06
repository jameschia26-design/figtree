#!/usr/bin/env python3
"""Fail-closed inspector for a Peachtree .ptb backup container.

Only the outer ZIP container is decoded.  The payload (company .DAT/.IDX
Btrieve files) is not guessed: after printing the container facts this
program exits with status 2 and asks for a synthetic fixture.

Why ZIP: see spec/ptb-format.md.  No vendor file is read by the tests.
"""
from __future__ import annotations

import struct
import sys
from pathlib import Path

LOCAL = b"PK\x03\x04"
EOCD = b"PK\x05\x06"
CENTRAL = b"PK\x01\x02"
ZIP64_LOCATOR = b"PK\x06\x06"
MAX_COMMENT = 65535


class ContainerError(ValueError):
    """The file is not a container this tool can prove it understands."""


def find_eocd(data: bytes) -> int:
    start = max(0, len(data) - 22 - MAX_COMMENT)
    pos = data.rfind(EOCD, start)
    if pos < 0:
        raise ContainerError("no ZIP end-of-central-directory record (PK\\x05\\x06)")
    comment_len = struct.unpack_from("<H", data, pos + 20)[0]
    if pos + 22 + comment_len != len(data):
        raise ContainerError("EOCD comment length does not end at EOF (prepended/trailing data)")
    if data.rfind(ZIP64_LOCATOR, start) >= 0:
        raise ContainerError("ZIP64 container: not validated by this skeleton")
    return pos


def parse(path: str) -> dict:
    data = Path(path).read_bytes()
    if len(data) < 22:
        raise ContainerError("file shorter than an empty ZIP")
    if data[:4] != LOCAL:
        raise ContainerError("does not start with a ZIP local header (PK\\x03\\x04)")

    eocd = find_eocd(data)
    (_sig, disk, cd_disk, entries_disk, entries_total,
     cd_size, cd_offset, comment_len) = struct.unpack_from("<4sHHHHIIH", data, eocd)
    if disk != 0 or cd_disk != 0 or entries_disk != entries_total:
        raise ContainerError("multi-disk ZIP: refusing")
    if 0xFFFF in (entries_total,) or 0xFFFFFFFF in (cd_size, cd_offset):
        raise ContainerError("ZIP64 sentinel in EOCD: refusing")
    if cd_offset + cd_size != eocd:
        raise ContainerError(
            f"central directory (0x{cd_offset:x}+0x{cd_size:x}) does not end at EOCD 0x{eocd:x}")

    members = []
    pos = cd_offset
    for _ in range(entries_total):
        if data[pos:pos + 4] != CENTRAL:
            raise ContainerError(f"bad central-directory signature at 0x{pos:x}")
        (_, _vmade, vneed, flags, method, _mtime, _mdate, crc, csize, usize,
         nlen, elen, clen, mdisk, _iattr, _eattr, loff) = struct.unpack_from(
            "<4s6H3I5H2I", data, pos)
        if mdisk != 0:
            raise ContainerError("central-directory entry on another disk: refusing")
        if flags & 0x1:
            raise ContainerError("encrypted ZIP member: refusing")
        if method not in (0, 8):
            raise ContainerError(f"unsupported compression method {method}: refusing")
        name_raw = data[pos + 46:pos + 46 + nlen]
        try:
            name = name_raw.decode("cp437")
        except UnicodeDecodeError as exc:
            raise ContainerError(f"member name is not cp437: {exc}") from exc
        parts = name.replace("\\", "/").split("/")
        if name.startswith(("/", "\\")) or ":" in parts[0] or ".." in parts:
            raise ContainerError(f"unsafe member name {name!r}: refusing")
        if loff + 30 > cd_offset or data[loff:loff + 4] != LOCAL:
            raise ContainerError(f"member {name!r} local header invalid: refusing")
        _lnlen, _lelen = struct.unpack_from("<HH", data, loff + 26)
        if loff + 30 + _lnlen + _lelen > cd_offset:
            raise ContainerError(f"member {name!r} local header overruns data: refusing")
        members.append({"name": name, "version_needed": vneed, "flags": flags,
                        "method": method, "crc32": crc, "compressed": csize,
                        "uncompressed": usize, "local_offset": loff})
        pos += 46 + nlen + elen + clen
    if pos != eocd:
        raise ContainerError("central directory length mismatch: refusing")

    lowered = [m["name"].lower() for m in members]
    if len(set(lowered)) != len(lowered):
        raise ContainerError("duplicate member names (case-insensitive): refusing")

    return {"size": len(data), "eocd_offset": eocd, "cd_offset": cd_offset,
            "cd_size": cd_size, "entries": entries_total,
            "comment": data[eocd + 22:eocd + 22 + comment_len], "members": members}


def main(argv: list[str] | None = None) -> None:
    argv = sys.argv[1:] if argv is None else argv
    if len(argv) != 1:
        raise SystemExit("usage: inspect.py <backup.ptb>\n"
                         "Refusing to guess; this tool inspects the container only.")
    try:
        info = parse(argv[0])
    except (OSError, ContainerError) as exc:
        raise SystemExit(f"REFUSED: {exc}")

    print(f"container: ZIP (PKZIP), {info['size']} bytes")
    print(f"  magic          0x00000000  504b0304  (local file header)")
    print(f"  EOCD offset    0x{info['eocd_offset']:08x}  magic 504b0506")
    print(f"  central dir    0x{info['cd_offset']:08x}  size {info['cd_size']} bytes")
    print(f"  members        {info['entries']}")
    print(f"  ZIP comment    {len(info['comment'])} bytes")
    if info["comment"]:
        printable = "".join(chr(b) if 32 <= b < 127 else "." for b in info["comment"][:80])
        print(f"    hex          {info['comment'][:32].hex()}")
        print(f"    text         {printable!r}")
    for m in info["members"]:
        print(f"  - {m['name']}")
        print(f"      local=0x{m['local_offset']:08x} vneed={m['version_needed']} "
              f"flags=0x{m['flags']:04x} method={m['method']} crc32=0x{m['crc32']:08x} "
              f"csize={m['compressed']} usize={m['uncompressed']}")

    raise SystemExit(
        "REFUSED: outer container printed above. Payload (Btrieve .DAT/.IDX) is "
        "NOT decoded: no synthetic .ptb fixture exists yet to prove the ZIP comment "
        "layout, member set, or Btrieve page fields. See spec/ptb-format.md.")


if __name__ == "__main__":
    main()
