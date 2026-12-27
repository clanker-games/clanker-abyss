//! The requests: small jobs orbit asks for beside the contracts, which come
//! again for ever, so that there is always something to earn by.
//!
//! They begin once the first tier is met. Up to one of each [`Sort`] stands
//! open at a time: goods to send up, hunters to kill and, once the last tier
//! is open, a big one. A request pays more than its goods would sell for, and
//! none can be met with bought goods at a gain, which a test holds. No
//! contract waits on one. When one is met another of its sort comes after a
//! while, and one the crew does not like can be let go for a longer wait.
//!
//! Which comes next is worked from a count of those there have been, so it is
//! the same for every player of a match, and nothing else of the game's luck
//! is touched by it.

use serde::{Deserialize, Serialize};

use super::contracts::Contracts;
use super::craft::recipe_of;
use super::goods::{Class, Good};
use super::{Supply, SupplyEvent, SupplyTuning};
use crate::heights::mixed;
use crate::life::Kind;

/// The numbers of the requests, `[supply.request]`: all in steps.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequestTuning {
    /// From a sort of request being opened by a tier to the first of it.
    pub first: u32,
    /// From one met to the next, and from one let go.
    pub wait: u32,
    pub wait_let_go: u32,
}

/// Today's numbers, for a shared world made before there were requests.
pub(super) fn since_v0_5() -> RequestTuning {
    crate::Tuning::default().supply.request
}

/// The sorts of request, of each of which one is open at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    Goods,
    Hunt,
    Big,
}

impl Sort {
    pub const ALL: [Sort; 3] = [Sort::Goods, Sort::Hunt, Sort::Big];

    /// The tier that must be open for it.
    pub const fn from(self) -> u32 {
        match self {
            Sort::Goods | Sort::Hunt => FROM,
            Sort::Big => 5,
        }
    }
}

/// The tier that must be open for orbit to ask for anything.
pub const FROM: u32 = 2;

/// The least tier of what is asked for once every contract is met: what is
/// worth so little by then is asked for no more.
const LEAST_AT_LAST: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RequestId {
    HotFurnace,
    NewPortholes,
    SofterBunks,
    LabJars,
    RedStones,
    ChewedCable,
    BlueLedger,
    GreenTable,
    NightLights,
    SmallHole,
    TwoWeddings,
    FarmStock,
    FlatBattery,
    DockStruts,
    ChapelLight,
    ProbeHearts,
    SaturnRun,
    FewerTeeth,
    CrabCount,
    BluntLances,
    LostDrones,
    CrabSeason,
    PutOutFires,
    ClearSkies,
    FeedingTime,
    OpenLane,
    OldOne,
    NewArm,
    WholeShip,
    TheMuseum,
    QuietDark,
    FewerFins,
    TallTale,
}

/// What a request wants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wants {
    /// Goods, all of them sent up at once.
    Goods(&'static [(Good, u32)]),
    /// Hunters of a kind, killed by anyone and anything of the crew's.
    Kills(Kind, u32),
}

/// A request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Request {
    pub id: RequestId,
    /// The tier that must be open for it.
    pub tier: u32,
    pub sort: Sort,
    pub title: &'static str,
    /// Why, in a line.
    pub note: &'static str,
    pub wants: Wants,
    pub pays: u32,
    /// Goods that come into the stores with the credits.
    pub gives: &'static [(Good, u32)],
}

const fn goods(
    id: RequestId,
    tier: u32,
    title: &'static str,
    note: &'static str,
    wants: &'static [(Good, u32)],
    pays: u32,
) -> Request {
    Request { id, tier, sort: Sort::Goods, title, note, wants: Wants::Goods(wants), pays, gives: &[] }
}

const fn hunt(
    id: RequestId,
    tier: u32,
    title: &'static str,
    note: &'static str,
    (kind, count): (Kind, u32),
    pays: u32,
) -> Request {
    Request { id, tier, sort: Sort::Hunt, title, note, wants: Wants::Kills(kind, count), pays, gives: &[] }
}

const fn big(
    id: RequestId,
    title: &'static str,
    note: &'static str,
    wants: Wants,
    pays: u32,
    gives: &'static [(Good, u32)],
) -> Request {
    Request { id, tier: 5, sort: Sort::Big, title, note, wants, pays, gives }
}

