"""Writes the peoples of single provinces into data/peoples-2000.json.

Every line gives the shares of a province in thousandths, or anything in proportion to them.
CENSUS lines were added up from published census tables over the divisions of a province;
ESTIMATE lines were set by hand and are not published statistics. SOURCES says which table
stands behind a country. `--check` compares instead of writing.
"""

import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
PATH = ROOT / "data" / "peoples-2000.json"

SOURCES = {
    "USA": "Census 2000, tables PHC-T-6 and PHC-T-10 (US Census Bureau); Asian Americans split by hand",
    "BRA": "Censo Demografico 2000, table 2094 (IBGE)",
    "RUS": "Census of 2002 by region (Rosstat, read at demoscope.ru); small peoples joined with their neighbours",
    "ZAF": "Census 2001, Census in Brief, tables 2.4 and 2.6 (Statistics South Africa); whites split by language",
    "UKR": "Census of 2001 by region (State Statistics Committee); five regions from secondary figures",
    "PAK": "Census of 1998, language usually spoken (Pakistan Bureau of Statistics); disputed and tribal areas estimated",
    "CHN": "Han and minorities of 2000 from the China Statistical Yearbook 2001, table 4-11; single peoples estimated",
    "GBR": "Estimate in line with the Census of 2001",
    "IND": "Estimate in line with languages and scheduled tribes in the Census of 2001",
    "CAN": "Estimate in line with visible minorities and aboriginal identity in the Census of 2001",
    "IRN": "Estimate; Iran publishes no census of peoples",
    "TUR": "Estimate; Turkey has published no census of languages since 1965",
    "DEU": "Estimate from the share of foreign residents in each state",
    "SAU": "Estimate from the share of foreign residents in each region",
    "POL": "Estimate in line with the Census of 2002",
    "FRA": "Estimate; France counts no peoples",
}

