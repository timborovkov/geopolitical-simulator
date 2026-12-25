"""Provinces, outlines and land borders of the countries built from data/world-2000.json.

  python3 scripts/build_world_provinces.py --source-dir DIR [--report]

DIR holds the unpacked archive ne_10m_admin_1_states_provinces.zip (see
scripts/import_added_geometry.py, which pins the same files). Uses only Python's standard
library.

data/world-regions.json says by hand which real divisions form a province, with peoples
and shares. A country without an entry is grouped by rule: by the regions Natural Earth
names, or else by neighbouring divisions, each group named after its largest member. Its
shares of people and output are estimates from the size and number of the divisions.

Written files:
  data/world-provinces.json                   provinces, land borders between countries
  data/playable/world-divisions-10m.json      one outline per province
"""
import argparse
import collections
import hashlib
import json
import math
import re
import unicodedata
from pathlib import Path

import world_peoples

from import_added_geometry import CRIMEA, DIGESTS, NAME, URL, text
from import_country_geometry import inside as within
from import_country_geometry import polygons, records, serialize, shapes

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "data"
# Land the source files under a code of its own, and the government the pack gives it to.
PART_OF = {"KOS": "SRB", "MNE": "SRB", "SDS": "SDN", "SOL": "SOM", "CYN": "CYP", "KAB": "KAZ", "GRL": "DNK"}
# Degrees an outline may move when it is thinned, and the smallest island kept.
TOLERANCE = 0.012
LEAST_ISLAND = 0.004
LEAST_SHARED = 2


def ascii_key(name):
    plain = unicodedata.normalize("NFKD", name).encode("ascii", "ignore").decode().lower()
    return re.sub(r"[^a-z0-9]+", "_", plain).strip("_") or "land"


def ring_area(ring):
    """Square degrees, corrected for latitude."""
    twice = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(ring, ring[1:]))
    middle = sum(p[1] for p in ring) / len(ring)
    return twice / 2 * math.cos(math.radians(middle))


class Division:
    def __init__(self, row, rings):
        self.id = text(row["adm1_code"])
        code = "UKR" if self.id in CRIMEA else text(row["adm0_a3"])
        self.source = code
        self.country = PART_OF.get(code, code)
        self.name = text(row["name"]) or text(row["name_alt"]) or text(row["gn_name"]) or self.id
        self.region = text(row["region"])
        parts = polygons(rings)
        # Outer rings run one way and holes the other, so that inner borders cancel out.
        self.rings = [
            [tuple(p) for p in (ring if (ring_area(ring) < 0) == (i == 0) else reversed(ring))]
            for polygon in parts for i, ring in enumerate(polygon)
        ]
        self.area = sum(abs(ring_area(polygon[0])) for polygon in parts)
        big = max(self.rings, key=lambda r: abs(ring_area(r)), default=[(0, 0)])
        self.at = (sum(p[0] for p in big) / len(big), sum(p[1] for p in big) / len(big))


def sides_of(divisions):
    """Which divisions lie along each stretch of outline."""
    sides = collections.defaultdict(set)
    for i, d in enumerate(divisions):
        for ring in d.rings:
            for a, b in zip(ring, ring[1:]):
                if a != b:
                    sides[min(a, b), max(a, b)].add(i)
    return sides


def wanted(people, area):
    """How many provinces a country gets by rule."""
    if people < 700_000 or area < 0.15:
        return 1 if people < 350_000 or area < 0.02 else 2
    size = 2.4 + 1.05 * math.log2(1 + people / 3_000_000) + 0.35 * math.log2(1 + area / 5)
    return max(3, min(11, round(size)))


