//! Occasional events of the pack: which countries they suit, and what their cards say.
//!
//! The pack fixes the answers and their effects. The words on the card are written here,
//! plainly, and some events are told differently in a poor country than in a rich one.
use super::prelude::*;
use super::{CountryId, If, StrategyEvent};
use crate::{Content, World as Sim};

/// One way to tell an event, for countries where all the facts hold. The first that
/// fits is told; an event none of whose tellings fits does not happen there.
struct Telling {
    event: &'static str,
    facts: &'static [If],
    title: &'static str,
    text: &'static str,
}
const fn tell(
    event: &'static str,
    facts: &'static [If],
    title: &'static str,
    text: &'static str,
) -> Telling {
    Telling {
        event,
        facts,
        title,
        text,
    }
}
static TELLINGS: &[Telling] = &[
    tell(
        "millennium_summit",
        &[],
        "The Millennium Summit",
        "The United Nations has called heads of state and government to New York to agree on goals for the new century. Every member may send its leader.",
    ),
    tell(
        "euro_cash",
        &[],
        "New Notes and Coins in Europe",
        "The countries of the common currency are putting its notes and coins into circulation. Banks and shops ask what position your government takes.",
    ),
    tell(
        "athens",
        &[],
        "The Olympic Games in Athens",
        "The stadiums in Athens are ready, and the Summer Games will open soon. The sports ministry asks how much money the national team will receive.",
    ),
    tell(
        "strike_wave",
        &[No(&Lives(Statute::UnionsBanned)), Over(G::Wealth, 10_000)],
        "Strikes in Public Services",
        "Bus drivers began the strike, and nurses and teachers have joined it. The unions say that pay has fallen behind prices for three years.",
    ),
    tell(
        "strike_wave",
        &[No(&Lives(Statute::UnionsBanned))],
        "Strike over Unpaid Wages",
        "Teachers and railway workers have stopped work because their wages arrive months late. Other public employees are ready to join them.",
    ),
    tell(
        "strike_wave",
        &[],
        "Work Stops without a Union",
        "Workers in several cities have stopped work, although independent unions are banned. Nobody has signed the list of demands.",
    ),
    tell(
        "scandal",
        &[No(&Lives(Statute::StatePress)), Under(G::Wealth, 3_000)],
        "Aid Money in a Minister's Account",
        "A newspaper has published bank records that show aid money in the account of one of your ministers. The donors have asked for an explanation before the next payment.",
    ),
    tell(
        "scandal",
        &[No(&Lives(Statute::StatePress))],
        "A Minister's Second Set of Books",
        "A newspaper has published invoices and photographs that show how one of your ministers hid income. The opposition asks what you knew.",
    ),
    tell(
        "scandal",
        &[],
        "A Private Letter about a Minister",
        "No newspaper may print it, but copies of a letter about a minister's hidden income pass from hand to hand. Senior officials have read it.",
    ),
    tell(
        "defector",
        &[Over(G::Prestige, 35), Ruled(CLOSED)],
        "A Foreign Officer Changes Sides",
        "A foreign intelligence officer has crossed over to one of your embassies. He offers the names of informers in return for a house, a pension and protection.",
    ),
    tell(
        "defector",
        &[Over(G::Prestige, 35)],
        "A Foreign Official Asks for Asylum",
        "A man at your embassy says that he led a secret department in his own country. He offers information in return for a passport and protection.",
    ),
    tell(
        "bumper_harvest",
        &[Over(G::Food, 85), Under(G::Wealth, 3_000)],
        "More Grain than the Stores Can Hold",
        "The harvest is the best for years, and sacks of grain stand in the open beside full stores. Prices are falling, and farmers fear for the cost of next year's seed.",
    ),
    tell(
        "bumper_harvest",
        &[Over(G::Food, 85), Under(G::Towns, 80)],
        "A Very Good Harvest",
        "The stores are full, and grain prices are falling. Consumers are pleased. Farmers warn that they will earn less than last year.",
    ),
    tell(
        "blackout",
        &[Under(G::Wealth, 2_000)],
        "The Capital without Electricity",
        "The only high-voltage line to the capital has failed. Hospitals have fuel for their generators for three days, and spare parts must come from abroad.",
    ),
    tell(
        "blackout",
        &[Over(G::Wealth, 10_000)],
        "Blackout in the Capital",
        "A relay failed, and within minutes the whole region lost electricity. Trains stopped, and hospitals run on emergency power.",
    ),
    tell(
        "blackout",
        &[],
        "The Power Grid Fails",
        "An overloaded line has failed, and several provinces have no electricity. Engineers say that the grid has not been renewed for thirty years.",
    ),
    tell(
        "laureate",
        &[Over(G::Wealth, 9_000)],
        "A Nobel Prize for One of Your Scientists",
        "One of your scientists has won a Nobel Prize for work done at a public university. She uses her first interview to ask for better laboratories.",
    ),
    tell(
        "border_incident",
        &[Under(G::Wealth, 2_000), Under(G::Towns, 55)],
        "A Cattle Raid across the Border",
        "Armed men crossed the border at night and drove off four hundred cattle. Soldiers who followed them exchanged fire with a foreign patrol, and both sides have wounded.",
    ),
    tell(
        "border_incident",
        &[],
        "Shots at the Border",
        "Two patrols met in fog and opened fire. Each side has a wounded soldier and blames the other.",
    ),
    tell(
        "refugees",
        &[Over(G::Wealth, 12_000)],
        "Asylum Seekers without Shelter",
        "Thousands of people who fled from fighting have applied for asylum within a few weeks. The reception centres are full, and mayors ask who will pay for more beds.",
    ),
    tell(
        "refugees",
        &[Under(G::Wealth, 2_500)],
        "A Camp beside the Border Villages",
        "Thousands of people who fled from fighting have settled in the fields near the border. The villages share their wells with them and are running short of food themselves.",
    ),
    tell(
        "refugees",
        &[],
        "Refugees at the Border",
        "Thousands of people who fled from fighting have reached the border on foot. Local mayors say that they have no more beds.",
    ),
    tell(
        "arms_fair",
        &[Over(G::Wealth, 1_500), Ruled(CLOSED)],
        "Weapons on Show for Friendly Armies",
        "The defence ministry would like to invite manufacturers and foreign generals to a display of weapons in the capital. The army has already chosen what it would like to buy.",
    ),
    tell(
        "arms_fair",
        &[Over(G::Wealth, 1_500)],
        "An International Arms Fair",
        "Arms manufacturers from thirty countries want to exhibit in your capital. The generals are interested, and protesters have announced a march.",
    ),
    tell(
        "think_tank",
        &[Over(G::Wealth, 2_500), Ruled(CLOSED)],
        "A Confidential Report Reaches the Embassies",
        "One of your officials has written that the foreign ministry misjudges its most important partners. The report was meant for three readers, and several embassies have a copy.",
    ),
    tell(
        "think_tank",
        &[Over(G::Wealth, 2_500)],
        "Criticism of the Foreign Ministry",
        "A report by one of your own officials argues that the foreign ministry prepares for problems of the last decade. Several embassies already have a copy.",
    ),
    tell(
        "concert",
        &[Over(G::Wealth, 9_000), Ruled(VOTE)],
        "A Famous Band Returns",
        "A band that was popular when your ministers were students will play in the national stadium. Tickets sold out within minutes, and you are invited.",
    ),
    tell(
        "concert",
        &[Under(G::Wealth, 9_000), No(&Ruled(PERSON | CLERGY))],
        "The National Song Festival",
        "Singers from every region will meet in the capital for a festival that began as a village competition. The organisers have kept a seat for you.",
    ),
    tell(
        "general_speaks",
        &[Ruled(VOTE)],
        "The Chief of Staff Criticises the Government",
        "Your chief of staff has told a newspaper that the forces are badly equipped and that the cabinet does not listen. Officers are expected to stay out of politics.",
    ),
    tell(
        "general_speaks",
        &[Ruled(PARTY | CROWN | CLERGY | JUNTA)],
        "A General Makes a Speech",
        "A senior general has complained to a hall full of cadets about old equipment and bad decisions in the capital. The cadets applauded for a long time.",
    ),
    tell(
        "bridge",
        &[Over(G::Wealth, 6_000)],
        "An Expensive Bridge Is Finished",
        "A new bridge is ready, two years late and far over budget. Drivers like it, and the auditors have questions about the contract.",
    ),
    tell(
        "bridge",
        &[],
        "A Bridge Paid for from Abroad",
        "A bridge built with a foreign loan is ready to open. It saves farmers a day's journey, but the bill is higher than the contract allowed.",
    ),
    tell(
        "oil_shock",
        &[Makes(Good::Oil, 3)],
        "A Tanker Incident Raises the Oil Price",
        "An incident with a tanker has driven up the oil price within hours. Your oil earns more, but drivers at home expect cheap fuel.",
    ),
    tell(
        "oil_shock",
        &[Under(G::Wealth, 2_500)],
        "Buses Stop because Fuel Is Too Expensive",
        "An incident with a tanker has driven up the oil price within hours. Bus owners in the capital have stopped driving, and the price of food in the markets is rising with it.",
    ),
    tell(
        "oil_shock",
        &[],
        "Fuel Prices Jump",
        "An incident with a tanker has driven up the oil price within hours. Filling stations are raising their prices, and hauliers ask for help.",
    ),
    tell(
        "royal_visit",
        &[Throne],
        "A State Visit to the Palace",
        "A foreign head of state will visit the palace. The protocol office asks how much ceremony the visit deserves.",
    ),
    tell(
        "royal_visit",
        &[Over(G::Prestige, 25)],
        "A State Visit",
        "A foreign head of state will visit your capital. The foreign ministry hopes for agreements, and the finance ministry asks what the ceremony will cost.",
    ),
    tell(
        "hackers",
        &[Over(G::Wealth, 6_000), Ruled(CLOSED)],
        "Cabinet Papers on a Foreign Website",
        "Papers from a closed cabinet meeting have appeared on a foreign website. The intruders used the government's own network and seem to live in your country.",
    ),
    tell(
        "hackers",
        &[Over(G::Wealth, 6_000)],
        "Intruders in the Government Network",
        "Somebody has read cabinet papers in the government's computer network. The intruders seem to be young and to live in your own country.",
    ),
    tell(
        "youth_wave",
        &[Ruled(PARTY | CROWN | CLERGY | JUNTA)],
        "Students Occupy the University",
        "Students have occupied the main hall of the university and invited young workers to join them. Nobody applied for a permit, and the police wait for instructions.",
    ),
    tell(
        "youth_wave",
        &[No(&Ruled(PERSON))],
        "Young Protesters Fill the Main Square",
        "Students and young workers have put up tents in the main square. They have no single leader, and they want to be heard.",
    ),
    tell(
        "surplus",
        &[Under(G::Debt, 90), Makes(Good::Oil, 4)],
        "Extra Revenue from Oil",
        "The oil companies have paid more tax than the forecast allowed for. Every minister has a proposal for the money, and the finance minister warns that the price may fall again.",
    ),
    tell(
        "surplus",
        &[Under(G::Debt, 90), Under(G::Wealth, 3_000)],
        "Customs Revenue above the Forecast",
        "New scales at the port and stricter checks have raised customs revenue above the forecast. Every ministry has unpaid bills, and the finance minister would like to save the sum.",
    ),
    tell(
        "surplus",
        &[Under(G::Debt, 90)],
        "More Revenue than Expected",
        "Tax revenue is higher than the forecast. Every minister has a proposal for the money, and the finance minister would like to save it.",
    ),
    tell(
        "whales",
        &[Over(G::Wealth, 5_000), Over(G::Navy, 20)],
        "Whales in the Exercise Area",
        "Forty whales have swum into the area of a naval exercise. Scientists ask for a pause, because sonar can harm the animals.",
    ),
    tell(
        "rival_poaches",
        &[Over(G::Prestige, 40)],
        "A Rival Courts Your Partners",
        "The envoys of a rival power have visited several of your partners with offers of loans and projects. Two governments have asked what you can offer.",
    ),
    tell(
        "space",
        &[Over(G::Wealth, 12_000)],
        "A Place on a Space Flight",
        "Another country offers you a place on its next crewed space flight. The price is high, and a trained candidate is ready.",
    ),
    tell(
        "space",
        &[Over(G::People, 100), Over(G::Science, 8)],
        "A Place on a Space Flight",
        "Another country offers you a place on its next crewed space flight. The price is high for a country with many poor citizens, but schools would follow the journey.",
    ),
];
impl Sim {
    fn telling(&self, content: &Content, id: &CountryId, event: &str) -> Option<&'static Telling> {
        (TELLINGS.iter())
            .find(|t| t.event == event && t.facts.iter().all(|f| self.story_fact(content, id, *f)))
    }
    /// Whether an occasional event fits the country as it is today.
    pub(super) fn occasion_fits(&self, content: &Content, id: &CountryId, event: &str) -> bool {
        self.telling(content, id, event).is_some() || TELLINGS.iter().all(|t| t.event != event)
    }
    /// How closely the words an event has here belong to this kind of country: one for
    /// words that fit anybody, more for every fact they rest on.
    pub(super) fn occasion_closeness(&self, content: &Content, id: &CountryId, event: &str) -> i32 {
        let facts = self
            .telling(content, id, event)
            .map_or(0, |t| t.facts.len());
        1 + 2 * facts.min(2) as i32
    }
    /// Title and text of an event of the pack for one country. Awaited events, and
    /// occasions whose cause has passed since the card came, keep a telling as well.
    pub(in crate::strategy) fn occasion_words(
        &self,
        content: &Content,
        id: &CountryId,
        event: &StrategyEvent,
    ) -> (String, String) {
        (self.telling(content, id, &event.id))
            .or_else(|| TELLINGS.iter().rfind(|t| t.event == event.id))
            .map_or_else(
                || (event.title.clone(), event.text.clone()),
                |t| (t.title.into(), t.text.into()),
            )
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_occasion_has_words_and_suits_some_country_but_not_every_one() {
        let content = Content::grand_strategy_bundled().unwrap();
        let rules = content.strategy.as_ref().unwrap();
        let world = Sim::new(&content, CountryId("GBR".into()), 1).unwrap();
        let recurring = (rules.events.iter()).filter(|e| e.trigger.every.is_some());
        for e in recurring {
            assert!(TELLINGS.iter().any(|t| t.event == e.id), "{}", e.id);
            let homes = (rules.nations.iter())
                .filter(|n| world.occasion_fits(&content, &n.country, &e.id))
                .count();
            assert!(homes >= 5, "{}: {homes}", e.id);
        }
        for t in TELLINGS {
            assert!(rules.event(t.event).is_some(), "{}", t.event);
            assert!((60..=260).contains(&t.text.len()), "{}", t.text);
        }
        let fits = |code: &str, e| world.occasion_fits(&content, &CountryId(code.into()), e);
        assert!(fits("GBR", "laureate") && !fits("MMR", "laureate"));
        assert!(fits("GBR", "concert") && !fits("PRK", "concert"));
        let words = |code: &str, e: &str| {
            let e = rules.event(e).unwrap();
            world.occasion_words(&content, &CountryId(code.into()), e).0
        };
        for e in ["scandal", "general_speaks", "bridge", "blackout"] {
            assert_ne!(words("GBR", e), words("MMR", e), "{e}");
        }
    }
}
