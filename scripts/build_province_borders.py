#!/usr/bin/env python3
"""Derive which provinces share a land border from the bundled division outlines.

Run it again whenever data/provinces.json changes. Islands and provinces that touch
no other province get no pair here; the game links them to the nearest ones.
"""
import collections
import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent / "data"
# Shared outline segments below this count are corners, not borders.
LEAST = 3


def main():
    atlas = json.loads((ROOT / "administrative-references-10m.json").read_text())
    provinces = json.loads((ROOT / "provinces.json").read_text())["provinces"]
    home = {d: p["id"] for p in provinces for d in p["divisions"]}
    sides = collections.defaultdict(set)
    for division in atlas["subdivisions"]:
        province = home.get(division["id"])
        if province is None:
            continue
        for polygon in division["polygons"]:
            for ring in polygon:
                for a, b in zip(ring, ring[1:]):
                    sides[tuple(sorted((tuple(a), tuple(b))))].add(province)
    shared = collections.Counter()
    for touching in sides.values():
        names = sorted(touching)
        for i, a in enumerate(names):
            for b in names[i + 1 :]:
                shared[a, b] += 1
    pairs = sorted(pair for pair, n in shared.items() if n >= LEAST)
    lines = ",\n".join(json.dumps(pair, separators=(",", ":")) for pair in pairs)
    note = (
        "Provinces that share a land border, derived from the division outlines in "
        "administrative-references-10m.json by scripts/build_province_borders.py."
    )
    text = '{"note":%s,"borders":[\n%s\n]}\n' % (json.dumps(note), lines)
    (ROOT / "province-borders.json").write_text(text)
    print(f"{len(pairs)} borders between {len(provinces)} provinces")


if __name__ == "__main__":
    main()
