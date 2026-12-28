//! What stands between the crew and a contract, down to what is picked up
//! off the seabed: how much of each raw good is short, and the parts there is
//! enough in the stores to make. And what a diver is told to do next, to a
//! sub of the crew's own, to the large one, and on to the last contract: the
//! way is never a riddle. After the last contract it is the request in hand.

use engine::prelude::*;

use super::contracts::ContractId;
use super::craft::recipe_of;
use super::gauges::current;
use super::gear::Slot;
use super::goods::{Class, Good};
use super::stock::Stock;
use super::Supply;
use super::uplink::Sends;
use super::requests::{RequestId, Wants, haunt};
use crate::base::Base;
use crate::base::parts::Part;
use crate::craft::{Craft, CraftKind, Does};
use crate::crew::At;
use crate::mining::Node;
use crate::seabed::{Ore, Zone, floor_height};
use crate::sites::{SITES, Site};
use crate::works::deep_enough;
use crate::World;

/// What a contract is short of.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Needs {
    /// Raw goods to gather yet, in the order the contract names them.
    pub gather: Vec<(Good, u32)>,
    /// Parts to be made yet, those at work on a bench left out, whether or
    /// not there is enough to make them of.
    pub make: Vec<(Good, u32)>,
    /// Parts at work on a bench.
    pub making: u32,
}

/// Add to a list of goods, one line a good.
fn add(lines: &mut Vec<(Good, u32)>, good: Good, count: u32) {
    if count == 0 {
        return;
    }
    match lines.iter_mut().find(|(of, _)| *of == good) {
        Some(line) => line.1 += count,
        None => lines.push((good, count)),
    }
}

/// `count` of a good out of `has`, and what is short of it by its recipe.
fn take(good: Good, count: u32, has: &mut Stock, short: &mut Vec<(Good, u32)>) {
    let held = has.count(good).min(count);
    has.take(good, held);
    let left = count - held;
    if left == 0 {
        return;
    }
    match recipe_of(good) {
        Some(recipe) => {
            let times = left.div_ceil(recipe.count);
            for &(part, each) in recipe.from {
                take(part, each * times, has, short);
            }
        }
        None => add(short, good, left),
    }
}

impl Supply {
    /// What a contract is short of, `packs` counted with the stores.
    pub fn needs(&self, id: ContractId, packs: &Stock) -> Needs {
        self.needs_of(&self.contracts.owed(id), packs)
    }

    /// The same of any list of goods to send up.
    pub fn needs_of(&self, owed: &[(Good, u32)], packs: &Stock) -> Needs {
        let mut has = self.stores.clone();
        for (good, count) in packs.lines() {
            has.add(good, count);
        }
        let mut coming = Stock::new();
        for job in &self.jobs {
            coming.add(job.good, recipe_of(job.good).map_or(0, |recipe| recipe.count));
        }
        let mut needs = Needs::default();
        for &(good, owed) in owed {
            let held = has.count(good).min(owed);
            has.take(good, held);
            let made = coming.count(good).min(owed - held);
            needs.making += made;
            let left = owed - held - made;
            if recipe_of(good).is_some() {
                add(&mut needs.make, good, left);
            }
            take(good, left, &mut has, &mut needs.gather);
        }
        needs
    }

    /// The share of a contract's raw goods that is in the stores, sent up or
    /// at work, from 0 to 1.
    pub fn share(&self, id: ContractId) -> f32 {
        self.share_of(id.contract().wants, &self.contracts.owed(id))
    }

    /// The same of what is still owed of a list of goods.
    pub(super) fn share_of(&self, wants: &[(Good, u32)], owed: &[(Good, u32)]) -> f32 {
        let sum = |lines: &[(Good, u32)]| lines.iter().map(|(_, count)| count).sum::<u32>() as f32;
        let mut whole = Vec::new();
        for &(good, count) in wants {
            take(good, count, &mut Stock::new(), &mut whole);
        }
        1.0 - sum(&self.needs_of(owed, &Stock::new()).gather) / sum(&whole).max(1.0)
    }
}