use RequestId as Id;

/// Every request, in the order of [`RequestId`], which a test holds. A title
/// is at most 13 glyphs, for the panel over the scene.
pub const REQUESTS: &[Request] = &[
    goods(Id::HotFurnace, 2, "Hot furnace", "It eats copper, and it is hungry again.", &[(Good::Copper, 12)], 130),
    goods(
        Id::NewPortholes,
        2,
        "New portholes",
        "Somebody leaned on the old ones.",
        &[(Good::Glass, 6), (Good::Silica, 6)],
        130,
    ),
    goods(
        Id::SofterBunks,
        2,
        "Softer bunks",
        "Eight months on bare steel. Have pity.",
        &[(Good::Weave, 6), (Good::Kelp, 6)],
        130,
    ),
    goods(Id::LabJars, 2, "Lab jars", "The lab wants jelly. Nobody asks why.", &[(Good::Biogel, 6)], 150),
    goods(Id::RedStones, 2, "Red stones", "The lens grinder is out, and out of sorts.", &[(Good::Garnet, 8)], 135),
    goods(
        Id::ChewedCable,
        2,
        "Chewed cable",
        "There are mice up here. Do not ask how.",
        &[(Good::Wire, 5), (Good::Copper, 4)],
        165,
    ),
    goods(Id::BlueLedger, 3, "Blue ledger", "The books say cobalt. The shelf does not.", &[(Good::Cobalt, 8)], 430),
    goods(Id::GreenTable, 3, "Green table", "The captain wants one all of jade.", &[(Good::Jade, 8)], 320),
    goods(Id::NightLights, 3, "Night lights", "Deck nine has been dark since spring.", &[(Good::Cell, 5)], 310),
    goods(
        Id::SmallHole,
        3,
        "A small hole",
        "They say it is small. They say it twice.",
        &[(Good::Alloy, 4), (Good::Glass, 4)],
        600,
    ),
    goods(
        Id::TwoWeddings,
        3,
        "Two weddings",
        "Four rings to make, and not one stone.",
        &[(Good::Garnet, 8), (Good::Jade, 4)],
        300,
    ),
    goods(Id::FarmStock, 4, "Farm stock", "The growers swear by it. Hold your nose.", &[(Good::Sulfur, 12)], 520),
    goods(
        Id::FlatBattery,
        4,
        "Flat battery",
        "Someone left the station's lights on.",
        &[(Good::Sulfur, 8), (Good::Cell, 6)],
        720,
    ),
    goods(
        Id::DockStruts,
        4,
        "Dock struts",
        "The dock creaks when ships come in.",
        &[(Good::Alloy, 8), (Good::Jade, 6)],
        1300,
    ),
    goods(Id::ChapelLight, 5, "Chapel light", "They asked for a window. This will do.", &[(Good::Lumen, 6)], 760),
    goods(Id::ProbeHearts, 5, "Probe hearts", "Three probes, and nothing beats in them.", &[(Good::Core, 3)], 1100),
    goods(
        Id::SaturnRun,
        5,
        "Saturn run",
        "A long way to go without a spare.",
        &[(Good::Alloy, 12), (Good::Cell, 8)],
        2100,
    ),
    hunt(Id::FewerTeeth, 2, "Fewer teeth", "Snappers are at the mooring lines again.", (Kind::Snapper, 5), 130),
    hunt(Id::CrabCount, 2, "Crab count", "Something keeps walking off with beacons.", (Kind::Clamper, 3), 160),
    hunt(Id::BluntLances, 3, "Blunt lances", "They have learned what a beacon is for.", (Kind::Lancer, 4), 340),
    hunt(Id::LostDrones, 3, "Lost drones", "Two went in the caves. None came out.", (Kind::Coiler, 3), 320),
    hunt(Id::CrabSeason, 3, "Crab season", "The cook has a pot, and plans.", (Kind::Clamper, 6), 330),
    hunt(Id::PutOutFires, 4, "Put out fires", "A cinder spat on something expensive.", (Kind::Cinder, 4), 520),
    hunt(Id::ClearSkies, 4, "Clear skies", "It rains embers down there. Make it stop.", (Kind::Emberwing, 4), 560),
    hunt(Id::FeedingTime, 5, "Feeding time", "The maws are fed. We were fond of the sub.", (Kind::Maw, 3), 950),
    hunt(Id::OpenLane, 5, "Open lane", "Freight goes that way. So do lancers.", (Kind::Lancer, 8), 850),
    big(
        Id::OldOne,
        "The old one",
        "It sank the first survey. Orbit remembers.",
        Wants::Kills(Kind::Warden, 1),
        3000,
        &[(Good::Core, 2)],
    ),
    big(
        Id::NewArm,
        "A new arm",
        "The station grows. No questions, please.",
        Wants::Goods(&[(Good::Core, 4), (Good::Alloy, 10), (Good::Sulfur, 12)]),
        3300,
        &[(Good::Torpedo, 6)],
    ),
    big(
        Id::WholeShip,
        "Whole ship",
        "Some assembly required.",
        Wants::Goods(&[(Good::Alloy, 16), (Good::Cell, 12), (Good::Glass, 12)]),
        3000,
        &[(Good::Torpedo, 6)],
    ),
    big(
        Id::TheMuseum,
        "The museum",
        "All of the sea, in one crate, labeled.",
        Wants::Goods(&[(Good::Lumen, 14), (Good::Jade, 10), (Good::Biogel, 12)]),
        2500,
        &[(Good::Medgel, 6)],
    ),
    big(
        Id::QuietDark,
        "Quiet dark",
        "Six maws fewer, and we all sleep better.",
        Wants::Kills(Kind::Maw, 6),
        2200,
        &[(Good::Core, 1)],
    ),
    hunt(Id::FewerFins, 3, "Fewer fins", "The new hands count fins, not beacons.", (Kind::Shark, 3), 360),
    big(
        Id::TallTale,
        "A tall tale",
        "Nobody here believes in it. Prove it.",
        Wants::Kills(Kind::Squid, 1),
        3200,
        &[(Good::Core, 2)],
    ),
];

