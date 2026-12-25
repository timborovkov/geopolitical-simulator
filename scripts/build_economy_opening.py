#!/usr/bin/env python3
"""Compile data/economy-2000.json: national accounts and yearly output by country in 2000.

Usage: python3 -I scripts/build_economy_opening.py --source-dir FOLDER [--check]

Files are read from FOLDER, or downloaded into it when they are missing; the addresses are in
URLS below. The USGS workbooks never change and are pinned by digest. The other publishers
revise their files in place, so the values read are kept in the output. `--check` compares
the committed file with a fresh build.

Nothing is estimated here: a value without a published figure is left out. Python standard
library only, including the small readers for .xls and .xlsx.
"""
import argparse
import csv
import hashlib
import io
import json
import pathlib
import re
import struct
import sys
import unicodedata
import urllib.request
import xml.etree.ElementTree as ET
import zipfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUTPUT = ROOT / "data/economy-2000.json"
PEOPLE = ROOT / "data/population-2000.json"
YEAR = 2000

BANK = "https://api.worldbank.org/v2/country/all/indicator/{}?date={}&format=json&per_page=8000"
FAO = "https://bulks-faostat.fao.org/production/{}_E_All_Data_(Normalized).zip"
USGS = "https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/mineral-pubs/{}.xls"
BOOK = "https://www.gutenberg.org/cache/epub/{0}/pg{0}.txt"
OWID = "https://raw.githubusercontent.com/owid/energy-data/master/owid-energy-data.csv"
EIA = "https://www.eia.gov/opendata/bulk/INTL.zip"
UN_ACCOUNTS = "https://unstats.un.org/unsd/amaapi/api/file/2"
UN_ENERGY = ("https://data.un.org/ws/rest/data/UNSD,DF_UNDATA_ENERGY,1.2/"
             "A..4100+4200+9101+GR.?startPeriod=2000&endPeriod=2000")

# Shares of GDP. All World Bank series here are CC BY 4.0. Military spending (MS.MIL.XPND.GD.ZS)
# is SIPRI's, whose terms forbid passing the series on, so "mil" comes from the World Factbook.
SHARES = {
    "agr": "NV.AGR.TOTL.ZS", "ind": "NV.IND.TOTL.ZS", "man": "NV.IND.MANF.ZS", "srv": "NV.SRV.TOTL.ZS",
    "gov": "NE.CON.GOVT.ZS", "hh": "NE.CON.PRVT.ZS", "inv": "NE.GDI.FTOT.ZS",
    "wear": "NY.ADJ.DKAP.GN.ZS",
    "exp": "NE.EXP.GNFS.ZS", "imp": "NE.IMP.GNFS.ZS", "tax": "GC.TAX.TOTL.GD.ZS",
    "edu": "SE.XPD.TOTL.GD.ZS", "hea": "SH.XPD.CHEX.GD.ZS", "hea_gov": "SH.XPD.GHED.GD.ZS",
}
DOLLARS = {"serv_exp": "BX.GSR.NFSV.CD", "serv_imp": "BM.GSR.NFSV.CD"}
GDP, GROWTH, FISHING = "NY.GDP.MKTP.CD", "NY.GDP.MKTP.KD.ZG", "ER.FSH.PROD.MT"
ORDER = ["gdp", "agr", "ind", "man", "srv", "gov", "hh", "inv", "wear", "exp", "imp", "tax", "mil", "edu",
         "hea", "hea_gov", "serv_exp", "serv_imp", "growth9500"]
# The same measures in the UN national accounts, for places the World Bank leaves empty.
ACCOUNTS = {
    "gdp": ["Gross Domestic Product (GDP)"],
    "agr": ["Agriculture, hunting, forestry, fishing (ISIC A-B)"],
    "ind": ["Mining, Manufacturing, Utilities (ISIC C-E)", "Construction (ISIC F)"],
    "man": ["Manufacturing (ISIC D)"],
    "srv": ["Wholesale, retail trade, restaurants and hotels (ISIC G-H)",
            "Transport, storage and communication (ISIC I)", "Other Activities (ISIC J-P)"],
    "gov": ["General government final consumption expenditure"],
    "hh": ["Household consumption expenditure (including Non-profit institutions serving households)"],
    "inv": ["Gross fixed capital formation (including Acquisitions less disposals of valuables)"],
    "exp": ["Exports of goods and services"], "imp": ["Imports of goods and services"],
}
BOOKS = {2000: 3672, 2001: 27638, 2002: 6344, 2003: 27558}

# good: (file, element code, {item code: weight}). Tonnes, or cubic metres for timber.
# Milk counts as 0.186 of its weight: in FAOSTAT's Value of Agricultural Production the world's
# milk of 2000 was worth 252 dollars a tonne and its meat 1,356. Green tea leaf counts as 0.23,
# the weight left once it is dried.
CROPS, WOODS, FEEDS, FOODS = ("Production_Crops_Livestock", "Forestry", "Inputs_FertilizersNutrient",
                              "FoodBalanceSheetsHistoric")
