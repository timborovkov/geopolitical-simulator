# Independence movements: design

This is a design. [What is built so far](#what-is-built-so-far) lists the finished part; everything else is still a plan. It covers movements for
self-rule and independence, how new countries are born during a campaign, and how countries split or join in peace.
It belongs to the [grand-strategy campaign](grand-strategy.md) and builds on
[population](population-design.md), [constitutions](constitution-design.md) and
[land and loyalty](provincial-war-and-rebellion.md).

## What is built so far

The first two steps are in the game for all 174 countries of a new campaign:

- [Movements that existed on 1 January 2000](../data/README.md#movements-for-self-rule-in-2000), each with a people, a
  homeland, an aim and an opening support. Another people can found one when its support is high enough for long enough.
- A movement can speak for several peoples or for one region only. Areas that a government did not run on
  1 January 2000 are marked as outside its control: it can neither ban nor reform anything there,
  and no uprising against it begins or spreads there.
- Support in each claimed province with its reasons, organisation, remembered wrongs, and claims over several provinces.
- Four aims: cultural rights, autonomy, a federal state and independence. Refusals raise the aim, a weak movement lowers it.
- Demands with a deadline. A government grants, promises or refuses; silence counts as a refusal, and so does a broken promise.
- Decisions at any time: raise the standing of the language, give or close a parliament, and let the movement organise,
  watch it or suppress it. Suppression breaks the organisation, costs money and adds to the wrongs that people remember.
- Computer governments use the same rules. Governments that answer to voters give way more easily than others.
- Votes on independence. A government can agree to one unless the constitution forbids any part to leave. A refused movement
  with a parliament or a strong organisation can hold its own. Votes are counted by province from support, the share of the
  people and the campaign. Without agreement most opponents stay at home, and below 40% turnout the result counts for nothing.
- Declarations after a vote that was won without agreement. The government lets them go, takes over their offices, or does
  nothing for a year; then a strong movement with a parliament runs its provinces and a weak one gives up.
- Help from abroad: a government speaks up for a movement or pays it in secret. Both have a price, and payments can come to light.
  Computer governments only help where the quarrel concerns them: next door, for a people that also lives in their own
  country, or as one of the twelve leading powers.
- Armed struggle through the uprisings of [land and loyalty](provincial-war-and-rebellion.md), only where the lawful way is
  closed, and ten struggles that were being fought on 1 January 2000.
- Differences between campaigns, all from the seed. A movement has patient, bargaining or uncompromising leaders, and they
  change every four to eleven years; suppression and refusals bring the uncompromising to the front. They decide how soon it
  demands, calls a vote, raises its aim or takes up arms. A tide of opinion moves support by up to 12 points over the years.
  A campaign moves a vote by up to 9 points. The state of 1 January 2000 is the same in every campaign.
- Governments of the computer follow a line made of the temper of the state, the regime, the habit of regional
  self-government, the weight of security services against civic movements, other troubles and the view of whoever leads the
  government at the time. By that line they refuse, promise, grant, offer a vote or a parliament early, close a parliament or
  send the police. The tooltip on a movement abroad shows the line with its parts. Rights and a parliament together weigh
  more than the tide and a campaign.
- The page *Provinces > Self-rule*, a section on the page of each province, a map mode and an alert for demands.

Areas outside a government's control still count as its provinces for taxes, people and troops, and the map draws them in its
colour. Holders of their own come with recognition.

Not built: new countries, recognition, division by agreement and joining a neighbour. An area that leaves, by agreement or by
force, is marked as outside the government's control and is no country yet. A federal state can only come from an amendment
of the constitution. Where a people is a small minority of a province, as the Chechens are in the North Caucasus, it cannot
win the province by arms, because provinces are not divided.

## Principles

- A movement belongs to a people and not to a province. It can claim several provinces.
- No date and no outcome is scripted. No country is forced to survive or to break up.
- Every number has reasons that the player can read.
- War and repression have lasting costs for people, money and trust. Neither is an easy way out.

## What exists and what changes

| Exists | Use here |
|---|---|
| Communities of a people in each province, with living standard, radicals and loyalists | The source of a movement's strength |
| Anger and uprisings by province, which can hold several provinces | The armed stage. There is no second war system for rebels |
| An uprising with the goal "A country of their own" or "Return to their old country" | Belongs to a movement from now on. Uprisings for a different government stay as they are |
| The article "Leaving the state", regions, equality, religion and citizenship | Decide what is lawful and how people are treated |
| Smaller states that leave a union, federations and mergers | Stay as they are. A union with a neighbour uses the same talks |
| A province that breaks away and governs itself alone | Replaced by a country with all provinces that the movement holds |

## The movement

`IndependenceState` in the strategy state holds the movements. A movement has a people, the country it lives in, an aim,
a step, its support in each province, its organisation, its friends abroad and its history.

**Support** is worked out for each community of the people in each province, from 0 to 100, and moves slowly.

| Reason | Raises support | Lowers it |
|---|---|---|
| Will to self-rule | Opening value, own institutions, earlier statehood | Many years in peace and with rights |
| Rights | Language, faith, equality or citizenship refused | Rights granted and kept |
| Self-government | Taken away, or promised and not given | Autonomy or a federation that works |
| Living standard | Worse than in the rest of the country | Better, or fear of losing it |
| Economy | Own resources, a port, taxes paid above services received | Payments from the centre, dependence on its market |
| Treatment | Arrests, soldiers in the villages, forced labour, war | Amnesty, fair courts |
| Abroad | Kin state, money, arms, others who became free | No recognition in sight |

**Strength** of the movement is the support weighed by people and by organisation. Repression lowers organisation quickly
and raises support slowly.

**Claims.** A province is claimed when the people live there in number or when the opening data name it as homeland. Claims
are weighed by who lives there. A province without a clear majority is *disputed*: it votes separately, it can stay with
the old country, and other peoples in it can found movements of their own.

**Where movements come from.** The data file names those that existed in 2000. Any other people can found one when its
numbers, treatment and will are enough, so that new ones appear for reasons and old ones can fade.

## The ladder

| Step | What the movement asks for | Answers of the government |
|---|---|---|
| Culture | Schools, language, faith | Grant, delay, forbid |
| Autonomy | A parliament for its provinces | Autonomy law, home rule for single provinces, refuse |
| Federation | A share in the state as a whole | Amendment of the constitution, refuse |
| Referendum | A vote on leaving | Agree on question and date, leave it to the courts, forbid |
| Declaration | Its own state | Negotiate, blockade, send the army, let it go |
| Recognition | A seat among states | Recognise, object, claim the land for years |

A movement goes up a step when it is strong, the last answer was a refusal and the step has had its time. It can go down
again. Armed struggle is a branch of the ladder and not its end: it needs radicals, arms and closed lawful ways. Most
movements never take it up.

**Votes** are held by province and counted by people, from support, loyalty, fear and the campaign. The forecast shows a
range. A vote without agreement counts for less abroad, and opponents may stay away.

## A new country

**One hook.** All divisions go through one function, `World::divide(content, Division)`. A division names the old country,
the new or receiving country, the provinces and the agreed shares. It is carried out at the start of a day, in one step or
not at all. Every system divides its own part:

| System | Rule |
|---|---|
| People | Stay where they live. Nobody is created or lost. Papers follow the citizenship article of both states |
| Provinces, cities, plants, works, routes | Go with the land |
| Cash, reserves, debt | Agreed share. Both parts add up to the old amount exactly, the odd cent stays with the old country |
| Forces | Those stationed in the provinces or raised from its people; heavy weapons and nuclear arms by treaty |
| Budget, taxes, pensions | Split by people and output |
| Relations and treaties | The old country keeps them. The new one starts with none and applies |
| Organisations | Membership does not pass on |

A check after each division compares people, money, debt, forces and plants before and after.

**A full country.** Today the list of countries is fixed when a campaign begins. A born country is therefore stored in the
campaign with its own definition. A derived content, the loaded one plus all born countries, is built when a campaign is
loaded and after a birth. It keeps the identity of the original content, so that saves and replays stay valid. The new
country gets a government from the movement's leaders, a provisional constitution, laws, interest groups from its own
people, the shared focus tree, an army, relations and a currency. It may keep the old currency, tie its own to it, or let
it float.

**The player** may stay with the old country or lead the new one, through the existing change of government.

**Recognition** is given by one country at a time, from interest, kinship, the way independence came about, own movements at
home and pressure by others. Without it there are no loans, few trade agreements and no seats. A state that nobody
recognises can live on for decades.

## Peaceful division and joining

- **By agreement of leaders:** in a federation of two or more units, two governments that no longer agree can negotiate a
  division without a vote.
- **Joining a neighbour** of the same people: a vote on both sides. The country that loses land can object, and its allies can
  react.
- **Overseas areas** ask for a vote as others do. Distance and size raise the wish for self-rule, payments from the centre
  lower it.
- **Release:** a government can offer independence on its own account.

## Playing it

- **With a movement at home:** rights and money calm it over years. Repression works for a time and costs trust,
  legitimacy and relations.
- **Backing one abroad:** speeches, money, arms, training, recognition. Each has a price, a chance of being found out and
  a reaction. Arms strengthen the fighters within a movement and not those who negotiate.
- **The computer** answers by regime, culture, constitution and the cost of each way. It backs movements abroad rarely, and
  hardly ever when it has one at home.

## Opening state

`data/movements-2000.json` holds the opening values, written by `scripts/build_movements_data.py`, keyed by people, country and
province. Facts carry a source. Will, organisation and the starting step are judgements and are marked as such.

| Kind | Cases |
|---|---|
| Under international administration | Kosovo, East Timor |
| Open war | Chechnya, Sri Lanka, southern Sudan |
| De facto states without recognition | Abkhazia, South Ossetia, Transnistria, Nagorno-Karabakh, Somaliland, northern Cyprus |
| Disputed status | Western Sahara, Palestine, Kashmir, Taiwan |
| Armed groups | Kurdish areas, Aceh, Papua, Corsica, Basque country (the ceasefire ended in late 1999) |
| Lawful politics | Quebec, Scotland, Catalonia, Flanders, Montenegro |
| Agreement being carried out | Northern Ireland |
| Suppressed | Tibet, Xinjiang |

De facto states are not movements inside a country. They open as holders of their land, with the old country's claim and a
list of those who recognise them.

The former rule that no conflict of 1 January 2000 is represented ended with this file.

## Order of building

1. Data file, support, claims and the ladder up to autonomy, for the countries in the game. A page, a map mode and
   reasons.
2. Votes, answers, computer governments, support from abroad. The armed stage through the existing uprisings.
3. `divide` with its check, born countries and the derived content. The player may lead the new country.
4. Recognition, joining a neighbour, division by agreement, opening states of the further countries.

Requirements concerned: P08-05, P27-04, P27-09, P27-10. Their status in the register is unchanged.
