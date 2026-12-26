#!/usr/bin/env python3
"""Write data/currencies-2000.json: the money of every playable country on 1 January 2000.

Needs a folder with four files, read on 25 December 2026:

  gem.json       https://api.worldbank.org/v2/country/all/indicator/DPANUSLCU?source=15&date=1999M12:2000M02&format=json&per_page=2000
  factbook.txt   https://www.gutenberg.org/ebooks/3672.txt.utf-8
  ecb.csv        eurofxref-hist.csv of https://www.ecb.europa.eu/stats/eurofxref/eurofxref-hist.zip
  imf-ar5.pdf    not read by this script; the arrangements below were copied from its pages 141-143

A rate is in units of January 2000, even where notes later lost zeros. The order of choice:
the World Factbook's average of January 2000, else the World Bank's average of the month. For money tied to the
euro, the rand, the Indian rupee or the Singapore dollar at a known rate, that rate times the anchor's.
"""
import argparse
import csv
import json
import re
from decimal import Decimal as D
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

# code | name | many | sign | where the World Bank counts in later money, old units for one new unit
CURRENCIES = """
AED|dirham|dirhams|Dh
AFA|afghani|afghanis|Af
ALL|lek|leke|lek
AMD|dram|drams|dram
AOA|kwanza|kwanzas|Kz
ARS|peso|pesos|Arg$
AUD|Australian dollar|Australian dollars|A$
AZM|manat|manats|manat|5000
BAM|convertible mark|convertible marks|KM
BDT|taka|taka|Tk
BGN|lev|leva|lv
BHD|Bahraini dinar|Bahraini dinars|BD
BIF|Burundi franc|Burundi francs|FBu
BND|Brunei dollar|Brunei dollars|B$
BOB|boliviano|bolivianos|Bs
BRL|real|reais|R$
BSD|Bahamian dollar|Bahamian dollars|Bah$
BTN|ngultrum|ngultrum|Nu
BWP|pula|pula|P
BYR|Belarusian rouble|Belarusian roubles|BR
BZD|Belize dollar|Belize dollars|BZ$
CAD|Canadian dollar|Canadian dollars|C$
CDF|Congolese franc|Congolese francs|FC
CHF|Swiss franc|Swiss francs|SFr
CLP|Chilean peso|Chilean pesos|Ch$
CNY|yuan|yuan|RMB
COP|Colombian peso|Colombian pesos|Col$
CRC|colon|colones|CR₡
CUP|Cuban peso|Cuban pesos|Cu$
CVE|Cape Verde escudo|Cape Verde escudos|CVEsc
CYP|Cyprus pound|Cyprus pounds|C£
CZK|Czech koruna|Czech koruny|Kč
DJF|Djibouti franc|Djibouti francs|Fdj
DKK|Danish krone|Danish kroner|Dkr
DOP|Dominican peso|Dominican pesos|RD$
DZD|Algerian dinar|Algerian dinars|DA
ECS|sucre|sucres|S/.
EEK|kroon|krooni|EEK
EGP|Egyptian pound|Egyptian pounds|E£
ERN|nakfa|nakfa|Nfk
ETB|birr|birr|Br
EUR|euro|euros|€
FJD|Fiji dollar|Fiji dollars|F$
GBP|pound sterling|pounds sterling|£
GEL|lari|lari|lari
GHC|cedi|cedis|¢|10000
GMD|dalasi|dalasi|D
GNF|Guinean franc|Guinean francs|FG
GRD|drachma|drachmas|Dr
GTQ|quetzal|quetzales|Q
GYD|Guyana dollar|Guyana dollars|G$
HNL|lempira|lempiras|L
HRK|kuna|kuna|kn
HTG|gourde|gourdes|G
HUF|forint|forints|Ft
IDR|rupiah|rupiah|Rp
ILS|new shekel|new shekels|NIS
INR|Indian rupee|Indian rupees|Rs
IQD|Iraqi dinar|Iraqi dinars|ID
IRR|Iranian rial|Iranian rials|Rl
ISK|Icelandic krona|Icelandic kronur|Ikr
JMD|Jamaican dollar|Jamaican dollars|J$
JOD|Jordanian dinar|Jordanian dinars|JD
JPY|yen|yen|¥
KES|Kenyan shilling|Kenyan shillings|KSh
KGS|som|som|som
KHR|riel|riels|CR
KMF|Comorian franc|Comorian francs|CF
KPW|North Korean won|North Korean won|Wn
KRW|won|won|₩
KWD|Kuwaiti dinar|Kuwaiti dinars|KD
KZT|tenge|tenge|tenge
LAK|kip|kip|K
LBP|Lebanese pound|Lebanese pounds|L£
LKR|Sri Lankan rupee|Sri Lankan rupees|SLRs
LRD|Liberian dollar|Liberian dollars|L$
LSL|loti|maloti|M
LTL|litas|litai|Lt
LVL|lats|lati|Ls
LYD|Libyan dinar|Libyan dinars|LD
MAD|Moroccan dirham|Moroccan dirhams|DH
MDL|Moldovan leu|Moldovan lei|MDL
MGF|Malagasy franc|Malagasy francs|FMG|5
MKD|denar|denars|den
MMK|kyat|kyats|K
MNT|togrog|togrogs|Tug
MRO|ouguiya|ouguiyas|UM
MTL|Maltese lira|Maltese liri|Lm
MUR|Mauritian rupee|Mauritian rupees|MauRs
MVR|rufiyaa|rufiyaa|Rf
MWK|Malawi kwacha|Malawi kwacha|MK
MXN|Mexican peso|Mexican pesos|Mex$
MYR|ringgit|ringgit|RM
MZM|metical|meticais|Mt|1000
NAD|Namibia dollar|Namibia dollars|N$
NGN|naira|naira|₦
NIO|cordoba|cordobas|NC$
NOK|Norwegian krone|Norwegian kroner|Nkr
NPR|Nepalese rupee|Nepalese rupees|NRs
NZD|New Zealand dollar|New Zealand dollars|NZ$
OMR|Omani rial|Omani rials|RO
PAB|balboa|balboas|B/.
PEN|new sol|new soles|S/.
PGK|kina|kina|K
PHP|Philippine peso|Philippine pesos|₱
PKR|Pakistani rupee|Pakistani rupees|PRs
PLN|zloty|zloty|zł
PYG|guarani|guaranies|G
QAR|Qatari riyal|Qatari riyals|QR
ROL|Romanian leu|Romanian lei|lei|10000
RUB|Russian rouble|Russian roubles|Rbl
RWF|Rwanda franc|Rwanda francs|RF
SAR|Saudi riyal|Saudi riyals|SR
SBD|Solomon Islands dollar|Solomon Islands dollars|SI$
SCR|Seychelles rupee|Seychelles rupees|SR
SDD|Sudanese dinar|Sudanese dinars|SD|100
SEK|Swedish krona|Swedish kronor|Skr
SGD|Singapore dollar|Singapore dollars|S$
SIT|tolar|tolars|SIT
SKK|Slovak koruna|Slovak koruny|Sk
SLL|leone|leones|Le
SOS|Somali shilling|Somali shillings|SoSh
SRG|Suriname guilder|Suriname guilders|Sf|1000
STD|dobra|dobras|Db|1000
SVC|Salvadoran colon|Salvadoran colones|₡
SYP|Syrian pound|Syrian pounds|S£
SZL|lilangeni|emalangeni|E
THB|baht|baht|Bt
TJR|Tajik rouble|Tajik roubles|TR|1000
TMM|Turkmen manat|Turkmen manats|TMM
TND|Tunisian dinar|Tunisian dinars|TD
TOP|pa'anga|pa'anga|T$
TRL|Turkish lira|Turkish liras|TL|1000000
TTD|Trinidad and Tobago dollar|Trinidad and Tobago dollars|TT$
TWD|New Taiwan dollar|New Taiwan dollars|NT$
TZS|Tanzanian shilling|Tanzanian shillings|TSh
UAH|hryvnia|hryvnias|UAH
UGX|Ugandan shilling|Ugandan shillings|USh
USD|US dollar|US dollars|$
UYU|Uruguayan peso|Uruguayan pesos|Ur$
UZS|Uzbek sum|Uzbek sum|sum
VEB|bolivar|bolivares|Bs|1000
VND|dong|dong|d
VUV|vatu|vatu|VT
WST|tala|tala|WS$
XAF|Central African CFA franc|Central African CFA francs|CFA
XOF|West African CFA franc|West African CFA francs|CFA
YER|Yemeni rial|Yemeni rials|YRl
YUM|Yugoslav dinar|Yugoslav dinars|YuD
ZAR|rand|rand|R
ZMK|Zambian kwacha|Zambian kwacha|ZK|1000
ZWD|Zimbabwe dollar|Zimbabwe dollars|Z$
"""