/// What a diver is told to do next.
#[derive(Clone, Debug, PartialEq)]
pub struct Next {
    pub text: String,
    /// Where it is, if it is anywhere.
    pub at: Option<Vec3>,
}

/// How far from the boat a good is worth a swim: farther, the boat goes.
const SWIM: f32 = 480.0;

/// How near the boat a pod on the water is worth a word.
const POD_NEAR: f32 = 420.0;

/// The water the large sub wants round her where she comes down, and how near
/// the boat that has to be for her to be sent there.
const LARGE_ROOM: f32 = 200.0;
const LARGE_NEAR: f32 = 500.0;

impl World {
    /// What the diver should put on: something better than what they wear, in
    /// their pack, or in the stores where they have them at hand.
    pub fn better_gear(&self, member: u8) -> Option<Good> {
        let kit = &self.crew.get(member).kit;
        let stores = self.supply_place(member).stores.then_some(&self.supply.stores);
        (kit.pack.lines().chain(stores.into_iter().flat_map(Stock::lines)))
            .map(|(good, _)| good)
            .find(|good| kit.betters(*good))
    }

    /// The goods in the packs of everyone here.
    fn carried(&self) -> Stock {
        let mut all = Stock::new();
        for diver in self.crew.divers.iter().filter(|diver| diver.here()) {
            for (good, count) in diver.kit.pack.lines() {
                all.add(good, count);
            }
        }
        all
    }

    /// The crew's PIKE.
    fn pike(&self) -> Option<&Craft> {
        self.crafts.list.iter().find(|craft| craft.kind == CraftKind::Pike && craft.whole())
    }

    /// Whether the crew has a sub of a kind, or one is coming down.
    fn has(&self, kind: CraftKind, good: Good) -> bool {
        self.crafts.list.iter().any(|craft| craft.kind == kind && craft.whole())
            || self.supply.drops.iter().any(|drop| drop.vessel == Some(good))
    }

    /// Water near the boat with room for the large sub to come down on.
    fn deep_water(&self, home: &Craft) -> Option<Vec3> {
        let boat = home.pos.ground();
        (4..=22).flat_map(|ring| (0..16).map(move |way| (ring, way))).find_map(|(ring, way)| {
            let out = Vec2::from_angle(way as f32 * std::f32::consts::PI / 8.0) * (ring as f32 * 100.0);
            self.clear_water(boat + out, LARGE_ROOM).then(|| (boat + out).at_height(0.0))
        })
    }

