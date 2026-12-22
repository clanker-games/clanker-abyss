//! What stands between the crew and a contract, down to what is picked up
//! off the seabed: how much of each raw good is short, and the parts there is
//! enough in the stores to make. And what a diver is told to do next, to a
//! sub of the crew's own, to the large one, and on to the last contract: the
//! way is never a riddle.

use engine::prelude::*;

use super::contracts::ContractId;
use super::craft::recipe_of;
use super::gauges::current;
use super::gear::Slot;
use super::goods::{Class, Good};
use super::stock::Stock;
use super::Supply;
use crate::craft::{CraftKind, Does};
use crate::crew::At;
use crate::mining::Node;
use crate::seabed::{Ore, Zone};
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
        let mut has = self.stores.clone();
        for (good, count) in packs.lines() {
            has.add(good, count);
        }
        let mut coming = Stock::new();
        for job in &self.jobs {
            coming.add(job.good, recipe_of(job.good).map_or(0, |recipe| recipe.count));
        }
        let mut needs = Needs::default();
        for (good, owed) in self.contracts.owed(id) {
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
        let sum = |lines: &[(Good, u32)]| lines.iter().map(|(_, count)| count).sum::<u32>() as f32;
        let mut whole = Vec::new();
        for &(good, count) in id.contract().wants {
            take(good, count, &mut Stock::new(), &mut whole);
        }
        1.0 - sum(&self.needs(id, &Stock::new()).gather) / sum(&whole).max(1.0)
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

    /// Whether the crew has a sub of its own, or one is coming down.
    fn has_sub(&self) -> bool {
        self.crafts.list.iter().any(|craft| craft.kind != CraftKind::Tender)
            || self.supply.drops.iter().any(|drop| drop.vessel.is_some())
    }

    /// The same of the large one.
    fn has_large(&self) -> bool {
        self.crafts.list.iter().any(|craft| craft.kind == CraftKind::Grampus)
            || self.supply.drops.iter().any(|drop| drop.vessel == Some(Good::Grampus))
    }

    /// Water near the boat with room for the large sub to come down on.
    fn deep_water(&self) -> Option<Vec3> {
        let boat = self.crafts.home().pos.ground();
        (4..=22).flat_map(|ring| (0..16).map(move |way| (ring, way))).find_map(|(ring, way)| {
            let out = Vec2::from_angle(way as f32 * std::f32::consts::PI / 8.0) * (ring as f32 * 100.0);
            self.clear_water(boat + out, LARGE_ROOM).then(|| (boat + out).at_height(0.0))
        })
    }

    /// What a diver does next for the contract in hand, from the first one
    /// met to the last, and for the subs on the way. None before, after, and
    /// where they can do nothing about it.
    pub fn next_for(&self, member: u8) -> Option<Next> {
        let supply = &self.supply;
        if supply.contracts.met.is_empty() {
            return None;
        }
        // What they save for, and the last tier that is for it.
        let (goal, most) = match (self.has_sub(), self.has_large()) {
            (false, false) => (Some(Good::Pike), 2),
            (_, false) => (Some(Good::Grampus), 3),
            _ => (None, 5),
        };
        let diver = self.crew.get(member);
        let home = self.crafts.home();
        let boat = diver.aboard() == Some(home.id);
        // The pilot of a small sub gathers too, with its cutter and its hold.
        let flies = diver.helm().and_then(|id| self.crafts.get(id)).is_some_and(|craft| !craft.kind.walked());
        if !boat && !flies && diver.at != At::Water {
            return None;
        }
        let say = |text: String, at: Option<Vec3>| Some(Next { text, at });
        let to = |does: Does| crate::lessons::station(home, does, self.tick);
        let deck = Some(home.pos + vec3(0.0, 0.0, 30.0));
        // What they have paid for floats by the boat.
        let pod = (supply.drops.iter()).find(|drop| {
            drop.vessel.is_none() && drop.lands <= self.tick && (drop.at - home.pos.ground()).length() < POD_NEAR
        });
        if let Some(pod) = pod.filter(|pod| !flies && pod.hauled == 0) {
            let text = if pod.heavy() {
                "Swim to the pod and put a line on it with {use}"
            } else {
                "Fetch the pod: open it with {use}"
            };
            return say(text.into(), Some(pod.at.at_height(10.0)));
        }
        // Where the large one comes down is theirs to choose.
        if goal == Some(Good::Grampus) && supply.sells(Good::Grampus) && supply.credits >= Good::Grampus.about().price {
            if !boat {
                return say("Climb aboard: you can pay for a GRAMPUS".into(), deck);
            }
            let water = self.deep_water();
            let near = water.is_some_and(|at| (at - home.pos).ground().length() < LARGE_NEAR);
            return if near {
                say("Order the GRAMPUS from the console".into(), to(Does::Orders))
            } else {
                say("Sail to deep, open water to order a GRAMPUS".into(), water)
            };
        }
        // The sub is open: what is left is its price.
        let id = current(supply).filter(|id| id.contract().tier <= most);
        let Some(id) = id else {
            let sub = goal?;
            let price = sub.about().price;
            let title = sub.title().to_uppercase();
            let purse = format!("{} of {price}", supply.credits);
            let spare = supply.stores.lines().any(|(good, _)| matches!(good.class(), Class::Raw | Class::Part));
            if boat && spare {
                return say(format!("Sell what you can spare for a {title}: {purse}"), to(Does::Orders));
            }
            if boat || self.room(member) > 0 {
                // The best paid that they get at.
                let cobalt = self.nearest(member, &[Good::Cobalt]).filter(|_| sub == Good::Grampus);
                let ore = if cobalt.is_some() { "cobalt" } else { "copper" };
                let ground = cobalt.or_else(|| self.nearest(member, &[Good::Copper]));
                return say(format!("Cut {ore} to sell for a {title}: {purse}"), ground);
            }
            return say(format!("Take it aboard to sell for a {title}: {purse}"), deck);
        };
        let title = id.contract().title;
        let needs = supply.needs(id, &Stock::new());
        if needs.gather.is_empty() {
            let (text, does) = if !needs.make.is_empty() {
                (format!("Make the parts for {title}"), Does::Bench)
            } else if needs.making > 0 {
                (format!("The bench is at work for {title}: {} to go", needs.making), Does::Bench)
            } else {
                (format!("{title} is ready: send it from the console"), Does::Orders)
            };
            return if boat { say(text, to(does)) } else { say(format!("Climb aboard: {title} has all it wants"), deck) };
        }
        let needs = supply.needs(id, &self.carried());
        if needs.gather.is_empty() {
            return say(format!("Climb aboard: you have all for {title}"), deck);
        }
        if !boat && self.room(member) == 0 {
            let full = if flies { "The hold is full: take it to the boat" } else { "Your pack is full: take it aboard" };
            return say(full.into(), deck);
        }
        let goods: Vec<Good> = needs.gather.iter().map(|(good, _)| *good).filter(|good| *good != Good::Biogel).collect();
        let listed: Vec<String> = (needs.gather.iter())
            .map(|(good, count)| format!("{count} {}", good.title().to_lowercase()))
            .collect();
        let listed = listed.join(", ");
        if goods.is_empty() {
            return say(format!("Strike what hunts you: it leaves {listed}"), None);
        }
        let ground = self.nearest(member, &goods);
        if ground.is_none() {
            let place = if boat { to(Does::Orders) } else { deck };
            return say(format!("Order a deeper suit to get at {listed}"), place);
        }
        // From the boat they sail there; a swimmer is told so only when it is a
        // long way from them too.
        let from = if boat { home.pos } else { self.body(member) };
        let far = ground.map_or(0.0, |at| (at - from).ground().length());
        if far > SWIM {
            let place = ground.map_or("", |at| Zone::at(at.ground()).title()).to_lowercase();
            let (go, by) = if boat { ("Sail", "") } else { ("Swim", " or sail") };
            return say(format!("{go}{by} to {}{place} for {listed}", if place.starts_with("the ") { "" } else { "the " }), ground);
        }
        say(format!("{} {listed}", if boat { "Dive for" } else { "Gather" }), ground)
    }

    /// The nearest place a diver's suit, or the sub they fly, lets them take
    /// one of `goods` from:
    /// from where they swim, or from the boat where they are aboard.
    fn nearest(&self, member: u8, goods: &[Good]) -> Option<Vec3> {
        let diver = self.crew.get(member);
        let flown = diver.helm().and_then(|id| self.crafts.get(id)).filter(|craft| !craft.kind.walked());
        let deep = flown.map_or_else(
            || diver.kit.stats(&self.tuning.supply).depth,
            |craft| craft.stats(&self.tuning).rated,
        );
        let from = self.body(member);
        let fits = |node: &Node| goods.contains(&Good::of_ore(node.ore())) && node.hold().z > 8.0 - deep;
        [300.0, 700.0, 1500.0, 3000.0].into_iter().find_map(|reach| {
            (self.mining.near(from.ground(), reach).filter(fits))
                .map(|node| node.hold())
                .min_by(|a, b| (*a - from).length().total_cmp(&(*b - from).length()))
        })
    }
}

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
