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
  - `trades`: its [pops](#professions-wealth-and-needs), one for each profession, with their money;
  - `work`: 8 counts, one for each job, worked out from the pops;
  - `living`, `hopes`, `radical`, `loyal` and `savings`: one value each for the community;
  - `schooling`: thousandths of adults with secondary schooling or more;
  - `faiths`: up to four faiths in thousandths. Faith is a mix inside a community, not a
    community of its own: this halves the size of the layer.
- **`countries`**: country code → border, exit, pension and labour settings, yearly flows with reasons, waves.

A **pop** is one profession within one community. The eight jobs are what the screens and older
systems add the seventeen professions up to.

Jobs: farm workers, industrial workers, service workers, public employees, professionals, owners,
bound workers and the unemployed. Whoever holds none of these is a dependant: children, students,
those who keep house, and pensioners.

Papers: citizen, resident, refugee, and without papers.

Counts are whole people. Rates are integers. A month turns a rate into people by rounding with a
fixed hash of campaign seed, month, place and purpose. That is fair on average, needs no stored
fraction and replays exactly.

## Professions, wealth and needs

A pop is the people of one profession in one community: the same province, people, faiths and papers.
Ages, faiths, papers and schooling belong to the community; work and money belong to the pop.

| Field | Meaning |
|---|---|
| `workers` | People of working age in this profession. Children and the old are spread over the pops by workers |
| `wealth` | 0 to 99, in hundredths: the level of spending the pop can keep up. It moves by at most a quarter of a level a week |
| `hopes` | The wealth it thinks it is owed; real wealth below it makes radicals |
| `savings` | Whole dollars of 2000 |
| `income`, `got` | Weekly income after tax, smoothed over a quarter; received since the last plan |

The 17 professions, 17 needs and their goods are those of `data/economy-goods-buildings.json`.

### What the economy asks

The population implements the trait `EcoPops`. The economy sees sums by province and profession; who
within a province is hired, paid or poor is decided here.

| Call | What the population does |
|---|---|
| `heads` | Adds up workers by profession |
| `staff` | Fills posts, best paid first, from the unemployed and from worse paid work. Schooling and papers decide who qualifies. Movers take their savings along |
| `receive` | Splits wages, profits, pensions and benefits over the pops of a profession. People without papers are paid less |
| `plan` | Orders for each need |
| `charge` | Takes the bill in proportion to what each pop planned |
| `lend` | Gives savings above what a pop likes to keep |

Owners are pops as well. Their number follows the profits there are to live on, with a ceiling.

No call makes or loses a dollar. The savings of the dead stay with their pop, and whoever moves takes a share
along. A test compares all money with what governments have issued, every month for a year.

The economy opens with the people and workforce the campaign has counted in each province.

### What people buy

Wealth decides how much is spent on each need, from the curves of the economy's table. Then the
weights lean:

| Reason | Effect |
|---|---|
| Age | Children raise learning, the old raise health |
| Town or village | Getting about, services, housing |
| Climate | Heating by latitude |
| Country | Fitted once, so that homes open with the purchases the economy has worked out for them |

`tastes` weighs single goods by the peoples and faiths of a province, from `data/pop-tastes.json`. The
economy multiplies its own shares by these weights each week. The three buying classes also order separately, and
the economy weighs the goods of a need by class (`eco_class_weight`).

### Classes

Two things are kept apart. What people buy follows from their wealth on one scale for the world: they buy
as the lower class below 25, as the middle class from 25 to 54, and as the upper class from 55
(`WealthClass::of`). The class they belong to follows from their profession and from their income against
the median of their own country (`WealthClass::at_home`):

| Class | Who |
|---|---|
| Upper | Capitalists and landowners from 200% of the median income a head, anybody from 500% |
| Middle | Trained and office professions from 75%, other workers from 150%, owners below 200% |
| Lower | Everybody else, and always the unemployed and bound workers |

The limits are game values. The shares count households with their children and old people, are shown on
the population screen and are kept for every year. On 1 January 2000 the lower class is 40% of the
people in the United States, 45% in Germany, 53% in India and 73% in China. The upper class of some rich
countries is thin (0.2% in Finland, 0.3% in Japan) because few people there live off what they own.

### Politics

Wealth against hopes makes radicals and loyalists. The strength of interest groups follows the number of
people behind them, as before, and now also their wealth against the country's mean, compared with
2000. A larger upper class adds to business and a larger lower class to labour. All of it together moves a
group by at most a quarter up or down.

Every profession in every class has a place on the two axes of the parties, economy and society, and prefers
parties near it and those that speak for its interest group (`population/votes.rs`). The preferences are
authored, not taken from any survey. They are scaled so that all groups together vote as the polls say, so
the start of a campaign is unchanged. When professions or classes grow or shrink against 1 January 2000, the
parties behind them gain or lose, at most 15 points; the reason stands in the list of a party as
"Professions and classes". In six years of one trial run it came to 1.4 points at most. Bound workers have no
vote, and closed systems have no such votes.

## Who owns which number

| Number | Owner | Everybody else |
|---|---|---|
| People by place, age, job, people, faith | Population | Reads it |
| Births, deaths, ageing, moves | Population, once every 30 days | — |
| Residents of a power and its three age bands | Population | The household ledger (`DemographyState`) receives the same births, deaths, ageing and moves as postings on the same day. It no longer makes its own when the population layer exists |
| Published population estimates | The statistics archive, as before | — |
| Jobs offered, wages, prices | The economy, through `EcoPops` | Population reads them |
| Wealth, savings and purchases of homes | Population | The economy asks through `EcoPops` |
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
government. Bound workers keep half of what they earn, an authored share, and the
landowner takes the rest. They produce less, move or flee when they can, and turn radical; other governments
answer with sanctions and leave treaties. The game shows these costs before the decision.

## Budget of size and speed

| Limit | Value |
|---|---|
| Communities in one province | at most 12; the rest merge into the nearest kin |
| Smallest community | 1 in 500 of the province and at least 200 people, otherwise merged |
| State at 1,000 provinces | at most 4 MB in a save for people, and 4 MB for professions and purses |
| A month at 1,000 provinces and 170 countries | at most 20 ms in a release build |

Measured on the opening world of 473 places and 186 countries, in an optimised build on one core:

| Measure | Value |
|---|---|
| Communities | 2,963 at the start and about 3,200 at the yearly count after five years; up to half as many again between counts |
| Pops | about 42,000 at the start and 51,000 after three months |
| Saved size | 2.6 MB at the start, of which 1.4 MB are pops; 3.8 MB after three months |
| A year of the whole campaign, economy included | 9 s at first and 11 to 13 s later, of which about 3 s fall on the twelve days on which months end |

Those twelve days include the monthly work of every other system. A month of the population layer alone
takes roughly 50 ms by instruction count, **above the budget in the table**. Most of it is carrying out
moves and weighing countries against each other. Between months the layer is shared by all copies of the campaign and costs almost nothing.

## Known limits

- Sexes are not stored; half of each age is taken to be women.
- Moves inside a country are planned as net streams towards the better place. One stream runs the other way: up to
  10 in a thousand families and older people a year leave a rich country's great city regions (above 4 million
  people, 86% urban and 5% more output a head than the country) for cheaper provinces nearby. These limits are
  authored, so that London and Paris grow by births and from abroad and not at the cost of other provinces. Newcomers settle in towns
  more often than the people already there, but not where there is hardly a town.