    /// What a diver does next for the contract in hand, from the first one
    /// met to the last, for the subs on the way, and after them for the
    /// request in hand. None before, and where they can do nothing about it.
    pub fn next_for(&self, member: u8) -> Option<Next> {
        let supply = &self.supply;
        if supply.contracts.met.is_empty() {
            return None;
        }
        // What they save for, and the last tier that is for it.
        let large = self.has(CraftKind::Grampus, Good::Grampus);
        let small = self.has(CraftKind::Pike, Good::Pike);
        // A PIKE that was lost comes for less, and before all else.
        let lost = !small && !large && supply.lost_pikes > 0;
        let (goal, most) = match (small, large) {
            (false, false) => (Some(Good::Pike), if lost { 3 } else { 2 }),
            (true, false) => (Some(Good::Grampus), 3),
            _ => (None, 5),
        };
        let diver = self.crew.get(member);
        let home = self.home_of(member);
        let boat = diver.aboard() == Some(home.id);
        // The pilot of a small sub gathers too, with its cutter and its hold.
        let flies = self.pike().is_some_and(|craft| diver.helm() == Some(craft.id));
        // One who rides a jetski dives as one who swims does, from farther off.
        let rides = self.rides(member).is_some();
        if !boat && !flies && !rides && !matches!(diver.at, At::Water | At::Ashore) {
            if let Some(next) = self.next_to_send(member) {
                return Some(next);
            }
            // The pilot of the large sub gathers nothing, but she can hunt.
            if let Some(base) = diver.aboard().and_then(|id| self.crafts.base(id)) {
                return self.next_in_base(base.id);
            }
            let id = supply.request_in_hand().filter(|_| supply.contracts.all_met() && diver.helm().is_some())?;
            return self.next_hunt(member, id);
        }
        let say = |text: String, at: Option<Vec3>| Some(Next { text, at });
        let to = |does: Does| crate::lessons::station(home, does, self.tick);
        let deck = Some(home.pos + vec3(0.0, 0.0, 30.0));
        let named = if home.kind == CraftKind::Rig { "rig" } else { "boat" };
        let back = match (flies, home.kind) {
            (true, CraftKind::Rig) => "Bring her in by the rig",
            (true, _) => "Bring her in by the boat",
            (_, CraftKind::Rig) => "Climb up on the rig",
            _ => "Climb aboard",
        };
        // What they have paid for floats by the boat.
        let pod = (supply.drops.iter()).find(|drop| {
            drop.vessel.is_none() && drop.cable.is_none() && drop.lands <= self.tick && (drop.at - home.pos.ground()).length() < POD_NEAR
        });
        if let Some(pod) = pod.filter(|pod| !flies && pod.hauled == 0) {
            let text = if pod.heavy() {
                "Swim to the pod and put a line on it with {use}"
            } else {
                "Fetch the pod: open it with {use}"
            };
            return say(text.into(), Some(pod.at.at_height(10.0)));
        }
        // Their first boat, which takes them where it is too far to swim.
        if self.crafts.tender().is_none() {
            if supply.drops.iter().any(|drop| drop.vessel == Some(Good::Tender)) {
                return say("Your boat is on her way down from orbit".into(), supply.drops.iter().find(|drop| drop.vessel == Some(Good::Tender)).map(|drop| drop.at.at_height(20.0)));
            }
            if supply.sells(Good::Tender) {
                return self.next_vessel(member, Good::Tender);
            }
        }
        // With no contract left a request is what earns the sub.
        let done = supply.contracts.all_met();
        let paid = goal.filter(|goal| (lost || done || *goal == Good::Grampus) && supply.sells(*goal) && supply.credits >= supply.price(*goal));
        if let Some(goal) = paid {
            return self.next_vessel(member, goal);
        }
        let (title, owed) = if done {
            let Some(id) = supply.request_in_hand() else {
                return say("Orbit asks for more soon: sell what you can spare till then".into(), None);
            };
            match id.request().wants {
                Wants::Goods(goods) => (id.request().title, goods.to_vec()),
                Wants::Kills(..) => return self.next_hunt(member, id),
            }
        } else {
            let Some(id) = current(supply).filter(|id| id.contract().tier <= most) else {
                return self.next_vessel(member, goal?);
            };
            (id.contract().title, supply.contracts.owed(id))
        };
        let needs = supply.needs_of(&owed, &Stock::new());
        if needs.gather.is_empty() && let Some(good) = made_at_base(&needs.make) {
            return self.next_at_base(member, title, good);
        }
        if needs.gather.is_empty() {
            let (text, does) = if !needs.make.is_empty() {
                (format!("Make the parts for {title}"), Does::Bench)
            } else if needs.making > 0 {
                (format!("The bench is at work for {title}: {} to go", needs.making), Does::Bench)
            } else {
                (format!("{title} is ready: send it from the console"), Does::Orders)
            };
            return if boat { say(text, to(does)) } else { say(format!("{back}: {title} has all it wants"), deck) };
        }
        if boat && let Some(next) = self.next_aboard() {
            return Some(next);
        }
        let mut packs = self.carried();
        for (good, count) in self.pike().into_iter().flat_map(|craft| craft.hold.lines()) {
            packs.add(good, count);
        }
        let needs = supply.needs_of(&owed, &packs);
        if needs.gather.is_empty() {
            return say(format!("{back}: you have all for {title}"), deck);
        }
        if !boat && self.room(member) == 0 {
            let full = if flies { format!("The hold is full: bring her in by the {named}") } else { "Your pack is full: take it aboard".into() };
            return say(full, deck);
        }
        let list = |goods: &[(Good, u32)]| {
            let each: Vec<String> = goods.iter().map(|(good, count)| format!("{count} {}", good.title().to_lowercase())).collect();
            each.join(", ")
        };
        let (gel, ore): (Vec<_>, Vec<_>) = needs.gather.iter().partition(|(good, _)| *good == Good::Biogel);
        if ore.is_empty() {
            // Cutting is what calls them.
            let ground = self.nearest(member, &[Good::Copper]);
            return say(format!("Cut ore to call hunters and strike them: they leave {}", list(&gel)), ground);
        }
        // What this diver can get at, as they are.
        let got: Vec<(Good, u32)> = ore.iter().copied().filter(|(good, _)| self.nearest(member, &[*good]).is_some()).collect();
        if got.is_empty() {
            return self.next_deeper(member, &list(&ore), &ore);
        }
        let goods: Vec<Good> = got.iter().map(|(good, _)| *good).collect();
        let listed = list(&got);
        let ground = self.nearest(member, &goods);
        // From the boat they sail there; a swimmer is told so only when it is a
        // long way from them too.
        let from = if boat { home.pos } else { self.body(member) };
        let far = ground.map_or(0.0, |at| (at - from).ground().length());
        if far > SWIM && !flies {
            let place = ground.map_or("", |at| Zone::title_at(at.ground())).to_lowercase();
            // From the rig they go by the boat, if it has come.
            let tender = self.crafts.tender();
            let moored = tender.filter(|craft| boat && craft.id != home.id && craft.off(self.body(member)) < SWIM);
            if let Some(craft) = moored {
                let the = if place.starts_with("the ") { "" } else { "the " };
                return say(format!("Take the boat to {the}{place} for {listed}"), Some(craft.pos + vec3(0.0, 0.0, 30.0)));
            }
            let sails = boat && home.kind != CraftKind::Rig;
            let (go, by) = if sails { ("Sail", "") } else if boat || tender.is_none() { ("Swim", "") } else if rides { ("Ride", "") } else { ("Swim", " or sail") };
            return say(format!("{go}{by} to {}{place} for {listed}", if place.starts_with("the ") { "" } else { "the " }), ground);
        }
        let verb = if flies { "Cut" } else if boat || rides { "Dive for" } else { "Gather" };
        say(format!("{verb} {listed}"), ground)
    }

