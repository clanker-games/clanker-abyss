//! Supply: what the crew gathers, makes, sends up and has dropped, and what
//! each diver carries and wears.
//!
//! [`Supply`] is the crew's: one purse, one set of stores, one list of
//! contracts, and the drops on their way. [`Kit`] is one diver's: a pack,
//! what is worn, and the screen they have open. Everything a player does with
//! either is a [`Command`], so a screen, a test and a bot act alike, and
//! several players may act in one step. The design is `docs/supply.md`.
//!
//! - [`goods`]: the list of goods. [`stock`]: goods counted.
//! - [`contracts`]: the tiers, what each contract wants and opens.
//! - [`requests`]: the small jobs beside them, which never end.
//! - [`craft`]: the recipes. [`drops`]: pods, cradles and lifters.
//! - [`gear`]: what a diver wears and what it comes to. [`hands`]: their
//!   weapons, and what floats loose.
//! - [`rig`]: what a suit bay fits to a suit, and what each does.
//! - [`needs`]: what a contract is short of, and what to do next about it.
//! - [`screens`]: the pages for all of it, and [`pages`] their drawing.
//! - [`turn`]: one diver's turn at all of it in a step. `world` is where the
//!   game's `World` calls it.
//! - [`uplink`]: trade from under the water: a base's cable, the large sub's float.
//! - [`show`]: the drops in the scene. [`gauges`]: a diver's own numbers.

pub mod contracts;
pub mod craft;
pub mod drops;
pub mod gauges;
pub mod gear;
pub mod goods;
pub mod hands;
pub mod needs;
pub mod pages;
pub mod requests;
pub mod rig;
pub mod screens;
pub mod show;
pub mod stock;
pub mod turn;
pub mod uplink;
mod world;

use std::collections::BTreeSet;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use contracts::{ContractId, Contracts};
use drops::{Drop, DropTuning, Lift, Phase};
use gauges::Note;
use gear::{GearTuning, Slot, Stats, Worn};
use goods::{Class, Good};
use hands::{Hands, HandsTuning};
use requests::{RequestId, RequestTuning, Requests};
use rig::{Rig, RigTuning};
use screens::Screen;
use stock::Stock;
use uplink::{Cable, Float, FloatTuning, Riser, Sends};

use crate::craft::fit::Fitting;
use crate::Place3;
use crate::thrown::Throw;

/// What part of its price a piece of gear costs that orbit has sold the crew before:
/// one in so many. No less than orbit pays for any, or a crew could trade in it.
pub const COPIES: u32 = 4;

/// The numbers of supply, `[supply]` of `tuning.toml`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SupplyTuning {
    /// The credits the crew begins with.
    pub credits: u32,
    /// The most makings one diver may have waiting.
    pub queue: usize,
    /// The canvas pixels a page's pointer moves for one count of the mouse.
    pub cursor: f32,
    pub drop: DropTuning,
    /// From v0.5 on.
    #[serde(default = "requests::since_v0_5")]
    pub request: RequestTuning,
    /// From v0.10 on.
    #[serde(default = "uplink::since_v0_10")]
    pub float: FloatTuning,
    pub gear: GearTuning,
    pub hands: HandsTuning,
    /// From v0.9 on.
    #[serde(default = "rig::since_v0_9")]
    pub rig: RigTuning,
}

/// A fact about supply.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SupplyEvent {
    /// Goods were ordered, to come in this many drops.
    Ordered { by: u32, cost: u32, drops: u32 },
    /// A drop is seen, high up; it hit the water.
    DropSeen { drop: u32 },
    DropLanded { drop: u32, x: f32, y: f32 },
    /// A diver took goods from a pod, or the boat hauled it in, and it is
    /// empty.
    PodOpened { drop: u32, by: u32, pieces: u32 },
    PodHauled { drop: u32, pieces: u32 },
    /// A pod came down a base's cable, and what was in it is in the stores.
    PodCabled { drop: u32, pieces: u32, at: Place3 },
    /// A vessel came down here, facing this way, and floats free.
    Arrived { good: Good, x: f32, y: f32, heading: f32 },
    /// A diver took up goods that floated loose.
    Took { by: u32, good: Good, count: u32 },
    Sold { by: u32, credits: u32 },
    /// Goods were sent up for a contract.
    Sent { by: u32, contract: ContractId, pieces: u32 },
    /// A lifter leaves the deck with all that a diver sold and sent up while
    /// their page was open.
    LiftedOff { x: f32, y: f32 },
    /// The large sub let a float go with the goods, and how many hunters its hum
    /// calls.
    FloatAway { hull: u32, came: u32, at: Place3 },
    ContractMet { contract: ContractId, credits: u32 },
    TierOpened { tier: u32 },
    /// Orbit asks for something; it was met, and the crew's new rank if it
    /// has one by it; a diver let it go.
    RequestCame { request: RequestId },
    RequestMet { request: RequestId, credits: u32, rank: Option<&'static str> },
    LetGo { by: u32, request: RequestId },
    /// A making is done.
    Made { by: u32, good: Good, count: u32 },
    Wore { by: u32, good: Good },
    /// A diver used a field good up: the diver's module does what it does.
    Used { by: u32, good: Good },
    /// A diver struck with what is in hand, None for the knife, and what it
    /// did to a creature.
    Stroke { by: u32, weapon: Option<Good> },
    Struck { by: u32, creature: u32, hp: i32 },
    Slain { by: u32, creature: u32, kind: crate::life::Kind },
    /// A diver's pack was emptied in the stores.
    Stowed { by: u32, pieces: u32 },
    /// An attachment went on a diver's suit at a suit bay, or came off it.
    Fitted { by: u32, good: Good },
    Unfitted { by: u32, good: Good },
    /// What is fitted to a diver's suit did its part: the booster, the shoulder
    /// gun at a creature, the jolt coil at one that bit, the echo mask.
    Boosted { by: u32 },
    Shot { by: u32, creature: u32 },
    Jolted { by: u32, creature: u32 },
    Echoed { by: u32 },
}

