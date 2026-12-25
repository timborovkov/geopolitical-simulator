#!/usr/bin/env python3
"""Build data/constitutions-2000.json: opening articles, political culture and state capacity.

Measured series come from Our World in Data grapher CSV files, read from --source DIR (one
file per slug below). Only years up to 1999 are used. Articles and estimates are written
by hand in this script. Usage:

    python3 scripts/build_constitution_data.py --fetch DIR     # download the series
    python3 scripts/build_constitution_data.py --source DIR    # write the data file
    python3 scripts/build_constitution_data.py --source DIR --check
"""
import argparse
import csv
import hashlib
import json
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / "data" / "constitutions-2000.json"
LAST_YEAR = 1999
HALF_LIFE = 20
FIRST_YEAR = 1920
SERIES = {
    "elections": "electoral-democracy-index",
    "speech": "freedom-of-expression-index",
    "private": "private-civil-liberties-index",
    "law": "rule-of-law-index",
    "courts": "judicial-constraints-on-the-executive-index",
    "corruption": "political-corruption-index",
    "capacity": "state-capacity-index",
    "religion": "how-important-religion-is-in-your-life",
}
# Whose record counts for the years before a state existed.
BEFORE = {code: "RUS" for code in "UKR BLR MDA EST LVA LTU GEO ARM AZE KAZ KGZ TJK TKM UZB".split()}
BEFORE |= {code: "SRB" for code in "HRV SVN BIH MKD MNE".split()}
BEFORE |= {"SVK": "CZE", "ERI": "ETH", "BGD": "PAK", "NAM": "ZAF"}

ARTICLES = (
    "form answers head_choice head_powers term_length term_limit houses review regions religion speech assembly "
    "belief equality property trial privacy death_penalty emergency citizenship secession amendment"
).split()
RIGHTS = {"P": "protected", "L": "limited", "D": "denied"}


def rights(text):
    """Seven letters: speech, assembly, belief, equality, property, trial, privacy."""
    names = ["speech", "assembly", "belief", "equality", "property", "trial", "privacy"]
    return [f"{name}_{RIGHTS[letter]}" for name, letter in zip(names, text, strict=True)]


def row(top, seven, rest, entrenched="", source="", note=""):
    values = top.split() + rights(seven) + rest.split()
    return {
        "provisions": dict(zip(ARTICLES, values, strict=True)),
        "entrenched": entrenched.split(),
        "source": source,
        "note": note,
    }