# Rates that neither rule gives, or that need a word: rate, day or month, source, quality, note.
WB, FB, ECB = "world_bank", "factbook_2000", "ecb"
HAND = {
    "USD": ("1", "2000-01", "definition", "published", ""),
    "ARS": ("1", "2000-01", FB, "published", "One peso for one dollar by the law of 1991."),
    "BSD": ("1", "2000-01", WB, "published", ""),
    "PAB": ("1", "2000-01", FB, "published", "US notes circulate; Panama issues coins only."),
    "AED": ("3.6725", "2000-01", FB, "published", ""),
    "QAR": ("3.64", "2000-01", FB, "published", ""),
    "SAR": ("3.75", "2000-01", WB, "published", "The Factbook has 3.745, the old middle rate."),
    "BHD": ("0.376", "2000-01", FB, "published", ""),
    "OMR": ("0.3845", "2000-01", FB, "published", ""),
    "JOD": ("0.709", "2000-01", FB, "published", ""),
    "LTL": ("4", "2000-01", FB, "published", ""),
    "SVC": ("8.755", "2000-01", FB, "published", ""),
    "MVR": ("11.77", "2000-01", FB, "published", ""),
    "KRW": ("1130.14", "2000-01", WB, "published", ""),
    "BYR": (
        "320", "2000-01-01", "nbrb", "published",
        "Three zeros were dropped on 1 January 2000. This is the official rate of that day.",
    ),
    "SDD": ("256.20", "2000-01", WB, "published", "The World Bank counts in pounds of 2007, worth 100 dinars."),
    "ECS": (
        "24860.7", "2000-01", FB, "published",
        "The month's average. On 9 January the government announced a rate of 25,000 and the dollar.",
    ),
    "PYG": ("3332", "2000-01", FB, "published", ""),
    "IQD": ("1900", "1999-12", FB, "published", "Rate of the open market. The official one was a formality."),
    "AFA": ("4700", "2000-01", FB, "published", "Rate of the open market."),
    "MMK": ("330", "1999-12", FB, "published", "Rate of the open market."),
    "KPW": ("200", "1999", FB, "published", "Open market; the source gives no date. The official rate is of 1994."),
    "CUP": ("22", "2001-01", "factbook_2001", "estimated", "Rate of the state's exchange offices, a year later."),
    "SYP": ("46", "1998", FB, "estimated", "Rate of neighbouring markets, two years older; the same in the next edition."),
    "LRD": ("39.25", "2000-01", WB, "published", ""),
    "SOS": ("11000", "2000-11", "factbook_2001", "estimated", "No central bank. The nearest figure is of November 2000."),
    "IRR": (
        "7000", "1998-12", FB, "estimated",
        "Open market, a year older. Essential imports used 1,755, other trade about 3,000.",
    ),
    "AOA": ("5.6914", "2000-01", WB, "published", "The unit of December 1999, worth a million of the old."),
}
# Official rates where the rate above is another one: rate, when, source.
OFFICIAL = {
    "IQD": ("0.3109", "1982-2000", FB),
    "AFA": ("3000", "1996-2000", FB),
    "MMK": ("6.2665", "2000-01", FB),
    "KPW": ("2.15", "1994-05", FB),
    "CUP": ("1", "2000", FB),
    "SYP": ("11.225", "2000", FB),
    "IRR": ("1754.90", "2000-01", FB),
}
# Open-market rates beside the official one that the game uses.
MARKET = {
    "BYR": ("730", "1999-12-15", FB),
    "YUM": ("14.5", "1998-12", FB),
    "SRG": ("1325", "1999-12", FB),
}
# Units for one of the anchor, by treaty or law, or as observed.
PARITY = {
    "XOF": ("EUR", "655.957"), "XAF": ("EUR", "655.957"), "KMF": ("EUR", "491.96775"),
    "BAM": ("EUR", "1.95583"), "BGN": ("EUR", "1.95583"), "EEK": ("EUR", "15.6466"),
    "CVE": ("EUR", "110.265"),
    "LSL": ("ZAR", "1"), "NAD": ("ZAR", "1"), "SZL": ("ZAR", "1"),
    "BTN": ("INR", "1"), "NPR": ("INR", "1.6"), "BND": ("SGD", "1"),
}
# Money given up for the euro: code, name, units for one euro (Council Regulation 2866/98).
OLD = """
AUT|ATS|schilling|13.7603
BEL|BEF|Belgian franc|40.3399
DEU|DEM|German mark|1.95583
ESP|ESP|peseta|166.386
FIN|FIM|markka|5.94573
FRA|FRF|French franc|6.55957
IRL|IEP|Irish pound|0.787564
ITA|ITL|Italian lira|1936.27
LUX|LUF|Luxembourg franc|40.3399
NLD|NLG|Dutch guilder|2.20371
PRT|PTE|Portuguese escudo|200.482
"""
# Annual Report 2000 of the IMF, Appendix II: arrangements on 31 December 1999.
IMF = {
    "euro": "AUT BEL FIN FRA DEU IRL ITA LUX NLD PRT ESP",
    "cfa": "BEN BFA CIV GNB MLI NER SEN TGO CMR CAF TCD COG GNQ GAB",
    "other_legal_tender": "PAN",
    "board": "ARG BIH BRN BGR DJI EST LTU",
    "peg": "BHS BHR BLZ BTN CPV CHN COM EGY SLV IRN IRQ JOR LBN LSO MKD MYS MDV NAM NPL OMN PAK QAT "
    "SAU SWZ SYR TTO TKM ARE ZWE",
    "basket_peg": "BGD BWA FJI KWT LVA MLT MAR MMR WSM SYC SLB TON VUT",
    "band": "DNK GRC CYP ISL LBY VNM",
    "crawling_peg": "BOL CRI NIC TUN TUR",
    "crawling_band": "HND HUN ISR POL LKA URY VEN",
    "managed": "LAO JAM CZE KHM HRV MWI SVN AZE BLR BDI KEN DOM ETH GTM NGA KGZ NOR PRY MRT ROU TJK UKR "
    "SGP SVK SUR UZB DZA",
    "float": "GMB GHA GIN GUY KOR MUS MNG PER PHL STP SLE YEM AUS BRA CAN CHL COL NZL SWE GBR ALB ARM GEO "
    "HTI IDN KAZ MDG MEX MDA MOZ RUS RWA SDN TZA THA UGA ZMB AFG AGO COD ECU ERI IND JPN LBR PNG SOM "
    "ZAF CHE USA",
}
# Not in the IMF's table; from the Factbook of 2000 or judged.
OTHERS = {
    "CUB": ("peg", "Not a member of the IMF. The Factbook calls the peso linked to the dollar."),
    "PRK": ("peg", "Not a member of the IMF. A rate set by the state; judged."),
    "TWN": ("managed", "Not a member of the IMF; judged."),
    "SRB": ("peg", "Not a member of the IMF in 2000. Official rate held against the mark; judged."),
}
# What a rate is tied to. Without an entry a peg follows a basket. The IMF's table separates single
# currencies from baskets; which currency it is follows from steady rates in the World Bank's months.
ANCHOR = {
    "USD": "BHS BHR BLZ CHN EGY SLV IRN IRQ JOR LBN MYS MDV OMN PAK QAT SAU SYR TTO TKM ARE ZWE VNM ARG DJI "
    "LTU PAN CUB PRK",
    "EUR": "BIH BGR EST CPV COM MKD DNK GRC CYP SRB " + IMF["cfa"],
    "ZAR": "LSO NAM SWZ",
    "INR": "BTN NPL",
    "SGD": "BRN",
}
HAND_COUNTRIES = {
    "BRA": "BRL", "CHN": "CNY", "CUB": "CUP", "DEU": "EUR", "FRA": "EUR", "GBR": "GBP", "IND": "INR",
    "IRN": "IRR", "JPN": "JPY", "MMR": "MMK", "PRK": "KPW", "RUS": "RUB", "SAU": "SAR", "USA": "USD",
    "ZAF": "ZAR", "ITA": "EUR", "TUR": "TRL", "PAK": "PKR", "POL": "PLN", "UKR": "UAH", "FIN": "EUR",
    "KOR": "KRW", "CAN": "CAD", "EGY": "EGP",
}  # fmt: skip
FACTBOOK_NAMES = {"MMR": "Burma", "CZE": "Czech Republic", "STP": "Sao Tome and Principe"}
EURO_PAPER = "Notes in old currencies are legal tender until the first half of 2002 (IMF, note 4 of the table)."


