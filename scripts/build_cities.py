#!/usr/bin/env python3
"""Choose the named cities of every province from open gazetteers.

  python3 scripts/build_cities.py --source-dir DIR [--report]
  python3 scripts/build_cities.py --validate

DIR holds the unpacked archives named in SOURCES. Uses only Python's standard library.
Run it again whenever provinces change: data/provinces.json, the kits in
strategy/roster, or data/world-provinces.json when that file exists. Smaller states are
one province under their own code, because older campaigns still play them that way.

Every province gets up to three places: the largest city, a port when it has water for
one, and a works town for whatever the province lives from. Without water it gets a second
town instead, and a national capital that is not the largest city is always there. Places
come from Natural Earth; GeoNames fills provinces where Natural Earth names too few and
corrects figures that describe a whole district. Written file: data/cities.json.
"""
import argparse
import collections
import difflib
import hashlib
import json
import math
import re
import unicodedata
from pathlib import Path

from build_province_borders import ROSTER, added_provinces
from import_country_geometry import inside, records

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "data"
OUT = DATA / "cities.json"
SOURCES = (
    "ne_10m_populated_places.dbf", "ne_10m_ports.dbf", "ne_10m_ports.shp", "ne_10m_coastline.shp", "cities15000.txt",
)
# Places that did not exist on 1 January 2000, and records Natural Earth gives the
# figures of a namesake.
LEFT_OUT = {
    "Naypyidaw", "Naypyitaw", "Amaravati", "Ramciel", "Oyala", "Ciudad de la Paz", "Astana Airport",
    ("BRA.amazonas", "Natal"), ("BRA.amazonas", "Crato"), ("BRA.para", "Vila Velha"),
    ("RUS.tyumen", "Nakhodka"), ("RUS.east_siberia", "Noginsk"), ("PAK.frontier", "Saidu"),
    ("PAK.frontier", "Saidu Sharif"), ("PRK.north_hwanghae", "Pyongsan"), ("PAN", "Bucaramanga"), ("MRT", "Saint-Louis"),
    "Nay Pyi Taw", ("SDN.bahr_al_ghazal", "Winejok"),
}
# Names in English use on 1 January 2000 where the gazetteers give a later one.
IN_2000 = {
    "Nur-Sultan": "Astana", "Kolkata": "Calcutta", "Bengaluru": "Bangalore", "Bangalore": "Bangalore",
    "Mysuru": "Mysore", "Mangaluru": "Mangalore", "Hubballi": "Hubli", "Hubli–Dharwad": "Hubli", "Belagavi": "Belgaum",
    "Ballari": "Bellary", "Kalaburagi": "Gulbarga", "Shivamogga": "Shimoga", "Vijayapura": "Bijapur",
    "Tumakuru": "Tumkur", "Prayagraj": "Allahabad", "Puducherry": "Pondicherry", "Gurugram": "Gurgaon",
    "Dnipro": "Dnipropetrovsk", "Kropyvnytskyi": "Kirovohrad", "Kamianske": "Dniprodzerzhynsk",
    "Chornomorsk": "Illichivsk", "Bakhmut": "Artemivsk", "Gqeberha": "Port Elizabeth",
    "Polokwane": "Pietersburg", "Mbombela": "Nelspruit", "Emalahleni": "Witbank", "eMalahleni": "Witbank",
    "Mthatha": "Umtata", "Kariega": "Uitenhage", "Musina": "Messina", "Makhanda": "Grahamstown",
    "Semey": "Semipalatinsk", "Kyzylorda": "Kyzylorda", "Türkmenabat": "Turkmenabat",
    "Khujand": "Khujand", "Bokhtar": "Kurgan-Tyube", "Qurghonteppa": "Kurgan-Tyube",
    "Xiangyang": "Xiangfan", "Pu'er": "Simao", "Saint-Denis, Réunion": "Saint-Denis",
    "St. Petersburg": "Saint Petersburg", "Malabo": "Malabo", "Ferizaj": "Uroševac", "Pejë": "Peć", "Gjakovë": "Đakovica", "Kryvyi Rih": "Kryvyi Rih", "Odessa": "Odesa",
}
# Better known than what the rules would pick. Each must lie in its province.
# "" leaves a place out, "district" makes the port a quarter of the main city.
CHOSEN = {
    "FRA.nord_picardy": dict(port="Dunkirk"), "FRA.languedoc": dict(port="Sète"), "USA.texas": dict(port="Houston"),
    "NLD": dict(port="Rotterdam", works="Eindhoven"), "ALB": dict(port="Durrës"), "IRN.caspian": dict(port="Bandar-e Anzali"),
    "DEU.schleswig_holstein": dict(port="Lübeck"), "JPN.kansai": dict(port="Kobe", works="Kyoto"), "IRN.hormozgan": dict(port="Qeshm"),
    "EGY.sinai": dict(port="Sharm el-Sheikh"), "CUB.matanzas": dict(port="Cárdenas"), "PAK.northern_areas": dict(main="Gilgit"),
    "SRB": dict(port="", works="Niš", town="Novi Sad"),
    "GBR.north_east": dict(works="Sunderland"), "GBR.north_west": dict(works="Warrington"),
    "GBR.east": dict(main="Norwich", port="Felixstowe", works="Cambridge"),
    "GBR.london": dict(port="district", works=""), "GBR.south_east": dict(port="Portsmouth", works="Reading"),
    "GBR.south_west": dict(works="Swindon"),
    "FRA.normandy": dict(main="Rouen", port="Le Havre", works="Caen"), "FRA.provence": dict(port="Toulon", town="Nice"),
    "FRA.overseas": dict(works="Kourou"),
    "DEU.hamburg": dict(port="district", works=""), "DEU.lower_saxony": dict(port="Wilhelmshaven", works="Wolfsburg"),
    "DEU.rhineland": dict(works="Ludwigshafen am Rhein", town="Koblenz"), "DEU.mecklenburg": dict(port="Stralsund"),
    "DEU.saarland": dict(works="Dillingen"), "DEU.berlin": dict(works="", town=""),
    "USA.chesapeake": dict(works="Norfolk"), "USA.lower_mississippi": dict(port="Baton Rouge"),
    "USA.california": dict(works="San Jose"), "USA.pacific_northwest": dict(works="Everett"),
    "USA.hawaii": dict(port="Hilo", works=""), "USA.new_york": dict(port="district", works="Buffalo"),
    "RUS.northwest": dict(port="Vyborg"), "RUS.kaliningrad": dict(port="Baltiysk"),
    "RUS.north_caucasus": dict(port="Derbent", works="Grozny"), "RUS.volga": dict(works="Tolyatti", town="Samara"),
    "RUS.tatarstan": dict(works="Naberezhnye Chelny", town="Ufa"),
    "RUS.urals": dict(works="Magnitogorsk", town="Chelyabinsk"), "RUS.tyumen": dict(port="", works="Surgut", town="Salekhard"),
    "RUS.west_siberia": dict(works="Novokuznetsk", town="Omsk"), "RUS.east_siberia": dict(port="", works="Norilsk", town="Irkutsk"),
    "RUS.yakutia": dict(port="", works="Mirny", town="Neryungri"),
    "RUS.far_east": dict(port="Petropavlovsk-Kamchatsky", works="Khabarovsk"),
    "CHN.beijing_hebei": dict(port="Tianjin", works="Tangshan"), "CHN.liaoning": dict(works="Anshan"),
    "CHN.jilin_heilongjiang": dict(works="Daqing", town="Changchun"),
    "CHN.shandong": dict(main="Jinan", port="Qingdao", works="Zibo"), "CHN.henan": dict(works="Luoyang", town="Pingdingshan"),
    "CHN.shanghai_jiangsu": dict(port="Nanjing", works="Suzhou"), "CHN.zhejiang": dict(port="Ningbo", works="Wenzhou"),
    "CHN.anhui": dict(works="Ma'anshan", town="Huainan"), "CHN.hunan_jiangxi": dict(works="Xiangtan", town="Nanchang"),
    "CHN.hubei": dict(works="Shiyan", town="Yichang"), "CHN.guangxi": dict(main="Nanning", port="Beihai", works="Liuzhou"),
    "CHN.yunnan_guizhou": dict(works="Liupanshui", town="Kunming"), "CHN.northwest": dict(works="Lanzhou", town="Xining"),
    "CHN.xinjiang": dict(works="Karamay", town="Kashgar"),
    "JPN.tokyo": dict(port="Yokohama", works="Kawasaki"), "JPN.north_kanto": dict(port="Hitachi"),
    "IND.delhi": dict(works="", town=""), "IND.west_bengal": dict(port="Haldia"), "IND.northeast": dict(works="Dibrugarh", town="Imphal"),
    "IND.orissa": dict(works="Rourkela"), "IND.madhya_pradesh": dict(works="Bhilai", town="Bhopal"),
    "IND.maharashtra": dict(port="district"), "IND.tamil_nadu": dict(port="Tuticorin"),
    "BRA.rio": dict(port="Niterói", works="Volta Redonda"), "BRA.minas_gerais": dict(works="Ipatinga", town="Uberlândia"),
    "BRA.espirito_santo": dict(port="district"), "BRA.rio_grande_do_sul": dict(port="Rio Grande", works="Caxias do Sul"),
    "BRA.para": dict(port="Macapá", works="Marabá"),
    "ZAF.western_cape": dict(port="Saldanha", works="George"), "ZAF.northern_cape": dict(port="", works="Kuruman", town="Upington"),
    "ZAF.kwazulu_natal": dict(port="Richards Bay"), "ZAF.gauteng": dict(works="Vereeniging"), "ZAF.mpumalanga": dict(works="Witbank"),
    "SAU.makkah": dict(port="district", town="Mecca"), "SAU.asir": dict(port=""), "SAU.riyadh": dict(works="Al Kharj", town=""),
    "IRN.khuzestan": dict(works="Abadan"), "IRN.bushehr": dict(port="district", works="Yasuj"),
    "CUB.havana_province": dict(port="Nueva Gerona"), "CUB.holguin": dict(port="Puerto Padre", works="Moa"),
    "CUB.havana": dict(port="district", works=""),
    "PRK.south_pyongan": dict(port="district"), "PRK.pyongyang": dict(works=""), "PRK.north_hwanghae": dict(works="Songnim", town="Sariwon"),
    "MMR.yangon": dict(port="district", works=""),
    "CAN.ontario": dict(port="Hamilton", town="Ottawa"), "CAN.manitoba": dict(port="Churchill"),
    "CAN.newfoundland": dict(port="Corner Brook", works="Labrador City"), "CAN.nunavut": dict(port="Rankin Inlet"),
    "EGY.alexandria": dict(port="district"),
    "KOR.gyeonggi": dict(port="Pyeongtaek"), "KOR.south_chungcheong": dict(works="Cheonan"),
    "KOR.south_jeolla": dict(port="Mokpo", works="Yeosu"), "KOR.north_gyeongsang": dict(works="Gumi"),
    "KOR.seoul": dict(works="", town=""), "KOR.incheon": dict(port="district", works=""),
    "TUR.istanbul": dict(port="district", works=""), "TUR.izmir": dict(port="district"), "TUR.cukurova": dict(works="Iskenderun"),
    "UKR.crimea": dict(port="Kerch", town="Simferopol"),
    "ITA.veneto": dict(port="Venice", works="Padua"), "ITA.tuscany": dict(works="Prato"), "ITA.lombardy": dict(works="Brescia"),
    "ITA.lazio": dict(works="Latina"), "ITA.sardinia": dict(port="Olbia", works="Sassari"),
    "PAK.sindh": dict(port="district"), "PAK.balochistan": dict(port="Gwadar"),
    "POL.pomerania": dict(port="Gdynia"), "POL.west_pomerania": dict(port="Świnoujście"),
    "POL.kuyavia": dict(works="Włocławek", town="Toruń"), "POL.lodz": dict(works="Bełchatów"),
    "POL.subcarpathia": dict(works="Stalowa Wola", town="Przemyśl"), "POL.lower_silesia": dict(works="Legnica", town="Opole"),
    "FIN.uusimaa": dict(port="district"),
    "SRB.montenegro": dict(port="Bar"),
    # Smaller states, one province each.
    "ARE": dict(main="Dubai", port="Sharjah", town="Abu Dhabi"), "ARG": dict(works="Rosario"), "CHL": dict(works="Antofagasta"),
    "ESP": dict(works="Bilbao"), "GMB": dict(main="Banjul", port="", works="Brikama"), "IRQ": dict(port="Basra"),
    "KEN": dict(works="Nakuru"), "MAR": dict(port="Tangier"), "MEX": dict(port="Veracruz", works="Monterrey"),
    "MRT": dict(port="Nouadhibou"), "NER": dict(works="Agadez"), "NOR": dict(works="Stavanger"), "OMN": dict(port="Salalah", works="Sohar"),
    "PAN": dict(port="Colón"), "SVN": dict(port="Koper"), "TTO": dict(main="Port of Spain", port="", works="San Fernando"),
}
# Thousands of people where every gazetteer figure is far from the city of 2000.
PEOPLE = {("CHN.hubei", "Shiyan"): 400, ("CHN.xinjiang", "Karamay"): 250, ("PAK.frontier", "Abbottabad"): 110,
          ("PAK.frontier", "Bannu"): 50, ("PAK.azad_kashmir", "Muzaffarabad"): 80, ("PAK.azad_kashmir", "Dhirkot"): 10}