C = "https://www.constituteproject.org/constitution/"
COUNTRIES = {
    "GBR": row("constitutional_crown to_parliament hereditary ceremonial term_five no_limit weak_upper partial_review devolved_state established_church",
               "PPPPPPL", "death_abolished executive_short citizen_by_both secession_silent simple_majority", "",
               "https://www.legislation.gov.uk/ukpga/1998/46/contents",
               "No single document. Scotland Act 1998, Government of Wales Act 1998, Parliament Acts 1911 and 1949, British Nationality Act 1981. Courts could set aside laws only where European Community law applied."),
    "USA": row("republic to_president popular_vote governing term_four two_terms equal_houses full_review federal_state secular",
               "PPPPPPP", "death_retained executive_short citizen_by_birth secession_barred two_thirds_regions", "",
               C + "United_States_of_America_1992", "The president is elected through state electors. Amendments need three quarters of the states."),
    "FRA": row("republic to_both popular_vote governing term_seven no_limit weak_upper partial_review unitary_state secular",
               "PPPPPPP", "death_abolished executive_short citizen_by_both secession_barred three_fifths", "form",
               C + "France_2008", "Text of 1958 as it stood on 1 January 2000, with a presidential term of seven years. Laws were reviewed only before promulgation."),
    "DEU": row("republic to_parliament chosen_by_assembly ceremonial term_four no_limit weak_upper full_review federal_state secular",
               "PPPPPPP", "death_abolished parliament_consents citizen_by_both secession_barred two_thirds_regions", "form regions",
               C + "German_Federal_Republic_2014", "Article 79(3) protects the federal order and the principles of Articles 1 and 20. The new nationality act took effect on 1 January 2000."),
    "RUS": row("republic to_both popular_vote governing term_four two_in_row weak_upper partial_review federal_state secular",
               "LLLPLLL", "death_retained executive_short citizen_by_descent secession_barred two_thirds_regions",
               "form speech assembly belief equality property trial privacy amendment",
               C + "Russia_2014", "Chapters 1, 2 and 9 need a constitutional assembly. A court ruling of February 1999 suspended death sentences without abolishing them."),
    "CHN": row("party_state to_party chosen_by_party governing term_five two_in_row one_house no_review devolved_state religion_controlled",
               "DDLPLDD", "death_retained executive_free citizen_by_descent secession_barred two_thirds", "",
               C + "China_2004", "The text of 1982 names freedoms that no court enforced. The two-term limit applied to the presidency."),
    "IND": row("republic to_parliament chosen_by_assembly ceremonial term_five no_limit weak_upper full_review federal_state secular",
               "PPPPLPL", "death_retained parliament_consents citizen_by_both secession_barred two_thirds_regions", "form review",
               C + "India_2016", "The Supreme Court protects a basic structure (Kesavananda Bharati, 1973). Property stopped being a fundamental right in 1978."),
    "JPN": row("constitutional_crown to_parliament hereditary ceremonial term_four no_limit weak_upper full_review unitary_state secular",
               "PPPPPPP", "death_retained parliament_consents citizen_by_descent secession_silent two_thirds_referendum", "",
               C + "Japan_1946"),
    "BRA": row("republic to_president popular_vote governing term_four two_in_row equal_houses full_review federal_state secular",
               "PPPPPPP", "death_wartime parliament_consents citizen_by_birth secession_barred three_fifths",
               "regions speech assembly belief equality property trial privacy",
               C + "Brazil_2017", "Article 60(4) protects the federation, the vote, the separation of powers and individual rights."),
    "ZAF": row("republic to_parliament chosen_by_assembly governing term_five two_terms weak_upper full_review devolved_state secular",
               "PPPPPPP", "death_abolished parliament_consents citizen_by_both secession_silent two_thirds_regions", "",
               C + "South_Africa_2012"),
    "SAU": row("ruling_crown to_crown hereditary unbound term_four no_limit no_house no_review unitary_state religious_law",
               "DDDDLDD", "death_retained executive_free citizen_by_descent secession_barred by_decree", "",
               C + "Saudi_Arabia_2005", "Basic Law of Governance of 1992. The Consultative Council advises and passes no laws."),
    "IRN": row("religious_state to_clergy chosen_by_clergy governing term_four no_limit one_house no_review unitary_state religious_law",
               "LLLDLDD", "death_retained parliament_consents citizen_by_descent secession_barred two_thirds_referendum", "form religion",
               C + "Iran_1989", "The Guardian Council reviews laws for conformity with Islam, which is not review by courts."),
    "CUB": row("party_state to_party chosen_by_party governing term_five no_limit one_house no_review unitary_state secular",
               "DDLPDDD", "death_retained executive_free citizen_by_birth secession_barred two_thirds", "",
               C + "Cuba_2002", "Text of 1976 as amended in 1992."),
    "PRK": row("party_state to_party chosen_by_party unbound term_five no_limit one_house no_review unitary_state religion_controlled",
               "DDDLDDD", "death_retained executive_free citizen_by_descent secession_barred two_thirds", "",
               C + "Peoples_Republic_of_Korea_1998"),
    "MMR": row("army_state to_army self_appointed unbound term_open no_limit no_house no_review unitary_state secular",
               "DDLLLDD", "death_retained executive_free citizen_by_descent secession_barred by_decree", "",
               C + "Myanmar_2008", "The constitution of 1974 was suspended in 1988. The assembly elected in 1990 never met."),
    "ITA": row("republic to_parliament chosen_by_assembly arbiter term_five no_limit equal_houses full_review devolved_state secular",
               "PPPPPPP", "death_abolished parliament_consents citizen_by_descent secession_barred two_thirds", "form",
               C + "Italy_2020", "Article 138 also allows an absolute majority followed by a possible referendum."),
    "TUR": row("republic to_parliament chosen_by_assembly arbiter term_five no_limit one_house full_review unitary_state secular",
               "LLLPPLL", "death_retained executive_short citizen_by_descent secession_barred three_fifths", "form regions religion",
               C + "Turkey_2017", "Text of 1982 as it stood in 1999. No execution had taken place since 1984."),
    "PAK": row("army_state to_army self_appointed unbound term_open no_limit no_house no_review devolved_state religious_law",
               "LLLLPLL", "death_retained executive_free citizen_by_both secession_barred by_decree", "",
               C + "Pakistan_2018", "The federal constitution of 1973 was held in abeyance and the assemblies suspended in October 1999. Courts could not rule against the chief executive, and governors were appointed."),
    "POL": row("republic to_both popular_vote arbiter term_five two_terms weak_upper full_review unitary_state secular",
               "PPPPPPP", "death_abolished parliament_consents citizen_by_descent secession_barred two_thirds", "",
               C + "Poland_2009"),
    "UKR": row("republic to_both popular_vote governing term_five two_in_row one_house partial_review devolved_state secular",
               "LLPPLLL", "death_abolished parliament_consents citizen_by_descent secession_barred two_thirds", "",
               C + "Ukraine_2019", "The Constitutional Court ruled the death penalty unconstitutional at the end of December 1999. Rights are entered as they were applied: registration of unions and state ownership of farmland limited them."),
    "FIN": row("republic to_both popular_vote governing term_six two_in_row one_house no_review devolved_state established_church",
               "PPPPPPP", "death_abolished parliament_consents citizen_by_descent secession_silent two_thirds", "",
               C + "Finland_2011", "Instrument of Government of 1919. A new constitution was due in March 2000 and is not assumed here."),
    "KOR": row("republic to_president popular_vote governing term_five one_term one_house full_review unitary_state secular",
               "LPPPPPL", "death_retained executive_short citizen_by_descent secession_silent two_thirds_referendum", "",
               C + "Republic_of_Korea_1987"),
    "CAN": row("constitutional_crown to_parliament hereditary ceremonial term_five no_limit weak_upper full_review federal_state secular",
               "PPPPLPP", "death_abolished parliament_consents citizen_by_birth secession_by_vote two_thirds_regions", "",
               C + "Canada_2011", "The Supreme Court held in 1998 that a clear vote to leave would oblige governments to negotiate. The Charter does not name property."),
    "EGY": row("republic to_leader chosen_by_assembly governing term_five no_limit weak_upper partial_review unitary_state religious_law",
               "LLLLLLL", "death_retained executive_free citizen_by_descent secession_barred two_thirds_referendum", "",
               C + "Egypt_2014", "Text of 1971 as amended in 1980. The term is that of the People's Assembly; the president served six years. A state of emergency had been in force since 1981."),
}
# Estimates of this project from 0 to 1000: attachment to a crown, wish of regions for
# self-government, and a correction to the readiness to follow a strong hand.
ESTIMATES = {
    "GBR": (750, 500, 0), "USA": (40, 750, 0), "FRA": (80, 250, 40), "DEU": (80, 700, -40),
    "RUS": (220, 500, 60), "CHN": (60, 250, 0), "IND": (100, 700, 80), "JPN": (750, 300, 20),
    "BRA": (130, 600, 40), "ZAF": (100, 450, 0), "SAU": (850, 250, 0), "IRN": (220, 350, -60),
    "CUB": (30, 100, 0), "PRK": (100, 50, 60), "MMR": (100, 600, -60), "ITA": (120, 550, 20),
    "TUR": (60, 300, 80), "PAK": (100, 600, 20), "POL": (80, 350, -60), "UKR": (50, 450, 20),
    "FIN": (50, 350, 0), "KOR": (80, 350, 0), "CAN": (500, 800, -20), "EGY": (120, 150, 20),
}
# Where no survey wave up to 1998 asked about religion.
FAITH = {"SAU": 880, "IRN": 780, "EGY": 900, "CUB": 250, "PRK": 50, "MMR": 780}