impl RequestId {
    pub fn all() -> impl Iterator<Item = RequestId> {
        REQUESTS.iter().map(|request| request.id)
    }

    pub fn request(self) -> &'static Request {
        &REQUESTS[self as usize]
    }
}

impl Request {
    /// The goods it wants; none for a hunt.
    pub fn goods(&self) -> &'static [(Good, u32)] {
        match self.wants {
            Wants::Goods(goods) => goods,
            Wants::Kills(..) => &[],
        }
    }

    /// The hunter it wants, and how many.
    pub fn prey(&self) -> Option<(Kind, u32)> {
        match self.wants {
            Wants::Kills(kind, count) => Some((kind, count)),
            Wants::Goods(_) => None,
        }
    }
}

/// A hunter on a page and on the panel over the scene.
pub const fn prey_title(kind: Kind) -> &'static str {
    match kind {
        Kind::Snapper => "Snappers",
        Kind::Clamper => "Clampers",
        Kind::Lancer => "Lancers",
        Kind::Coiler => "Coilers",
        Kind::Cinder => "Cinders",
        Kind::Emberwing => "Emberwings",
        Kind::Maw => "Maws",
        Kind::Shark => "Sharks",
        Kind::GreatShark => "Great sharks",
        Kind::Squid => "Giant squid",
        Kind::Warden => "The warden",
        // What harms nobody is never asked for.
        _ => "Creatures",
    }
}

/// Where a hunter is found, in the words of a line: "strike 3 maws in the
/// trench".
pub const fn haunt(kind: Kind) -> &'static str {
    match kind {
        Kind::Snapper => "in the kelp and the flats",
        Kind::Clamper => "by wrecks and in the flats",
        Kind::Lancer => "by the wall and in the hollows",
        Kind::Coiler => "in the caves and the blue hole",
        Kind::Cinder | Kind::Emberwing => "by the vents",
        Kind::Maw => "in the trench",
        Kind::Shark => "by the wall and the wrecks",
        Kind::GreatShark => "alone, high on the wall",
        Kind::Squid => "in the open dark under the wall",
        Kind::Warden => "at the trench's far end",
        _ => "in the sea",
    }
}

