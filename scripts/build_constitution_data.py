#!/usr/bin/env python3
"""Build data/constitutions-2000.json: opening articles, political culture and state capacity.

Everything here is written by hand. No data series is stored. The weight of religion is
only compared with the shares of believers in data/peoples-2000.json. Usage:

    python3 scripts/build_constitution_data.py            # write the data file
    python3 scripts/build_constitution_data.py --check    # compare it with this script
"""
import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / "data" / "constitutions-2000.json"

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
               "LLLPLLL", "death_retained parliament_consents citizen_by_descent secession_barred two_thirds_regions",
               "form speech assembly belief equality property trial privacy amendment",
               C + "Russia_2014", "Chapters 1, 2 and 9 need a constitutional assembly. A court ruling of February 1999 suspended death sentences without abolishing them. Article 125 lets the Constitutional Court strike down any federal law; limited review is entered because judges mostly deferred to those in power."),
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
    "IRN": row("religious_state to_clergy chosen_by_clergy governing term_four two_in_row one_house no_review unitary_state religious_law",
               "LLLDLDD", "death_retained parliament_consents citizen_by_descent secession_barred two_thirds_referendum", "form religion",
               C + "Iran_1989", "The Guardian Council reviews laws for conformity with Islam, which is not review by courts. The term and its limit are those of the elected president; the Leader has neither. An amendment starts with the Leader, passes a council and needs a referendum."),
    "CUB": row("party_state to_party chosen_by_party governing term_five no_limit one_house no_review unitary_state secular",
               "DDLPDDD", "death_retained executive_free citizen_by_birth secession_barred two_thirds", "",
               "https://mjp.univ-perp.fr/constit/cu1992.htm", "Text of 1976 as amended in 1992. Changes to rights or to the powers of the assembly also needed a referendum."),
    "PRK": row("party_state to_party chosen_by_party unbound term_five no_limit one_house no_review unitary_state religion_controlled",
               "DDDLDDD", "death_retained executive_free citizen_by_descent secession_barred two_thirds", "",
               "https://www.constituteproject.org/constitution/Peoples_Republic_of_Korea_1998?lang=en", "Text of 1998. By the text the assembly elects the chairman of the National Defence Commission; the party leadership decided in practice."),
    "MMR": row("army_state to_army self_appointed unbound term_open no_limit no_house no_review unitary_state secular",
               "DDLLLDD", "death_retained executive_free citizen_by_descent secession_barred by_decree", "",
               "https://www.burmalibrary.org/docs07/1974Constitution.pdf", "The constitution of 1974 was suspended in 1988. The assembly elected in 1990 never met."),
    "ITA": row("republic to_parliament chosen_by_assembly arbiter term_five no_limit equal_houses full_review devolved_state secular",
               "PPPPPPP", "death_abolished parliament_consents citizen_by_descent secession_barred two_thirds", "form",
               "https://www.constituteproject.org/constitution/Italy_2012?lang=en", "Article 138 also allows an absolute majority followed by a possible referendum."),
    "TUR": row("republic to_parliament chosen_by_assembly arbiter term_five no_limit one_house full_review unitary_state secular",
               "LLLPPLL", "death_retained parliament_consents citizen_by_descent secession_barred three_fifths", "form regions religion",
               C + "Turkey_2017", "Text of 1982 as it stood in 1999. No execution had taken place since 1984. The president served one term of seven years."),
    "PAK": row("army_state to_army self_appointed unbound term_open no_limit no_house no_review devolved_state religious_law",
               "LLLLPLL", "death_retained executive_free citizen_by_both secession_barred by_decree", "",
               "https://www.constituteproject.org/constitution/Pakistan_2012?lang=en", "The federal constitution of 1973 was held in abeyance and the assemblies suspended in October 1999. Courts could not rule against the chief executive, and governors acted on his advice."),
    "POL": row("republic to_both popular_vote arbiter term_five two_terms weak_upper full_review unitary_state secular",
               "PPPPPPP", "death_abolished parliament_consents citizen_by_descent secession_barred two_thirds", "",
               C + "Poland_2009"),
    "UKR": row("republic to_both popular_vote governing term_five two_in_row one_house partial_review devolved_state secular",
               "LLPPLLL", "death_abolished parliament_consents citizen_by_descent secession_barred two_thirds", "",
               C + "Ukraine_2019", "The Constitutional Court ruled the death penalty unconstitutional at the end of December 1999. Article 150 lets that court strike down any law; limited review is entered because judges mostly deferred to lawmakers. Rights are entered as they were applied: registration of unions and state ownership of farmland limited them."),
    "FIN": row("republic to_both popular_vote governing term_six two_in_row one_house no_review devolved_state established_church",
               "PPPPPPP", "death_abolished parliament_consents citizen_by_descent secession_barred two_thirds", "",
               "https://www.servat.unibe.ch/icl/fi01000_.html", "Constitution Act of 1919. A new constitution was due in March 2000 and is not assumed here. Aaland is self-governing."),
    "KOR": row("republic to_president popular_vote governing term_five one_term one_house full_review unitary_state secular",
               "LPPPPPL", "death_retained parliament_consents citizen_by_descent secession_silent two_thirds_referendum", "",
               "https://www.constituteproject.org/constitution/Republic_of_Korea_1987?lang=en", "The president must seek the assembly's approval for emergency orders at once, and must lift martial law if the assembly asks. A change of the constitution needs two thirds of the assembly and a referendum."),
    "CAN": row("constitutional_crown to_parliament hereditary ceremonial term_five no_limit weak_upper full_review federal_state secular",
               "PPPPLPP", "death_abolished parliament_consents citizen_by_birth secession_by_vote two_thirds_regions", "",
               "https://www.constituteproject.org/constitution/Canada_2011?lang=en", "The Supreme Court held in 1998 that a clear vote to leave would oblige governments to negotiate. The Charter does not name property."),
    "EGY": row("republic to_leader chosen_by_assembly governing term_six no_limit weak_upper partial_review unitary_state religious_law",
               "LLLLLLL", "death_retained parliament_consents citizen_by_descent secession_barred two_thirds_referendum", "",
               "https://mjp.univ-perp.fr/constit/eg1971i.htm", "Text of 1971 as amended in 1980. The term is that of the president; the People's Assembly sat for five years. The assembly named one candidate, whom voters confirmed in a referendum. A state of emergency had been in force since 1981, extended each time by the assembly."),
    # The largest of the further countries.
    "IDN": row("republic to_president chosen_by_assembly governing term_five two_terms one_house no_review unitary_state secular",
               "LLLLLLL", "death_retained executive_free citizen_by_descent secession_barred two_thirds", "",
               "https://id.wikisource.org/wiki/Undang-Undang_Dasar_Negara_Republik_Indonesia_Tahun_1945/Naskah_asli", "Text of 1945 with the first amendment of 19 October 1999. The People's Consultative Assembly elected the president, set the guidelines of policy and wrote the constitution; it is not counted as a chamber because the House of Representatives passed the laws."),
    "BGD": row("republic to_parliament chosen_by_assembly ceremonial term_five no_limit one_house full_review unitary_state established_church",
               "LLPLPLL", "death_retained parliament_consents citizen_by_both secession_barred two_thirds", "answers head_choice head_powers amendment",
               "https://www.constituteproject.org/constitution/Bangladesh_2014?lang=en", "Text of 1972 as it stood after the thirteenth amendment of 1996. Changes to the preamble and to Articles 8, 48, 56 and 142 needed a referendum as well as two thirds of parliament. A non-party caretaker government ran the months around an election."),
    "PHL": row("republic to_president popular_vote governing term_six one_term equal_houses full_review devolved_state secular",
               "PPPPPLP", "death_retained executive_short citizen_by_descent secession_barred two_thirds_referendum", "",
               "https://www.constituteproject.org/constitution/Philippines_1987?lang=en", "Text of 1987, not amended since. Congress proposes changes by three quarters of all members, or a convention does, and a majority of voters decides. Martial law ends after 60 days unless Congress extends it, and Congress may end it sooner. Muslim Mindanao had an autonomous region."),
    "VNM": row("party_state to_party chosen_by_party governing term_five no_limit one_house no_review unitary_state religion_controlled",
               "DDLPLDD", "death_retained executive_free citizen_by_descent secession_barred two_thirds", "",
               "https://www.servat.unibe.ch/icl/vm00000_.html", "Text of 1992. By the text the National Assembly elects the president and the prime minister and the Standing Committee allows an emergency; the Communist Party leadership decided in practice. All land belonged to the state."),
    "THA": row("constitutional_crown to_parliament hereditary ceremonial term_four no_limit weak_upper full_review unitary_state secular",
               "LPPPPLP", "death_retained parliament_consents citizen_by_descent secession_barred simple_majority", "form regions",
               "https://en.wikisource.org/wiki/Constitution_of_Thailand_(1997)", "Text of 1997. More than half of all members of both chambers could change it, but not the democratic regime with the king as head of state or the form of the state. The king must be a Buddhist, yet no religion is declared official. The appointed senators of the old order sat until the first elected Senate, due in 2000."),
    "NPL": row("constitutional_crown to_parliament hereditary arbiter term_five no_limit weak_upper full_review unitary_state established_church",
               "LLLLPLL", "death_abolished parliament_consents citizen_by_descent secession_barred two_thirds", "form answers amendment",
               "https://www.servat.unibe.ch/icl/np00000_.html", "Text of 1990. Nepal is a Hindu and constitutional monarchical kingdom, and converting another person is forbidden. The king acts on advice, but chooses a prime minister when no majority is clear, proclaims an emergency and alone decides the succession. An emergency lapses unless two thirds of the lower chamber approve it within three months."),
    "MYS": row("constitutional_crown to_parliament hereditary ceremonial term_five no_limit weak_upper partial_review federal_state established_church",
               "LLLLPLL", "death_retained executive_free citizen_by_both secession_silent two_thirds", "head_choice citizenship",
               "https://www.constituteproject.org/constitution/Malaysia_2007?lang=en", "Text of 1957 with its amendments. The hereditary state rulers elect one of themselves king for five years. Two thirds of each chamber can amend; changes to citizenship, the Conference of Rulers and the special position of the Malays also need the rulers' consent, and some need that of Sabah or Sarawak. A state of emergency lasts until it is revoked or both chambers annul it."),
    "TWN": row("republic to_both popular_vote governing term_four two_in_row one_house full_review unitary_state secular",
               "PPPPPPL", "death_retained parliament_consents citizen_by_descent secession_barred two_thirds", "",
               "https://en.wikisource.org/wiki/Additional_Articles_of_the_Constitution_of_the_Republic_of_China_(1999)", "Constitution of 1947 with the additional articles of 15 September 1999. The National Assembly amended the constitution, confirmed senior judges and could remove a president, but passed no laws, so only the Legislative Yuan is counted as a chamber. Amendments needed three quarters of the delegates present."),
    "LKA": row("republic to_both popular_vote governing term_six two_terms one_house partial_review devolved_state established_church",
               "LLPLLLL", "death_retained parliament_consents citizen_by_descent secession_barred two_thirds", "form regions religion belief term_length amendment",
               "https://www.constituteproject.org/constitution/Sri_Lanka_2015?lang=en", "Text of 1978, with terms of six years for president and parliament. Judges examine bills, not laws already passed. Buddhism has the foremost place. Provincial councils exist since 1987. A referendum is also needed to change the unitary state, the place of Buddhism, freedom of belief or the ban on torture, or to lengthen terms beyond six years."),
    "AUS": row("constitutional_crown to_parliament hereditary ceremonial term_three no_limit equal_houses full_review federal_state secular",
               "PPPPPPP", "death_abolished parliament_consents citizen_by_both secession_barred two_thirds_referendum", "",
               "https://www.servat.unibe.ch/icl/as00000_.html", "Text of 1901. An amendment needs a majority in parliament, then a majority of all voters and a majority in most states; the closest value is entered. Voters rejected a republic in November 1999. The Senate can refuse any law but cannot start or change tax bills."),
    "AFG": row("religious_state to_clergy chosen_by_clergy unbound term_open no_limit no_house no_review unitary_state religious_law",
               "DDDDLDD", "death_retained executive_free citizen_by_descent secession_barred by_decree", "",
               "https://www.idea.int/sites/default/files/publications/the-constitution-and-laws-of-the-taliban-1994-2001-hints-from-the-past-and-the-future-en.pdf", "No constitution was in force. The Taliban ruled most of the country by decrees of their leader, whom an assembly of clerics had named commander of the faithful in 1996. A constitution was written in 1998; it is not treated as in force. The north-east was held by the government that most states still recognised."),
    "NGA": row("republic to_president popular_vote governing term_four two_terms equal_houses full_review federal_state secular",
               "LLLLLLL", "death_retained parliament_consents citizen_by_descent secession_barred two_thirds_regions", "speech assembly belief equality property trial privacy death_penalty amendment",
               "https://www.constituteproject.org/constitution/Nigeria_1999?lang=en", "In force since May 1999. Changes also need two thirds of the state assemblies, and four fifths of each chamber for the chapter on rights. Section 10 bars a state religion, while Zamfara had just decided to widen Islamic law."),
    "ETH": row("republic to_parliament chosen_by_assembly ceremonial term_five no_limit weak_upper no_review federal_state secular",
               "LLPLLLL", "death_retained parliament_consents citizen_by_descent secession_by_vote two_thirds_regions", "speech assembly belief equality property trial privacy death_penalty secession amendment",
               "https://www.constituteproject.org/constitution/Ethiopia_1994?lang=en", "The House of the Federation, not the courts, decides whether a law breaks the constitution. Every nation may secede after a two-thirds vote of its council and a referendum. All land belongs to the state and the peoples."),
    "COD": row("republic to_leader self_appointed unbound term_open no_limit no_house no_review unitary_state secular",
               "DDLLLDD", "death_retained executive_free citizen_by_descent secession_silent by_decree", "",
               "https://mjp.univ-perp.fr/constit/cd1997.htm", "Fifteen articles gave the president the power to make laws and to command the army until a new constitution. There was no parliament. War divided the country, and rebels held the east and north."),
    "TZA": row("republic to_president popular_vote governing term_five two_terms one_house partial_review devolved_state secular",
               "LLPLLLL", "death_retained parliament_consents citizen_by_both secession_barred two_thirds", "regions",
               "https://www.constituteproject.org/constitution/Tanzania_1995?lang=en", "Zanzibar has its own president and house for matters outside the union. Changes to the union need two thirds of the members from each side. The High Court may leave a faulty law in force while the government mends it."),
    "SDN": row("army_state to_army self_appointed unbound term_four two_terms no_house partial_review federal_state religious_law",
               "DDLDLDD", "death_retained executive_free citizen_by_descent secession_by_vote two_thirds", "regions religion speech assembly belief review secession",
               "https://www.icnl.org/wp-content/uploads/Sudan_THECONSTITUTION.pdf", "The text provides for an elected president and assembly. In December 1999 President Bashir declared an emergency and dissolved the assembly, and the entries follow that state of affairs. The south was promised a vote on its future. Changes to the basic principles also need a referendum."),
    "KEN": row("republic to_president popular_vote governing term_five two_terms one_house partial_review unitary_state secular",
               "LLPLLLL", "death_retained executive_short citizen_by_descent secession_silent two_thirds", "",
               "https://hrlibrary.umn.edu/research/kenya-constitution.html", "Text of 1963 as amended to 1999. A change needs 65 per cent of all members, entered here as two thirds. Emergency powers last 28 days without the assembly. The two terms were counted from 1992."),
    "UGA": row("republic to_leader popular_vote governing term_five two_terms one_house full_review unitary_state secular",
               "LLPLPLL", "death_retained parliament_consents citizen_by_descent secession_silent two_thirds", "term_length regions amendment",
               "https://faolex.fao.org/docs/pdf/uga132923.pdf", "Elections were held under the movement system, and parties could not hold rallies or back candidates. A change to the length of the presidential term also needs a referendum."),
    "GHA": row("republic to_president popular_vote governing term_four two_terms one_house full_review unitary_state secular",
               "LPPLPLL", "death_retained parliament_consents citizen_by_descent secession_silent two_thirds", "form answers head_choice head_powers term_length term_limit houses review regions speech assembly belief equality property trial privacy death_penalty emergency amendment",
               "https://www.constituteproject.org/constitution/Ghana_1996?lang=en", "Much of the text, including the presidency and the rights, can change only by a referendum with 40 per cent taking part and three quarters in favour. Other articles need two thirds of parliament. Laws on libel still sent journalists to prison."),
    "DZA": row("republic to_both popular_vote governing term_five two_terms equal_houses partial_review unitary_state established_church",
               "LLLLLLL", "death_retained executive_free citizen_by_descent secession_barred two_thirds_referendum", "form religion speech assembly belief equality property trial privacy secession",
               "https://mjp.univ-perp.fr/constit/dz1996.htm", "A state of emergency had been in force since 1992. The upper chamber can stop any law. The lower chamber can bring down the cabinet, but the president appoints and dismisses its head."),
    "MAR": row("ruling_crown to_crown hereditary governing term_five no_limit weak_upper partial_review unitary_state established_church",
               "LLLLLLL", "death_retained executive_free citizen_by_descent secession_barred two_thirds_referendum", "form religion",
               "https://mjp.univ-perp.fr/constit/ma1996.htm", "The king appoints and dismisses the cabinet, chairs it and may dissolve parliament. Parliament can also bring down the cabinet. The king may put a change straight to a referendum. Laws were reviewed only before promulgation."),
    "MEX": row("republic to_president popular_vote governing term_six one_term equal_houses full_review federal_state secular",
               "LPPPPLL", "death_wartime parliament_consents citizen_by_birth secession_silent two_thirds_regions", "",
               "https://pdba.georgetown.edu/Constitutions/Mexico/mexico1917.html", "Text of 1917 as it stood at the end of 1999. A president may never serve again. Article 22 still named the death penalty for several grave crimes, but only military law kept it."),
    "ESP": row("constitutional_crown to_parliament hereditary ceremonial term_four no_limit weak_upper full_review devolved_state secular",
               "PPPPPPP", "death_abolished parliament_consents citizen_by_both secession_barred three_fifths", "form head_choice head_powers regions religion speech assembly belief trial privacy death_penalty secession",
               "https://www.boe.es/buscar/act.php?id=BOE-A-1978-31229", "Text of 1978 as amended in 1992. Article 168 puts the opening title, the basic rights and the Crown behind two votes of two thirds, an election and a referendum. Article 15 allowed the death penalty in military law in wartime, but a law of 1995 had ended it."),
    "COL": row("republic to_president popular_vote governing term_four one_term equal_houses full_review devolved_state secular",
               "LLPPPLL", "death_abolished executive_short citizen_by_both secession_silent simple_majority", "",
               "https://pdba.georgetown.edu/Constitutions/Colombia/col91.html", "Text of 1991 as it stood on 1 January 2000. A president may not serve again. Congress amends the constitution by votes in two successive sessions, the second by a majority of all members."),
    "ARG": row("republic to_president popular_vote governing term_four two_in_row equal_houses full_review federal_state established_church",
               "PPPPPPP", "death_wartime parliament_consents citizen_by_birth secession_silent two_thirds", "",
               "https://servicios.infoleg.gob.ar/infolegInternet/anexos/0-4999/804/norma.htm", "Text of 1853 as amended in 1994. The state supports the Catholic Church without declaring it the religion of the state. Two thirds of Congress call for a reform, and an elected convention then writes it."),
    "PER": row("republic to_leader popular_vote governing term_five two_in_row one_house partial_review unitary_state secular",
               "LLPPPLL", "death_wartime executive_short citizen_by_birth secession_barred two_thirds", "",
               "https://pdba.georgetown.edu/Constitutions/Peru/per93.html", "Text of 1993, which allows immediate re-election once. The Constitutional Court could strike down laws, but Congress had removed three of its judges in 1997. Two successive votes of two thirds amend the text; an absolute majority with a referendum also does."),
    "VEN": row("republic to_president popular_vote governing term_six two_terms one_house full_review federal_state secular",
               "PPPPPLP", "death_abolished parliament_consents citizen_by_birth secession_barred two_thirds_referendum", "form regions",
               "https://pdba.georgetown.edu/Constitutions/Venezuela/ven1999.html", "The new constitution was approved on 15 December 1999 and took effect when it was printed on 30 December, so it was in force. Its single chamber had not yet been elected, and an appointed commission passed laws in its place. Small amendments need only a majority of the chamber and a referendum."),
    "ROU": row("republic to_both popular_vote arbiter term_four two_terms equal_houses partial_review unitary_state secular",
               "LPPPLLL", "death_abolished parliament_consents citizen_by_descent secession_barred two_thirds_referendum", "form regions secession speech assembly belief equality property trial privacy death_penalty",
               "https://www.servat.unibe.ch/icl/ro00000_.html", "Text of 1991. The president served four years and both chambers had equal powers. Two thirds of each chamber could override a finding that a new law was unconstitutional."),
    "UZB": row("republic to_leader popular_vote governing term_five two_in_row one_house partial_review devolved_state secular",
               "DDLLLDD", "death_retained parliament_consents citizen_by_descent secession_by_vote two_thirds", "",
               "https://www.constituteproject.org/constitution/Uzbekistan_1992?lang=en", "Text of 1992. Only Karakalpakstan may vote to leave, and the assembly must approve. A referendum in 1995 had extended the president's term to 2000."),
    "IRQ": row("republic to_leader chosen_by_party unbound term_seven no_limit one_house no_review devolved_state established_church",
               "DDLDLDD", "death_retained executive_free citizen_by_descent secession_barred by_decree", "",
               "https://www.servat.unibe.ch/icl/iz01000_.html", "Interim constitution of 1970. The Revolutionary Command Council, drawn from the leadership of the Baath party, chose the president, made laws and could change the constitution by two thirds of its own members. A vote in October 1995 confirmed the president for seven years with no other candidate. The Kurdish north had been outside Baghdad's control since 1991."),
    "YEM": row("republic to_president popular_vote governing term_five two_terms one_house partial_review unitary_state religious_law",
               "LLLLLLL", "death_retained parliament_consents citizen_by_descent secession_barred two_thirds_referendum", "",
               "https://al-bab.com/constitution-republic-yemen-1994", "Text of 1991 as amended in 1994. An amendment needs three quarters of the House and a referendum. The first direct election of a president was held in September 1999."),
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
    "IDN": (90, 550, 0), "BGD": (80, 200, 40), "PHL": (60, 500, 20), "VNM": (80, 250, 40),
    "THA": (850, 300, 20), "NPL": (700, 350, 20), "MYS": (700, 450, 40), "TWN": (60, 350, 0),
    "LKA": (100, 600, 20), "AUS": (550, 550, -20), "AFG": (250, 600, 60), "NGA": (130, 650, 40),
    "ETH": (200, 650, 20), "COD": (60, 500, 0), "TZA": (60, 350, 40), "SDN": (80, 600, -20),
    "KEN": (60, 450, 20), "UGA": (250, 450, 40), "GHA": (130, 300, 0), "DZA": (50, 350, 0),
    "MAR": (850, 300, 20), "MEX": (60, 450, 20), "ESP": (620, 700, 0), "COL": (40, 400, 20),
    "ARG": (50, 500, 0), "PER": (60, 350, 40), "VEN": (40, 350, 40), "ROU": (200, 300, 20),
    "UZB": (60, 200, 40), "IRQ": (110, 600, 0), "YEM": (120, 550, 0),
}
# Judgements of this project in five steps, from 1 (weak) to 5 (strong), as of 1 January
# 2000. They come from general knowledge of the countries and follow no data series.
ELECTIONS = [
    (5, "USA", "Regular elections since the 18th century."),
    (5, "GBR", "Parliament has decided who governs for generations, with a wide vote since 1918."),
    (5, "FRA", "Competitive elections since the 19th century, broken off in 1940."),
    (5, "CAN", "Regular elections since 1867."),
    (5, "FIN", "Elections with a full vote since 1906."),
    (4, "DEU", "Free elections since 1949, and in the east since 1990."),
    (4, "JPN", "Free elections since 1946, nearly always won by the same party."),
    (4, "ITA", "Free elections with a full vote since 1946."),
    (4, "IND", "Free elections since 1951, with an emergency from 1975 to 1977."),
    (3, "POL", "Partly free elections in 1989 and free ones since 1991."),
    (3, "KOR", "Direct free presidential elections since 1987."),
    (3, "BRA", "Free elections before 1964 and again since the 1980s."),
    (3, "TUR", "Many changes of government by vote since 1950, and three army takeovers."),
    (2, "ZAF", "The whole population first voted in 1994."),
    (2, "RUS", "Competitive votes since 1989, with heavy use of state resources."),
    (2, "UKR", "Competitive votes since 1990, with heavy use of state resources."),
    (2, "PAK", "Elected governments were removed again and again."),
    (2, "IRN", "Lively votes among candidates whom the clergy admits."),
    (1, "EGY", "One party has won every vote, and the president stands alone."),
    (1, "CHN", "The national assembly is chosen indirectly from approved lists."),
    (1, "CUB", "One candidate for each seat."),
    (1, "PRK", "One candidate for each seat."),
    (1, "SAU", "No national vote has been held."),
    (1, "MMR", "The result of the vote of 1990 was ignored."),
    (5, "AUS BEL CHE DNK IRL ISL LUX NLD NOR NZL SWE",
     "Generations have changed governments by vote."),
    (4, "AUT BHS BLZ BRB BWA CHL COL CRI CYP GRC ISR JAM LKA MLT MUS TTO URY VEN",
     "Competitive elections for most of living memory, with interruptions in some countries."),
    (3, "ALB ARG ARM BGD BGR BOL CPV CZE DOM ECU ESP EST FJI GTM GUY HND HUN LTU LVA MDA MKD MNG NAM NIC NPL PAN PER PHL PNG PRT ROU SLB SLV STP SUR SVK SVN THA TWN VUT WSM",
     "Free elections for a decade or two, or for longer with grave breaks."),
    (2, "AZE BEN BFA BIH BLR CAF CIV CMR COM DJI ETH GAB GEO GHA GMB GNB HKG HRV HTI IDN JOR KAZ KEN KGZ KHM KWT LBN LBR LSO MAR MDG MEX MLI MNE MOZ MRT MWI MYS NER NGA PRY PSE SEN SGP SLE SRB SYC TGO TON TUN TZA UGA YEM ZMB ZWE",
     "Elections are recent, unequal or often interrupted."),
    (1, "AFG AGO ARE BDI BHR BRN BTN COD COG DZA ERI GIN GNQ IRQ LAO LBY MDV OMN QAT RWA SDN SOM SWZ SYR TCD TJK TKM TLS UZB VNM",
     "Voters have hardly ever chosen their government."),
]
LIBERTY = [
    (5, "USA", "Free speech has been guarded by courts for generations."),
    (5, "GBR", "A free press and open debate for generations."),
    (5, "CAN", "Free speech by long custom, and by charter since 1982."),
    (5, "FIN", "A free press by long custom, careful about Moscow during the Cold War."),
    (5, "FRA", "A free press since 1881, broken off in 1940."),
    (4, "DEU", "Free speech since 1949, and in the east since 1989."),
    (4, "JPN", "Free speech since 1947, with close press clubs."),
    (4, "ITA", "A free press since the war, with few large owners."),
    (4, "IND", "A lively free press, with laws against offence and censorship from 1975 to 1977."),
    (3, "POL", "Censorship ended in 1990. An underground press was strong before that."),
    (3, "KOR", "The press has been free since the late 1980s, and praise of the North is still punished."),
    (3, "BRA", "Censorship ended with the 1980s."),
    (3, "ZAF", "Free speech since the 1990s after decades of bans."),
    (2, "TUR", "Many papers, and prison for some opinions."),
    (2, "RUS", "Open debate since the late 1980s, with owners close to power."),
    (2, "UKR", "Open debate since the late 1980s, with pressure on editors."),
    (2, "PAK", "An outspoken press under repeated military rule."),
    (2, "EGY", "Some opposition papers under emergency law."),
    (2, "IRN", "Reformist papers open and are shut down again."),
    (1, "CHN", "The party directs all news."),
    (1, "CUB", "The state owns all news media."),
    (1, "PRK", "No independent word is permitted."),
    (1, "SAU", "News is approved and public criticism is punished."),
    (1, "MMR", "Censors read every page before printing."),
    (5, "AUS BEL CHE DNK IRL ISL LUX NLD NOR NZL SWE",
     "People have spoken and published freely for generations."),
    (4, "AUT BHS BLZ BRB BWA CRI CYP ESP GRC HKG ISR JAM MLT MUS PNG PRT TTO URY VEN WSM",
     "Free speech for most of living memory, or with narrow limits."),
    (3, "ARG BEN BGR BOL CHL COL CPV CZE DOM ECU EST FJI GHA GTM GUY HND HUN LKA LSO LTU LVA MDA MKD MLI MNG MWI NAM NIC NPL PAN PER PHL PRY ROU SEN SLB SLV STP SUR SVK SVN THA TWN VUT",
     "Censorship ended within memory, or freedom has had long breaks."),
    (2, "AGO ALB ARM AZE BFA BGD BIH BLR CAF CIV CMR COG COM DJI DZA ETH GAB GEO GIN GMB GNB HRV HTI IDN JOR KAZ KEN KGZ KHM KWT LBN LBR MAR MDG MDV MEX MNE MOZ MRT MYS NER NGA PSE SGP SLE SRB SWZ SYC TCD TGO TLS TON TUN TZA UGA YEM ZMB ZWE",
     "Some independent voices under pressure from the state or armed groups."),
    (1, "AFG ARE BDI BHR BRN BTN COD ERI GNQ IRQ LAO LBY OMN QAT RWA SDN SOM SYR TJK TKM UZB VNM",
     "Open criticism is dangerous or impossible."),
]
COURTS = [
    (5, "USA", "Courts overturn acts of presidents and lawmakers."),
    (5, "GBR", "Independent judges, though bound by acts of parliament."),
    (5, "DEU", "The constitutional court is obeyed by every government."),
    (5, "CAN", "The Supreme Court applies a charter of rights."),
    (5, "FIN", "Independent courts and a respected chancellor of justice."),
    (5, "FRA", "Independent administrative and constitutional judges."),
    (5, "JPN", "Independent courts that rarely contradict the government."),
    (4, "ITA", "Independent magistrates and very slow trials."),
    (4, "KOR", "An active constitutional court since 1988."),
    (4, "POL", "Independent courts since 1989."),
    (4, "IND", "An activist Supreme Court over badly crowded lower courts."),
    (4, "ZAF", "A new constitutional court with wide respect."),
    (3, "BRA", "Independent higher courts, and little protection for the poor."),
    (3, "TUR", "Assertive high courts beside state security courts."),
    (2, "RUS", "Judges depend on governors, money and the executive."),
    (2, "UKR", "Judges depend on the executive and on money."),
    (2, "PAK", "Judges had to swear loyalty to army rulers."),
    (2, "EGY", "Respected senior judges, passed over by emergency courts."),
    (2, "IRN", "The judiciary answers to the Leader."),
    (2, "SAU", "Religious judges beside a king who has the last word."),
    (1, "CHN", "Courts follow the party."),
    (1, "CUB", "Courts follow the party and the state."),
    (1, "PRK", "Courts carry out orders."),
    (1, "MMR", "Judges serve the army command."),
    (5, "AUS AUT BEL CHE DNK IRL ISL LUX NLD NOR NZL SWE",
     "Independent courts that governments obey."),
    (4, "BHS BLZ BRB BWA CHL CRI CYP CZE ESP EST GRC HKG HUN ISR JAM LTU LVA MLT MUS NAM PRT SGP SVN TTO TWN URY WSM",
     "Courts are independent in most matters."),
    (3, "ARG ARM BEN BGR BOL BTN COL CPV DOM FJI GHA GUY JOR KWT LKA LSO MEX MKD MNG MWI MYS NPL PAN PHL PNG ROU SEN SLB SLV STP SUR SVK SYC THA TON VUT",
     "Courts act independently at times and give way under pressure."),
    (2, "ALB ARE AZE BFA BGD BHR BIH BRN CIV CMR COM DJI DZA ECU ETH GAB GEO GMB GNB GTM HND HRV IDN KAZ KEN KGZ LBN MAR MDA MDG MDV MLI MNE MOZ MRT NER NGA NIC OMN PER PRY PSE QAT SRB SWZ TGO TUN TZA UGA VEN YEM ZMB ZWE",
     "Judges depend on the government, on money or on powerful families."),
    (1, "AFG AGO BDI BLR CAF COD COG ERI GIN GNQ HTI IRQ KHM LAO LBR LBY RWA SDN SLE SOM SYR TCD TJK TKM TLS UZB VNM",
     "Courts do not restrain those in power, or do not function."),
]
HONESTY = [
    (5, "FIN", "Bribery of officials is very rare."),
    (5, "CAN", "Scandals are uncommon and are investigated."),
    (5, "GBR", "Strict rules for officials, with doubts over party money."),
    (5, "DEU", "Honest offices, with a scandal over party donations in 1999."),
    (4, "USA", "Honest offices, with much private money in campaigns."),
    (4, "FRA", "Honest offices, with trials over party funding in the 1990s."),
    (4, "JPN", "Honest local offices, with repeated scandals between business and politics."),
    (3, "ITA", "Trials in the early 1990s ended the old parties."),
    (3, "POL", "Mostly honest offices, with favours in privatisation."),
    (3, "KOR", "Two former presidents were convicted of taking bribes in 1996."),
    (3, "ZAF", "New institutions, with first scandals over arms contracts."),
    (3, "CUB", "Little large-scale bribery that is known, and much petty trade in state goods."),
    (2, "BRA", "A president left office over bribery in 1992, and votes are often traded."),
    (2, "TUR", "Ties between politicians, police and crime were exposed in 1996."),
    (2, "IND", "Small bribes are common and large scandals frequent."),
    (2, "CHN", "Bribery grew with the market, and large cases end in prison."),
    (2, "IRN", "Foundations manage great wealth without public accounts."),
    (2, "EGY", "Small bribes are part of dealing with offices."),
    (2, "SAU", "State and royal money are hard to tell apart."),
    (2, "PRK", "Small bribes grew as rations failed."),
    (2, "RUS", "State companies were sold cheaply to insiders."),
    (2, "UKR", "Business clans and officials share contracts."),
    (1, "PAK", "Two governments in the 1990s fell over charges of corruption."),
    (1, "MMR", "Officers and their partners control trade and licences."),
    (5, "AUS CHE DNK ISL LUX NLD NOR NZL SGP SWE",
     "Bribery is rare and is punished."),
    (4, "AUT BEL BHS BRB BTN BWA CHL CRI CYP ESP EST HKG IRL ISR MLT PRT SVN TWN URY",
     "Most offices are honest, with some scandals over parties and contracts."),
    (3, "ARE BHR BLZ BRN CPV CZE ERI FJI GRC GUY HUN JAM JOR KWT LSO LTU LVA MNG MUS MWI MYS NAM OMN PAN QAT RWA SLB SLV STP SUR SVK SYC TON TTO TUN VUT WSM",
     "Favours and gifts matter in some offices."),
    (2, "ALB ARG ARM BEN BFA BGR BIH BLR BOL CAF CIV COL COM DJI DOM DZA ECU ETH GAB GHA GIN GMB GNB GTM HND HRV KAZ KGZ LAO LBN LBY LKA MAR MDA MDG MDV MEX MKD MLI MNE MOZ MRT NER NIC NPL PER PHL PNG PSE ROU SEN SRB SWZ SYR THA TLS TZA UGA VEN VNM YEM ZMB ZWE",
     "Bribes and connections often decide."),
    (1, "AFG AGO AZE BDI BGD CMR COD COG GEO GNQ HTI IDN IRQ KEN KHM LBR NGA PRY SDN SLE SOM TCD TGO TJK TKM UZB",
     "Public money is widely treated as private."),
]
REACH = [
    (5, "USA", "Taxes, courts and federal agencies work in every state."),
    (5, "GBR", "A professional civil service and tax office reach every district."),
    (5, "FRA", "Prefects and a trained administration carry out orders in every department."),
    (5, "DEU", "Federal and state offices apply the same law everywhere."),
    (5, "JPN", "Ministries and prefectures carry out plans in detail."),
    (5, "CAN", "Federal and provincial services reach a widely scattered population."),
    (5, "FIN", "Municipal services and tax records cover the whole country."),
    (5, "KOR", "A strong central administration guided decades of industrial growth."),
    (4, "ITA", "A full administration, with slow offices and organised crime in parts of the south."),
    (4, "POL", "An administration rebuilt during the 1990s, with new regions since 1999."),
    (4, "CHN", "Party and state reach every township, though provinces bend central orders."),
    (4, "TUR", "A strong central state, contested in the south-east."),
    (4, "CUB", "State organisations reach every neighbourhood, with few means."),
    (3, "BRA", "Capable federal agencies, weak in the poorest states and the Amazon."),
    (3, "RUS", "Governors ignored Moscow and taxes went unpaid for much of the 1990s."),
    (3, "IND", "A respected senior service on top of thinly staffed districts."),
    (3, "ZAF", "Strong ministries beside local offices still being built after apartheid."),
    (3, "IRN", "Ministries work beside foundations and guards that answer to others."),
    (3, "SAU", "Oil pays for wide services, and few taxes or statistics exist."),
    (3, "EGY", "A very large bureaucracy with little pay and slow results."),
    (3, "UKR", "Inherited offices, unpaid wages and strong business clans."),
    (3, "PRK", "Tight control, while supply and rationing broke down in the 1990s."),
    (2, "PAK", "Few people pay income tax, and tribal areas are run apart."),
    (2, "MMR", "The army holds the towns, and armed groups run parts of the borderlands."),
    (5, "AUS AUT BEL CHE DNK ESP HKG IRL ISL ISR LUX NLD NOR NZL SGP SWE TWN",
     "Tax, registration and public services cover the whole country."),
    (4, "ARE ARG BHR BHS BLR BRB BRN BWA CHL CPV CRI CYP CZE EST GRC HRV HUN JOR KWT LTU LVA MLT MUS MYS OMN PRT QAT SVK SVN SYC THA TUN URY",
     "A working administration with gaps in money, skill or distant districts."),
    (3, "ALB ARM BGR BIH BLZ BOL COL DOM DZA ECU ERI FJI GHA GUY IDN IRQ JAM KAZ LBN LBY LKA MAR MDA MDV MEX MKD MNE MNG NAM PAN PER PHL PRY ROU SLV SRB SUR SWZ SYR TKM TON TTO UZB VEN VNM VUT WSM",
     "Offices exist nearly everywhere, and orders are carried out unevenly."),
    (2, "AZE BEN BFA BGD BTN CIV CMR DJI ETH GAB GEO GIN GMB GNQ GTM HND KEN KGZ KHM LAO LSO MDG MLI MOZ MRT MWI NER NGA NIC NPL PNG RWA SDN SEN STP TCD TGO TZA UGA YEM ZMB ZWE",
     "Few taxes, few trained officials, and little presence outside the towns."),
    (1, "AFG AGO BDI CAF COD COG COM GNB HTI LBR PSE SLB SLE SOM TJK TLS",
     "War, recent collapse or a state only being founded."),
]
FAITH = [
    (5, "SAU", "Religious law and religious police shape daily life."),
    (5, "PAK", "Religion is the declared basis of the state and of much schooling."),
    (5, "EGY", "Religious practice is widespread and shapes family law."),
    (4, "IRN", "The clergy governs, while many city dwellers keep a distance."),
    (4, "IND", "Temples, mosques and festivals organise much of social life."),
    (4, "TUR", "Widely practised under a strictly secular constitution."),
    (4, "USA", "Churchgoing is common and counts in elections."),
    (4, "BRA", "The Catholic Church and growing Protestant churches are strong in public life."),
    (4, "ZAF", "Most people belong to an active church."),
    (4, "POL", "The Catholic Church held great authority through and after communist rule."),
    (4, "MMR", "Monasteries school and support much of the population."),
    (3, "ITA", "The Church keeps a voice, while practice declines."),
    (3, "CAN", "Practice declines, with differences between regions."),
    (3, "UKR", "Churches revive after the Soviet period and compete with each other."),
    (2, "RUS", "The Orthodox Church regained standing, and few attend."),
    (3, "KOR", "Active churches and temples beside a large secular half."),
    (2, "GBR", "An established church with few regular worshippers."),
    (2, "FRA", "Public life is strictly secular and practice is low."),
    (2, "DEU", "Churches run many services, and the east is largely secular."),
    (2, "FIN", "Most belong to the national church and few attend."),
    (2, "CUB", "The state was atheist until 1992, and belief is mostly private."),
    (1, "JPN", "Rites are common, but few say that they follow a religion."),
    (1, "CHN", "The ruling party is atheist and controls all worship."),
    (1, "PRK", "Independent worship is not tolerated."),
    (5, "AFG ARE BGD BHR COM DJI DZA ETH GIN GMB IDN IRQ JOR KWT LBY MAR MDV MLI MRT NER NGA OMN QAT SDN SEN SOM YEM BRN VAT",
     "Religion orders daily life, family law or schooling for most people."),
    (4, "AGO BDI BEN BFA BOL BRB BTN BWA CAF CIV CMR COD COG COL CPV CRI CYP DOM ECU ERI FJI GAB GEO GHA GNB GNQ GRC GTM GUY HND HTI IRL JAM KEN KHM LBN LBR LKA LSO MDG MEX MLT MOZ MWI MYS NAM NIC NPL PAN PER PHL PNG PRY PSE ROU RWA SLB SLE SLV STP SUR SWZ SYC SYR TCD TGO THA TLS TTO TUN TZA UGA VEN VUT ZMB ZWE ATG BHS BLZ DMA FSM GRD KIR KNA LCA MHL NRU PLW TON TUV VCT WSM",
     "Most people practise, and religious bodies have a public voice."),
    (3, "ALB ARG ARM AUT AZE BIH CHL ESP HRV ISR KGZ LAO LTU MDA MKD MNE MUS PRT SGP SRB SVK TJK TKM UZB AND LIE MCO SMR",
     "Belonging is common, and practice or public influence is limited."),
    (2, "AUS BEL BGR BLR CHE DNK HKG HUN ISL KAZ LUX LVA MNG NLD NOR NZL SVN SWE TWN URY VNM",
     "A minority practises regularly, and politics is largely secular."),
    (1, "CZE EST",
     "Few people belong to a religious body."),
]


