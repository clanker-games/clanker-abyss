//! From the deck of the rig to the first boat and the first PIKE, played whole in the real sea
//! by hands made of code, alone and as a crew of four: they gather what the
//! open contracts want, sail to where the kelp is, make parts, send, order,
//! fetch and wear, strike back, and sell what is spare. Everything they do is
//! an input. They read a page about as long as a person does and turn no
//! faster than a wrist, but they never wonder what to do, so a new player
//! takes longer: what is held here is the order of things, that nothing
//! stops, and how long each part is.
//! `cargo test first_sub:: -- --nocapture` prints the evening.

use abyss::craft::{CraftKind, Does};
use abyss::crew::{At, Prompt};
use abyss::hud::shown_len;
use abyss::lessons::line;
use abyss::life::Mood;
use abyss::mining::Node;
use abyss::seabed::floor_height;
use abyss::supply::SupplyEvent;
use abyss::supply::contracts::{CONTRACTS, ContractId};
use abyss::supply::craft::recipe_of;
use abyss::supply::gear::Slot;
use abyss::supply::goods::{Class, Good};
use abyss::supply::screens::{Page, Press, Shelf, View, widgets};
use abyss::supply::stock::Stock;
use abyss::ways::{heading_tilt, wrapped};
use abyss::{Event, FIRE, MINE, TABLET, Tuning, USE, World, rig};
use engine::prelude::*;

use crate::pilot;

/// The steps a person looks at a page before they press, and after a press.
const READ: u32 = 150;
const THINK: u32 = 45;

/// How far from the boat they swim for a good, before they sail, and from the rig, before
/// they have a boat.
const SWIM: f32 = 520.0;
const SWIM_FROM_THE_RIG: f32 = 900.0;

/// What one hand has in mind: nothing the game knows of.
#[derive(Clone, Default)]
struct Hand {
    /// The step it next presses at.
    wait: u32,
    open: bool,
    stuck: u32,
    climbs: u32,
    side: bool,
    /// The spot it is at, and since when, and those it gave up on.
    spot: Option<u32>,
    since: u32,
    left: Vec<u32>,
    /// On its way home, or up for air.
    home: bool,
    up: bool,
    /// What it did with its time, in steps.
    spent: [u32; Doing::ALL.len()],
}

#[derive(Clone, Copy, PartialEq)]
enum Doing {
    Swim,
    Cut,
    Breathe,
    Fight,
    Home,
    Page,
    Deck,
    Sail,
}

impl Doing {
    const ALL: [(Doing, &'static str); 8] = [
        (Doing::Swim, "swims"),
        (Doing::Cut, "cuts"),
        (Doing::Breathe, "breathes"),
        (Doing::Fight, "fights"),
        (Doing::Home, "swims home"),
        (Doing::Page, "at pages"),
        (Doing::Deck, "on deck"),
        (Doing::Sail, "at the helm"),
    ];
}

/// A thing to do at a page.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Chore {
    at: Option<Does>,
    page: Page,
    press: Press,
}

struct Evening {
    world: World,
    hands: Vec<Hand>,
    log: Vec<(u32, String)>,
    /// The lesson that shows, and how long each has shown.
    asks: Vec<(Option<String>, u32)>,
    /// The longest time with nothing new, and what it was before.
    last: u32,
    dull: (u32, String),
    sold: u32,
}

/// What a player buys on the way, for each of the crew, in order, once open.
const WANTS: [Good; 5] = [Good::SteelTank, Good::Satchel, Good::RibbedSuit, Good::Cutter, Good::Fins];

impl Evening {
    fn new(players: usize) -> Evening {
        let seed = std::env::var("EVENING").ok().and_then(|seed| seed.parse().ok()).unwrap_or(1);
        Evening {
            world: World::new(seed, Tuning::default()),
            hands: vec![Hand::default(); players],
            log: Vec::new(),
            asks: Vec::new(),
            last: 0,
            dull: (0, String::new()),
            sold: 0,
        }
    }

    fn mark(&mut self, what: String) {
        let wait = self.world.tick - self.last;
        if wait > self.dull.0 {
            self.dull = (wait, what.clone());
        }
        self.last = self.world.tick;
        self.log.push((self.world.tick, what));
    }

    fn members(&self) -> impl Iterator<Item = u8> + use<> {
        1..=self.hands.len() as u8
    }