FARMS = {
    "grain": (CROPS, "5510", {"1717": 1}),
    "meat": (CROPS, "5510", {"1765": 1, "1780": 0.186}),
    "fish": (FOODS, "5511", {"2960": 1000}),
    "produce": (CROPS, "5510", {"1735": 1, "1738": 1}),
    "timber": (WOODS, "5127", {"1861": 1}),
    "sugar": (CROPS, "5510", {"162": 1}),
    "coffee": (CROPS, "5510", {"656": 1, "661": 1, "667": 0.23}),
    "alcohol": (FOODS, "5511", {"2655": 1000, "2656": 1000, "2657": 1000, "2658": 1000}),
    "tobacco_leaf": (CROPS, "5510", {"826": 1}),
    "fibres": (CROPS, "5510", {"767": 1, "987": 1, "780": 1}),
    "rubber": (CROPS, "5510", {"836": 1}),
    "fertiliser": (FEEDS, "5510", {"3102": 1, "3103": 1, "3104": 1}),
    "paper": (WOODS, "5510", {"1876": 1}),
}
# good or metal: (workbook, sheet, multiplier to the unit kept, digest)
MINES = {
    "steel": ("iron-steel/festmyb02", "Table11", 1000,
        "db18e3d8982e8bca5f0ce2336a92e7bd43845dca9316d6ff7564a3c42c853510"),
    "iron_ore": ("iron-ore/feoremyb04", "T16", 1000,
        "b9dc3727a26ab4b928c4bbb1765d4701f5f8c2f0e847a1654abbb544a6c64151"),
    "iron": ("iron-ore/feoremyb04", "T16", 1000,
        "b9dc3727a26ab4b928c4bbb1765d4701f5f8c2f0e847a1654abbb544a6c64151"),
    "cement": ("cement/cemenmyb04", "T22", 1000,
        "174f5209c19ceed296e425179653140e8582f38de849e730ac55a9658ff20fd6"),
    "copper": ("copper/coppemyb04", "T20", 1,
        "c9c3a19bcb1761ef723087208029128c4225ed0453da426c92b905f54dccae5a"),
    "bauxite": ("bauxite/bauximyb04", "T11", 1000,
        "2b41e962fc88410645d7387e6913394c9e7ca7c569390699379d33dc3f65385d"),
    "aluminium": ("aluminum/alumimyb04", "T12", 1000,
        "22e04a8df972e186c7a471f316af46d492a1c1de5171afabf962364882ef4599"),
    "gold": ("gold/goldmyb02", "Table08", 1,
        "7914f8f364f42a1825d6147ad7bb5ac28070c9f36bb005c25a6a82900f8f6c82"),
    "phosphates": ("phosphate-rock/phospmyb04", "T13", 1000,
        "92de3f25c3027cffea01fd7d8c10cdf7b9f69f538f79010af904824ac48a1edc"),
    "nickel": ("nickel/nickemyb04", "T10", 1,
        "b786fdf370b22223239f91a3258d41ba44af8b35931ac4729f90b8f53143cbb0"),
    "zinc": ("zinc/zincmyb02", "Table17", 1,
        "0a8c05fcdfa08e6823abd9c4f2621b0cd4fbefb48de63ec3568383eafebce48f"),
    "lead": ("lead/leadmyb04", "T15", 1,
        "06ef6e7c88be8a49c8baa6c2d78c242f76665601531e9836d0c97be1bc4fdbe0"),
    "tin": ("tin/tinmyb04", "T9", 1,
        "f5e454f287dd29699a4a6e7fc9a5794b9a302b1707a6fb87b840efeb44142daf"),
    "manganese": ("manganese/mangamyb04", "T7", 1000,
        "90c383afa172ad5bf2ad06053bf3a2b0956fae5bfb7374dd10d71d4d40138bd6"),
    "chromite": ("chromium/chrommyb04", "T8", 1,
        "30773587d6618cfbddf108c6d79a2135b5ca15e2fd4619dd6c81345b83bc922a"),
    "cobalt": ("cobalt/cobalmyb04", "T8", 1,
        "d6a5aef583d33354410c44263dd45c3c69bc01c035427c8df50f8983a09b7929"),
    "molybdenum": ("molybdenum/molybmyb04", "T11", 1,
        "226062a12394ba6ae90d258352bb666617e088fbb818a7d336e46e02b2f601fe"),
    "silver": ("silver/silvemyb04", "T8", 1000,
        "979c0da08173f4f8baaecb5789ea1c64279a5eebc7223ec984cd97ebf9327c24"),
    "platinum": ("platinum/platimyb04", "T5", 1,
        "0ab9c56de9275686cc95675dd21a4c73fe626021b2981b5685316394ec525631"),
    "palladium": ("platinum/platimyb04", "T5", 1,
        "0ab9c56de9275686cc95675dd21a4c73fe626021b2981b5685316394ec525631"),
}
PLAIN = ["phosphates", "iron_ore", "copper", "bauxite", "gold", "steel", "aluminium", "cement"]
# Dollars of 2000 for one unit of each metal (tonne, or kilogram for silver, platinum and
# palladium): USGS Mineral Commodity Summaries 2005. LME or London prices for zinc (51.2 cents a
# pound), lead (20.6), tin (246) and nickel; spot cobalt 15.16 dollars a pound; molybdenum 5.64
# dollars a kilogram; imported chromite 64 dollars a tonne of ore; manganese in ore 2.39 dollars
# per ten kilograms; platinum 549.30, palladium 691.84 and silver 5.00 dollars a troy ounce.
PRICES = {"nickel": 8638, "zinc": 1129, "lead": 454, "tin": 5423, "cobalt": 33422, "molybdenum": 5640,
          "chromite": 64, "manganese": 239, "platinum": 17660, "palladium": 22243, "silver": 160.75}