    /// What one aboard the large sub, or in a base with an uplink, sends up from there:
    /// a contract that has all it wants, or a request.
    fn next_to_send(&self, member: u8) -> Option<Next> {
        let place = self.supply_place(member);
        if place.sends() != Sends::Now {
            return None;
        }
        let supply = &self.supply;
        let (title, owed) = match current(supply) {
            Some(id) => (id.contract().title, supply.contracts.owed(id)),
            None => {
                let id = supply.request_in_hand().filter(|id| !id.request().goods().is_empty())?;
                (id.request().title, id.request().goods().to_vec())
            }
        };
        let ready = owed.iter().all(|(good, count)| supply.stores.count(*good) >= *count);
        let way = if place.uplink { "send it up from the uplink" } else { "send it up on the float" };
        ready.then(|| Next { text: format!("{title} is ready: {way}"), at: None })
    }

    /// The hunters a request wants yet, and the nearest place they live that
    /// this diver can go to.
    fn next_hunt(&self, member: u8, id: RequestId) -> Option<Next> {
        let (kind, count) = id.request().prey()?;
        let slain = self.supply.requests.get(id)?.slain;
        let more = if slain > 0 { "more " } else { "" };
        let prey = match count - slain.min(count) {
            1 if count == 1 => format!("the {}", kind.tag()),
            1 => format!("1 more {}", kind.tag()),
            left => format!("{left} {more}{}s", kind.tag()),
        };
        let at = (self.life).nearest_of(kind, self.body(member), self.goes_down(member), self.tick);
        Some(Next { text: format!("Strike {prey} {}: {}", haunt(kind), id.request().title), at })
    }

