# Constitutions and political transformation: design

This is the design of the constitution system of the [grand-strategy campaign](grand-strategy.md): a basic
law for every country, the ways to amend it, the political culture behind it, large changes of system,
parties that dominate unfair elections, and governments too weak to carry out their own laws. It builds
on [domestic politics](politics.md) and replaces none of it.

What is built is listed under [Progress](#progress). Everything else here is a plan.

## Ideas taken from other games

The mechanics follow ideas of the two games below. No text, number, name of a definition or art is taken from them.

| Idea there | Here |
|---|---|
| Victoria 3: laws in groups, carried by interest groups with their own ideology | The existing law book, plus basic articles above it |
| Victoria 3: leaders and ideology change what a group wants | A group's stance is its interest plus the country's political culture |
| Victoria 3: a law passes through phases with a visible chance | Votes are counted article by article, with every reason shown |
| Millennium Dawn: a country can move to any system of government | Transformations open to every country, prepared over years |
| Millennium Dawn: corruption and weak institutions limit a government | State capacity limits how far a law is carried out |

What differs: a law can contradict the constitution and be struck down, courts and officials can be weakened
first, and no transformation has a fixed outcome.

## What stays the single source

- **Who governs** stays in the older `Constitution` record. Its validator ties every change of regime to a
  journalled command. A transformation that changes the regime sets `Polity.transition` like any reform,
  coup or revolution, and the older workflow completes it.
- **Ordinary laws** stay in `Polity.laws`. An article never stores a copy of a law. It says which laws fit.
- **Elections** are still counted by `count_office`. The constitution supplies term limits; advantages of a
  dominant party enter the ordinary list of reasons for its support.

## Data model

`StrategyState.charters: CharterState`, one `BasicLaw` for each country with a polity.

| Part | Content |
|---|---|
| `provisions` | `Article` → `Provision`, 22 entries |
| `entrenched` | Articles that the ordinary procedure may not touch |
| `culture` | Six values from 0 to 1000 |
| `capacity` | Reach of the state, officials, courts, honesty; 0 to 1000 each |
| `crown` | Dynasty, monarch, line of succession, regency; only in monarchies |
| `amendment` | The change now being decided, with its stages and counted votes |
| `overhaul` | The transformation now being prepared |
| `sway` | Advantages of the governing party: media, public money, administration, pressure |
| `interim` | The crisis of a country without a working parliament |
| `breaches`, `annals` | Broken articles and the last forty constitutional events |

A `Provision` is one value of one article, defined like a law: a text, a stance for each interest group, and
its weight on the values of political culture.

### Articles

Form of state · Government answers to · Choice of the head of state · Powers of the head of state · Limit on
terms · Chambers · Review by courts · Regions · Religion and state · Speech and press · Assembly and parties ·
Freedom of belief · Equality before the law · Property · Fair trial · Privacy · Death penalty · Emergency
powers · Citizenship · Leaving the state · Amendment.

The regime limits the first three. A single-party regime cannot have a head of state elected in an open vote,
and `Regime` has no separate value for a constitutional monarchy, so the form of state carries it.

An article records protection as it worked on 1 January 2000, not the wording alone. Several constitutions
promise freedoms that no court would enforce.

### What each group of laws becomes

| Law category | Article above it | If a law does not fit |
|---|---|---|
| System of rule | Form of state, answers to, choice of head | Only a transformation or the existing constitutional bill changes it |
| Elections | Answers to, assembly and parties | Review by the courts |
| Press and assembly | Speech and press, assembly and parties | Review by the courts |
| Policing, privacy | Fair trial, privacy | Review by the courts |
| Courts | Review by courts | Review by the courts |
| Economic system, land | Property | Review by the courts |
| Family | Equality before the law | Review by the courts |
| Education | Religion and state | Review by the courts |
| Work and unions | Assembly and parties | Review by the courts |
| Local autonomy | Regions | Review by the courts |
| Forced work | Fair trial, equality before the law | Review by the courts |
| All others | None | — |

Migration, pension and forced-labour laws belong to the [population system](population-design.md). A protected
fair trial rules out forced work for the state, and protected equality rules out bonded labour and serfdom. The
citizenship article only limits who may become a citizen.

A law that does not fit can still be passed. Where courts may review laws they can strike it down. Where they
may not, or where the government ignores the ruling, the law stands and the breach is recorded, with costs in
legitimacy, in the trust of groups and abroad.

## Amending the constitution

The amendment article fixes the regular way: a simple majority, three fifths, two thirds, two thirds with the
consent of the regions, two thirds with a referendum, or the ruler's decree. Votes are counted from the benches
of each chamber and from the electorate. Four ways exist:

1. **Regular**, as the article says.
2. **Constituent assembly**: slow and open to everything, including entrenched articles; delegates follow the
   strength of the groups, so the draft can fail.
3. **Decree** where the constitution allows it.
4. **Breach**: the government acts against the constitution. It is quick, and loyalty of officers, officials and
   courts decides whether it holds.

Coups and revolutions rewrite the articles that the new regime cannot live with.

## Political culture

Culture belongs to a country's institutions and experience, never to an ethnic group. Six values:

| Value | Opening source |
|---|---|
| Elections: habit of choosing governments | judgement in five steps, with a reason for each |
| Liberty: habit of free speech and private freedoms | judgement in five steps, with a reason for each |
| Faith: weight of religion in life | judgement in five steps, with a reason for each |
| Authority: readiness to follow a strong hand | Estimate from the two habits, adjusted by hand |
| Crown: attachment to a monarchy | Estimate |
| Autonomy: wish of regions to decide for themselves | Estimate |

The stance of a group is the sum of five visible parts: its interest, the culture of the country, what the group
would gain or lose in power, its leader, and present conditions. Groups care about each value to a different degree.
Values move a few tenths of a point a year towards what people live under, so a real shift takes a generation.

`group_strength(country, group)` is the only place that reads how strong a group is. The population system
can replace its content without touching anything else.

## Transformations

A transformation is a project of years, open to every country whose present system differs from its goal:
democratisation, rule by one leader, one-party state, restoring or founding a monarchy, a crown taking power,
abolishing the monarchy, religious state, army rule, federal state, centralised state, and a guided market
under tight political control.

1. **Preparation.** Groundwork moves every month by the sum of its reasons: support weighted by strength of the
   groups, legitimacy, loyalty, state capacity, culture, resistance. The government can win a group over, place
   its people, make its case or give a guarantee. Each has a cost and side effects.
2. **Decision.** Either the lawful way, with votes and usually a referendum, or by force.
3. **Aftermath.** Articles and laws change, the regime follows through the older workflow, and other
   governments answer: opinion, sanctions, suspension from organisations with entry conditions, aid.

**Closed systems open step by step.** Freedoms granted one by one, by law or by article, count from 0 to 12. Each
one added since the campaign began makes every group less afraid of a change of system. Without such reforms the
preparation stands still. If an uprising led by opponents of the change brings the government down, the old system stays and the plan is
dropped. If the uprising is led by a group that wants the change, it brings the system that was prepared. A ruler
who changes the constitution by decree has to wait 300 days before the next decree.

**Old democracies close slowly, if at all.** Protest grows with the preparation, courts and voting habits count
against every step, and a government that loses office takes its plan with it. Officers in a settled democracy do not
plot over ordinary trouble. When legitimacy falls below 40, fear of collapse adds up to 24 points to the chance of
closing the system by force.

**Ending a monarchy** depends on attachment to the crown. Above 300 of 1000 it counts against the change, and from
450 a campaign for the monarchy takes part in the referendum.

Before it begins the player sees a forecast: time, chances of both ways, who supports or opposes it and why,
which laws and articles change, and which governments will react. Computer governments use the same rules, and only
when their own situation calls for it. A wish to change the order lasts a year. Closed systems open when they fail.
Ambitious governments try to stay for good only where elections are a recent habit and courts are weak.

Repression, coups and one-person rule bring costs first: lost trust, unrest, flight of money, sanctions, weaker
courts and officials. There is no bonus for being a dictatorship.

**Monarchies** have a dynasty, a line of succession, regencies, abdication and disputed successions. People are
named by their role, never as private persons.

## Dominant parties

Four advantages, each with a price: control of broadcasting, public money, the administration, and pressure on
opponents. They add to the party's support in the ordinary count, and lose their effect as approval falls, because
people stop believing the broadcasts and officials stop taking risks. No party has a guaranteed result. An announced
result that is too far from the mood of the country can be rejected in the streets.

## Weak governments

Capacity limits how far a law is carried out. Its four parts explain which laws suffer: courts and rights need
judges, taxes and welfare need officials, regions need reach, and corruption takes a share of all. Reforms cost
money every month and need years.

A country whose parliament does not meet faces a crisis with real choices: hold elections, call a national
council, promise a date, or go on ruling by decree. Each choice depends on capacity, officers and unrest.

## Interfaces

```rust
impl World {
    pub fn basic_law(&self, id: &CountryId) -> Option<&BasicLaw>;
    pub fn provision(&self, id: &CountryId, article: Article) -> Provision;
    pub fn law_conflict(&self, id: &CountryId, law: Statute) -> Option<Provision>;
    pub fn group_strength(&self, id: &CountryId, kind: GroupKind) -> i32;
    pub fn law_view(&self, id: &CountryId, kind: GroupKind, law: Statute) -> Reasons;
    pub fn provision_view(&self, id: &CountryId, kind: GroupKind, p: Provision) -> Reasons;
    pub fn amendment_outlook(&self, id: &CountryId, p: Provision, route: AmendRoute) -> AmendmentOutlook;
    pub fn overhaul_outlook(&self, content: &Content, id: &CountryId, kind: OverhaulKind) -> OverhaulOutlook;
    pub fn state_capacity(&self, id: &CountryId) -> i32;
}
```

Orders go through `StrategyAction::Charter(CharterOrder)` and are quoted like every other order.

A country added later needs no code: the opening file gives judged values for 174 countries, and articles
follow from its regime until someone writes them down.

## Budget of size and speed

| Limit | Value |
|---|---|
| State for one country in a save | at most 4 KB |
| Opening data file | at most 200 KB |
| A month for 170 countries | at most 10 ms in a release build |

## Known limits

- Articles are simplified to three to six values. Many constitutions fit none of them exactly.
- The length of a term is one article for the president, or for parliament where no president is elected. Other houses keep the election calendar.
- Culture is one set of values for each country, without regional differences.

## Progress

Built in the rules and shown in the game: articles for every country, amendment by four ways, breaches and
review by courts, political culture, thirteen transformations with forecasts, dynasties, unequal elections,
state capacity with reforms, and the crisis of a missing parliament. Four stories accompany them.

Requirements advanced (their status in the register is unchanged): P08-02, P08-03, P08-04, P08-05, P08-07,
P08-08, P08-09, P08-10, P08-11, P11-09, P11-14, P12-09, P13-09 and P29-06.

Still missing: courts and judges as people, regional governments with budgets of their own, power struggles
inside a royal house, a trial or truth commission after a transition, and written articles for the smaller
countries. These start with the usual articles of their system of rule and with
[plain facts from public lists](constitution-sources.md#plain-facts-of-the-other-119-countries): death penalty, chambers, regions,
religion and terms. The [list of sources](constitution-sources.md)
shows which 55 countries have articles of their own.
