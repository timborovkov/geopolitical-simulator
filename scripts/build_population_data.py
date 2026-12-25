#!/usr/bin/env python3
"""Compile data/population-2000.json: age, births, deaths and work by country at the start.

Stocks are those of 1 January 2000 and flows those of 1999, or the nearest earlier year
(for a few World Bank series 2000 when nothing earlier exists). Files are read from
--source-dir, or downloaded into it when they are missing. The UN files are pinned by
digest; the World Bank API has no fixed releases, so the values read are kept in the output.

Python standard library only. `--check` compares the committed file with a fresh build.
"""
import argparse
import csv
import gzip
import hashlib
import json
import pathlib
import sys
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUTPUT = ROOT / "data/population-2000.json"
ATLAS = ROOT / "data/map-atlas/atlas.json"
PACK = ROOT / "data/initial-2000-grand-strategy.json"
UN = "https://population.un.org/wpp/assets/Excel%20Files/1_Indicator%20(Standard)/CSV_FILES/"
UN_FILES = {
    "WPP2024_Demographic_Indicators_Medium.csv.gz": "286ac36bb1415e2e1ade03acfef0a29f0e4c087e2f78e38c48f50c5df89082bc",
    "WPP2024_Fertility_by_Age5.csv.gz": "c0d3b5b7e992902df3be1980cfa86c440c1cd673ecec9d4826142a03aece04ec",
    "WPP2024_Life_Table_Abridged_Medium_1950-2023.csv.gz": "3d6e82f23023b5f20e1c190752758f637599974fdcac02d38b94c80c4081f982",
    "WPP2024_Population1JanuaryByAge5GroupSex_Medium.csv.gz": "29fbfe94ddfc776d560f6643ebc2b77da5a10c5af01383aa3b59cb9bdfe96622",
}
BANK = "https://api.worldbank.org/v2/country/all/indicator/{}?date=1985:2000&format=json&per_page=6000"
SERIES = {
    "urban": "SP.URB.TOTL.IN.ZS",
    "farm": "SL.AGR.EMPL.ZS",
    "industry": "SL.IND.EMPL.ZS",
    "service": "SL.SRV.EMPL.ZS",
    "idle": "SL.UEM.TOTL.ZS",
    "active": "SL.TLF.ACTI.ZS",
    "foreign": "SM.POP.TOTL.ZS",
    "secondary": "SE.SEC.ENRR",
    "tertiary": "SE.TER.ENRR",
    "attained": "SE.SEC.CUAT.UP.ZS",
    "literate": "SE.ADT.LITR.ZS",
    "self": "SL.EMP.SELF.ZS",
    "income": "NY.GDP.PCAP.PP.KD",
    "remitted": "BX.TRF.PWKR.DT.GD.ZS",
}
# Yugoslavia of 2000 is published as three places today.
PARTS = {"SRB": ["SRB", "MNE", "XKX"]}
# Rounded hand estimates where the World Bank publishes nothing. They count as guesses.
HAND = {
    "TWN": {"urban": 770, "farm": 80, "industry": 370, "idle": 30, "active": 640, "self": 320,
            "secondary": 960, "tertiary": 560, "literate": 960, "foreign": 15, "income": 30000},
    "PRK": {"income": 1800, "secondary": 900, "tertiary": 150, "literate": 980},
    "CUB": {"income": 11000},
    "SYR": {"income": 6500},
    "SOM": {"income": 900},
    "ERI": {"income": 1800},
    "DJI": {"income": 3000},
    "VEN": {"income": 16000},
    "YEM": {"income": 3500},
}
AGES = 17
# Drawn as part of a neighbour on the bundled map.
MISSING_AT = {"PSE": [349, 318]}
MISSING_BORDERS = [("PSE", "ISR"), ("PSE", "JOR"), ("PSE", "EGY")]