# Plain facts of the countries without a full row, as of 1 January 2000. What a table does
# not name follows from the system of rule: a unitary state, no official religion, one
# chamber, no limit under a parliament and two terms in a row under an elected president.
PLAIN_SOURCES = {
    "death_penalty": "https://www.amnesty.org/en/wp-content/uploads/2021/06/act500052000en.pdf",
    "houses": "https://www.gutenberg.org/ebooks/3672",
    "regions": "https://www.gutenberg.org/ebooks/3672",
    "religion": "https://en.wikipedia.org/wiki/State_religion",
    "head_choice": "https://www.gutenberg.org/ebooks/3672",
    "head_powers": "https://www.gutenberg.org/ebooks/3672",
    "term_length": "https://www.gutenberg.org/ebooks/3672",
    "term_limit": "https://mjp.univ-perp.fr/constit/constitintro.htm",
}
PLAIN = {
    # Amnesty International, list of 1 January 2000. "death_wartime" is abolition for
    # ordinary crimes only. Greece kept it for treason in war until 2004.
    "death_penalty": {
        "death_abolished": "AGO AUT AZE BEL BGR CHE CPV CRI CZE DJI DNK DOM ECU EST GEO GNB HND HRV HTI HUN IRL ISL KHM LTU LUX "
                           "MDA MKD MOZ MUS NAM NIC NLD NOR NZL PAN PRT PRY SLB STP SVK SVN SWE SYC TKM URY VUT",
        "death_wartime": "BIH BOL CYP FJI GRC ISR LVA MLT SLV",
        # In the law, but unused for ten years or more.
        "death_retained": "ALB BFA BRN BTN CAF CIV COG GMB MDG MDV MLI NER PNG SEN SUR TGO TON WSM "
                          # In the law and used, or able to be used.
                          "ARE ARM BDI BEN BHR BHS BLR BLZ BWA CHL CMR COM ERI GAB GIN GNQ GTM GUY JAM JOR KAZ KGZ KWT LAO LBN "
                          "LBR LBY LSO MNG MRT MWI OMN QAT RWA SGP SLE SOM SRB SWZ SYR TCD TJK TTO TUN ZMB ZWE",
    },
    # The chambers that sat. A council that only advises a ruler is no chamber. Two chambers
    # are equal where the upper one can stop any law.
    "houses": {
        "no_house": "ARE BHR BRN CIV COM OMN QAT SOM",
        "one_house": "AGO ALB ARM AZE BDI BEN BGR BTN BWA CAF CMR COG CPV CRI CYP DJI DNK ECU ERI EST GEO GIN GMB GNB GNQ GRC GTM GUY "
                     "HND HUN ISL ISR KWT LAO LBN LBY LTU LUX LVA MDA MDG MDV MKD MLI MLT MNG MOZ MUS MWI NER NIC NOR NZL PAN PNG "
                     "PRT RWA SGP SLB SLE SLV STP SUR SVK SWE SYC SYR TCD TGO TJK TKM TON TUN VUT WSM ZMB ZWE",
        "weak_upper": "AUT BEL BFA BHS BLR BLZ CZE FJI GAB HRV IRL JAM KAZ KHM LSO MRT NAM SEN SVN SWZ TTO",
        "equal_houses": "BIH BOL CHE CHL DOM HTI JOR KGZ LBR NLD PRY SRB URY",
    },
    # Regions with rights of their own: Nakhichevan, Greenland and the Faroes, Abkhazia and
    # Ajaria, Gagauzia, the Atlantic coast of Nicaragua, the provinces of Papua New Guinea,
    # the Azores and Madeira, Principe, Gorno-Badakhshan and Tobago.
    "regions": {
        "federal_state": "ARE AUT BEL BIH CHE COM SRB",
        "devolved_state": "AZE DNK GEO MDA NIC PNG PRT STP TJK TTO",
    },
    # Bolivia's constitution upheld the Catholic Church until 2009 and the Dominican Republic
    # does so by its concordat. The Church of Sweden left the state on 1 January 2000.
    "religion": {
        "established_church": "ARE BHR BOL BRN BTN COM CRI DJI DNK DOM GRC ISL JOR KHM KWT LBY MLT NOR QAT TUN",
        "religious_law": "MDV MRT OMN",
    },
    # Only where the usual way of the system of rule is wrong.
    "head_choice": {
        "popular_vote": "AUT BGR BIH IRL ISL MKD SGP SVK SVN",
        "chosen_by_assembly": "MDV SRB SUR SYR",
        "self_appointed": "COG LBY",
    },
    "head_powers": {"governing": "BWA"},
    # Years between votes for the president, or for parliament where it decides who governs.
    # Bosnia and Herzegovina voted every two years; three is the shortest term of the game.
    "term_length": {
        "term_three": "BIH BTN NZL TON",
        "term_four": "ALB AUT BEL BGR CHE CRI CZE DNK DOM ECU EST GRC GTM HND HUN ISL ISR JOR KWT LBN LVA MDA MKD MNG NLD NOR SLB SRB "
                     "SVK SVN SWE VUT",
        "term_five": "AGO ARM AZE BEN BHS BLR BLZ BOL BWA CPV CYP FJI GEO GIN GMB GNB GUY HRV HTI IRL JAM KGZ KHM LAO LSO LTU LUX MDG "
                     "MDV MLI MLT MOZ MUS MWI NAM NER NIC PAN PNG PRT PRY SGP SLE SLV STP SUR SWZ SYC TCD TGO TTO TUN URY WSM ZMB",
        "term_six": "CAF CHL DJI LBR MRT ZWE",
        "term_seven": "BFA CMR GAB GNQ KAZ SEN SYR TJK",
    },
    # "one_term" also covers presidents who may stand again after a pause.
    "term_limit": {
        "no_limit": "BFA CYP GMB GNQ GUY MDV MRT SEN SUR SYR TKM ZWE",
        "two_in_row": "ARM CPV GEO GNB KAZ LTU MDA MWI PRT STP",
        "two_terms": "AZE BEN BLR BWA CAF CMR DJI GAB GIN HRV LBR MLI MNG NAM NER SLE TCD TGO ZMB",
        "one_term": "BOL CHL CRI DOM ECU GTM HND HTI NIC PAN PRY SLV TJK URY",
    },
}
# Personal rulers whose written term is that of a president, not of parliament.
PRESIDENT_TERMS = "AZE BFA BLR CMR GAB GIN GMB GNQ IRQ KAZ LBR MDV MRT PER SRB SYR TCD TGO TUN UGA UZB"


