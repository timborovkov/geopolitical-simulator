#!/usr/bin/env python3
"""How the ages of a province differ from those of its country in 2000.

  python3 scripts/build_province_ages.py --work-dir DIR     read the maps, then write
  python3 scripts/build_province_ages.py --work-dir DIR --write-only
  python3 scripts/build_province_ages.py --check            look at the written file

Reads the maps of WorldPop, "Global age and sex structures 2000-2020", unconstrained, on a
grid of about one kilometre, for the year 2000 (CC BY 4.0), one country after the other:
some fifteen gigabytes in all, of which no more than one country is kept. The sums by province
stay in DIR/sums.jsonl, so that a broken run goes on where it stopped.

The maps give London the ages of the whole country, so the United Kingdom comes from the
official population estimates by region and age group for 2000 (Office for National Statistics,
NM_31_1 on nomisweb.co.uk, Open Government Licence v3.0), kept in DIR/gbr.csv.

Reading the maps needs the packages numpy and rasterio; --write-only and --check need nothing.
"""
import argparse
import collections
import concurrent.futures
import csv
import json
import pathlib
import sys
import time
import urllib.error
import urllib.request

import build_province_borders as borders

ROOT = pathlib.Path(__file__).resolve().parent.parent / "data"
TARGET = ROOT / "province-ages-2000.json"
URL = "https://data.worldpop.org/GIS/AgeSex_structures/Global_2000_2020_1km/unconstrained/2000/"
# First year of the age groups that are read: one of two, the others lie between them.
AGES = (1, 10, 20, 30, 40, 50, 60, 70, 80)
UK_URL = (
    "https://www.nomisweb.co.uk/api/v01/dataset/NM_31_1.data.csv?geography=TYPE480&date=2000&sex=7"
    "&age=1...19&measures=20100&select=geography_name,age,obs_value"
)
# Which of the groups above each age group of the British table belongs to.
UK_AGES = {1: 0, 2: 0, 4: 1, 6: 2, 8: 3, 10: 4, 12: 5, 14: 6, 16: 7, 18: 8, 19: 8}
# Lands the maps keep apart from the country that held them in 2000.
PARTS = {"SRB": ("SRB", "MNE", "KOS"), "SDN": ("SDN", "SSD"), "MAR": ("MAR", "ESH")}
# A province whose map holds fewer people than this says nothing.
LEAST = 2000


def outlines():
    """Polygons of every province, by country."""
    atlas = json.loads((ROOT / "administrative-references-10m.json").read_text())
    provinces = json.loads((ROOT / "provinces.json").read_text())["provinces"]
    home = {d: p["id"] for p in provinces for d in p["divisions"]}
    first = {p["country"] for p in provinces}
    kits = set()
    for code, province, divisions in borders.added_provinces():
        kits.add(code)
        home.update((division, province) for division in divisions)
    for _, province, divisions in borders.world_provinces():
        home.update((division, province) for division in divisions)
    rows = [d for d in atlas["subdivisions"] if d["country"] in first]
    rows += json.loads((ROOT / "playable/world-divisions-10m.json").read_text())["subdivisions"]
    for code in sorted(kits):
        rows += json.loads((ROOT / f"playable/{code}-divisions-10m.json").read_text())["subdivisions"]
    out = collections.defaultdict(lambda: collections.defaultdict(list))
    for row in rows:
        if province := home.get(row["id"]):
            out[province.split(".")[0]][province] += row["polygons"]
    return {code: dict(places) for code, places in sorted(out.items()) if len(places) > 1}


def fetch(url, path):
    for wait in (5, 20, 60, 0):
        try:
            with urllib.request.urlopen(url, timeout=120) as source, open(path, "wb") as target:
                while block := source.read(1 << 20):
                    target.write(block)
            return path
        except urllib.error.HTTPError as error:
            if error.code == 404:
                return None
        except OSError:
            pass
        time.sleep(wait)
    raise SystemExit(f"cannot read {url}")


