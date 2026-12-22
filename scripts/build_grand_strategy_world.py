#!/usr/bin/env python3
"""Build the rules-42 grand-strategy campaign from the rules-38 starter.

Every number here is an authored gameplay approximation: force points, relation
scores, regional weights, leanings, agenda effects and event outcomes are design
values, not historical measurements. Dated events reference well-known occasions
only as prompts; their options and consequences are fictional game choices.
"""
import argparse
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "data/initial-2000-business-finance.json"
TARGET = ROOT / "data/initial-2000-grand-strategy.json"


def fx(text):
    """'approval:4 income:10@365 opinion:15>USA' -> effect records."""
    result = []
    for token in text.split():
        kind, rest = token.split(":", 1)
        target = days = None
        if ">" in rest:
            rest, target = rest.split(">")
        if "@" in rest:
            rest, days = rest.split("@")
        effect = {"kind": kind, "amount": int(rest)}
        if days:
            effect["days"] = int(days)
        if target:
            effect["target"] = target
        result.append(effect)
    return result


# code, colour, army, navy, air, nuclear, envoys, prestige, assertiveness, land neighbours, trait, trait text, trait effects
NATIONS = [
    ("GBR", (176, 58, 72), 34, 48, 40, 1, 4, 62, 30, "", "Commonwealth Network", "Old ties and a global diplomatic service.", "envoy_effect:20"),
    ("USA", (58, 102, 168), 90, 130, 120, 1, 5, 80, 45, "", "Sole Superpower", "Unmatched reach, watched by everyone.", "influence_gain:20 combat:5"),
    ("FRA", (66, 88, 196), 40, 42, 42, 1, 4, 60, 30, "DEU", "Independent Voice", "A diplomatic tradition that answers to no bloc.", "influence_gain:20"),
    ("DEU", (120, 124, 130), 42, 20, 36, 0, 4, 52, 10, "FRA", "Export Champion", "Industry sells where diplomats open doors.", "income:12"),
    ("RUS", (74, 138, 92), 100, 60, 72, 1, 4, 55, 50, "CHN PRK", "Strategic Depth", "Space, winter and stubbornness.", "combat:12"),
    ("CHN", (196, 88, 52), 125, 40, 62, 1, 4, 50, 35, "RUS IND MMR PRK", "Rising Giant", "Each year the balance shifts a little.", "income:16"),
    ("IND", (214, 146, 62), 92, 28, 46, 1, 3, 42, 25, "CHN MMR", "Non-Aligned Tradition", "Friend to many, client of none.", "envoy_effect:15"),
    ("JPN", (206, 116, 140), 26, 44, 36, 0, 4, 50, 8, "", "Technology Leader", "Precision industry lowers equipment costs.", "procurement:15"),
    ("BRA", (92, 166, 84), 28, 16, 18, 0, 3, 36, 12, "", "Voice of the South", "Regional weight with global ambitions.", "envoy_effect:15"),
    ("ZAF", (158, 142, 66), 14, 6, 10, 0, 3, 44, 10, "", "Moral Authority", "The transition still commands respect.", "influence_gain:25"),
    ("SAU", (64, 122, 96), 22, 9, 32, 0, 3, 40, 25, "", "Swing Producer", "The world listens when the taps move.", "income:20"),
    ("IRN", (96, 154, 148), 48, 9, 16, 0, 3, 32, 45, "", "Revolutionary Networks", "Friends in many capitals, few of them official.", "envoy_effect:20"),
    ("CUB", (120, 88, 160), 12, 3, 5, 0, 3, 34, 12, "", "Medical Diplomacy", "Doctors travel further than armies.", "envoy_effect:25"),
    ("PRK", (138, 52, 52), 74, 10, 18, 0, 2, 14, 55, "CHN RUS", "Fortress State", "Everything for the army.", "combat:15"),
    ("MMR", (150, 120, 90), 24, 3, 5, 0, 2, 14, 25, "CHN IND", "Garrison Economy", "Soldiers are cheap when they run the state.", "procurement:30"),
]

RELATIONS = """
USA GBR 75 alliance,trade|USA FRA 50 alliance,trade|USA DEU 58 alliance,trade|USA JPN 62 alliance,trade
GBR FRA 48 alliance,trade|GBR DEU 50 alliance,trade|FRA DEU 66 alliance,trade|GBR JPN 40 trade
FRA JPN 34|DEU JPN 40 trade|USA RUS 4|USA CHN -8|USA IND 14|USA BRA 34 trade|USA ZAF 32
USA SAU 46 trade|USA IRN -55 sanctions|USA CUB -62 sanctions|USA PRK -65 sanctions|USA MMR -35 sanctions
GBR RUS 6|GBR CHN 12|GBR IND 38 trade|GBR ZAF 42 trade|GBR SAU 34 trade|GBR IRN -22|GBR CUB -4|GBR PRK -40|GBR MMR -30 sanctions
FRA RUS 16|FRA CHN 18|FRA IND 22|FRA BRA 24|FRA SAU 22|FRA IRN -6|FRA CUB 6|FRA PRK -30
DEU RUS 20|DEU CHN 20|DEU BRA 24|DEU IRN 0|DEU PRK -26
RUS CHN 36 nonaggression|RUS IND 52 nonaggression,trade|RUS JPN -8|RUS IRN 30|RUS CUB 26|RUS PRK 24|RUS SAU -6
CHN IND -14|CHN JPN -10|CHN PRK 52 alliance|CHN MMR 44 trade|CHN IRN 24|CHN CUB 34|CHN BRA 16
IND JPN 18|IND MMR 10|IND IRN 14|IND ZAF 32|IND BRA 18|JPN PRK -58|JPN SAU 22|JPN BRA 24
BRA ZAF 26|BRA CUB 16|ZAF CUB 40|SAU IRN -26|IRN CUB 22|IRN PRK 18|CUB PRK 26|MMR PRK 4|MMR JPN 8|FRA ZAF 24|DEU ZAF 26|DEU IND 22|DEU SAU 16
"""