# English names for transcriptions few readers would recognise.
ALIAS = {
    "Al Mahallah al Kubra": "El-Mahalla El-Kubra", "Shubra al Khaymah": "Shubra El-Kheima", "El Mansura": "Mansoura",
    "Chattogram": "Chittagong", "Makkah": "Mecca", "Songnim-ni": "Songnim", "Thoothukudi": "Tuticorin", "Halwan": "Helwan", "Nampho": "Nampo", "Al Kharj": "Al Kharj",
    "Raurkela": "Rourkela", "Maanshan": "Ma'anshan", "Vishakhapatnam": "Visakhapatnam", "Nasik": "Nashik",
    "Al 'Ashir min Ramadan": "10th of Ramadan", "Dumyat": "Damietta", "New York City": "New York", "Mangyshlak": "Aktau",
    "Mahilyow": "Mogilev", "Mitrovicë": "Mitrovica", "Loubomo": "Dolisie", "Qal at Bishah": "Bisha", "Yanbu al Bahr": "Yanbu", "New Mirpur City": "Mirpur",
}
CITY = {"Quebec City", "Kuwait City", "Panama City", "Mexico City", "Guatemala City", "Belize City"}
OWN_ALPHABET = {"TR", "RO", "LV", "LT", "PL", "VN", "AZ", "TM"}
LOOKS = {
    "north_america": ["USA", "CAN"], "latin_america": ["BRA", "CUB"], "africa": ["ZAF"],
    "middle_east": ["SAU", "IRN", "TUR", "EGY"], "south_asia": ["IND", "PAK"], "southeast_asia": ["MMR"],
    "east_asia": ["CHN", "JPN", "PRK", "KOR"], "eurasia": ["RUS", "UKR"],
    "europe": ["GBR", "FRA", "DEU", "ITA", "POL", "FIN"],
}
# Land the gazetteers file under a code of its own.
PART_OF = {"ALD": "FIN", "KOS": "SRB", "MNE": "SRB", "SDS": "SDN", "SOL": "SOM", "CYN": "CYP", "KAB": "KAZ", "GRL": "DNK"}
# Codes GeoNames gives to land that belonged to another state in 2000. Only provinces ask:
# a smaller state under its own code keeps the places it had.
ISO_PART_OF = {"SDN": "SS", "SRB": "XK"}
# Provinces of small islands and valleys whose towns are below the size of both gazetteers:
# record in GeoNames cities500, name, longitude, latitude, thousands of people today.
SMALL_TOWNS = {
    "BHS.the_out_islands": [(3572349, "George Town", -75.78665, 23.51616, 7.3), (3571913, "Marsh Harbour", -77.0636, 26.54124, 5.3)],
    "BTN.the_eastern_valleys": [(1337388, "Samdrup Jongkhar", 91.50519, 26.80069, 9.3), (1252514, "Mongar", 91.23963, 27.27471, 3.0)],
    "MLT.gozo": [(2562619, "Victoria", 14.24118, 36.04473, 6.6)],
    "MUS.rodrigues": [(1545752, "Port Mathurin", 63.41667, -19.68333, 8.4)],
    "SLB.malaita_and_the_east": [(2109701, "Auki", 160.69778, -8.76778, 7.0)],
    "SLB.the_western_islands": [(2108857, "Gizo", 156.84186, -8.10303, 7.2), (2104863, "Noro", 157.19978, -8.22274, 7.2)],
}
KINDS = ("main", "port", "works", "town")


