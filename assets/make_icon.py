"""Genera assets/icon.png (256 px) y assets/icon.ico: cabeza de ninja con una E en la placa de la cinta.
Sin dependencias: python assets/make_icon.py"""
import math
import struct
import zlib
from pathlib import Path

S = 256
NAVY = (34, 40, 58)
RED = (214, 48, 49)
SILVER = (207, 214, 224)
SILVER_EDGE = (120, 130, 148)
SKIN = (242, 201, 160)
EYE = (20, 20, 24)
WHITE = (255, 255, 255)

HEAD_C, HEAD_R = (120, 136), 104


def in_circle(x, y, cx, cy, r):
    return (x - cx) ** 2 + (y - cy) ** 2 <= r * r


def in_rrect(x, y, x0, y0, x1, y1, r):
    cx = min(max(x, x0 + r), x1 - r)
    cy = min(max(y, y0 + r), y1 - r)
    return (x - cx) ** 2 + (y - cy) ** 2 <= r * r


def in_ellipse(x, y, cx, cy, rx, ry):
    return ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= 1


def near_segment(x, y, ax, ay, bx, by, w):
    dx, dy = bx - ax, by - ay
    t = max(0.0, min(1.0, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)))
    return math.hypot(x - ax - t * dx, y - ay - t * dy) <= w


def color_at(x, y):
    """Color del punto (x, y) en el lienzo de 256 px, o None si es transparente. Las capas van de arriba abajo."""
    head = in_circle(x, y, *HEAD_C, HEAD_R)
    # Letra E sobre la placa
    if 99 <= x <= 141 and 58 <= y <= 92 and (x <= 109 or y <= 66 or y >= 84 or (71 <= y <= 79 and x <= 137)):
        return NAVY
    if in_rrect(x, y, 82, 50, 158, 100, 10):
        return SILVER
    if in_rrect(x, y, 78, 46, 162, 104, 13):
        return SILVER_EDGE
    # Ojos con brillo
    for ex in (88, 152):
        if in_circle(x, y, ex + 4, 126, 3.5):
            return WHITE
        if in_ellipse(x, y, ex, 129, 14, 9):
            return EYE
    if head and in_rrect(x, y, 40, 112, 200, 147, 17):
        return SKIN
    if head and 58 <= y <= 92:
        return RED
    if head:
        return NAVY
    # Puntas de la cinta, detrás de la cabeza
    if near_segment(x, y, 205, 72, 248, 52, 9) or near_segment(x, y, 205, 84, 244, 112, 9):
        return RED
    return None


def render(size, ss=4):
    """RGBA con supermuestreo ss×ss por píxel."""
    scale = S / size
    out = bytearray()
    for py in range(size):
        out.append(0)  # filtro PNG "None"
        for px in range(size):
            r = g = b = a = 0
            for sy in range(ss):
                for sx in range(ss):
                    c = color_at((px + (sx + 0.5) / ss) * scale, (py + (sy + 0.5) / ss) * scale)
                    if c:
                        r += c[0]; g += c[1]; b += c[2]; a += 1
            n = ss * ss
            out += bytes((r // a, g // a, b // a, 255 * a // n) if a else (0, 0, 0, 0))
    return bytes(out)


def png(size):
    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))
    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(render(size), 9)) + chunk(b"IEND", b"")


def ico(pngs):
    """ICO con entradas PNG (Windows Vista o posterior)."""
    header = struct.pack("<HHH", 0, 1, len(pngs))
    offset = 6 + 16 * len(pngs)
    entries, blobs = b"", b""
    for size, data in pngs:
        entries += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
        blobs += data
    return header + entries + blobs


if __name__ == "__main__":
    here = Path(__file__).parent
    images = [(s, png(s)) for s in (16, 24, 32, 48, 64, 256)]
    (here / "icon.png").write_bytes(images[-1][1])
    (here / "icon.ico").write_bytes(ico(images))
    print("icon.png e icon.ico generados")