REGIONS = {
    "europe": "Europe", "eurasia": "Post-Soviet Eurasia", "middle_east": "Middle East",
    "north_africa": "North Africa", "africa": "Sub-Saharan Africa", "south_asia": "South Asia",
    "southeast_asia": "Southeast Asia", "east_asia": "East Asia", "oceania": "Oceania",
    "north_america": "North America", "latin_america": "Latin America", "caribbean": "Caribbean",
}

# code name weight stability leanings
MINORS = {
"europe": """ITA Italy 9 80 USA:34,FRA:20,DEU:22|ESP Spain 7 82 FRA:26,USA:22,DEU:18|NLD Netherlands 6 90 DEU:28,USA:26,GBR:20|BEL Belgium 5 86 FRA:34,DEU:24|CHE Switzerland 5 94 DEU:20,FRA:16|SWE Sweden 5 92 DEU:20,GBR:14|NOR Norway 5 94 GBR:26,USA:30|DNK Denmark 4 92 DEU:24,USA:24,GBR:18|FIN Finland 4 92 DEU:18,RUS:12|AUT Austria 4 90 DEU:44|PRT Portugal 4 84 GBR:22,FRA:16|GRC Greece 4 72 USA:20,FRA:18,RUS:10|IRL Ireland 4 88 GBR:30,USA:28|POL Poland 6 74 DEU:28,USA:36,RUS:4|CZE Czechia 4 80 DEU:38,USA:20|HUN Hungary 4 78 DEU:32,USA:16|SVK Slovakia 3 72 DEU:26,RUS:8|ROU Romania 4 58 DEU:18,FRA:20,USA:14|BGR Bulgaria 3 58 DEU:16,RUS:18|SRB Yugoslavia 3 30 RUS:38,CHN:8|HRV Croatia 3 66 DEU:38|SVN Slovenia 2 84 DEU:34|BIH Bosnia_and_Herzegovina 2 32 USA:24,DEU:16|MKD Macedonia 2 46 USA:16,DEU:12|ALB Albania 2 40 USA:22|EST Estonia 2 78 DEU:16,USA:22,RUS:6|LVA Latvia 2 72 DEU:16,USA:20,RUS:10|LTU Lithuania 2 74 DEU:16,USA:22,RUS:8|ISL Iceland 1 94 USA:28,GBR:14|LUX Luxembourg 2 94 FRA:28,DEU:30|CYP Cyprus 1 62 GBR:26,RUS:14|MLT Malta 1 86 GBR:22""",
"eurasia": """UKR Ukraine 7 52 RUS:44,USA:18,DEU:14|BLR Belarus 4 60 RUS:72|KAZ Kazakhstan 5 64 RUS:62,CHN:16|UZB Uzbekistan 3 52 RUS:42,CHN:10,USA:8|TKM Turkmenistan 2 56 RUS:34,IRN:18|KGZ Kyrgyzstan 1 44 RUS:52,CHN:16|TJK Tajikistan 1 32 RUS:60,IRN:14|AZE Azerbaijan 3 54 RUS:28,USA:18,GBR:14|ARM Armenia 1 50 RUS:62,IRN:10|GEO Georgia 1 32 RUS:28,USA:26|MDA Moldova 1 42 RUS:38,DEU:8|MNG Mongolia 1 68 RUS:28,CHN:28,PRK:10""",
"middle_east": """TUR Turkey 7 58 USA:42,DEU:20|ISR Israel 5 62 USA:72|IRQ Iraq 5 38 RUS:18,FRA:14|SYR Syria 3 54 RUS:34,IRN:32,PRK:6|JOR Jordan 2 62 USA:42,SAU:16|LBN Lebanon 2 36 FRA:26,IRN:24,SAU:16|KWT Kuwait 4 76 USA:50,SAU:24|ARE United_Arab_Emirates 5 84 SAU:32,GBR:20,USA:24|QAT Qatar 3 82 USA:26,SAU:20|BHR Bahrain 2 66 SAU:62,USA:20|OMN Oman 3 78 GBR:36,SAU:18|YEM Yemen 2 34 SAU:36|AFG Afghanistan 1 12 SAU:12,IRN:8""",
"north_africa": """EGY Egypt 6 58 USA:40,SAU:20|LBY Libya 4 58 RUS:16,CUB:4|DZA Algeria 4 38 FRA:26,RUS:22|MAR Morocco 3 64 FRA:42,USA:16|TUN Tunisia 2 68 FRA:40|SDN Sudan 2 26 CHN:20,IRN:12|MRT Mauritania 1 46 FRA:28""",
"africa": """NGA Nigeria 5 42 GBR:28,USA:18,ZAF:12|ETH Ethiopia 2 36 USA:14|KEN Kenya 3 50 GBR:32,USA:16|TZA Tanzania 2 60 GBR:16,CHN:16|UGA Uganda 1 46 GBR:24|GHA Ghana 2 66 GBR:26|CIV Côte_d'Ivoire 2 34 FRA:54|SEN Senegal 1 68 FRA:52|CMR Cameroon 2 54 FRA:42|GAB Gabon 2 64 FRA:62|COG Congo 1 34 FRA:36|COD DR_Congo 3 12 ZAF:12,FRA:10|AGO Angola 3 18 CUB:20,RUS:14,ZAF:8|MOZ Mozambique 1 50 ZAF:46|ZMB Zambia 1 54 ZAF:28,GBR:18|ZWE Zimbabwe 2 38 ZAF:32,GBR:4,CHN:10|BWA Botswana 1 86 ZAF:50,GBR:16|NAM Namibia 1 76 ZAF:56,DEU:14|MWI Malawi 1 58 ZAF:22,GBR:20|MDG Madagascar 1 52 FRA:36|MLI Mali 1 56 FRA:40|BFA Burkina_Faso 1 56 FRA:38|NER Niger 1 44 FRA:46|TCD Chad 1 30 FRA:50|CAF Central_African_Republic 1 26 FRA:52|BEN Benin 1 64 FRA:38|TGO Togo 1 48 FRA:42|GIN Guinea 1 42 FRA:22|GNB Guinea-Bissau 1 22 FRA:12|SLE Sierra_Leone 1 14 GBR:42|LBR Liberia 1 14 USA:28|GMB Gambia 1 56 GBR:22|SOM Somalia 1 6 SAU:8|ERI Eritrea 1 30 SAU:10|DJI Djibouti 1 56 FRA:62|RWA Rwanda 1 38 USA:14,FRA:4|BDI Burundi 1 16 FRA:14|LSO Lesotho 1 48 ZAF:66|SWZ Swaziland 1 60 ZAF:64|GNQ Equatorial_Guinea 1 48 FRA:16,USA:14|MUS Mauritius 1 84 IND:32,FRA:18,GBR:14|CPV Cape_Verde 1 80 BRA:16|STP São_Tomé_and_Príncipe 1 66 BRA:10|COM Comoros 1 34 FRA:28|SYC Seychelles 1 78 GBR:12,FRA:12,IND:10""",
"south_asia": """PAK Pakistan 5 38 CHN:40,SAU:26,USA:14|BGD Bangladesh 3 52 IND:32,CHN:8,MMR:10|LKA Sri_Lanka 2 36 IND:36,GBR:10|NPL Nepal 1 42 IND:54,CHN:12|BTN Bhutan 1 78 IND:74|MDV Maldives 1 70 IND:44""",
"southeast_asia": """IDN Indonesia 7 40 USA:18,JPN:26,CHN:8|THA Thailand 5 64 USA:32,JPN:26,CHN:10,MMR:10|MYS Malaysia 5 74 JPN:24,GBR:16,CHN:10|SGP Singapore 5 94 USA:30,GBR:16,CHN:12,JPN:16|PHL Philippines 4 50 USA:46,JPN:20|VNM Vietnam 4 68 RUS:22,CHN:12,JPN:14,PRK:8|KHM Cambodia 1 44 CHN:20,JPN:18,MMR:8,PRK:8|LAO Laos 1 58 CHN:24,MMR:12,PRK:6|BRN Brunei 2 88 GBR:40""",
"east_asia": """KOR South_Korea 8 80 USA:62,JPN:16|TWN Taiwan 7 78 USA:54,JPN:22""",
"oceania": """AUS Australia 7 94 USA:46,GBR:30|NZL New_Zealand 4 94 GBR:30,USA:22|PNG Papua_New_Guinea 1 48 JPN:12|FJI Fiji 1 44 GBR:14|SLB Solomon_Islands 1 28 JPN:8|VUT Vanuatu 1 66 FRA:20|WSM Samoa 1 78 USA:10|TON Tonga 1 74 GBR:12""",
"north_america": """CAN Canada 9 94 USA:58,GBR:28|MEX Mexico 8 66 USA:58|GTM Guatemala 2 46 USA:44|HND Honduras 1 50 USA:50|SLV El_Salvador 1 56 USA:54|NIC Nicaragua 1 46 USA:26,CUB:14|CRI Costa_Rica 2 86 USA:44|PAN Panama 2 72 USA:52|BLZ Belize 1 70 GBR:34,USA:18""",
"caribbean": """DOM Dominican_Republic 2 60 USA:46|HTI Haiti 1 16 USA:32,FRA:10|JAM Jamaica 1 62 GBR:26,USA:28|TTO Trinidad_and_Tobago 1 72 GBR:20,USA:24|BHS Bahamas 1 82 USA:36,GBR:18""",
"latin_america": """ARG Argentina 6 52 BRA:32,USA:22|CHL Chile 4 78 USA:26,BRA:14|COL Colombia 4 32 USA:52|VEN Venezuela 5 52 USA:20,CUB:26,BRA:14|PER Peru 3 48 USA:28,BRA:12,JPN:12|ECU Ecuador 2 36 USA:36|BOL Bolivia 1 48 USA:22,BRA:24|PRY Paraguay 1 48 BRA:46|URY Uruguay 2 80 BRA:42|GUY Guyana 1 58 GBR:20,BRA:12|SUR Suriname 1 60 BRA:14""",
}