def read_country(code, places, folder):
    """People of each age group on the map of each province."""
    import numpy
    import rasterio
    import rasterio.features

    names = sorted(places)
    sums = {name: [0.0] * len(AGES) for name in names}
    for part in PARTS.get(code, (code,)):
        jobs = [(i, f"{part.lower()}_{sex}_{age}_2000_1km.tif") for i, age in enumerate(AGES) for sex in "fm"]
        with concurrent.futures.ThreadPoolExecutor(6) as pool:
            files = list(pool.map(lambda job: fetch(f"{URL}{part}/{job[1]}", folder / job[1]), jobs))
        zones = None
        for (i, _), path in zip(jobs, files):
            if path is None:
                continue
            with rasterio.open(path) as source:
                if zones is None:
                    shapes = [
                        ({"type": "Polygon", "coordinates": polygon}, k + 1)
                        for k, name in enumerate(names)
                        for polygon in places[name]
                    ]
                    zones = rasterio.features.rasterize(
                        shapes, out_shape=source.shape, transform=source.transform, dtype="int32"
                    )
                for _, window in source.block_windows(1):
                    people = source.read(1, window=window).astype("float64")
                    people[~(people > 0)] = 0
                    here = zones[window.toslices()]
                    found = numpy.bincount(here.ravel(), people.ravel(), len(names) + 1)
                    for k, name in enumerate(names):
                        sums[name][i] += float(found[k + 1])
            path.unlink()
    return {name: [round(v) for v in row] for name, row in sums.items()}


def united_kingdom(folder):
    """People of each age group by region, from the official estimates."""
    path = folder / "gbr.csv"
    if not path.exists():
        fetch(UK_URL, path)
    sums = collections.defaultdict(lambda: [0] * len(AGES))
    for row in csv.DictReader(path.read_text().splitlines()):
        region = row["GEOGRAPHY_NAME"].split(" and ")[0].lower().replace(" ", "_")
        if (group := UK_AGES.get(int(row["AGE"]))) is not None:
            sums[f"GBR.{region}"][group] += int(row["OBS_VALUE"])
    if set(sums) != set(outlines()["GBR"]):
        sys.exit(f"the British table does not fit the provinces: {sorted(sums)}")
    return dict(sums)


def write(sums):
    """Thousandths of the usual share of each age group, 1000 for that of the country."""
    rows, flat = {}, []
    for code, places in sorted(sums.items()):
        whole = [sum(row[i] for row in places.values()) for i in range(len(AGES))]
        if min(whole, default=0) <= 0:
            continue
        found = {}
        for name, row in sorted(places.items()):
            if sum(row) >= LEAST:
                found[name] = [
                    round(1000 * (v / sum(row)) / (w / sum(whole))) for v, w in zip(row, whole)
                ]
        # Where the maps know only the country, every province looks the same.
        if all(abs(v - 1000) <= 5 for row in found.values() for v in row):
            flat.append(code)
            continue
        rows.update(found)
    note = (
        "Share of people aged 1-4, 10-14, 20-24 ... 80 and over in a province against the share in its "
        "whole country, in thousandths. Summed from WorldPop, Global age and sex structures 2000-2020, "
        "unconstrained, 1 km, year 2000 (CC BY 4.0) by scripts/build_province_ages.py; the United Kingdom from "
        "the mid-2000 population estimates of the Office for National Statistics (OGL v3.0). Many divisions "
        "rest on a later census; countries under national had no figures below the country."
    )
    lines = ",\n".join(f"{json.dumps(name)}:{json.dumps(row, separators=(',', ':'))}" for name, row in rows.items())
    TARGET.write_text(
        '{"note":%s,\n"ages":%s,\n"national":%s,\n"provinces":{\n%s\n}}\n'
        % (json.dumps(note), json.dumps(AGES), json.dumps(flat), lines)
    )
    print(f"{len(rows)} provinces with ages of their own; national only: {' '.join(flat) or 'none'}")


def check():
    data = json.loads(TARGET.read_text())
    known = {name for places in outlines().values() for name in places}
    wrong = [n for n, row in data["provinces"].items() if n not in known or len(row) != len(AGES) or min(row) <= 0]
    if wrong or tuple(data["ages"]) != AGES:
        sys.exit(f"province ages do not fit the provinces: {wrong[:10]}")
    print(f"{len(data['provinces'])} provinces checked")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--work-dir", type=pathlib.Path)
    parser.add_argument("--write-only", action="store_true")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    if args.check:
        return check()
    if not args.work_dir:
        parser.error("--work-dir is needed to read the maps")
    log = args.work_dir / "sums.jsonl"
    sums = dict(json.loads(line) for line in log.read_text().splitlines()) if log.exists() else {}
    if not args.write_only:
        for code, places in outlines().items():
            if code not in sums:
                sums[code] = read_country(code, places, args.work_dir)
                with open(log, "a") as target:
                    target.write(json.dumps([code, sums[code]]) + "\n")
                print(code, len(places), flush=True)
    sums["GBR"] = united_kingdom(args.work_dir)
    return write(sums)


if __name__ == "__main__":
    main()
