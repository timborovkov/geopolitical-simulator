#!/usr/bin/env python3
"""Derive which provinces share a land border from the bundled division outlines.

Run it again whenever data/provinces.json, data/world-provinces.json, data/playable or the
provinces of an added country in strategy/roster change. Islands and provinces that touch no other province
get no pair here; the game links them to the nearest ones.
"""
import collections
import json
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parent.parent / "data"
ROSTER = ROOT.parent / "crates/sim-core/src/strategy/roster"
# Shared outline segments below this count are corners, not borders.
LEAST = 3
# Outlines of added countries come from a newer edition, so their points only lie close
# to those of a neighbour: this many degrees, for at least this many points.
CLOSE = 0.02
LEAST_CLOSE = 6


def added_provinces():
    """Divisions of the provinces in the kits, by province."""
    for kit in sorted(ROSTER.glob("*/mod.rs")):
        text = kit.read_text()
        code = re.search(r'code: "([A-Z]{3})"', text)
        if not code:
            continue  # the table countries, read from data/world-provinces.json
        code = code[1]
        for key, divisions in re.findall(r'\bprovince\(\s*"(\w+)".*?&\[((?:\s*"[A-Z]{3}-\w+",?)+)\s*\]', text, re.S):
            yield code, f"{code}.{key}", re.findall(r'"([^"]+)"', divisions)


def world_provinces():
    """The provinces of the countries built from the tables, each one division."""
    for p in json.loads((ROOT / "world-provinces.json").read_text())["provinces"]:
        yield p["country"], p["id"], [p["division"]]


def close_borders(points, country):
    """Pairs of provinces from different sources whose outlines run side by side."""
    cells = collections.defaultdict(set)
    for province, where in points.items():
        for x, y in where:
            cells[int(x // CLOSE), int(y // CLOSE)].add((x, y, province))
    near = collections.defaultdict(set)
    for province, where in points.items():
        for x, y in where:
            i, j = int(x // CLOSE), int(y // CLOSE)
            for cell in ((i + a, j + b) for a in (-1, 0, 1) for b in (-1, 0, 1)):
                for u, v, other in cells.get(cell, ()):
                    if country[other] != country[province] and (u - x) ** 2 + (v - y) ** 2 <= CLOSE**2:
                        near[tuple(sorted((province, other)))].add((x, y))
    return {pair for pair, where in near.items() if len(where) >= LEAST_CLOSE}


def main():
    atlas = json.loads((ROOT / "administrative-references-10m.json").read_text())
    provinces = json.loads((ROOT / "provinces.json").read_text())["provinces"]
    home = {d: p["id"] for p in provinces for d in p["divisions"]}
    country = {p["id"]: p["country"] for p in provinces}
    for code, province, divisions in added_provinces():
        country[province] = code
        home.update((division, province) for division in divisions)
    by_hand = set(country.values())
    for code, province, divisions in world_provinces():
        country[province] = code
        home.update((division, province) for division in divisions)
    world = set(country.values()) - by_hand
    added = {code for code in country.values()} - {p["country"] for p in provinces}
    subdivisions = [d for d in atlas["subdivisions"] if d["country"] not in added]
    subdivisions += json.loads((ROOT / "playable/world-divisions-10m.json").read_text())["subdivisions"]
    for code in sorted(added - world):
        subdivisions += json.loads((ROOT / f"playable/{code}-divisions-10m.json").read_text())["subdivisions"]
    points = collections.defaultdict(set)
    sides = collections.defaultdict(set)
    for division in subdivisions:
        province = home.get(division["id"])
        if province is None:
            continue
        for polygon in division["polygons"]:
            for ring in polygon:
                points[province].update(map(tuple, ring))
                for a, b in zip(ring, ring[1:]):
                    sides[tuple(sorted((tuple(a), tuple(b))))].add(province)
    shared = collections.Counter()
    for touching in sides.values():
        names = sorted(touching)
        for i, a in enumerate(names):
            for b in names[i + 1 :]:
                shared[a, b] += 1
    pairs = {pair for pair, n in shared.items() if n >= LEAST}
    pairs |= {pair for pair in close_borders(points, country) if added & {country[p] for p in pair}}
    pairs = sorted(pairs)
    lines = ",\n".join(json.dumps(pair, separators=(",", ":")) for pair in pairs)
    note = (
        "Provinces that share a land border, derived from the division outlines in "
        "administrative-references-10m.json and playable/ by scripts/build_province_borders.py."
    )
    text = '{"note":%s,"borders":[\n%s\n]}\n' % (json.dumps(note), lines)
    (ROOT / "province-borders.json").write_text(text)
    print(f"{len(pairs)} borders between {len(country)} provinces")


if __name__ == "__main__":
    main()