def factbook(path):
    out = {}
    for part in re.split(r"\n@", path.read_text(encoding="utf-8").replace("\r", "")):
        head = part.split("\n", 1)[0]
        rates = re.search(r"\nExchange rates: ?(.*?)\n\n", part, re.S)
        if ":Economy" in head and rates:
            out[head.split(":")[0]] = " ".join(rates.group(1).split())
    return out


def january(text):
    """The average of January 2000 in one entry of the Factbook."""
    found = re.search(r"(\d[\d,]*(?:\.\d+)?) \(January 2000\)", text or "")
    return D(found.group(1).replace(",", "")) if found else None


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--source-dir", type=Path, required=True)
    where = parser.parse_args().source_dir
    world = json.loads((ROOT / "data/world-2000.json").read_text(encoding="utf-8"))
    money = {c["code"]: c["currency"] for c in world["countries"]} | HAND_COUNTRIES
    names = {c["code"]: c["name"] for c in world["countries"]} | FACTBOOK_NAMES
    names |= {
        "BRA": "Brazil", "CHN": "China", "GBR": "United Kingdom", "IND": "India", "JPN": "Japan", "PAK": "Pakistan",
        "ZAF": "South Africa", "TUR": "Turkey", "UKR": "Ukraine", "CAN": "Canada", "EGY": "Egypt",
    }  # fmt: skip
    book = factbook(where / "factbook.txt")
    months = {
        (r["country"]["id"], r["date"]): D(str(r["value"]))
        for r in json.loads((where / "gem.json").read_text())[1]
        if r["value"] is not None
    }
    with (where / "ecb.csv").open() as f:
        days = [D(r["USD"]) for r in csv.DictReader(f) if r["Date"].startswith("2000-01")]
    euro = (D(1) / (sum(days) / len(days))).quantize(D("0.000001"))
    rows, doubts = {}, []
    for line in CURRENCIES.strip().splitlines():
        code, name, many, sign, *zeros = line.split("|")
        users = sorted(c for c, m in money.items() if m == code)
        if not users:
            raise SystemExit(f"nobody uses {code}")
        shift = D(zeros[0]) if zeros else D(1)
        bank = next((months[c, "2000M01"] * shift for c in users if (c, "2000M01") in months), None)
        told = next((v for c in users if (v := january(book.get(names.get(c, ""), "")))), None)
        if code == "EUR":
            rate, when, source, quality, note = euro, "2000-01", ECB, "published", EURO_PAPER
        elif code in HAND:
            rate, when, source, quality, note = HAND[code]
        elif code in PARITY:
            rate, when, source, quality, note = None, "2000-01", "parity", "published", ""
        elif told:
            rate, when, source, quality, note = told, "2000-01", FB, "published", ""
        elif bank or code == "YUM":
            bank = bank or months["YUG", "2000M01"]
            rate, when, source, quality, note = bank, "2000-01", WB, "published", ""
        else:
            raise SystemExit(f"no rate for {code}")
        row = {"code": code, "name": name, "many": many, "sign": sign}
        rows[code] = row | {"rate": rate, "when": when, "source": source, "quality": quality, "note": note}
        if code not in HAND and rate and bank and code != "EUR" and abs(D(rate) / bank - 1) > D("0.03"):
            doubts.append(f"{code}: {rate} against {bank:.6g} at the World Bank")
    for code, (anchor, parity) in PARITY.items():
        rows[code]["rate"] = D(rows[anchor]["rate"]) * D(parity)
        rows[code]["parity"] = [anchor, parity]
        users = [c for c, m in money.items() if m == code]
        bank = next((months[c, "2000M01"] for c in users if (c, "2000M01") in months), None)
        if bank and abs(rows[code]["rate"] / bank - 1) > D("0.03"):
            doubts.append(f"{code}: {rows[code]['rate']:.6g} by parity against {bank:.6g} at the World Bank")
    for code, row in rows.items():
        # Millionths of a unit for one dollar: exact enough for a dinar and small enough for a lira.
        row["per_dollar_millionths"] = int((D(row.pop("rate")) * 1_000_000).to_integral_value())
        for key, table in (("official", OFFICIAL), ("market", MARKET)):
            if code in table:
                rate, when, source = table[code]
                row[key] = [int(D(rate) * 1_000_000), when, source]
        if not row["note"]:
            del row["note"]
    listed = {c: kind for kind, text in IMF.items() for c in text.split()}
    anchors = {c: a for a, text in ANCHOR.items() for c in text.split()}
    old = {line.split("|")[0]: line.split("|")[1:] for line in OLD.strip().splitlines()}
    countries = []
    for code in sorted(money):
        kind, note = (listed[code], "") if code in listed else OTHERS[code]
        row = {"code": code, "currency": money[code], "arrangement": kind}
        row["source"] = "imf_2000" if code in listed else "judged"
        if kind in ("board", "peg", "band", "other_legal_tender", "cfa", "basket_peg"):
            row["anchor"] = anchors.get(code, "basket")
        if note:
            row["note"] = note
        if code in old:
            row["old"] = old[code]
        countries.append(row)
    sources = {
        WB: "World Bank, Global Economic Monitor, DPANUSLCU: official exchange rate, average of the month. "
        "https://api.worldbank.org/v2/country/all/indicator/DPANUSLCU?source=15&date=1999M12:2000M02&format=json",
        FB: "CIA, The World Factbook 2000. https://www.gutenberg.org/ebooks/3672",
        "factbook_2001": "CIA, The World Factbook 2001. https://www.gutenberg.org/ebooks/27638",
        ECB: "European Central Bank, reference rates of the 21 banking days of January 2000, averaged. "
        "https://www.ecb.europa.eu/stats/eurofxref/eurofxref-hist.zip",
        "nbrb": "National Bank of the Republic of Belarus. "
        "https://api.nbrb.by/exrates/rates/USD?parammode=2&ondate=2000-01-01",
        "parity": "The fixed rate to the anchor times the anchor's own rate.",
        "definition": "The dollar is the measure.",
        "imf_2000": "International Monetary Fund, Annual Report 2000, Appendix II, pages 141-143: "
        "Exchange Rate Arrangements and Anchors of Monetary Policy as of December 31, 1999. "
        "https://www.imf.org/-/media/websites/imf/imported-flagship-issues/external/pubs/ft/ar/2000/eng/pdf/_file5pdf.pdf",
        "judged": "No list could be read; see the note.",
    }
    text = json.dumps
    out = ["{"]
    out.append(f'"note":{text("Money of 1 January 2000. Rates are averages of January 2000 unless `when` says otherwise, in units of that month.")},')
    out.append(f'"sources":{text(sources, ensure_ascii=False)},')
    for key, items, last in (("currencies", list(rows.values()), ","), ("countries", countries, "")):
        body = ",\n".join(text(r, ensure_ascii=False, separators=(",", ":")) for r in items)
        out.append(f'"{key}":[\n{body}\n]{last}')
    out.append("}")
    (ROOT / "data/currencies-2000.json").write_text("\n".join(out) + "\n", encoding="utf-8")
    print(len(rows), "currencies,", len(countries), "countries")
    print("\n".join(doubts))


if __name__ == "__main__":
    main()