/// The ranks, each with how many requests met it takes.
pub const RANKS: [(u32, &str); 5] =
    [(1, "Errand crew"), (5, "Trusted crew"), (15, "Salted crew"), (30, "Deep crew"), (60, "Orbit's own")];

/// One that stands open, and how many of its hunters are dead.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Open {
    pub id: RequestId,
    #[serde(default)]
    pub slain: u32,
}

/// How the crew stands with the requests.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Requests {
    /// Those open, in the order of their sorts.
    pub open: Vec<Open>,
    /// How many were ever met.
    pub met: u32,
    /// The steps until another of each sort comes, where none is open.
    pub waits: [u32; 3],
    /// The last of each sort, which does not come twice in a row.
    pub last: [Option<RequestId>; 3],
    /// How many there have been, and what they are drawn by.
    pub drawn: u32,
    pub seed: u32,
    /// The leviathans that are dead till another comes: orbit asks for none of them.
    pub gone: Vec<Kind>,
}

impl Requests {
    pub fn get(&self, id: RequestId) -> Option<&Open> {
        self.open.iter().find(|open| open.id == id)
    }

    pub fn is_open(&self, id: RequestId) -> bool {
        self.get(id).is_some()
    }

    /// The one open of a sort.
    pub fn of(&self, sort: Sort) -> Option<&Open> {
        self.open.iter().find(|open| open.id.request().sort == sort)
    }

    /// The crew's rank, None before the first request is met.
    pub fn rank(&self) -> Option<&'static str> {
        RANKS.iter().rev().find(|(from, _)| self.met >= *from).map(|(_, title)| *title)
    }

    /// The rank after it, and how many it takes in all.
    pub fn next_rank(&self) -> Option<(u32, &'static str)> {
        RANKS.into_iter().find(|(from, _)| self.met < *from)
    }

    /// Somebody or something of the crew's killed a creature: it counts for
    /// what is open, and `Supply::step` sees to what that meets.
    pub fn slain(&mut self, kind: Kind) {
        for open in &mut self.open {
            if let Some((prey, count)) = open.id.request().prey()
                && prey == kind
            {
                open.slain = (open.slain + 1).min(count);
            }
        }
    }

    /// A tier opened: what it brings comes after a moment, one by one.
    pub(super) fn opened(&mut self, tier: u32, tuning: &RequestTuning) {
        let new = Sort::ALL.into_iter().filter(|sort| sort.from() == tier);
        for (place, sort) in new.enumerate() {
            self.waits[sort as usize] = tuning.first * (1 + 3 * place as u32);
        }
    }

    /// One is over: no longer open, and the next of its sort comes in `wait`.
    fn close(&mut self, id: RequestId, wait: u32) {
        self.open.retain(|open| open.id != id);
        self.waits[id.request().sort as usize] = wait;
    }

    /// Another of a sort, for a crew that stands so with its contracts.
    fn draw(&mut self, sort: Sort, contracts: &Contracts) -> Option<RequestId> {
        let tier = contracts.tier();
        let least = if contracts.all_met() { LEAST_AT_LAST } else { tier.saturating_sub(1) };
        let hunted = |kind: Kind| self.open.iter().any(|open| open.id.request().prey().is_some_and(|(prey, _)| prey == kind));
        let mut fits: Vec<RequestId> = (REQUESTS.iter())
            .filter(|request| request.sort == sort && (least..=tier).contains(&request.tier))
            .filter(|request| request.goods().iter().all(|&(good, _)| can_be_had(good, contracts)))
            .filter(|request| request.prey().is_none_or(|(kind, _)| !hunted(kind) && !self.gone.contains(&kind)))
            .map(|request| request.id)
            .collect();
        if fits.len() > 1 {
            fits.retain(|id| self.last[sort as usize] != Some(*id));
        }
        let draw = mixed(self.seed as i32, self.drawn as i32, 611 + sort as u32);
        let id = *fits.get(draw as usize % fits.len().max(1))?;
        self.drawn = self.drawn.wrapping_add(1);
        self.last[sort as usize] = Some(id);
        self.open.push(Open { id, slain: 0 });
        self.open.sort_by_key(|open| open.id.request().sort as usize);
        Some(id)
    }

    /// What must never be true of them.
    pub(super) fn check(&self) -> Result<(), String> {
        for (place, open) in self.open.iter().enumerate() {
            let request = open.id.request();
            if self.open[..place].iter().any(|other| other.id.request().sort as usize >= request.sort as usize) {
                return Err(format!("{:?} is open beside another of its sort, or out of order", open.id));
            }
            if open.slain > request.prey().map_or(0, |(_, count)| count) {
                return Err(format!("{:?} counts {} dead", open.id, open.slain));
            }
        }
        Ok(())
    }
}

