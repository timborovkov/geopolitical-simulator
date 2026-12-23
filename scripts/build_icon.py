"""Draw the game icon and write the PNG, macOS and Windows files the desktop client uses.

Original artwork: the brass globe of the main menu, struck on a dark plate, with a capital's
star. Needs only the standard library. Run it again after changing the drawing.
"""
from math import hypot, sqrt
from pathlib import Path
import struct
import zlib

OUT = Path(__file__).resolve().parents[1] / "crates/desktop/assets/icon"
# Colours of crates/desktop/src/theme.rs.
INK, RAISED = (15, 15, 16), (50, 49, 46)
BRASS_BRIGHT, BRASS, EMBER = (243, 232, 208), (201, 167, 101), (134, 106, 56)
PLATE, CORNER = 0.44, 0.10
CENTRE, RADIUS = (0.47, 0.53), 0.29
STAR = (0.70, 0.29)
STAR_POINTS = [(0.0, -1.0), (0.225, -0.309), (0.951, -0.309), (0.363, 0.118), (0.588, 0.809),
               (0.0, 0.382), (-0.588, 0.809), (-0.363, 0.118), (-0.951, -0.309), (-0.225, -0.309)]


def mix(a, b, t):
    t = min(max(t, 0.0), 1.0)
    return tuple(x + (y - x) * t for x, y in zip(a, b))


def star_distance(x, y, size):
    """Signed distance to a five-pointed star; negative inside."""
    points = [(px * size, py * size) for px, py in STAR_POINTS]
    nearest, inside = 9.0, False
    for (ax, ay), (bx, by) in zip(points, points[1:] + points[:1]):
        ex, ey, wx, wy = bx - ax, by - ay, x - ax, y - ay
        along = min(max((wx * ex + wy * ey) / (ex * ex + ey * ey), 0.0), 1.0)
        nearest = min(nearest, hypot(wx - ex * along, wy - ey * along))
        if (ay > y) != (by > y) and x < ax + (y - ay) * ex / ey:
            inside = not inside
    return -nearest if inside else nearest


def globe_distance(x, y, small):
    """Distance to the nearest line of the globe, for a unit sphere."""
    radius = hypot(x, y)
    lines = [abs(radius - 1.0)]
    if radius < 1.0:
        for latitude in ([0.0] if small else [-0.5, 0.0, 0.5]):
            lines.append(abs(y - latitude))
        lines.append(abs(x))
        for width in ([0.5] if small else [0.42, 0.8]):
            # First-order distance to the ellipse of a meridian.
            value = (x / width) ** 2 + y * y - 1.0
            slope = 2.0 * hypot(x / width ** 2, y)
            if slope > 1e-6:
                lines.append(abs(value) / slope)
    return min(lines)


def pixel(x, y, size):
    edge = 1.0 / size
    cover = lambda distance: min(max(0.5 - distance / edge, 0.0), 1.0)
    small = size <= 48
    dx, dy = abs(x - 0.5) - PLATE + CORNER, abs(y - 0.5) - PLATE + CORNER
    plate = hypot(max(dx, 0.0), max(dy, 0.0)) + min(max(dx, dy), 0.0) - CORNER
    alpha = cover(plate)
    if alpha == 0.0:
        return (0, 0, 0, 0)
    brass = mix(BRASS_BRIGHT, BRASS, y / 0.45) if y < 0.45 else mix(BRASS, EMBER, (y - 0.45) / 0.6)
    colour = mix(RAISED, INK, (y - 0.06) / 0.75)
    rim = max(0.012, 1.0 * edge)
    colour = mix(colour, brass, cover(abs(plate + rim) - rim / 2) * 0.75)
    line = max(0.0085, 0.6 * edge)
    globe = globe_distance((x - CENTRE[0]) / RADIUS, (y - CENTRE[1]) / RADIUS, small) * RADIUS
    colour = mix(colour, brass, cover(globe - line))
    star_size = 0.17 if small else 0.15
    star = star_distance(x - STAR[0], y - STAR[1], star_size)
    # A dark margin lifts the star off the globe.
    colour = mix(colour, INK, cover(star - 0.028))
    colour = mix(colour, BRASS_BRIGHT, cover(star))
    return (*(round(c) for c in colour), round(alpha * 255))


def png(size):
    rows = b"".join(
        b"\0" + bytes(v for x in range(size) for v in pixel((x + 0.5) / size, (y + 0.5) / size, size))
        for y in range(size))
    chunk = lambda kind, data: (struct.pack(">I", len(data)) + kind + data
                                + struct.pack(">I", zlib.crc32(kind + data)))
    header = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header)
            + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b""))


def icns(images):
    kinds = [(b"icp4", 16), (b"icp5", 32), (b"ic07", 128), (b"ic08", 256), (b"ic09", 512),
             (b"ic11", 32), (b"ic12", 64), (b"ic13", 256), (b"ic14", 512), (b"ic10", 1024)]
    body = b"".join(kind + struct.pack(">I", len(images[size]) + 8) + images[size]
                    for kind, size in kinds)
    return b"icns" + struct.pack(">I", len(body) + 8) + body


def res(images):
    """A compiled Windows resource with one icon, as `rc.exe` would write it."""
    def resource(kind, name, data):
        header = struct.pack("<IIHHHHIHHII", len(data), 32, 0xFFFF, kind, 0xFFFF, name, 0, 0x1010, 0, 0, 0)
        return header + data + b"\0" * (-len(data) % 4)
    sizes = [16, 32, 48, 64, 128, 256]
    group = struct.pack("<HHH", 0, 1, len(sizes))
    out = struct.pack("<IIHHHHIHHII", 0, 32, 0xFFFF, 0, 0xFFFF, 0, 0, 0, 0, 0, 0)
    for number, size in enumerate(sizes, 1):
        out += resource(3, number, images[size])
        group += struct.pack("<BBBBHHIH", size % 256, size % 256, 0, 0, 1, 32, len(images[size]), number)
    return out + resource(14, 1, group)


def main():
    images = {size: png(size) for size in [16, 32, 48, 64, 128, 256, 512, 1024]}
    OUT.mkdir(parents=True, exist_ok=True)
    for name, data in [("statecraft.png", images[256]), ("statecraft.icns", icns(images)),
                       ("statecraft.res", res(images))]:
        (OUT / name).write_bytes(data)
        print(f"{name}: {len(data):,} bytes")
    return images


if __name__ == "__main__":
    main()
