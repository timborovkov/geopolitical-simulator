#!/usr/bin/env python3
"""Compile data/economy-trade-2000.json: exports and imports of each traded good by country in 2000.

Reads the year 2000 file of CEPII BACI (HS92, release 202601) and the country codes that come
with it. Both are in one archive of 2.4 GB, so it is not downloaded here:
https://www.cepii.fr/DATA_DOWNLOAD/baci/data/BACI_HS92_V202601.zip

    build_economy_trade.py BACI_HS92_Y2000_V202601.csv country_codes_V202601.csv

Python standard library only. `--check` compares the committed file with a fresh build.
"""
import argparse
import csv
import hashlib
import json
import pathlib
import sys
from collections import Counter, defaultdict

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUTPUT = ROOT / "data/economy-trade-2000.json"
GOODS = ROOT / "data/economy-goods-buildings.json"
PEOPLE = ROOT / "data/population-2000.json"
FLOWS_SHA = "926feb394927df415aeac03cbe83a0a5e55d34a565adc140d7830efb1a5ed85c"
CODES_SHA = "c6892f28bea23d689b29b074d299cea7f5196c708b03026fbe419fa4ecb4e820"
PARTNERS = 12

# HS 1992 chapters, headings and subheadings by good. The longest code that fits decides.
# Where a product sits between two goods, it goes to the one whose buildings make it.
HS = {
    "grain": "10 1201 1202 1203 1204 1205 1206 1207 1208 1213 1214 23",  # with oilseeds and feed
    "meat": "01 02 04 05 230110",
    "fish": "03 1604 1605 230120",
    "produce": "06 07 08 1209 1210 1211 1212 14",
    "groceries": "0409 0410 0904 0905 0906 0907 0908 0909 0910 11 1302 15 1601 1602 1603 1704 1806 19 20 21 "
                 "2209 230910",
    "timber": "1401 44 45",
    # Mills are part of the clothing factories, so yarn, cloth and leather are counted here.
    "clothes": "41 420321 420329 420330 420340 4304 50 51 52 53 54 55 56 58 59 60 61 62 6309 64 65 9606 9607",
    "furniture": "94",
    "household": "3305 3306 3307 3401 340220 3405 3406 3604 3605 3606 3922 3924 4014 4015 42 4414 4419 4420 4421 46 "
                 "4814 5607 5608 5609 57 5805 5904 63 66 67 6910 6911 6912 6913 6914 7013 7018 7319 7322 7323 7324 "
                 "7417 7418 7615 82 83 8513 8712 8713 8714 8715 9003 9004 900130 900140 900150 9103 9104 9105 92 "
                 "9405 95 96",
    "sugar": "1701 1702 1703",
    "coffee": "0901 0902 0903 18 2101",  # with cocoa
    "alcohol": "22",
    "tobacco": "24",
    # Customs do not know designers. Wool and silk tailoring, furs and leather coats stand in for them.
    "fine_clothes": "420310 4303 610110 610210 610311 610321 610331 610341 610411 610421 610431 610441 610451 610461 "
                    "620111 620191 620211 620291 620311 620321 620331 620341 620411 620421 620431 620441 620451 "
                    "620461 620510 620610 620620 621310 621410 621420 621510",
    "luxuries": "3303 3304 420211 420221 420231 420291 71 8903 91 97",
    "appliances": "7321 841451 8415 841810 841821 841822 841829 841830 841840 841891 841899 842112 842211 8450 845121 "
                  "845210 8509 8510 8516",
    "electronics": "847010 8517 8518 8519 8520 8521 8522 8523 8525 8526 8527 8528 8529 900120 900190 9002 9005 9006 "
                   "9007 9008 9013 950410",
    "cars": "870120 8702 8703 8704 871610 8711",  # with lorries, buses and motorcycles
    "computers": "8469 8470 8471 8472 8473 9009",  # with office machines
    "medicines": "2936 2937 2938 2939 2941 30 3821 3822 9018 9020 9021",
    "software": "3704 3705 3706 49 8524",
    "coal": "2701 2702 2703 2704",
    "oil": "2709",
    "gas": "2705 2711",
    "uranium": "261210 261220 284410 284420 284430 284450 840130",
    "iron_ore": "2601 7203 7204",  # with scrap for the furnaces
    "copper": "2603 262030 74",
    "bauxite": "2606 281820 281830",  # with alumina
    "rare_metals": "2504 26 2805 280469 2843 710210 710221 710231 710310 7106 7107 7110 7111 7112 7115 7202 75 78 79 "
                   "80 81",  # with rough diamonds, which are mined
    "gold": "261690 7108 7109 711210 711890",
    "fibres": "0502 0503 0505 1402 1403 140420 4101 4102 4103 4301 4302 5001 5002 5003 5101 5102 5103 5104 5105 5201 "
              "5202 5203 5301 5302 5303 5304 5305 6310",
    "rubber": "40",
    "phosphates": "2510",
    "fuel": "2710 2713 2714 2715",
    "steel": "72 73 8908 9406",
    "aluminium": "262040 76",
    "chemicals": "1301 1505 1518 1519 1520 1521 1522 2501 2502 2503 2511 2528 2529 2530 2706 2707 2708 2712 28 29 32 "
                 "33 34 35 3602 3603 37 38",
    "fertiliser": "2809 2814 31",
    "plastics": "39 4002 5402 5403 5404 5405 5406 5501 5502 5503 5504 5505 5506 5507",  # with synthetic rubber, fibres
    "glass": "70",
    "cement": "25 2618 2619 2621 3816 68 69",  # with stone, clay and other building materials
    "paper": "47 48 4907 4908 4909 4910",
    "machine_tools": "4204 5910 5911 6804 6805 8202 8207 8208 8209 84 8508 8514 8515 86 87 870410 90 9106 9107",
    "engines": "4009 4010 4011 4012 4013 4016 5902 6813 8407 8408 8409 841330 8411 8412 842123 842131 8484 8511 8512 "
               "854430 8706 8707 8708 871411 871419 902920 940120",
    "electrical": "85 900110 901811 901819 901820 9019 902140 902150 9022 9028 9030 9032",
    "chips": "8541 8542",
    "small_arms": "93",
    "ammunition": "3601 9306",
    "heavy_weapons": "8710",
    "aircraft": "88 901420 940110",
    "ships": "89",
    "missiles": "930690",  # with bombs, grenades and torpedoes, which share the subheading
    "": "2716",  # Electricity is not traded in the game.
}
# Codes of BACI that are other places in the game.
SAME = {"S19": "TWN", "SCG": "SRB"}
# Places too small for the game, with the country that owns them.
OWNED = {"ATF": "FRA", "CCK": "AUS", "CXR": "AUS", "IOT": "GBR", "NFK": "AUS", "PCN": "GBR", "PUS": "USA"}
# The Netherlands Antilles reported as one. Oil goes to the refinery on Curaçao, the rest by people.
ANTILLES = ["BES", "CUW", "SXM"]
# Places in the game that BACI does not have, with the country whose figures are taken to hold their trade.
# This follows customs areas and ownership; BACI itself does not say so.
WITHIN = {
    "BLM": "FRA", "ESH": "MAR", "FRO": "DNK", "GGY": "GBR", "GLP": "FRA", "GUF": "FRA", "IMN": "GBR", "JEY": "GBR",
    "LIE": "CHE", "MAF": "FRA", "MCO": "FRA", "MTQ": "FRA", "PRI": "USA", "REU": "FRA", "VAT": "ITA", "VIR": "USA",
}


