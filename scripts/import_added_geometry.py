"""Compile province references for countries added after the first fifteen powers.

One self-contained file per country, data/playable/<CODE>-divisions-10m.json, with its
own source record. The older reference file and its pinned revision are not touched.
Uses only Python's standard library.

  python3 scripts/import_added_geometry.py --source-dir DIR ITA TUR PAK
  python3 scripts/import_added_geometry.py --validate

DIR holds the unpacked archive ne_10m_admin_1_states_provinces.zip from
https://naciscdn.org/naturalearth/10m/cultural/ . --validate checks the committed files
offline and writes nothing.
"""
import argparse
import hashlib
import json
from pathlib import Path

from import_country_geometry import polygons, records, serialize, shapes

ROOT = Path(__file__).resolve().parents[1]
FOLDER = ROOT / "data/playable"
NAME = "ne_10m_admin_1_states_provinces"
URL = f"https://naciscdn.org/naturalearth/10m/cultural/{NAME}.zip"
DIGESTS = {
    "shp": "c6f5c8b4b1320d9417033762419c6df1eb423989cd880fba78ea0b1e3522cbe4",
    "dbf": "445a8a9bea889634faf0af18081830df0b05b8471fc6af8dc42aecdd7a71bba1",
}
# Crimea and Sevastopol are Ukrainian territory. The source files them under the state that
# has occupied them since 2014; its own ISO column still says UA.
CRIMEA = {"RUS-283", "RUS-5482"}


# Autonomous parts that the source files under a code of their own.
PARTS = {"ALD": "FIN"}


def owner(row):
    code = text(row["adm0_a3"])
    return "UKR" if text(row["adm1_code"]) in CRIMEA else PARTS.get(code, code)


def text(value):
    return str(value).replace("\0", "").strip()


def check(code, compiled):
    rows = compiled["subdivisions"]
    ids = [row["id"] for row in rows]
    if not rows or ids != sorted(set(ids)):
        raise ValueError(f"{code}: divisions must be unique and in order")
    for row in rows:
        if row["country"] != code or not row["name"] or not row["polygons"]:
            raise ValueError(f"{code}: incomplete division {row['id']}")
        for polygon in row["polygons"]:
            for ring in polygon:
                if len(ring) < 4 or ring[0] != ring[-1]:
                    raise ValueError(f"{code}: open ring in {row['id']}")
                if any(not (-180 <= x <= 180 and -90 <= y <= 90) for x, y in ring):
                    raise ValueError(f"{code}: coordinate outside WGS84 in {row['id']}")
    if CRIMEA & set(ids) != (CRIMEA if code == "UKR" else set()):
        raise ValueError(f"{code}: Crimea and Sevastopol belong to Ukraine and to nobody else")
    for part, whole in PARTS.items():
        if any(i.startswith(part) for i in ids) != (code == whole):
            raise ValueError(f"{code}: the divisions of {part} belong to {whole} and to nobody else")
    source = compiled["source"]
    body = hashlib.sha256(serialize(rows).encode("utf-8")).hexdigest()
    if source["source_sha256"] != DIGESTS or source["compiled_sha256"] != body:
        raise ValueError(f"{code}: bytes or provenance differ from the pinned source")
    return len(rows)


def build(code, attributes, geometry):
    rows = []
    for index, (row, rings) in enumerate(zip(attributes, geometry), 1):
        if owner(row) == code:
            rows.append(dict(id=text(row["adm1_code"]), country=code, name=text(row["name"]),
                             alternate_name=text(row["name_alt"]), kind=text(row["type_en"]),
                             source_row=index, polygons=polygons(rings)))
    rows.sort(key=lambda row: row["id"])
    note = " Crimea and Sevastopol are assigned to Ukraine." if code == "UKR" else ""
    note += "".join(f" The divisions filed under {part} are included." for part, whole in PARTS.items() if whole == code)
    source = dict(
        source="Natural Earth admin-1 states/provinces 1:10m, v5.1.1", url=URL,
        retrieved_at="2026-12-23", source_sha256=DIGESTS, license="Public domain",
        license_url="https://www.naturalearthdata.com/about/terms-of-use/",
        transformation="Select one ADM0_A3; keep ADM1_CODE identities, names, polygon parts and holes; round WGS84 longitude/latitude to 0.001 degrees." + note,
        limitations="A newer release than the file with the first fifteen powers, so shared borders can differ slightly. Divisions are those of the release, not of 1 January 2000; only their outlines are used, merged into the provinces of the game.",
        compiled_sha256=hashlib.sha256(serialize(rows).encode("utf-8")).hexdigest())
    return dict(source=source, subdivisions=rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-dir", type=Path)
    parser.add_argument("--validate", action="store_true")
    parser.add_argument("codes", nargs="*")
    args = parser.parse_args()
    if args.validate:
        for path in sorted(FOLDER.glob("*-divisions-10m.json")):
            code = path.name[:3]
            count = check(code, json.loads(path.read_text(encoding="utf-8")))
            print(f"{code}: {count} divisions, checksum and rings OK")
        return
    if not args.source_dir or not args.codes:
        parser.error("name the source directory and at least one country code")
    raw = {}
    for ext, digest in DIGESTS.items():
        raw[ext] = (args.source_dir / f"{NAME}.{ext}").read_bytes()
        if hashlib.sha256(raw[ext]).hexdigest() != digest:
            raise ValueError(f"{ext}: input differs from the pinned source")
    attributes, geometry = records(raw["dbf"], encoding="utf-8"), shapes(raw["shp"])
    FOLDER.mkdir(exist_ok=True)
    for code in args.codes:
        compiled = build(code, attributes, geometry)
        count = check(code, compiled)
        path = FOLDER / f"{code}-divisions-10m.json"
        path.write_text(serialize(compiled), encoding="utf-8", newline="\n")
        print(f"Built {path.relative_to(ROOT)} with {count} divisions")


if __name__ == "__main__":
    main()