    /// The raw goods the open contracts want yet, in the order they stand,
    /// less what the stores and `packs` hold and what is being made.
    fn short(&self) -> Vec<(Good, u32)> {
        let supply = &self.world.supply;
        let mut has = supply.stores.clone();
        for diver in self.world.crew.divers.iter().filter(|diver| diver.here()) {
            for (good, count) in diver.kit.pack.lines() {
                has.add(good, count);
            }
        }
        for job in &supply.jobs {
            has.add(job.good, recipe_of(job.good).map_or(1, |recipe| recipe.count));
        }
        let mut short: Vec<(Good, u32)> = Vec::new();
        let mut want = |good: Good, count: u32, has: &mut Stock| {
            let held = has.count(good).min(count);
            has.take(good, held);
            let count = count - held;
            let from = match recipe_of(good) {
                Some(recipe) => recipe.from.iter().map(|&(part, each)| (part, each * count)).collect(),
                None => vec![(good, count)],
            };
            for (raw, count) in from {
                let held = if raw == good { 0 } else { has.count(raw).min(count) };
                has.take(raw, held);
                if count > held {
                    match short.iter_mut().find(|(good, _)| *good == raw) {
                        Some(line) => line.1 += count - held,
                        None => short.push((raw, count - held)),
                    }
                }
            }
        };
        for contract in CONTRACTS.iter().filter(|contract| contract.tier <= 2 && supply.contracts.is_open(contract.id)) {
            for (good, count) in supply.contracts.owed(contract.id) {
                want(good, count, &mut has);
            }
        }
        short
    }

    /// Whether the crew saves for the sub.
    fn saving(&self) -> bool {
        self.world.supply.contracts.opened(Good::Pike) && !self.has_pike()
    }

    fn has_pike(&self) -> bool {
        self.world.supply.drops.iter().any(|drop| drop.vessel == Some(Good::Pike))
            || self.world.crafts.list.iter().any(|craft| craft.kind == CraftKind::Pike)
    }

    /// What there is to do at a page for a diver aboard.
    fn chore(&self, member: u8) -> Option<Chore> {
        let supply = &self.world.supply;
        let kit = &self.world.crew.get(member).kit;
        let place = self.world.supply_place(member);
        let level = |good: Good| {
            let slot = Slot::of(good).expect("gear");
            kit.worn.at(slot).map_or(0, |worn| worn.about().price)
        };
        let better = (supply.stores.lines().chain(kit.pack.lines()))
            .map(|(good, _)| good)
            .find(|good| Slot::of(*good).is_some() && good.about().price > level(*good));
        if let Some(good) = better {
            let stored = supply.stores.count(good) > 0;
            let press = if stored { Press::Stored(good) } else { Press::Packed(good) };
            return Some(Chore { at: None, page: Page::Pack, press });
        }
        let orders = |page, press| Some(Chore { at: Some(Does::Orders), page, press });
        // The first aboard has the console and the bench.
        let first = self.members().find(|&other| matches!(self.world.crew.get(other).at, At::Deck { .. }));
        if first != Some(member) {
            return None;
        }
        for contract in CONTRACTS.iter().filter(|contract| contract.tier <= 2 && supply.contracts.is_open(contract.id)) {
            let owed = supply.contracts.owed(contract.id);
            if owed.iter().all(|&(good, count)| supply.stores.count(good) >= count) {
                return orders(Page::Contracts, Press::Send(contract.id));
            }
        }
        // Parts for the contracts, at one press each.
        for contract in CONTRACTS.iter().filter(|contract| contract.tier <= 2 && supply.contracts.is_open(contract.id)) {
            let make = supply.needs(contract.id, &Stock::new()).make;
            if make.iter().any(|(good, _)| supply.plan(*good, kit, &place).is_ok()) {
                return orders(Page::Contracts, Press::Parts(contract.id));
            }
        }
        if !supply.jobs.is_empty() {
            return None;
        }
        // The sub, or gear for each on the way to it.
        let fee = self.world.tuning.supply.drop.fee;
        let buy = |good: Good| {
            let screen = &kit.screen;
            // What they had put in for another plan goes out of it first.
            match screen.basket.lines().find(|&(other, count)| other != good || count > 1) {
                Some((stale, _)) => Press::Unbuy(stale),
                None if screen.basket.count(good) > 0 => Press::Launch,
                None => Press::Buy(good),
            }
        };
        // The boat before all else.
        if supply.sells(Good::Tender) {
            if supply.credits >= Good::Tender.about().price {
                return orders(Page::Orders, buy(Good::Tender));
            }
            let spare = supply.stores.lines().map(|(good, _)| good).find(|good| good.class() == Class::Raw);
            return spare.and_then(|good| orders(Page::Orders, Press::Sell(good)));
        }
        if self.saving() && supply.credits >= Good::Pike.about().price {
            return orders(Page::Orders, buy(Good::Pike));
        }
        if !self.saving() && !self.has_pike() {
            for good in WANTS.into_iter().filter(|good| supply.sells(*good)) {
                let slot = Slot::of(good).expect("gear");
                let coming: u32 = supply.drops.iter().map(|drop| drop.goods.count(good)).sum::<u32>()
                    + supply.stores.count(good)
                    + self.world.crew.divers.iter().map(|diver| diver.kit.pack.count(good)).sum::<u32>();
                let worn = |member: u8| self.world.crew.get(member).kit.worn.at(slot).is_some();
                let lack = self.members().filter(|&member| !worn(member)).count() as u32;
                if lack > coming && supply.credits >= good.about().price + fee {
                    return orders(Page::Orders, buy(good));
                }
            }
        }
        // What no contract wants is sold for the sub.
        if self.saving() && self.short().iter().all(|(good, _)| !self.lives(*good)) {
            let spare = supply.stores.lines().map(|(good, _)| good).find(|good| good.class() == Class::Raw);
            if let Some(good) = spare {
                return orders(Page::Orders, Press::Sell(good));
            }
        }
        None
    }

