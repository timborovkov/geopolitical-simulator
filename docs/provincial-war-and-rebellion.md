# Land and loyalty

Who holds a province, what it costs to hold it, and what happens when its people have had enough. This
page belongs to the grand-strategy rules (43). See also [war](theatres-of-war.md) and
[provinces](provinces.md). Every number here is authored for play; none is a statistic.

## War by province

A front is still one number from −100 to 100 that battles move. Every point of it now buys ground in one
named province. A complete breakthrough is worth about six of the enemy's provinces in ten.

- **Next province.** Both staffs always have one province they are fighting for. The front card shows it
  with the share taken, and the map draws an arrow to it.
- **Objective.** Either the staff picks, or you name a province: on the front card, or in the panel of the
  province. A distant objective is reached step by step; what lies on the way has to fall first.
- **Pace.** An ordinary province takes 88% of the standard time. Hover to see the reasons.

| Reason | Time |
| --- | --- |
| Mountains, jungle, desert, long distances | +35%, +25%, +15%, +10% |
| Bad or good roads | up to +25%, down to −15% |
| Large cities | up to +30% |
| Seat of government | +80% |
| Each step away from your own land after the first | +10%, at most +40% |
| Distance across the sea, for the first step ashore | up to +30% |
| People who dislike their own capital | minus their old quarrel with it |
| Land that was yours | −15% |
| Your own land, being freed | −25%, and less with resistance |

Bad roads in the province ahead also cost up to 8 supply. Lost land is always fought for first, so a
counter-attack frees before it conquers. A defender against a landing cannot cross the sea back, but can
throw the enemy into it.

The computer names an objective too: provinces it claims, rich ones and lightly defended ones, weighed
against the time they take.

## Occupation

| Side | Effect |
| --- | --- |
| Occupier | A small yield, less garrisons. Each province ties down 1 to 4 army strength. |
| Loser | 70% of the industry there stands idle and its taxes are gone. |
| People | Mood falls by up to 30. Resistance settles near 55, higher in hills and forests and with time, lower where people disliked their old capital or were once your citizens. |

High resistance costs the occupier supply. From 70 partisans have a 5% chance each month to drive the
garrison out. When the war ends, every province goes home unless the treaty says otherwise. An armistice
is different: both armies stay where they are until a real peace.

## Provinces at the peace table

A province can be a term of peace when you hold it, or when it was once yours. At most two change hands
in one treaty and never the one with the capital. Rich and crowded provinces weigh more.

A ceded province brings its industry with it. Its mood starts bad, the loser keeps a claim, a grievance
and grounds for war for ten years, and infamy grows with its size. Taking back what was yours costs a
third of the infamy. An enemy who capitulates also returns land you once lost and now hold.

## Map

Fronts follow the provinces each side holds. Occupied provinces are striped in the colour of the
occupier in every map mode with provinces.

## Limits

- No units move between provinces; the front is one army on each side.
- Smaller states are one place and are still taken as a whole, in a campaign.
- Provinces touch where their outlines on the map touch. `scripts/build_province_borders.py` rebuilds that
  list and has to run again whenever provinces are added or redrawn.