def text(value):
    return re.sub(r"\s+", " ", str(value).replace("\0", "")).strip()


def number(value):
    try:
        return float(text(value) or 0)
    except ValueError:
        return 0.0


def kilometres(a, b):
    dx = abs(a[0] - b[0])
    dx = min(dx, 360 - dx) * math.cos(math.radians((a[1] + b[1]) / 2))
    return 111.2 * math.hypot(dx, a[1] - b[1])


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def spoken(name):
    """One plain English name."""
    name = text(name)
    name = re.sub(r"\s*\(.*?\)", "", name).split("/")[0]
    name = re.sub(r"^Ft\. ", "Fort ", name)
    name = re.sub(r"^St\.-", "Saint-", name)
    name = re.sub(r"[’`ʻ‘]", "'", name)
    if "," in name and not name.startswith("Washington"):
        name = name.split(",")[0]
    name = ALIAS.get(name.replace("İ", "I"), name.replace("İ", "I"))
    return IN_2000.get(name, name)


def plain(name):
    return "".join(c for c in unicodedata.normalize("NFD", name) if not unicodedata.combining(c)).replace("İ", "I")


def english(row):
    """The English label, unless it names a district or some other place."""
    own, label = text(row["name"]), text(row["name_en"])
    odd = re.search(r"\b(governorate|Governorate|Township|County|District|Town|City|Region|Province|Regency|Municipality)$", label)
    if odd and not own.endswith(odd[1]) and label not in CITY:
        label = ""
    known = {plain(n).lower() for n in (own, text(row["nameascii"]), text(row["namealt"]))}
    near = max(difflib.SequenceMatcher(None, plain(label).lower(), n).ratio() for n in known) if label else 0
    trusted = near >= 0.5 or label in IN_2000.values() or label in IN_2000
    label = label if label and trusted and len(label) < 26 else own
    return plain(label) if text(row["adm0_a3"]) == "JPN" else label