    /// Whether some of the crew has the gear for where a good lies.
    fn lives(&self, good: Good) -> bool {
        good != Good::Biogel || self.world.crew.here().iter().any(|&member| self.world.crew.get(member).kit.worn.at(Slot::Suit).is_some())
    }

    /// One step of a hand.
    fn act(&mut self, member: u8) -> Input {
        let mut hand = std::mem::take(&mut self.hands[usize::from(member) - 1]);
        let (input, doing) = self.think(member, &mut hand);
        hand.spent[doing as usize] += 1;
        self.hands[usize::from(member) - 1] = hand;
        input
    }

    fn look(&self, member: u8, at: Vec3) -> ((i16, i16), f32) {
        let (heading, tilt) = self.world.view_of(member);
        let (want, down) = heading_tilt(at - self.world.body(member));
        let (turn, tip) = (wrapped(want - heading), down - tilt);
        let counts = |by: f32| (by * 0.3 / self.world.tuning.diver.sensitivity).clamp(-40.0, 40.0) as i16;
        ((counts(turn), counts(tip)), turn.abs().max(tip.abs()))
    }

    fn think(&self, member: u8, hand: &mut Hand) -> (Input, Doing) {
        let world = &self.world;
        let diver = world.crew.get(member);
        let tap = world.tick.is_multiple_of(10);
        if !diver.here() || !diver.awake() {
            return (Input { up: diver.seat.is_none(), ..Input::NONE }, Doing::Deck);
        }
        if diver.kit.screen.is_open() {
            return (self.page(member, hand), Doing::Page);
        }
        hand.open = false;
        match diver.at {
            At::Water | At::Ashore => self.water(member, hand, tap),
            At::Helm { .. } => (self.helm(hand, tap), Doing::Sail),
            _ => self.deck(member, hand, tap),
        }
    }

