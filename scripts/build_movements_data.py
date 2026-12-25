#!/usr/bin/env python3
"""Write data/movements-2000.json: movements for self-rule on 1 January 2000.

Facts and their sources are in data/movement-facts-2000.json, collected by hand. The figures
in ROWS (support, organisation, remembered wrongs) and the choice of one aim for a whole
movement are authored judgements, not measurements.
"""
import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "data/movements-2000.json"
FACTS = ROOT / "data/movement-facts-2000.json"
AIMS = ["rights", "autonomy", "federation", "independence"]
LANGUAGES = ["restricted", "tolerated", "regional", "official"]
RULE = ["none", "paper", "real"]
POLICIES = ["lawful", "watched", "suppressed"]
# people, country: aim, support, organisation, memory, language, self-rule, policy, homeland
ROWS = {
    ("french_canadian", "CAN"): ("independence", 44, 70, 20, "official", "real", "lawful", ["quebec"]),
    ("inuit", "CAN"): ("autonomy", 40, 40, 25, "official", "real", "lawful", ["nunavut"]),
    ("scottish", "GBR"): ("independence", 30, 60, 10, "tolerated", "real", "lawful", ["scotland"]),
    ("welsh", "GBR"): ("autonomy", 28, 45, 10, "official", "real", "lawful", ["wales"]),
    ("irish", "GBR"): ("independence", 55, 70, 50, "tolerated", "real", "watched", ["northern_ireland"]),
    ("corsican", "FRA"): ("autonomy", 30, 45, 25, "tolerated", "paper", "watched", ["corsica"]),
    ("breton", "FRA"): ("rights", 18, 25, 10, "tolerated", "none", "lawful", ["brittany"]),
    ("alsatian", "FRA"): ("rights", 12, 15, 8, "tolerated", "none", "lawful", ["alsace_lorraine"]),
    ("chechen", "RUS"): ("independence", 70, 60, 85, "tolerated", "none", "suppressed", ["north_caucasus"]),
    ("tatar", "RUS"): ("federation", 38, 50, 20, "official", "real", "lawful", ["tatarstan"]),
    ("crimean_tatar", "UKR"): ("rights", 50, 50, 60, "tolerated", "none", "watched", ["crimea"]),
    ("kurdish", "TUR"): ("autonomy", 45, 55, 70, "restricted", "none", "suppressed",
                         ["diyarbakir", "van", "southeast"]),
    ("kurdish", "IRN"): ("autonomy", 38, 30, 45, "tolerated", "none", "suppressed", ["kurdistan", "west_azerbaijan"]),
    ("azeri", "IRN"): ("rights", 18, 20, 15, "tolerated", "none", "watched", ["east_azerbaijan", "west_azerbaijan"]),
    ("baloch", "IRN"): ("rights", 30, 18, 35, "tolerated", "none", "suppressed", ["sistan"]),
    ("khuzestani_arab", "IRN"): ("rights", 26, 15, 30, "tolerated", "none", "suppressed", ["khuzestan"]),
    ("baloch", "PAK"): ("autonomy", 42, 35, 45, "tolerated", "paper", "watched", ["balochistan"]),
    ("sindhi", "PAK"): ("autonomy", 32, 40, 35, "regional", "paper", "watched", ["sindh"]),
    ("pashtun", "PAK"): ("autonomy", 22, 40, 20, "tolerated", "paper", "lawful", ["frontier", "tribal"]),
    ("kashmiri", "IND"): ("independence", 62, 50, 70, "tolerated", "paper", "suppressed", ["kashmir"]),
    ("punjabi", "IND"): ("autonomy", 20, 35, 40, "official", "real", "lawful", ["punjab"]),
    ("hill_peoples", "IND"): ("independence", 40, 45, 45, "tolerated", "real", "watched", ["northeast"]),
    ("assamese", "IND"): ("independence", 15, 30, 30, "official", "real", "watched", ["northeast"]),
    ("tibetan", "CHN"): ("autonomy", 62, 30, 75, "regional", "paper", "suppressed", ["tibet"]),
    ("uyghur", "CHN"): ("autonomy", 48, 20, 60, "regional", "paper", "suppressed", ["xinjiang"]),
    ("mongol", "CHN"): ("rights", 18, 10, 30, "regional", "paper", "watched", ["inner_mongolia"]),
    ("shan", "MMR"): ("federation", 48, 50, 60, "tolerated", "paper", "suppressed", ["shan"]),
    ("karen", "MMR"): ("federation", 55, 55, 70, "tolerated", "paper", "suppressed", ["kayin"]),
    ("kachin", "MMR"): ("federation", 52, 55, 55, "tolerated", "paper", "watched", ["kachin"]),
    ("rakhine", "MMR"): ("autonomy", 35, 25, 45, "tolerated", "paper", "suppressed", ["rakhine"]),
    ("mon", "MMR"): ("autonomy", 38, 35, 45, "tolerated", "paper", "watched", ["mon"]),
    ("rohingya", "MMR"): ("rights", 50, 15, 80, "restricted", "none", "suppressed", ["rakhine"]),
    ("zulu", "ZAF"): ("autonomy", 18, 40, 20, "official", "real", "lawful", ["kwazulu_natal"]),
    ("swedish", "FIN"): ("autonomy", 15, 40, 0, "official", "real", "lawful", ["aland"]),
    ("german", "ITA"): ("autonomy", 35, 55, 15, "official", "real", "lawful", ["alto_adige"]),
    ("sardinian", "ITA"): ("autonomy", 18, 25, 5, "regional", "real", "lawful", ["sardinia"]),
    ("okinawan", "JPN"): ("rights", 18, 25, 25, "tolerated", "none", "lawful", ["okinawa"]),
}


def build():
    facts = json.loads(FACTS.read_text()) if FACTS.exists() else {}
    known = {p["id"] for p in json.loads((ROOT / "data/peoples-2000.json").read_text())["peoples"]}
    out = []
    for (people, country), r in sorted(ROWS.items(), key=lambda kv: (kv[0][1], kv[0][0])):
        aim, support, organisation, memory, language, rule, policy, home = r
        assert people in known, f"unknown people {people}"
        assert aim in AIMS and language in LANGUAGES and rule in RULE and policy in POLICIES
        assert all(0 <= v <= 100 for v in (support, organisation, memory))
        rows = facts.get(f"{country}.{people}", [])
        assert all(set(f) == {"text", "url"} and f["url"].startswith("http") for f in rows)
        out.append({
            "people": people, "country": country, "aim": aim, "support": support,
            "organisation": organisation, "memory": memory, "language": language,
            "self_rule": rule, "policy": policy,
            "homeland": [f"{country}.{h}" for h in home], "facts": rows,
        })
    body = {
        "id": "movements-2000",
        "as_of": "2000-01-01",
        "judged": "Aim, support, organisation, memory and treatment are authored judgements.",
        "movements": out,
    }
    return json.dumps(body, ensure_ascii=False, indent=1) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail if the file is out of date")
    text = build()
    if parser.parse_args().check:
        if OUT.read_text() != text:
            raise SystemExit("data/movements-2000.json is out of date; run scripts/build_movements_data.py")
        print("Movements OK")
    else:
        OUT.write_text(text)


if __name__ == "__main__":
    main()
