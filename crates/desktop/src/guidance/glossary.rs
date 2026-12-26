//! The words of the game in plain language, linked to each other.
use super::*;
use screens::kit::*;

pub struct Term {
    pub name: &'static str,
    pub text: &'static str,
    /// Names of related terms.
    pub see: &'static [&'static str],
    pub tab: Tab,
}
const fn term(
    name: &'static str,
    text: &'static str,
    see: &'static [&'static str],
    tab: Tab,
) -> Term {
    Term {
        name,
        text,
        see,
        tab,
    }
}
#[rustfmt::skip]
pub const TERMS: &[Term] = &[
    term("Alliance", "A promise to fight on each other's side. It costs a little influence every day, and refusing the call damages your name.", &["Pact", "Infamy"], Tab::Diplomacy),
    term("Ambition", "The direction you chose for your country. It is a long-term aim that takes a decade or more, not a race, and the campaign goes on after it.", &["National focus", "World ranking"], Tab::Standing),
    term("Approval", "Share of the people content with your government. Food, energy, services, wages, tax and jobs decide it. It moves about a quarter of the way at each monthly poll.", &["Unrest", "Legitimacy"], Tab::Society),
    term("Arrears", "Bills the state could not pay. They cost 20 points of approval until they are settled.", &["Free cash", "Debt"], Tab::Treasury),
    term("Anger", "Lasting ill feeling in one province, 0 to 100. It moves about a point a month. From 36 people are heard, from 46 they march, from 52 some may take up arms.", &["Uprising", "Province"], Tab::Provinces),
    term("Bill", "A law on its way through the stages. Each review moves it on, holds it up or stalls it. After three stalls it dies.", &["Law", "Clout"], Tab::Factions),
    term("Civil war", "A country with two governments, each holding land. It ends when one side wins or both sign. Other powers may help either side.", &["Uprising", "Anger"], Tab::Provinces),
    term("Clout", "How much a group's voice counts at home. A government whose groups hold more than half of all clout passes laws with less trouble.", &["Interest group", "Law"], Tab::Factions),
    term("Concession", "A foreign state builds a road, port or power line and keeps a share of the takings for twenty years.", &["Infrastructure", "Province"], Tab::Provinces),
    term("Construction sector", "Builders with steel, cement and machines. What they do in a week is shared by the sites of the state and of investors, so more of them mean more building at once.", &["Building level"], Tab::Industry),
    term("Crisis", "A quarrel with a deadline. Back down, settle or go to the brink. If nobody gives way it can end in war.", &["Tension", "Infamy"], Tab::Council),
    term("Debt", "What the state owes. It costs 4% interest a year, and loans have a day on which they fall due.", &["Free cash", "Arrears"], Tab::Treasury),
    term("Decree", "Rule without asking. Closed systems can use it, and elected ones only in an emergency. Quick, but it costs legitimacy.", &["Law", "Legitimacy"], Tab::Factions),
    term("Embassy", "A house in another power, led by an ambassador you choose. It makes treaties easier, earns more from trade and warns you early.", &["Envoy", "Opinion"], Tab::Diplomacy),
    term("Envoy", "A travelling diplomat. Posted to a smaller state, an envoy slowly raises your share there. Posted to a power, one warms relations.", &["Sphere of influence", "Influence"], Tab::Influence),
    term("Building level", "Room for 5,000 people to work. A level earns money where its goods are dear, its inputs arrive and people want the jobs.", &["Construction sector", "Trade agreement"], Tab::Industry),
    term("Federation", "Several states that became one, with shared powers and a common leader. It takes years of agreements, and members may leave if the treaty lets them.", &["Organisation", "Protectorate"], Tab::Diplomacy),
    term("Free cash", "Money you can spend today. What is set aside for programmes is already taken out.", &["Debt", "Arrears"], Tab::Treasury),
    term("Home rule", "A province with its own parliament and part of its own taxes. It calms anger for good and costs income for good.", &["Anger", "Uprising"], Tab::Provinces),
    term("Infamy", "How dangerous others think you are. Surprise wars and broken promises raise it, and quiet years lower it. High infamy turns the world against you.", &["Crisis", "Prestige"], Tab::Standing),
    term("Influence", "Your word abroad and at home. You spend it on focuses, laws, envoys, treaties and pressure. A store above 100 slowly fades.", &["Envoy", "National focus", "Prestige"], Tab::Influence),
    term("Infrastructure", "Roads, railways, ports and power lines, 0 to 100 in each province. Factories work better where it is good, and other states may offer to pay for it.", &["Province", "Concession"], Tab::Provinces),
    term("Interest group", "Business, labour, farmers, the civil service and others. Groups in government back your laws. Groups outside can protest.", &["Clout", "Law", "Unrest"], Tab::Factions),
    term("Law", "A lasting rule for the country. A law needs a group in government to propose it. Every group likes or dislikes it, and it changes money, approval and power at home.", &["Bill", "Decree", "Clout"], Tab::Factions),
    term("Legitimacy", "How far people accept your right to govern. It speeds up laws, calms the streets and earns influence. Below 40 your backers start to leave.", &["Loyalty", "Unrest", "Approval"], Tab::Factions),
    term("Loyalty", "In closed systems: how far your inner circle can be trusted. Below 35, unhappy officers begin to plot.", &["Succession", "Legitimacy"], Tab::Factions),
    term("Mobilisation", "How far the forces are called up. A higher level makes them ready and costs money every day.", &["Readiness"], Tab::Military),
    term("National focus", "One step of your national plan. One runs at a time, takes weeks to months, costs influence and money, and opens the next steps. Some choices close others for good.", &["Influence", "Ambition"], Tab::Agendas),
    term("Needs met", "How much of the energy and food your people need reaches them. The bar shows the scarcer of the two.", &["Approval", "Programme"], Tab::Society),
    term("Objective", "The province a general has been told to reach. The army takes what lies on the way first. Mountains, bad roads, great cities and long distances slow it down.", &["Occupied province", "Province"], Tab::Military),
    term("Occupied province", "Land the enemy holds while the war lasts. Its industry stands idle, its garrison ties down soldiers and resistance grows. At the peace it goes home, unless the treaty hands it over.", &["Objective", "Province", "Infamy"], Tab::Military),
    term("Opinion", "What another government thinks of you, from −100 to +100. Above all it decides whether they say yes.", &["Embassy", "Treaty"], Tab::Diplomacy),
    term("Organisation", "States that signed a charter together, such as the European Union or NATO. Its articles say what members gain and owe, and members vote on every change.", &["Alliance", "World council"], Tab::Council),
    term("Pact", "A standing promise between two powers: an alliance, a trade agreement or a promise not to attack.", &["Treaty", "Alliance"], Tab::Diplomacy),
    term("Pennant", "A flag under the top bar that marks something to look at. Red and orange ones are urgent.", &["Crisis"], Tab::Overview),
    term("Prestige", "Your standing in the world, 0 to 100. It earns influence and counts in the ranking.", &["Influence", "World ranking"], Tab::Standing),
    term("Programme", "Public works or a change of tax, services or welfare. You see the price, who must agree and how long it takes before you decide.", &["Needs met", "Free cash"], Tab::Policies),
    term("Protectorate", "A smaller state that keeps its own government but leaves its defence and foreign affairs to a stronger one.", &["Sphere of influence", "Federation"], Tab::Influence),
    term("Province", "Part of a country with its own industry, roads and mood. Zoom in on the map to see provinces, and pick one to build there.", &["Infrastructure", "Building level"], Tab::Provinces),
    term("Readiness", "How much of your strength could fight tomorrow. It settles higher when forces are on alert.", &["Mobilisation"], Tab::Military),
    term("Research team", "Works on one technology at a time. Discoveries improve factories, forces and daily life.", &["Building level"], Tab::Research),
    term("Sanctions", "Closing your market to a state you want to change. It hurts them, and it costs you some trade.", &["Opinion", "Crisis"], Tab::Diplomacy),
    term("Sphere of influence", "A smaller state that follows your lead. You need at least 60% of the influence there and a clear lead. It brings income, prestige and a better place in the ranking.", &["Envoy", "World ranking"], Tab::Influence),
    term("Succession", "In closed systems: how settled it is who comes next. At 60 or more a change at the top passes quietly.", &["Loyalty"], Tab::Factions),
    term("Tension", "How nervous the world is. Wars and crises raise it, and frightened states arm themselves.", &["Crisis", "Mobilisation"], Tab::Council),
    term("Trade agreement", "Lower barriers between two economies. Both earn from it every year.", &["Pact", "Building level"], Tab::Diplomacy),
    term("Treaty", "A bargain you write article by article: what you give, what you want. The other cabinet's answer changes as you write.", &["Opinion", "Pact"], Tab::Diplomacy),
    term("Unrest", "Anger on the streets, 0 to 100. It grows from protests to strikes and, if ignored for months, to an attempt to bring you down.", &["Approval", "Legitimacy"], Tab::Factions),
    term("Uprising", "Discontent, protest, armed bands, rebellion, civil war: each step takes months or years, and each can be answered with talks, reform, an amnesty, police or the army.", &["Anger", "Home rule", "Civil war"], Tab::Provinces),
    term("World council", "Where states vote on common resolutions. Votes can be won with influence.", &["Organisation"], Tab::Council),
    term("World ranking", "The powers in order, by economy, forces, reach, prestige and society. It shows where you stand; no prize hangs on it.", &["Prestige", "Ambition"], Tab::Standing),
];

