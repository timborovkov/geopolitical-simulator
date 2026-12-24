"""Compile the small set of disputed borders drawn as neutral dashes on the map.

Needs only standard Python. --source-dir is a folder with the pinned Natural Earth
files named in SOURCES; --check rebuilds in memory and compares with the committed file.
"""
import argparse
import hashlib
import json
from pathlib import Path
import struct

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT/'data/map-disputed-borders.json'
REVISION = 'ca96624a56bd078437bca8184e78163e5039ad19'
LAND = 'ne_10m_admin_0_boundary_lines_land'
CLAIMS = 'ne_10m_admin_0_boundary_lines_disputed_areas'
AREAS = 'ne_10m_admin_0_disputed_areas'
SOURCES = {
    f'{LAND}.shp': 'b6811b9e2f6ed40b31622e6d261210c5e6afded9b7ad71977d3658293f56373f',
    f'{LAND}.dbf': '103d9b00b684b0380d8ded830d24a1406ed28cbb6c1f4dc3df21c50cac615403',
    f'{CLAIMS}.shp': 'b3294d9e15bc093091c3d1524ec120eeafcfc16a188177bc4cbe3d1489f25626',
    f'{CLAIMS}.dbf': '6d1e7dcfc13474dba5f304427a97190630cd04af9ea2911d2d5711735a761e34',
    f'{AREAS}.shp': '5c44088c26c93e5317a7ca3be83c6cffc4d53370a7199f070df3c42cf6f7add5',
    f'{AREAS}.dbf': '6847e4f8da4f595409e0fa09f44c08b3c5141b9fba7af8c3ff0f91e57adcdf46',
}
KINDS = {'Disputed (please verify)': 'disputed', 'Indefinite (please verify)': 'undefined',
         'Line of control (please verify)': 'control', 'Unrecognized': 'control',
         'Indeterminant frontier': 'undefined'}
# Claims that arose or were first published well after the 2000 start.
LATER = {'C01', 'C02', 'C03', 'B90'}
# Independent since 2011; the map draws Sudan in one piece.
LATER_STATE = 'South Sudan'
# Crimea and the strait beside it: Ukrainian land, so no line is drawn through it.
CRIMEA = (32.3, 44.2, 36.8, 46.3)
TOLERANCE = 0.012
AREA_TOLERANCE = 0.02


def table(path):
    data = path.read_bytes()
    count, header, size = struct.unpack('<IHH', data[4:12])
    fields, at = [], 32
    while data[at] != 13:
        fields.append((data[at:at+11].split(b'\0')[0].decode(), data[at+16]))
        at += 32
    rows = []
    for i in range(count):
        at, row = header+i*size+1, {}
        for name, length in fields:
            row[name] = data[at:at+length].decode('utf-8', 'replace').replace('\0', '').strip()
            at += length
        rows.append(row)
    return rows


def shapes(path):
    data, at, out = path.read_bytes(), 100, []
    while at < len(data):
        size = struct.unpack('>I', data[at+4:at+8])[0]*2
        record = data[at+8:at+8+size]
        at += 8+size
        if struct.unpack('<i', record[:4])[0] == 0:
            out.append([])
            continue
        parts, count = struct.unpack('<ii', record[36:44])
        starts = [*struct.unpack(f'<{parts}i', record[44:44+4*parts]), count]
        base = 44+4*parts
        points = [struct.unpack('<dd', record[base+16*i:base+16*i+16]) for i in range(count)]
        out.append([points[a:b] for a, b in zip(starts, starts[1:])])
    return out


def simplify(points, tolerance):
    """Douglas-Peucker with an explicit stack; end points always stay."""
    keep, stack = {0, len(points)-1}, [(0, len(points)-1)]
    while stack:
        a, b = stack.pop()
        (ax, ay), (bx, by) = points[a], points[b]
        dx, dy = bx-ax, by-ay
        length = (dx*dx+dy*dy)**0.5
        worst, far = 0.0, None
        for i in range(a+1, b):
            x, y = points[i][0]-ax, points[i][1]-ay
            gap = abs(x*dy-y*dx)/length if length else (x*x+y*y)**0.5
            if gap > worst:
                worst, far = gap, i
        if far is not None and worst > tolerance:
            keep.add(far)
            stack += [(a, far), (far, b)]
    return [[round(v, 3) for v in points[i]] for i in sorted(keep)]