CENSUS = {
    "USA.new_england": "white_american 856 african_american 53 puerto_rican 31 hispanic_american 27 hindustani 8 chinese 6 mexican 4 native_american 3 filipino 3 kinh 3 korean 3",
    "USA.new_york": "white_american 631 african_american 162 hispanic_american 80 puerto_rican 56 hindustani 16 mexican 14 chinese 12 filipino 7 kinh 7 korean 7 native_american 5 cuban 3",
    "USA.mid_atlantic": "white_american 778 african_american 116 hispanic_american 33 puerto_rican 29 hindustani 10 mexican 8 chinese 8 cuban 4 filipino 4 kinh 4 korean 4 native_american 2",
    "USA.chesapeake": "white_american 701 african_american 224 hispanic_american 27 hindustani 9 mexican 9 chinese 7 puerto_rican 6 filipino 4 kinh 4 korean 4 native_american 3",
    "USA.carolinas_georgia": "white_american 670 african_american 263 mexican 29 hispanic_american 12 native_american 7 hindustani 5 puerto_rican 4 chinese 4",
    "USA.florida": "white_american 663 african_american 148 hispanic_american 64 cuban 53 puerto_rican 31 mexican 23 hindustani 5 native_american 4 chinese 4 filipino 2 kinh 2 korean 2",
    "USA.deep_south": "white_american 769 african_american 203 mexican 10 hispanic_american 5 native_american 4 hindustani 2",
    "USA.great_lakes": "white_american 837 african_american 120 mexican 17 hispanic_american 6 puerto_rican 4 native_american 4 hindustani 4 chinese 3",
    "USA.illinois_wisconsin": "white_american 747 african_american 124 mexican 72 hispanic_american 14 puerto_rican 11 hindustani 8 chinese 6 native_american 5 filipino 4 kinh 4 korean 4",
    "USA.plains": "white_american 882 african_american 58 mexican 25 native_american 12 hispanic_american 8 hindustani 5 chinese 4 filipino 2 kinh 2 korean 2",
    "USA.lower_mississippi": "white_american 718 african_american 205 native_american 31 mexican 22 hispanic_american 11 hindustani 3 chinese 3",
    "USA.texas": "white_american 530 mexican 246 african_american 117 hispanic_american 73 hindustani 8 native_american 6 chinese 6 puerto_rican 3 filipino 3 kinh 3 korean 3",
    "USA.mountains": "white_american 797 mexican 89 hispanic_american 41 african_american 30 native_american 20 hindustani 6 chinese 5 puerto_rican 3 filipino 3 kinh 3 korean 3",
    "USA.southwest": "white_american 595 mexican 203 hispanic_american 92 native_american 64 african_american 28 hindustani 5 chinese 4 puerto_rican 3",
    "USA.california": "white_american 485 mexican 260 hispanic_american 71 african_american 69 chinese 31 filipino 30 native_american 14 kinh 14 korean 11 hindustani 10 puerto_rican 4 cuban 2",
    "USA.pacific_northwest": "white_american 835 mexican 61 african_american 27 native_american 19 hispanic_american 16 chinese 13 filipino 12 kinh 6 korean 5 hindustani 4 puerto_rican 2",
    "USA.alaska": "white_american 714 native_american 171 african_american 37 mexican 22 hispanic_american 16 chinese 11 filipino 11 kinh 5 puerto_rican 4 korean 4 hindustani 4",
    "USA.hawaii": "white_american 328 native_american 233 filipino 203 chinese 66 hispanic_american 44 puerto_rican 35 korean 30 african_american 26 mexican 23 kinh 12",
    "BRA.sao_paulo": "brazilian_white 712 brazilian_mixed 230 brazilian_black 44 japanese 12",
    "BRA.rio": "brazilian_white 551 brazilian_mixed 337 brazilian_black 107 amazonian 3",
    "BRA.minas_gerais": "brazilian_white 539 brazilian_mixed 378 brazilian_black 78 amazonian 3",
    "BRA.espirito_santo": "brazilian_white 491 brazilian_mixed 439 brazilian_black 65 amazonian 4",
    "BRA.parana": "brazilian_white 776 brazilian_mixed 183 brazilian_black 29 japanese 9 amazonian 3",
    "BRA.santa_catarina": "brazilian_white 899 brazilian_mixed 71 brazilian_black 27 amazonian 3",
    "BRA.rio_grande_do_sul": "brazilian_white 868 brazilian_mixed 75 brazilian_black 52 amazonian 4",
    "BRA.goias_brasilia": "brazilian_white 506 brazilian_mixed 442 brazilian_black 46 amazonian 3 japanese 3",
    "BRA.mato_grosso": "brazilian_white 492 brazilian_mixed 437 brazilian_black 47 amazonian 18 japanese 6",
    "BRA.bahia": "brazilian_mixed 607 brazilian_white 254 brazilian_black 132 amazonian 5",
    "BRA.northeast_coast": "brazilian_mixed 549 brazilian_white 398 brazilian_black 49 amazonian 3",
    "BRA.ceara_maranhao": "brazilian_mixed 610 brazilian_white 319 brazilian_black 68 amazonian 3",
    "BRA.amazonas": "brazilian_mixed 624 brazilian_white 303 brazilian_black 38 amazonian 32 japanese 3",
    "BRA.para": "brazilian_mixed 662 brazilian_white 271 brazilian_black 58 amazonian 7",
    "RUS.moscow": "russian 943 ukrainian 26 tatar 14 belarusian 6 volga_finnic 4",
    "RUS.central": "russian 970 ukrainian 14 belarusian 5 tatar 4 volga_finnic 4",
    "RUS.black_earth": "russian 968 ukrainian 24 belarusian 2",
    "RUS.northwest": "russian 950 ukrainian 21 belarusian 13 tatar 7 volga_finnic 3",
    "RUS.kaliningrad": "russian 876 belarusian 56 ukrainian 53 tatar 5 volga_finnic 4 chuvash 2",
    "RUS.north": "russian 862 volga_finnic 73 ukrainian 35 belarusian 17 tatar 6 chuvash 3",
    "RUS.south": "russian 920 ukrainian 25 buryat 13 circassian 11 tatar 11 dagestani 5 belarusian 5 chechen 4 volga_finnic 3",
    "RUS.north_caucasus": "russian 349 dagestani 282 chechen 193 circassian 161 ukrainian 8 tatar 3",
    "RUS.volga": "russian 801 volga_finnic 70 chuvash 70 tatar 40 ukrainian 13 belarusian 3",
    "RUS.tatarstan": "tatar 386 russian 382 bashkir 158 chuvash 31 volga_finnic 29 ukrainian 10 belarusian 3",
    "RUS.urals": "russian 850 tatar 53 volga_finnic 50 bashkir 21 ukrainian 17 belarusian 4 chuvash 3",
    "RUS.tyumen": "russian 779 tatar 81 ukrainian 70 bashkir 16 volga_finnic 14 belarusian 12 dagestani 12 chuvash 10 chechen 4",
    "RUS.west_siberia": "russian 947 ukrainian 20 tatar 14 buryat 6 belarusian 4 volga_finnic 3 chuvash 3",
    "RUS.east_siberia": "russian 863 buryat 89 ukrainian 18 tatar 12 belarusian 5 volga_finnic 4 chuvash 3 yakut 2",
    "RUS.yakutia": "yakut 502 russian 423 ukrainian 38 tatar 12 buryat 8 belarusian 5 volga_finnic 4 bashkir 3",
    "RUS.far_east": "russian 925 ukrainian 45 tatar 8 belarusian 7 volga_finnic 4 yakut 3",
    "ZAF.eastern_cape": "xhosa 841 coloured 75 afrikaner 34 sotho 24 english 13 zulu 9 indian_south_african 3",
    "ZAF.free_state": "sotho 652 xhosa 92 afrikaner 81 tswana 69 zulu 56 coloured 31 english 8 pedi 3 swazi 3 tsonga 3",
    "ZAF.gauteng": "zulu 238 sotho 133 pedi 109 afrikaner 108 english 94 tswana 86 xhosa 77 tsonga 58 coloured 39 indian_south_african 25 venda 17 swazi 14",
    "ZAF.kwazulu_natal": "zulu 815 indian_south_african 85 english 46 xhosa 23 coloured 15 sotho 7 afrikaner 5",
    "ZAF.limpopo": "pedi 523 tsonga 225 venda 159 zulu 22 afrikaner 20 tswana 16 sotho 13 swazi 11 english 4 xhosa 3 coloured 2 indian_south_african 2",
    "ZAF.mpumalanga": "zulu 387 swazi 309 pedi 108 afrikaner 51 tsonga 38 sotho 37 tswana 27 xhosa 15 english 14 coloured 7 indian_south_african 4 venda 2",
    "ZAF.northern_cape": "coloured 555 tswana 224 afrikaner 127 xhosa 67 sotho 12 english 7 zulu 4 indian_south_african 3",
    "ZAF.north_west": "tswana 659 xhosa 58 afrikaner 58 sotho 57 tsonga 47 pedi 42 zulu 38 coloured 16 english 9 swazi 6 venda 5 indian_south_african 3",
    "ZAF.western_cape": "coloured 550 xhosa 242 afrikaner 139 english 49 indian_south_african 10 sotho 7 zulu 2",
    "UKR.crimea": "russian 621 ukrainian 247 crimean_tatar 111 belarusian 15 jewish 2 polish 2",
    "UKR.donbas": "ukrainian 584 russian 393 greek 11 belarusian 9 jewish 2",
    "UKR.dnipro": "ukrainian 808 russian 179 belarusian 8 jewish 4",
    "UKR.zaporizhzhia": "ukrainian 724 russian 253 bulgarian 15 belarusian 7 jewish 2",
    "UKR.kharkiv": "ukrainian 727 russian 263 belarusian 5 jewish 4",
    "UKR.odesa": "ukrainian 656 russian 216 bulgarian 64 romanian 53 jewish 6 belarusian 5",
    "UKR.black_sea": "ukrainian 837 russian 144 romanian 7 belarusian 7 bulgarian 2 jewish 2",
    "UKR.poltava": "ukrainian 918 russian 74 belarusian 4 romanian 4",
    "UKR.siversk": "ukrainian 922 russian 73 belarusian 5",
    "UKR.central": "ukrainian 948 russian 46 belarusian 2",
    "UKR.podolia": "ukrainian 945 russian 34 polish 19 belarusian 2",
    "UKR.galicia": "ukrainian 960 russian 31 polish 5 belarusian 4",
    "UKR.carpathians": "ukrainian 869 romanian 61 hungarian 43 russian 27 polish 2",
    "UKR.kyiv": "ukrainian 883 russian 104 belarusian 6 jewish 4 polish 2",
    "PAK.islamabad": "punjabi 716 muhajir 101 pashtun 95 kashmiri 60 saraiki 11 sindhi 6",
    "PAK.punjab": "punjabi 752 saraiki 174 muhajir 45 pashtun 12 baloch 7 kashmiri 4",
    "PAK.sindh": "sindhi 597 muhajir 211 punjabi 70 pashtun 42 baloch 41 saraiki 10 bengali 15",
    "PAK.frontier": "pashtun 739 punjabi 160 saraiki 39 kashmiri 30 tajik 20 muhajir 8",
    "PAK.balochistan": "baloch 548 pashtun 296 sindhi 56 punjabi 25 saraiki 24 muhajir 10 tajik 10",
}