/// Terms whose name matches come before those that only mention the words.
pub fn find(query: &str) -> Vec<&'static Term> {
    let words: Vec<String> = query
        .split_whitespace()
        .map(crate::hydrology::search_key)
        .collect();
    if words.is_empty() {
        return vec![];
    }
    let has = |text: &str| {
        let key = crate::hydrology::search_key(text);
        words.iter().all(|w| key.contains(w.as_str()))
    };
    let mut found: Vec<&Term> = TERMS
        .iter()
        .filter(|t| has(t.name) || has(&format!("{} {}", t.name, t.text)))
        .collect();
    found.sort_by_key(|t| !has(t.name));
    found
}
/// The plain words, above the detailed reference. Choosing a word searches for it.
pub fn show(ui: &mut egui::Ui, query: &mut String) -> Option<Tab> {
    let mut chosen = None;
    let mut open = None;
    heading(ui, "Words of the game");
    if query.trim().is_empty() {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(5.0);
            for term in TERMS {
                if chip(ui, false, "", term.name)
                    .on_hover_text(term.text)
                    .clicked()
                {
                    chosen = Some(term.name);
                }
            }
        });
    } else {
        let found = find(query);
        if found.is_empty() {
            ui.line("No plain word matches. The detailed reference below may know it.");
        }
        for term in found.into_iter().take(6) {
            ui.push_id(term.name, |ui| {
                theme::card(ui, |ui| {
                    ui.lead(term.name);
                    ui.label(RichText::new(term.text).font(theme::body(14.0)).color(TEXT));
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::splat(5.0);
                        if term.tab != Tab::Overview
                            && ui
                                .button(format!("Open {}", shell::tab_title(term.tab)))
                                .clicked()
                        {
                            open = Some(term.tab);
                        }
                        for name in term.see {
                            if chip(ui, false, "arrow_right", name).clicked() {
                                chosen = Some(name);
                            }
                        }
                    });
                });
            });
        }
        if chip(ui, false, "list", "All words").clicked() {
            query.clear();
        }
    }
    if let Some(name) = chosen {
        name.clone_into(query);
    }
    heading(ui, "Detailed reference");
    open
}
