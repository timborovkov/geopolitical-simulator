# Grand-strategy campaign

The default desktop campaign adds a strategy layer to the integrated government
and economy model. It uses content/rules 42 and snapshot format 43, in
[`data/initial-2000-grand-strategy.json`](../data/initial-2000-grand-strategy.json).
Earlier packs keep their exact definitions and replay behaviour, and the terminal
client still starts the rules-38 pack unless you pass `--content`.

**Every strategy value is authored for play.** Force points, opinions, regional
weights, leanings, agenda effects and event outcomes are design values, not
historical measurements. Dated events use well-known occasions as prompts; their
choices and consequences are fictional.

## The loop

1. Pick one of 15 powers, an ambition and a difficulty.
2. Run one **agenda** at a time from a branching tree. Each unlocks the next.
3. Post **envoys** to smaller states. They work faster where your country already has ties. A large enough share brings a state into your
   sphere, which adds reach and strategic income. Rivals compete for the same states.
4. Spend **influence** on relations, pacts, denunciations, sanctions, covert action,
   interventions and recruitment.
5. Answer **decisions** and diplomatic offers. Unanswered ones lapse or go to your staff.
6. Keep the country fed, solvent and governable. Strategy costs are paid from the
   same Treasury as every ministry programme.
7. Meet every goal of your ambition to win. Play can continue afterwards.

## Systems

| System | What it does | Limits |
|---|---|---|
| Standing | Ranks powers by economy, military, reach, prestige and society | A game score, not a measure of national power |
| Diplomacy | Opinions, trade, non-aggression, alliances, sanctions, aid, explained acceptance | One opinion score per pair; separate from the fictional treaty-clause exercise |
| Influence | Shares in 159 smaller states, spheres, stability, interventions | An abstract percentage. It does **not** satisfy P23-08, which asks for influence built from concrete dependencies |
| Military | Army, navy and air strength, recruitment, readiness, mobilisation, stance | Strength points; no formations, equipment, fuel or bases |
| War | Declared goals, allies, weekly engagements, score, losses, exhaustion, offensives, peace terms | No fronts, occupation, movement or border changes |
| Decisions | Illustrated events with costs shown before you choose | Authored catalogue |

AI governments give the same strategy orders through the same validated command
handler as the player. World decisions are deterministic and replayable.

## Controls

Click a power to open diplomacy, or a smaller state to open influence. Icons at the
top left are alerts and open the screen that resolves them. The panel at the top
right tracks agendas and wars. Space plays and pauses, 1 to 5 set the speed, Escape
sets a decision aside. Map modes include spheres and relations.

In the terminal, load the pack with `--content data/initial-2000-grand-strategy.json`,
then use `strategy`, `rank`, `quote JSON` and `order JSON`.

## Rebuilding

`python3 scripts/build_grand_strategy_world.py --check` verifies the generated pack.

## Requirement status

This slice moves P25-01, P26-01, P26-07 and P40-01 from proposed to partial.
Relations also touch P23-01, but a single opinion score does not decompose them, so
that requirement stays proposed. The [register](implementation-register.csv) remains
authoritative.