def by_rule(members, near, count):
    """Neighbouring divisions grown from seeds that lie far apart."""
    away = lambda a, b: math.hypot((a.at[0] - b.at[0]) * math.cos(math.radians(a.at[1])), a.at[1] - b.at[1])
    regions = collections.defaultdict(list)
    for d in members:
        regions[d.region].append(d)
    if "" not in regions and max(2, count - 2) <= len(regions) <= max(count + 3, 5) and len(regions) < 13:
        named = sorted(regions.items())
        whole = sum(d.area for d in members)
        big = [g for g in named if sum(d.area for d in g[1]) > 0.003 * whole]
        for name, group in named:
            if all(name != b[0] for b in big):
                for d in group:
                    min(big, key=lambda b: (min(away(d, m) for m in b[1]), b[0]))[1].append(d)
        return big
    count = min(count, len(members))
    weigh = {d.id: d.area**0.35 for d in members}
    seeds = [max(members, key=lambda d: (d.area, d.id))]
    while len(seeds) < count:
        seeds.append(max((d for d in members if d not in seeds), key=lambda d: (min(away(d, s) for s in seeds) * weigh[d.id] ** 0.5, d.id)))
    groups = [[s] for s in seeds]
    left = [d for d in members if d not in seeds]
    while left:
        i = min(range(len(groups)), key=lambda i: (sum(weigh[d.id] for d in groups[i]), i)) if len(left) else 0
        order = sorted(range(len(groups)), key=lambda i: (sum(weigh[d.id] for d in groups[i]), i))
        for i in order:
            touching = [d for d in left if any(d.id in near[m.id] for m in groups[i])]
            if touching:
                pick = min(touching, key=lambda d: (away(d, groups[i][0]), d.id))
                break
        else:
            pick = left[0]
            i = min(range(len(groups)), key=lambda i: (min(away(pick, m) for m in groups[i]), i))
        groups[i].append(pick)
        left.remove(pick)
    return [(max(g, key=lambda d: (d.area, d.id)).name, g) for g in groups]


def thin(points):
    """Douglas-Peucker without recursion."""
    keep = {0, len(points) - 1}
    stack = [(0, len(points) - 1)]
    while stack:
        a, b = stack.pop()
        (x1, y1), (x2, y2) = points[a], points[b]
        dx, dy = x2 - x1, y2 - y1
        length = math.hypot(dx, dy)
        worst, at = TOLERANCE, None
        for i in range(a + 1, b):
            x, y = points[i]
            off = abs(dx * (y - y1) - dy * (x - x1)) / length if length else math.hypot(x - x1, y - y1)
            if off > worst:
                worst, at = off, i
        if at is not None:
            keep.add(at)
            stack += [(a, at), (at, b)]
    return [points[i] for i in sorted(keep)]


def outlines(provinces, divisions):
    """Dissolve divisions into provinces; neighbours keep exactly the same border."""
    owner = {d.id: i for i, p in enumerate(provinces) for d in p["members"]}
    edges = collections.defaultdict(set)
    for d in divisions:
        who = owner.get(d.id, -1 - hash_of(d.country))
        for ring in d.rings:
            for a, b in zip(ring, ring[1:]):
                if a != b:
                    edges[min(a, b), max(a, b)].add(who)
    links = collections.defaultdict(set)
    for (a, b), who in edges.items():
        if len(who) > 1 or next(iter(who)) >= 0:
            links[a].add((b, frozenset(who)))
            links[b].add((a, frozenset(who)))
    # A joint is a point where the pair of neighbours changes.
    joint = {p for p, ends in links.items() if len(ends) != 2 or len({w for _, w in ends}) > 1}
    memo = {}

    def piece(points):
        key = tuple(points) if points[0] <= points[-1] else tuple(reversed(points))
        if key not in memo:
            memo[key] = thin(list(key))
        short = memo[key]
        return short if key[0] == points[0] and key == tuple(points) else list(reversed(short))

    result = []
    for i, p in enumerate(provinces):
        after = collections.defaultdict(list)
        seen = collections.Counter()
        for d in p["members"]:
            for ring in d.rings:
                for a, b in zip(ring, ring[1:]):
                    if a != b:
                        seen[a, b] += 1
        for (a, b), n in seen.items():
            # Rounding can lay a stretch over itself; every ring must still close.
            after[a] += [b] * (n - seen.get((b, a), 0))
        after = {a: ends for a, ends in after.items() if ends}
        rings = []
        while after:
            start = min(after)
            ring = [start]
            while True:
                here = ring[-1]
                nexts = after.get(here)
                if not nexts:
                    break
                step = nexts.pop()
                if not nexts:
                    del after[here]
                ring.append(step)
                if step == start:
                    break
            if len(ring) < 4 or ring[0] != ring[-1]:
                continue
            cuts = [k for k, q in enumerate(ring[:-1]) if q in joint]
            if not cuts:
                k = min(range(len(ring) - 1), key=lambda k: ring[k])
                ring = ring[k:-1] + ring[: k + 1]
                far = max(range(len(ring)), key=lambda k: (math.dist(ring[k], ring[0]), ring[k]))
                cuts = [0, far]
            else:
                ring = ring[cuts[0] : -1] + ring[: cuts[0] + 1]
                cuts = [k - cuts[0] for k in cuts]
            out = []
            for a, b in zip(cuts, cuts[1:] + [len(ring) - 1]):
                if b > a:
                    out += piece(ring[a : b + 1])[:-1]
            out.append(out[0])
            # An islet smaller than the tolerance keeps its own outline.
            if len(out) < 4 or abs(ring_area(out)) <= 1e-9:
                out = ring
            if len(out) >= 4 and abs(ring_area(out)) > 1e-9:
                rings.append(out)
        if not rings:
            raise ValueError(f"no outline for {p['id']}")
        big = max(abs(ring_area(r)) for r in rings)
        rings = [r for r in rings if abs(ring_area(r)) >= min(LEAST_ISLAND, big)]
        # Slivers between divisions, and holes left without the land around them, go.
        outer = [r for r in rings if ring_area(r) < 0]
        holes = [r for r in rings if ring_area(r) > 0 and any(within(o, r[0]) for o in outer)]
        result.append(polygons([[list(q) for q in r] for r in outer + holes]))
    return result