impl SupplyEvent {
    /// The member whose own doing it is, whom alone its sound and its words
    /// concern; None for what the whole crew sees and hears.
    pub fn by(&self) -> Option<u32> {
        match self {
            SupplyEvent::Ordered { by, .. }
            | SupplyEvent::PodOpened { by, .. }
            | SupplyEvent::Took { by, .. }
            | SupplyEvent::Sold { by, .. }
            | SupplyEvent::Sent { by, .. }
            | SupplyEvent::Made { by, .. }
            | SupplyEvent::Wore { by, .. }
            | SupplyEvent::Used { by, .. }
            | SupplyEvent::Stowed { by, .. }
            | SupplyEvent::LetGo { by, .. }
            | SupplyEvent::Fitted { by, .. }
            | SupplyEvent::Unfitted { by, .. }
            | SupplyEvent::Struck { by, .. } => Some(*by),
            _ => None,
        }
    }

    /// Whether it is heard from a place, and not by the whole crew.
    pub fn placed(&self) -> bool {
        let dropped = matches!(self, SupplyEvent::DropLanded { .. } | SupplyEvent::PodHauled { .. } | SupplyEvent::PodCabled { .. } | SupplyEvent::LiftedOff { .. } | SupplyEvent::FloatAway { .. });
        dropped || self.by().is_some() || self.from().is_some()
    }

    /// The member it is heard from by all who are near, for what one does that the
    /// others hear.
    pub fn from(&self) -> Option<u32> {
        match self {
            SupplyEvent::Stroke { by, .. }
            | SupplyEvent::Slain { by, .. }
            | SupplyEvent::Boosted { by }
            | SupplyEvent::Shot { by, .. }
            | SupplyEvent::Jolted { by, .. }
            | SupplyEvent::Echoed { by } => Some(*by),
            _ => None,
        }
    }

    /// Its sound's name.
    pub fn sound(&self) -> Option<&'static str> {
        Some(match self {
            SupplyEvent::Ordered { .. } => "order",
            SupplyEvent::DropSeen { .. } => "drop_seen",
            SupplyEvent::DropLanded { .. } => "splash",
            SupplyEvent::PodOpened { .. } | SupplyEvent::PodHauled { .. } | SupplyEvent::PodCabled { .. } => "pod_open",
            SupplyEvent::Took { .. } | SupplyEvent::Sold { .. } | SupplyEvent::Sent { .. } => "gather",
            SupplyEvent::Arrived { .. } | SupplyEvent::RequestCame { .. } | SupplyEvent::LetGo { .. } => return None,
            SupplyEvent::LiftedOff { .. } => "send_up",
            SupplyEvent::FloatAway { .. } => "float",
            SupplyEvent::ContractMet { .. } | SupplyEvent::RequestMet { .. } => "contract",
            SupplyEvent::TierOpened { .. } => "tier",
            SupplyEvent::Made { .. } => "made",
            SupplyEvent::Wore { .. } => "wear",
            SupplyEvent::Used { .. } => "use",
            SupplyEvent::Stroke { weapon, .. } => match weapon {
                Some(Good::BoltGun) => "bolt",
                Some(Good::ShockLance) => "lance",
                Some(Good::RailSpear) => "spear",
                // Its slug is heard as a shot of the game's.
                Some(Good::BrimstoneGun) => return None,
                _ => "knife",
            },
            SupplyEvent::Struck { .. } => "struck",
            SupplyEvent::Slain { .. } => "killed",
            SupplyEvent::Stowed { .. } => "banked",
            SupplyEvent::Fitted { .. } => "fitted",
            SupplyEvent::Unfitted { .. } => "remove",
            SupplyEvent::Boosted { .. } => "boost",
            SupplyEvent::Shot { .. } => "shot",
            SupplyEvent::Jolted { .. } => "jolt",
            SupplyEvent::Echoed { .. } => "ping",
        })
    }
}

/// What a player asks of supply.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Command {
    /// Have these dropped by the boat.
    Order(Stock),
    /// Send up what the stores have of what a contract wants.
    Send(ContractId),
    Sell(Good, u32),
    /// Make one making of a good, its short parts with it.
    Make(Good),
    /// Make whatever a contract is short of that there are the goods for.
    MakeFor(ContractId),
    /// Send up all that a request wants, make its parts as for a contract, or
    /// let it go for another.
    Meet(RequestId),
    MakeForRequest(RequestId),
    LetGo(RequestId),
    /// Put gear on, from the pack or the stores.
    Wear(Good),
    TakeOff(Slot),
    /// Between the stores and the pack.
    Take(Good, u32),
    Stow(Good, u32),
    /// Let go of goods in the pack, for good.
    Discard(Good, u32),
    /// Use one of the pack's field goods up.
    Use(Good),
    /// At a suit bay: fit an attachment to the suit, or take it off.
    Fit(Good),
    Unfit(Good),
}

/// Why a command was not done. Its text is what the player reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    NotHere,
    NotOpen,
    NotSold,
    Credits,
    Goods,
    PackFull,
    TooBig,
    DropsFull,
    NoRoom,
    /// The same by a base.
    NoRoomHere,
    QueueFull,
    Gone,
    Nothing,
    SuitFull,
    /// It is made nowhere but at a base's fabricator.
    NeedsBase,
    OneBoat,
    /// The large sub's float sends goods up, and calls nothing down.
    NoOrders,
    /// Her float is out.
    FloatOut,
    /// A plating with none for it to go over.
    NothingUnder,
}