def points(raw):
    """Points of a shapefile of points, in the order of its table."""
    import struct
    at, out = 100, []
    while at < len(raw):
        _, words = struct.unpack_from(">ii", raw, at)
        out.append(struct.unpack_from("<dd", raw, at + 12))
        at += 8 + words * 2
    return out


def shore(raw):
    """Coastline points on a coarse grid, for nearest-water questions."""
    import struct
    grid = collections.defaultdict(list)
    at = 100
    while at < len(raw):
        _, words = struct.unpack_from(">ii", raw, at)
        parts, count = struct.unpack_from("<ii", raw, at + 8 + 36)
        values = struct.unpack_from("<" + "d" * (2 * count), raw, at + 8 + 44 + 4 * parts)
        for i in range(count):
            x, y = values[2 * i], values[2 * i + 1]
            grid[math.floor(x), math.floor(y)].append((x, y))
        at += 8 + words * 2
    return grid


def to_sea(grid, at):
    """Kilometres to the coast and the compass bearing of it."""
    best = (9e9, 0)
    for i in (-1, 0, 1):
        for j in (-1, 0, 1):
            for p in grid.get((math.floor(at[0]) + i, math.floor(at[1]) + j), ()):
                far = kilometres(at, p)
                if far < best[0]:
                    dx = (p[0] - at[0]) * math.cos(math.radians(at[1]))
                    best = (far, round(math.degrees(math.atan2(dx, p[1] - at[1]))) % 360)
    return best