def digest(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def split(total, weights):
    """Whole parts of `total` by whole weights, largest remainders first."""
    s = sum(weights) or 1
    parts = [total * w // s for w in weights]
    order = sorted(range(len(weights)), key=lambda i: (-(total * weights[i] % s), i))
    for i in order[: total - sum(parts)]:
        parts[i] += 1
    return parts


def prefixes(goods):
    """Good of each code in the table, checked against the goods of the game."""
    if set(HS) - {""} != set(goods):
        sys.exit(f"Goods without codes or unknown: {sorted((set(HS) - {''}) ^ set(goods))}")
    out = {}
    for good, codes in HS.items():
        for code in codes.split():
            if code in out:
                sys.exit(f"{code} is both {out[code]} and {good}")
            out[code] = good
    return out


def flows(path, codes, table):
    """Dollars by exporter, importer and good."""
    with open(codes, encoding="utf-8-sig", newline="") as f:
        iso = {r["country_code"]: r["country_iso3"] for r in csv.DictReader(f)}
    place = {k: OWNED.get(v, SAME.get(v, v)) for k, v in iso.items()}
    goods, out, inside = {}, Counter(), 0
    with open(path, encoding="utf-8-sig", newline="") as f:
        for r in csv.DictReader(f):
            if r["t"] != "2000":
                sys.exit(f"Year {r['t']} in the file")
            hs = r["k"].zfill(6)
            if hs not in goods:
                got = [hs[:n] for n in (6, 4, 2) if hs[:n] in table]
                if not got:
                    sys.exit(f"No good for {hs}")
                goods[hs] = table[got[0]]
            # Thousands with three decimals: whole dollars.
            value = round(float(r["v"]) * 1000)
            a, b = place[r["i"]], place[r["j"]]
            if a == b:
                inside += value
            else:
                out[a, b, goods[hs]] += value
    return out, inside


def antilles(trade, people):
    weights = [people[c]["people"] for c in ANTILLES]
    out = Counter()
    for (a, b, good), value in sorted(trade.items()):
        if "ANT" not in (a, b):
            out[a, b, good] += value
            continue
        parts = split(value, [0, 1, 0] if good in ("oil", "fuel") else weights)
        for c, part in zip(ANTILLES, parts):
            if part:
                out[c if a == "ANT" else a, c if b == "ANT" else b, good] += part
    return out


def build(path, codes):
    for p, sha in ((path, FLOWS_SHA), (codes, CODES_SHA)):
        if digest(p) != sha:
            sys.exit(f"{p} differs from the pinned release")
    goods = [g["id"] for g in json.loads(GOODS.read_text(encoding="utf-8"))["goods"] if g["traded"]]
    people = json.loads(PEOPLE.read_text(encoding="utf-8"))["countries"]
    trade, inside = flows(path, codes, prefixes(goods))
    trade = antilles(trade, people)
    unknown = {c for a, b, _ in trade for c in (a, b)} - set(people)
    empty = set(people) - {c for a, b, _ in trade for c in (a, b)}
    if unknown or empty != set(WITHIN):
        sys.exit(f"Not in the game: {sorted(unknown)}. Without trade: {sorted(empty ^ set(WITHIN))}")
    places = sorted(people)
    sold, bought, pairs = Counter(), Counter(), defaultdict(Counter)
    for (a, b, good), value in trade.items():
        sold[a, good] += value
        bought[b, good] += value
        if good:
            pairs[a][b] += value
    # Millions that still add up: the same world total is shared out among sellers and among buyers.
    millions = {}
    for good in goods + [""]:
        world = (sum(sold[c, good] for c in places) + 500_000) // 1_000_000
        for side, table in (("exp", sold), ("imp", bought)):
            for c, v in zip(places, split(world, [table[c, good] for c in places])):
                millions[c, side, good] = v
    table = {c: {side: [millions[c, side, g] for g in goods] for side in ("exp", "imp")} for c in places}
    partners = {}
    for c in places:
        top = sorted(pairs[c].items(), key=lambda x: (-x[1], x[0]))[:PARTNERS]
        partners[c] = {b: v for b, v in ((b, (v + 500_000) // 1_000_000) for b, v in top) if v}
    rest = {c: [millions[c, "exp", ""], millions[c, "imp", ""]] for c in places}
    head = {
        "note": "Trade in goods in 2000, in million US dollars, free on board, as reconciled by CEPII from the reports "
                "of both sides. exp and imp: by good, in the order of goods; for each good the exports of all "
                "countries equal the imports. pairs: exports of these goods to the twelve largest buyers. unmapped: "
                "exports and imports of electricity, which is not traded in the game. within: places without figures "
                "of their own and the country whose figures are taken to hold their trade; their rows are zero. Products are "
                "sorted into goods by the authored table in scripts/build_economy_trade.py. Goods passing through "
                "Hong Kong appear to count both as exports of China to the final buyer and as imports of Hong Kong, so "
                "the two are best read together. Taiwan is 'Other Asia, not elsewhere specified'. The Netherlands Antilles are "
                "split: oil and fuel to Curaçao, the rest by people. Small territories without a row are counted "
                "with their owners.",
        "sources": [
            {"name": "CEPII, BACI, HS92, release 202601, year 2000. Gaulier, G. and Zignago, S. (2010). BACI: "
                     "International Trade Database at the Product-Level. The 1994-2007 Version. CEPII Working Paper "
                     "2010-23", "license": "Etalab Open Licence 2.0",
             "url": "https://www.cepii.fr/CEPII/en/bdd_modele/bdd_modele_item.asp?id=37",
             "files": {"BACI_HS92_Y2000_V202601.csv": FLOWS_SHA, "country_codes_V202601.csv": CODES_SHA}},
        ],
        "goods": goods,
        "within": WITHIN,
        "unmapped": {c: v for c, v in rest.items() if any(v)},
    }

    def block(name, rows):
        lines = ",\n".join(f'  "{c}": {json.dumps(r, separators=(",", ":"))}' for c, r in rows.items())
        return f' "{name}": {{\n{lines}\n }}'
    text = "{\n" + ",\n".join(f' "{k}": {json.dumps(v, ensure_ascii=False)}' for k, v in head.items())
    text += ",\n" + block("countries", table) + ",\n" + block("pairs", partners) + "\n}\n"
    print(f"Inside one country after joining territories: {inside / 1e6:.1f} million", file=sys.stderr)
    return text


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("flows", type=pathlib.Path)
    p.add_argument("codes", type=pathlib.Path)
    p.add_argument("--check", action="store_true")
    a = p.parse_args()
    text = build(a.flows, a.codes)
    if a.check:
        if OUTPUT.read_text(encoding="utf-8") != text:
            sys.exit(f"{OUTPUT} differs from a fresh build")
        print("Trade data match.")
    else:
        OUTPUT.write_text(text, encoding="utf-8", newline="\n")
        print(f"Wrote {OUTPUT} ({len(text)} bytes)")


if __name__ == "__main__":
    main()
