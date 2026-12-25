# The world of 1 January 2000

The [grand-strategy campaign](grand-strategy.md) starts on 1 January 2000 and leaves everything after
that day open. Names, flags, terms of office and events follow what was true or already decided then.
What came later may happen in a campaign, but only through its own causes. A test compares the map, the
searches and the events with a list of later names.

## Events with a day

Three events have a day of their own, because each was on the calendar before the campaign began:

| Event | Agreed before 2000 | Condition in play |
|---|---|---|
| Millennium Summit, 6 September 2000 | [General Assembly resolution 53/239](https://digitallibrary.un.org/record/274342), 8 June 1999 | None |
| Euro notes and coins, 1 January 2002 | [Regulation (EC) No 974/98](https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:31998R0974), article 10, 3 May 1998 | The shared currency still exists |
| Olympic Games in Athens, August 2004 | [Chosen in September 1997](https://en.wikipedia.org/wiki/Bids_for_the_2004_Summer_Olympics) | Greece is independent |

Four other dated events of the published content pack are taken out while it is read: `dotcom`,
`september`, `epidemic` and `tsunami`. The file itself does not change, and a save made before the
correction still opens. The pack also named the Republican candidate chosen during 2000 as leader of his
party; the campaign now opens with the [Speaker of the House](https://en.wikipedia.org/wiki/Dennis_Hastert).

## Elections

Opening dates are those fixed, or the latest ones allowed, by the law in force on 1 January 2000.
A government may still go to the polls early.

| Country | Vote | Why this day |
|---|---|---|
| United Kingdom | House of Commons, 30 May 2002 | Five years ([Parliament Act 1911](https://www.legislation.gov.uk/ukpga/Geo5/1-2/13/enacted)) from the first sitting on 7 May 1997, and 17 working days |
| France | Presidency, 5 May 2002, then every seven years | Seven-year term until the [referendum of September 2000](https://en.wikipedia.org/wiki/2000_French_constitutional_referendum); the focus "The Five-Year Mandate" shortens it in play |
| France | National Assembly, 24 March 2002 | Powers ended on the first Tuesday of April; a [law of 15 May 2001](https://www.legifrance.gouv.fr/loda/id/JORFTEXT000000404920) moved that to June |
| India | Lok Sabha, 3 October 2004 | Five years from the first sitting in October 1999 |
| Japan | House of Representatives, 15 October 2000 | Four years from the [election of 20 October 1996](https://en.wikipedia.org/wiki/1996_Japanese_general_election) |
| South Africa | Parliament, 2 June 2004 | Five years from the [election of 2 June 1999](https://en.wikipedia.org/wiki/1999_South_African_general_election) |
| China | Party congress, September 2002 | Five years from the [congress of September 1997](https://en.wikipedia.org/wiki/15th_National_Congress_of_the_Chinese_Communist_Party) |
| Cuba | National Assembly, 11 January 2003 | Five years from the [election of 11 January 1998](https://en.wikipedia.org/wiki/1998_Cuban_parliamentary_election) |
| Pakistan | None | The army suspended the assemblies in [October 1999](https://en.wikipedia.org/wiki/1999_Pakistani_coup_d%27%C3%A9tat) and named no day |

## Organisations

The Organisation of African Unity can become the African Union: its members had already asked for one in
the [Sirte Declaration of 9 September 1999](https://en.wikipedia.org/wiki/Sirte_Declaration). It needs a
cohesion of 36 or more. The Shanghai Five can widen their work when China and Russia get on well, and the
neighbour that thinks best of both asks to join. Three or more large states outside the military alliances
that are on good terms can found a forum. Names, odds and conditions are authored, no year is a condition
beyond the first, and the player is never signed up without asking.

## The map

`crates/desktop/src/names_2000.rs` holds one list of corrections to the modern reference atlas. It is
applied while the atlas is read, so labels, search, tooltips, the inspector and lists of towns agree. A
search for a later name still finds the place.

- **Countries:** Macedonia, Swaziland, Cape Verde and Yugoslavia. Southern Sudan is part of Sudan;
  Montenegro and Kosovo are part of Yugoslavia, Kosovo and East Timor under United Nations
  administration; Curaçao and Sint Maarten belong to the Netherlands Antilles; Saint-Barthélemy and
  Saint-Martin to Guadeloupe.
- **Capitals:** Yangon and Koror. [Naypyidaw](https://en.wikipedia.org/wiki/Naypyidaw) and the planned
  city of Amaravati in Andhra Pradesh are not drawn.
- **Towns:** thirty carry their name of 2000, among them Calcutta, Bangalore, Dnipropetrovsk, Astana,
  Semipalatinsk, Chittagong, Pietersburg and Nelspruit.
- **Divisions:** thirteen have the name or kind of 2000, such as Northern Province, Pondicherry and
  Newfoundland; Sevastopol is a city with special status in Ukraine. Eighteen that were cut out later,
  such as Jharkhand, are shown as part of the division they belonged to.
- **Disputed lines:** Yugoslavia stands where the reference has Serbia. The Lebanese claim to the Shebaa
  farms is left out: the earliest statement found is of May 2000.

Sources: Wikipedia's lists of renamed places in
[India](https://en.wikipedia.org/wiki/Renaming_of_cities_in_India),
[South Africa](https://en.wikipedia.org/wiki/List_of_renamed_places_in_South_Africa),
[Kazakhstan](https://en.wikipedia.org/wiki/List_of_renamed_cities_in_Kazakhstan) and
[Ukraine](https://en.wikipedia.org/wiki/List_of_Ukrainian_place_names_affected_by_derussification), and
the articles on [Şirvan](https://en.wikipedia.org/wiki/%C5%9Eirvan,_Azerbaijan),
[Naujaat](https://en.wikipedia.org/wiki/Naujaat),
[Whanganui](https://en.wikipedia.org/wiki/Whanganui) and
[Banqiao](https://en.wikipedia.org/wiki/Banqiao_District).

## Flags

`scripts/draw_flags_of_2000.py` draws the flags of [DR Congo](https://en.wikipedia.org/wiki/Flag_of_the_Democratic_Republic_of_the_Congo)
(1997 to 2006), the [Comoros](https://en.wikipedia.org/wiki/Flag_of_the_Comoros) (1996 to 2001) and
[Lesotho](https://en.wikipedia.org/wiki/Flag_of_Lesotho) (1987 to 2006), and the words on the flag of
[Iraq](https://en.wikipedia.org/wiki/Flag_of_Iraq) (1991 to 2004). They are simplified drawings. The rest
were compared with the [list of national flags](https://en.wikipedia.org/wiki/List_of_national_flags_of_sovereign_states).

## Limits

- The outlines of countries and divisions are modern. Small border changes since 2000 are not undone.
- A division that was cut out of several older ones, such as Olbia-Tempio in Sardinia, is shown with the
  one that gave most of its land.
- Rason in North Korea keeps its modern name, because the date of the change could not be verified.
- Later shades and small changes of drawing on flags are not undone.
- The focus trees look decades ahead, and many focuses open in a given year. That year is authored
  pacing for a choice the government makes. Those that answer an event or a crisis now ask for its cause.