impl Refusal {
    pub const fn text(self) -> &'static str {
        match self {
            Refusal::NotHere => "Only aboard, or at a base",
            Refusal::NotOpen => "Meet its contract first",
            Refusal::NotSold => "Orbit does not trade in that",
            Refusal::Credits => "Not enough credits",
            Refusal::Goods => "Not enough goods",
            Refusal::PackFull => "Your pack is full",
            Refusal::TooBig => "It is on a line: it hangs too far off",
            Refusal::DropsFull => "Fetch the drops on the water first",
            Refusal::NoRoom => "No room by you: find deeper, clearer water",
            Refusal::NoRoomHere => "No clear water here: order at the rig",
            Refusal::QueueFull => "The workshop is busy",
            Refusal::Gone => "Orbit no longer asks for that",
            Refusal::Nothing => "Nothing to do",
            Refusal::SuitFull => "Take something off first",
            Refusal::NeedsBase => "Only at a base's fabricator",
            Refusal::OneBoat => "One boat a crew, and it is yours",
            Refusal::NoOrders => "Order at the boat, the rig or a base's uplink",
            Refusal::FloatOut => "The float is not back yet",
            Refusal::NothingUnder => "Order the plating it goes over too",
        }
    }
}

/// Where a player is, for what they may do there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// At the crew's stores, and at the uplink to orbit, and at a workshop.
    pub stores: bool,
    pub uplink: bool,
    pub workshop: bool,
    /// On the rig of a suit bay that has power.
    pub suits: bool,
    /// In a base, whose fabricator makes what no other workshop does.
    pub base: bool,
    /// Where the boat or the rig is, which drops land round.
    pub boat: Vec2,
    /// Where in the rig's drydock a boat may come down, for one who orders there.
    pub dock: Option<Vec2>,
    /// The cable of the base's uplink, which its pods come down instead.
    pub cable: Option<Cable>,
    /// The float of the large sub they are in.
    pub float: Float,
    /// How many of each fitting the crew's craft have on them, what lies under a
    /// plating with it, in the order of [`Fitting::ALL`].
    pub fitted: [u8; Fitting::ALL.len()],
}

impl Place {
    /// Out in the water, where nothing of it is.
    pub const NOWHERE: Place = Place {
        stores: false,
        uplink: false,
        workshop: false,
        suits: false,
        base: false,
        boat: Vec2::ZERO,
        dock: None,
        cable: None,
        float: Float::None,
        fitted: [0; Fitting::ALL.len()],
    };

    /// Whether goods go up to orbit from here.
    pub const fn sends(&self) -> Sends {
        match self.float {
            _ if self.uplink => Sends::Now,
            Float::Ready => Sends::Now,
            Float::Out => Sends::Later,
            Float::None => Sends::Never,
        }
    }
}

impl Default for Place {
    fn default() -> Place {
        Place::NOWHERE
    }
}

/// A making at a workshop.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Job {
    pub by: u32,
    pub good: Good,
    /// The steps left, and of how many. A diver's jobs are done in turn.
    pub left: u32,
    pub steps: u32,
}

/// The crew's part.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Supply {
    pub credits: u32,
    /// All the credits ever earned.
    pub earned: u32,
    pub stores: Stock,
    pub contracts: Contracts,
    pub jobs: Vec<Job>,
    pub drops: Vec<Drop>,
    pub lifts: Vec<Lift>,
    pub hands: Hands,
    /// The PIKEs that were lost and not replaced yet.
    #[serde(default)]
    pub lost_pikes: u32,
    /// And the jetskis.
    #[serde(default)]
    pub lost_jetskis: u32,
    /// And the MARLINs.
    #[serde(default)]
    pub lost_marlins: u32,
    /// And the walking suits.
    #[serde(default)]
    pub lost_walkers: u32,
    #[serde(default)]
    pub requests: Requests,
    /// The gear orbit has sold the crew: it keeps the pattern, and every other one of
    /// it costs less ([`Supply::price`]). None in a save from before there was any.
    #[serde(default)]
    pub patterns: Option<BTreeSet<Good>>,
    /// Whether the crew has its boat, or she is on her way: orbit sends one, and no more.
    #[serde(default)]
    pub has_boat: bool,
    /// What goes up through the water with goods for orbit.
    #[serde(default)]
    pub risers: Vec<Riser>,
    /// Whether a plating is one of the layers of a hull. In a save from before, each
    /// was a whole hull by itself.
    #[serde(default)]
    pub layered: bool,
}

/// One diver's part.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Kit {
    pub pack: Stock,
    pub worn: Worn,
    /// The page they have open, if any, and what is in their basket.
    pub screen: Screen,
    /// The feed of what came in.
    pub notes: Vec<Note>,
    /// Steps until they may strike again, and the steps use has been held
    /// with nothing near.
    pub strike_wait: u32,
    pub heal_held: u32,
    /// Whether goods they sold or sent up lie in the lifter, which leaves when
    /// they close their page.
    #[serde(default)]
    pub loaded: bool,
    /// The craft or the base they sent them up from.
    #[serde(default)]
    pub loaded_in: Option<u32>,
    /// What a suit bay has fitted to their suit.
    #[serde(default)]
    pub rig: Rig,
    /// What they throw next, and the steps until they may.
    #[serde(default)]
    pub throws: Throw,
    #[serde(default)]
    pub throw_wait: u32,
}

impl Kit {
    pub fn stats(&self, tuning: &SupplyTuning) -> Stats {
        self.worn.stats(&tuning.gear)
    }