/// Whether a good can be gathered or made now, with every part it is made of.
fn can_be_had(good: Good, contracts: &Contracts) -> bool {
    good.class() == Class::Raw
        || contracts.opened(good)
            && recipe_of(good).is_some_and(|recipe| recipe.from.iter().all(|&(part, _)| can_be_had(part, contracts)))
}

impl Supply {
    /// Whether what a request wants lies in the stores, or is dead.
    pub fn is_ready(&self, id: RequestId) -> bool {
        match id.request().wants {
            Wants::Goods(goods) => goods.iter().all(|&(good, count)| self.stores.count(good) >= count),
            Wants::Kills(_, count) => self.requests.get(id).is_some_and(|open| open.slain >= count),
        }
    }

    /// How much of an open request is done, from 0 to 1.
    fn done_of(&self, open: &Open) -> f32 {
        match open.id.request().wants {
            Wants::Goods(goods) => self.share_of(goods, goods),
            Wants::Kills(_, count) => open.slain as f32 / count.max(1) as f32,
        }
    }

    /// The request the crew is on: the first that is open, till another is
    /// much nearer to being met.
    pub fn request_in_hand(&self) -> Option<RequestId> {
        let mut best: Option<(RequestId, f32)> = None;
        for open in &self.requests.open {
            let done = self.done_of(open);
            if best.is_none_or(|(_, most)| done > most + super::gauges::NEARER) {
                best = Some((open.id, done));
            }
        }
        best.map(|(id, _)| id)
    }

    /// One is met: it pays, gives what comes with it, and may raise the
    /// crew's rank.
    pub(super) fn meet_request(&mut self, id: RequestId, tuning: &SupplyTuning, events: &mut Vec<SupplyEvent>) {
        let request = id.request();
        self.requests.close(id, tuning.request.wait);
        self.earn(request.pays);
        for &(good, count) in request.gives {
            self.stores.add(good, count);
        }
        let rank = self.requests.rank();
        self.requests.met = self.requests.met.saturating_add(1);
        events.push(SupplyEvent::RequestMet {
            request: id,
            credits: request.pays,
            rank: self.requests.rank().filter(|now| rank != Some(*now)),
        });
    }

    /// Let one go: another of its sort comes after a long while.
    pub(super) fn let_go(&mut self, id: RequestId, tuning: &SupplyTuning) {
        self.requests.close(id, tuning.request.wait_let_go);
    }

    /// One step of the requests: the hunts that are done are paid for, and
    /// where none of a sort is open another comes when its wait is over.
    pub(super) fn step_requests(&mut self, tick: u32, tuning: &SupplyTuning, events: &mut Vec<SupplyEvent>) {
        let done = |open: &&Open| open.id.request().prey().is_some_and(|(_, count)| open.slain >= count);
        while let Some(id) = self.requests.open.iter().find(done).map(|open| open.id) {
            self.meet_request(id, tuning, events);
        }
        let tier = self.contracts.tier();
        for sort in Sort::ALL.into_iter().filter(|sort| tier >= sort.from()) {
            let wait = &mut self.requests.waits[sort as usize];
            if *wait > 0 {
                *wait -= 1;
            } else if self.requests.of(sort).is_none() {
                if self.requests.drawn == 0 {
                    // What no two crews have the same of by now.
                    self.requests.seed = mixed(tick as i32, self.earned as i32, 610);
                }
                if let Some(request) = self.requests.draw(sort, &self.contracts) {
                    events.push(SupplyEvent::RequestCame { request });
                }
            }
        }
    }
}