    /// The mouse on an open page.
    fn page(&self, member: u8, hand: &mut Hand) -> Input {
        let world = &self.world;
        let kit = &world.crew.get(member).kit;
        if !hand.open {
            (hand.open, hand.wait) = (true, world.tick + READ);
        }
        if world.tick < hand.wait {
            return Input::NONE;
        }
        let place = world.supply_place(member);
        let view = View { supply: &world.supply, kit, place: &place, tuning: &world.tuning.supply };
        let close = Input::NONE.holding(TABLET);
        let Some(chore) = self.chore(member) else {
            hand.wait = world.tick + 4;
            return close;
        };
        // To the page, the tier or the shelf of it, then to the thing.
        let all = widgets(&kit.screen, &view);
        let mut want = chore.press;
        if kit.screen.page != Some(chore.page) {
            let near = [Some(Page::Contracts), Some(Page::Orders)];
            if !(near.contains(&kit.screen.page) && near.contains(&Some(chore.page))) {
                hand.wait = world.tick + 4;
                return close;
            }
            want = Press::Page(chore.page);
        } else if !all.iter().any(|widget| widget.press == want) {
            want = match want {
                Press::Send(id) | Press::Parts(id) => Press::Tier(id.contract().tier),
                Press::Buy(good) => Press::Shelf(Shelf::Of(good.class())),
                Press::Sell(_) => Press::Shelf(Shelf::Sell),
                other => panic!("{other:?} is not on its page"),
            };
        }
        let on = all.iter().find(|widget| widget.press == want).unwrap_or_else(|| panic!("no {want:?}"));
        let go = on.rect.center() - kit.screen.cursor;
        if go.length() < 4.0 {
            assert!(on.live, "{want:?} does nothing now");
            hand.wait = world.tick + if matches!(want, Press::Sell(_)) { 8 } else { THINK };
            return Input::NONE.holding(FIRE);
        }
        let count = |by: f32| (by * 0.3 / world.tuning.supply.cursor).clamp(-20.0, 20.0) as i16;
        let least = |by: f32| if count(by) == 0 && by.abs() > 1.0 { by.signum() as i16 } else { count(by) };
        Input { look: (least(go.x), least(go.y)), ..Input::NONE }
    }

    /// Whether a diver's suit is good for where a node is held.
    fn reaches(&self, member: u8, node: &Node) -> bool {
        let deep = self.world.crew.get(member).kit.stats(&self.world.tuning.supply).depth;
        node.hold().z > 8.0 - deep
    }

    /// Where the crew sails to next, when none of what is short is within
    /// `reach` of the boat: where there is much of the first that is.
    fn course(&self, reach: f32) -> Option<Vec2> {
        let world = &self.world;
        world.crafts.tender()?;
        let home = world.crafts.home().pos.ground();
        let of = |good: Good| {
            let all = world.mining.near(home, 2600.0);
            all.filter(move |node| Good::of_ore(node.ore()) == good && self.reaches(1, node))
        };
        let off = |at: Vec2| (at - home).length();
        let wants = self.wants();
        let near = wants.iter().any(|good| of(*good).filter(|node| off(node.pos().ground()) < reach).count() > 5);
        let good = *wants.first().filter(|_| !near)?;
        let rich = |at: Vec2| {
            let all = world.mining.near(at, 260.0);
            all.filter(|node| Good::of_ore(node.ore()) == good && self.reaches(1, node)).count()
        };
        // Where the boat has water under it, and where there is less when all that
        // was rich is cut.
        let least = if good == Good::Scrap { [4, 2] } else { [10, 4] };
        least.into_iter().find_map(|least| {
            let mut best: Option<(Vec2, f32)> = None;
            for at in of(good).map(|node| node.pos().ground()) {
                if best.is_none_or(|(_, far)| off(at) < far) && rich(at) >= least {
                    best = Some((at, off(at)));
                }
            }
            best.map(|(at, _)| at)
        })
    }

    fn helm(&self, hand: &mut Hand, tap: bool) -> Input {
        let home = self.world.crafts.home();
        // Held by a shore, with what they came for near: they swim from here.
        hand.stuck = if home.vel.length() < 5.0 { hand.stuck + 1 } else { 0 };
        if hand.stuck > 400 && self.course(SWIM - 40.0).is_none() {
            return if tap { Input::NONE.holding(USE) } else { Input::NONE };
        }
        let to = self.course(160.0).filter(|to| (*to - home.pos.ground()).length() > 90.0);
        let Some(to) = to else {
            return if tap && home.vel.length() < 12.0 { Input::NONE.holding(USE) } else { Input::NONE };
        };
        // Out of the rig's drydock by its mouth.
        let mouth = (rig::AT + rig::DOCK).ground() - vec2(0.0, 420.0);
        let docked = (home.pos.ground() - (rig::AT + rig::DOCK).ground()).x.abs() < 60.0 && home.pos.y > mouth.y + 100.0 && home.pos.y < rig::AT.y + 280.0;
        let to = if docked { mouth } else { to };
        let way = to - home.pos.ground();
        let turn = wrapped(trig::atan2(way.y, way.x) - home.heading);
        // The rudder bites only under way, so it slows to turn, and never
        // sails round and round a place.
        let up = turn.abs() < 0.5 || home.vel.length() < 45.0;
        Input { up, left: turn < -0.05, right: turn > 0.05, ..Input::NONE }
    }