    /// It as a save keeps it: what is carried and worn.
    pub fn kept(&self) -> Kit {
        Kit {
            pack: self.pack.clone(),
            worn: self.worn.clone(),
            rig: self.rig.kept(),
            ..Kit::default()
        }
    }

    /// What the figure of the diver wears, for `figure::draw`: their paint and
    /// skin are the crew's to choose.
    pub fn figure(&self, paint: usize, skin: usize) -> crate::figure::Gear {
        crate::figure::Gear {
            suit: self.worn.level(Slot::Suit),
            tank: self.worn.level(Slot::Tank),
            fins: self.worn.level(Slot::Fins),
            lamp: self.worn.level(Slot::Lamp),
            rig: self.shown(),
            paint,
            skin,
        }
    }

    /// The places free in the pack.
    pub fn room(&self, tuning: &SupplyTuning) -> u32 {
        self.stats(tuning).pack.saturating_sub(self.pack.bulk())
    }

    /// Put gathered goods in the pack: how many fitted.
    pub fn gather(&mut self, good: Good, count: u32, tuning: &SupplyTuning) -> u32 {
        let fits = match good.bulk() {
            0 => 0,
            bulk => count.min(self.room(tuning) / bulk),
        };
        self.pack.add(good, fits);
        fits
    }
}

/// What the crew's part needs of the world to do a command.
pub struct Asked<'a> {
    pub tick: u32,
    pub rng: &'a mut Rng,
    pub ids: &'a mut Ids,
    pub tuning: &'a SupplyTuning,
    pub events: &'a mut Vec<SupplyEvent>,
}

impl Supply {
    pub fn new(tuning: &SupplyTuning) -> Supply {
        Supply {
            credits: tuning.credits,
            earned: 0,
            stores: Stock::new(),
            contracts: Contracts::default(),
            jobs: Vec::new(),
            drops: Vec::new(),
            lifts: Vec::new(),
            hands: Hands::default(),
            lost_pikes: 0,
            lost_jetskis: 0,
            lost_marlins: 0,
            lost_walkers: 0,
            requests: Requests::default(),
            patterns: Some(BTreeSet::new()),
            has_boat: false,
            risers: Vec::new(),
            layered: true,
        }
    }

    /// It as a save keeps it at step `tick`: steps counted from there, what is
    /// loose numbered from 1, and nothing of what only shows or flies.
    pub fn kept(&self, tick: u32) -> Supply {
        let mut kept = self.clone();
        kept.lifts.clear();
        kept.risers.clear();
        kept.hands = Hands {
            loot: std::mem::take(&mut kept.hands.loot),
            ..Hands::default()
        };
        // A vessel that has landed is a craft already.
        kept.drops.retain(|drop| drop.vessel.is_none() || drop.lands > tick);
        for (drop, id) in kept.drops.iter_mut().zip(1..) {
            drop.id = id;
            drop.seen = drop.seen.saturating_sub(tick);
            drop.lands = drop.lands.saturating_sub(tick);
            drop.hauled = 0;
        }
        for (loot, id) in kept.hands.loot.iter_mut().zip(1..) {
            loot.id = id;
            loot.born = loot.born.wrapping_sub(tick);
        }
        kept
    }

    /// One a save kept, in a world at its first step, with new numbers for
    /// what is loose.
    pub fn from_kept(mut self, ids: &mut Ids) -> Supply {
        self.drops.iter_mut().for_each(|drop| drop.id = ids.next_id());
        self.hands.loot.iter_mut().for_each(|loot| loot.id = ids.next_id());
        let back = self.contracts.refund();
        for (good, count) in back.lines() {
            self.stores.add(good, count);
        }
        self.lay_platings();
        self
    }

    /// Take the gear a crew of an older release has for what orbit has sold them.
    pub fn know_patterns(&mut self, has: impl Iterator<Item = Good>) {
        if self.patterns.is_none() {
            self.patterns = Some(has.filter(|good| good.class() == Class::Gear && good.about().price > 0).collect());
        }
    }

    /// Whether orbit has the pattern of a piece of gear.
    pub fn has_pattern(&self, good: Good) -> bool {
        self.patterns.as_ref().is_some_and(|patterns| patterns.contains(&good))
    }

    /// Whether orbit sells a good to the crew now.
    pub fn sells(&self, good: Good) -> bool {
        good.about().price > 0 && self.contracts.opened(good) && !(good == Good::Tender && self.has_boat)
    }

    /// How many of a vessel were lost that orbit has not replaced yet.
    fn lost(&self, good: Good) -> u32 {
        match good {
            Good::Pike => self.lost_pikes,
            Good::Jetski => self.lost_jetskis,
            Good::Marlin => self.lost_marlins,
            Good::Walker => self.lost_walkers,
            _ => 0,
        }
    }

    /// What one of a good costs now: orbit replaces a small vessel that
    /// was lost for a quarter of the price, and gear it has the pattern of costs a
    /// [`COPIES`]th. So a crew of four dresses for less than twice what one does.
    pub fn price(&self, good: Good) -> u32 {
        let price = good.about().price;
        if self.lost(good) > 0 {
            price / 4
        } else if self.has_pattern(good) {
            price / COPIES
        } else {
            price
        }
    }

