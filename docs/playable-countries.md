# Playable countries

Eighteen powers are written by hand; 150 more countries are [built from tables](world-countries.md). Fifteen come from the content pack on disk: Brazil, China, Cuba, France, Germany, India, Iran, Japan, Myanmar, North Korea, Russia, Saudi Arabia, South Africa, the United Kingdom and the United States. Three were smaller states and are now added on top:

| Country | On 1 January 2000 | Rule | Provinces | Challenge |
|---|---|---|---:|---|
| Italy | Second government of Massimo D'Alema, ten days old | Elected, two chambers of equal power | 16 | Demanding |
| Turkey | Three-party government of Bülent Ecevit | Elected, one chamber, ten percent threshold | 15 | Demanding |
| Pakistan | Pervez Musharraf, Chief Executive since the coup of October 1999 | Military, no assembly | 8 | Harsh |

Each has the same as the other fifteen: parties, laws, interest groups, an economy, debt and a currency, forces with named formations, provinces, embassies, interests abroad, a national focus tree, stories, and a briefing before you start. They are full powers for everyone else too: nobody collects influence in them or takes them into a sphere, and organisations, unions, wars and stories treat them as powers.

## What is sourced and what is authored

Names, offices, dates, seat counts, memberships, population and output come from the sources below. **Everything that measures play is authored**: forces, prestige, opinions, approval, group strength, industry levels, needs, province weights, mood, influence in smaller states, challenge and every effect. These numbers were set beside those of the first fifteen (for example, forces between those of similar neighbours) and are not estimates of real quantities. Officers, ambassadors, activists and later politicians have invented names.

### Italy