    fn deck(&self, member: u8, hand: &mut Hand, tap: bool) -> (Input, Doing) {
        let world = &self.world;
        let diver = world.crew.get(member);
        let home = world.home_of(member);
        (hand.home, hand.up, hand.spot) = (false, false, None);
        let press = |act: Act| if tap { Input::NONE.holding(act) } else { Input::NONE };
        // Off the rig for good once they have a boat, which lies in its drydock.
        if home.kind == CraftKind::Rig && let Some(boat) = world.crafts.tender() {
            if world.prompt(member) == Some(Prompt::Climb { craft: boat.id }) {
                return (press(USE), Doing::Deck);
            }
            let ladder = (boat.pose(world.tick).to_world(vec3(-20.0, -29.0, 0.0)) - rig::AT).ground();
            if !rig::in_dock(boat.pos) {
                return (self.walk(member, vec2(-160.0, -7.0)), Doing::Deck);
            }
            let by = vec2(4.0, if ladder.y > -48.0 && ladder.y < -18.0 { -48.0 } else { ladder.y });
            if (diver.pos.ground() - by).length() < 5.0 {
                let (look, _) = self.look(member, rig::AT + ladder.at_height(16.0));
                return (Input { look, ..Input::NONE }, Doing::Deck);
            }
            return (self.walk(member, by), Doing::Deck);
        }
        let station = |does: Does| {
            home.kind.stations().iter().find(|station| station.does == does).expect("the station").to.ground()
        };
        if let Some(chore) = self.chore(member) {
            return match chore.at {
                None => (press(TABLET), Doing::Deck),
                Some(does) => {
                    let to = station(does);
                    let at = matches!(
                        (does, world.prompt(member)),
                        (Does::Orders, Some(Prompt::Orders))
                    );
                    if at && (to - diver.pos.ground()).length() < 5.0 {
                        (press(USE), Doing::Deck)
                    } else {
                        (self.walk(member, to), Doing::Deck)
                    }
                }
            };
        }
        // To sea, when what they want is far, with everyone aboard.
        let aboard = self.members().all(|member| world.crew.get(member).aboard() == Some(home.id));
        if home.vel.length() > 4.0 || (self.course(SWIM - 40.0).is_some() && world.supply.drops.is_empty()) {
            let first = member == 1;
            let to = station(Does::Helm);
            if first && aboard && matches!(world.prompt(member), Some(Prompt::Helm { .. })) {
                return (press(USE), Doing::Sail);
            }
            return (if first { self.walk(member, to) } else { Input::NONE }, Doing::Sail);
        }
        let gear = diver.gear(&world.tuning);
        if diver.air < gear.air || diver.health < gear.health * 9 / 10 {
            return (Input::NONE, Doing::Deck);
        }
        // Aft by the steps, and in, where there is a reason to.
        let pod = world.supply.drops.iter().any(|drop| drop.lands <= world.tick && drop.vessel.is_none());
        let sub = world.crafts.list.iter().any(|craft| craft.kind == CraftKind::Pike);
        if !pod && !sub && !self.work(member) {
            return (Input::NONE, Doing::Deck);
        }
        let to = if home.kind == CraftKind::Rig {
            if diver.pos.x > -118.0 { vec2(-122.0, -7.0) } else { vec2(-160.0, -7.0) }
        } else if diver.pos.y.abs() > 4.0 && diver.pos.x > -94.0 { vec2(-84.0, 0.0) } else { vec2(-140.0, 0.0) };
        (self.walk(member, to), Doing::Deck)
    }

    /// Walk on the deck, clear of the wheelhouse and its door.
    fn walk(&self, member: u8, to: Vec2) -> Input {
        let diver = self.world.crew.get(member);
        let at = diver.pos.ground();
        // On the rig by the way round what stands there.
        let rig = diver.aboard() == Some(self.world.crafts.rig().id);
        // By the middle of the deck, through the door.
        let inside = |at: Vec2| at.x > 3.0;
        let to = if rig {
            pilot::on_foot(at, to)
        } else if at.x < -62.0 && to.x > -62.0 {
            // Up the steps from the stern, by their middle.
            vec2(if at.y.abs() > 3.0 { at.x } else { -50.0 }, 0.0)
        } else if inside(at) != inside(to) {
            vec2(if at.y.abs() > 3.0 { at.x } else if inside(at) { -3.0 } else { 12.0 }, 0.0)
        } else if (at - to).length() > 30.0 && at.y.abs() > 4.0 && (at.x - to.x).abs() > 20.0 {
            vec2(at.x + (to.x - at.x).signum() * 6.0, 0.0)
        } else {
            to
        };
        let go = to - at;
        let turn = wrapped(trig::atan2(go.y, go.x) - diver.heading);
        let count = (turn * 0.3 / self.world.tuning.diver.sensitivity).clamp(-40.0, 40.0) as i16;
        Input { up: turn.abs() < 0.3 && go.length() > 2.0, look: (count, 0), ..Input::NONE }
    }