    /// The way to the next vessel once no contract stands before it: its
    /// price, and for the large sub water she can come down on.
    fn next_vessel(&self, member: u8, good: Good) -> Option<Next> {
        let supply = &self.supply;
        let name = good.title().to_uppercase();
        let boat = self.supply_place(member).uplink;
        let price = supply.price(good);
        if supply.credits < price {
            return self.next_sale(member, &format!("a {name}"), price);
        }
        let home = self.home_of(member);
        let deck = Some(home.pos + vec3(0.0, 0.0, 30.0));
        let say = |text: String, at: Option<Vec3>| Some(Next { text, at });
        if !boat {
            let up = if home.kind == CraftKind::Rig { "Climb up on the rig" } else { "Climb aboard" };
            return say(format!("{up}: you can pay for a {name}"), deck);
        }
        // Where the large one comes down is theirs to choose.
        if good == Good::Grampus {
            let water = self.deep_water(home);
            if !water.is_some_and(|at| (at - home.pos).ground().length() < LARGE_NEAR) {
                return say("Sail to deep, open water to order a GRAMPUS".into(), water);
            }
        }
        let what = if good == Good::Tender { "Order your first boat, a TENDER, from the console".into() } else { format!("Order the {name} from the console") };
        say(what, crate::lessons::station(home, Does::Orders, self.tick))
    }

    /// What to sell for something that costs more than the crew has.
    fn next_sale(&self, member: u8, what: &str, price: u32) -> Option<Next> {
        let supply = &self.supply;
        let home = self.home_of(member);
        let boat = self.crew.get(member).aboard() == Some(home.id);
        let purse = format!("{} of {price}", supply.credits);
        let spare = supply.stores.lines().any(|(good, _)| matches!(good.class(), Class::Raw | Class::Part));
        let (text, at) = if boat && spare {
            (format!("Sell what you can spare for {what}: {purse}"), crate::lessons::station(home, Does::Orders, self.tick))
        } else if boat || self.room(member) > 0 {
            let rich = self.pike().is_some() && self.nearest(member, &[Good::Cobalt]).is_some();
            let ore = if rich { Good::Cobalt } else { Good::Copper };
            (format!("Cut {} to sell for {what}: {purse}", ore.title().to_lowercase()), self.nearest(member, &[ore]))
        } else {
            (format!("Take it aboard to sell for {what}: {purse}"), Some(home.pos + vec3(0.0, 0.0, 30.0)))
        };
        Some(Next { text, at })
    }

    /// The way to ore that lies deeper than a diver's suit is good for: the
    /// sub that nobody flies, or a better suit.
    fn next_deeper(&self, member: u8, listed: &str, ore: &[(Good, u32)]) -> Option<Next> {
        let reaches = |craft: &&Craft| {
            let deep = craft.stats(&self.tuning).rated - 16.0;
            let fits = |node: &Node| ore.iter().any(|(good, _)| *good == Good::of_ore(node.ore())) && node.is_cut() && node.hold().z > 8.0 - deep;
            self.mining.near(craft.pos.ground(), 3000.0).any(|node| fits(&node))
        };
        let free = self.pike().filter(|craft| self.crew.pilot(craft.id).is_none()).filter(reaches);
        if let Some(craft) = free {
            return Some(Next { text: format!("Take the PIKE down for {listed}"), at: Some(craft.pos) });
        }
        let kit = &self.crew.get(member).kit;
        let suit = (Slot::Suit.gear().iter().copied()).find(|suit| kit.betters(*suit) && self.supply.sells(*suit));
        let Some(suit) = suit else {
            return Some(Next { text: format!("Go deeper for {listed}: a large sub gets there"), at: None });
        };
        let name = suit.title().to_lowercase();
        let price = self.supply.price(suit) + self.tuning.supply.drop.fee;
        if self.supply.credits < price {
            return self.next_sale(member, &format!("a {name}"), price);
        }
        let ore = ore.first().map_or("ore", |(good, _)| good.title()).to_lowercase();
        let at = crate::lessons::station(self.home_of(member), Does::Orders, self.tick);
        Some(Next { text: format!("Order a {name} to dive as deep as {ore} lies"), at })
    }