def open_water(atlas):
    """Where a harbour should look: towards the most water near by, on the outlines the
    map draws. Lagoons and creeks lose against the open sea."""
    land = [[(part["bounds"], part["rings"])] for c in atlas["countries"] for part in c["lods"][2]]
    land = [part[0] for part in land]
    turns, step, reach = 16, 2.5, 45

    def look(at):
        spread = math.cos(math.radians(at[1]))
        w, h = reach / 111.2 / max(spread, 0.2), reach / 111.2
        near = [rings for b, rings in land
                if b[0] <= at[0] + w and b[2] >= at[0] - w and b[1] <= at[1] + h and b[3] >= at[1] - h]

        def wet(bearing, far):
            a = math.radians(bearing)
            p = (at[0] + math.sin(a) * far / 111.2 / max(spread, 0.2), at[1] + math.cos(a) * far / 111.2)
            return not any(sum(inside(ring, p) for ring in rings) % 2 for rings in near)

        rays = []
        for k in range(turns):
            line = [wet(k * 360 / turns, i * step) for i in range(int(reach / step) + 1)]
            # Two wet steps in a row are water, one is a pond or a gap between outlines.
            first = next((i for i in range(len(line) - 1) if line[i] and line[i + 1]), None)
            rays.append((sum(line) * step, None if first is None else first * step))
        best = None
        for k, (_, first) in enumerate(rays):
            if first is None:
                continue
            around = sum(rays[(k + d) % turns][0] * w for d, w in ((-2, 1), (-1, 2), (0, 3), (1, 2), (2, 1))) / 9
            score = around - first * 1.2
            if best is None or score > best[0]:
                best = (score, round(k * 360 / turns), first)
        return best and best[1:]
    return look