    /// What an order costs, the pods' fee with it, and its drops.
    pub fn cost(&self, order: &Stock, tuning: &SupplyTuning) -> (u32, u32) {
        let (pods, vessels) = drops::packed(order, tuning.drop.load);
        let goods: u32 = (order.lines())
            .map(|(good, count)| {
                // As many for less as were lost, and no more.
                if good.class() == Class::Gear {
                    // The first makes the pattern, for the rest of the same order too.
                    return self.price(good) + good.about().price / COPIES * (count - 1);
                }
                let less = self.lost(good).min(count);
                self.price(good) * less + good.about().price * (count - less)
            })
            .sum();
        let fee = pods.len() as u32 * tuning.drop.fee;
        (goods + fee, (pods.len() + vessels.len()) as u32)
    }

    fn earn(&mut self, credits: u32) {
        self.credits = self.credits.saturating_add(credits);
        self.earned = self.earned.saturating_add(credits);
    }

    /// Whether what a diver has sold and sent up leaves now: once their page is closed,
    /// however it was closed. Two leave a second apart.
    pub fn leaves(&self, kit: &Kit, tick: u32) -> bool {
        let clear = self.lifts.last().is_none_or(|lift| tick.wrapping_sub(lift.born) >= 60);
        kit.loaded && !kit.screen.is_open() && clear
    }

    /// Send it off from the deck of the boat, all in one lifter.
    pub fn send_off(&mut self, kit: &mut Kit, boat: Vec2, tick: u32, events: &mut Vec<SupplyEvent>) {
        if self.leaves(kit, tick) {
            kit.loaded = false;
            self.lift_off(boat.at_height(12.0), tick, events);
        }
    }

    fn lift_off(&mut self, at: Vec3, tick: u32, events: &mut Vec<SupplyEvent>) {
        self.lifts.push(Lift { at, born: tick });
        events.push(SupplyEvent::LiftedOff { x: at.x, y: at.y });
    }

    /// Do what member `by` asks, or say why not. `open` says whether the
    /// water at a place is deep and clear for so far round it.
    pub fn act(
        &mut self,
        by: u32,
        command: &Command,
        kit: &mut Kit,
        place: &Place,
        asked: &mut Asked,
        open: &impl Fn(Vec2, f32) -> bool,
    ) -> Result<(), Refusal> {
        let need = |there: bool| if there { Ok(()) } else { Err(Refusal::NotHere) };
        let sends = || match place.sends() {
            Sends::Now => Ok(()),
            Sends::Later => Err(Refusal::FloatOut),
            Sends::Never => Err(Refusal::NotHere),
        };
        match command {
            Command::Order(order) => {
                if !place.uplink && place.float != Float::None {
                    return Err(Refusal::NoOrders);
                }
                need(place.uplink)?;
                self.order(by, order, place, asked, open)
            }
            Command::Send(id) => {
                sends()?;
                self.send(by, *id, asked)?;
                kit.loaded = true;
                Ok(())
            }
            Command::Sell(good, count) => {
                sends()?;
                let count = (*count).min(self.stores.count(*good));
                let credits = good.about().worth * count;
                if good.about().worth == 0 {
                    return Err(Refusal::NotSold);
                }
                if count == 0 || !self.stores.take(*good, count) {
                    return Err(Refusal::Goods);
                }
                self.earn(credits);
                kit.loaded = true;
                asked.events.push(SupplyEvent::Sold { by, credits });
                Ok(())
            }
            Command::Make(good) => self.make(by, *good, kit, place, asked),
            Command::MakeFor(id) => self.make_all(by, &self.contracts.owed(*id), kit, place, asked),
            Command::MakeForRequest(id) => {
                if !self.requests.is_open(*id) {
                    return Err(Refusal::Gone);
                }
                self.make_all(by, id.request().goods(), kit, place, asked)
            }
            Command::Meet(id) => {
                sends()?;
                if !self.requests.is_open(*id) {
                    return Err(Refusal::Gone);
                }
                // A hunt is paid for by itself, and goods go up all at once.
                let goods = id.request().goods();
                if goods.is_empty() {
                    return Err(Refusal::Nothing);
                }
                if !self.stores.take_all(goods) {
                    return Err(Refusal::Goods);
                }
                kit.loaded = true;
                self.meet_request(*id, asked.tuning, asked.events);
                Ok(())
            }
            Command::LetGo(id) => {
                sends()?;
                if !self.requests.is_open(*id) {
                    return Err(Refusal::Gone);
                }
                self.let_go(*id, asked.tuning);
                asked.events.push(SupplyEvent::LetGo { by, request: *id });
                Ok(())
            }
            Command::Wear(good) => {
                if kit.worn.at(Slot::of(*good).ok_or(Refusal::Nothing)?) == Some(*good) {
                    return Err(Refusal::Nothing);
                }
                let from_stores = place.stores && kit.pack.count(*good) == 0;
                let from = if from_stores { &mut self.stores } else { &mut kit.pack };
                if !from.take(*good, 1) {
                    return Err(Refusal::Goods);
                }
                let off = kit.worn.wear(*good);
                // Narrower straps may leave a pack too small for what is in
                // it: then nothing changes.
                let off_bulk = if place.stores { 0 } else { off.map_or(0, Good::bulk) };
                if kit.pack.bulk() + off_bulk > kit.stats(asked.tuning).pack {
                    kit.worn.take_off(Slot::of(*good).ok_or(Refusal::Nothing)?);
                    if let Some(off) = off {
                        kit.worn.wear(off);
                    }
                    let back = if from_stores { &mut self.stores } else { &mut kit.pack };
                    back.add(*good, 1);
                    return Err(Refusal::PackFull);
                }
                if let Some(off) = off {
                    let to = if place.stores { &mut self.stores } else { &mut kit.pack };
                    to.add(off, 1);
                }
                asked.events.push(SupplyEvent::Wore { by, good: *good });
                Ok(())
            }
            Command::TakeOff(slot) => {
                need(place.stores)?;
                let off = kit.worn.take_off(*slot).ok_or(Refusal::Nothing)?;
                if kit.pack.bulk() > kit.stats(asked.tuning).pack {
                    kit.worn.wear(off);
                    return Err(Refusal::PackFull);
                }
                self.stores.add(off, 1);
                Ok(())
            }
            Command::Take(good, count) => {
                need(place.stores)?;
                if !good.carried() {
                    return Err(Refusal::Nothing);
                }
                let have = self.stores.count(*good).min(*count);
                if have == 0 {
                    return Err(Refusal::Goods);
                }
                let took = kit.gather(*good, have, asked.tuning);
                if took == 0 {
                    return Err(Refusal::PackFull);
                }
                self.stores.take(*good, took);
                Ok(())
            }
            Command::Stow(good, count) => {
                need(place.stores)?;
                let count = (*count).min(kit.pack.count(*good));
                if count == 0 || !kit.pack.take(*good, count) {
                    return Err(Refusal::Goods);
                }
                self.stores.add(*good, count);
                Ok(())
            }
            Command::Use(good) => {
                if good.class() != Class::Field || *good == Good::Torpedo {
                    return Err(Refusal::Nothing);
                }
                // What is thrown goes in the throwing hand, and leaves it by a button.
                if let Some(what) = Throw::ALL.into_iter().find(|what| what.good() == *good && *what != Throw::Flare) {
                    kit.throws = what;
                    kit.note(&format!("Ready to throw: {}", good.title()));
                    return Ok(());
                }
                if !kit.pack.take(*good, 1) {
                    return Err(Refusal::Goods);
                }
                asked.events.push(SupplyEvent::Used { by, good: *good });
                Ok(())
            }
            Command::Fit(good) => {
                need(place.suits)?;
                self.fit(by, *good, kit, asked.tuning, asked.events)
            }
            Command::Unfit(good) => {
                need(place.suits)?;
                self.unfit(by, *good, kit, asked.events)
            }
            Command::Discard(good, count) => {
                let count = (*count).min(kit.pack.count(*good));
                if count == 0 || !kit.pack.take(*good, count) {
                    return Err(Refusal::Goods);
                }
                Ok(())
            }
        }
    }