- D'Alema formed his second government on 22 December 1999. He lost the regional elections of 16 April 2000 and resigned on 19 April ([regional elections](https://en.wikipedia.org/wiki/2000_Italian_regional_elections), [report of the time](https://www.npr.org/2000/04/19/1073134/italian-politics)). The next general election was on 13 May 2001. The game keeps these dates as the calendar, not the results.
- Seats follow the elections of 21 April 1996 as reported by the [IPU for the Chamber](http://archive.ipu.org/parline-e/reports/arc/2157_96.htm) and the [Senate](http://archive.ipu.org/parline-e/reports/arc/2158_96.htm). **Simplified:** more than a dozen lists are gathered into five parties, and small partners are counted with the larger one nearest to them.
- Leaders: [Walter Veltroni](https://en.wikipedia.org/wiki/Walter_Veltroni) (Democrats of the Left), [Pierluigi Castagnetti](https://en.wikipedia.org/wiki/Pierluigi_Castagnetti) (People's Party, from 2 October 1999), Silvio Berlusconi, Gianfranco Fini and Umberto Bossi.
- Italy and North Korea [opened relations on 4 January 2000](https://agenceurope.eu/en/bulletin/article/7627/9/); some sources give 5 January, the day of the announcement. The campaign therefore opens without them.
- Money: the euro, as for Germany and France; the lira was still in use as cash.

### Turkey

- The [57th government](https://en.wikipedia.org/wiki/57th_government_of_Turkey) took office on 28 May 1999: Democratic Left, Nationalist Movement and Motherland parties.
- Seats follow the election of 18 April 1999 ([IPU](http://archive.ipu.org/parline-e/reports/arc/2323_99.htm)): 136, 129, 111, 86 and 85 of 550, and three others, which are left out.
- Leaders: [Bülent Ecevit](https://en.wikipedia.org/wiki/B%C3%BClent_Ecevit), Devlet Bahçeli, Mesut Yılmaz, [Recai Kutan](https://en.wikipedia.org/wiki/Recai_Kutan) and [Tansu Çiller](https://en.wikipedia.org/wiki/Tansu_%C3%87iller).
- The European Council of Helsinki called Turkey [a candidate state](https://www.europarl.europa.eu/summits/hel1_en.htm) in December 1999.
- A lender's programme with a crawling exchange rate was [agreed in December 1999](https://www.everycrsreport.com/reports/RS20842.html). The game models it as a fixed rate that can break.
- Relations with North Korea [began on 27 June 2001](https://www.mfa.gov.tr/relations-between-turkiye-and-the-democratic-peoples-republic-of-korea.en.mfa).

### Pakistan

- General Musharraf took power on [12 October 1999](https://en.wikipedia.org/wiki/1999_Pakistani_coup_d%27%C3%A9tat) as Chief Executive. The constitution was held in abeyance and the assemblies were suspended. He [announced a National Security Council](https://www.globalsecurity.org/wmd/library/news/pakistan/1999/991017-pak1.htm) on 17 October; it stands in the game for the ruling circle.
- The Supreme Court accepted the coup on 12 May 2000 and [set a limit of three years](https://webarchive.library.unt.edu/web/20130215234724/http:/loc.gov/law/help/pakistan-musharrafs-resignation.pdf); a general election was held in October 2002. The game uses that month as a date on the calendar of the ruling circle.
- Suspended parties are those with the most seats in the election of 3 February 1997 ([IPU](http://archive.ipu.org/parline-e/reports/arc/2241_97.htm)). They return under their own names if you or a revolution allow parties.
- Nuclear tests took place on [28 and 30 May 1998](https://nuclearweaponsedproj.mit.edu/pakistans-nuclear-program). Pakistan has signed neither the non-proliferation treaty nor the test ban. The size of its force in the game is authored.
- Kashmir is disputed. The two parts under Pakistani administration in 2000 are provinces here because the map shows control; this takes no position on the claim.

### Numbers and borders

- Population, output in current US dollars and inflation of 2000, and reserves of 1999: [World Bank](https://api.worldbank.org/v2/country/ITA;TUR;PAK/indicator/SP.POP.TOTL?date=2000), read on 23 December 2026.
- Public debt of 1999: [IMF, historical public debt](https://www.imf.org/external/datamapper/datasets/GDD). Italy is general government; Turkey and Pakistan are central government.
- Provinces are joined from the first-level divisions of [Natural Earth](https://www.naturalearthdata.com/) 5.1.1 (public domain), stored in `data/playable` with their checksums. The source shows **present-day** borders. For Pakistan it has only eight divisions, so Punjab and Sindh are one province each. It is a newer edition than the one used for the first fifteen, so thin seams can appear at shared borders.

## How it works

`data/grand-strategy.json` and every earlier pack stay as they were. When the newest pack is read, one *kit* for each added country is folded in: the smaller state is taken out and the power is put in everywhere. The result has its own name and hash. Tables that live in code ask the kit when they do not know a country.

A campaign begun with fifteen powers still loads and goes on with fifteen: the game recognises its hash and builds the pack without the added countries. In that campaign Italy, Turkey and Pakistan remain smaller states.

## Adding another

1. Import the borders: `python3 scripts/import_added_geometry.py --source-dir DIR CODE` writes `data/playable/CODE-divisions-10m.json`. Add that file to `ADDED` in `crates/desktop/src/administrative.rs`. Crimea and Sevastopol always go to Ukraine: the script takes them from where the source files them, and refuses them in any other country.
2. Copy a folder in `crates/sim-core/src/strategy/roster/`. `mod.rs` is the kit, `plan.rs` the focus tree and `stories.rs` at least four chains. All fields of a kit are required, so a forgotten one does not compile.
3. Choose as `template` one of the first fifteen with the same system of rule. Neutral entries, such as the list of ministries, are copied from it.
4. Add the kit **at the end** of `KITS` in `roster/mod.rs`, the tree to `focus/trees/mod.rs` and the stories to `stories/mod.rs`.
5. Run `python3 scripts/build_province_borders.py` so that wars can move between its provinces and those of its neighbours. If the capital is not in the richest province, name it in `seat_province` in `theatre/axis.rs`, and list mountains, jungle, desert or steppe in `province_terrain`.
6. Run `cargo test -p sim-core --test strategy playable_countries::` and `cargo test -p sim-core --lib strategy`. The first names each table in which a country is missing. The second checks the tree and the stories.
6. Add the country and its sources to this page.

The facts, the province list, the focus tree and the stories are hand work. The rest is a page of numbers to weigh against a similar country.