# Presentation only: which chart-atlas feature is drawn and clicked as part of which 2000 government.
TERRITORIES = dict(pair.split(":") for pair in """GRL:DNK FRO:DNK PRI:USA GUM:USA VIR:USA ASM:USA MNP:USA UMI:USA USG:USA NCL:FRA PYF:FRA ATF:FRA WLF:FRA SPM:FRA MAF:FRA BLM:FRA CLP:FRA FLK:GBR SGS:GBR SHN:GBR GIB:GBR IMN:GBR JEY:GBR GGY:GBR BMU:GBR CYM:GBR TCA:GBR VGB:GBR AIA:GBR MSR:GBR IOT:GBR PCN:GBR ESB:GBR WSB:GBR HKG:CHN MAC:CHN KAB:KAZ SDS:SDN SOL:SOM KOS:SRB MNE:SRB ALD:FIN ABW:NLD CUW:NLD SXM:NLD NFK:AUS HMD:AUS IOA:AUS ATC:AUS CSI:AUS COK:NZL NIU:NZL""".split())

# id, branch, tier, name, icon, requires, text, effects
# Days per tier: a quick first step, then programmes that define a presidency. One
# agenda at a time makes the full tree of 20 shared and 3 national ones about 12 years.
AGENDA_DAYS = {1: 45, 2: 160, 3: 240, 4: 330}
NATIONAL_DAYS = {1: 120, 2: 220, 3: 320}
AGENDAS = [
    ("growth_compact", "economy", 1, "Growth Compact", "coins", "", "Bring ministries, unions and business to one table and commit to investment first.", "income:14 approval:2"),
    ("energy_security", "economy", 2, "Energy Security Act", "lightning", "growth_compact", "Diversify suppliers and stretch domestic generation.", "energy_capacity:8 influence:10"),
    ("harvest_guarantee", "economy", 2, "Harvest Guarantee", "grains", "growth_compact", "Storage, seed and credit: no farmer plants without a floor price.", "food_capacity:8 approval:2"),
    ("export_offensive", "economy", 3, "Export Offensive", "package", "energy_security", "Trade missions follow every state visit.", "income:22 prestige:3"),
    ("sovereign_fund", "economy", 4, "National Wealth Fund", "vault", "export_offensive harvest_guarantee", "Turn today's surplus into tomorrow's leverage.", "income:26 influence_gain:15"),
    ("open_government", "state", 1, "Open Government", "megaphone", "", "Publish more, promise less, deliver on time.", "influence:20 approval:3"),
    ("civil_service", "state", 2, "Civil Service Academy", "graduation", "open_government", "Recruit for competence and pay for it.", "administration:6"),
    ("social_contract", "state", 2, "New Social Contract", "users", "open_government", "Tell households what they can count on.", "public_mood:4 approval:2"),
    ("national_story", "state", 3, "A National Story", "book", "social_contract", "Museums, broadcasts and a reason to stay up for the anthem.", "public_mood:4 prestige:6"),
    ("iron_consensus", "state", 4, "Iron Consensus", "scales", "national_story civil_service", "The big argument is settled; now it is only about the details.", "influence_gain:35 elite_support:8 legislative_support:6"),
    ("foreign_service", "diplomacy", 1, "Expand the Foreign Service", "briefcase", "", "More embassies, better coffee, sharper cables.", "envoy_slots:1"),
    ("summit_circuit", "diplomacy", 2, "Summit Circuit", "handshake", "foreign_service", "Never miss a chance to be in the photograph.", "opinion:6>all prestige:4"),
    ("aid_programme", "diplomacy", 2, "Development Partnerships", "heart", "foreign_service", "Wells, clinics and road-builders with your flag on the crate.", "envoy_effect:20"),
    ("listening_posts", "diplomacy", 3, "Listening Posts", "ear", "summit_circuit", "You would be amazed what people say near a potted plant.", "covert:25 influence:20"),
    ("grand_bargain", "diplomacy", 4, "The Grand Bargain", "globe", "listening_posts aid_programme", "Offer the world a settlement drafted in your capital.", "envoy_slots:1 prestige:12 tension:-10"),
    ("force_review", "military", 1, "Strategic Defence Review", "shield", "", "Decide what the armed forces are for before deciding what to buy.", "readiness:15 procurement:10"),
    ("rapid_reaction", "military", 2, "Rapid Reaction Corps", "airplane", "force_review", "Forty-eight hours, anywhere.", "army:12 air:10"),
    ("blue_water", "military", 2, "Blue-Water Programme", "anchor", "force_review", "A fleet that does not need permission to be somewhere.", "navy:18"),
    ("joint_command", "military", 3, "Joint Command", "target", "rapid_reaction", "One map, one plan, one set of radios.", "combat:12"),
    ("deterrence", "military", 4, "Doctrine of Deterrence", "crown", "joint_command blue_water", "The best war is the one nobody dares to start.", "combat:12 prestige:8 influence_gain:15"),
]

