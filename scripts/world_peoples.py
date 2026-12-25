"""Peoples of the provinces built from the tables, in the words of data/peoples-2000.json.

data/world-regions.json names the peoples of a province as its sources do, with estimated
percentages. The game counts people by the entries of peoples-2000.json, whose national
shares stand. This module finds the entry for each name and brings both together: every
province adds up, and each people comes close to its national share.
"""
import re

# Names that differ from the entry of the country. "id" for one people, "a b" when the
# name covers several entries, which share it by their national size.
ALIAS = {
    "AFG": {"Pashai": "other_asian", "Aimaq": "tajik", "Nuristanis": "other_asian"},
    "AGO": {"Mbundu": "kimbundu", "Nyaneka-Khumbi": "other_african", "Ganguela": "other_african"},
    "ALB": {"Vlachs": "romanian"},
    "ARE": {"South Asians": "malayali punjabi hindustani bengali", "other Arabs": "egyptian other_mideast palestinian"},
    "ARG": {"Kolla and Diaguita": "bolivian", "Mapuche": "chilean"},
    "AUS": {"Aboriginal Australians": "aboriginal"},
    "AZE": {"Talysh": "other_asian", "Lezgins": "dagestani", "Avars": "dagestani"},
    "BEL": {"French speakers": "walloon", "Dutch speakers": "fleming", "Flemings": "fleming", "Walloons": "walloon", "German speakers": "german"},
    "BEN": {"Goun": "fon", "Bariba": "gurma", "Ditammari": "gurma", "Aja": "fon", "Dendi": "songhai"},
    "BFA": {"Bobo": "malinke", "Bissa": "malinke", "Dagara": "lobi", "Dioula": "malinke"},
    "BGD": {"Santals": "adivasi", "Manipuris": "hill_peoples"},
    "BHR": {"South Asians": "malayali punjabi bengali"},
    "BHS": {"Afro-Bahamians": "afro_caribbean", "Europeans": "white_american"},
    "BLZ": {"Mestizos": "belizean_mestizo", "Creoles": "afro_caribbean"},
    "BOL": {"Chiquitano": "guarani", "Moxeno": "guarani", "Mestizos": "bolivian"},
    "BRN": {"Indigenous peoples": "dayak"},
    "BTN": {"Ngalop": "bhutanese", "Bumthangpa": "bhutanese", "Kheng": "bhutanese"},
    "BWA": {"Kgalagadi": "tswana", "Yeyi": "other_african", "Mbukushu": "other_african", "Herero": "other_african"},
    "CAF": {"Mandja": "gbaya", "Ngbaka": "other_african", "Zande": "azande", "Yakoma": "other_african", "Nzakara": "azande", "Gula": "sudanese_arab", "Runga": "sudanese_arab"},
    "CHE": {"German speakers": "swiss_german", "French speakers": "swiss_french"},
    "CIV": {"Krou": "kru", "Mande": "malinke", "Voltaic": "senufo", "Lobi": "senufo"},
    "CMR": {"Beti": "fang", "Tikar": "bamileke", "Bassa": "bassa_duala", "Widikum": "bamileke", "Bamum": "bamileke", "Duala": "bassa_duala", "Bakweri": "bassa_duala", "Shuwa Arabs": "chadian_arab"},
    "COD": {"Nande": "shi_lega", "Bangala": "ngala", "Lulua": "luba", "Shi": "shi_lega", "Yaka": "pende_yaka", "Mbala": "pende_yaka", "Lunda": "chokwe", "Hema and Lendu": "other_african",
            "Zande": "azande", "Lega": "shi_lega", "Yanzi": "pende_yaka", "Ngbaka": "azande", "Alur": "other_african", "Ngbandi": "azande", "Kuba": "mongo", "Bemba": "luba", "Budu": "azande", "Tutsi": "hutu"},
    "COG": {"Mbochi": "ngala", "Sangha": "other_african"},
    "COL": {"Afro-Colombians": "afro_latin_american", "Nasa and Embera": "amazonian", "Indigenous peoples": "amazonian", "Pijao": "amazonian"},
    "CRI": {"Afro-Costa Ricans": "afro_latin_american", "Bribri": "ngabe_bugle"},
    "CYP": {"Armenians and Maronites": "lebanese armenian"},
    "DJI": {"Issa Somalis": "somali"},
    "DNK": {"Kalaallit": "inuit"},
    "DZA": {"Arabs": "algerian", "Chaoui": "amazigh", "Mozabites": "amazigh"},
    "ECU": {"Mestizos": "ecuadorian", "Kichwa": "quechua", "Montubios": "ecuadorian", "Afro-Ecuadorians": "afro_latin_american", "Shuar": "amazonian"},
    "ERI": {"Saho": "other_african", "Bilen": "other_african", "Kunama": "other_african", "Nara": "other_african", "Hedareb": "beja"},
    "ESP": {n: "spanish" for n in ("Castilians", "Andalusians", "Canarians", "Murcians", "Aragonese", "Extremadurans", "Asturians")} | {"Valencians": "catalan", "Balearic Catalans": "catalan"},
    "ETH": {"Wolayta": "omotic", "Hadiya": "sidama", "Gamo": "omotic", "Agaw": "amhara", "Berta": "other_african", "Nuer": "other_african", "Gumuz": "other_african", "Anuak": "other_african"},
    "FJI": {"iTaukei": "fijian"},
    "GAB": {"Myene": "other_african", "Nzebi": "other_african", "Obamba": "teke", "Kota": "other_african"},
    "GEO": {"Georgians": "georgian", "Mingrelians": "georgian", "Adjarians": "georgian", "Svans": "georgian"},
    "GHA": {"Ga-Adangbe": "ga_dangme", "Mole-Dagbani": "dagomba", "Guan": "akan", "Grusi": "lobi"},
    "GIN": {"Loma": "mende", "Landuma": "susu", "Baga": "susu"},
    "GMB": {"Mandinka": "malinke", "Serahule": "soninke"},
    "GNB": {"Pepel": "other_african", "Mandinka": "malinke", "Mancanha": "manjaco", "Beafada": "malinke", "Bijago": "other_african", "Nalu": "other_african"},
    "GNQ": {"Ndowe": "other_african"},
    "GRC": {"Muslims of Thrace": "turkish", "Slavic speakers": "macedonian", "Vlachs": "greek"},
    "GTM": {"Ladinos": "guatemalan", "K'iche'": "maya", "Mam": "maya", "Q'eqchi'": "maya", "Kaqchikel": "maya", "Ch'orti'": "maya"},
    "GUY": {"Indo-Guyanese": "indo_caribbean", "Afro-Guyanese": "afro_caribbean", "Mixed": "mixed_caribbean", "Amerindians": "amazonian"},
    "HND": {"Mestizos": "honduran", "Miskito": "lenca", "Ch'orti'": "maya"},
    "HRV": {"Istrians": "croat"},
    "IDN": {"Betawi": "malay", "Bantenese": "sundanese", "Dayaks": "eastern_indonesian", "Banjar": "malay", "Makassar": "bugis", "Sasak": "balinese", "Gayo": "acehnese"}
           | {n: "eastern_indonesian" for n in ("Timorese", "Minahasans", "Florenese", "Torajans", "Gorontalo", "Ambonese", "Ternatans", "Butonese")},
    "IRQ": {"Shia Arabs": "iraqi_shia", "Sunni Arabs": "iraqi_sunni"},
    "ISR": {"Arab citizens": "palestinian", "Arabs": "palestinian", "Bedouin": "palestinian"},
    "JOR": {"East Bank Jordanians": "jordanian", "Palestinian Jordanians": "palestinian", "Circassians": "circassian", "Bedouin": "jordanian"},
    "KEN": {"Embu": "meru", "Turkana": "karamojong", "Taita": "mijikenda", "Swahili": "mijikenda", "Teso": "karamojong"},
    "KGZ": {"Dungans": "hui"},
    "KHM": {"Bunong": "mon_khmer_hill", "Jarai": "mon_khmer_hill", "Tampuan": "mon_khmer_hill"},
    "KWT": {"South Asians": "malayali bengali punjabi", "other Arabs": "egyptian other_mideast syrian_arab palestinian"},
    "LAO": {"Tai": "tai_highland", "Phu Tai": "tai_highland"} | {n: "mon_khmer_hill" for n in ("Khmu", "Bru", "Laven", "Katang", "Suay")},
    "LBN": {"Shia": "lebanese", "Maronites": "lebanese", "Sunni": "lebanese", "Greek Orthodox": "lebanese", "Greek Catholics": "lebanese"},
    "LBR": {"Bassa": "kru", "Gio": "dan", "Mano": "dan", "Loma": "mende", "Grebo": "kru", "Krahn": "kru", "Mandingo": "mende", "Gola": "mende"},
    "LBY": {"Arabs": "libyan", "Berbers": "amazigh"},
    "LKA": {"Moors": "moor_sl", "Tamils": "sri_lankan_tamil", "Indian Tamils": "tamil"},
    "MAR": {"Arabs": "moroccan", "Berbers": "amazigh"},
    "MDG": {"Betsileo": "merina", "Tsimihety": "betsimisaraka", "Antankarana": "sakalava", "Tanala": "antandroy", "Sihanaka": "betsimisaraka", "Antaimoro": "betsimisaraka", "Bara": "antandroy", "Vezo": "sakalava", "Antanosy": "antandroy"},
    "MEX": {"Zapotecs": "zapotec_mixtec", "Mixtecs": "zapotec_mixtec", "Otomi": "zapotec_mixtec", "Tzotzil": "maya", "Tzeltal": "maya", "Purepecha": "nahua", "Totonac": "nahua", "Raramuri": "nahua"},
    "MLI": {"Minianka": "senufo", "Khassonke": "malinke", "Bozo": "soninke", "Arabs": "moor"},
    "MNG": {"Khalkha Mongols": "mongol", "Dorvod": "mongol", "Dariganga": "mongol", "Darkhad": "mongol"},
    "MOZ": {"Makhuwa": "makua", "Lomwe": "makua", "Ndau": "shona", "Chuabo": "makua", "Makonde": "yao", "Chopi": "tsonga", "Nyungwe": "sena", "Tswa": "tsonga"},
    "MUS": {"Creoles": "mauritian_creole", "Sino-Mauritians": "chinese"},
    "MWI": {"Lomwe": "makua", "Mang'anja": "chewa", "Tonga": "tumbuka", "Ngonde": "hehe_bena"},
    "MYS": {"Indians": "tamil", "Iban": "dayak", "Kadazan-Dusun": "dayak", "Filipinos and Indonesians": "javanese filipino", "Bajau": "dayak", "Bidayuh": "dayak", "Melanau": "dayak"},
    "NAM": {"Kavango": "ovambo", "Damara": "nama", "Europeans": "afrikaner german", "Coloureds and Basters": "coloured", "Himba": "herero"},
    "NGA": {n: "middle_belt" for n in ("Nupe", "Gbagyi", "Southern Kaduna peoples", "Berom", "Bura", "Igala", "Ebira")} | {"Urhobo": "edo", "Efik": "ibibio", "Ekoi": "ibibio", "Ogoni": "ijaw"},
    "NIC": {"Mestizos": "nicaraguan", "Miskito": "lenca", "Creoles": "afro_latin_american", "Mayangna": "lenca", "Europeans": "nicaraguan"},
    "NLD": {"Surinamese": "afro_caribbean indo_caribbean", "Limburgers": "dutch", "Moroccans": "moroccan"},
    "NPL": {"Bahun-Chhetri": "nepali", "Madhesi": "maithil hindustani", "Rai and Limbu": "magar", "Tamang": "magar", "Gurung": "magar"},
    "NZL": {"Europeans": "new_zealander", "Pacific peoples": "samoan tongan other_oceanian"},
    "OMN": {"South Asians": "malayali bengali punjabi hindustani", "Dhofaris": "omani"},
    "PAN": {"Ngobe-Bugle": "ngabe_bugle", "Afro-Panamanians": "afro_latin_american", "Guna": "ngabe_bugle", "Embera": "ngabe_bugle"},
    "PER": {"Mestizos": "peruvian", "Ashaninka": "amazonian", "Shipibo": "amazonian", "Awajun": "amazonian"},
    "PHL": {"Hiligaynon": "cebuano", "Waray": "cebuano", "Kapampangans": "tagalog", "Lumad": "cebuano", "Pangasinense": "ilocano"},
    "PNG": {"Highlanders": "highlander_png", "Motu and Papuans": "papuan", "Sepik peoples": "north_papuan", "Morobeans": "north_papuan", "Madang peoples": "north_papuan", "New Britain peoples": "tolai", "Manus peoples": "north_papuan"},
    "PRT": {"Madeirans": "portuguese", "Azoreans": "portuguese"},
    "PRY": {"Mestizos": "paraguayan", "Brazilian settlers": "brazilian_white", "Indigenous peoples": "guarani", "Mennonites": "german"},
    "QAT": {"South Asians": "malayali punjabi hindustani", "other Arabs": "egyptian other_mideast"},
    "ROU": {"Turks and Tatars": "tatar turkish", "Lipovans": "ukrainian"},
    "SDN": {"Southerners": "dinka equatorian", "Zaghawa": "fur", "Bari peoples": "equatorian", "Masalit": "fur", "Zande": "equatorian", "Hausa": "fulani", "Shilluk": "acholi", "Luo peoples": "acholi", "Fertit peoples": "equatorian", "Rashaida": "sudanese_arab", "Toposa": "equatorian"},
    "SEN": {"Mandinka": "malinke"},
    "SGP": {"Indians": "tamil"},
    "SLB": {n: "solomon_islander" for n in ("Malaitans", "Guadalcanalese", "New Georgians", "Makirans", "Choiseulese", "Isabel islanders")},
    "SLE": {"Limba": "temne", "Kono": "malinke", "Sherbro": "mende", "Loko": "mende"},
    "SOM": {n: "somali" for n in ("Hawiye", "Darod", "Isaaq", "Rahanweyn", "Dir")} | {"Benadiri": "swahili"},
    "STP": {"Forros and Santomeans": "sao_tomean"},
    "SUR": {"Creoles": "afro_caribbean", "Hindustanis": "indo_caribbean", "Amerindians": "amazonian"},
    "SVK": {"Rusyns": "ukrainian"},
    "SYR": {"Sunni Arabs": "syrian_arab", "Christians": "syrian_arab", "Ismailis": "syrian_arab"},
    "TCD": {"Shuwa Arabs": "chadian_arab", "Maba": "hadjarai", "Hadjerai": "hadjarai", "Mundang": "kirdi", "Tupuri": "kirdi", "Masa": "kirdi", "Kanembu": "kanuri", "Zaghawa": "toubou", "Ngambay": "sara", "Kotoko": "kanuri"},
    "TGO": {"Mina": "ewe", "Moba": "gurma", "Tem": "kabye", "Akposso": "other_african"},
    "THA": {"Central Thais": "thai", "Isan Lao": "isan", "Southern Thais": "thai", "Northern Thais": "thai", "Thai Chinese": "chinese", "Hill peoples": "karen hmong", "Kuy": "khmer", "Mon": "burman"},
    "TTO": {"Indo-Trinidadians": "indo_caribbean", "Afro-Trinidadians": "afro_caribbean", "Mixed": "mixed_caribbean"},
    "TUN": {"Tunisian Arabs": "tunisian", "Berbers": "amazigh"},
    "TWN": {"Hoklo": "taiwanese", "Hakka": "taiwanese", "Indigenous peoples": "taiwanese_indigenous"},
    "TZA": {"Hehe": "hehe_bena", "Bena": "hehe_bena", "Nyakyusa": "hehe_bena", "Makonde": "yao", "Ngoni": "hehe_bena", "Shirazi": "swahili", "Ha": "hutu other_african"}
           | {n: "other_african" for n in ("Zaramo", "Gogo", "Nyaturu", "Luguru", "Zigua", "Iraqw", "Kuria", "Maasai")} | {"Nyamwezi": "sukuma", "Meru": "chagga"},
    "UGA": {"Ganda": "baganda", "Nkole": "banyankole", "Soga": "basoga", "Teso": "karamojong", "Kiga": "banyankole", "Langi": "acholi", "Gisu": "bagisu", "Lugbara": "equatorian", "Toro": "banyankole", "Nyoro": "banyankole", "Konjo": "other_african", "Alur": "acholi", "Samia": "bagisu", "Madi": "equatorian"},
    "URY": {"Afro-Uruguayans": "afro_latin_american"},
    "VEN": {"Pemon": "amazonian", "Yanomami": "amazonian"},
    "VNM": {"Thai": "tai_highland", "Tay": "tai_highland", "Hoa": "chinese"} | {n: "mon_khmer_hill" for n in ("Jarai", "Ede", "Bahnar", "Hre", "Koho")},
    "YEM": {n: "yemeni" for n in ("Northern Zaydis", "Shafii Yemenis", "Tihama Yemenis", "Southern Yemenis", "Hadramis", "Mahra")},
    "ZMB": {"Tonga": "tonga_zm", "Nyanja speakers": "chewa", "Lunda": "chokwe", "Lenje": "tonga_zm", "Kaonde": "chokwe", "Nsenga": "chewa", "Namwanga": "tumbuka", "Ngoni": "chewa", "Lamba": "bemba", "Nkoya": "lozi", "Luvale": "chokwe"},
    "ZWE": {"Ndebele": "ndebele_zw", "Chewa": "other_african", "Europeans": "english"},
}


