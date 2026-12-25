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
RULE = ["none", "paper", "real", "separate"]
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
    ("albanian", "SRB"): ("independence", 88, 70, 90, "regional", "separate", "watched",
                          ["pristina_and_eastern_kosovo", "northern_kosovo", "western_kosovo"]),
    ("montenegrin", "SRB"): ("independence", 38, 65, 15, "official", "real", "watched", ["montenegro"]),
    ("acehnese", "IDN"): ("independence", 60, 55, 75, "regional", "paper", "suppressed", ["aceh"]),
    ("papuan", "IDN"): ("independence", 55, 35, 60, "tolerated", "none", "suppressed", ["papua"]),
    ("sri_lankan_tamil", "LKA"): ("independence", 55, 80, 85, "official", "paper", "suppressed",
                                  ["jaffna_and_the_north", "the_east"]),
    ("basque", "ESP"): ("independence", 35, 70, 40, "official", "real", "watched",
                        ["the_basque_country_and_navarre"]),
    ("catalan", "ESP"): ("autonomy", 35, 60, 15, "official", "real", "lawful", ["catalonia"]),
    ("galician", "ESP"): ("autonomy", 22, 40, 10, "official", "real", "lawful", ["galicia"]),
    ("fleming", "BEL"): ("independence", 16, 45, 8, "official", "real", "lawful",
                         ["antwerp_and_limburg", "flanders_and_brabant"]),
    ("kurdish", "IRQ"): ("federation", 65, 75, 90, "regional", "separate", "watched",
                         ["kurdistan", "mosul_and_kirkuk"]),
    ("dinka", "SDN"): ("independence", 60, 65, 85, "tolerated", "paper", "suppressed",
                       ["bahr_al_ghazal", "equatoria", "the_upper_nile"]),
    ("sahrawi", "MAR"): ("independence", 70, 60, 70, "tolerated", "none", "suppressed",
                         ["the_southern_provinces"]),
    ("russian", "MDA"): ("independence", 62, 75, 40, "official", "separate", "watched", ["transnistria"]),
    ("abkhaz", "GEO"): ("independence", 90, 80, 85, "official", "separate", "watched", ["abkhazia"]),
    ("ossetian", "GEO"): ("independence", 80, 65, 75, "official", "separate", "watched",
                          ["shida_kartli_and_south_ossetia"]),
    ("armenian", "AZE"): ("independence", 90, 85, 85, "official", "separate", "watched", ["karabakh"]),
    ("somali", "SOM"): ("independence", 75, 70, 75, "official", "separate", "watched", ["somaliland"]),
    ("turkish_cypriot", "CYP"): ("federation", 70, 75, 70, "official", "separate", "watched", ["the_north"]),
    ("moro", "PHL"): ("independence", 45, 65, 65, "regional", "real", "watched", ["muslim_mindanao_and_sulu"]),
    ("kongo", "AGO"): ("independence", 55, 35, 60, "tolerated", "none", "suppressed", ["cabinda"]),
    ("jola", "SEN"): ("independence", 40, 45, 50, "tolerated", "none", "watched", ["casamance"]),
    ("bougainvillean", "PNG"): ("independence", 65, 60, 80, "tolerated", "none", "lawful", ["bougainville"]),
    ("swahili", "TZA"): ("autonomy", 45, 55, 35, "official", "real", "lawful", ["zanzibar"]),
    ("serb", "BIH"): ("independence", 40, 65, 60, "official", "real", "watched",
                      ["banja_luka_and_the_krajina", "eastern_republika_srpska"]),
    ("hungarian", "SRB"): ("autonomy", 32, 45, 25, "regional", "paper", "lawful", ["vojvodina"]),
    ("albanian", "MKD"): ("rights", 45, 50, 35, "tolerated", "none", "watched",
                          ["tetovo_and_the_polog", "kumanovo_and_the_north_east"]),
    ("croat", "BIH"): ("autonomy", 38, 55, 35, "official", "paper", "lawful", ["herzegovina_and_the_west"]),
    ("hungarian", "ROU"): ("autonomy", 35, 55, 25, "tolerated", "none", "lawful", ["the_szekely_land"]),
    ("hungarian", "SVK"): ("rights", 28, 50, 20, "tolerated", "none", "lawful", ["nitra_and_the_southern_plain"]),
    ("gagauz", "MDA"): ("autonomy", 30, 50, 15, "official", "real", "lawful", ["gagauzia"]),
    ("armenian", "GEO"): ("autonomy", 28, 12, 20, "tolerated", "none", "watched", ["javakheti"]),
    ("inuit", "DNK"): ("autonomy", 38, 45, 20, "official", "real", "lawful", ["greenland"]),
    ("kabyle", "DZA"): ("rights", 48, 50, 50, "tolerated", "none", "watched", ["kabylia"]),
    ("amazigh", "MAR"): ("rights", 20, 22, 25, "tolerated", "none", "watched",
                         ["marrakesh_and_the_souss", "the_rif_and_the_east"]),
    ("tuareg", "MLI"): ("autonomy", 38, 35, 50, "tolerated", "paper", "lawful", ["the_sahara_north"]),
    ("tuareg", "NER"): ("autonomy", 32, 30, 45, "tolerated", "none", "lawful", ["agadez_and_the_desert"]),
    ("lozi", "NAM"): ("independence", 28, 20, 35, "tolerated", "none", "suppressed", ["kavango_and_the_caprivi"]),
    ("lozi", "ZMB"): ("autonomy", 30, 25, 25, "regional", "none", "watched", ["barotseland"]),
    ("baganda", "UGA"): ("federation", 40, 45, 35, "tolerated", "none", "lawful", ["kampala_and_buganda"]),
    ("oromo", "ETH"): ("independence", 28, 35, 50, "regional", "paper", "suppressed", ["oromia"]),
    ("somali", "ETH"): ("independence", 42, 40, 60, "regional", "paper", "suppressed", ["the_ogaden"]),
    ("ijaw", "NGA"): ("autonomy", 48, 45, 60, "tolerated", "none", "suppressed", ["the_niger_delta"]),
    ("igbo", "NGA"): ("independence", 15, 15, 55, "tolerated", "none", "watched", ["the_igbo_east"]),
    ("hill_peoples", "BGD"): ("autonomy", 50, 45, 60, "tolerated", "paper", "watched", ["chittagong"]),
    ("malay", "THA"): ("independence", 18, 15, 45, "tolerated", "none", "suppressed", ["pattani_and_the_deep_south"]),
    ("maya", "MEX"): ("autonomy", 38, 50, 55, "tolerated", "none", "watched", ["chiapas"]),
    ("pamiri", "TJK"): ("autonomy", 38, 25, 45, "tolerated", "paper", "watched", ["the_pamirs"]),
    ("lenca", "NIC"): ("autonomy", 35, 35, 35, "regional", "paper", "lawful", ["the_caribbean_coast"]),
    ("kurdish", "SYR"): ("rights", 42, 25, 60, "restricted", "none", "suppressed", ["the_euphrates_and_the_jazira"]),
    ("comorian", "COM"): ("independence", 55, 50, 40, "official", "separate", "watched", ["anjouan"]),
    ("nuba", "SDN"): ("autonomy", 50, 40, 80, "restricted", "none", "suppressed", ["kordofan_and_the_nuba_mountains"]),
    ("afro_caribbean", "TTO"): ("autonomy", 28, 35, 10, "official", "real", "lawful", ["tobago"]),
}
# Movements of a region or of several peoples: name of the group, further peoples, and
# whether the movement claims its homeland alone.
GROUPS = {
    ("albanian", "SRB"): ("Kosovo Albanians", [], True),
    ("catalan", "ESP"): (None, [], True),
    ("dinka", "SDN"): ("Southern Sudanese", ["nuer", "equatorian", "acholi"], True),
    ("russian", "MDA"): ("Transnistrians", ["ukrainian"], True),
    ("armenian", "AZE"): ("Karabakh Armenians", [], True),
    ("somali", "SOM"): ("Somalilanders", [], True),
    ("kongo", "AGO"): ("Cabindans", [], True),
    ("swahili", "TZA"): ("Zanzibaris", [], True),
    ("serb", "BIH"): ("Bosnian Serbs", [], True),
    ("croat", "BIH"): ("Bosnian Croats", [], True),
    ("maya", "MEX"): ("Maya of Chiapas", [], True),
    ("lenca", "NIC"): ("Peoples of the Caribbean Coast", ["afro_latin_american"], True),
    ("comorian", "COM"): ("Anjouanese", [], True),
    ("hill_peoples", "BGD"): ("Peoples of the Chittagong Hills", [], True),
    ("afro_caribbean", "TTO"): ("Tobagonians", [], True),
}

