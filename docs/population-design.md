# Population: design

This is the design of the population system of the [grand-strategy campaign](grand-strategy.md):
people by province with an age, a job, a people, a faith and papers; births, deaths and ageing;
moving within a country and between countries; borders; pensions; and forced labour laws. It
states what is stored, who owns each number and how other systems connect.

What is built, and what is missing, is listed under [Progress](#progress).

## What Victoria 3 taught us

The mechanics follow the ideas of Victoria 3. No text, number, name of a definition or art is taken from it.

| Idea there | Here |
|---|---|
| Pops by state, profession, culture and religion | Communities by province, people, faith and papers, each divided into jobs |
| Workforce and dependants | Ages in seventeen five-year groups; dependants are whoever holds no job |
| Buildings offer jobs, pops qualify and move between them | A labour demand by job and province, behind an interface; schooling limits who can take skilled jobs |
| Standard of living and its expected level make radicals and loyalists | The same, by job and community |
| Migration attraction and movement inside a market | Attraction of each province with its reasons; people move down the slope, village to town first |
| Mass migration to a target | Waves: a people under pressure picks one country for some years |
| Laws on migration, serfdom, pensions | Statutes that are debated and enforced through the existing law system |
| Turmoil, movements, political strength of pops | Pops feed the strength of interest groups and unrest |

What differs: people age, borders are guarded by people who cost money, people live without papers,
and every person who leaves one place arrives in another or is counted as dead.

## What is stored

`StrategyState.population: PopulationState`, absent in campaigns without the layer.

- **`provinces`**: province identity → `ProvincePeople`: its communities, the number living in towns,
  housing room, the posts offered by job, and last month's births, deaths and moves.
- **`Community`**: people, papers, then
  - `ages`: 17 counts (0–4, 5–9 … 75–79, 80 and over);
  - `work`: 8 counts, one for each job;
  - `living`, `hopes`, `radical`, `loyal` and `savings`: one value each for the community;
  - `schooling`: thousandths of adults with secondary schooling or more;
  - `faiths`: up to four faiths in thousandths. Faith is a mix inside a community, not a
    community of its own: this halves the size of the layer.
- **`countries`**: country code → border, exit, pension and labour settings, yearly flows with reasons, waves.

A **pop**, as the interface and other systems see it, is one community and one job. It is a view and
is never stored twice.

Jobs: farm workers, industrial workers, service workers, public employees, professionals, owners,
bound workers and the unemployed. Whoever holds none of these is a dependant: children, students,
those who keep house, and pensioners.

Papers: citizen, resident, refugee, and without papers.

Counts are whole people. Rates are integers. A month turns a rate into people by rounding with a
fixed hash of campaign seed, month, place and purpose. That is fair on average, needs no stored
fraction and replays exactly.

## Who owns which number

| Number | Owner | Everybody else |
|---|---|---|
| People by place, age, job, people, faith | Population | Reads it |
| Births, deaths, ageing, moves | Population, once every 30 days | — |
| Residents of a power and its three age bands | Population | The household ledger (`DemographyState`) receives the same births, deaths, ageing and moves as postings on the same day. It no longer makes its own when the population layer exists |
| Published population estimates | The statistics archive, as before | — |
| Jobs offered, wages, prices | The economy, through `LabourMarket` | Population reads them |
| Workforce by job, schooling, households by income | Population | The economy reads them |

The three bands of the household ledger opened with one authored split for every country. In campaigns
with the population layer they are recounted once, on the first day, to the real age structure; the
total does not change. A validation rule compares ledger and provinces for every power each day.

A province belongs to whoever holds it. When it changes hands its people go with it, as departures in
one ledger and arrivals in the other. Smaller states hold their people here and have no household ledger.

## Opening composition

`scripts/build_population_data.py` writes `data/population-2000.json`, one row for each country:

| Field | Source | Kind |
|---|---|---|
| People on 1 January 2000 by five-year age group; births by age of mother; deaths by age; net migration of 1999 | UN World Population Prospects 2024, CC BY 3.0 IGO | Published estimate |
| Urban share, employment by sector, unemployment, participation, people born abroad, school enrolment | World Bank World Development Indicators, year 2000 or nearest earlier year, CC BY 4.0 | Published estimate |
| Peoples and faiths of a country | The World Factbook 2000, public domain | Published, rounded; often old |
| Where a people lives inside a country, and communities abroad | Hand-made | **Estimate** |

Nothing later than 1 January 2000 may enter. The UN series is a later revision of figures *about* 2000.

The game builds the pops itself, from this table and from **whatever list of provinces it finds**. A
province needs only the fields it already has: country, share of people and economy, infrastructure,
specialities and a middle point. Homelands are points with a radius, so a people settles in the right
provinces of a list that did not exist when the table was written. National totals are met exactly. A
table of census figures and estimates overrides nearly every province of the mixed countries.

## Interfaces

```rust
/// Filled by the economy. Until then `PlainLabourMarket` answers from industry levels and budgets.
pub trait LabourMarket {
    /// Posts offered in a province, by job.
    fn posts(&self, province: &str) -> [i64; JOBS];
    /// Pay by job, in thousandths of the country's average.
    fn pay(&self, province: &str) -> [i32; JOBS];
    /// Cost of living in a country, in thousandths of the start.
    fn prices(&self, country: &str) -> i32;
}
impl World {
    /// Workers by job, those looking for work, and their schooling.
    pub fn labour_supply(&self, province: &str) -> LabourSupply;
    /// Households by income group, for demand by need tiers.
    pub fn consumer_groups(&self, country: &str) -> Vec<ConsumerGroup>;
    /// Thousandths of the people who live in towns, and how many they are.
    pub fn urban_share(&self, province: &str) -> i32;
    pub fn urban_people(&self, province: &str) -> i64;
    /// Peoples of a province, largest first: what independence movements stand on.
    pub fn peoples_of(&self, province: &str) -> Vec<PeopleShare>;
    /// The provinces where a people lives, in any country.
    pub fn homelands_of(&self, people: &str) -> Vec<PeopleShare>;
}
```

## The month

Once every 30 days, in this order: posts and pay are read; people find, lose and change jobs; living
standards, hopes, radicals and loyalists move; births, deaths and ageing; moves within countries; moves
between countries, refugees and returns; small communities merge; the ledgers are posted; the sums are checked.

Moves are planned on the numbers at the start of the step, so nobody moves twice in a month.

### Losses from outside

Other systems reach the people through two functions in `population/losses.rs`, both called once a month from
`population_month`, so that monthly flows, yearly figures and the household ledger agree:

| Function | Takes | Does |
|---|---|---|
| `bury_by_band` | Deaths by province as children, working age and old (`shocks.toll`) | Spreads them over communities and ages by number, takes workers in proportion, books them as deaths. At most half of a band in a month |
| `plan_flight` | People by province who give up their homes (`shock_leavers`, from `wounds.homeless`) | Plans moves to up to four large, near and unharmed provinces of the same country, towns first; a province takes in at most one for every 400 of its people a month, and the others wait; `carry_out` books them like other moves |

Homes lost also weigh on living standards and safety, and so on moves abroad. Deaths from hunger last month stand in `CountryPeople::hungry`.

## Borders, papers and leaving

The law says who may come. The **guard** decides how far that is true: its funding is a yearly cost and its
quality follows slowly. A country with a strict law and a poor guard gets people without papers. Leaving has
its own law. An exit ban stops most emigration, costs mood and standing with neighbours, and is
undermined by smugglers.

## Pensions and forced labour

A pension system has a retirement age, a contribution and a benefit. Its cost is the number of pensioners
times the benefit; the budget of 2000 already contains the cost of 2000, so only the difference is paid. A
funded system builds assets over decades and still owes the old.

Forced labour is a field of law like any other. It needs a state that represses and landowners in
government. Bound workers produce less, move or flee when they can, and turn radical; other governments
answer with sanctions and leave treaties. The game shows these costs before the decision.

## Budget of size and speed

| Limit | Value |
|---|---|
| Communities in one province | at most 12; the rest merge into the nearest kin |
| Smallest community | 1 in 500 of the province and at least 200 people, otherwise merged |
| State at 1,000 provinces | at most 4 MB in a save and 5 MB in memory |
| A month at 1,000 provinces and 170 countries | at most 20 ms in a release build |

Measured on the opening world of 473 places and 186 countries, in an optimised build on one core:

| Measure | Value |
|---|---|
| Communities | 2,963 at the start and about 3,200 at the yearly count after five years; up to half as many again between counts |
| Saved size | 1.14 MB of a 2.09 MB save |
| A year of the whole campaign | 7 s at first and 12 s in the third year, of which 2 to 4 s fall on the twelve days on which months end |

Those twelve days include the monthly work of every other system. A month of the population layer alone
takes roughly 50 ms by instruction count, **above the budget in the table**. Most of it is carrying out
moves and weighing countries against each other. Between months the layer is shared by all copies of the campaign and costs almost nothing.

## Known limits

- Sexes are not stored; half of each age is taken to be women.
- Moves inside a country are planned as net streams towards the better place. Newcomers settle in towns
  more often than the people already there, but not where there is hardly a town.
- Named cities follow the town people of their province (`World::town_figures`).
- Pay in a province is estimated from its output, so oil regions such as eastern Saudi Arabia draw more
  people than they should.
- Ages move in five-year groups, so sharp cohorts blur over decades.
- Two people of one community and job are alike. There are no families or named persons.
- Peoples and faiths come from rounded shares, and mixed identities are not represented. The number of
  people in a province is exact, the number of each people is approximate. Small communities merge into
  their nearest relatives.
- Communities abroad in 2000 are hand estimates. So are the opening pension rules of the fifteen powers,
  which are rounded to sensible values and are no record of any country's law.
- Published age bands differ from those of the household ledger, which is why its three bands are
  recounted once on the first day.
- Soldiers killed in battle are not yet taken out of the provinces they came from.
- Money sent home by people abroad raises living standards there; it does not enter the trade balance.
- Neighbours answer visa bans, expulsions and forced labour with opinion, broken trade pacts and votes in
  organisations. They do not close their own borders in return.
- Food in some countries starts below need in the existing economy. Hunger therefore counts from a level
  that depends on income.

## Progress

| Part | State |
|---|---|
| Pops, opening composition from open data | Built |
| Births, deaths, ageing, one owner of each number | Built; war deaths are abstract |
| Moves within a country, towns, residence permits | Built |
| Moves between countries, refugees, waves, brain drain, money sent home | Built |
| Border guard, visas, refugees, people without papers, amnesty, expulsion, exit permits and bans | Built |
| Pensions with age, contribution, benefit and savings | Built |
| Prison labour, bonded labour, serfdom | Built |
| Interest groups, unrest and elections read the pops | Built for group strength, approval and unrest |
| Population screen, province lines, three map modes | Built |
| Labour market of the rebuilt economy | Interface only; posts and pay come from industry levels and budgets |

Requirements these parts advance, without a change of status in the register: P06-02, P16-01, P16-02,
P16-03, P22-01 to P22-07, P31-05, P31-06 and P40-03.