UNIQUE = {
    "GBR": [("Third Way", "Modernise the welfare state without apologising to anyone.", "approval:5 income:10", "scales"), ("Cool Britannia", "Export guitars, films and self-confidence.", "prestige:10 opinion:4>all", "music"), ("Bridge Across the Atlantic", "Be indispensable in two rooms at once.", "opinion:15>USA opinion:12>FRA opinion:12>DEU influence:25", "handshake")],
    "USA": [("Digital Frontier", "Wire every school and most of the desert.", "income:14 approval:3", "cpu"), ("Indispensable Nation", "Lead, and explain the bill afterwards.", "influence_gain:40 prestige:6", "globe"), ("Full Spectrum Dominance", "Air, sea, space and the evening news.", "combat:12 navy:8 air:8", "airplane")],
    "FRA": [("Exception Culturelle", "Some things are not merely merchandise.", "prestige:10 public_mood:3", "music"), ("Europe Puissance", "A continent that can say no.", "opinion:15>DEU opinion:8>GBR region_influence:8>europe", "flag"), ("Francophonie", "Thirty governments, one grammar.", "region_influence:10>africa region_influence:8>north_africa", "book")],
    "DEU": [("Agenda of Renewal", "Unfashionable reforms, on schedule.", "administration:5 income:12", "factory"), ("Energiewende", "Start early; the wind is not in a hurry.", "energy_capacity:12 prestige:4", "lightning"), ("Heart of Europe", "Every road and most of the rail meets here.", "region_influence:12>europe opinion:10>FRA", "flag")],
    "RUS": [("Vertical of Power", "Restore the state's grip on its own provinces.", "influence_gain:30 elite_support:8", "crown"), ("Energy Superpower", "Pipelines are foreign policy with valves.", "income:30 region_influence:5>europe", "lightning"), ("Near Abroad", "Neighbours are neighbours.", "region_influence:14>eurasia opinion:-4>all", "target")],
    "CHN": [("Go Out Policy", "Send the companies first.", "income:18 region_influence:7>africa", "package"), ("Open Up the West", "Railways, reservoirs and a very long plan.", "energy_capacity:8 food_capacity:6 approval:3", "factory"), ("Peaceful Rise", "Hide your strength a little less each year.", "opinion:8>all region_influence:8>southeast_asia", "globe")],
    "IND": [("Golden Quadrilateral", "Four cities, one very long road.", "income:16 administration:4", "factory"), ("Silicon Subcontinent", "The world's night shift, by design.", "income:16 prestige:5", "cpu"), ("Look East", "The Bay of Bengal has two shores.", "region_influence:10>southeast_asia opinion:12>JPN", "globe")],
    "JPN": [("End the Lost Decade", "Clean the banks, then the slogans.", "income:16 approval:3", "coins"), ("Soft Power Archipelago", "Animation, games and extremely good manners.", "prestige:10 opinion:5>all", "music"), ("Normal Nation", "Debate the article, quietly fund the fleet.", "navy:14 combat:6 opinion:-10>CHN", "anchor")],
    "BRA": [("Zero Hunger", "Three meals a day as a constitutional ambition.", "food_capacity:10 approval:6", "grains"), ("Leader of the Continent", "Mercosur with a spine.", "region_influence:14>latin_america", "flag"), ("Deep Water", "There is something down there.", "income:20 energy_capacity:6", "lightning")],
    "ZAF": [("Rainbow Economy", "Growth that looks like the country.", "income:14 approval:5", "users"), ("African Renaissance", "The century has to start somewhere.", "region_influence:14>africa prestige:6", "globe"), ("Peacemaker's Mandate", "Send negotiators before battalions.", "influence_gain:25 tension:-8", "handshake")],
    "SAU": [("Swing the Market", "A quiet word about barrels.", "income:35 tension:3", "lightning"), ("Custodian Diplomacy", "Hospitality on a civilisational scale.", "region_influence:12>middle_east prestige:6", "handshake"), ("Desert Shield Programme", "Buy the best and learn to fly it.", "air:22 procurement:10", "airplane")],
    "IRN": [("Dialogue Among Civilisations", "Talk first; it confuses people.", "opinion:9>all prestige:6", "handshake"), ("Resistance Economy", "Make it here because nobody will sell it to you.", "income:16 food_capacity:6", "factory"), ("Axis of Friends", "Loyalty, supplied in crates.", "region_influence:14>middle_east covert:15", "target")],
    "CUB": [("Doctors Without Embargo", "A white coat opens more doors than a flag.", "region_influence:10>latin_america region_influence:6>africa prestige:6", "heart"), ("Special Period Recovery", "Oxen, ingenuity and a tourist hotel.", "food_capacity:12 approval:5", "grains"), ("Bolivarian Winds", "An old friend with new oil.", "energy_capacity:14 income:18", "lightning")],
    "PRK": [("Military First", "The army eats first. Then it eats again.", "army:15 combat:8 approval:-3", "shield"), ("Sunshine Channel", "Let them come to the banquet.", "opinion:14>all approval:3 income:20", "handshake"), ("Arduous Harvest", "Terraces, tunnels and a great deal of shouting.", "food_capacity:16", "grains")],
    "MMR": [("Roadmap to Discipline", "Seven steps, no dates.", "opinion:6>all influence_gain:15", "scales"), ("Border Ceasefires", "Peace, one valley at a time.", "public_mood:5 army:8", "handshake"), ("Offshore Gas", "Two pipelines, two neighbours, one ledger.", "income:32 energy_capacity:10", "lightning")],
}