def join(parts):
    """Chain pieces that meet end to end, so dashes run through instead of restarting."""
    parts = [list(p) for p in parts]
    merged = True
    while merged:
        merged = False
        for i, a in enumerate(parts):
            for j in range(i+1, len(parts)):
                b = parts[j]
                if a[0] in (b[0], b[-1]):
                    a.reverse()
                if a[-1] == b[-1]:
                    b.reverse()
                if a[-1] == b[0] and a[0] != a[-1]:
                    a += b[1:]
                    del parts[j]
                    merged = True
                    break
            if merged:
                break
    return parts


def inside(points, box):
    return all(box[0] <= x <= box[2] and box[1] <= y <= box[3] for x, y in points)


def build(source):
    for name, checksum in SOURCES.items():
        if hashlib.sha256((source/name).read_bytes()).hexdigest() != checksum:
            raise ValueError(f'Source checksum mismatch: {name}')
    groups = {}

    def add(kind, sides, claim, parts):
        kept = [part for part in parts if len(part) > 1 and not inside(part, CRIMEA)]
        groups.setdefault((kind, tuple(sides), claim), []).extend(kept)

    for row, parts in zip(table(source/f'{LAND}.dbf'), shapes(source/f'{LAND}.shp'), strict=True):
        sides = [row['ADM0_LEFT'], row['ADM0_RIGHT']]
        # The one Canadian entry runs through open water and is not contested on land.
        if row['FEATURECLA'] in KINDS and not {'Canada', LATER_STATE} & set(sides):
            add(KINDS[row['FEATURECLA']], sorted({s for s in sides if s}), '', parts)
    for row, parts in zip(table(source/f'{CLAIMS}.dbf'), shapes(source/f'{CLAIMS}.shp'), strict=True):
        if (row['BRK_A3'] in LATER or '2020' in row['NAME'] or row['NAME'] == 'DMZ'
                or row['MIN_ZOOM'].startswith('8') or not row['NAME']):
            continue
        if LATER_STATE in (row['ADM0_LEFT'], row['ADM0_RIGHT']) or 'South Sudan' in row['NAME']:
            continue
        kind = {'Breakaway': 'separate', 'Reference line': 'separate'}.get(row['FEATURECLA'], 'claim')
        sides = sorted({s for s in (row['ADM0_LEFT'], row['ADM0_RIGHT']) if s and s != 'SDN'})
        claim = 'Nagorno-Karabakh, limits of 1991' if row['BRK_A3'] == 'B38' else row['NAME']
        add(kind, sides, claim, parts)
    crimea = next(parts for row, parts in zip(table(source/f'{AREAS}.dbf'), shapes(source/f'{AREAS}.shp'), strict=True)
                  if row['NAME'] == 'Crimea')
    # Unnamed specks add bytes and nothing visible.
    rings = [simplify(ring, AREA_TOLERANCE) for ring in crimea if len(ring) > 12]
    lines = [{'kind': kind, 'sides': list(sides), 'claim': claim, 'points': simplify(part, TOLERANCE)}
             for (kind, sides, claim), parts in groups.items() for part in join(parts)]
    if not lines or not rings:
        raise ValueError('Disputed borders are empty')
    value = {
        'version': 1,
        'source': f'Natural Earth vector {REVISION}, 10m_cultural, public domain',
        'limitations': 'Modern reference lines, not verified for 2000. Shown without taking a side.',
        'files': SOURCES,
        'lines': lines,
        'occupied': [{'code': 'UKR', 'name': 'Crimea', 'rings': rings}],
    }
    return json.dumps(value, ensure_ascii=False, separators=(',', ':'))+'\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source-dir', type=Path, required=True)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    text = build(args.source_dir)
    if args.check:
        if OUT.read_text(encoding='utf-8') != text:
            raise SystemExit('Committed disputed borders differ from the sources')
        print('Disputed borders match their sources')
    else:
        OUT.write_text(text, encoding='utf-8', newline='\n')
        print(f'{OUT.relative_to(ROOT)}: {len(text.encode())} bytes')


if __name__ == '__main__':
    main()