ESTIMATE = {
    "CAN.newfoundland": "canadian 955 first_nations 37 french_canadian 5 chinese 3",
    "CAN.maritimes": "canadian 928 french_canadian 35 first_nations 20 afro_caribbean 17",
    "CAN.ontario": "canadian 580 other_european 118 italian 61 punjabi 50 french_canadian 44 chinese 43 afro_caribbean 36 german 25 first_nations 17 filipino 14 ukrainian 12",
    "CAN.manitoba": "canadian 555 first_nations 136 german 90 ukrainian 65 other_european 50 french_canadian 42 filipino 28 punjabi 12 chinese 11 afro_caribbean 11",
    "CAN.saskatchewan": "canadian 618 first_nations 135 german 110 ukrainian 65 other_european 40 french_canadian 20 chinese 8 punjabi 4",
    "CAN.alberta": "canadian 676 other_european 70 german 60 first_nations 53 ukrainian 43 chinese 33 punjabi 23 french_canadian 20 filipino 11 afro_caribbean 11",
    "CAN.british_columbia": "canadian 629 chinese 94 other_european 80 punjabi 54 first_nations 44 german 38 filipino 17 french_canadian 15 italian 13 ukrainian 10 afro_caribbean 6",
    "GBR.northern_ireland": "ulster_british 528 irish 438 english 27 chinese 7",
    "GBR.london": "english 640 other_european 88 afro_caribbean 66 other_african 58 punjabi 42 gujarati 40 irish 31 bengali 23 chinese 12",
    "GBR.south_east": "english 938 other_european 28 punjabi 11 irish 10 gujarati 5 chinese 4 afro_caribbean 4",
    "GBR.east": "english 938 other_european 25 irish 11 punjabi 9 afro_caribbean 7 gujarati 6 chinese 4",
    "GBR.south_west": "english 968 other_european 14 welsh 9 irish 7 chinese 2",
    "GBR.west_midlands": "english 868 punjabi 63 afro_caribbean 21 irish 14 other_european 13 gujarati 9 bengali 6 welsh 6",
    "GBR.east_midlands": "english 927 gujarati 27 other_european 14 punjabi 13 irish 9 afro_caribbean 10",
    "GBR.yorkshire": "english 928 punjabi 39 other_european 12 irish 7 afro_caribbean 6 gujarati 4 scottish 4",
    "GBR.north_west": "english 935 punjabi 22 irish 12 other_european 11 gujarati 7 bengali 4 chinese 4 scottish 5",
    "GBR.north_east": "english 966 scottish 10 punjabi 8 other_european 8 irish 4 bengali 4",
    "IND.punjab": "hindustani 510 punjabi 480 bengali 10",
    "IND.delhi": "hindustani 893 punjabi 71 bengali 18 malayali 7 tamil 7 gujarati 4",
    "IND.rajasthan": "hindustani 848 adivasi 126 punjabi 20 gujarati 6",
    "IND.uttar_pradesh": "hindustani 989 punjabi 5 bengali 4 adivasi 2",
    "IND.bihar": "hindustani 893 adivasi 71 bengali 32 odia 4",
    "IND.west_bengal": "bengali 855 hindustani 92 adivasi 50 odia 3",
    "IND.orissa": "odia 712 adivasi 215 hindustani 43 telugu 18 bengali 12",
    "IND.madhya_pradesh": "hindustani 744 adivasi 232 marathi 13 odia 6 gujarati 5",
    "IND.gujarat": "gujarati 765 adivasi 148 hindustani 65 marathi 18 malayali 4",
    "IND.maharashtra": "marathi 668 hindustani 182 adivasi 87 gujarati 24 telugu 15 kannadiga 14 malayali 5 tamil 5",
    "IND.andhra_pradesh": "telugu 800 hindustani 117 adivasi 52 tamil 10 marathi 8 kannadiga 8 odia 5",
    "IND.karnataka": "kannadiga 678 hindustani 131 telugu 70 marathi 40 tamil 36 adivasi 30 malayali 15",
    "IND.kerala": "malayali 966 tamil 19 adivasi 11 kannadiga 4",
    "IND.tamil_nadu": "tamil 885 telugu 57 kannadiga 17 hindustani 21 malayali 12 adivasi 8",
    "IRN.tehran": "persian 645 azeri 225 gilaki_mazandarani 45 kurdish 25 lur 20 hazara 15 tajik 14 iraqi_shia 6 armenian 5",
    "IRN.north_central": "persian 578 azeri 340 lur 32 kurdish 20 gilaki_mazandarani 20 tajik 10",
    "IRN.caspian": "gilaki_mazandarani 640 persian 242 turkmen 72 azeri 28 baloch 12 kurdish 6",
    "IRN.east_azerbaijan": "azeri 962 persian 23 kurdish 13 armenian 2",
    "IRN.zagros": "lur 440 persian 250 kurdish 175 azeri 135",
    "IRN.bushehr": "persian 535 lur 395 khuzestani_arab 65 azeri 5",
    "IRN.fars": "persian 790 lur 95 azeri 80 khuzestani_arab 25 hazara 10",
    "IRN.hormozgan": "persian 900 baloch 60 khuzestani_arab 40",
    "IRN.isfahan": "persian 770 lur 195 azeri 18 armenian 5 hazara 12",
    "IRN.kerman_yazd": "persian 958 baloch 18 hazara 12 tajik 12",
    "IRN.khorasan": "persian 838 kurdish 82 turkmen 30 tajik 26 hazara 24",
    "TUR.istanbul": "turkish 855 kurdish 125 circassian 10 georgian 10",
    "TUR.thrace": "turkish 988 kurdish 12",
    "TUR.marmara": "turkish 930 kurdish 40 circassian 20 georgian 10",
    "TUR.izmir": "turkish 939 kurdish 61",
    "TUR.phrygia": "turkish 980 kurdish 12 circassian 8",
    "TUR.antalya": "turkish 957 kurdish 43",
    "TUR.ankara": "turkish 926 kurdish 70 circassian 4",
    "TUR.central": "turkish 905 kurdish 80 circassian 15",
    "TUR.cukurova": "turkish 725 kurdish 190 syrian_arab 85",
    "TUR.zonguldak": "turkish 993 kurdish 7",
    "TUR.samsun": "turkish 963 kurdish 20 circassian 17",
    "TUR.trabzon": "turkish 940 georgian 52 kurdish 8",
    "POL.lower_silesia": "polish 967 german 29 ukrainian 2 romani 2",
    "POL.silesia": "polish 991 german 7 romani 1 other_european 1",
    "POL.lakes": "polish 973 belarusian 19 ukrainian 5 other_european 3",
    "POL.west_pomerania": "polish 994 ukrainian 3 german 1 romani 1 other_european 1",
    "POL.subcarpathia": "polish 997 ukrainian 2 romani 1",
    "POL.lesser_poland": "polish 997 romani 2 ukrainian 1",
    "FRA.aquitaine": "french 920 basque 42 moroccan 14 portuguese 18 other_african 6",
    "FRA.midi_pyrenees": "french 962 moroccan 13 portuguese 10 italian 9 algerian 6",
    "CHN.beijing_hebei": "han 959 manchu 28 hui 11 mongol 2",
    "CHN.shanxi": "han 997 hui 2",
    "CHN.liaoning": "han 840 manchu 131 mongol 16 hui 6 korean 6",
    "CHN.jilin_heilongjiang": "han 933 manchu 33 korean 25 mongol 5 hui 4",
    "CHN.shandong": "han 993 hui 6",
    "CHN.henan": "han 988 hui 11",
    "CHN.shanghai_jiangsu": "han 996 hui 3",
    "CHN.zhejiang": "han 991 miao 8",
    "CHN.anhui": "han 994 hui 6",
    "CHN.fujian": "han 983 miao 13 hui 3",
    "CHN.hunan_jiangxi": "han 937 miao 36 yi 26",
    "CHN.hubei": "han 957 yi 37 miao 5",
    "CHN.guangdong": "han 973 zhuang 22 miao 5",
    "CHN.sichuan": "han 946 yi 34 tibetan 12 miao 6",
    "CHN.northwest": "han 907 hui 65 tibetan 26",
    "DEU.berlin": "german 872 turkish 36 other_european 18 other_asian 15 serb 13 polish 10 kurdish 9 russian 9 greek 6 italian 5 croat 4 bosniak 4",
    "DEU.hamburg": "german 845 turkish 38 other_european 23 other_asian 19 serb 16 polish 12 kurdish 11 russian 11 greek 8 italian 7 croat 5 bosniak 5",
    "DEU.bremen": "german 881 turkish 36 other_european 17 other_asian 14 serb 12 kurdish 8 russian 8 polish 7 greek 6 italian 5 croat 3 bosniak 3",
    "DEU.hesse": "german 879 turkish 29 other_european 18 other_asian 15 serb 12 italian 10 kurdish 8 russian 8 polish 7 greek 6 croat 4 bosniak 4",
    "DEU.baden_wurttemberg": "german 875 turkish 26 other_european 16 italian 16 serb 14 other_asian 13 greek 8 kurdish 8 russian 8 croat 7 polish 7 bosniak 3",
    "DEU.north_rhine": "german 886 turkish 35 other_european 15 other_asian 13 kurdish 10 italian 9 russian 7 serb 7 polish 6 greek 5 croat 3 bosniak 3",
    "DEU.bavaria": "german 908 turkish 19 other_european 12 italian 12 serb 10 other_asian 10 greek 6 kurdish 6 russian 6 croat 5 polish 5 bosniak 2",
    "DEU.saarland": "german 918 italian 19 turkish 13 other_european 11 other_asian 9 serb 7 kurdish 5 russian 5 polish 4 greek 4 croat 2 bosniak 2",
    "DEU.rhineland": "german 924 turkish 18 other_european 11 other_asian 9 italian 9 serb 7 kurdish 5 russian 5 polish 4 greek 4 croat 2 bosniak 2",
    "DEU.lower_saxony": "german 933 turkish 16 other_european 9 other_asian 8 serb 7 italian 6 polish 5 kurdish 5 russian 5 greek 3 croat 2 bosniak 2",
    "DEU.schleswig_holstein": "german 945 turkish 13 other_european 8 other_asian 6 serb 5 italian 5 polish 5 kurdish 4 russian 4 greek 3 croat 2 bosniak 2",
    "DEU.brandenburg": "german 976 other_asian 7 russian 4 other_european 4 polish 3",
    "DEU.mecklenburg": "german 982 other_asian 5 russian 3 other_european 3 polish 2",
    "DEU.saxony": "german 976 other_asian 7 russian 4 other_european 4 polish 3",
    "DEU.saxony_anhalt": "german 983 other_asian 5 russian 3 other_european 2 polish 2",
    "DEU.thuringia": "german 983 other_asian 5 russian 3 other_european 2 polish 2",
    "SAU.riyadh": "saudi 670 egyptian 49 punjabi 47 malayali 44 bengali 37 yemeni 37 filipino 27 other_mideast 26 hindustani 21 javanese 16 sudanese_arab 14 other_asian 12",
    "SAU.makkah": "saudi 610 yemeni 70 egyptian 51 punjabi 49 malayali 46 bengali 39 filipino 28 other_mideast 27 javanese 24 sudanese_arab 23 hindustani 22 other_asian 12",
    "SAU.madinah": "saudi 760 egyptian 36 punjabi 34 malayali 32 bengali 27 yemeni 27 filipino 20 other_mideast 19 hindustani 15 javanese 12 sudanese_arab 10 other_asian 8",
    "SAU.eastern": "saudi 730 malayali 55 egyptian 38 punjabi 37 filipino 29 bengali 29 other_mideast 20 hindustani 16 javanese 13 yemeni 12 sudanese_arab 11 other_asian 9",
    "SAU.qassim": "saudi 800 egyptian 30 punjabi 28 malayali 27 bengali 23 yemeni 23 filipino 16 other_mideast 16 hindustani 13 javanese 10 sudanese_arab 8 other_asian 7",
    "SAU.hail": "saudi 850 egyptian 22 punjabi 21 malayali 20 bengali 17 yemeni 17 filipino 12 other_mideast 12 hindustani 10 javanese 7 sudanese_arab 6 other_asian 5",
    "SAU.tabuk": "saudi 850 egyptian 29 punjabi 20 malayali 19 bengali 16 yemeni 16 filipino 12 other_mideast 11 hindustani 9 javanese 7 sudanese_arab 6 other_asian 5",
    "SAU.northern_borders": "saudi 850 egyptian 22 punjabi 21 malayali 20 bengali 17 yemeni 17 filipino 12 other_mideast 12 hindustani 10 javanese 7 sudanese_arab 6 other_asian 5",
    "SAU.asir": "saudi 850 yemeni 28 egyptian 20 punjabi 19 malayali 18 bengali 16 filipino 11 other_mideast 11 hindustani 9 javanese 7 sudanese_arab 6 other_asian 5",
    "SAU.jizan": "saudi 800 yemeni 68 egyptian 22 punjabi 21 malayali 20 bengali 17 filipino 12 other_mideast 12 hindustani 9 javanese 7 sudanese_arab 6 other_asian 5",
    "SAU.najran": "saudi 810 yemeni 53 egyptian 23 punjabi 22 malayali 21 bengali 18 filipino 13 other_mideast 12 hindustani 10 javanese 8 sudanese_arab 7 other_asian 5",
}