# id, title, icon, trigger, text, options[(label, flavour, effects)]
EVENTS = [
    ("dotcom", "The Bubble Trembles", "chart", {"day": 75}, "Technology shares are falling faster than the explanations. Traders who retired in January are asking about their old desks.", [("Steady the markets", "Spend now, regret later.", "cash:-15 approval:2 income:-4@365"), ("Let it burn out", "A lesson, dearly taught.", "approval:-3 influence:15"), ("Court the engineers", "Someone will need work.", "influence:-15 income:8@730")]),
    ("millennium_summit", "The Millennium Summit", "globe", {"day": 249}, "The largest gathering of leaders in history meets in New York. Every delegation has a five-minute slot and a twenty-minute speech.", [("Lead on development", "Goals, targets, deadlines.", "prestige:8 influence:-10 opinion:3>all"), ("Work the corridors", "The real agenda is over coffee.", "influence:20"), ("Send the deputy", "There is work at home.", "approval:2 prestige:-3")]),
    ("september", "The September Attacks", "warning", {"day": 619}, "Hijacked airliners have been turned against New York and Washington. Thousands are dead. Every government is asking what it owes, and to whom.", [("Stand in solidarity", "Tonight there are no rivals.", "opinion:18>USA tension:12 approval:3"), ("Tighten security at home", "Quietly, and at once.", "readiness:12 tension:10 influence:-8"), ("Urge restraint", "Grief is not a strategy.", "opinion:-6>USA prestige:4 tension:6")]),
    ("euro_cash", "A Currency You Can Hold", "coins", {"day": 731}, "Twelve countries wake up with new money in their pockets. Vending machines everywhere are confused.", [("Embrace the moment", "Trade likes certainty.", "income:6@730 opinion:5>DEU opinion:5>FRA"), ("Hedge quietly", "Diversify the reserves.", "cash:8"), ("Predict disaster", "Someone always must.", "approval:2 opinion:-4>DEU")]),
    ("epidemic", "A New Pneumonia", "heart", {"day": 1171}, "An unknown respiratory illness is crossing borders by plane. Hospitals are asking for masks, and for the truth.", [("Publish everything", "Panic is cheaper than denial.", "prestige:8 approval:-2 cash:-10"), ("Close the airports", "Better an angry traveller.", "income:-8@180 approval:4"), ("Play it down", "What they do not know...", "approval:-6 influence:15")]),
    ("athens", "The Games Come Home", "trophy", {"day": 1686}, "The Olympics return to Athens. For two weeks, the medal table is the only balance of power anyone discusses.", [("Fund the team", "Gold is gold.", "cash:-8 prestige:7 approval:3"), ("Enjoy the show", "Bring snacks.", "approval:2")]),
    ("tsunami", "The Wave", "warning", {"day": 1822}, "An undersea earthquake has sent a wave across the Indian Ocean. Whole coastlines are gone. The world is watching who comes, and how fast.", [("Send everything", "Ships, doctors, blankets.", "cash:-18 prestige:12 region_influence:6>southeast_asia region_influence:4>south_asia"), ("Pledge funds", "The cheque is in the post.", "cash:-8 prestige:4"), ("Offer condolences", "It is noticed.", "prestige:-5")]),
    ("strike_wave", "A Winter of Strikes", "megaphone", {"every": 420, "max_approval": 52}, "Bus drivers, then nurses, then everyone. The union leaders are polite, which is worse.", [("Meet their demands", "Expensive peace.", "cash:-22 approval:6"), ("Hold the line", "Someone must blink.", "approval:-4 influence:12 elite_support:4"), ("Form a commission", "Report due next year.", "influence:-12 approval:1")]),
    ("scandal", "The Second Set of Books", "book", {"every": 480}, "A newspaper has invoices, photographs and an anonymous source with excellent timing. A minister of yours is in most of the photographs.", [("Dismiss them today", "Before breakfast.", "influence:-15 approval:3 elite_support:-4"), ("Deny everything", "It was a different yacht.", "approval:-5 elite_support:3"), ("Leak something bigger", "About someone else.", "influence:-25 approval:1 opinion:-5>all")]),
    ("defector", "A Man at the Embassy Gate", "ear", {"every": 540}, "He says he ran a department that does not exist. He would like tea, a passport and a guarantee.", [("Take him in", "Pour the tea.", "influence:30 tension:3"), ("Trade him back", "Everyone has a price.", "cash:12 prestige:-4"), ("Never saw him", "The gate was closed.", "approval:0 influence:5")]),
    ("bumper_harvest", "A Golden Harvest", "grains", {"every": 600}, "Silos are full and farmers are complaining about prices, which means it is a very good year.", [("Fill the reserve", "Lean years come.", "food_capacity:3 cash:-6"), ("Sell abroad", "Undercut someone.", "cash:16"), ("Declare a holiday", "Bread and cake.", "approval:5")]),
    ("blackout", "Lights Out", "lightning", {"every": 560, "max_energy": 105}, "A relay failed, then a line, then a region. The capital has rediscovered candles and conversation.", [("Emergency grid spending", "Copper, now.", "cash:-20 energy_capacity:4"), ("Ration industry", "Homes first.", "income:-8@120 approval:3"), ("Blame the utility", "They have a logo for it.", "approval:-3 influence:8")]),
    ("laureate", "A Prize in Stockholm", "trophy", {"every": 700}, "One of your scientists has been woken by a telephone call from Sweden. She asked them to ring back later.", [("Build her an institute", "Name it modestly.", "cash:-10 prestige:9 income:4@1095"), ("State banquet", "Medals and speeches.", "prestige:6 approval:2")]),
    ("border_incident", "Shots on the Frontier", "target", {"every": 520, "min_tension": 20}, "Two patrols, one fog, conflicting reports. Both sides have a wounded man and a press office.", [("Hotline call", "Speak before the generals do.", "influence:-12 tension:-6 prestige:3"), ("Reinforce the border", "Just in case.", "readiness:15 tension:7"), ("Demand an apology", "In writing.", "prestige:4 tension:5 approval:2")]),
    ("refugees", "Columns on the Road", "users", {"every": 600, "min_tension": 15}, "They have walked for eleven days. The mayors say there is no room; the grandmothers are already making soup.", [("Open the reception centres", "There is always room.", "cash:-14 prestige:8 approval:-2"), ("Fund camps abroad", "Help, at a distance.", "cash:-10 prestige:2"), ("Close the crossing", "It polls well.", "approval:3 prestige:-7")]),
    ("arms_fair", "The Arms Fair", "shield", {"every": 620}, "Canapés, simulators and a man who can get you a very good price on something with wings.", [("Buy the display model", "One careful owner.", "cash:-18 air:6"), ("Sell them ours", "Brochures in nine languages.", "cash:14 tension:3 prestige:-3"), ("Ban the event", "Protesters cheer.", "prestige:5 elite_support:-3")]),
    ("think_tank", "A Memorandum Circulates", "briefcase", {"every": 380}, "Forty pages, three charts and one uncomfortable conclusion: your foreign ministry has been solving last decade's problems.", [("Reorganise the ministry", "New door plates.", "influence:-20 envoy_effect:15@1095"), ("Promote the author", "Keep them close.", "influence:18"), ("Classify it", "What memorandum?", "elite_support:3")]),
    ("concert", "The Reunion Concert", "music", {"every": 660}, "A band your generation pretended not to like is reforming in the national stadium. Tickets sold out in four minutes.", [("Attend", "Leave the tie at home.", "approval:4"), ("Broadcast it worldwide", "Soft power, loud speakers.", "cash:-5 prestige:6"), ("Decline graciously", "Governing is a quiet business.", "influence:8")]),
    ("general_speaks", "The General Speaks", "crown", {"every": 640}, "Your chief of staff has given an interview. It contained opinions. Several were about you.", [("Accept a resignation", "Effective this afternoon.", "elite_support:-6 influence:18 readiness:-6"), ("Give him his ships", "He did make a point.", "cash:-16 navy:8 elite_support:5"), ("Laugh it off", "On camera, warmly.", "approval:2 elite_support:-2")]),
    ("bridge", "The Bridge Nobody Wanted", "factory", {"every": 580}, "Over budget, behind schedule and, against every forecast, beautiful. The ribbon is waiting.", [("Cut the ribbon", "Smile for the cameras.", "approval:4"), ("Audit the contract", "Follow the concrete.", "administration:2 elite_support:-3"), ("Commission three more", "Momentum!", "cash:-24 income:12@1825")]),
    ("oil_shock", "Barrels and Panic", "lightning", {"every": 720, "min_tension": 25}, "A tanker, a strait and a rumour. Prices have done in an afternoon what they usually do in a year.", [("Release reserves", "That is what they are for.", "energy_capacity:-2 approval:3"), ("Subsidise the pumps", "Nobody riots with a full tank.", "cash:-24 approval:5"), ("Let prices bite", "Bicycles are good for you.", "approval:-5 income:4@365")]),
    ("royal_visit", "A State Visit", "handshake", {"every": 460}, "Carriages, anthems, and a two-hour argument over who stands where. The guest list alone is a treaty.", [("Spare no expense", "Silver on the tables.", "cash:-9 opinion:5>all prestige:4"), ("Keep it working-level", "Sandwiches and substance.", "influence:14"), ("Postpone", "A diplomatic cold.", "opinion:-3>all cash:4")]),
    ("hackers", "Unauthorised Access", "cpu", {"every": 600}, "Someone has read the cabinet minutes. They left spelling corrections.", [("Hire them", "The interview was short.", "covert:15 influence:-10"), ("Rebuild the network", "New passwords, all round.", "cash:-10 administration:2"), ("Retaliate in kind", "Two can type.", "tension:5 influence:12")]),
    ("youth_wave", "The Square Fills", "megaphone", {"every": 640, "max_approval": 45}, "They brought guitars, then tents, then a stove. The demands fit on one banner: listen.", [("Go down and listen", "No bodyguards at the front.", "influence:-15 approval:8 legislative_support:3"), ("Clear the square", "Before dawn.", "approval:-7 elite_support:7 prestige:-6"), ("Wait for rain", "There is a forecast.", "approval:-2")]),
    ("surplus", "Money in the Drawer", "vault", {"every": 540, "min_approval": 58}, "The treasury has found that receipts exceed the forecast. Every minister already knows.", [("Cut a cheque to every home", "Popular arithmetic.", "cash:-18 approval:7"), ("Pay for tomorrow", "Boring and correct.", "income:9@1825"), ("Discretionary fund", "Discretion is the word.", "influence:26 approval:-1")]),
    ("whales", "Whales in the Harbour", "anchor", {"every": 900}, "Forty of them, in the middle of the naval exercise. The admirals would like guidance.", [("Cancel the exercise", "Make way for the guests.", "prestige:6 readiness:-5 approval:3"), ("Carry on carefully", "Quiet engines.", "readiness:6")]),
    ("rival_poaches", "An Offer to Your Friends", "handshake", {"every": 500}, "A rival has been touring the capitals that used to call you first. The gifts were tasteful, and large.", [("Outbid them", "It is only money.", "cash:-20 influence:20"), ("Remind friends of history", "Old photographs help.", "influence:-10 opinion:4>all"), ("Let them overpay", "Patience.", "prestige:-3 cash:6")]),
    ("space", "A Seat on the Rocket", "airplane", {"every": 820}, "There is a spare place on the next crew rotation. Your candidate can do calculus, judo and interviews.", [("Send them up", "A flag among the stars.", "cash:-12 prestige:10 approval:3"), ("Not this decade", "Gravity suits us.", "influence:6")]),
]


