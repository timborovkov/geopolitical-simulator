//! Poland.
//!
//! Background around 1 January 2000: a cabinet of two parties that wanted different
//! things, a president from a third, farmers who had blocked roads the winter before,
//! mines and state farms closing, talks with the European Union in their second year, and
//! a border with Ukraine and Belarus that people crossed daily with bags. The rest is
//! fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("pol_cabinet", "The Divided Coalition", Nation("POL"), &[], &[
        step("letter", "The Junior Partner's Threat", "envelope",
            "Ministers from the smaller coalition party have prepared letters of resignation. They demand a stricter budget and faster reform. Without them, the government loses its majority in parliament.",
            &[
                choose("Accept their budget demands", "The coalition survives with lower spending, and the unions protest.")
                    .pay(15, 0).does(&[Now(LegislativeSupport, 5), For(Income, 9, 1000), Mood(Of::Labour, -7)]).mark("pol_thrift").then("night", 400, 800),
                choose("Govern without them", "Lead a minority government that needs new allies for every bill.")
                    .does(&[Now(LegislativeSupport, -8), Mood(Of::Labour, 6), Now(Approval, 2)]).mark("pol_alone").then("night", 400, 800),
                choose("Wait for them to back down", "Avoid a decision and hope that they fear new elections.")
                    .odds(50, Luck, &[(Over(G::Approval, 48), 10, "the government is popular")], &[Now(LegislativeSupport, 3), Now(Prestige, 2)], &[Now(LegislativeSupport, -6), Now(Approval, -3)]).then("night", 400, 800),
            ]),
        step("night", "The Tax Vote", "clock",
            "The tax reform comes to a vote in parliament tonight, and the majority is uncertain. Several of your deputies are absent or undecided. A defeat would damage the government's authority.",
            &[
                choose("Go ahead with the vote", "Gather every deputy and accept the risk of defeat.")
                    .only(VOTE).pay(5, 0).odds(54, Home, &[(Did("pol_alone"), -10, "no partner to supply votes")], &[Now(LegislativeSupport, 5), For(Income, 8, 1200), Votes(5)], &[Now(LegislativeSupport, -5), Votes(-5)]).then("palace", 600, 1000),
                choose("Withdraw the bill", "Avoid defeat, although investors doubt the government's resolve.")
                    .does(&[For(Income, -6, 800), Now(LegislativeSupport, 2), Mood(Of::Labour, 3)]).then("palace", 600, 1000),
                choose("Enact the reform by decree", "The law takes effect without the consent of parliament.")
                    .only(CLOSED).does(&[For(Income, 8, 1200), Loyal(3), Legit(-5)]).then("palace", 600, 1000),
            ]),
        step("palace", "The Presidential Veto", "seal",
            "The president comes from the opposing camp and has refused to sign seven of your laws. He says that he would sign some of them if the government consulted him earlier. Several reforms are waiting.",
            &[
                choose("Negotiate with the president", "Offer changes in return for his signature on the most important laws.")
                    .pay(20, 0).does(&[Now(Administration, 3), Legit(5), Now(LegislativeSupport, 4), Mood(Of::Faith, -5)]),
                choose("Appeal to the public", "Publish the blocked laws and let voters judge the veto.")
                    .odds(46, Home, &[(Did("pol_thrift"), 9, "your budget figures proved right")], &[Now(Approval, 5), Legit(3)], &[Now(Approval, -5), Now(LegislativeSupport, -4)]),
                choose("Pause new legislation", "Avoid conflict for a time and leave reforms unfinished.")
                    .does(&[Now(Administration, -2), Mood(Of::CivilService, 4), Unrest(-2)]),
            ]).echo(&[(Did("pol_alone"), "Former coalition ministers now criticise the government from the opposition benches.")]),
    ]).driven(&[(Under(G::Approval, 45), 6)]).again(14),
    chain("pol_blockade", "Protests in the Countryside", Nation("POL"), &[], &[
        step("bridge", "Farmers Block the Roads", "tractor",
            "Farmers have blocked the main road to the border with more than a thousand tractors. They are protesting against cheap imported grain and falling prices. Lorry traffic has come to a halt.",
            &[
                choose("Buy the harvest at a fair price", "State stores fill quickly, and the protest ends at a high cost.")
                    .pay(0, 22).does(&[Mood(Of::Farmers, 10), Unrest(-5), Mood(Of::Business, -4)]).mark("pol_bought").then("sash", 500, 900),
                choose("Clear the road with police", "Traffic resumes, but the use of force may spread the protest.")
                    .odds(48, Desk, &[(Over(G::Unrest, 30), -8, "unrest across the country")], &[Now(Approval, 2), Mood(Of::Farmers, -7), Now(Administration, 1)], &[Unrest(9), Mood(Of::Farmers, -9), Now(Approval, -5)]).mark("pol_cannon").then("sash", 500, 900),
                choose("Go and speak to the farmers", "Listen to their demands in person at the blockade.")
                    .pay(5, 0).odds(56, Luck, &[], &[Now(Approval, 5), Mood(Of::Farmers, 6), Unrest(-4)], &[Now(Prestige, -3), Now(Approval, -2)]).then("sash", 500, 900),
            ]),
        step("sash", "A Populist Leader Emerges", "megaphone",
            "The leader of the blockades has become a national figure. He accuses all established politicians of corruption and promises to defend the countryside. His support in opinion polls is growing.",
            &[
                choose("Debate him on television", "Answer his claims with facts in front of a national audience.")
                    .only(VOTE).pay(5, 0).odds(44, Home, &[(Did("pol_bought"), 10, "farmers remember your help")], &[Votes(9), Now(Approval, 4)], &[Votes(-8), Now(Approval, -4)]).then("field", 600, 1000),
                choose("Offer him a government post", "Bring him into the ministry of agriculture, to the dismay of experts.")
                    .does(&[Now(LegislativeSupport, 4), Legit(-4), Mood(Of::Farmers, 4), Mood(Of::Professionals, -5)]).then("field", 600, 1000),
                choose("Order a tax investigation", "Nothing illegal is found, and the move looks like political pressure.")
                    .does(&[Legit(-4), Unrest(3), Mood(Of::Security, 3)]).then("field", 600, 1000),
            ]),
        step("field", "The Future of Small Farms", "grains",
            "Millions of people live from farms that are too small to earn a decent income. Many young people have already left for Western Europe. Farmers ask the government whether it still sees a future for them.",
            &[
                choose("Support farm cooperatives", "Help neighbours to combine land and share machinery.")
                    .pay(5, 14).does(&[Now(FoodCapacity, 5), Plant(Good::Grain, 1), Mood(Of::Farmers, 4), People(Folk::Farmers, 6)]),
                choose("Subsidise small farms", "Preserve rural life and landscapes at a permanent cost to the budget.")
                    .pay(0, 18).does(&[Mood(Of::Farmers, 9), Now(Approval, 3), For(Income, -4, 1200)]),
                choose("Encourage other careers", "Let small farms close, which helps the economy and angers the countryside.")
                    .does(&[For(Income, 6, 900), Mood(Of::Farmers, -7), Now(Prestige, 1)]),
            ]).echo(&[(Did("pol_cannon"), "Farmers still blame the government for the use of water cannon at the blockade.")]),
    ]).driven(&[(Cheap(Good::Grain, 95), 9)]),
    chain("pol_border", "The Eastern Border", Nation("POL"), &[Over(G::Course, 2)], &[
        step("stamp", "Small Traders at the Border", "path",
            "Thousands of Ukrainians cross the border at Medyka on foot each week to trade in small goods, and towns on both sides depend on them. The European Union wants stricter controls before Poland joins. A new visa rule is being prepared.",
            &[
                choose("Issue free visas quickly", "Expand the consulate in Lviv and keep the border open for local trade.")
                    .pay(10, 12).does(&[With("UKR", 9), With("DEU", -3), For(Income, 5, 1200)]).mark("pol_free_visa").then("fence", 600, 1000),
                choose("Build the border fence", "Meet European demands in full, at the cost of relations with Kyiv.")
                    .pay(0, 12).does(&[With("DEU", 6), With("FRA", 4), With("UKR", -8), Mood(Of::Security, 5)]).mark("pol_fence").then("fence", 600, 1000),
                choose("Delay the new rules", "Local trade continues, and Brussels grows impatient.")
                    .does(&[With("DEU", -4), With("UKR", 4), Now(Administration, -1)]).then("fence", 600, 1000),
            ]),
        step("fence", "Families Divided by the Border", "boat",
            "The river Bug has separated families since the border was drawn in 1944. Relatives on both banks ask for one day a year on which they may cross freely. Border guards on both sides are uncertain.",
            &[
                choose("Open the river for one day", "Allow all families to cross without visas once a year.")
                    .pay(10, 0).odds(62, Abroad, &[(Did("pol_free_visa"), 10, "both consulates cooperate well"), (Did("pol_fence"), -8, "the new fence complicates crossings")], &[With("UKR", 8), Now(Prestige, 4), Land("BLR", 5, 1), Now(Approval, 3)], &[With("DEU", -3), Mood(Of::Security, -4)]).then("road", 600, 1000),
                choose("Issue individual permits", "Allow visits on application, with full border checks.")
                    .does(&[With("UKR", 3), Now(Administration, 1), Mood(Of::Civic, -2)]).then("road", 600, 1000),
                choose("Refuse any exception", "Border security comes first, and the families are disappointed.")
                    .does(&[Mood(Of::Security, 4), With("UKR", -4), Legit(-2)]).then("road", 600, 1000),
            ]),
        step("road", "Ukraine's European Future", "scales",
            "Kyiv asks whether Poland would support Ukrainian membership of the European Union once the necessary reforms are complete. Several Western ambassadors advise against a clear promise. Moscow is watching the answer closely.",
            &[
                choose("Promise public support", "Argue for Ukraine in Brussels, despite scepticism among older members.")
                    .pay(20, 0).odds(52, Abroad, &[(Likes("DEU", 50), 9, "Berlin trusts your judgement"), (Did("pol_free_visa"), 6, "free visas have brought people closer")], &[With("UKR", 12), Now(Prestige, 6), Region("eurasia", 3), With("RUS", -6)], &[With("FRA", -5), With("RUS", -5), With("UKR", 5)]),
                choose("Offer practical help instead", "Fund scholarships, schools and roads without a promise of membership.")
                    .pay(5, 14).does(&[With("UKR", 8), Science(30), Mood(Of::Professionals, 4)]),
                choose("Decline to commit", "Avoid a dispute with Paris and Moscow, and disappoint Kyiv.")
                    .does(&[With("UKR", -7), With("RUS", 4), With("FRA", 3)]),
            ]).echo(&[(Did("pol_fence"), "Ukraine's ambassador points to the new border fence as a sign of distrust.")]),
    ]),
    chain("pol_home", "Emigration and Housing", Nation("POL"), &[Over(G::Course, 8)], &[
        step("bus", "Leaving for Britain", "people",
            "Young workers are leaving small towns for jobs in Britain and Ireland. Local firms cannot find plumbers, dentists or builders. Mayors ask the government for a way to bring people back.",
            &[
                choose("Support those who return", "Offer tax relief and start-up loans to returning emigrants.")
                    .pay(5, 18).odds(50, Desk, &[(Over(G::Administration, 78), 9, "efficient public offices")], &[For(Income, 10, 1500), People(Folk::Professionals, 6), Now(Approval, 4)], &[Now(Approval, -2), Now(Cash, -8)]).mark("pol_return").then("nurse", 600, 1000),
                choose("Recruit workers from the east", "Ukrainian workers fill the gaps, although unions fear lower wages.")
                    .does(&[For(Income, 9, 1400), With("UKR", 7), Mood(Of::Labour, -7), Mood(Of::Business, 5)]).mark("pol_guests").then("nurse", 600, 1000),
                choose("Accept free movement", "The money sent home helps families, but small towns keep shrinking.")
                    .does(&[For(Income, 4, 900), Now(Approval, -3), Mood(Of::Farmers, -3)]).then("nurse", 600, 1000),
            ]),
        step("nurse", "Shortage of Nurses", "medic",
            "District hospitals are short of staff because nurses can earn far more in Norway or Britain. On some night shifts, two nurses care for more than sixty patients. Hospital directors warn that wards will have to close.",
            &[
                choose("Raise nurses' pay by a third", "Keep staff at home at considerable cost to the budget.")
                    .pay(0, 24).does(&[Now(Administration, 2), People(Folk::Pensioners, 9), Mood(Of::Professionals, 6), For(Income, -5, 1200)]).then("estate", 600, 1000),
                choose("Merge smaller hospitals", "Staffing improves, but patients must travel further.")
                    .does(&[Now(Administration, 2), Now(Approval, -4), For(Income, 6, 1200), Unrest(3)]).then("estate", 600, 1000),
                choose("Award public honours", "Nurses receive recognition without better pay or conditions.")
                    .does(&[Now(Approval, 1), Mood(Of::Professionals, -6)]).then("estate", 600, 1000),
            ]),
        step("estate", "Unaffordable Flats", "buildings",
            "Young couples in large cities cannot afford a home. A flat costs fourteen years of average wages, while investors leave many flats empty. Pressure on the government to act is growing.",
            &[
                choose("Build public rental housing", "Offer affordable flats to workers, against the wishes of developers.")
                    .pay(5, 26).does(&[People(Folk::Workers, 9), Now(Approval, 5), Mood(Of::Business, -6), For(PublicMood, 1, 1200)]),
                choose("Tax empty flats", "Encourage owners to rent out or sell unused homes.")
                    .pay(15, 0).odds(50, Desk, &[(Did("pol_return"), 9, "returning workers support the tax")], &[For(Income, 9, 1500), Mood(Of::Civic, 6), Legit(3)], &[Mood(Of::Business, -7), Now(LegislativeSupport, -4)]),
                choose("Reserve flats for supporters", "Reward loyalty to the government with housing.")
                    .only(CLOSED).does(&[Loyal(7), Legit(-5), Mood(Of::Civic, -5)]),
                choose("Leave it to the market", "Construction continues, but prices stay out of reach for the young.")
                    .does(&[Mood(Of::Business, 5), People(Folk::Students, -8), For(Income, 4, 900)]),
            ]).echo(&[(Did("pol_guests"), "Ukrainian workers now make up a large part of the building trade."), (Did("pol_return"), "Several emigrants have returned to the town and opened businesses.")]),
    ]).again(20),
];