OTHER_METALS = 4000  # price of a tonne of rare_metals in data/economy-goods-buildings.json
GOODS = ["grain", "meat", "fish", "produce", "timber", "sugar", "coffee", "alcohol", "tobacco_leaf", "coal",
         "oil", "gas", "uranium", "iron_ore", "copper", "bauxite", "rare_metals", "gold", "fibres", "rubber",
         "phosphates", "fuel", "steel", "aluminium", "fertiliser", "cement", "paper", "electricity"]
BARRELS = 7.33  # in a tonne of crude oil, only where the EIA has no figure
POWER = {"coal": ["coal"], "gas": ["gas"], "oil": ["oil"], "hydro": ["hydro"], "nuclear": ["nuclear"],
         "wind": ["wind", "solar", "biofuel", "other_renewable_exc_biofuel"]}

# UN number and ISO code of every place in the population file.
CODES = """
    004AFG 008ALB 012DZA 016ASM 020AND 024AGO 028ATG 031AZE 032ARG 036AUS 040AUT 044BHS 048BHR
    050BGD 051ARM 052BRB 056BEL 060BMU 064BTN 068BOL 070BIH 072BWA 076BRA 084BLZ 090SLB 092VGB
    096BRN 100BGR 104MMR 108BDI 112BLR 116KHM 120CMR 124CAN 132CPV 136CYM 140CAF 144LKA 148TCD
    152CHL 156CHN 158TWN 170COL 174COM 175MYT 178COG 180COD 184COK 188CRI 191HRV 192CUB 196CYP
    203CZE 204BEN 208DNK 212DMA 214DOM 218ECU 222SLV 226GNQ 231ETH 232ERI 233EST 234FRO 238FLK
    242FJI 246FIN 250FRA 254GUF 258PYF 262DJI 266GAB 268GEO 270GMB 275PSE 276DEU 288GHA 292GIB
    296KIR 300GRC 304GRL 308GRD 312GLP 316GUM 320GTM 324GIN 328GUY 332HTI 336VAT 340HND 344HKG
    348HUN 352ISL 356IND 360IDN 364IRN 368IRQ 372IRL 376ISR 380ITA 384CIV 388JAM 392JPN 398KAZ
    400JOR 404KEN 408PRK 410KOR 414KWT 417KGZ 418LAO 422LBN 426LSO 428LVA 430LBR 434LBY 438LIE
    440LTU 442LUX 446MAC 450MDG 454MWI 458MYS 462MDV 466MLI 470MLT 474MTQ 478MRT 480MUS 484MEX
    492MCO 496MNG 498MDA 500MSR 504MAR 508MOZ 512OMN 516NAM 520NRU 524NPL 528NLD 531CUW 533ABW
    534SXM 535BES 540NCL 548VUT 554NZL 558NIC 562NER 566NGA 570NIU 578NOR 580MNP 583FSM 584MHL
    585PLW 586PAK 591PAN 598PNG 600PRY 604PER 608PHL 616POL 620PRT 624GNB 626TLS 630PRI 634QAT
    638REU 642ROU 643RUS 646RWA 652BLM 654SHN 659KNA 660AIA 662LCA 663MAF 666SPM 670VCT 674SMR
    678STP 682SAU 686SEN 688SRB 690SYC 694SLE 702SGP 703SVK 704VNM 705SVN 706SOM 710ZAF 716ZWE
    724ESP 729SDN 732ESH 740SUR 748SWZ 752SWE 756CHE 760SYR 762TJK 764THA 768TGO 772TKL 776TON
    780TTO 784ARE 788TUN 792TUR 795TKM 796TCA 798TUV 800UGA 804UKR 807MKD 818EGY 826GBR 831GGY
    832JEY 833IMN 834TZA 840USA 850VIR 854BFA 858URY 860UZB 862VEN 876WLF 882WSM 887YEM 894ZMB
"""
M49 = {c[:3]: c[3:] for c in CODES.split()}
# Yugoslavia and Sudan of 2000, under the numbers they had.
M49 |= {"891": "SRB", "688": "SRB", "499": "SRB", "412": "SRB", "736": "SDN", "729": "SDN", "251": "FRA",
        "579": "NOR", "757": "CHE", "842": "USA", "841": "USA", "699": "IND"}