def places(source, atlas):
    """Every candidate, with what is known about its size in 2000 in thousands."""
    positions = {c["id"]: c["position"] for c in atlas["cities"]}
    owners = {c["id"]: c["code"] for c in atlas["countries"]}
    filed = {c["id"]: owners[c["country"]] for c in atlas["cities"]}
    holder = {c["id"]: PART_OF.get(owners[c["country"]], owners[c["country"]]) for c in atlas["cities"]}
    known, second, codes = {}, [], collections.defaultdict(collections.Counter)
    for line in (source / "cities15000.txt").read_text(encoding="utf-8").splitlines():
        f = line.split("\t")
        if f[7] in ("PPLX", "PPLH", "PPLW", "PPLQ") or not int(f[14] or 0):
            continue
        known[f[0]] = int(f[14]) / 1000
        name = f[1] if f[8] in OWN_ALPHABET or not re.search("[Ḁ-ỿāīūĀĪŪŏŭŎŬşţŞŢ’‘‘]", f[1]) else f[2]
        name = f[2] if f[8] == "JP" else re.sub(r"-(si|up|ŭp|dong)$", "", name)
        second.append(dict(id=f"gn:{f[0]}", name=spoken(name), iso=f[8], at=(float(f[5]), float(f[4])), people=int(f[14]) / 1000,
                           estimate=True, capital=f[7] == "PPLC", code=None))
    first = []
    for row in records((source / "ne_10m_populated_places.dbf").read_bytes(), "utf-8"):
        id = text(row["ne_id"])
        if id not in positions:
            continue
        people, estimate = number(row["pop2000"]), False
        if not people:
            estimate = True
            high, low = number(row["pop_max"]) / 1000, number(row["pop_min"]) / 1000
            people = math.sqrt(high * low) if low * 10 > high else high
            today = known.get(text(row["geonamesid"]))
            if today:
                people = min(people, today * 1.6)
        codes[filed[id]][text(row["iso_a2"])] += 1
        first.append(dict(id=f"ne:{id}", name=spoken(english(row)), at=tuple(positions[id]), people=people, estimate=estimate,
                          capital=text(row["featurecla"]) == "Admin-0 capital", code=holder[id],
                          plain=text(row["name"])))
    # The code most records of a country carry; a few border places carry another.
    usual = collections.defaultdict(set)
    for code, n in codes.items():
        usual[PART_OF.get(code, code)].add(max(sorted(n), key=n.get))
    return first, second, usual


def regions():
    """Every province: id, country, thousands of people, coast or None, industries, polygons."""
    pack = json.loads((DATA / "initial-2000-grand-strategy.json").read_text(encoding="utf-8"))
    people = {c["id"]: c["population"] / 1000 for c in pack["countries"]}
    world = DATA / "world-2000.json"
    states = json.loads((DATA / "cities-states.json").read_text(encoding="utf-8"))["people"]
    if world.exists():
        lands = json.loads((DATA / "population-2000.json").read_text(encoding="utf-8"))["countries"]
        for c in json.loads(world.read_text(encoding="utf-8"))["countries"]:
            people[c["code"], "world"] = lands[c["code"]]["people"] / 1000
    outlines = {}
    files = [DATA / "administrative-references-10m.json", *sorted((DATA / "playable").glob("*.json"))]
    for file in files:
        for d in json.loads(file.read_text(encoding="utf-8"))["subdivisions"]:
            outlines[d["id"]] = d["polygons"]
    out = []
    for p in json.loads((DATA / "provinces.json").read_text(encoding="utf-8"))["provinces"]:
        out.append((p["id"], p["country"], p["people"], p["port"], p["specialities"], p["divisions"]))
    lands = {id: divisions for _, id, divisions in added_provinces()}
    for kit in sorted(ROSTER.glob("*/mod.rs")):
        body = kit.read_text(encoding="utf-8")
        code = re.search(r'code: "([A-Z]{3})"', body)
        if not code:
            continue
        code = code[1]
        people[code] = int(re.search(r"population: ([\d_]+)", body)[1].replace("_", "")) / 1000
        for m in re.finditer(r'\bprovince\(\s*"(\w+)",\s*"[^"]+",\s*(\d+),\s*\d+,\s*\d+,\s*\d+,\s*(true|false),\s*\[[^\]]*\],\s*&\[([^\]]*)\]', body):
            id = f"{code}.{m[1]}"
            out.append((id, code, int(m[2]), m[3] == "true", [g.lower() for g in re.findall(r"\w+", m[4])], lands[id]))
    world = DATA / "world-provinces.json"
    if world.exists():
        for p in json.loads(world.read_text(encoding="utf-8"))["provinces"]:
            out.append((p["id"], p["country"], p["people"], p["coast"], p.get("specialities", []), [p["division"]]))
    rows = [(id, code, people.get((code, "world"), people.get(code)) * share / 1000, port, goods, [g for d in made for g in outlines[d]])
            for id, code, share, port, goods, made in out]
    look = {c: k for k, v in LOOKS.items() for c in v}
    text_ = (ROSTER.parent / "provinces/table.rs").read_text(encoding="utf-8")
    inland = set(re.findall(r'"([A-Z]{3})"', re.search(r"const INLAND.*?;\n", text_, re.S)[0] + re.search(r"const INLAND.*?\];", text_, re.S)[0]))
    for m in pack["strategy"]["minors"]:
        rows.append((m["code"], m["code"], people.get(m["code"], states.get(m["code"], 0)), m["code"] not in inland, [], None))
        look.setdefault(m["code"], {"caribbean": "latin_america", "north_africa": "middle_east"}.get(m["region"], m["region"]))
    return rows, look


def within(polygons, at):
    return any(inside(p[0], at) and not any(inside(h, at) for h in p[1:]) for p in polygons)