    /// What this diver would go in for: a good that is short, or anything
    /// that sells while they save for the sub.
    fn wants(&self) -> Vec<Good> {
        let mut goods: Vec<Good> = self.short().iter().map(|(good, _)| *good).collect();
        goods.retain(|good| *good != Good::Biogel);
        if goods.is_empty() && self.saving() {
            goods = vec![Good::Copper];
        }
        goods
    }

    fn node(&self, member: u8, hand: &Hand) -> Option<Node> {
        let world = &self.world;
        let body = world.body(member);
        let home = world.crafts.home().pos.ground();
        let wants = self.wants();
        let taken = |spot: u32| {
            self.members().any(|other| other != member && self.hands[usize::from(other) - 1].spot == Some(spot))
        };
        let far = |node: &Node| (node.heart() - body).length();
        (world.mining.near(home, if world.crafts.tender().is_some() { SWIM } else { SWIM_FROM_THE_RIG }))
            .filter(|node| wants.contains(&Good::of_ore(node.ore())))
            .filter(|node| !hand.left.contains(&node.spot) && !taken(node.spot) && self.reaches(member, node))
            .min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    fn work(&self, member: u8) -> bool {
        self.node(member, &self.hands[usize::from(member) - 1]).is_some()
    }

    fn water(&self, member: u8, hand: &mut Hand, tap: bool) -> (Input, Doing) {
        let world = &self.world;
        let diver = world.crew.get(member);
        let gear = diver.gear(&world.tuning);
        let body = world.body(member);
        let press = |act: Act| if tap { Input::NONE.holding(act) } else { Input::NONE };
        // Air first.
        let rise = -body.z / 30.0 * 60.0;
        if (diver.air as f32) < rise + 600.0 {
            hand.up = true;
        }
        if hand.up {
            hand.up = diver.air < gear.air * 9 / 10;
            // Out from under the boat, if its hull is what is over them.
            let under = body.z < -8.0 && diver.vel.length() < 8.0;
            hand.climbs = if under { 90 } else { hand.climbs.saturating_sub(1) };
            return (Input { a: true, up: hand.climbs > 0, ..Input::NONE }, Doing::Breathe);
        }
        // A mate who is out, a pod, a sub of their own.
        match world.prompt(member) {
            Some(Prompt::Revive { .. }) => return (press(USE), Doing::Fight),
            Some(Prompt::Board { .. }) => return (press(USE), Doing::Swim),
            Some(Prompt::Pod) if diver.kit.pack.lines().count() == 0 || world.room(member) > 3 => {
                return (press(USE), Doing::Swim);
            }
            _ => {}
        }
        let near = (world.life.creatures.iter())
            .filter(|creature| creature.kind.hunts() && creature.mood != Mood::Roam)
            .map(|creature| (creature.pos, (creature.pos - body).length()))
            .filter(|(_, far)| *far < 70.0)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((at, far)) = near {
            let (look, _) = self.look(member, at);
            let input = if far < 24.0 { Input::NONE.holding(FIRE) } else { Input::NONE };
            return (Input { look, ..input }, Doing::Fight);
        }
        if let Some(sub) = world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Pike)
            && member == 1
        {
            return (self.swim(member, hand, sub.pos + vec3(0.0, 0.0, -4.0)), Doing::Swim);
        }
        let full = world.room(member) == 0;
        if world.room(member) > 2 {
            let loot = (world.supply.hands.loot.iter())
                .map(|loot| loot.at)
                .filter(|at| (*at - body).length() < 160.0)
                .min_by(|a, b| (*a - body).length().total_cmp(&(*b - body).length()));
            if let Some(at) = loot {
                return (self.swim(member, hand, at), Doing::Swim);
            }
        }
        let pods = world.supply.drops.iter().filter(|drop| drop.lands <= world.tick && drop.vessel.is_none());
        if let Some(pod) = pods.map(|drop| drop.at.at_height(-6.0)).next().filter(|_| world.room(member) > 3) {
            return (self.swim(member, hand, pod), Doing::Swim);
        }
        if full || hand.home || diver.health < gear.health * 2 / 5 || self.node(member, hand).is_none() {
            hand.home = true;
            hand.spot = None;
            if matches!(world.prompt(member), Some(Prompt::Climb { .. })) {
                return (press(USE), Doing::Home);
            }
            let boat = world.crafts.tender().filter(|boat| !rig::in_dock(boat.pos));
            let stern = boat.map_or(rig::AT + vec3(-138.0, -24.0, -5.0), |boat| boat.pose(world.tick).to_world(vec3(-119.0, 0.0, -5.0)));
            return (self.swim(member, hand, stern), Doing::Home);
        }
        let Some(node) = self.node(member, hand) else {
            return (Input::NONE, Doing::Swim);
        };
        if hand.spot != Some(node.spot) {
            (hand.spot, hand.since) = (Some(node.spot), world.tick);
        }
        if world.tick - hand.since > 60 * 40 {
            hand.left.push(node.spot);
        }
        let heart = node.hold();
        if node.is_cut() {
            let cutter = world.cutter(member);
            let aimed = cutter.and_then(|cutter| world.mining.target(&cutter, &world.tuning.laser));
            if aimed.is_some_and(|aimed| aimed.spot == node.spot) {
                let (look, _) = self.look(member, heart);
                return (Input { look, ..Input::NONE.holding(MINE) }, Doing::Cut);
            }
        } else if world.prompt(member) == Some(Prompt::Take { spot: node.spot, ore: node.ore() }) {
            return (press(USE), Doing::Cut);
        }
        // Along the surface while it is far, to breathe on the way.
        let to = if (heart - body).ground().length() > 160.0 { heart.ground().at_height(-14.0) } else { heart };
        (self.swim(member, hand, to), Doing::Swim)
    }