    fn order(
        &mut self,
        by: u32,
        order: &Stock,
        place: &Place,
        asked: &mut Asked,
        open: &impl Fn(Vec2, f32) -> bool,
    ) -> Result<(), Refusal> {
        if order.is_empty() {
            return Err(Refusal::Nothing);
        }
        if let Some((good, _)) = order.lines().find(|(good, _)| !self.sells(*good)) {
            let sold = good.about().price > 0;
            if good == Good::Tender && self.has_boat {
                return Err(Refusal::OneBoat);
            }
            return Err(if sold { Refusal::NotOpen } else { Refusal::NotSold });
        }
        if order.count(Good::Tender) > 1 {
            return Err(Refusal::OneBoat);
        }
        if order.lines().any(|(good, _)| self.lies_bare(good, order, place)) {
            return Err(Refusal::NothingUnder);
        }
        let (cost, count) = self.cost(order, asked.tuning);
        if self.credits < cost {
            return Err(Refusal::Credits);
        }
        let tuning = &asked.tuning.drop;
        if self.drops.len() + count as usize > tuning.most {
            return Err(Refusal::DropsFull);
        }
        let (pods, vessels) = drops::packed(order, tuning.load);
        let loads = (pods.into_iter().map(|goods| (goods, None)))
            .chain(vessels.into_iter().map(|good| (Stock::new(), Some(good))));
        let mut taken: Vec<Vec2> = self.drops.iter().map(|drop| drop.at).collect();
        let mut coming = Vec::new();
        for (index, (goods, vessel)) in loads.enumerate() {
            let far = |at: &Vec2| taken.iter().all(|other| (*other - *at).length() > 120.0);
            let (at, cable) = match (place.lands(&goods, vessel), place.dock.filter(far)) {
                ((at, Some(foot)), _) => (at, Some(foot)),
                // A boat comes down in the drydock, where it is reached with dry feet.
                (_, Some(dock)) if vessel == Some(Good::Tender) => (dock, None),
                ((round, None), _) => {
                    let found = drops::landing(asked.rng, round, vessel, &taken, tuning, open);
                    let none = if round == place.boat { Refusal::NoRoom } else { Refusal::NoRoomHere };
                    (found.ok_or(none)?, None)
                }
            };
            taken.push(at);
            let wait = if vessel.is_some() { tuning.wait_vessel } else { tuning.wait };
            let seen = asked.tick + wait + index as u32 * tuning.apart;
            coming.push(Drop {
                id: asked.ids.next_id(),
                by,
                at,
                seen,
                lands: seen + tuning.fall,
                goods,
                vessel,
                hauled: 0,
                line: false,
                cable,
            });
        }
        self.credits -= cost;
        for (good, _) in order.lines().filter(|(good, _)| good.class() == Class::Gear) {
            self.patterns.get_or_insert_default().insert(good);
        }
        self.has_boat |= order.count(Good::Tender) > 0;
        self.lost_pikes -= self.lost_pikes.min(order.count(Good::Pike));
        self.lost_jetskis -= self.lost_jetskis.min(order.count(Good::Jetski));
        self.lost_marlins -= self.lost_marlins.min(order.count(Good::Marlin));
        self.lost_walkers -= self.lost_walkers.min(order.count(Good::Walker));
        self.drops.append(&mut coming);
        asked.events.push(SupplyEvent::Ordered { by, cost, drops: count });
        Ok(())
    }