def shares(line):
    """Turn a line into a list whose thousandths add up to 1000, the largest first."""
    words = line.split()
    parts = sorted(zip(words[::2], map(int, words[1::2])), key=lambda p: (-p[1], p[0]))
    total = sum(n for _, n in parts)
    out = [[name, n * 1000 // total] for name, n in parts]
    out[0][1] += 1000 - sum(n for _, n in out)
    return [{"people": name, "share": n} for name, n in out if n > 0]


def build(text):
    table = json.loads(text)
    known = {p["id"] for p in table["peoples"]}
    provinces = dict(table["provinces"])
    for name, line in {**ESTIMATE, **CENSUS}.items():
        rows = shares(line)
        listed = {r["people"] for r in table["countries"][name[:3]]["peoples"]}
        missing = [r["people"] for r in rows if r["people"] not in listed & known]
        if missing:
            raise SystemExit(f"{name}: not listed for the country: {missing}")
        provinces[name] = rows
    table["provinces"] = dict(sorted(provinces.items()))
    table["province_sources"] = SOURCES
    return table


def main():
    text = PATH.read_text(encoding="utf-8")
    table = build(text)
    if "--check" in sys.argv:
        if table != json.loads(text):
            raise SystemExit("data/peoples-2000.json does not match scripts/build_province_peoples.py")
        return
    def line(name, rows):
        return f"{json.dumps(name)}:{json.dumps(rows, separators=(',', ':'), ensure_ascii=False)}"

    head = text[: text.index('"provinces":{\n')]
    provinces = ",\n".join(line(k, v) for k, v in table["provinces"].items())
    sources = ",\n".join(f"{json.dumps(k)}:{json.dumps(v)}" for k, v in SOURCES.items())
    out = f'{head}"provinces":{{\n{provinces}\n}},\n"province_sources":{{\n{sources}\n}}}}\n'
    PATH.write_text(out, encoding="utf-8")


if __name__ == "__main__":
    main()