def hash_of(code):
    return sum((ord(c) - 64) * 27**i for i, c in enumerate(code[:3]))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-dir", type=Path, required=True)
    parser.add_argument("--report", action="store_true")
    args = parser.parse_args()
    raw = {}
    for ext, digest in DIGESTS.items():
        raw[ext] = (args.source_dir / f"{NAME}.{ext}").read_bytes()
        if hashlib.sha256(raw[ext]).hexdigest() != digest:
            raise ValueError(f"{ext}: input differs from the pinned source")
    divisions = [Division(row, rings) for row, rings in zip(records(raw["dbf"], encoding="utf-8"), shapes(raw["shp"]))]
    divisions = [d for d in divisions if d.rings]
    table = {row["code"]: row for row in json.loads((DATA / "world-2000.json").read_text())["countries"]}
    people = json.loads((DATA / "population-2000.json").read_text())["countries"]
    peoples = json.loads((DATA / "peoples-2000.json").read_text())
    by_hand = {}
    if (DATA / "world-regions.json").exists():
        by_hand = json.loads((DATA / "world-regions.json").read_text())["countries"]

    near = collections.defaultdict(set)
    lands = collections.Counter()
    touches_sea = set()
    for who in sides_of(divisions).values():
        ids = sorted(who)
        if len(ids) == 1:
            touches_sea.add(divisions[ids[0]].id)
        for a in ids:
            for b in ids:
                if a != b:
                    near[divisions[a].id].add(divisions[b].id)
                    pair = divisions[a].country, divisions[b].country
                    if a < b and pair[0] != pair[1]:
                        lands[tuple(sorted(pair))] += 1
    borders = sorted(p for p, n in lands.items() if n >= LEAST_SHARED)

    provinces = []
    for code, row in sorted(table.items()):
        members = [d for d in divisions if d.country == code]
        if not members:
            raise ValueError(f"{code}: no divisions")
        area = sum(d.area for d in members)
        if code in by_hand:
            groups = chosen(code, by_hand[code], members)
        else:
            count = wanted(people[code]["people"], area)
            groups = [(name, group, {}) for name, group in by_rule(members, near, count)]
        weight = [sum(d.area**0.35 for d in group) for _, group, _ in groups]
        capital = tuple(row["capital_at"])
        inside = lambda group: min(math.dist(d.at, capital) for d in group)
        named = [i for i, (_, _, facts) in enumerate(groups) if facts.get("capital")]
        home = named[0] if named else min(range(len(groups)), key=lambda i: inside(groups[i][1]))
        weight[home] *= 1.6
        keys = set()
        rows = []
        for i, (name, group, facts) in enumerate(groups):
            key = facts.get("key") or ascii_key(name)
            while key in keys:
                key += "_2"
            keys.add(key)
            total = sum(d.area for d in group) or 1
            at = facts.get("at") or [
                round(sum(d.at[k] * (d.area or 1e-9) for d in group) / total * 10) for k in (0, 1)
            ]
            rows.append(dict(
                id=f"{code}.{key}", country=code, name=name,
                people=facts.get("people", weight[i]), economy=facts.get("economy", weight[i] * (1.35 if i == home else 1)),
                peoples=facts.get("peoples", {}), restive=facts.get("restive", 0),
                capital=i == home, at=at,
                coast=any(d.id in touches_sea for d in group), area=round(total * 12_365),
                quality="estimated" if code in by_hand else "rule",
                members=group))
        for field in ("people", "economy"):
            total = sum(r[field] for r in rows)
            for r in rows:
                r[field] = max(1, round(r[field] * 1000 / total))
            max(rows, key=lambda r: r[field])[field] += 1000 - sum(r[field] for r in rows)
        settled, unknown = world_peoples.settle(code, [(r["people"], r["peoples"]) for r in rows], peoples)
        for r, own in zip(rows, settled):
            r["peoples"] = own
        for name, percent in unknown:
            print(f"{code}: no entry for {name} ({percent}%)")
        provinces += rows

    shapes_out = outlines(provinces, divisions)
    subdivisions = []
    for i, (p, polys) in enumerate(zip(provinces, shapes_out)):
        division = f"{p['country']}-W{sum(q['country'] == p['country'] for q in provinces[:i]) + 1:02}"
        p["division"] = division
        subdivisions.append(dict(id=division, country=p["country"], name=p["name"], alternate_name="",
                                 kind="Province", source_row=0, polygons=polys))
        p["made_of"] = sorted(d.id for d in p.pop("members"))
    if args.report:
        for p in provinces:
            print(p["id"], p["name"], p["people"], p["coast"], len(p["made_of"]))
    source = dict(
        source="Natural Earth admin-1 states/provinces 1:10m, v5.1.1", url=URL,
        source_sha256=DIGESTS, license="Public domain",
        license_url="https://www.naturalearthdata.com/about/terms-of-use/",
        transformation=f"Divisions merged into provinces of the game, outlines thinned by {TOLERANCE} degrees with shared borders kept identical, islands under {LEAST_ISLAND} square degrees left out.",
        limitations="Divisions are those of the release, not of 1 January 2000; only their outlines are used.",
        compiled_sha256=hashlib.sha256(serialize(subdivisions).encode("utf-8")).hexdigest())
    (DATA / "playable/world-divisions-10m.json").write_text(
        serialize(dict(source=source, subdivisions=subdivisions)), encoding="utf-8", newline="\n")
    note = ("Provinces of the countries built from world-2000.json, and every land border between two countries, "
            "by scripts/build_world_provinces.py. Shares of people and output and the peoples are estimates.")
    dump = lambda v: json.dumps(v, ensure_ascii=False, separators=(",", ":"))
    lines = ",\n".join(dump(p) for p in provinces)
    (DATA / "world-provinces.json").write_text(
        f'{{"note":{dump(note)},"borders":{dump(borders)},"provinces":[\n{lines}\n]}}\n', encoding="utf-8", newline="\n")
    counts = collections.Counter(p["country"] for p in provinces)
    points = sum(len(r) for d in subdivisions for polygon in d["polygons"] for r in polygon)
    print(f"{len(provinces)} provinces in {len(counts)} countries, {len(borders)} land borders, {points} points")
    print(sorted(collections.Counter(counts.values()).items()))


def chosen(code, spec, members):
    """Groups written by hand; `*` takes every division nobody else named."""
    left = {d.id: d for d in members}
    groups = []
    rest = None
    for p in spec:
        group = []
        for want in p["divisions"]:
            if want == "*":
                rest = len(groups)
                continue
            found = [d for d in left.values() if want in (d.id, d.name) or want == f"@{d.region}" or want == f"#{d.source}"]
            if not found:
                raise ValueError(f"{code}: no division {want!r}; left: {sorted(d.name for d in left.values())}")
            for d in found:
                group.append(left.pop(d.id))
        groups.append((p["name"], group, p))
    if left:
        if rest is None:
            raise ValueError(f"{code}: nobody has {sorted(d.name for d in left.values())}")
        groups[rest][1].extend(left.values())
    empty = [name for name, group, _ in groups if not group]
    if empty:
        raise ValueError(f"{code}: empty {empty}")
    return groups


if __name__ == "__main__":
    main()