    /// What is worth a moment aboard before the next dive, once they have a
    /// sub: torpedoes for her, and a base of their own.
    fn next_aboard(&self) -> Option<Next> {
        let supply = &self.supply;
        let home = self.crafts.home();
        let have = |good: Good| supply.stores.count(good) > 0;
        if self.pike().is_some_and(|sub| sub.torpedoes < FEW) && !have(Good::Torpedo) && have(Good::Plate) && have(Good::Wire) {
            return Some(Next {
                text: "Make torpedoes for the PIKE at the bench".into(),
                at: crate::lessons::station(home, Does::Bench, self.tick),
            });
        }
        // What works for them while they do something else.
        if self.crafts.works.drills.is_empty() && self.has_part(Part::Extractor) {
            let ore = self.mining.near(home.pos.ground(), 700.0).filter(|node| node.ore() == Ore::Copper && node.is_cut() && deep_enough(node.pos()));
            let near = |node: &Node| (node.heart() - home.pos).length();
            return Some(Next {
                text: "Dive to ore, press {build} and set an extractor on it".into(),
                at: ore.min_by(|a, b| near(a).total_cmp(&near(b))).map(|node| node.heart()),
            });
        }
        if self.pike().is_some() && self.crafts.bases.is_empty() && FIRST_ROOMS.iter().all(|part| self.has_part(*part)) {
            return Some(Next { text: "Found a base: dive, press {build}, on nearly any ground".into(), at: self.good_ground() });
        }
        None
    }

    /// The nearest of the good places for a base that lie in the light, from the boat.
    pub(crate) fn good_ground(&self) -> Option<Vec3> {
        let from = self.crafts.home().pos.ground();
        let far = |site: &&Site| (site.ground - from).length();
        let site = SITES.iter().filter(|site| matches!(site.zone, Zone::Flats | Zone::Wall)).min_by(|a, b| far(a).total_cmp(&far(b)))?;
        Some(site.ground.at_height(floor_height(site.ground.x, site.ground.y) + 8.0))
    }

    /// The way to a part that only a base's fabricator makes: a base, one in it, and
    /// then the making.
    fn next_at_base(&self, member: u8, title: &str, good: Good) -> Option<Next> {
        let name = good.title().to_lowercase();
        let say = |text: String, at: Option<Vec3>| Some(Next { text, at });
        // The base with a fabricator, or else any.
        let bases = &self.crafts.bases;
        let has = |base: &&Base, part: Part| base.pieces.iter().any(|piece| piece.part == part);
        let base = bases.iter().find(|base| has(base, Part::Fabricator)).or(bases.first());
        let Some(base) = base else {
            return match self.lacks_for(&FIRST_ROOMS) {
                None => say("Found a base: dive, press {build}, on nearly any ground".into(), self.good_ground()),
                Some(text) => say(format!("{text} for a first base, for {title}"), self.ore_for(member, &FIRST_ROOMS)),
            };
        };
        let at = Some(base.frame.pos + vec3(0.0, 0.0, 14.0));
        if has(&base, Part::Fabricator) {
            return say(format!("Make the {name} at your base's fabricator"), at);
        }
        match self.lacks_for(&[Part::Fabricator]) {
            None => say("Set a fabricator in your base: {build} in a room".into(), at),
            Some(text) => say(format!("{text} for a base's fabricator"), self.ore_for(member, &[Part::Fabricator])),
        }
    }

    /// What one in a base does next about the contract in hand, if it is done there.
    fn next_in_base(&self, id: u32) -> Option<Next> {
        let contract = current(&self.supply)?;
        let needs = self.supply.needs(contract, &Stock::new());
        let good = made_at_base(&needs.make).filter(|_| needs.gather.is_empty())?;
        let base = self.crafts.base(id)?;
        let bench = base.pieces.iter().find(|piece| piece.part == Part::Fabricator);
        Some(match bench {
            Some(piece) => Next {
                text: format!("Make the {} at the fabricator", good.title().to_lowercase()),
                at: Some(base.frame.to_world(crate::base::build::place_of(piece.part, piece.cell, piece.side))),
            },
            None if self.has_part(Part::Fabricator) => Next { text: "Set a fabricator here: {build}, in a corner".into(), at: None },
            None => return None,
        })
    }

