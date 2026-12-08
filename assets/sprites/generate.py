"""Writes the game's own small sprites as PNG files.

python assets/sprites/generate.py
"""

import struct
import zlib
from pathlib import Path

OUT = Path(__file__).parent


def png(name, width, height, pixel):
    rows = b"".join(
        b"\x00" + b"".join(bytes(pixel(x, y)) for x in range(width)) for y in range(height)
    )

    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    header = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    (OUT / f"{name}.png").write_bytes(
        b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b"")
    )


def coin(x, y):
    """A 16-pixel gold coin with a dark rim and a light glint."""
    dx, dy = x - 7.5, y - 7.5
    d = (dx * dx + dy * dy) ** 0.5
    if d > 7.5:
        return (0, 0, 0, 0)
    if d > 6.3:
        return (150, 90, 20, 255)
    if dx + dy < -5:
        return (255, 245, 170, 255)
    if abs(dx) < 1.2 and abs(dy) < 3.5:
        return (205, 140, 30, 255)
    return (245, 195, 55, 255)


if __name__ == "__main__":
    png("coin", 16, 16, coin)
