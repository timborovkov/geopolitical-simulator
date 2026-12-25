#!/usr/bin/env python3
"""Join the political tables and World Bank series into data/world-2000.json.

  python3 scripts/build_world_table.py --source-dir DIR

DIR holds politics/*.json (one object per ISO 3166 code) and one JSON file per World
Bank indicator as the API returns it. Every value keeps its quality:

  published_observation  read from the source, with its year (2000, else the nearest of
                         1998 to 2001)
  estimated              median of the countries of the same part of the world and the
                         same income group, or of the income group alone when fewer than
                         three neighbours report

People, their ages and where they live are not repeated here: they stand in
data/population-2000.json, which this script reads for sums by head.

Nothing is filled in silently: `missing` lists every estimate. Uses only the standard
library.
"""
import argparse
import json
import statistics
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
YEARS = ["2000", "1999", "2001", "1998"]
# Name in the table: indicator, factor to a whole number, lowest and highest estimate.
SERIES = {
    "gdp": ("NY.GDP.MKTP.CD", 1e-6),
    "inflation_bps": ("FP.CPI.TOTL.ZG", 100),
    "debt_pct": ("GC.DOD.TOTL.GD.ZS", 1),
    "tax_permille": ("GC.TAX.TOTL.GD.ZS", 10),
    "soldiers": ("MS.MIL.TOTL.P1", 1),
    "military_permille": ("MS.MIL.XPND.GD.ZS", 10),
    "exports_permille": ("NE.EXP.GNFS.ZS", 10),
    "imports_permille": ("NE.IMP.GNFS.ZS", 10),
    "farming_permille": ("NV.AGR.TOTL.ZS", 10),
    "industry_permille": ("NV.IND.TOTL.ZS", 10),
    "factories_permille": ("NV.IND.MANF.ZS", 10),
    "services_permille": ("NV.SRV.TOTL.ZS", 10),
    "resource_rents_permille": ("NY.GDP.TOTL.RT.ZS", 10),
    "unemployed_permille": ("SL.UEM.TOTL.ZS", 10),
    "reserves_bps": ("FI.RES.TOTL.CD", None),
}
# Electricity by source, in the order of the game: coal, oil, gas, nuclear, hydro, other
# renewables; percent of all that is generated.
POWER = ["COAL", "PETR", "NGAS", "NUCL", "HYRO", "RNWX"]
# Taiwan is not in the World Bank files; its table names its own source.
POLITICS = ["EUROPE", "AFRICA1", "AFRICA2", "AMERICAS_ASIA"]
KEEP = [
    "capital", "capital_at", "regime", "regime_note", "head_of_state", "monarchy",
    "executive", "office", "power_holder", "currency", "houses", "ballot",
    "last_election", "next_election", "term_years", "turnout", "president_next",
    "languages", "tension", "tension_note", "incoming", "unsure",
]
PARTY = ["name", "leader", "ideology", "economic", "social", "seats", "governing"]


# Where the head of state ruled although the constitution names a prime minister.
RULED_BY_HEAD = "TGO TCD TUN MRT SYR YEM RWA DZA SEN GNB LAO KGZ".split()
# Judgements changed after the tables were read together.
TENSION = {"COL": 2}
# The World Bank counts these apart, but in 2000 they were one state. Output is added
# up where a figure exists (none for Kosovo; Sudan's output includes the south).
PARTS = {"gdp": {"SRB": ["MNE"]}}
TITLES = {
    "AFG": "Leader of the Islamic Emirate", "ARE": "President", "BHR": "Emir", "BRN": "Sultan",
    "BTN": "King", "COM": "Head of State", "JOR": "King", "KWT": "Emir", "LBY": "Leader of the Revolution",
    "MAR": "King", "OMN": "Sultan", "QAT": "Emir", "SRB": "Federal President", "SWZ": "King", "TON": "King",
}