def load(folder, slug):
    path = folder / f"{slug}.csv"
    data = path.read_bytes()
    table = {}
    for line in csv.DictReader(data.decode("utf-8").splitlines()):
        code, year = line["code"], int(line["year"])
        if len(code) != 3 or year > LAST_YEAR:
            continue
        value = next((v for k, v in line.items() if k not in ("entity", "code", "year", "owid_region")), "")
        if value:
            table.setdefault(code, {})[year] = float(value)
    return table, hashlib.sha256(data).hexdigest()


def habit(table, code):
    """What people are used to: each year counts half as much for every twenty years ago."""
    own = table.get(code)
    if not own:
        return None
    past = table.get(BEFORE.get(code, ""), {})
    total = weight = 0.0
    for year in range(FIRST_YEAR, LAST_YEAR + 1):
        value = own.get(year, past.get(year))
        if value is None:
            continue
        share = 0.5 ** ((LAST_YEAR - year) / HALF_LIFE)
        total += value * share
        weight += share
    return total / weight if weight else None


def recent(table, code, years=5):
    values = [v for y, v in table.get(code, {}).items() if y > LAST_YEAR - years]
    return sum(values) / len(values) if values else None


def scaled(value, low=0.0, high=1.0):
    return None if value is None else max(0, min(1000, round((value - low) / (high - low) * 1000)))