def build():
    pack = json.loads(SOURCE.read_text(encoding="utf-8"))
    roster = {c["id"] for c in pack["countries"]}
    assert roster == {n[0] for n in NATIONS} == set(UNIQUE)
    pack["schema"] = pack["rules"] = 42
    pack["id"] = "initial-2000-grand-strategy-v42"
    pack["name"] = "A New Century · grand strategy"
    pack["description"] += (
        " The grand-strategy layer adds influence, envoys, spheres, agendas, decision events,"
        " treaties, forces and wars. All of its values are authored gameplay approximations."
    )
    pack["sources"].append({"id": "authored-grand-strategy", "quality": "Authored gameplay layer", "description": "Force points, relations, spheres, leanings, agendas, events and tuning are design values, not measurements or historical findings. Preserved parent SHA-256 " + hashlib.sha256(SOURCE.read_bytes()).hexdigest()})
    nations = []
    for code, colour, army, navy, air, nuclear, envoys, prestige, assertive, near, trait, text, effects in NATIONS:
        nations.append({
            "country": code, "color": list(colour), "army": army, "navy": navy, "air": air,
            "nuclear": bool(nuclear), "envoys": envoys, "prestige": prestige,
            "assertiveness": assertive, "neighbours": near.split(),
            "trait_name": trait, "trait_text": text, "trait_effects": fx(effects),
        })
    relations = []
    seen = set()
    for item in RELATIONS.replace("\n", "|").split("|"):
        if not item.strip():
            continue
        parts = item.split()
        a, b = sorted(parts[:2])
        assert {a, b} <= roster and (a, b) not in seen, item
        seen.add((a, b))
        relations.append({"a": a, "b": b, "opinion": int(parts[2]), "pacts": parts[3].split(",") if len(parts) > 3 else []})
    relations.sort(key=lambda r: (r["a"], r["b"]))
    minors = []
    for region, rows in MINORS.items():
        for row in rows.split("|"):
            code, name, weight, stability, leanings = row.split(" ")
            lean = {k: int(v) for k, v in (p.split(":") for p in leanings.split(","))}
            assert set(lean) <= roster and sum(lean.values()) <= 100 and code not in roster, row
            minors.append({"code": code, "name": name.replace("_", " "), "region": region, "weight": int(weight), "stability": int(stability), "leanings": lean})
    minors.sort(key=lambda m: m["code"])
    codes = {m["code"] for m in minors}
    assert len(codes) == len(minors) and all(v in codes | roster for v in TERRITORIES.values())
    agendas = [{"id": i, "branch": b, "tier": t, "name": n, "icon": ic, "days": AGENDA_DAYS[t], "requires": r.split(), "text": tx, "effects": fx(e)} for i, b, t, n, ic, r, tx, e in AGENDAS]
    for country, rows in UNIQUE.items():
        previous = []
        for tier, (name, text, effects, icon) in enumerate(rows, 1):
            identity = f"{country.lower()}_{tier}"
            agendas.append({"id": identity, "branch": "national", "tier": tier, "name": name, "icon": icon, "days": NATIONAL_DAYS[tier], "requires": previous, "country": country, "text": text, "effects": fx(effects)})
            previous = [identity]
    events = [{"id": i, "title": t, "icon": ic, "trigger": trig, "text": tx, "options": [{"label": a, "text": b, "effects": fx(e)} for a, b, e in options]} for i, t, ic, trig, tx, options in EVENTS]
    pack["strategy"] = {
        "nations": nations, "relations": relations, "regions": REGIONS, "minors": minors,
        "territories": dict(sorted(TERRITORIES.items())), "agendas": agendas, "events": events,
    }
    return json.dumps(pack, ensure_ascii=False, indent=1) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail when the committed pack is stale")
    arguments = parser.parse_args()
    text = build()
    if arguments.check:
        if TARGET.read_text(encoding="utf-8") != text:
            raise SystemExit("Grand-strategy pack is stale; run scripts/build_grand_strategy_world.py")
    else:
        TARGET.write_text(text, encoding="utf-8", newline="\n")
    print("Grand-strategy pack verified" if arguments.check else f"Wrote {TARGET.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
