#!/usr/bin/env python3
"""Build data/hazards.json: a 2.5 degree grid of natural hazards and climate.

Only observations from before 2000 go in. Every source is a work of the United States
government in the public domain:

* USGS earthquake catalogue (ComCat), magnitude 6 and above, 1950 to 1999
* NOAA NCEI IBTrACS v04r01, tropical cyclones of hurricane strength, 1970 to 1999
* NOAA NCEI / Smithsonian volcano locations, volcanoes with historical eruptions
* NOAA PSL CMAP monthly precipitation, 1979 to 1999
* NOAA PSL NCEP/NCAR reanalysis surface air temperature, 1970 to 1999

Usage: build_hazards.py DIRECTORY, holding quake.csv, ibtracs.csv, volcanoes-*.json,
precip.mon.mean.nc and air.mon.mean.nc (see data/README.md for the addresses).
Needs numpy and netCDF4; neither is needed to build or play the game.
"""
import csv
import json
import math
import sys
from collections import defaultdict
from pathlib import Path

import netCDF4
import numpy as np

STEP = 2.5
ROWS, COLS = 72, 144
DIGITS = "0123456789abcdefghijklmnopqrstuvwxyz"
source = Path(sys.argv[1])
lats = 90 - STEP / 2 - STEP * np.arange(ROWS)
lons = -180 + STEP / 2 + STEP * np.arange(COLS)
GRID_LON, GRID_LAT = np.meshgrid(lons, lats)


def km(lat, lon):
    """Distance of every cell centre from one place."""
    a, b = np.radians(GRID_LAT), math.radians(lat)
    turn = np.radians(GRID_LON - lon)
    cos = np.sin(a) * math.sin(b) + np.cos(a) * math.cos(b) * np.cos(turn)
    return 6371 * np.arccos(np.clip(cos, -1, 1))


def rate(value):
    """Rates on a scale where four steps double them."""
    return np.rint(4 * np.log2(1 + value)).astype(int)


def rows(levels):
    levels = np.clip(levels, 0, 35)
    return ["".join(DIGITS[v] for v in row) for row in levels]


# Strong earthquakes a century within 250 km. Deep ones shake the surface less.
quake = np.zeros((ROWS, COLS))
with open(source / "quake.csv", newline="") as file:
    for r in csv.DictReader(file):
        depth = float(r["depth"] or 33)
        weight = 1 if depth < 70 else 0.3 if depth < 200 else 0
        if weight:
            quake += weight * (km(float(r["latitude"]), float(r["longitude"])) < 250)
quake *= 100 / 50

# Tropical cyclones of hurricane strength a century that pass within 200 km.
storm = np.zeros((ROWS, COLS))
months = np.zeros((12, ROWS, COLS))
tracks = defaultdict(set)
with open(source / "ibtracs.csv", newline="") as file:
    for r in csv.DictReader(file):
        if not r["SEASON"].isdigit() or not 1970 <= int(r["SEASON"]) <= 1999:
            continue
        wind = max((float(r[k]) for k in ("WMO_WIND", "USA_WIND") if r[k].strip()), default=0)
        if wind >= 64:
            month = int(r["ISO_TIME"][5:7])
            tracks[r["SID"]].add((float(r["LAT"]), (float(r["LON"]) + 180) % 360 - 180, month))
for points in tracks.values():
    near = np.zeros((ROWS, COLS), dtype=bool)
    for lat, lon, month in points:
        here = km(lat, lon) < 200
        months[month - 1] += here
        near |= here
    storm += near
storm *= 100 / 30

# Volcanoes that erupted in historical times within 150 km.
volcano = np.zeros((ROWS, COLS))
for path in sorted(source.glob("volcanoes-*.json")):
    for v in json.loads(path.read_text())["items"]:
        if v.get("status") == "Historical" and "latitude" in v:
            volcano += km(v["latitude"], v["longitude"]) < 150


def monthly(path, name, first, last):
    """Values by year and month on the grid above."""
    with netCDF4.Dataset(path) as d:
        time = d["time"]
        dates = netCDF4.num2date(time[:], time.units)
        pick = [i for i, t in enumerate(dates) if first <= t.year <= last]
        data = np.ma.filled(d[name][pick].astype(float), np.nan)
        lat, lon = np.array(d["lat"][:]), np.array(d["lon"][:])
    years = np.array([dates[i].year for i in pick])
    row = [int(np.abs(lat - v).argmin()) for v in lats]
    column = [int(np.abs((lon - v + 180) % 360 - 180).argmin()) for v in lons]
    data = data[:, row][:, :, column]
    full = [y for y in sorted(set(years)) if (years == y).sum() == 12]
    return np.stack([data[years == y] for y in full])


rain = monthly(source / "precip.mon.mean.nc", "precip", 1979, 1999)
heat = monthly(source / "air.mon.mean.nc", "air", 1970, 1999)
# A few cells near the poles have no figures; nobody lives there.
rain, heat = np.nan_to_num(rain), np.nan_to_num(heat, nan=-30)
yearly = rain.mean(axis=1)
mean = yearly.mean(axis=0)
swing = 100 * yearly.std(axis=0) / np.maximum(mean, 0.05)
season = rain.mean(axis=0)
warmth = heat.mean(axis=0)

out = {
    "note": "Natural hazards and climate before 2000 on a grid of 2.5 degrees. The first"
    " row lies furthest north, the first column furthest west. One character a cell, 0-9"
    " then a-z. Built by scripts/build_hazards.py; sources in data/README.md.",
    "quake": rows(rate(quake)),
    "storm": rows(rate(storm)),
    "storm_month": rows(np.where(storm > 0, months.argmax(axis=0) + 1, 0)),
    "volcano": rows(np.rint(volcano).astype(int)),
    "rain": rows(rate(mean)),
    "swing": rows(np.rint(swing / 2).astype(int)),
    "wet": rows(rate(np.max(season, axis=0))),
    "wet_month": rows(np.argmax(season, axis=0) + 1),
    "warm": rows(np.rint(np.max(warmth, axis=0)).astype(int)),
    "warm_month": rows(np.argmax(warmth, axis=0) + 1),
}
target = Path(__file__).resolve().parent.parent / "data" / "hazards.json"
target.write_text(json.dumps(out, indent=1) + "\n")
print(target, target.stat().st_size, "bytes")
for name, lat, lon in [
    ("Tokyo", 35.7, 139.7), ("Manila", 14.6, 121), ("Berlin", 52.5, 13.4),
    ("Dhaka", 23.7, 90.4), ("Niamey", 13.5, 2.1), ("Miami", 25.8, -80.2),
    ("Tehran", 35.7, 51.4), ("Jakarta", -6.2, 106.8), ("Sydney", -33.9, 151.2),
]:
    r, c = int((90 - lat) / STEP), int((lon + 180) / STEP)
    print(name, {k: DIGITS.index(v[r][c]) for k, v in out.items() if k != "note"})
