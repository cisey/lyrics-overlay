"""Read-only PE comparison of two independently linked Windows binaries."""
import hashlib
import json
from pathlib import Path
import struct
import sys

def digest(data):
    return hashlib.sha256(data).hexdigest()

def inspect(data):
    if len(data) < 64 or data[:2] != b"MZ":
        raise ValueError("invalid DOS header")
    pe = struct.unpack_from("<I", data, 60)[0]
    if pe < 64 or pe + 24 > len(data) or data[pe:pe+4] != b"PE\0\0":
        raise ValueError("invalid PE header")
    machine, count, stamp = struct.unpack_from("<HHI", data, pe+4)
    opt_size = struct.unpack_from("<H", data, pe+20)[0]
    table = pe+24+opt_size
    if opt_size < 70 or table+40*count > len(data):
        raise ValueError("invalid section table")
    sections = []
    for i in range(count):
        off = table+40*i
        name = data[off:off+8].rstrip(b"\0").decode("ascii", errors="replace")
        size, ptr = struct.unpack_from("<II", data, off+16)
        if ptr+size > len(data):
            raise ValueError("truncated section")
        sections.append(dict(name=name, offset=ptr, size=size,
                             sha256=digest(data[ptr:ptr+size])))
    return dict(bytes=len(data), sha256=digest(data), machine=machine,
                coff_timestamp=stamp, coff_timestamp_offset=pe+8,
                checksum=struct.unpack_from("<I", data, pe+24+64)[0],
                sections=sections)

def compare(a, b):
    left, right = inspect(a), inspect(b)
    spans = []
    different = abs(len(a)-len(b))
    start = None
    for i, (x, y) in enumerate(zip(a, b)):
        if x != y:
            different += 1
            if start is None:
                start = i
        elif start is not None:
            if len(spans) < 64:
                spans.append([start, i])
            start = None
    if start is not None and len(spans) < 64:
        spans.append([start, min(len(a), len(b))])
    return dict(identical=a == b, different_bytes=different,
                first_difference_ranges_end_exclusive=spans,
                first=left, second=right,
                scope="Raw bytes; no normalization or modification")

if __name__ == "__main__":
    first, second, output = map(Path, sys.argv[1:])
    result = compare(first.read_bytes(), second.read_bytes())
    report = json.dumps(result, indent=2)
    output.write_text(report+"\n", encoding="utf-8")
    print(report)
    if not result["identical"]:
        raise SystemExit(1)