    fn send(
        &mut self,
        by: u32,
        contract: ContractId,
        asked: &mut Asked,
    ) -> Result<(), Refusal> {
        if !self.contracts.is_open(contract) {
            return Err(Refusal::NotOpen);
        }
        let tier = self.contracts.tier();
        let (pieces, met) = self.contracts.give(contract, &mut self.stores);
        if pieces == 0 {
            return Err(Refusal::Goods);
        }
        asked.events.push(SupplyEvent::Sent { by, contract, pieces });
        if met {
            let credits = contract.contract().pays;
            self.earn(credits);
            asked.events.push(SupplyEvent::ContractMet { contract, credits });
            if self.contracts.tier() > tier {
                let tier = self.contracts.tier();
                self.requests.opened(tier, &asked.tuning.request);
                asked.events.push(SupplyEvent::TierOpened { tier });
            }
        }
        Ok(())
    }

    /// The plan of a making where a player is: from the stores at a
    /// workshop, from the pack alone away from one.
    pub fn plan(&self, good: Good, kit: &Kit, place: &Place) -> Result<craft::Plan, Refusal> {
        let recipe = craft::recipe_of(good).ok_or(Refusal::Nothing)?;
        if !self.contracts.opened(good) {
            return Err(Refusal::NotOpen);
        }
        if recipe.at_base && !(place.workshop && place.base) {
            return Err(Refusal::NeedsBase);
        }
        if place.workshop {
            let may = |part: Good| self.contracts.opened(part);
            return craft::plan(good, &self.stores, &may).ok_or(Refusal::Goods);
        }
        if !recipe.by_hand {
            return Err(Refusal::NotHere);
        }
        craft::plan(good, &kit.pack, &|_| false).ok_or(Refusal::Goods)
    }

    fn make(
        &mut self,
        by: u32,
        good: Good,
        kit: &mut Kit,
        place: &Place,
        asked: &mut Asked,
    ) -> Result<(), Refusal> {
        let plan = self.plan(good, kit, place)?;
        let count = craft::recipe_of(good).map_or(0, |recipe| recipe.count);
        let lines: Vec<(Good, u32)> = plan.takes.lines().collect();
        if !place.workshop {
            // By hand, at once: what it takes is never less than what it
            // gives in places, which a test holds.
            kit.pack.take_all(&lines);
            kit.pack.add(good, count);
            asked.events.push(SupplyEvent::Made { by, good, count });
            return Ok(());
        }
        if self.jobs.iter().filter(|job| job.by == by).count() >= asked.tuning.queue {
            return Err(Refusal::QueueFull);
        }
        self.stores.take_all(&lines);
        for (over, count) in plan.over.lines() {
            self.stores.add(over, count);
        }
        self.jobs.push(Job {
            by,
            good,
            left: plan.steps.max(1),
            steps: plan.steps.max(1),
        });
        Ok(())
    }

    /// Make whatever a list of goods is short of that there are the goods for.
    fn make_all(
        &mut self,
        by: u32,
        owed: &[(Good, u32)],
        kit: &mut Kit,
        place: &Place,
        asked: &mut Asked,
    ) -> Result<(), Refusal> {
        let mut made = Err(Refusal::Goods);
        for (good, count) in self.needs_of(owed, &Stock::new()).make {
            let each = craft::recipe_of(good).map_or(1, |recipe| recipe.count);
            for _ in 0..count.div_ceil(each) {
                match self.make(by, good, kit, place, asked) {
                    Ok(()) => made = Ok(()),
                    // On to the next kind: this one is short, or no contract
                    // has opened it yet.
                    Err(refusal @ (Refusal::Goods | Refusal::NotOpen | Refusal::NeedsBase)) => {
                        if refusal == Refusal::NeedsBase {
                            made = made.or(Err(refusal));
                        }
                        break;
                    }
                    Err(refusal) => return made.or(Err(refusal)),
                }
            }
        }
        made
    }

    /// Put what a diver gathered in the stores as they come to them: raw
    /// goods and parts, and gear that is no better than what they wear or of
    /// which they carry one already, which is for a mate. Never what they
    /// carry to use.
    pub fn stow(&mut self, by: u32, kit: &mut Kit, events: &mut Vec<SupplyEvent>) {
        let mut pieces = 0;
        for (good, count) in kit.pack.lines().collect::<Vec<_>>() {
            if matches!(good.class(), Class::Raw | Class::Part) && kit.pack.take(good, count) {
                self.stores.add(good, count);
                pieces += count;
            }
            if good.class() == Class::Gear {
                let keeps = u32::from(kit.betters(good));
                if count > keeps && kit.pack.take(good, count - keeps) {
                    self.stores.add(good, count - keeps);
                    pieces += count - keeps;
                }
            }
        }
        if pieces > 0 {
            events.push(SupplyEvent::Stowed { by, pieces });
        }
    }

    /// The pod a diver at `pos` may open now, the nearest.
    pub fn pod_near(&self, pos: Vec3, tick: u32, tuning: &SupplyTuning) -> Option<&Drop> {
        let far = |drop: &Drop| {
            drop.pos(tick, &tuning.drop)
                .map_or(f32::MAX, |at| (at - pos).length())
        };
        (self.drops.iter())
            .filter(|drop| drop.vessel.is_none() && drop.cable.is_none())
            .filter(|drop| drop.phase(tick, &tuning.drop) == Phase::Down)
            .filter(|drop| far(drop) <= tuning.drop.reach)
            .min_by(|a, b| far(a).total_cmp(&far(b)).then(a.id.cmp(&b.id)))
    }