# Struggles that were being fought on 1 January 2000: year the fighting began, province with most of the fighting,
# judged strength from 0 to 100, percent of provinces in the hands of the fighters, whether
# the army was engaged. That they were being fought is in the facts of each movement.
WARS = {
    ("chechen", "RUS"): (1999, "north_caucasus", 50, {"north_caucasus": 20}, True),
    ("sri_lankan_tamil", "LKA"): (1983, "jaffna_and_the_north", 58, {"jaffna_and_the_north": 60, "the_east": 30}, True),
    ("dinka", "SDN"): (1983, "equatoria", 60, {"equatoria": 60, "bahr_al_ghazal": 55, "the_upper_nile": 40}, True),
    ("nuba", "SDN"): (1985, "kordofan_and_the_nuba_mountains", 32, {"kordofan_and_the_nuba_mountains": 15}, True),
    ("karen", "MMR"): (1949, "kayin", 32, {"kayin": 25}, True),
    ("shan", "MMR"): (1996, "shan", 30, {"shan": 10}, True),
    ("kashmiri", "IND"): (1989, "kashmir", 26, {}, True),
    ("acehnese", "IDN"): (1976, "aceh", 26, {}, True),
    ("oromo", "ETH"): (1992, "oromia", 20, {}, True),
    ("somali", "ETH"): (1994, "the_ogaden", 22, {}, True),
}