PARTS = {"MNE": "SRB", "XKX": "SRB", "XKS": "SRB", "SCG": "SRB", "OWID_KOS": "SRB", "SSD": "SDN"}
NAMES = {
    "burma": "MMR", "bolivia": "BOL", "brunei": "BRN", "cape verde": "CPV", "china": "CHN",
    "congo, democratic republic of the": "COD", "congo (kinshasa)": "COD", "congo, kinshasa": "COD",
    "congo, republic of the": "COG", "congo (brazzaville)": "COG", "congo, brazzaville": "COG",
    "czech republic": "CZE", "east timor": "TLS", "gambia, the": "GMB", "bahamas, the": "BHS",
    "hong kong": "HKG", "iran": "IRN", "korea, north": "PRK", "korea, republic of": "KOR",
    "korea, south": "KOR", "laos": "LAO", "libya": "LBY", "macedonia": "MKD", "moldova": "MDA",
    "macedonia, the former yugoslav republic of": "MKD", "netherlands": "NLD", "russia": "RUS",
    "serbia and montenegro": "SRB", "yugoslavia": "SRB", "swaziland": "SWZ", "syria": "SYR",
    "taiwan": "TWN", "tanzania": "TZA", "turkey": "TUR", "united kingdom": "GBR", "united states": "USA",
    "venezuela": "VEN", "vietnam": "VNM", "macau": "MAC", "micronesia, federated states of": "FSM",
    "french guiana": "GUF", "sudan": "SDN", "serbia": "SRB", "saint helena": "SHN", "reunion": "REU",
    "cote d'ivoire": "CIV", "islas malvinas": "FLK", "falkland islands (islas malvinas)": "FLK",
    "virgin islands": "VIR", "british virgin islands": "VGB", "holy see (vatican city)": "VAT",
}
# Rows of USGS tables that are not countries of the population file.
SKIP = {"christmas island", "other"}


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def fetch(folder, name, url, pinned=None, accept="*/*"):
    path = folder / name
    if not path.exists():
        print(f"Downloading {name}", file=sys.stderr)
        ask = urllib.request.Request(url, headers={"Accept": accept})
        with urllib.request.urlopen(ask, timeout=600) as r:
            path.write_bytes(r.read())
    if pinned and digest(path) != pinned:
        sys.exit(f"{name} differs from the pinned release")
    return path


# Readers for spreadsheets.

def stream(raw):
    """The workbook stream of an OLE2 file."""
    if raw[:8] != b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1":
        raise ValueError("not an OLE2 file")
    end = 0xFFFFFFFA
    size = 1 << struct.unpack_from("<H", raw, 30)[0]

    def sector(n):
        return raw[(n + 1) * size:(n + 2) * size]

    def numbers(b):
        return struct.unpack(f"<{len(b) // 4}I", b)

    tables = [n for n in numbers(raw[76:512]) if n < end]
    more = struct.unpack_from("<I", raw, 68)[0]
    while more < end:
        *part, more = numbers(sector(more))
        tables += [n for n in part if n < end]
    following = [x for n in tables for x in numbers(sector(n))]

    def chain(n):
        out = []
        while n < end:
            if len(out) > len(following):
                raise ValueError("endless chain")
            out.append(sector(n))
            n = following[n]
        return b"".join(out)

    folder = chain(struct.unpack_from("<I", raw, 48)[0])
    for i in range(0, len(folder), 128):
        entry = folder[i:i + 128]
        name = entry[:max(0, struct.unpack_from("<H", entry, 64)[0] - 2)].decode("utf-16-le")
        if name in ("Workbook", "Book"):
            first, length = struct.unpack_from("<II", entry, 116)
            return chain(first)[:length]
    raise ValueError("no workbook")


def packed(v):
    """A number in Excel's four-byte form."""
    if v & 2:
        x = float((v >> 2) - (1 << 30 if v >> 31 else 0))
    else:
        x = struct.unpack("<d", struct.pack("<Q", (v & 0xFFFFFFFC) << 32))[0]
    return x / 100 if v & 1 else x