- Hunger counts from what a country is used to. The first measured month sets the level, better food raises it by a point
  a month, and only a loss of more than 5 points costs lives and makes people flee. The published rates of 2000 already
  contain the shortages of that year.
- With all 174 nations the first year follows the published balances of migration. The losses and gains of the world do
  not add up in the source and meet halfway, so the United Arab Emirates gain 4 percent a year instead of 5.5. Later
  years follow the economy: Liberia and Sao Tome drift, because output doubles in the one and shrinks in the other.
- In countries of fewer than two million people fewer move between provinces, which lie close together.
- Every province opens with the ages of its country. Real capitals are younger and villages older, so the births of
  a city such as London are too low at the start and those of remote provinces too high.
- The pull of Warsaw, Mumbai and Khuzestan on the rest of their countries is still stronger than it was about 2000
  (about 10 in a thousand a year).
- Named cities follow the town people of their province (`World::town_figures`).
- The eight territories without provinces of their own people (such as Barbados and Macao) keep the plain homes of the
  economy.
- A province's part of pensions and benefits follows its old, its jobless and its children within about a year. Inside a
  province they are still shared by heads, with four parts for the jobless, not by who is old or poor.
- Some countries drift from the published balance of people from abroad within five years: Canada gains about
  8 in a thousand a year instead of 5 and Sri Lanka 9 instead of 7 in the second year.
- Of a thousand villagers, four a year move to town even when farms still need them. This rate and the pace at
  which towns can grow are game values.
- Yearly births, deaths and moves on the screen are the pace of the last twelve months. Until the first month has
  passed they are worked out from the published rates of 2000.
- Ages move in five-year groups, so sharp cohorts blur over decades.
- Two people of one community and job are alike. There are no families or named persons.
- Peoples and faiths come from rounded shares, and mixed identities are not represented. The number of
  people in a province is exact, the number of each people is approximate. Small communities merge into
  their nearest relatives.
- Communities abroad in 2000 are hand estimates. So are the opening pension rules of the fifteen powers,
  which are rounded to sensible values and are no record of any country's law.
- Published age bands differ from those of the household ledger, which is why its three bands are
  recounted once on the first day.
- Soldiers killed in battle leave the provinces in proportion to the soldiers and young adults who live there. One casualty in four is counted as dead.
- Money sent home by people abroad raises living standards there. In the economy it is part of the balance with the
  world and follows, by at most a tenth a month, how many live abroad and how well.
- Neighbours answer visa bans, expulsions and forced labour with opinion, broken trade pacts and votes in
  organisations. They do not close their own borders in return.

## Progress

| Part | State |
|---|---|
| Pops, opening composition from open data | Built |
| Births, deaths, ageing, one owner of each number | Built; soldiers killed in battle leave their community |
| Professions, wealth, needs, classes, owners | Built behind `EcoPops` |
| Tastes of peoples and faiths | Built; the economy reads them each week |
| Substitution within a need by class | Built with the weights of the economy |
| Moves within a country, towns, residence permits | Built |
| Moves between countries, refugees, waves, brain drain, money sent home | Built |
| Border guard, visas, refugees, people without papers, amnesty, expulsion, exit permits and bans | Built |
| Pensions with age, contribution, benefit and savings | Built |
| Prison labour, bonded labour, serfdom | Built |
| Interest groups, unrest and elections read the pops | Built: strength, approval and unrest, and votes by profession and class. Elections by region use the national vote |
| Population screen, province lines, three map modes | Built. In campaigns with an economy its pages take the place of the older Society page |
| Labour market of the rebuilt economy | Built through `EcoPops`; `LabourMarket` remains where no economy is followed |

Requirements these parts advance, without a change of status in the register: P06-02, P16-01, P16-02,
P16-03, P22-01 to P22-07, P31-05, P31-06 and P40-03.