    /// What is to be gathered before some parts of a base can be set, in words: none
    /// when there is enough of all.
    fn lacks_for(&self, parts: &[Part]) -> Option<String> {
        let wants: Vec<(Good, u32)> = parts.iter().filter_map(|part| Good::of_part(*part)).map(|good| (good, 1)).collect();
        let lacks = self.supply.needs_of(&wants, &Stock::new()).gather;
        if lacks.is_empty() {
            return None;
        }
        let each: Vec<String> = lacks.iter().map(|(good, count)| format!("{count} {}", good.title().to_lowercase())).collect();
        Some(format!("Gather {}", each.join(", ")))
    }

    /// The nearest of what some parts of a base lack yet.
    fn ore_for(&self, member: u8, parts: &[Part]) -> Option<Vec3> {
        let wants: Vec<(Good, u32)> = parts.iter().filter_map(|part| Good::of_part(*part)).map(|good| (good, 1)).collect();
        let goods: Vec<Good> = self.supply.needs_of(&wants, &Stock::new()).gather.iter().map(|(good, _)| *good).collect();
        self.nearest(member, &goods)
    }

    /// How deep a diver goes as they are: by their suit, or by the sub they fly.
    fn goes_down(&self, member: u8) -> f32 {
        let diver = self.crew.get(member);
        let flown = diver.helm().and_then(|id| self.crafts.get(id));
        match flown.filter(|craft| matches!(craft.kind, CraftKind::Pike | CraftKind::Grampus | CraftKind::Walker)) {
            Some(craft) => craft.stats(&self.tuning).rated - 16.0,
            None => diver.kit.stats(&self.tuning.supply).depth,
        }
    }

    /// The nearest place a diver can take one of `goods` from, by the depth of
    /// their suit, or of the sub they fly, which cuts and cannot pick up: from
    /// where they are, or from the boat where they are aboard.
    fn nearest(&self, member: u8, goods: &[Good]) -> Option<Vec3> {
        let diver = self.crew.get(member);
        let sub = self.pike().filter(|craft| diver.helm() == Some(craft.id));
        let deep = self.goes_down(member);
        let from = self.body(member);
        let fits = |node: &Node| {
            goods.contains(&Good::of_ore(node.ore())) && node.hold().z > 8.0 - deep && (sub.is_none() || node.is_cut())
        };
        [300.0, 700.0, 1500.0, 3000.0].into_iter().find_map(|reach| {
            (self.mining.near(from.ground(), reach).filter(fits))
                .map(|node| node.hold())
                .min_by(|a, b| (*a - from).length().total_cmp(&(*b - from).length()))
        })
    }
}

/// What a first base is of.
const FIRST_ROOMS: [Part; 3] = [Part::Foundation, Part::Room, Part::Hatch];

/// The first of some goods to make that only a base's fabricator makes.
fn made_at_base(make: &[(Good, u32)]) -> Option<Good> {
    make.iter().map(|(good, _)| *good).find(|good| recipe_of(*good).is_some_and(|recipe| recipe.at_base))
}

/// So few torpedoes that it is time to make more.
const FEW: u32 = 4;

impl Node {
    /// Where a diver takes it from: kelp by the top of its stalk.
    pub fn hold(&self) -> Vec3 {
        self.heart() + vec3(0.0, 0.0, if self.ore() == Ore::Kelp { 32.0 } else { 0.0 })
    }
}

impl super::Kit {
    /// Whether a good is gear of a higher level than what is worn.
    pub fn betters(&self, good: Good) -> bool {
        let level = |slot: Slot| slot.gear().iter().position(|of| *of == good).map_or(0, |place| place + 1);
        Slot::of(good).is_some_and(|slot| level(slot) > self.worn.level(slot))
    }
}