    fn swim(&self, member: u8, hand: &mut Hand, to: Vec3) -> Input {
        let diver = self.world.crew.get(member);
        let (look, off) = self.look(member, to);
        let up = hand.climbs > 0;
        hand.climbs = hand.climbs.saturating_sub(1);
        hand.stuck = if diver.vel.length() < 14.0 { hand.stuck + 1 } else { 0 };
        if hand.stuck > 30 {
            (hand.stuck, hand.climbs, hand.side) = (0, 80, !hand.side);
        }
        // Round the shore of the cay.
        let ahead = diver.pos.ground() + Vec2::from_angle(diver.heading) * 24.0;
        let shore = floor_height(ahead.x, ahead.y) > -12.0;
        Input {
            up: off < 1.0,
            a: up,
            left: (up || shore) && hand.side,
            right: (up || shore) && !hand.side,
            look,
            ..Input::NONE
        }
    }

    /// Play until somebody sits in a PIKE. The minutes it took.
    fn play(&mut self, most: u32) -> f32 {
        let mut events = Vec::new();
        loop {
            let mut inputs = vec![Input::NONE; World::PLAYERS as usize];
            for member in self.members() {
                inputs[usize::from(member) - 1] = self.act(member);
            }
            events.clear();
            self.world.step_players(&inputs, &mut events);
            for event in &events {
                let Event::Supply { what, .. } = event else { continue };
                match what {
                    SupplyEvent::ContractMet { contract, .. } => {
                        self.mark(format!("{} met, {} credits", contract.contract().title, self.world.supply.credits));
                    }
                    SupplyEvent::Wore { good, by } => self.mark(format!("{by} wears {}", good.title())),
                    SupplyEvent::Arrived { good, .. } => self.mark(format!("the {} is here", good.title())),
                    SupplyEvent::Sold { credits, .. } => self.sold += credits,
                    _ => {}
                }
            }
            // What the first of them is told, as a kind of line: no numbers.
            // A page speaks for itself, and one who is out cold is told that.
            let first = self.world.crew.get(1);
            let paged = first.kit.screen.is_open() || first.out > 0;
            let now = line(&self.world, 1).map(|(text, _, _)| {
                let words: Vec<&str> = text.split(' ').filter(|word| !word.contains(|c: char| c.is_ascii_digit())).collect();
                words.join(" ")
            });
            let now = if paged { self.asks.last().and_then(|(name, _)| name.clone()) } else { now };
            for member in self.members() {
                if let Some((text, _, _)) = line(&self.world, member) {
                    let long = shown_len(&text) + 6;
                    assert!(long <= 78, "{long} glyphs: {text}");
                }
            }
            if self.asks.last().is_none_or(|(name, _)| *name != now) {
                self.asks.push((now, 0));
            }
            self.asks.last_mut().expect("one").1 += 1;
            let minutes = self.world.tick as f32 / 3600.0;
            let pike = self.world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Pike);
            if pike.is_some_and(|craft| self.world.crew.pilot(craft.id).is_some()) {
                self.mark("aboard the Pike".into());
                return minutes;
            }
            if self.world.tick > most * 3600 {
                eprintln!("{}", self.told());
                for member in self.members() {
                    let diver = self.world.crew.get(member);
                    let hand = &self.hands[usize::from(member) - 1];
                    eprintln!("home {} up {} spot {:?} node {:?} prompt {:?} vel {:?}", hand.home, hand.up, hand.spot, self.node(member, hand), self.world.prompt(member), diver.vel);
                    eprintln!("{member}: {:?} {:?} air {} pack {:?}", diver.at, diver.pos, diver.air, diver.kit.pack);
                }
                eprintln!("loot {:?} drops {:?}", self.world.supply.hands.loot, self.world.supply.drops);
                panic!("no sub in {most} minutes: short {:?}, stores {:?}, credits {}, course {:?}, boat {:?}, chore {:?}",
                    self.short(), self.world.supply.stores, self.world.supply.credits, self.course(SWIM), self.world.crafts.home().pos, self.chore(1));
            }
        }
    }

    /// Seconds the first of them was told nothing, before the sub.
    fn silent(&self) -> u32 {
        self.asks.iter().filter(|(told, _)| told.is_none()).map(|(_, steps)| steps).sum::<u32>() / 60
    }

    fn told(&self) -> String {
        let time = |tick: u32| format!("{:>5.1}", tick as f32 / 3600.0);
        let mut lines: Vec<String> = self.log.iter().map(|(tick, line)| format!("{} min  {line}", time(*tick))).collect();
        lines.push(format!("longest without news {} min, before: {}", time(self.dull.0), self.dull.1));
        lines.push(format!("sold for {}, {} killed, {} cold, {} cut or taken", self.sold, self.world.kills, self.world.losses, self.world.mined));
        for (at, hand) in self.hands.iter().enumerate() {
            let spent: Vec<String> = (Doing::ALL.iter())
                .map(|(doing, name)| format!("{name} {}", time(hand.spent[*doing as usize]).trim()))
                .collect();
            lines.push(format!("diver {}: {}", at + 1, spent.join(", ")));
        }
        let mut at = 0;
        for (name, steps) in &self.asks {
            lines.push(format!("{} told: {} ({})", time(at), name.as_deref().unwrap_or("NOTHING"), time(*steps).trim()));
            at += steps;
        }
        lines.join("\n")
    }
}