def leader(code, p):
    """Who really led the government, and the title of the office."""
    if not p["executive"] and not p["head_of_state"]:
        return "Collective leadership", "No central government"
    head = p["regime"] in ("absolute_monarchy", "personalist", "military", "theocracy", "presidential")
    head = head or code in RULED_BY_HEAD or p.get("power_holder") == "head_of_state"
    if p.get("power_holder") == "executive" or not p["head_of_state"] or p["executive"] == p["head_of_state"]:
        head = False
    name, title = (p["head_of_state"], TITLES.get(code, "President")) if head else (p["executive"], p["office"])
    return name.split(" (")[0], title.split(" (")[0]


def income_group(gdp, people):
    """World Bank limits for the calendar year 2000, applied to output a head."""
    head = gdp * 1e6 / people
    return "low" if head <= 755 else "lower_middle" if head <= 2995 else "upper_middle" if head <= 9265 else "high"


def thousandths(parts):
    """Whole thousandths in proportion; the largest part takes the rounding."""
    total = sum(parts)
    out = [round(v * 1000 / total) for v in parts]
    out[out.index(max(out))] += 1000 - sum(out)
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-dir", type=Path, required=True)
    folder = parser.parse_args().source_dir
    politics = {}
    for name in POLITICS:
        politics.update(json.loads((folder / f"politics/{name}.json").read_text()))
    pack = json.loads((ROOT / "data/initial-2000-grand-strategy.json").read_text())
    states = {m["code"]: m for m in pack["strategy"]["minors"]}
    lands = json.loads((ROOT / "data/population-2000.json").read_text())["countries"]
    people = {code: lands[code]["people"] for code in states}
    raw = {}
    for key, (series, _) in SERIES.items():
        raw[key] = table = {}
        for row in json.loads((folder / f"{series}.json").read_text())[1]:
            if row["value"] is not None:
                table.setdefault(row["countryiso3code"], {})[row["date"]] = row["value"]

    for key, wholes in PARTS.items():
        for code, parts in wholes.items():
            rows = raw[key][code]
            raw[key][code] = {
                y: v + sum(raw[key][p][y] for p in parts)
                for y, v in rows.items() if all(y in raw[key].get(p, {}) for p in parts)
            }

    def observed(key, code):
        rows = raw[key].get(code, {})
        return next(((rows[y], y) for y in YEARS if y in rows), None)

    # Peers are all states of the region, also those with entries written by hand.
    values, published = {}, {}
    for code in states:
        own = values[code] = {}
        for key, (_, factor) in SERIES.items():
            found = observed(key, code)
            if factor is None:
                gdp = found and raw["gdp"].get(code, {}).get(found[1])
                if found and gdp:
                    own[key] = [round(found[0] / gdp * 1e4), "published_observation", int(found[1])]
            elif found:
                own[key] = [round(found[0] * factor), "published_observation", int(found[1])]
                if key == "gdp":
                    published[code] = repr(found[0])
    current = {}
    for source in POWER:
        for row in json.loads((folder / f"EG.ELC.{source}.ZS.json").read_text())[1]:
            if row["value"] is not None:
                current.setdefault(row["countryiso3code"], {}).setdefault(row["date"], {})[source] = max(0, row["value"])
    power = {}
    for code in states:
        for year in YEARS:
            parts = current.get(code, {}).get(year, {})
            if len(parts) == len(POWER) and sum(parts.values()) > 90:
                power[code] = [thousandths([parts[s] for s in POWER]), "published_observation", int(year)]
                break
    # Not in the World Bank's files; a rounded estimate for an island with six reactors.
    power["TWN"] = [[480, 170, 100, 200, 50, 0], "estimated", 2000]
    own, row = values["TWN"], politics["TWN"]
    own["gdp"] = [row["gdp_musd"], "published_observation", 2000]
    # Active ground troops; the reserve is left out.
    # M. O'Hanlon, Can China Conquer Taiwan?, Brookings, July 2000.
    own["soldiers"] = [240000, "published_observation", 2000]
    published["TWN"] = str(row["gdp_musd"] * 10**6)
    group = {c: income_group(v["gdp"][0], people[c]) for c, v in values.items()}

    rows, missing = [], []
    for code in sorted(politics):
        state, p, stats = states[code], politics[code], dict(values[code])
        for key in SERIES:
            if key in stats:
                continue
            peers = [
                v[key][0] for c, v in values.items()
                if key in v and group[c] == group[code] and states[c]["region"] == state["region"]
            ]
            rule = "region and income group"
            if len(peers) < 3:
                peers = [v[key][0] for c, v in values.items() if key in v and group[c] == group[code]]
                rule = "income group"
            if key == "soldiers":
                # A head count is estimated through the share of the population.
                shares = [v[key][0] / people[c] for c, v in values.items()
                          if key in v and group[c] == group[code]]
                peers = [statistics.median(shares) * people[code]]
            stats[key] = [round(statistics.median(peers)), "estimated", 2000]
            missing.append([code, key, rule])
        if code not in power:
            # Nobody builds a reactor by estimate.
            peers = [v[0] for c, v in power.items() if group[c] == group[code] and states[c]["region"] == state["region"]
                     and v[1] != "estimated"]
            if len(peers) < 3:
                peers = [v[0] for c, v in power.items() if group[c] == group[code] and v[1] != "estimated"]
            mean = [0 if s == "NUCL" else statistics.mean(p[i] for p in peers) for i, s in enumerate(POWER)]
            power[code] = [thousandths(mean), "estimated", 2000]
            missing.append([code, "power", "mean of region and income group"])
        elif power[code][1] == "estimated":
            missing.append([code, "power", "set by hand"])
        entry = {"code": code, "name": state["name"], "region": state["region"], "income": group[code]}
        entry |= {k: p[k] for k in KEEP if p.get(k) not in (None, [], "")}
        entry["leader"], entry["leader_office"] = leader(code, p)
        if "turnout" in entry:
            entry["turnout"] = round(entry["turnout"])
        # A house without a published size cannot be seated; the note keeps its name.
        for h in entry.get("houses", []):
            if h["seats"] is None:
                missing.append([code, f"seats of the {h['name']}", "left out"])
        if "houses" in entry:
            entry["houses"] = [h for h in entry["houses"] if h["seats"]]
        entry["tension"] = TENSION.get(code, entry["tension"])
        entry["parties"] = [{k: q[k] for k in PARTY if q.get(k) is not None} for q in p["parties"]]
        faith = p["religion"]
        if isinstance(faith, list):
            faith = {f["name"]: f["percent"] for f in faith}
        entry["religion"] = {k: round(v or 0) for k, v in faith.items()}
        entry["next_election"] = str(p["next_election"] or "")
        entry["last_election"] = str(p["last_election"] or "")
        entry["president_next"] = str(p["president_next"] or "")
        entry["gdp_published"] = published[code]
        entry["stats"] = stats
        entry["power"] = power[code]
        entry["political_sources"] = p["sources"]
        rows.append(entry)
    out = {
        "note": "Countries of 1 January 2000 that are built from data. Politics were read page by page in December 2026; `economic`, `social`, `tension` and ideologies are judgements. Each figure is [value, quality, year].",
        "sources": {
            "politics": "the pages in each country's political_sources",
            "stats": "World Bank, World Development Indicators through api.worldbank.org, read 24 December 2026",
            "TWN": politics["TWN"]["population_gdp_source"]
            + "; active ground troops: M. O'Hanlon, Can China Conquer Taiwan?, July 2000, https://www.brookings.edu/wp-content/uploads/2016/06/2000fall_IS.pdf",
            "people": "data/population-2000.json",
        },
        "series": {k: s for k, (s, _) in SERIES.items()} | {"power": "EG.ELC.*.ZS: coal, oil, gas, nuclear, hydro, other renewables in thousandths"},
        "countries": rows,
        "missing": missing,
    }
    head = {k: v for k, v in out.items() if k not in ("countries", "missing")}
    line = lambda v: json.dumps(v, ensure_ascii=False, separators=(",", ":"))
    text = line(head)[:-1] + ',"countries":[\n' + ",\n".join(map(line, rows))
    text += '\n],"missing":[\n' + ",\n".join(map(line, missing)) + "\n]}\n"
    (ROOT / "data/world-2000.json").write_text(text, encoding="utf-8", newline="\n")
    print(f"{len(rows)} countries, {len(missing)} estimated figures, {len(text) // 1000} kB")


if __name__ == "__main__":
    main()