def settle(rows, first, second, codes):
    """Which places lie in which province. Harbour towns may stand just off a drawn coast."""
    boxes = []
    for id, code, *_, polygons in rows:
        if polygons:
            xs = [x for p in polygons for x, _ in p[0]]
            ys = [y for p in polygons for _, y in p[0]]
            boxes.append((id, code, min(xs), min(ys), max(xs), max(ys), polygons))
    home = collections.defaultdict(list)
    step = 0.05
    around = [(0, 0), *((step * i, step * j) for i in (-1, 0, 1) for j in (-1, 0, 1) if i or j)]
    for c in first + second:
        x, y = c["at"]
        near = [b for b in boxes if b[2] - step <= x <= b[4] + step and b[3] - step <= y <= b[5] + step
                and (c["code"] == b[1] if c["code"] else c["iso"] in codes[b[1]] or c["iso"] == ISO_PART_OF.get(b[1]))]
        for dx, dy in around:
            found = next((b for b in near if within(b[6], (x + dx, y + dy))), None)
            if found:
                home[found[0]].append(c)
                break
    for id, towns in SMALL_TOWNS.items():
        for record, name, x, y, people in towns:
            home[id].append(dict(id=f"gn:{record}", name=name, iso="", at=(x, y), people=people, estimate=True, capital=False, code=None))
    return home


def choose(row, first, second, codes, home, harbours, grid, missing):
    id, code, total, port, goods, polygons = row
    if polygons is None:
        near = [c for c in first if c["code"] == code]
        fill = [c for c in second if c["iso"] in codes[code]]
    else:
        near = [c for c in home[id] if c["code"]]
        fill = [c for c in home[id] if not c["code"]]
    kept = lambda c: c["name"] not in LEFT_OUT and (id, c["name"]) not in LEFT_OUT and (id, c.get("plain")) not in LEFT_OUT
    near = sorted(filter(kept, near), key=lambda c: (-c["people"], c["id"]))
    fill = sorted(filter(kept, fill), key=lambda c: (-c["people"], c["id"]))
    twice = set()
    near = [c for c in near if not (c["name"] in twice or twice.add(c["name"]))]
    everyone = near + [c for c in fill if all(kilometres(c["at"], n["at"]) > 12 and c["name"] != n["name"] for n in near)]
    everyone = [dict(c, people=PEOPLE[id, c["name"]], estimate=True) if (id, c["name"]) in PEOPLE else c for c in everyone]
    if not everyone:
        return []
    wish = CHOSEN.get(id, {})

    def named(kind):
        if wish.get(kind, "") in ("", "district"):
            return None
        found = [c for c in everyone if c["name"] == wish[kind]]
        if not found:
            close = difflib.get_close_matches(wish[kind], [c["name"] for c in everyone], 3, 0.4)
            missing.append(f"{id} has no {wish[kind]}: {close}")
            return None
        return found[0]
    main = named("main") or everyone[0]
    if fill and near and fill[0]["people"] > 3 * main["people"] and "main" not in wish:
        main = next((c for c in everyone if c["id"] == fill[0]["id"]), main)
    hubs = [("main", main)]
    clear = lambda c, least: all(kilometres(c["at"], h["at"]) >= least for _, h in hubs)
    if port and wish.get("port") != "":
        def rank(c):
            pier = min((r for at, r in harbours if kilometres(at, c["at"]) < 12), default=None)
            if pier is None and to_sea(grid, c["at"])[0] > 8:
                return 0
            return c["people"] * (1 if pier is None else 6 - min(pier, 8) / 2)
        others = [c for c in everyone if clear(c, 40) and c["people"] >= 15] if "port" not in wish else []
        best = named("port") or max(others, key=rank, default=None)
        if best and (rank(best) > 0 or "port" in wish):
            hubs.append(("port", best))
        elif wish.get("port") == "district" or to_sea(grid, main["at"])[0] < 25:
            quarter = f"{main['name']} Harbour" if main["name"].startswith("Port ") else f"Port of {main['name']}"
            hubs.append(("port", dict(main, name=quarter, people=main["people"] / 12, district=True)))
    least = 5 if total < 2000 else 15
    seat = next((c for c in everyone if c["capital"] and clear(c, 25)), None)
    town = named("town") or (seat if "town" not in wish else None)
    if town:
        hubs.append(("town", town))
    for kind in ("works", "town"):
        if len(hubs) == 3 or any(k == kind for k, _ in hubs) or wish.get(kind) == "":
            continue
        # A second town is for provinces without a port.
        if kind == "town" and any(k == "port" for k, _ in hubs):
            continue
        rest = [c for c in everyone if clear(c, 22) and c["people"] >= least]
        found = named(kind) or (rest[0] if rest else None)
        if found:
            hubs.append((kind, found))
    return hubs