def strings(parts, count):
    """The shared strings, whose text may run on from one record to the next."""
    p, i, out = 0, 8, []
    while len(out) < count:
        if i >= len(parts[p]):
            p, i = p + 1, 0
        left, flag = struct.unpack_from("<HB", parts[p], i)
        i += 3
        skip = 0
        if flag & 8:
            skip += 4 * struct.unpack_from("<H", parts[p], i)[0]
            i += 2
        if flag & 4:
            skip += struct.unpack_from("<I", parts[p], i)[0]
            i += 4
        text = ""
        while left:
            if i >= len(parts[p]):
                p, i = p + 1, 1
                flag = parts[p][0]
            wide = 1 + (flag & 1)
            k = min(left, (len(parts[p]) - i) // wide)
            text += parts[p][i:i + k * wide].decode("utf-16-le" if wide == 2 else "latin-1")
            i += k * wide
            left -= k
        while skip:
            if i >= len(parts[p]):
                p, i = p + 1, 0
            k = min(skip, len(parts[p]) - i)
            i += k
            skip -= k
        out.append(text)
    return out


def sheets(raw):
    """Every sheet of an old Excel file as {name: {row: {column: value}}}."""
    b, records, i = stream(raw), [], 0
    while i + 4 <= len(b):
        kind, n = struct.unpack_from("<HH", b, i)
        records.append((i, kind, b[i + 4:i + 4 + n]))
        i += 4 + n
    names, text, out, cells = {}, [], {}, None
    for j, (start, kind, d) in enumerate(records):
        if kind == 0x85:  # a sheet's name and place
            wide = d[7] & 1
            names[struct.unpack_from("<I", d)[0]] = d[8:8 + d[6] * (1 + wide)].decode("utf-16-le" if wide else "latin-1")
        elif kind == 0xFC:  # shared strings
            last = j + 1
            while records[last][1] == 0x3C:
                last += 1
            text = strings([r[2] for r in records[j:last]], struct.unpack_from("<I", d, 4)[0])
        elif kind == 0x809 and start in names:
            cells = out.setdefault(names[start], {})
        elif cells is not None and kind in (0xFD, 0x27E, 0x203, 0x06, 0xBD):
            r, c = struct.unpack_from("<HH", d)
            row = cells.setdefault(r, {})
            if kind == 0xFD:
                row[c] = text[struct.unpack_from("<I", d, 6)[0]]
            elif kind == 0x27E:
                row[c] = packed(struct.unpack_from("<I", d, 6)[0])
            elif kind == 0xBD:
                for m in range((len(d) - 6) // 6):
                    row[c + m] = packed(struct.unpack_from("<I", d, 6 + m * 6)[0])
            elif d[12:14] != b"\xff\xff":  # not a formula that gives text
                row[c] = struct.unpack_from("<d", d, 6)[0]
    return out


def workbook(path):
    """Rows of the first sheet of a modern Excel file, as lists of text."""
    space = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
    with zipfile.ZipFile(path) as z:
        with z.open("xl/sharedStrings.xml") as f:
            text = ["".join(t.text or "" for t in s.iter(space + "t")) for s in ET.parse(f).iter(space + "si")]
        with z.open("xl/worksheets/sheet1.xml") as f:
            for _, row in ET.iterparse(f):
                if row.tag != space + "row":
                    continue
                out = {}
                for c in row:
                    v = c.find(space + "v")
                    if v is not None:
                        out[re.sub(r"\d", "", c.get("r"))] = text[int(v.text)] if c.get("t") == "s" else v.text
                yield out
                row.clear()


# Places.

def plain(name):
    name = unicodedata.normalize("NFKD", name).encode("ascii", "ignore").decode().lower()
    return " ".join(name.split())


def place(label, names):
    """The code behind a table's country label, with its footnote marks and remarks cut off."""
    label = plain(label).replace("cote d ivoire", "cote d'ivoire")
    label = re.sub(r"[\s:,\d]*(:e)?[\s:,\d]*$", "", label)
    for text in (label, label.split(",")[0]):
        for t in (text, text[:-1] if text.endswith("e") else text):
            t = re.sub(r"[\s:,\d]+$", "", t)
            if t in names:
                return names[t]
    return None


# Sources.

def bank(folder, series, first=1996, last=2003):
    """{code: {year: value}} of one World Bank series."""
    data = json.loads(fetch(folder, f"worldbank-{series}.json", BANK.format(series, f"{first}:{last}")).read_text())
    if data[0]["pages"] != 1:
        sys.exit(f"{series} does not fit on one page")
    out = {}
    for x in data[1]:
        if x["value"] is not None and len(x["countryiso3code"]) == 3 and first <= int(x["date"]) <= last:
            out.setdefault(x["countryiso3code"], {})[int(x["date"])] = x["value"]
    return out


def sound(series):
    """Shares without the World Bank's slips: exact zeros that stand for no data (all of Venezuela,
    Turkish schooling) and Sudan's taxes at six times its GDP."""
    kept = {c: {y: v for y, v in years.items() if 0 < v < 300} for c, years in series.items()}
    return {c: years for c, years in kept.items() if years}


def nearest(years):
    """2000 first, then the nearest year, the earlier of two."""
    return min(years, key=lambda y: (abs(y - YEAR), y))


def joined(series, gdp, code):
    """(year, value) of a share for one place. Yugoslavia is its parts weighted by their GDP."""
    parts = [code] + [p for p, whole in PARTS.items() if whole == code]
    found = [(series[p], gdp.get(p, {}).get(YEAR, 0)) for p in parts if p in series]
    if not found:
        return None
    year = nearest(found[0][0])
    found = [(s[year], w) for s, w in found if year in s]
    if len(found) == 1:
        return year, found[0][0]
    return year, sum(v * w for v, w in found) / sum(w for _, w in found)


def accounts(folder):
    """UN national accounts of 2000 in dollars: {code: {line: value}}."""
    out, column = {}, None
    for row in workbook(fetch(folder, "un-ama-gdp-usd.xlsx", UN_ACCOUNTS)):
        if column is None:
            column = next((c for c, v in row.items() if v in ("2000", "2000.0")), None)
        elif row.get("A", "").isdigit() and column in row:
            code = M49.get(row["A"].zfill(3))
            if code:
                lines = out.setdefault(code, {})
                lines[row["C"]] = lines.get(row["C"], 0) + float(row[column])
    return out


def factbook(folder, names):
    """Military spending in tenths of a percent of GDP: {code: (year, value)}."""
    out = {}
    for edition, number in BOOKS.items():
        text = fetch(folder, f"factbook-{edition}.txt", BOOK.format(number)).read_text(encoding="utf-8", errors="replace")
        for m in re.finditer(r"Military expenditures - percent of GDP:\s*([^\n]*)\n(.{0,400})", text, re.S):
            value = re.match(r"([\d.]+)% \((?:FY|CY)?(?:\d\d/)?(\d{2,4})(?: est\.?)?\)\s*$", m[1].strip())
            title = re.search(r"^@?(.*?):?\s*Transnational Issues[ ]*(.*)$", m[2], re.M)
            if not value or not title:
                continue
            code = place(title[1].strip() or title[2].strip(), names)
            year = int(value[2])
            year += 0 if year > 100 else 1900 if year > 50 else 2000
            if code and 1996 <= year <= 2003:
                out.setdefault(code, {})[year] = float(value[1])
    return {c: (nearest(v), v[nearest(v)]) for c, v in out.items()}


def farms(folder):
    """Output from FAOSTAT, the world totals it prints, and its names of places."""
    out, world, names = {}, {}, {}
    for file in dict.fromkeys(f for f, _, _ in FARMS.values()):
        wanted = {}
        for good, (f, element, items) in FARMS.items():
            if f == file:
                for item, weight in items.items():
                    wanted[item, element] = (good, weight)
        with zipfile.ZipFile(fetch(folder, f"{file}_E_All_Data_(Normalized).zip", FAO.format(file))) as z:
            with z.open(f"{file}_E_All_Data_(Normalized).csv") as f:
                for r in csv.DictReader(io.TextIOWrapper(f, encoding="utf-8", errors="replace", newline="")):
                    number = r["Area Code (M49)"].strip("'")
                    if number in M49:
                        names[plain(r["Area"])] = M49[number]
                    hit = wanted.get((r["Item Code"], r["Element Code"]))
                    if r["Year"] != str(YEAR) or not hit or not r["Value"]:
                        continue
                    good, weight = hit
                    value = float(r["Value"]) * weight
                    if number == "001":
                        world[good] = world.get(good, 0) + value
                    elif number in M49:
                        goods = out.setdefault(M49[number], {})
                        goods[good] = goods.get(good, 0) + value
    return out, world, names


def number(v):
    """A cell of a USGS table: "--" is a stated zero, anything else in letters is unknown."""
    if isinstance(v, float):
        return v
    if isinstance(v, str) and v.strip() in ("--", "\u2014", "-- "):
        return 0.0
    return None


def mines(path, sheet, names, column=0, only=None):
    """Sections of a USGS world table, each ({code: value}, printed total).

    A country is one row, or a heading with parts below it that may end in their own total.
    `column` picks among repeated years, `only` the parts that count.
    """
    done, now, group, summed, year = [], {}, None, False, None
    table = sheets(path.read_bytes())[sheet]
    for r in sorted(table):
        cells = table[r]
        label = str(cells.get(0, "")).strip()
        years = [c for c, v in sorted(cells.items()) if c and re.match(r"2000(\.0)?e?$", str(v).strip())]
        if years and plain(label).startswith(("country", "commodity", "concentrate")):
            year = years[column]
            continue
        if year is None or not label:
            continue
        # A second breakdown or the footnotes follow the last total.
        if re.match(r"Of which|e\s?Estimated", label):
            break
        code, value = place(label, names), number(cells.get(year))
        total = re.match(r"(Grand )?total", label, re.I)
        filled = any(number(v) is not None for c, v in cells.items() if c)
        if total and not filled:
            group = "world"
        elif total and group and group != "world":
            now[group], group = value, None
        elif total or (group == "world" and label.startswith(only or "~")):
            done.append((now, value))
            now, group = {}, None
        elif code and not filled:
            group, summed = code, False
        elif code and value is not None:
            now[code] = now.get(code, 0) + value
            group = None
        elif code:
            group = None
        elif group and group != "world" and value is not None and (only is None or label.startswith(only)):
            now[group] = now.get(group, 0) + value if summed else value
            summed = True
        elif value and not group and re.sub(r"[\d,\s]+$", "", plain(label)) not in SKIP:
            sys.exit(f"{path.name}: unknown row {label!r}")
    return done


def metals(folder, names):
    """Plain goods, other metals and printed totals from the USGS yearbooks."""
    goods, other, world = {}, {}, {}
    for good, (file, sheet, unit, sha) in MINES.items():
        path = fetch(folder, file.split("/")[1] + ".xls", USGS.format(file), sha)
        section, column, only = 0, 0, None
        if good == "palladium":
            section = 1
        elif good == "iron":
            column = 1
        elif good == "manganese":
            only = "Mn content"
        found, total = mines(path, sheet, names, column, only)[section]
        world[good] = total * unit
        for code, value in found.items():
            (goods if good in PLAIN else other).setdefault(code, {})[good] = value * unit
    return goods, other, world


def eia(folder):
    """Crude oil with condensate and gas liquids, dry gas and coal of 2000."""
    wanted = {"57-1/TBPD": ("oil", 366 * 1000), "58-1/TBPD": ("oil", 366 * 1000),
              "26-1/BCM": ("gas", 1_000_000), "7-1/MT": ("coal", 1000)}
    out, world = {}, {}
    with zipfile.ZipFile(fetch(folder, "eia-INTL.zip", EIA)) as z, z.open("INTL.txt") as f:
        for line in f:
            m = re.search(rb'"series_id":"INTL\.([\d]+-1)-([A-Z]+)-([A-Z]+)\.A"', line)
            hit = m and wanted.get(f"{m[1].decode()}/{m[3].decode()}")
            if not hit:
                continue
            value = dict(json.loads(line)["data"]).get(str(YEAR))
            if not isinstance(value, (int, float)):
                continue
            code = m[2].decode()
            to = world if code == "WORL" else out.setdefault(PARTS.get(code, code), {})
            to[hit[0]] = to.get(hit[0], 0) + value * hit[1]
    return out, world


def un_energy(folder):
    """Uranium, refinery output, and crude oil for places the EIA leaves out."""
    out = {}
    path = fetch(folder, "un-energy-2000.csv", UN_ENERGY, accept="text/csv")
    with open(path, encoding="utf-8", newline="") as f:
        for r in csv.DictReader(f):
            code = M49.get(r["REF_AREA"])
            good = {("9101", "01"): "uranium", ("GR", "O"): "fuel", ("4100", "01"): "crude",
                    ("4200", "01"): "crude"}.get((r["COMMODITY"], r["TRANSACTION"]))
            if code and good and r["OBS_VALUE"]:
                goods = out.setdefault(code, {})
                goods[good] = goods.get(good, 0) + float(r["OBS_VALUE"]) * 10 ** int(r["UNIT_MULT"] or 0)
    return out


def split(total, weights):
    """Whole parts of `total` by weight, largest remainders first."""
    s = sum(weights)
    exact = [total * w / s for w in weights]
    parts = [int(v) for v in exact]
    for i in sorted(range(len(parts)), key=lambda i: (parts[i] - exact[i], i))[: total - sum(parts)]:
        parts[i] += 1
    return parts


def electricity(folder):
    """{code: (megawatt hours, shares per thousand)}."""
    sums, world = {}, 0
    with open(fetch(folder, "owid-energy-data.csv", OWID), encoding="utf-8", newline="") as f:
        for r in csv.DictReader(f):
            if r["year"] != str(YEAR) or not r["electricity_generation"]:
                continue
            if r["country"] == "World":
                world = float(r["electricity_generation"]) * 1e6
            code = PARTS.get(r["iso_code"], r["iso_code"])
            if not code and r["country"] == "Kosovo":
                code = "SRB"
            if code:
                kept = sums.setdefault(code, [0.0] * 7)
                kept[6] += float(r["electricity_generation"])
                for i, parts in enumerate(POWER.values()):
                    kept[i] += sum(float(r[p + "_electricity"] or 0) for p in parts)
    return {c: (v[6] * 1e6, dict(zip(POWER, split(1000, v[:6]))) if sum(v[:6]) else None)
            for c, v in sums.items()}, world


def build(folder):
    codes = sorted(json.loads(PEOPLE.read_text(encoding="utf-8"))["countries"])
    farmed, world, names = farms(folder)
    names |= NAMES
    mined, other, printed = metals(folder, names)
    drilled, more = eia(folder)
    un = un_energy(folder)
    power, world["electricity"] = electricity(folder)
    world |= {g: v for g, v in printed.items() if g in PLAIN} | more
    gdp, growth = bank(folder, GDP), bank(folder, GROWTH, 1996, 2019)
    series = {k: sound(bank(folder, s)) for k, s in SHARES.items()}
    money = {k: bank(folder, s) for k, s in DOLLARS.items()}
    fishing, spending, books = bank(folder, FISHING), accounts(folder), factbook(folder, names)

    out, sums = {}, {}
    for code in codes:
        macro, years, filled, check, output = {}, {}, [], {}, {}
        lines = spending.get(code, {})
        parts = [code] + [p for p, whole in PARTS.items() if whole == code]
        if code in gdp:
            year = nearest(gdp[code])
            size = sum(gdp[p].get(year, 0) for p in parts if p in gdp)
            macro["gdp"] = round(size / 1e6)
            if year != YEAR:
                years["gdp"] = year
        for k, s in series.items():
            hit = joined(s, gdp, code)
            if hit:
                macro[k] = round(hit[1] * 10)
                if hit[0] != YEAR:
                    years[k] = hit[0]
        for k, s in money.items():
            own = [y for y in s.get(code, {}) if y in gdp.get(code, {})]
            if own:
                year = nearest(own)
                macro[k] = round(1000 * s[code][year] / gdp[code][year])
                if year != YEAR:
                    years[k] = year
        size = sum(lines.get(x, 0) for x in ACCOUNTS["gdp"])
        for k, wanted in ACCOUNTS.items():
            if k not in macro and size and all(x in lines for x in wanted):
                value = sum(lines[x] for x in wanted)
                macro[k] = round(value / 1e6) if k == "gdp" else round(1000 * value / size)
                filled.append(k)
        if code in books:
            macro["mil"] = round(books[code][1] * 10)
            if books[code][0] != YEAR:
                years["mil"] = books[code][0]
        for block, key, first, last in ((macro, "growth9500", 1996, 2000), (check, "growth0010", 2001, 2010),
                                        (check, "growth0019", 2001, 2019)):
            run = [growth.get(code, {}).get(y) for y in range(first, last + 1)]
            if None not in run:
                block[key] = round(100 * sum(run) / len(run))

        output |= farmed.get(code, {}) | mined.get(code, {}) | drilled.get(code, {})
        if "fish" not in output and YEAR in fishing.get(code, {}):
            output["fish"] = fishing[code][YEAR]
        for good in ("uranium", "fuel"):
            if good in un.get(code, {}):
                output[good] = un[code][good]
        if "oil" not in output and "crude" in un.get(code, {}):
            output["oil"] = un[code]["crude"] * BARRELS
        priced = {m: v for m, v in other.get(code, {}).items() if m in PRICES}
        if priced:
            output["rare_metals"] = sum(v * PRICES[m] for m, v in priced.items()) / OTHER_METALS
        shares = None
        if code in power:
            output["electricity"], shares = power[code]
        output = {g: round(output[g]) for g in GOODS if g in output}
        for g, v in output.items():
            sums[g] = sums.get(g, 0) + v

        one = {}
        if macro:
            one["macro"] = {k: macro[k] for k in ORDER if k in macro}
        if years:
            one["years"] = {k: years[k] for k in ORDER if k in years}
        if filled:
            one["un"] = filled
        if check:
            one["check"] = check
        if output:
            one["output"] = output
        if shares:
            one["power"] = shares
        if other.get(code):
            one["metals"] = {m: round(v) for m, v in other[code].items()}
        if one:
            out[code] = one

    note = ("Economies in 2000. macro: gdp in millions of current dollars, the rest in thousandths of GDP: value added "
            "(agr, ind with construction, man as part of ind, srv), spending (gov, hh, inv, exp, imp), central tax, "
            "wear (consumption of fixed capital, in thousandths of gross national income), "
            "mil, public edu, hea of which hea_gov, and trade in services (serv_exp, serv_imp); growth9500 is the "
            "mean real growth of 1996 to 2000 in hundredths of a percent a year. years: the year of a figure that "
            "is not of 2000. un: fields from the UN accounts, where the World Bank has none. check: mean real growth "
            "of 2001 to 2010 and 2001 to 2019, only to compare long runs with, never an input. output: the year's "
            "production in the units of economy-goods-buildings.json; 0 is a published zero, an absent good is "
            "unknown. grain: cereals, rice in the husk. meat: carcasses plus 0.186 of the milk, by world value. "
            "fish: landed and farmed, without plants. produce: fruit and vegetables without roots. timber: all "
            "roundwood, fuel wood included. coffee: green coffee, cocoa beans and 0.23 of green tea leaf. alcohol: "
            "a tonne as a thousand litres. tobacco_leaf: tonnes. fibres: cotton lint, greasy wool and jute. "
            "fertiliser: tonnes of nutrient (N, P2O5, K2O). oil: crude, condensate and gas liquids. fuel: gross "
            "refinery output. iron_ore: gross weight, in China of poor crude ore. rare_metals: tonnes worth 4,000 "
            "dollars each, from the metals below at prices of 2000. power: thousandths of generation; wind takes "
            "in sun, biomass and other renewables. metals: tonnes contained (chromite: of ore), kilograms of "
            "silver, platinum and palladium; iron is the content of iron_ore. SRB is Serbia, Montenegro and "
            "Kosovo; SDN includes South Sudan.")
    fao = "CC BY 4.0"
    public = "Public domain (work of the United States government)"
    undata = "Free to copy and redistribute with UNdata cited as the reference"
    sources = [
        ("World Bank, World Development Indicators", "CC BY 4.0", "https://api.worldbank.org/v2/",
         ["gdp", *SHARES, *DOLLARS, "growth9500", "check", "fish where FAOSTAT has none"]),
        ("United Nations Statistics Division, National Accounts Main Aggregates Database", undata, UN_ACCOUNTS,
         ["fields listed under un"]),
        ("Central Intelligence Agency, The World Factbook 2000 to 2003, Project Gutenberg texts "
         + ", ".join(map(str, BOOKS.values())), public, "https://www.gutenberg.org/ebooks/3672", ["mil"]),
        ("Food and Agriculture Organization of the United Nations, FAOSTAT: crops and livestock products, forestry, "
         "fertilizers by nutrient, food balances (old methodology)", fao, "https://www.fao.org/faostat/en/#data",
         list(FARMS)),
        ("U.S. Energy Information Administration, International Energy Statistics", public, EIA, ["coal", "oil", "gas"]),
        ("United Nations Statistics Division, Energy Statistics Database, through UNdata", undata, UN_ENERGY,
         ["uranium", "fuel", "oil where the EIA has none, at 7.33 barrels a tonne"]),
        ("Our World in Data, energy data, after Ember and the Energy Institute", "CC BY 4.0",
         "https://github.com/owid/energy-data", ["electricity", "power"]),
        ("U.S. Geological Survey, Minerals Yearbook 2004 (2002 for steel, gold and zinc), world production tables; "
         "prices from Mineral Commodity Summaries 2005", public,
         "https://www.usgs.gov/centers/national-minerals-information-center", [*PLAIN, "rare_metals", "metals"]),
    ]
    head = {"note": note, "sources": [dict(zip(("name", "license", "url", "fields"), s)) for s in sources]}
    text = json.dumps(head, ensure_ascii=False, indent=1)[:-2] + ',\n "countries": {\n'
    text += ",\n".join(f'  "{c}": {json.dumps(v, separators=(", ", ": "))}' for c, v in out.items())
    text += "\n }\n}\n"
    for g in sums:
        print(f"{g:12} {sums[g]:>16,} listed {world.get(g, 0):>18,.0f} printed for the world", file=sys.stderr)
    return text


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--source-dir", type=pathlib.Path, required=True)
    p.add_argument("--check", action="store_true")
    a = p.parse_args()
    a.source_dir.mkdir(parents=True, exist_ok=True)
    text = build(a.source_dir)
    if a.check:
        if OUTPUT.read_text(encoding="utf-8") != text:
            sys.exit(f"{OUTPUT} differs from a fresh build")
        print("Economy data match.")
    else:
        OUTPUT.write_text(text, encoding="utf-8", newline="\n")
        print(f"Wrote {OUTPUT} ({len(text)} bytes)")


if __name__ == "__main__":
    main()
