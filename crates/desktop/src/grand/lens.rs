//! Map modes supplied by the strategy systems. Each system colours its own modes.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lens {
    Regime,
    Freedom,
    Unrest,
    Industry,
    Market,
    Resources,
    Research,
    Orgs,
    Crises,
    Infamy,
    Embassies,
    Coverage,
    Alliances,
    Flashpoints,
    Alarm,
    Front,
    Supply,
    Credit,
    Currencies,
    Nuclear,
    Roads,
    Factories,
    Mood,
    Uprisings,
    Movements,
    Unions,
    Routes,
    Living,
    Peoples,
    Moves,
    Hazards,
    Outbreak,
}
/// How one country is drawn; stripes mark a contest or a second owner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shade {
    pub fill: Color32,
    pub stripe: Option<Color32>,
}
impl Shade {
    pub fn plain(fill: Color32) -> Self {
        Self { fill, stripe: None }
    }
}
/// Countries a mode has nothing to say about.
pub const QUIET: Color32 = Color32::from_rgb(78, 84, 94);

impl Lens {
    pub const ALL: &'static [Self] = &[
        Self::Regime,
        Self::Freedom,
        Self::Unrest,
        Self::Industry,
        Self::Market,
        Self::Resources,
        Self::Research,
        Self::Orgs,
        Self::Crises,
        Self::Infamy,
        Self::Embassies,
        Self::Coverage,
        Self::Alliances,
        Self::Flashpoints,
        Self::Alarm,
        Self::Front,
        Self::Supply,
        Self::Credit,
        Self::Currencies,
        Self::Nuclear,
        Self::Roads,
        Self::Factories,
        Self::Mood,
        Self::Uprisings,
        Self::Movements,
        Self::Unions,
        Self::Routes,
        Self::Living,
        Self::Peoples,
        Self::Moves,
        Self::Hazards,
        Self::Outbreak,
    ];
    pub fn title(self) -> &'static str {
        match self {
            Self::Regime => "Government type",
            Self::Freedom => "Freedom",
            Self::Unrest => "Unrest",
            Self::Industry => "Industry",
            Self::Market => "Market",
            Self::Resources => "Resources",
            Self::Research => "Technology",
            Self::Orgs => "Organisations",
            Self::Crises => "Crises",
            Self::Infamy => "Infamy",
            Self::Embassies => "Embassies",
            Self::Coverage => "Intelligence",
            Self::Alliances => "Alliances",
            Self::Flashpoints => "Flashpoints",
            Self::Alarm => "Alarm",
            Self::Front => "War fronts",
            Self::Supply => "Supply",
            Self::Credit => "Credit",
            Self::Currencies => "Currencies",
            Self::Nuclear => "Nuclear",
            Self::Roads => "Infrastructure",
            Self::Factories => "Province industry",
            Self::Mood => "Province mood",
            Self::Uprisings => "Anger and uprisings",
            Self::Movements => "Self-rule",
            Self::Unions => "Unions",
            Self::Routes => "Trade routes",
            Self::Living => "Standard of living",
            Self::Peoples => "Peoples",
            Self::Moves => "Net migration",
            Self::Hazards => "Natural hazards",
            Self::Outbreak => "Epidemics",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::Regime => "bank",
            Self::Freedom => "dove",
            Self::Unrest => "fist",
            Self::Industry => "factory",
            Self::Market => "scales",
            Self::Resources => "drop",
            Self::Research => "flask",
            Self::Orgs => "users_four",
            Self::Crises => "warning",
            Self::Infamy => "skull",
            Self::Embassies => "suitcase",
            Self::Coverage => "detective",
            Self::Alliances => "handshake",
            Self::Flashpoints => "fire",
            Self::Alarm => "bell",
            Self::Front => "sword",
            Self::Supply => "truck",
            Self::Credit => "vault",
            Self::Currencies => "coins",
            Self::Nuclear => "radioactive",
            Self::Roads => "train",
            Self::Factories => "buildings",
            Self::Mood => "smiley",
            Self::Uprisings => "flag_banner",
            Self::Movements => "git_fork",
            Self::Unions => "arrows_merge",
            Self::Routes => "anchor",
            Self::Living => "house",
            Self::Peoples => "users_three",
            Self::Moves => "suitcase",
            Self::Hazards => "waves",
            Self::Outbreak => "medic",
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            Self::Regime => {
                "Who rules and how: democracies, one-party states, monarchies and juntas."
            }
            Self::Freedom => "Free elections and rights, as each constitution gives them.",
            Self::Unrest => "Where governments are losing their grip.",
            Self::Industry => "Industrial strength by country.",
            Self::Market => "What the good you have selected costs in each country.",
            Self::Resources => "Who produces the good you have selected, and who runs short.",
            Self::Research => "How advanced each country is.",
            Self::Orgs => "Members, candidates and applicants of one organisation.",
            Self::Crises => "Disputes in progress and who backs whom.",
            Self::Alliances => {
                "Your allies, how firm each alliance is, and who is allied against you."
            }
            Self::Flashpoints => "Long-running disputes and how hot they are.",
            Self::Infamy => "How far the world distrusts each power.",
            Self::Alarm => "Which governments fear what you may take next.",
            Self::Embassies => "Where your embassies stand, and how close relations are.",
            Self::Coverage => "How well your secret service sees into each power.",
            Self::Front => "Front lines, occupation and pressure.",
            Self::Supply => "How well forces can be sustained.",
            Self::Credit => "How far lenders trust each government to pay its debts.",
            Self::Currencies => "Whose money gained and whose fell over the last year.",
            Self::Roads => "Roads, railways, ports and power, province by province.",
            Self::Factories => "Where industry stands, province by province.",
            Self::Mood => "Where people are content and where they are not, province by province.",
            Self::Uprisings => "Lasting anger, province by province, and land in rebel hands.",
            Self::Movements => "Where peoples ask for rights, autonomy or a state of their own.",
            Self::Unions => "Federations, and smaller states tied to a power by treaty.",
            Self::Routes => "Sea lanes, narrow passages and pipelines, and who depends on them.",
            Self::Living => "How well people live, province by province.",
            Self::Peoples => "The largest people of each province, whoever governs it.",
            Self::Moves => "Where people move to, and what they leave behind.",
            Self::Hazards => {
                "Where earthquakes, storms, floods, droughts, heat and volcanoes threaten most."
            }
            Self::Outbreak => {
                "Where the worst known epidemic has been found, and how many are ill."
            }
            Self::Nuclear => {
                "Nuclear powers, suspected programmes, who protects whom, strikes and fallout."
            }
        }
    }
    /// Colour for a map code, major or regional; `None` leaves it quiet.
    pub fn shade(self, content: &Content, world: &World, code: &str) -> Option<Shade> {
        match self {
            Self::Freedom => politics::freedom_shade(world, code),
            Self::Regime | Self::Unrest => politics::shade(self, content, world, code),
            Self::Industry | Self::Market | Self::Resources => {
                industry::shade(self, content, world, code)
            }
            Self::Credit => finance::shade(world, code),
            Self::Currencies => finance::currency_shade(world, code),
            Self::Research => research::shade(self, content, world, code),
            Self::Embassies => embassies::shade(world, code),
            Self::Coverage => intelligence::shade(world, code),
            Self::Orgs | Self::Crises | Self::Infamy | Self::Alliances | Self::Flashpoints => {
                council::shade(self, content, world, code)
            }
            Self::Alarm => casus::shade(world, code),
            Self::Front | Self::Supply => theatre::shade(self, content, world, code),
            Self::Nuclear => nuclear::shade(world, code),
            Self::Roads | Self::Factories | Self::Mood => provinces::shade(self, world, code),
            Self::Uprisings => rebellion::shade(world, code),
            Self::Movements => movements::shade(world, code),
            Self::Unions => unions::shade(content, world, code),
            Self::Routes => energy::shade(world, code),
            Self::Living | Self::Peoples | Self::Moves => population::shade(self, world, code),
            Self::Hazards | Self::Outbreak => shocks::shade(self, world, code),
        }
    }
    /// Colour key, most useful first.
    pub fn legend(self, content: &Content, world: &World) -> Vec<(Color32, String)> {
        match self {
            Self::Freedom => politics::freedom_legend(),
            Self::Regime | Self::Unrest => politics::legend(self, content, world),
            Self::Industry | Self::Market | Self::Resources => {
                industry::legend(self, content, world)
            }
            Self::Credit => finance::legend(),
            Self::Currencies => finance::currency_legend(),
            Self::Research => research::legend(self, content, world),
            Self::Embassies => embassies::legend(),
            Self::Coverage => intelligence::legend(),
            Self::Orgs | Self::Crises | Self::Infamy | Self::Alliances | Self::Flashpoints => {
                council::legend(self, content, world)
            }
            Self::Alarm => casus::legend(),
            Self::Front | Self::Supply => theatre::legend(self, content, world),
            Self::Nuclear => nuclear::legend(world),
            Self::Roads | Self::Factories | Self::Mood => provinces::legend(self),
            Self::Uprisings => rebellion::legend(),
            Self::Movements => movements::legend(),
            Self::Unions => unions::legend(content, world),
            Self::Routes => energy::legend(),
            Self::Living | Self::Peoples | Self::Moves => population::legend(self, world),
            Self::Hazards | Self::Outbreak => shocks::legend(self),
        }
    }
    /// One short line for the map tooltip.
    pub fn hint(self, content: &Content, world: &World, code: &str) -> Option<String> {
        match self {
            Self::Freedom => politics::freedom_hint(world, code),
            Self::Regime | Self::Unrest => politics::hint(self, content, world, code),
            Self::Industry | Self::Market | Self::Resources => {
                industry::hint(self, content, world, code)
            }
            Self::Credit => finance::hint(content, world, code),
            Self::Currencies => finance::currency_hint(world, code),
            Self::Research => research::hint(self, content, world, code),
            Self::Embassies => embassies::hint(content, world, code),
            Self::Coverage => intelligence::hint(world, code),
            Self::Orgs | Self::Crises | Self::Infamy | Self::Alliances | Self::Flashpoints => {
                council::hint(self, content, world, code)
            }
            Self::Alarm => casus::hint(world, code),
            Self::Front | Self::Supply => theatre::hint(self, content, world, code),
            Self::Nuclear => nuclear::hint(content, world, code),
            Self::Roads | Self::Factories | Self::Mood => provinces::hint(self, world, code),
            Self::Uprisings => rebellion::hint(content, world, code),
            Self::Movements => movements::hint(world, code),
            Self::Unions => unions::hint(content, world, code),
            Self::Routes => energy::hint(content, world, code),
            Self::Living | Self::Peoples | Self::Moves => population::hint(self, world, code),
            Self::Hazards | Self::Outbreak => shocks::hint(self, world, code),
        }
    }
}