def build():
    facts = json.loads(FACTS.read_text()) if FACTS.exists() else {}
    known = {p["id"] for p in json.loads((ROOT / "data/peoples-2000.json").read_text())["peoples"]}
    # The first 24 countries have their provinces in the engine's own packs, where a test checks them.
    table = json.loads((ROOT / "data/world-provinces.json").read_text())["provinces"]
    provinces, listed = {p["id"] for p in table}, {p["country"] for p in table}
    out = []
    for (people, country), r in sorted(ROWS.items(), key=lambda kv: (kv[0][1], kv[0][0])):
        aim, support, organisation, memory, language, rule, policy, home = r
        name, others, region = GROUPS.get((people, country), (None, [], False))
        assert {people, *others} <= known, f"unknown people {people}"
        assert country not in listed or {f"{country}.{h}" for h in home} <= provinces, f"unknown homeland {country} {home}"
        assert aim in AIMS and language in LANGUAGES and rule in RULE and policy in POLICIES
        assert all(0 <= v <= 100 for v in (support, organisation, memory))
        rows = facts.get(f"{country}.{people}", [])
        assert all(set(f) == {"text", "url"} and f["url"].startswith("http") for f in rows)
        war = WARS.get((people, country))
        if war:
            since, place, strength, held, army = war
            assert {place, *held} <= set(home) and rows and 0 < strength <= 100, f"war of {people}"
            assert 1945 <= since < 2000
            assert (strength >= 30) == bool(held), f"war of {people}: bands hold no land"
            war = {"war": {"since": since, "home": f"{country}.{place}", "strength": strength, "army": army,
                           "held": {f"{country}.{p}": v for p, v in held.items()}}}
        out.append({
            "people": people, "country": country, "aim": aim, "support": support,
            "organisation": organisation, "memory": memory, "language": language,
            "self_rule": rule, "policy": policy,
            "homeland": [f"{country}.{h}" for h in home], "facts": rows,
            **({"name": name} if name else {}), **({"with": others} if others else {}),
            **({"region": True} if region else {}), **(war or {}),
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