def digest(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def fetch(folder, name, url, pinned=None):
    path = folder / name
    if not path.exists():
        print(f"Downloading {name}", file=sys.stderr)
        with urllib.request.urlopen(url, timeout=600) as r:
            path.write_bytes(r.read())
    if pinned and digest(path) != pinned:
        sys.exit(f"{name} differs from the pinned release")
    return path


def rows(path, year):
    """Rows of countries for one year. Lines are filtered before parsing: the files are large."""
    with gzip.open(path, "rt", encoding="utf-8-sig", newline="") as f:
        head = next(csv.reader([next(f)]))
        mark = f",Medium,{year},"
        for r in csv.reader(line for line in f if mark in line):
            row = dict(zip(head, r))
            if row["LocTypeName"] == "Country/Area" and row["Time"] == str(year):
                yield row


def un(folder):
    """People by age on 1 January 2000, and births and deaths by age in 1999."""
    out = {}
    path = {n: fetch(folder, n, UN + n, sha) for n, sha in UN_FILES.items()}
    names = list(path)

    def place(row):
        return out.setdefault(row["ISO3_code"], {"ages": [0.0] * AGES, "women": [0.0] * 21,
                                                 "births": [0.0] * 9, "dx": {}, "Lx": {}, "Tx": {}, "lx": {}})
    for r in rows(path[names[3]], 2000):
        c = place(r)
        band = int(r["AgeGrpStart"]) // 5
        c["ages"][min(band, AGES - 1)] += float(r["PopTotal"]) * 1000
        c["women"][band] += float(r["PopFemale"]) * 1000
    for r in rows(path[names[1]], 1999):
        place(r)["births"][int(r["AgeGrpStart"]) // 5 - 2] = float(r["ASFR"])
    for r in rows(path[names[2]], 1999):
        if r["Sex"] == "Total":
            c, age = place(r), int(r["AgeGrpStart"])
            for k in ("dx", "Lx", "Tx", "lx"):
                c[k][age] = float(r[k])
    for r in rows(path[names[0]], 1999):
        c = place(r)
        c["net"] = float(r["CNMR"])
        c["life"] = float(r["LEx"])
        c["tfr"] = float(r["TFR"])
    return out


def bank(folder):
    out = {}
    for key, series in SERIES.items():
        name = f"worldbank-{series}.json"
        data = json.loads(fetch(folder, name, BANK.format(series)).read_text())[1]
        best = {}
        for x in data:
            code, year = x["countryiso3code"], int(x["date"])
            if x["value"] is None or len(code) != 3:
                continue
            # 1999 first, then earlier years, then 2000.
            rank = 1999 - year if year < 2000 else 100
            if code not in best or rank < best[code][0]:
                best[code] = (rank, x["value"])
        out[key] = {c: v for c, (_, v) in best.items()}
    return out


def split(total, weights):
    """Whole parts of `total` by weight, largest remainders first."""
    s = sum(weights) or 1
    exact = [total * w / s for w in weights]
    parts = [int(v) for v in exact]
    order = sorted(range(len(weights)), key=lambda i: (parts[i] - exact[i], i))
    for i in order[: total - sum(parts)]:
        parts[i] += 1
    return parts


def country(code, u, b):
    parts = [u[p] for p in PARTS.get(code, [code]) if p in u]
    if not parts:
        return None
    ages = [sum(p["ages"][i] for p in parts) for i in range(AGES)]
    people = sum(ages)

    def mean(f):
        return sum(f(p) * sum(p["ages"]) for p in parts) / people

    births = []
    for k in range(7):
        # The few births outside 15 to 49 are counted with the nearest group.
        asfr = lambda p, k=k: p["births"][k + 1] + (p["births"][0] if k == 0 else p["births"][8] if k == 6 else 0)
        births.append(round(mean(asfr) * 10))
    deaths = []
    for i in range(AGES):
        def rate(p, i=i):
            if i == 0:
                return (p["dx"][0] + p["dx"][1]) / (p["Lx"][0] + p["Lx"][1])
            if i == AGES - 1:
                # Deaths above eighty in the people who are there, not in a stable population.
                top = [a for a in p["dx"] if a >= 80]
                weights = [p["Lx"][a] for a in top]
                return sum(p["dx"][a] for a in top) / sum(weights)
            return p["dx"][i * 5] / p["Lx"][i * 5]
        deaths.append(round(mean(rate) * 100_000))
    guess = []

    def share(key, fallback, scale=10):
        got = [b[key][p] for p in PARTS.get(code, [code]) if p in b[key]][:1]
        if not got:
            guess.append(key)
            return HAND.get(code, {}).get(key, fallback)
        return round(got[0] * scale)

    life = mean(lambda p: p["life"])
    income = share("income", 2500, 1)
    poor = max(0, 75 - life)
    urban = share("urban", round(max(150, 800 - 14 * poor)))
    farm = share("farm", round(min(800, 60 + 20 * poor)))
    industry = share("industry", round((1000 - farm) * 0.35))
    secondary = min(share("secondary", round(max(100, 950 - 25 * poor))), 1100)
    tertiary = min(share("tertiary", secondary // 5), 750)
    literate = min(share("literate", round(max(300, min(990, 1010 - 18 * poor)))), 1000)
    attained = share("attained", -1)
    if attained < 0:
        # Adults went to school a generation ago, when fewer did.
        attained = round(secondary * 0.45 * literate / 1000)
    return {
        "people": round(people),
        "ages": split(10_000, ages),
        "births": births,
        "deaths": deaths,
        "net": round(mean(lambda p: p["net"]) * 100),
        "life": round(life * 10),
        "urban": urban,
        "work": split(1000, [farm, industry, max(1, 1000 - farm - industry)]),
        "idle": share("idle", 90),
        "active": share("active", 660),
        "self": share("self", round(min(900, 120 + 0.8 * farm))),
        "school": [min(attained, 950), secondary, tertiary],
        "literate": literate,
        "foreign": share("foreign", 20),
        "remitted": share("remitted", 0, 100),
        "income": income,
        "guess": guess,
    }


def geography(owners):
    """Middle of the settled land in tenths of a degree, and neighbours on land, from the bundled map."""
    atlas = json.loads(ATLAS.read_text(encoding="utf-8"))
    codes = {c["id"]: owners.get(c["code"], c["code"]) for c in atlas["countries"]}
    middle, corners = {}, {}
    for c in atlas["countries"]:
        code = codes[c["id"]]
        middle.setdefault(code, [0.0, 0.0, 0.0])
        if owners.get(c["code"]) is None:
            for v, a in enumerate(c["anchor"]):
                middle[code][v] = a / 1000
            middle[code][2] = 0.001
        for part in c["lods"][0]:
            for ring in part["rings"]:
                for x, y in ring:
                    corners.setdefault((x, y), set()).add(code)
    for city in atlas["cities"]:
        code, (x, y) = codes.get(city["country"]), city["position"]
        if code is None:
            continue
        m, w = middle[code], 1 / (1 + city["rank"])
        # Nobody lives on both sides of the date line here except Fiji and Russia.
        m[0], m[1], m[2] = m[0] + x * w, m[1] + y * w, m[2] + w
    borders = {}
    for shared in corners.values():
        for a in shared:
            borders.setdefault(a, set()).update(shared - {a})
    return ({c: [round(x / w * 10), round(y / w * 10)] for c, (x, y, w) in middle.items() if w},
            {c: sorted(v) for c, v in borders.items()})


def build(folder):
    u, b = un(folder), bank(folder)
    pack = json.loads(PACK.read_text(encoding="utf-8"))
    game = {m["code"] for m in pack["strategy"]["minors"]} | {c["id"] for c in pack["countries"]}
    at, borders = geography(pack["strategy"]["territories"])
    table = {}
    for code in sorted(set(u) - {"MNE", "XKX", "SSD"} | game):
        row = country(code, u, b)
        if row is None:
            sys.exit(f"No people for {code}")
        table[code] = row
    # Sudan was one country.
    if "SSD" in u:
        PARTS["SDN"] = ["SDN", "SSD"]
        table["SDN"] = country("SDN", u, b)
    for code, row in table.items():
        row["at"] = at.get(code) or MISSING_AT.get(code, [0, 0])
        near = set(borders.get(code, [])) | {a for a, b in MISSING_BORDERS if b == code}
        near |= {b for a, b in MISSING_BORDERS if a == code}
        row["borders"] = [x for x in sorted(near) if x in table]
    head = {
        "note": "People at the start of the campaign. Stocks of 1 January 2000, flows of 1999. "
                "ages: ten-thousandths by five-year group, last 80 and over; births: children a year per 10,000 women "
                "by age group from 15 to 49; deaths: a year per 100,000 people of each age group; net: people a year "
                "per 100,000; life: tenths of a year; work: thousandths in farming, industry and services; idle: "
                "thousandths of the labour force; active: thousandths of ages 15 to 64; self: thousandths of workers; "
                "school: thousandths of adults with upper secondary schooling, then secondary and tertiary enrolment; "
                "foreign: thousandths born abroad; remitted: hundredths of a percent of GDP; income: a head, constant "
                "2021 international dollars; at: middle of the settled land in tenths of a degree, longitude first; "
                "borders: neighbours on land; guess: fields without an observation, filled by rule.",
        "sources": [
            {"name": "United Nations, Department of Economic and Social Affairs, Population Division (2024). World "
                     "Population Prospects 2024", "license": "CC BY 3.0 IGO", "files": UN_FILES,
             "fields": ["people", "ages", "births", "deaths", "net", "life"]},
            {"name": "World Bank, World Development Indicators, read 25 December 2026", "license": "CC BY 4.0",
             "series": SERIES},
            {"name": "Natural Earth, through the bundled map", "license": "public domain", "fields": ["at", "borders"]},
        ],
    }
    text = json.dumps(head, ensure_ascii=False, indent=1)[:-2] + ',\n "countries": {\n'
    text += ",\n".join(f'  "{c}": {json.dumps(r, separators=(",", ":"))}' for c, r in table.items())
    return text + "\n }\n}\n"


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--source-dir", type=pathlib.Path, required=True)
    p.add_argument("--check", action="store_true")
    a = p.parse_args()
    a.source_dir.mkdir(parents=True, exist_ok=True)
    text = build(a.source_dir)
    if a.check:
        if OUTPUT.read_text(encoding="utf-8") != text:
            sys.exit(f"{OUTPUT} differs from a fresh build")
        print("Population data match.")
    else:
        OUTPUT.write_text(text, encoding="utf-8", newline="\n")
        print(f"Wrote {OUTPUT} ({len(text)} bytes)")


if __name__ == "__main__":
    main()