def level(value):
    """One of eleven coarse game levels, for sources that do not clearly allow redistribution."""
    return None if value is None else (value + 50) // 100 * 100


def build(folder):
    tables, digests = {}, {}
    for key, slug in SERIES.items():
        tables[key], digests[slug] = load(folder, slug)
    measured = {}
    for code in sorted(tables["elections"]):
        elections = scaled(habit(tables["elections"], code))
        speech, private = habit(tables["speech"], code), habit(tables["private"], code)
        if elections is None or speech is None or private is None:
            continue
        waves = tables["religion"].get(code, {})
        survey = level(scaled(waves[max(waves)], 0, 100)) if waves else None
        entry = {
            "elections": elections,
            "liberty": scaled((speech + private) / 2),
            "faith": survey if survey is not None else FAITH.get(code),
            "faith_measured": survey is not None,
            "reach": level(scaled(recent(tables["capacity"], code), -2.0, 2.5)),
            "courts": scaled(recent(tables["courts"], code)),
            "law": scaled(recent(tables["law"], code)),
            "honesty": scaled(None if (c := recent(tables["corruption"], code)) is None else 1 - c),
        }
        measured[code] = {k: v for k, v in entry.items() if v is not None}
    for code, value in COUNTRIES.items():
        crown, autonomy, authority = ESTIMATES[code]
        value["estimates"] = {"crown": crown, "autonomy": autonomy, "authority_shift": authority}
    return {
        "id": "constitutions-2000-v1",
        "as_of": "2000-01-01",
        "last_year_used": LAST_YEAR,
        "half_life_years": HALF_LIFE,
        "series": [{"slug": s, "sha256": digests[s], "url": f"https://ourworldindata.org/grapher/{s}"} for s in SERIES.values()],
        "countries": COUNTRIES,
        "measured": measured,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fetch", type=Path)
    parser.add_argument("--source", type=Path)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    if args.fetch:
        args.fetch.mkdir(parents=True, exist_ok=True)
        for slug in SERIES.values():
            url = f"https://ourworldindata.org/grapher/{slug}.csv?v=1&csvType=full&useColumnShortNames=true"
            request = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0"})
            with urllib.request.urlopen(request, timeout=60) as answer:
                (args.fetch / f"{slug}.csv").write_bytes(answer.read())
        return 0
    if not args.source:
        parser.error("--source DIR or --fetch DIR is needed")
    data = build(args.source)
    lines = json.dumps(data, ensure_ascii=False, indent=1, sort_keys=False)
    # One line for each measured country keeps the file short.
    head, _, _ = lines.partition('\n "measured": {')
    body = ",\n".join(f'  "{k}": {json.dumps(v)}' for k, v in data["measured"].items())
    text = f'{head}\n "measured": {{\n{body}\n }}\n}}\n'
    assert json.loads(text) == data
    if args.check:
        if TARGET.read_text(encoding="utf-8") != text:
            print("data/constitutions-2000.json is out of date", file=sys.stderr)
            return 1
        return 0
    TARGET.write_text(text, encoding="utf-8")
    print(f"{len(data['measured'])} measured, {len(COUNTRIES)} with articles, {len(text)} bytes")
    return 0


if __name__ == "__main__":
    sys.exit(main())
