//! Stories any government can live through, whatever its system. All authored fiction:
//! no attack, illness or disaster here retells a real one, and no group is blamed.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("any_attack", "A Terrorist Attack", System(ANY), &[Over(G::Course, 1)], &[
        step("smoke", "Explosion at the Central Station", "warning",
            "A bomb has exploded in the central station during the morning rush hour. Many people have been killed or injured, and the hospitals are calling in extra staff. The country expects you to speak within minutes.",
            &[
                choose("Honour the victims", "Speak about the dead and call for calm.")
                    .does(&[Legit(6), Now(Approval, 3), Unrest(-3)]).mark("any_calm").then("cell", 60, 140),
                choose("Promise hard measures", "Meet the demand for strength, with a risk of hostility towards minorities.")
                    .odds(55, Home, &[], &[Now(Approval, 4), Mood(Of::Security, 7)], &[Unrest(6), Legit(-3), People(Folk::Minorities, -6)]).then("cell", 60, 140),
                choose("Visit the hospital first", "See the injured before you make a statement.")
                    .does(&[Legit(4), Now(Approval, 2)]).mark("any_calm").then("cell", 60, 140),
            ]),
        step("cell", "The Suspects Are Identified", "detective",
            "Investigators have identified four suspects who acted without support from a foreign state. The public is angry, and members of a minority fear revenge. The security services ask for wider powers.",
            &[
                choose("Hold an open trial", "Present all the evidence and guarantee a proper defence.")
                    .pay(10, 3).odds(68, Desk, &[(Did("any_calm"), 8, "the public has remained calm")], &[Legit(8), Now(Prestige, 4), Mood(Of::Civic, 6)], &[Legit(-4), Mood(Of::Security, -5)]).then("stone", 300, 420),
                choose("Pass an emergency law", "Allow longer detention and more surveillance, at a cost to civil rights.")
                    .does(&[For(Covert, 12, 1500), Mood(Of::Security, 8), Mood(Of::Civic, -9), Legit(-3)]).mark("any_drawer").then("stone", 300, 420),
                choose("Reform the security services", "Make agencies share information that they held separately.")
                    .pay(10, 8).does(&[Now(Administration, 2), Mood(Of::Security, -4), For(Covert, 8, 1200)]).then("stone", 300, 420),
                choose("Leave it to the police", "Continue the investigation under existing law.")
                    .does(&[Legit(1)]).then("stone", 300, 420),
            ]),
        step("stone", "The First Anniversary", "people",
            "One year after the attack, the families of the victims ask for a memorial. They have also written to three ministries to ask what has improved. They do not want a political ceremony.",
            &[
                choose("Answer their letter in full", "Explain the changes and admit mistakes.")
                    .does(&[Legit(6), Mood(Of::Civic, 5)]),
                choose("Fund compensation and treatment", "Give practical help to survivors and families.")
                    .pay(0, 5).does(&[Legit(5), Now(Approval, 2), People(Folk::Clerks, 4)]),
                choose("Send a wreath", "Make a small gesture and leave the letter unanswered.")
                    .does(&[Legit(-2)]),
            ]).echo(&[(Did("any_drawer"), "The emergency law was meant to last for six months, but it is still in force.")]),
    ]).again(11).driven(&[(Over(G::Tension, 35), 8), (Over(G::Unrest, 30), 6)]),
    chain("any_illness", "The Leader's Health", System(ANY), &[Over(G::Course, 6), Over(G::Office, 4)], &[
        step("doctor", "A Serious Diagnosis", "medic",
            "Your doctor recommends months of treatment and rest. The chances of recovery are good. Your advisers have prepared a statement that speaks only of a cold.",
            &[
                choose("Tell the public the truth", "Win public trust and unsettle your political allies.")
                    .odds(70, Home, &[], &[Legit(7), Now(Approval, 5)], &[Loyal(-7), Now(EliteSupport, -4), Now(LegislativeSupport, -3)]).mark("any_candid").then("deputy", 90, 200),
                choose("Announce a cold", "Hide the illness and risk discovery.")
                    .odds(45, Circle, &[], &[Loyal(3), Now(Influence, 5)], &[Legit(-8), Loyal(-6), Now(Prestige, -4)]).then("deputy", 90, 200),
                choose("Announce a long working holiday", "Reduce your duties without giving the full reason.")
                    .does(&[Legit(-2), Now(Influence, -10)]).then("deputy", 90, 200),
            ]),
        step("deputy", "The Deputy Takes Over", "crown",
            "Your deputy is leading the government during your treatment. Several delayed decisions have already been made. Some ministers ask who would take over if you could not return.",
            &[
                choose("Settle the succession in writing", "Name a successor in a sealed document.")
                    .pay(15, 0).does(&[Heir(22), Legit(4), Now(LegislativeSupport, 3)]).mark("any_envelope").then("return", 120, 260),
                choose("Leave the choice to voters", "Insist that only an election can decide the succession.")
                    .only(VOTE).does(&[Legit(4), Mood(Of::Civic, 3), Now(LegislativeSupport, -2)]).then("return", 120, 260),
                choose("Govern from your sickbed", "Keep control of all decisions despite the illness.")
                    .only(CLOSED).odds(52, Circle, &[], &[Loyal(7)], &[Loyal(-7), Heir(-6)]).then("return", 120, 260),
                choose("Concentrate on recovery", "Trust the deputy and the administration for now.")
                    .does(&[Now(Administration, 1), Now(Influence, -5)]).then("return", 120, 260),
            ]),
        step("return", "Return to Office", "star",
            "The doctor allows you to return to work but advises caution. The public has followed your recovery with sympathy. You must decide how to use the time ahead.",
            &[
                choose("Delegate more work", "Keep the main decisions and share the others.")
                    .pay(10, 0).does(&[Now(Administration, 3), Heir(10), Legit(3)]),
                choose("Improve public health care", "Use public sympathy to win support for a health law.")
                    .pay(5, 18).odds(66, Home, &[(Did("any_candid"), 10, "you were honest about your illness")], &[Legit(6), People(Folk::Pensioners, 7), For(PublicMood, 2, 1500)], &[Now(LegislativeSupport, -4)]),
                choose("Carry on as before", "Take back full control against your doctor's advice.")
                    .does(&[Now(Influence, 10), Loyal(2), Heir(-6)]),
            ]).echo(&[(Did("any_envelope"), "A signed document now settles who would succeed you.")]),
    ]).again(15).driven(&[(Over(G::Office, 9), 8)]),
    chain("any_river", "A Great Flood", System(ANY), &[], &[
        step("gauge", "The River Is Rising", "waves",
            "The river has almost reached the highest level ever recorded. About three hundred thousand people live on the land behind the dykes. The gauge keeper warns that there is little time.",
            &[
                choose("Evacuate tonight", "Move residents to safety, at the risk of a false alarm.")
                    .pay(0, 10).odds(72, Desk, &[], &[Legit(9), Now(Approval, 4)], &[Now(Approval, -3)]).mark("any_buses").then("mud", 60, 160),
                choose("Raise the dykes with sandbags", "Rely on thousands of volunteers to hold back the water.")
                    .odds(52, Desk, &[(Happy(Of::Civic, 55), 8, "strong support from civic groups")], &[Now(Approval, 5), Legit(5), Mood(Of::Civic, 6)], &[Now(Approval, -4), Legit(-5), Now(Cash, -10)]).won("dyke", 300, 600).lost("mud", 60, 160),
                choose("Wait for the official forecast", "Avoid a hasty decision and lose valuable hours.")
                    .does(&[Legit(-7), Now(Approval, -4), Now(Cash, -14), Now(FoodCapacity, -3)]).then("mud", 60, 160),
            ]),
        step("mud", "After the Flood", "house",
            "The water has gone down and left whole streets covered in mud. Many families have lost their furniture and savings. Insurance companies refuse to cover much of the damage.",
            &[
                choose("Pay every household", "Give quick help without a long application.")
                    .pay(0, 18).does(&[Legit(7), Now(Approval, 4), People(Folk::Precarious, 7)]).then("dyke", 400, 700),
                choose("Offer loans without interest", "Limit the cost to the state and require an application.")
                    .pay(0, 6).odds(60, Desk, &[], &[Legit(4), For(Income, 4, 900)], &[Legit(-4), People(Folk::Precarious, -5)]).then("dyke", 400, 700),
                choose("Send the army to clear up", "Use soldiers to clean streets and homes.")
                    .does(&[Mood(Of::Security, 6), Now(Approval, 1), Now(Readiness, -3)]).then("dyke", 400, 700),
            ]),
        step("dyke", "Protection against Future Floods", "map",
            "An engineer shows that the flooded houses were built on former water meadows. The government can build higher walls or give the river more space. She recommends the second option.",
            &[
                choose("Restore the flood meadows", "Resettle four thousand families and gain lasting protection.")
                    .pay(20, 18).does(&[Now(FoodCapacity, 2), Mood(Of::Civic, 8), Legit(3), Mood(Of::Farmers, -5), For(Income, 7, 2200)]),
                choose("Build a higher wall", "Protect the existing homes with a large construction project.")
                    .pay(0, 20).does(&[Now(Approval, 3), Mood(Of::Labour, 5), Plant(Good::Steel, 1)]),
                choose("Improve river monitoring", "Train another gauge keeper without further protection.")
                    .does(&[Now(Approval, 1), Legit(-1)]),
            ]).echo(&[(Did("any_buses"), "People in the lower town remember that you ordered the evacuation in time.")]),
    ]).again(9),
    chain("any_archive", "The Secret Archive", System(ANY), &[Over(G::Course, 3)], &[
        step("key", "Files from a Difficult Past", "lock",
            "A secret archive has been discovered in the cellar of the interior ministry. Its files describe political crimes from an earlier period. Some of the victims and those responsible are still alive.",
            &[
                choose("Open the archive to everyone", "Give citizens access and support, although old elites object.")
                    .pay(20, 3).does(&[Legit(8), Mood(Of::Civic, 9), Now(EliteSupport, -5), Loyal(-6), Unrest(3)]).mark("any_opened").then("name", 400, 800),
                choose("Appoint a commission of historians", "Let experts examine the files and publish a report.")
                    .pay(5, 2).does(&[Legit(4), Mood(Of::Professionals, 4)]).then("name", 400, 800),
                choose("Keep the archive closed", "Protect the elite and disappoint those who want the truth.")
                    .does(&[Loyal(4), Now(EliteSupport, 3), Mood(Of::Civic, -5)]).then("name", 400, 800),
            ]),
        step("name", "A Respected Name in the Files", "scroll",
            "The files show that a national figure was responsible for crimes against forty people. A school and a street bear his name. The granddaughter of one victim teaches at the school.",
            &[
                choose("Rename the school", "Honour the forty victims, against some local resistance.")
                    .pay(10, 0).odds(63, Home, &[(Did("any_opened"), 10, "the files are open to everyone")], &[Legit(8), Mood(Of::Civic, 8), People(Folk::Minorities, 6)], &[Mood(Of::Faith, -5), Unrest(4), Legit(2)]),
                choose("Keep the name and add a plaque", "Explain the crimes beside the original sign.")
                    .does(&[Legit(4), Mood(Of::Faith, -2)]),
                choose("Remove the bust quietly", "Avoid a public debate, which weakens your credibility.")
                    .does(&[Legit(-3)]),
            ]),
    ]).again(16),
    chain("any_line", "The Estuary Bridge", System(ANY), &[Over(G::Course, 5), Peace], &[
        step("strait", "Plans for a Bridge", "boat",
            "Homes and jobs lie on opposite sides of an estuary, connected only by an unreliable ferry. A bridge has been discussed for ninety years. Residents ask for a decision.",
            &[
                choose("Build a landmark bridge", "Aim for prestige and growth, with a risk of high costs.")
                    .pay(5, 30).odds(52, Desk, &[], &[For(Income, 16, 2400), Now(Prestige, 6), Now(Approval, 3)], &[Now(Cash, -18), For(Income, 8, 1800), Legit(-3)]).then("toll", 700, 1200),
                choose("Build a simple bridge", "Choose a cheaper design that meets the need.")
                    .pay(0, 18).does(&[For(Income, 10, 2400), Now(Approval, 1), Plant(Good::Steel, 1)]).then("toll", 700, 1200),
                choose("Buy two new ferries", "Improve the present connection at a low cost.")
                    .pay(0, 3).does(&[For(Income, 3, 1500)]),
                choose("Postpone the project", "Save the money and disappoint the residents.")
                    .does(&[Now(Approval, -1)]),
            ]),
        step("toll", "Opening the Bridge", "flag",
            "The bridge is complete and already in use. The government must choose a name and decide whether drivers should pay a toll. The old ferry service will end.",
            &[
                choose("Name it after the ferryman", "Honour local history and charge no toll.")
                    .does(&[Now(Approval, 4), Legit(4), For(Income, -4, 1200)]),
                choose("Charge a toll", "Recover the building costs from those who use the bridge.")
                    .does(&[Now(Cash, 14), People(Folk::Workers, -4)]),
                choose("Name it after yourself", "Seek prestige and risk public criticism.")
                    .odds(40, Circle, &[(Ruled(CLOSED), 15, "loyal officials control the media")], &[Now(Prestige, 4), Loyal(5)], &[Now(Approval, -4), Legit(-4)]),
            ]),
    ]).again(14),
];