def plain():
    table = json.loads((ROOT / "data" / "world-2000.json").read_text(encoding="utf-8"))["countries"]
    rest = {row["code"] for row in table} - set(COUNTRIES)
    result = {}
    for article, values in PLAIN.items():
        listed = [code for codes in values.values() for code in codes.split()]
        assert len(listed) == len(set(listed)), f"{article}: a country is named twice"
        assert set(listed) <= rest, f"{article}: {set(listed) - rest} have a full row or no table"
        if article in ("death_penalty", "houses"):
            assert set(listed) == rest, f"{article}: nothing about {rest - set(listed)}"
        result[article] = {
            "source": PLAIN_SOURCES[article],
            "values": {value: codes.split() for value, codes in values.items()},
        }
    return result


def judged(rows):
    listed = [code for _, codes, _ in rows for code in codes.split()]
    assert len(listed) == len(set(listed)), "a country is judged twice"
    return [{"step": step, "countries": codes.split(), "reason": reason} for step, codes, reason in rows]


def check_faith():
    """Religion cannot weigh more in public life than the share of people who have one."""
    peoples = json.loads((ROOT / "data" / "peoples-2000.json").read_text(encoding="utf-8"))["countries"]
    steps = {code: step for step, codes, _ in FAITH for code in codes.split()}
    assert set(peoples) <= set(steps), f"no weight of religion: {set(peoples) - set(steps)}"
    for code, country in peoples.items():
        without = sum(p["share"] * p["faiths"].get("none", 0) for p in country["peoples"]) // 1000
        assert steps[code] * 200 - 100 <= 1000 - without, f"{code}: religion weighs more than its believers"


def build():
    check_faith()
    for code, value in COUNTRIES.items():
        crown, autonomy, authority = ESTIMATES[code]
        value["estimates"] = {"crown": crown, "autonomy": autonomy, "authority_shift": authority}
    judgements = {
        "elections": ELECTIONS,
        "liberty": LIBERTY,
        "faith": FAITH,
        "reach": REACH,
        "courts": COURTS,
        "honesty": HONESTY,
    }
    return {
        "id": "constitutions-2000-v1",
        "as_of": "2000-01-01",
        "countries": COUNTRIES,
        "plain": plain(),
        "president_terms": PRESIDENT_TERMS.split(),
        "judged": {name: judged(rows) for name, rows in judgements.items()},
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    text = json.dumps(build(), ensure_ascii=False, indent=1) + "\n"
    if args.check:
        if TARGET.read_text(encoding="utf-8") != text:
            print("data/constitutions-2000.json is out of date", file=sys.stderr)
            return 1
        return 0
    TARGET.write_text(text, encoding="utf-8")
    print(f"{len(COUNTRIES)} countries with articles, {len(text)} bytes")
    return 0


if __name__ == "__main__":
    sys.exit(main())