#[test]
fn a_diver_alone_gets_from_the_deck_to_a_pike() {
    let mut evening = Evening::new(1);
    let minutes = evening.play(40);
    println!("ALONE: {minutes:.0} min\n{}", evening.told());
    assert!(evening.world.supply.contracts.is_met(ContractId::SeaLegs));
    // Hands that never stop to think are done in a fifth of an hour or so: a
    // person's hour.
    assert!((7.0..=22.0).contains(&minutes), "{minutes} minutes");
    assert!(evening.dull.0 < 6 * 3600, "a long wait before {}", evening.dull.1);
    assert!(evening.silent() < 40, "told nothing for {} s", evening.silent());
    assert!(evening.world.losses <= 3, "{} went out cold", evening.world.losses);
}

#[test]
fn a_crew_of_four_gets_from_the_deck_to_a_pike() {
    let mut evening = Evening::new(4);
    let minutes = evening.play(40);
    println!("FOUR: {minutes:.0} min\n{}", evening.told());
    assert!((4.0..=20.0).contains(&minutes), "{minutes} minutes");
    assert!(evening.dull.0 < 6 * 3600, "a long wait before {}", evening.dull.1);
    assert!(evening.silent() < 40, "told nothing for {} s", evening.silent());
    assert!(evening.world.losses <= 5, "{} went out cold", evening.world.losses);
    // Each of them is dressed from the one purse.
    for member in evening.members() {
        let worn = &evening.world.crew.get(member).kit.worn;
        assert!(worn.at(Slot::Tank).is_some(), "diver {member} has no tank");
    }
}