def build(source, report):
    atlas = json.loads((DATA / "map-atlas/atlas.json").read_text(encoding="utf-8"))
    first, second, codes = places(source, atlas)
    ports = records((source / "ne_10m_ports.dbf").read_bytes(), "utf-8")
    harbours = [(at, number(p["scalerank"])) for p, at in zip(ports, points((source / "ne_10m_ports.shp").read_bytes()))]
    grid = shore((source / "ne_10m_coastline.shp").read_bytes())
    rows, look = regions()
    home = settle(rows, first, second, codes)
    lines, count, missing = [], collections.Counter(), []
    look_out = open_water(atlas)
    for row in rows:
        id, code, total = row[:3]
        hubs = choose(row, first, second, codes, home, harbours, grid, missing)
        if not hubs:
            print(f"{id}: nothing found")
            continue
        # A city region can reach past its province; what counts here must live in it.
        room = 0.8 * total / max(sum(c["people"] for _, c in hubs), 0.001)
        out = []
        for kind, c in hubs:
            far = to_sea(grid, c["at"])[0]
            hub = dict(kind=kind, name=c["name"], at=[round(c["at"][0] * 1000), round(c["at"][1] * 1000)],
                       people=max(1, round(c["people"] * min(room, 1))), source=c["id"])
            if c["estimate"] or room < 1 or c.get("district"):
                hub["estimate"] = True
            water = look_out(c["at"]) if far < 25 else None
            if water:
                hub["sea"], hub["shore"] = water[0], round(water[1])
            out.append(hub)
            count[kind] += 1
        lines.append(json.dumps(dict(province=id, look=look.get(code, "europe"), people=max(1, round(total)), hubs=out),
                                ensure_ascii=False, separators=(",", ":")))
        if report:
            print(f"{id} ({total / 1000:.1f}m):", "; ".join(f"{h['kind']} {h['name']} {h['people']}{'~' if 'estimate' in h else ''}" for h in out))
    if missing:
        raise ValueError("\n".join(missing))
    head = dict(note=(
        "Named cities of every province, chosen by scripts/build_cities.py. `people` are thousands of inhabitants around the "
        "start of 2000: UN urban agglomerations as given by Natural Earth, or an estimate where marked. `at` is thousandths "
        "of a degree. `sea` is the bearing of the most open water near by and `shore` the way to it in kilometres."),
        source=dict(
            natural_earth="Natural Earth 1:10m populated places v5.1.2, ports and coastline, public domain, https://www.naturalearthdata.com",
            geonames="GeoNames cities15000, CC BY 4.0, https://www.geonames.org",
            sha256={name: digest(source / name) for name in SOURCES}))
    body = json.dumps(head, ensure_ascii=False, separators=(",", ":"))[:-1]
    OUT.write_text(body + ',"provinces":[\n' + ",\n".join(lines) + "\n]}\n", encoding="utf-8")
    validate()
    print(dict(count), "from GeoNames:", OUT.read_text(encoding="utf-8").count('"gn:'))


def validate():
    table = json.loads(OUT.read_text(encoding="utf-8"))
    seen = set()
    for p in table["provinces"]:
        kinds = [h["kind"] for h in p["hubs"]]
        if p["province"] in seen or not 1 <= len(kinds) <= 3 or kinds[0] != "main" or len(set(kinds)) != len(kinds):
            raise ValueError(f"{p['province']}: wrong set of cities")
        seen.add(p["province"])
        if any(k not in KINDS for k in kinds) or sum(h["people"] for h in p["hubs"]) > max(3, p["people"]):
            raise ValueError(f"{p['province']}: more city people than people")
        for h in p["hubs"]:
            x, y = h["at"]
            if not (h["name"] and len(h["name"]) <= 32 and abs(x) <= 180_000 and abs(y) <= 90_000):
                raise ValueError(f"{p['province']}: {h['name']}")
            if p["province"].startswith("RUS") and 32_300 <= x <= 36_500 and 44_200 <= y <= 46_300:
                raise ValueError("Crimean cities belong to Ukraine")
    print(f"Cities OK: {sum(len(p['hubs']) for p in table['provinces'])} in {len(seen)} provinces")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--source-dir", type=Path)
    parser.add_argument("--report", action="store_true")
    parser.add_argument("--validate", action="store_true")
    args = parser.parse_args()
    if args.validate:
        validate()
    elif args.source_dir:
        build(args.source_dir, args.report)
    else:
        parser.error("--source-dir is required")


if __name__ == "__main__":
    main()