    /// A diver takes what fits their pack from the pod beside them.
    pub fn open_pod(
        &mut self,
        by: u32,
        pos: Vec3,
        kit: &mut Kit,
        tick: u32,
        tuning: &SupplyTuning,
        events: &mut Vec<SupplyEvent>,
    ) -> Result<(), Refusal> {
        let id = self.pod_near(pos, tick, tuning).ok_or(Refusal::Nothing)?.id;
        let room = kit.room(tuning);
        let Some(pod) = self.drops.iter_mut().find(|drop| drop.id == id) else {
            return Err(Refusal::Nothing);
        };
        let pieces = kit.pack.fill_from(&mut pod.goods, room);
        // What is too big for them goes on a line, and the boat hauls it in.
        let lined = pod.heavy() && !pod.line;
        if lined {
            pod.line = true;
            kit.note("A line is on it: it is hauled in now");
        }
        if pieces == 0 && !lined {
            let carried = pod.goods.lines().any(|(good, _)| good.carried());
            return Err(if carried { Refusal::PackFull } else { Refusal::TooBig });
        }
        events.push(SupplyEvent::PodOpened { drop: id, by, pieces });
        self.drops.retain(|drop| drop.vessel.is_some() || !drop.goods.is_empty());
        Ok(())
    }

    /// One step of what goes on by itself: makings, requests, drops, and the boats at
    /// `boats` hauling in the pods they lie beside.
    pub fn step(
        &mut self,
        tick: u32,
        boats: &[Vec2],
        tuning: &SupplyTuning,
        events: &mut Vec<SupplyEvent>,
    ) {
        // The first job of each diver is the one being done.
        let mut busy: Vec<u32> = Vec::new();
        for job in &mut self.jobs {
            if !busy.contains(&job.by) {
                busy.push(job.by);
                job.left -= 1;
            }
        }
        for job in self.jobs.iter().filter(|job| job.left == 0) {
            let count = craft::recipe_of(job.good).map_or(0, |recipe| recipe.count);
            self.stores.add(job.good, count);
            events.push(SupplyEvent::Made {
                by: job.by,
                good: job.good,
                count,
            });
        }
        self.jobs.retain(|job| job.left > 0);
        self.step_requests(tick, tuning, events);

        for drop in &mut self.drops {
            if tick == drop.seen {
                events.push(SupplyEvent::DropSeen { drop: drop.id });
            }
            if tick == drop.lands {
                let (x, y) = (drop.at.x, drop.at.y);
                events.push(SupplyEvent::DropLanded { drop: drop.id, x, y });
                if let Some(good) = drop.vessel {
                    let heading = drop.heading();
                    events.push(SupplyEvent::Arrived { good, x, y, heading });
                }
            }
            let down = drop.phase(tick, &tuning.drop) == Phase::Down && drop.vessel.is_none();
            let reach = if drop.line { tuning.drop.line_reach } else { tuning.drop.haul_reach };
            let beside = |boat: &Vec2| (*boat - drop.at).length() <= reach;
            if down && (drop.cable.is_some() || boats.iter().any(beside)) {
                drop.hauled += 1;
            } else {
                drop.hauled = 0;
            }
            // Down the cable to its foot, or in to the boat.
            let there = match drop.cable {
                Some(foot) => drop.hauled > 0 && uplink::lowered(drop.hauled) <= foot,
                None => drop.hauled >= tuning.drop.haul.max(1),
            };
            if there {
                let goods = std::mem::take(&mut drop.goods);
                let mut pieces = 0;
                for (good, count) in goods.lines() {
                    self.stores.add(good, count);
                    pieces += count;
                }
                events.push(match drop.cable {
                    Some(foot) => SupplyEvent::PodCabled { drop: drop.id, pieces, at: drop.at.at_height(foot).into() },
                    None => SupplyEvent::PodHauled { drop: drop.id, pieces },
                });
            }
        }
        self.drops.retain(|drop| match drop.vessel {
            Some(_) => tick < drop.lands + drops::CRADLE_STEPS,
            None => !drop.goods.is_empty(),
        });
        self.lifts.retain(|lift| tick.wrapping_sub(lift.born) < drops::LIFT_STEPS);
        self.step_risers(tick, &tuning.float, events);
    }

    /// What must never be true of the crew's part, or of a diver's kit.
    pub fn check(&self, kits: &[&Kit], tick: u32, tuning: &SupplyTuning) -> Result<(), String> {
        if self.drops.len() > tuning.drop.most {
            return Err(format!("{} drops, more than {}", self.drops.len(), tuning.drop.most));
        }
        for drop in &self.drops {
            if !(drop.at.x.is_finite() && drop.at.y.is_finite()) || drop.lands < drop.seen {
                return Err(format!("drop {} is nowhere, or lands before it is seen", drop.id));
            }
            if drop.goods.is_empty() == drop.vessel.is_none() {
                return Err(format!("drop {} has goods and a vessel, or neither", drop.id));
            }
        }
        if self.jobs.iter().any(|job| job.left == 0 || job.left > job.steps) {
            return Err("a making that is done, or longer than it takes, is waiting".to_string());
        }
        if (self.lifts.iter()).any(|lift| tick.wrapping_sub(lift.born) > drops::LIFT_STEPS) {
            return Err("a lifter that is gone is still in the state".to_string());
        }
        self.hands.check()?;
        self.requests.check()?;
        for (index, kit) in kits.iter().enumerate() {
            let (holds, room) = (kit.pack.bulk(), kit.stats(tuning).pack);
            if holds > room {
                return Err(format!("kit {index} holds {holds} in a pack of {room}"));
            }
            if kit.pack.lines().any(|(good, _)| !good.carried()) {
                return Err(format!("kit {index} holds what no diver can carry"));
            }
            kit.rig.check().map_err(|problem| format!("kit {index}: {problem}"))?;
        }
        Ok(())
    }
}