# Peoples of a remote province that the entry of the whole country leaves out.
EXTRA = {"DNK": {"inuit": 9}}


def words(name):
    name = name.lower().replace("-", " ").replace("_", " ")
    skip = ("and", "other", "peoples", "people", "the", "speakers")
    return frozenset(re.sub(r"(s|ns)$", "", w) for w in re.findall(r"[^\W\d_]+", name) if w not in skip)


def entries(country, name, shares, names):
    """The entries of a country that a name stands for."""
    known = ALIAS.get(country, {}).get(name)
    if known:
        return [i for i in known.split() if i in shares]
    return [i for i in shares if words(name) and words(name) in (words(names[i]), words(i))][:1]


def settle(country, provinces, table):
    """Thousandths of each people in each province, in the order of `provinces`.

    `provinces` holds (thousandths of the country's people, {name: percent})."""
    shares = {r["people"]: r["share"] for r in table["countries"][country]["peoples"]}
    shares |= EXTRA.get(country, {})
    names = {p["id"]: p["name"] for p in table["peoples"]}
    lost = []
    seeds = []
    for _, own in provinces:
        seed = dict.fromkeys(shares, 0.0)
        for name, percent in own.items():
            found = entries(country, name, shares, names)
            if not found:
                lost.append((name, percent))
            whole = sum(shares[i] for i in found)
            for i in found:
                seed[i] += percent * shares[i] / whole
        rest = max(100 - sum(seed.values()), 1)
        silent = {i: shares[i] for i in shares if seed[i] == 0}
        for i, v in silent.items():
            seed[i] = max(rest * v / max(sum(silent.values()), 1) * 0.5, v / 2000)
        seeds.append(seed)
    grid = [{i: v * people for i, v in seed.items()} for (people, _), seed in zip(provinces, seeds)]
    for _ in range(12):
        for i, share in shares.items():
            total = sum(g[i] for g in grid)
            # A people keeps the places it is known for, so its total may miss the mark.
            pull = min(max(share * 100 / total, 0.25), 4) if total else 1
            for g in grid:
                g[i] *= pull
        for g, (people, _) in zip(grid, provinces):
            total = sum(g.values())
            for i in g:
                g[i] *= people * 100 / total
    out = []
    for g, (people, _) in zip(grid, provinces):
        row = {i: round(v * 10 / people) for i, v in g.items()}
        row = {i: v for i, v in sorted(row.items(), key=lambda e: (-e[1], e[0])) if v >= 2}
        row[next(iter(row))] += 1000 - sum(row.values())
        out.append(row)
    return out, lost
