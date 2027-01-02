//! The whole game as players play it, by hands made of code that have only a
//! player's inputs: from a new crew on the boat to a sub of their own, a base
//! they stand in and the large sub under way, alone and as four, with the
//! world saved, loaded and gone on with on the way, and a friend who leaves
//! and comes back. It says when each thing came:
//! `cargo test --release whole_game:: -- --ignored --nocapture`. It is an
//! hour of play and more, so `cargo test` alone plays only its first part.
//! `GAME_SEED=3` plays another game, in which each takes other ore first, `GAME_LINES=1` prints each line of what is
//! next, `GAME_TRACE=1` where everyone is, and `GAME_SHOTS=out/game` draws each
//! new line of what is next as the one it was said to saw it.
//!
//! Each player is a thread that swims, walks and presses step by step, and
//! the world steps when all of them have said what they hold.

use crate::pilot;

use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::FRAC_PI_6;
use std::sync::{Condvar, Mutex, RwLock, RwLockReadGuard};

use abyss::base::build::place_of;
use abyss::base::parts::Part;
use abyss::craft::station::Post;
use abyss::craft::{Craft, CraftKind, Does, grampus};
use abyss::crew::{At, Prompt};
use abyss::lessons::LESSONS;
use abyss::life::Mood;
use abyss::mining::Node;
use abyss::seabed::{BASE_SITE, Ore, all_spots, in_cave};
use abyss::supply::{Place, SupplyEvent};
use abyss::supply::contracts::{CONTRACTS, ContractId};
use abyss::supply::craft::recipe_of;
use abyss::supply::gear::Slot;
use abyss::supply::goods::{Class, Good};
use abyss::supply::screens::{Page, Press, Shelf, View, widgets};
use abyss::supply::stock::Stock;
use abyss::ways::{heading_tilt, wrapped};
use abyss::works::{Work, WorksEvent, deep_enough};
use abyss::{BUILD, Event, FIRE, MINE, TABLET, Tuning, USE, World, rig};
use engine::assets::Assets;
use engine::buttons::Names;
use engine::prelude::*;
use engine::{Device, Overlay, rasterize_at};
use pilot::{ALL, boat_sea, course_out, middle};

/// How near a place of ore the boat is brought.
const NEAR_ENOUGH: f32 = 110.0;

/// The session is over: the goal is met, or its time is up.
struct Over;
type Go<T = ()> = Result<T, Over>;

/// What a player lets the others know, as they would by voice.
#[derive(Clone, Copy, Default)]
struct Note {
    errand: Option<Good>,
    /// The captain wants everyone aboard, to sail.
    call: bool,
}

/// What has been done at least once.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Deeds {
    flown: bool,
    /// The small sub has brought ore to the boat.
    hauled: bool,
    /// An extractor's ore was fetched.
    extracted: bool,
    housed: bool,
    sailed: bool,
}

/// The world between two steps, and what the crew has said.
struct Now {
    world: World,
    notes: [Note; 4],
    deeds: Deeds,
    log: Vec<String>,
    lesson: Option<&'static str>,
    /// The lines of what is next that were shown, and the seconds someone was
    /// told nothing.
    lines: BTreeSet<String>,
    silent: u32,
}

struct Gate {
    inputs: [Input; 4],
    notes: [Note; 4],
    waits: usize,
    crew: usize,
    turn: u64,
    over: bool,
}

struct Sea {
    now: RwLock<Now>,
    gate: Mutex<Gate>,
    next: Condvar,
    goal: fn(&Now) -> bool,
    until: u32,
}

/// Ends the session when a player's thread fails, so the rest do not wait.
struct Falls<'a>(&'a Sea);

impl Drop for Falls<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.0.gate.lock().unwrap_or_else(|gate| gate.into_inner()).over = true;
            self.0.next.notify_all();
        }
    }
}

impl Now {
    fn say(&mut self, what: String) {
        let line = format!("{:>5.1} min  {what}", self.world.played as f32 / 3600.0);
        eprintln!("{line}");
        self.log.push(line);
    }

    /// What each is told to do next: it fits the screen, and there is one
    /// wherever they swim or stand on the boat.
    fn told(&mut self) {
        for member in self.world.crew.here() {
            let diver = self.world.crew.get(member);
            let boat = diver.aboard().is_some_and(|id| self.world.crafts.is_home(id)) && diver.helm().is_none();
            if !diver.free() || diver.build.is_some() || !(boat || matches!(diver.at, At::Water | At::Ashore)) {
                continue;
            }
            let Some((text, ..)) = abyss::lessons::line(&self.world, member) else {
                self.silent += 1;
                if std::env::var_os("GAME_LINES").is_some() {
                    let (at, lesson) = (diver.at, self.lesson);
                    self.say(format!("told {member} NOTHING: {at:?}, {lesson:?}"));
                }
                continue;
            };
            assert!(abyss::hud::shown_len(&text) <= 72, "too long for the screen: {text}");
            // The words with no numbers in them, once each.
            let words: String = text.chars().filter(|letter| !letter.is_ascii_digit()).collect();
            if self.lines.insert(words) {
                if std::env::var_os("GAME_LINES").is_some() {
                    self.say(format!("told {member}: {text}"));
                }
                self.shot(member);
            }
        }
    }

    /// A picture of what a member sees now, where pictures are asked for.
    fn shot(&self, member: u8) {
        let Ok(folder) = std::env::var("GAME_SHOTS") else { return };
        std::fs::create_dir_all(&folder).expect("a folder");
        let assets = Assets::load(World::ASSETS).expect("the assets");
        let mut list = DrawList::new();
        self.world.draw_seat(u32::from(member) - 1, &mut list);
        list.name_marks(&Names::begin(World::ACTIONS, Device::Keyboard));
        let frame = rasterize_at(&list, &assets, World::CANVAS_SIZE, Overlay::Off);
        let file = format!("{folder}/{:06}-{member}.png", self.world.played);
        frame.write_png(file, 1).expect("a picture");
    }

    fn step(&mut self, inputs: &[Input; 4]) {
        let mut events = Vec::new();
        self.world.step_players(inputs, &mut events);
        for event in &events {
            match event {
                Event::Supply { what: SupplyEvent::ContractMet { contract, .. }, .. } => {
                    self.say(format!("contract: {}", contract.contract().title));
                }
                Event::Supply { what: SupplyEvent::Ordered { cost, .. }, .. } => {
                    self.say(format!("ordered for {cost}, {} left", self.world.supply.credits));
                }
                Event::Works(event) => {
                    self.deeds.extracted |= matches!(event, WorksEvent::Hauled { .. });
                    if !matches!(event, WorksEvent::Hauled { .. }) {
                        self.say(format!("{event:?}"));
                    }
                }
                Event::Supply { what: SupplyEvent::Arrived { good, .. }, .. } => {
                    self.say(format!("the {} floats", good.title()));
                }
                _ => {}
            }
        }
        for member in self.world.crew.here() {
            let diver = self.world.crew.get(member).clone();
            if diver.out == self.world.tuning.diver.out {
                let body = self.world.body(member);
                let near: Vec<_> = (self.world.life.creatures.iter())
                    .filter(|creature| creature.mood != Mood::Roam && (creature.pos - body).length() < 150.0)
                    .map(|creature| creature.kind)
                    .collect();
                let (air, note) = (diver.air / 60, self.notes[usize::from(member) - 1].errand);
                self.say(format!("{member} OUT COLD at {body:?}, {air} s of air, near {near:?}, after {note:?}"));
            }
            let world = &self.world;
            self.deeds.housed |= diver.aboard().is_some_and(|id| world.crafts.base(id).is_some());
            if let Some(craft) = diver.helm().and_then(|id| world.crafts.get(id)) {
                self.deeds.flown |= craft.kind == CraftKind::Pike;
                self.deeds.sailed |= craft.kind == CraftKind::Grampus;
            }
        }
        // Where they all are, now and then, for whoever works on the hands.
        if std::env::var_os("GAME_TRACE").is_some() && self.world.tick.is_multiple_of(1200) {
            for member in self.world.crew.here() {
                let diver = self.world.crew.get(member);
                let (body, note) = (self.world.body(member), self.notes[usize::from(member) - 1]);
                let near: Vec<_> = (self.world.life.creatures.iter())
                    .filter(|creature| creature.mood != Mood::Roam && (creature.pos - body).length() < 90.0)
                    .map(|creature| (creature.kind, creature.mood, (creature.pos - body).length() as i32))
                    .collect();
                let line = format!(
                    "  {member} {:?} {body:?} {:?}{} pack {:?} health {} air {} by {near:?}",
                    diver.at,
                    note.errand,
                    if note.call { " CALLS" } else { "" },
                    diver.kit.pack.lines().collect::<Vec<_>>(),
                    diver.health,
                    diver.air / 60
                );
                self.say(line);
            }
            let supply = &self.world.supply;
            let line = format!("  credits {} stores {:?}", supply.credits, supply.stores.lines().collect::<Vec<_>>());
            self.say(line);
        }
        let lesson = self.world.lessons.now(LESSONS).map(|now| now.step.name);
        if lesson != self.lesson {
            self.lesson = lesson;
            self.say(format!("lesson: {}", lesson.unwrap_or("none")));
        }
        if self.world.tick.is_multiple_of(61) {
            self.told();
        }
        if self.world.tick.is_multiple_of(61)
            && let Err(problem) = self.world.check_invariants()
        {
            panic!("step {}: {problem}", self.world.tick);
        }
    }
}

/// How deep each suit is good for, a little less.
fn may_dive(world: &World, member: u8) -> f32 {
    let suit = world.crew.get(member).kit.worn.level(Slot::Suit);
    world.tuning.supply.gear.depth[suit] - 12.0
}

/// The gear a crew wants, in the order they get it, and for how many of them
/// at most.
const GEAR: [(Good, usize); 8] = [
    (Good::SteelTank, 4),
    (Good::Satchel, 4),
    (Good::RibbedSuit, 4),
    (Good::BoltGun, 4),
    (Good::Fins, 4),
    (Good::Cutter, 4),
    (Good::TwinTank, 2),
    (Good::PlatedSuit, 2),
];

/// How many of a piece of gear, or a better one, the crew has: worn, in the
/// stores, packs and drops, or being made.
fn owned(world: &World, good: Good) -> usize {
    let slot = Slot::of(good).expect("gear");
    let level = |other: Good| {
        let mut worn = abyss::supply::gear::Worn::default();
        worn.wear(other);
        worn.level(slot)
    };
    let fits = |other: Good| Slot::of(other) == Some(slot) && level(other) >= level(good);
    let count = |stock: &Stock| stock.lines().filter(|(other, _)| fits(*other)).map(|(_, n)| n as usize).sum::<usize>();
    let here = world.crew.here();
    here.iter().filter(|&&member| world.crew.get(member).kit.worn.level(slot) >= level(good)).count()
        + here.iter().map(|&member| count(&world.crew.get(member).kit.pack)).sum::<usize>()
        + count(&world.supply.stores)
        + world.supply.drops.iter().map(|drop| count(&drop.goods)).sum::<usize>()
        + world.supply.jobs.iter().filter(|job| fits(job.good)).count()
}

fn craft(world: &World, kind: CraftKind) -> Option<&Craft> {
    world.crafts.list.iter().find(|craft| craft.kind == kind)
}

/// What a first base is of, which the crew makes of what it gathers.
const BASE_PARTS: [Part; 3] = [Part::Foundation, Part::Room, Part::Hatch];

/// Whether what is next is made in a base, and so one is wanted.
fn wants_base(world: &World) -> bool {
    let contracts = &world.supply.contracts;
    contracts.is_met(ContractId::SlopeSurvey) && !contracts.is_met(ContractId::HeavyKeel)
}

fn has_piece(world: &World, part: Part) -> bool {
    world.crafts.bases.iter().any(|base| base.pieces.iter().any(|piece| piece.part == part))
}

/// The next main part of the large sub that the stores have enough for, in a base.
fn next_main_part(world: &World) -> Option<Good> {
    let supply = &world.supply;
    let place = Place { stores: true, uplink: false, workshop: true, suits: false, base: true, ..Place::NOWHERE };
    (supply.contracts.is_open(ContractId::HeavyKeel).then(|| supply.contracts.owed(ContractId::HeavyKeel)).into_iter().flatten())
        .filter(|(good, count)| supply.stores.count(*good) < *count)
        .map(|(good, _)| good)
        .find(|good| supply.plan(*good, &Default::default(), &place).is_ok())
}

/// What the crew buys next, whether or not it has the credits.
fn wish(now: &Now) -> Option<Vec<Good>> {
    let world = &now.world;
    let supply = &world.supply;
    let crew = world.crew.here().len();
    // The boat before all else: without her there is no kelp.
    if supply.sells(Good::Tender) {
        return Some(vec![Good::Tender]);
    }
    for (good, most) in GEAR {
        if supply.sells(good) && recipe_of(good).is_none_or(|_| good == Good::SteelTank || good == Good::Satchel) {
            let wants = crew.min(most);
            let has = owned(world, good);
            if has < wants {
                return Some(vec![good; wants - has]);
            }
        }
    }
    let on_way = |good: Good| supply.drops.iter().any(|drop| drop.vessel == Some(good) || drop.goods.count(good) > 0);
    for (good, kind) in [(Good::Pike, CraftKind::Pike), (Good::Grampus, CraftKind::Grampus)] {
        if supply.sells(good) && craft(world, kind).is_none() && !on_way(good) {
            return Some(vec![good]);
        }
    }
    None
}

/// What the crew has to make or send: the open contracts' wants and the gear
/// they make themselves.
fn targets(now: &Now) -> Vec<(Good, u32)> {
    let world = &now.world;
    let contracts = &world.supply.contracts;
    let mut all: Vec<(Good, u32)> = (CONTRACTS.iter())
        .filter(|contract| contracts.is_open(contract.id) && contract.tier <= 3)
        .flat_map(|contract| contracts.owed(contract.id))
        .collect();
    for (good, most) in GEAR {
        if recipe_of(good).is_some() && contracts.opened(good) && contracts.tier() > 1 {
            let short = world.crew.here().len().min(most).saturating_sub(owned(world, good));
            if short > 0 {
                all.push((good, short as u32));
            }
        }
    }
    if wants_base(world) {
        let parts = BASE_PARTS.into_iter().chain([Part::Fabricator]);
        all.extend(parts.filter(|part| !has_piece(world, *part)).filter_map(Good::of_part).map(|good| (good, 1)));
    }
    if world.supply.contracts.opened(Good::Pike) && craft(world, CraftKind::Pike).is_some() && !now.deeds.extracted {
        all.push((Good::Extractor, 1));
    }
    all
}

/// The raw goods still to be gathered for all of that, with what is in their
/// packs counted.
fn lacking(now: &Now) -> BTreeMap<Good, u32> {
    let world = &now.world;
    let mut has = world.supply.stores.clone();
    for job in &world.supply.jobs {
        has.add(job.good, 1);
    }
    for member in world.crew.here() {
        for (good, count) in world.crew.get(member).kit.pack.lines() {
            has.add(good, count);
        }
    }
    fn want(good: Good, count: u32, has: &mut Stock, lacks: &mut BTreeMap<Good, u32>) {
        let from = has.count(good).min(count);
        has.take(good, from);
        let left = count - from;
        if left == 0 {
            return;
        }
        match recipe_of(good) {
            Some(recipe) => {
                let rounds = left.div_ceil(recipe.count);
                for &(part, each) in recipe.from {
                    want(part, each * rounds, has, lacks);
                }
            }
            None => *lacks.entry(good).or_default() += left,
        }
    }
    let mut lacks = BTreeMap::new();
    for (good, count) in targets(now) {
        want(good, count, &mut has, &mut lacks);
    }
    // With all of that in hand it is credits they lack: the best paid ore
    // they can reach.
    if lacks.is_empty() && let Some(goods) = wish(now) {
        let cost: u32 = goods.iter().map(|good| good.about().price).sum::<u32>() + 40;
        if world.supply.credits < cost {
            let deep = world.crew.here().iter().any(|&member| may_dive(world, member) > 300.0);
            let (good, worth) = if deep { (Good::Cobalt, 22) } else { (Good::Copper, 6) };
            lacks.insert(good, (cost - world.supply.credits).div_ceil(worth));
        }
    }
    lacks
}

/// One player: the member in the seat of the same place.
struct Hand<'a> {
    sea: &'a Sea,
    member: u8,
    note: Note,
    /// The steps a swim has made no way for, and those it yet goes up for.
    stuck: u32,
    climbs: u32,
    side: f32,
    /// How often in a row it was held, each time going farther round, and the steps
    /// since the last.
    held: u32,
    free: u32,
    /// Until when nothing that hunts is turned on.
    calm: u32,
    /// Spots given up as out of reach, and the steps spent on each.
    left: Vec<u32>,
    tries: BTreeMap<u32, u32>,
    /// A friend who goes and comes back: the step they go at.
    leaves: Option<u32>,
}

impl Hand<'_> {
    fn now(&self) -> RwLockReadGuard<'_, Now> {
        self.sea.now.read().expect("the world")
    }

    fn step(&mut self, input: Input) -> Go {
        if self.leaves.is_some_and(|at| self.now().world.tick >= at) {
            self.leaves = None;
            for _ in 0..3600 {
                self.pass(Input { away: true, ..Input::NONE })?;
            }
        }
        self.pass(input)
    }

    fn pass(&mut self, input: Input) -> Go {
        let seat = usize::from(self.member) - 1;
        let mut gate = self.sea.gate.lock().expect("the gate");
        if gate.over {
            return Err(Over);
        }
        gate.inputs[seat] = Input { member: self.member, ..input };
        gate.notes[seat] = self.note;
        gate.waits += 1;
        let turn = gate.turn;
        if gate.waits == gate.crew {
            let mut now = self.sea.now.write().expect("the world");
            now.step(&gate.inputs);
            now.notes = gate.notes;
            gate.over = (self.sea.goal)(&now) || now.world.tick >= self.sea.until;
            gate.waits = 0;
            gate.turn += 1;
            drop(now);
            self.sea.next.notify_all();
        } else {
            while gate.turn == turn && !gate.over {
                gate = self.sea.next.wait(gate).expect("the gate");
            }
        }
        if gate.over { Err(Over) } else { Ok(()) }
    }

    fn tap(&mut self, act: Act) -> Go {
        self.step(Input::NONE.holding(act))?;
        self.step(Input::NONE)
    }

    fn rest(&mut self, steps: u32) -> Go {
        for _ in 0..steps {
            self.step(Input::NONE)?;
        }
        Ok(())
    }

    fn body(&self) -> Vec3 {
        self.now().world.body(self.member)
    }

    fn at(&self) -> At {
        self.now().world.crew.get(self.member).at
    }

    fn wet(&self) -> bool {
        let now = self.now();
        let diver = now.world.crew.get(self.member);
        matches!(diver.at, At::Water | At::Ashore) && diver.awake()
    }

    fn prompt(&self) -> Option<Prompt> {
        self.now().world.prompt(self.member)
    }

    fn captain(&self) -> u8 {
        self.now().world.crew.here().into_iter().min().unwrap_or(1)
    }

    fn far(&self, to: Vec3) -> f32 {
        (to - self.body()).length()
    }

    /// The mouse's move that turns the view to a place, and how far off it is.
    fn look_at(&self, at: Vec3) -> ((i16, i16), f32) {
        let now = self.now();
        let (heading, tilt) = now.world.view_of(self.member);
        let (want, down) = heading_tilt(at - now.world.body(self.member));
        let (turn, tip) = (wrapped(want - heading), down - tilt);
        let counts = |by: f32| (by * 0.4 / now.world.tuning.diver.sensitivity).clamp(-60.0, 60.0) as i16;
        ((counts(turn), counts(tip)), turn.abs().max(tip.abs()))
    }

    /// One step's swim toward a place, over and round what stands in the way.
    /// A pilot's drive is the same.
    fn swim(&mut self, to: Vec3) -> Go {
        let was = self.body();
        let (look, off) = self.look_at(to);
        let up = self.climbs > 0;
        // Straight under or over: rise or sink, which no view needs.
        let level = (to - was).ground().length() < 14.0;
        // Out of a notch in the shore they go back first.
        let back = up && self.held > 2 && self.free < 60 + self.held * 12;
        self.step(Input {
            up: off < 1.0 && !level && !back,
            down: back,
            a: up || (level && to.z > was.z + 3.0),
            b: !up && level && to.z < was.z - 3.0,
            left: up && self.side > 0.0,
            right: up && self.side < 0.0,
            look,
            ..Input::NONE
        })?;
        self.climbs = self.climbs.saturating_sub(1);
        let made = self.far(was);
        self.stuck = if made < 0.25 { self.stuck + 1 } else { 0 };
        self.free += 1;
        if self.stuck > 20 {
            self.held = if self.free < 700 { (self.held + 1).min(8) } else { 0 };
            (self.stuck, self.climbs, self.side, self.free) = (0, 70 + self.held * 45, -self.side, 0);
        }
        Ok(())
    }

    /// Up for air when what is left is little more than the way up takes.
    fn breathe(&mut self) -> Go {
        let (air, full, need) = {
            let now = self.now();
            let diver = now.world.crew.get(self.member);
            let depth = -now.world.body(self.member).z;
            (diver.air, diver.gear(&now.world.tuning).air, 8 * 60 + (depth / 34.0 * 60.0 * 2.0) as u32)
        };
        if air > need.min(full * 3 / 5) {
            return Ok(());
        }
        // A way up that is shut is left by going back out from under it.
        let mut stuck = 0;
        while self.wet() && self.now().world.crew.get(self.member).air < full * 9 / 10 {
            let was = self.body();
            let aside = stuck > 15;
            self.step(Input { a: true, down: aside, ..Input::NONE })?;
            let still = was.z < -6.0 && self.body().z - was.z < 0.1;
            stuck = if still { stuck + 1 } else if stuck > 0 { stuck - 1 } else { 0 };
        }
        Ok(())
    }

    /// Turn on what hunts them near and strike at it until it is gone, or
    /// until it is time to go.
    fn fight(&mut self) -> Go {
        if self.now().world.tick < self.calm {
            return Ok(());
        }
        for step in 0..600 {
            let found = {
                let now = self.now();
                let body = now.world.body(self.member);
                let armed = now.world.crew.get(self.member).kit.worn.level(Slot::Weapon) > 0;
                (now.world.life.creatures.iter())
                    .filter(|creature| creature.kind.hunts() && creature.mood != Mood::Roam)
                    .map(|creature| (creature.pos, (creature.pos - body).length()))
                    .filter(|(_, far)| *far < 90.0)
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(at, far)| (at, far, armed))
            };
            let Some((at, far, armed)) = found.filter(|_| self.wet()) else {
                return Ok(());
            };
            let (look, off) = self.look_at(at);
            let strikes = step % 2 == 0 && if armed { off < 0.12 } else { far < 24.0 };
            let input = if strikes { Input::NONE.holding(FIRE) } else { Input::NONE };
            self.step(Input { look, down: far < 40.0 && armed, ..input })?;
            self.breathe()?;
            self.heal()?;
        }
        // One that keeps off is let be, and they go on with their work.
        let tick = self.now().world.tick;
        self.calm = tick + 900;
        Ok(())
    }

    /// A medgel, by holding what uses one, when hurt.
    fn heal(&mut self) -> Go {
        let hurt = {
            let now = self.now();
            let diver = now.world.crew.get(self.member);
            diver.health < 50 && diver.kit.pack.count(Good::Medgel) > 0 && diver.awake()
        };
        if hurt {
            self.tap(TABLET)?;
            self.press(Press::Packed(Good::Medgel))?;
            self.tap(TABLET)?;
        }
        Ok(())
    }

    /// Walk a deck to a place in its own frame. Whether they came there.
    fn walk(&mut self, to: Vec2) -> Go<bool> {
        for _ in 0..1200 {
            let (near, turn, count, dry) = {
                let now = self.now();
                let diver = now.world.crew.get(self.member);
                let feet = diver.pos.ground();
                let rig = diver.aboard() == Some(now.world.crafts.rig().id);
                let near = (to - feet).length() < 3.0;
                let next = if rig && !near { pilot::on_foot(feet, to) } else { to };
                let go = next - feet;
                let turn = wrapped(trig::atan2(go.y, go.x) - diver.heading);
                let count = (turn * 0.4 / now.world.tuning.diver.sensitivity).clamp(-60.0, 60.0) as i16;
                (near, turn, count, matches!(diver.at, At::Deck { .. }))
            };
            if near || !dry {
                return Ok(dry);
            }
            self.step(Input { up: turn.abs() < 0.3, look: (count, 0), ..Input::NONE })?;
        }
        panic!("{} is stopped at {:?}, on the way to {to:?}", self.member, self.now().world.crew.get(self.member).pos);
    }

    fn on_the_rig(&self) -> bool {
        let now = self.now();
        now.world.crew.get(self.member).aboard() == Some(now.world.crafts.rig().id)
    }

    /// From the rig's quay to the boat that lies in its drydock, by her ladder.
    fn cross(&mut self) -> Go {
        let (id, by) = {
            let now = self.now();
            let boat = now.world.crafts.tender().expect("the boat");
            let ladder = boat.pose(now.world.tick).to_world(vec3(-20.0, -29.0, 0.0));
            (boat.id, (ladder - rig::AT).ground())
        };
        if !rig::in_dock(self.now().world.crafts.tender().expect("the boat").pos) {
            return self.dive();
        }
        // Clear of the drydock's console.
        self.walk(vec2(4.0, if by.y > -48.0 && by.y < -18.0 { -48.0 } else { by.y }))?;
        for _ in 0..240 {
            // Who has gone over the edge has the rig's ladder by them, or the boat's.
            if self.wet() && matches!(self.prompt(), Some(Prompt::Climb { .. })) {
                self.tap(USE)?;
                self.rest(60)?;
                if self.on_the_rig() {
                    self.walk(vec2(4.0, -48.0))?;
                    continue;
                }
                return Ok(());
            }
            if self.prompt() == Some(Prompt::Climb { craft: id }) {
                return self.tap(USE);
            }
            let (look, _) = self.look_at(rig::AT + by.at_height(16.0));
            self.step(Input { look, ..Input::NONE })?;
        }
        panic!("{} finds no way onto the boat from {:?}", self.member, self.now().world.crew.get(self.member).pos);
    }

    /// Off the stern and into the water, by the steps, or off the rig on the reef's side.
    fn dive(&mut self) -> Go {
        if self.on_the_rig() {
            self.walk(vec2(-122.0, -7.0))?;
            self.walk(vec2(-160.0, -7.0))?;
            return Ok(());
        }
        self.aisle()?;
        self.walk(vec2(-66.0, 0.0))?;
        self.walk(vec2(-130.0, 0.0))?;
        Ok(())
    }

    /// To the middle of the aft deck, out of the wheelhouse and the gear.
    fn aisle(&mut self) -> Go {
        if self.on_the_rig() {
            return Ok(());
        }
        let x = self.now().world.crew.get(self.member).pos.x;
        if x > -2.0 {
            self.walk(vec2(10.0, 0.0))?;
            self.walk(vec2(-10.0, 0.0))?;
        } else {
            self.walk(vec2(x.max(-60.0), 0.0))?;
        }
        Ok(())
    }

    /// Walk to a station of the boat or the rig and use it. Whether its page opened, or
    /// its wheel is in hand.
    fn station(&mut self, does: Does) -> Go<bool> {
        let to = {
            let now = self.now();
            now.world.home_of(self.member).kind.stations().iter().find(|station| station.does == does).expect("it").to
        };
        self.aisle()?;
        if self.on_the_rig() {
            // By no way but the one round what stands there.
        } else if to.x > 0.0 {
            self.walk(vec2(-10.0, 0.0))?;
        } else {
            self.walk(vec2(to.x, 0.0))?;
        }
        self.walk(to.ground())?;
        self.tap(USE)?;
        let now = self.now();
        let diver = now.world.crew.get(self.member);
        Ok(diver.kit.screen.is_open() || diver.helm().is_some())
    }

    /// Whether a widget is on their page, and works.
    fn offers(&self, press: Press) -> bool {
        let now = self.now();
        let place = now.world.supply_place(self.member);
        let kit = &now.world.crew.get(self.member).kit;
        let view = View { supply: &now.world.supply, kit, place: &place, tuning: &now.world.tuning.supply };
        widgets(&kit.screen, &view).iter().any(|widget| widget.press == press && widget.live)
    }

    /// Bring the pointer to a widget with the mouse, and press. Whether it
    /// was there and worked.
    fn press(&mut self, press: Press) -> Go<bool> {
        for _ in 0..400 {
            let go = {
                let now = self.now();
                let place = now.world.supply_place(self.member);
                let kit = &now.world.crew.get(self.member).kit;
                let view = View { supply: &now.world.supply, kit, place: &place, tuning: &now.world.tuning.supply };
                let on = widgets(&kit.screen, &view).into_iter().find(|widget| widget.press == press);
                on.filter(|on| on.live).map(|on| on.rect.center() - kit.screen.cursor)
            };
            let Some(go) = go else {
                return Ok(false);
            };
            if go.length() < 3.0 {
                self.tap(FIRE)?;
                return Ok(true);
            }
            let speed = self.now().world.tuning.supply.cursor;
            let count = |by: f32| (by / speed).clamp(-40.0, 40.0) as i16;
            self.step(Input { look: (count(go.x), count(go.y)), ..Input::NONE })?;
        }
        panic!("{}'s pointer never came to {press:?}", self.member);
    }

    /// Close whatever page is open.
    fn shut(&mut self) -> Go {
        while self.now().world.crew.get(self.member).kit.screen.is_open() {
            self.step(Input { b: true, ..Input::NONE })?;
            self.step(Input::NONE)?;
        }
        Ok(())
    }

    /// Put on what the stores have that is better than what is worn.
    fn dress(&mut self) -> Go {
        let better = self.now().world.better_gear(self.member);
        let Some(good) = better else {
            return Ok(());
        };
        self.tap(TABLET)?;
        self.press(Press::Page(Page::Pack))?;
        // From the pack, or from the stores.
        if !self.press(Press::Packed(good))? {
            self.press(Press::Stored(good))?;
        }
        self.shut()
    }

    /// The nearest node of a good that this diver may get at, from a place.
    fn node_of(&self, good: Good, from: Vec3, reach: f32) -> Option<Node> {
        let now = self.now();
        let world = &now.world;
        let deep = may_dive(world, self.member);
        let taken: Vec<Vec3> = (world.crew.here().iter())
            .filter(|&&mate| mate < self.member && now.notes[usize::from(mate) - 1].errand == Some(good))
            .map(|&mate| world.body(mate))
            .collect();
        (world.mining.near(from.ground(), reach))
            .filter(|node| Good::of_ore(node.ore()) == good && node.left > 0)
            .filter(|node| -node.heart().z < deep && !in_cave(node.heart()) && !self.left.contains(&node.spot))
            .filter(|node| taken.iter().all(|mate| (*mate - node.heart()).length() > 45.0))
            .min_by(|a, b| self.liked(a, from).total_cmp(&self.liked(b, from)))
    }

    /// How far a node seems to this player: the sea is the same in every
    /// game, so what differs is which of its ore each takes first.
    fn liked(&self, node: &Node, from: Vec3) -> f32 {
        let draw = (node.spot ^ (seed() as u32).wrapping_mul(0x9e37_79b9) ^ u32::from(self.member)).wrapping_mul(0x85eb_ca6b);
        (node.heart() - from).length() * (1.0 + (draw >> 24) as f32 / 256.0)
    }

    /// One go at gathering a good: toward the nearest of it, or its cutting,
    /// or its taking. False when there is none about.
    fn gather(&mut self, good: Good) -> Go<bool> {
        if good == Good::Biogel {
            return self.hunt();
        }
        let Some(node) = self.node_of(good, self.body(), 900.0) else {
            return Ok(false);
        };
        let heart = node.heart();
        // One out of reach, in a crack or behind a rock, is left there.
        let tries = self.tries.entry(node.spot).or_default();
        *tries += 1;
        if *tries > 1500 {
            self.left.push(node.spot);
        }
        if node.is_cut() {
            let aimed = {
                let now = self.now();
                let world = &now.world;
                world.cutter(self.member).and_then(|cutter| world.mining.target(&cutter, &world.tuning.laser))
            };
            if aimed.is_some_and(|aimed| aimed.spot == node.spot) {
                let (look, _) = self.look_at(heart);
                self.step(Input { look, ..Input::NONE.holding(MINE) })?;
                return Ok(true);
            }
        } else if self.prompt() == Some(Prompt::Take { spot: node.spot, ore: node.ore() }) {
            self.tap(USE)?;
            return Ok(true);
        }
        self.swim(heart)?;
        Ok(true)
    }

    /// One go at a creature for its biogel, or at what floats of one.
    fn hunt(&mut self) -> Go<bool> {
        let (loot, prey, armed) = {
            let now = self.now();
            let world = &now.world;
            let body = world.body(self.member);
            let deep = may_dive(world, self.member);
            let near = |at: &Vec3| (*at - body).length();
            let loot = (world.supply.hands.loot.iter())
                .map(|loot| loot.at)
                .filter(|at| near(at) < 260.0 && -at.z < deep)
                .min_by(|a, b| near(a).total_cmp(&near(b)));
            let prey = (world.life.creatures.iter())
                .filter(|creature| world.tuning.life.breed(creature.kind).hp <= 6 && -creature.pos.z < deep)
                .filter(|creature| !in_cave(creature.pos))
                .map(|creature| creature.pos)
                .filter(|at| near(at) < 620.0)
                .min_by(|a, b| near(a).total_cmp(&near(b)));
            (loot, prey, world.crew.get(self.member).kit.worn.level(Slot::Weapon) > 0)
        };
        if let Some(at) = loot {
            self.swim(at)?;
            return Ok(true);
        }
        let Some(at) = prey else {
            return Ok(false);
        };
        let (look, off) = self.look_at(at);
        let far = self.far(at);
        if armed && far < 110.0 && off < 0.12 {
            self.step(Input { look, ..Input::NONE.holding(FIRE) })?;
            self.step(Input { look, ..Input::NONE })?;
        } else if !armed && far < 22.0 {
            self.step(Input { look, up: true, ..Input::NONE.holding(FIRE) })?;
            self.step(Input { look, up: true, ..Input::NONE })?;
        } else {
            self.swim(at)?;
        }
        Ok(true)
    }

    /// Whether a craft is the rig and the boat lies away from it: who came round on its
    /// deck swims to her, and not up its ladder again.
    fn leaves_the_rig(&self, craft: u32) -> bool {
        let now = self.now();
        let crafts = &now.world.crafts;
        craft == crafts.rig().id && crafts.tender().is_some_and(|boat| !rig::in_dock(boat.pos))
    }

    /// One step of the way home and up the nearest ladder.
    fn homeward(&mut self) -> Go {
        if let Some(Prompt::Climb { craft }) = self.prompt()
            && self.now().world.crafts.is_home(craft)
            && !self.leaves_the_rig(craft)
        {
            return self.tap(USE);
        }
        let (stern, body) = {
            let now = self.now();
            // By her stern, or by the rig's ladder over the reef while she lies there.
            let boat = now.world.crafts.tender().filter(|boat| !rig::in_dock(boat.pos));
            let ladder = boat.map(|boat| boat.pose(now.world.tick).to_world(vec3(-119.0, 0.0, -5.0)));
            (ladder.unwrap_or(rig::AT + vec3(-138.0, -24.0, -5.0)), now.world.body(self.member))
        };
        // Up first from the deep, then along under the surface.
        let far = (stern - body).ground().length();
        if body.z < -30.0 && far > 60.0 {
            return self.swim(vec3(body.x + (stern.x - body.x) * 0.3, body.y + (stern.y - body.y) * 0.3, -5.0));
        }
        self.swim(stern)
    }

    /// Sail the boat to near a place on the water: at the wheel, by the way
    /// that is open to her, and off the wheel again.
    fn sail(&mut self, to: Vec2, within: f32) -> Go {
        if (self.now().world.crafts.home().pos.ground() - to).length() < within {
            // Here already, too deep for the captain's own suit: a mate dives.
            return self.rest(60);
        }
        // Everyone aboard first.
        self.note.call = true;
        while !self.all_aboard() {
            self.step(Input::NONE)?;
        }
        if !self.station(Does::Helm)? {
            self.note.call = false;
            return Ok(());
        }
        let way = course_out(self.now().world.crafts.home().pos.ground(), to);
        let (mut place, mut held) = (0, 0);
        let mut back = 0;
        let end = *way.last().expect("a way");
        for _ in 0..60 * 240 {
            let (at, heading, speed) = {
                let now = self.now();
                let boat = now.world.crafts.home();
                (boat.pos.ground(), boat.heading, boat.vel.length())
            };
            let near = (at - to).length() < within || (at - end).length() < 60.0;
            if near && speed < 6.0 {
                break;
            }
            while place + 1 < way.len() && (way[place] - at).length() < 130.0 {
                place += 1;
            }
            let go = way[place] - at;
            let turn = wrapped(trig::atan2(go.y, go.x) - heading);
            held = if speed < 2.0 && !near { held + 1 } else { 0 };
            if held > 200 {
                (held, back) = (0, 240);
            }
            let input = if near {
                Input { down: speed > 10.0, ..Input::NONE }
            } else if back > 0 {
                back -= 1;
                Input { down: true, right: turn < 0.0, left: turn > 0.0, ..Input::NONE }
            } else {
                Input { up: turn.abs() < 0.5, down: turn.abs() > 0.9 && speed > 20.0, left: turn < -0.06, right: turn > 0.06, ..Input::NONE }
            };
            if std::env::var_os("SAIL_TRACE").is_some() && self.now().world.tick.is_multiple_of(300) {
                eprintln!("   boat {at:?} heading {heading:.2} speed {speed:.1} turn {turn:.2} back {back} next {:?} {place} of {}", way[place], way.len());
            }
            self.step(input)?;
        }
        let off = (self.now().world.crafts.home().pos.ground() - to).length();
        if off > within + 60.0 {
            let end = (end - to).length();
            self.sea.now.write().expect("the world").say(format!("SAILED only to {off} units off, open water {end} off"));
        }
        self.note.call = false;
        self.tap(USE)
    }

    fn all_aboard(&self) -> bool {
        let now = self.now();
        let home = now.world.crafts.home().id;
        now.world.crew.here().iter().all(|&member| now.world.crew.get(member).aboard() == Some(home))
    }

    /// The captain's dealings at the console, the bench and with the drops.
    /// Whether there was something to do.
    fn business(&mut self) -> Go<bool> {
        // What the contracts take of what is in the stores.
        let send = {
            let now = self.now();
            let supply = &now.world.supply;
            (CONTRACTS.iter().map(|contract| contract.id))
                .filter(|id| id.contract().tier <= 3 && supply.contracts.is_open(*id))
                .find(|id| {
                    let owed = supply.contracts.owed(*id);
                    // Not a trip to the console for each plate.
                    let has = |(good, count): &(Good, u32)| supply.stores.count(*good) >= *count;
                    owed.iter().all(has)
                })
        };
        if let Some(id) = send {
            return self.send(id).map(|()| true);
        }
        let make = {
            let now = self.now();
            let world = &now.world;
            let supply = &world.supply;
            let mut has = supply.stores.clone();
            for job in &supply.jobs {
                has.add(job.good, 1);
            }
            let place = world.supply_place(self.member);
            let kit = &world.crew.get(self.member).kit;
            let busy = supply.jobs.len() >= world.tuning.supply.queue;
            targets(&now)
                .into_iter()
                .filter(|(good, _)| recipe_of(*good).is_some_and(|recipe| !recipe.at_base) && good.class() != Class::Base)
                .find(|(good, count)| {
                    let short = has.count(*good) < *count;
                    has.take(*good, has.count(*good).min(*count));
                    short && !busy && supply.plan(*good, kit, &place).is_ok()
                })
                .map(|(good, _)| good)
        };
        if let Some(good) = make {
            if self.station(Does::Bench)? {
                while self.offers(Press::Make(good)) && self.wants_more(good) {
                    self.press(Press::Make(good))?;
                }
            }
            self.shut()?;
            return Ok(true);
        }
        if !self.now().world.supply.jobs.is_empty() {
            self.rest(30)?;
            return Ok(true);
        }
        if self.fetch()? {
            return Ok(true);
        }
        self.buy()
    }

    /// Whether the crew lacks one more of a part that a target names.
    fn wants_more(&self, good: Good) -> bool {
        let now = self.now();
        let supply = &now.world.supply;
        let wants: u32 = targets(&now).iter().filter(|(other, _)| *other == good).map(|(_, count)| count).sum();
        let jobs = supply.jobs.iter().filter(|job| job.good == good).count();
        // Gear on its way is taken off the targets already.
        let has = if Slot::of(good).is_some() { 0 } else { supply.stores.count(good) + jobs as u32 };
        supply.jobs.len() < now.world.tuning.supply.queue && has < wants
    }

    fn send(&mut self, id: ContractId) -> Go {
        if self.station(Does::Orders)? {
            self.press(Press::Page(Page::Contracts))?;
            self.press(Press::Tier(id.contract().tier))?;
            self.press(Press::Send(id))?;
        }
        self.shut()
    }

    /// Order what is next on the list, when there are credits for it, or sell
    /// for it what nothing needs.
    fn buy(&mut self) -> Go<bool> {
        let (goods, cost, credits, spare) = {
            let now = self.now();
            let Some(goods) = wish(&now) else {
                return Ok(false);
            };
            let supply = &now.world.supply;
            let order = goods.iter().fold(Stock::new(), |mut order, good| {
                order.add(*good, 1);
                order
            });
            let (cost, _) = supply.cost(&order, &now.world.tuning.supply);
            let needs = lacking(&now).keys().any(|good| *good != Good::Cobalt && *good != Good::Copper);
            let spare = (supply.stores.lines())
                .filter(|(good, _)| [Good::Cobalt, Good::Copper].contains(good) && !needs)
                .find(|(good, _)| !targets(&now).iter().any(|(other, _)| other == good))
                .map(|(good, _)| good);
            (goods, cost, supply.credits, spare)
        };
        if credits < cost {
            // All they have of it, held down, once the contracts want none.
            let idle = targets(&self.now()).is_empty();
            let Some(good) = spare.filter(|_| idle) else {
                return Ok(false);
            };
            if self.station(Does::Orders)? {
                self.press(Press::Page(Page::Orders))?;
                self.press(Press::Shelf(Shelf::Sell))?;
                while self.offers(Press::Sell(good)) && self.now().world.supply.credits < cost {
                    self.press(Press::Sell(good))?;
                }
            }
            self.shut()?;
            return Ok(true);
        }
        // A vessel comes down only where there is room for it.
        let vessel = goods.iter().copied().find(|good| matches!(good, Good::Pike | Good::Grampus));
        if let Some(vessel) = vessel {
            let berth = self.berth(vessel);
            self.sail(berth, 60.0)?;
        }
        if self.station(Does::Orders)? {
            self.press(Press::Page(Page::Orders))?;
            for good in &goods {
                let shelf = Shelf::Of(good.class());
                if self.now().world.crew.get(self.member).kit.screen.shelf != shelf {
                    self.press(Press::Shelf(shelf))?;
                }
                assert!(self.press(Press::Buy(*good))?, "{good:?} is not to be had");
            }
            self.press(Press::Launch)?;
            let said = self.now().world.crew.get(self.member).kit.screen.said.clone();
            if let Some(said) = said.filter(|said| !said.good) {
                let mut now = self.sea.now.write().expect("the world");
                now.say(format!("REFUSED: {} for {goods:?}", said.text));
            }
        }
        self.shut()?;
        Ok(true)
    }

    /// The nearest place to the boat with room for a vessel to come down by.
    fn berth(&self, vessel: Good) -> Vec2 {
        let now = self.now();
        let boat = now.world.crafts.home().pos.ground();
        let (round, off) = if vessel == Good::Grampus { (200.0, 400.0) } else { (40.0, 230.0) };
        let open = boat_sea();
        let fits = |at: Vec2| {
            (0..12).filter(|way| now.world.clear_water(at + Vec2::from_angle(*way as f32 * FRAC_PI_6) * off, round)).count() >= 4
        };
        if fits(boat) {
            return boat;
        }
        let mut places: Vec<Vec2> = (0..ALL).filter(|place| open[*place]).map(middle).collect();
        places.sort_by(|a, b| (*a - boat).length().total_cmp(&(*b - boat).length()));
        places.into_iter().find(|at| fits(*at)).expect("open water somewhere")
    }

    /// See to a drop on the water: out to it, and what cannot be carried is
    /// put on a line.
    fn fetch(&mut self) -> Go<bool> {
        let drop = {
            let now = self.now();
            let world = &now.world;
            (world.supply.drops.iter()).find(|drop| drop.vessel.is_none()).map(|drop| {
                (drop.at, drop.lands <= world.tick, drop.heavy(), drop.id)
            })
        };
        let Some((at, down, heavy, id)) = drop else {
            // A vessel on its way is waited for.
            let waits = !self.now().world.supply.drops.is_empty();
            if waits {
                self.rest(60)?;
            }
            return Ok(waits);
        };
        if !down {
            self.rest(60)?;
            return Ok(true);
        }
        self.dive()?;
        while self.wet() && self.now().world.supply.drops.iter().any(|drop| drop.id == id) {
            self.fight()?;
            self.breathe()?;
            if self.prompt() == Some(Prompt::Pod) {
                self.tap(USE)?;
                // One on a line comes in by itself.
                self.rest(if heavy { 110 } else { 1 })?;
            } else {
                self.swim(at.at_height(-6.0))?;
            }
        }
        Ok(true)
    }

    /// What this diver goes for next, of what the crew lacks: something none
    /// of the others is at, where there is enough of it to share out.
    fn errand(&self) -> Option<(Good, Vec3)> {
        let now = self.now();
        let lacks: Vec<Good> = lacking(&now).into_keys().collect();
        let others: Vec<Good> = (now.world.crew.here().iter())
            .filter(|&&mate| mate != self.member)
            .filter_map(|&mate| now.notes[usize::from(mate) - 1].errand)
            .collect();
        drop(now);
        let boat = self.now().world.crafts.home().pos;
        // With no boat they swim as far as it takes.
        let far = if self.now().world.crafts.tender().is_some() { 480.0 } else { 900.0 };
        let reach = |good: Good| -> Option<Vec3> {
            if good == Good::Biogel { self.prey_from(boat, 700.0) } else { self.node_of(good, boat, far).map(|node| node.heart()) }
        };
        let near: Vec<(Good, Vec3)> = lacks.iter().filter_map(|&good| reach(good).map(|at| (good, at))).collect();
        near.iter().find(|(good, _)| !others.contains(good)).or(near.get(usize::from(self.member) % near.len().max(1))).copied()
    }

    /// A creature worth hunting near a place: one awake, or a den's.
    fn prey_from(&self, from: Vec3, reach: f32) -> Option<Vec3> {
        let now = self.now();
        let deep = may_dive(&now.world, self.member);
        (now.world.life.creatures.iter())
            .filter(|creature| now.world.tuning.life.breed(creature.kind).hp <= 6)
            .map(|creature| creature.pos)
            .filter(|at| -at.z < deep && !in_cave(*at) && (*at - from).ground().length() < reach)
            .min_by(|a, b| (*a - from).length().total_cmp(&(*b - from).length()))
    }

    /// Where to take the boat for a good: the nearest place to it where much
    /// of it lies together, no deeper than the best suit aboard is good for.
    fn ground(&self, good: Good) -> Option<Vec2> {
        let now = self.now();
        let world = &now.world;
        let boat = world.crafts.home().pos.ground();
        let deep = world.crew.here().iter().map(|&member| may_dive(world, member)).fold(0.0, f32::max);
        if good == Good::Biogel {
            return (abyss::dens::dens().iter())
                .filter(|den| world.tuning.life.breed(den.kind).hp <= 5 && -den.home.z < deep)
                .map(|den| den.home.ground())
                .filter(|at| (*at - boat).length() > 300.0)
                .min_by(|a, b| (*a - boat).length().total_cmp(&(*b - boat).length()));
        }
        let nodes: Vec<Vec3> = (all_spots().iter().enumerate())
            .map(|(spot, _)| spot as u32)
            .filter(|&spot| all_spots()[spot as usize].stands.gives().is_some_and(|ore| Good::of_ore(ore) == good))
            .map(|spot| world.mining.at(spot))
            .filter(|node| node.left > 0 && -node.heart().z < deep && !in_cave(node.heart()) && !self.left.contains(&node.spot))
            .map(|node| node.heart())
            .collect();
        let score = |at: &Vec3| {
            let close = nodes.iter().filter(|other| (**other - *at).length() < 260.0).count();
            (at.ground() - boat).length() - 60.0 * close.min(12) as f32 - at.z
        };
        nodes.iter().min_by(|a, b| score(a).total_cmp(&score(b))).map(|at| at.ground())
    }

    /// The first flight of the small sub: to it, in, out to some ore, and
    /// back beside the boat, which empties its hold.
    fn fly(&mut self) -> Go {
        // She hangs from the boat's crane, once she has flown: aboard from the deck,
        // and down to the water with her.
        let hangs = {
            let now = self.now();
            now.world.crafts.docked_in(now.world.crafts.home().id).is_some()
        };
        if hangs {
            self.station(Does::Davit)?;
            for _ in 0..600 {
                let docked = craft(&self.now().world, CraftKind::Pike).is_some_and(|craft| craft.docked.is_some());
                if !docked || !matches!(self.at(), At::Helm { .. }) {
                    break;
                }
                self.rest(1)?;
            }
        } else {
            self.dive()?;
        }
        for _ in 0..60 * 90 {
            if !self.wet() {
                break;
            }
            self.fight()?;
            self.breathe()?;
            if matches!(self.prompt(), Some(Prompt::Board { .. })) {
                self.tap(USE)?;
                continue;
            }
            let Some(at) = craft(&self.now().world, CraftKind::Pike).map(|craft| craft.pos) else {
                return Ok(());
            };
            self.swim(at)?;
        }
        let flies = matches!(self.at(), At::Helm { .. });
        if !flies {
            return Ok(());
        }
        let cargo = |hand: &Self| craft(&hand.now().world, CraftKind::Pike).map_or(0, |craft| craft.hold.bulk());
        for _ in 0..60 * 60 {
            let node = {
                let now = self.now();
                let from = now.world.body(self.member);
                (now.world.mining.near(from.ground(), 900.0))
                    .filter(|node| node.is_cut() && node.left > 0 && -node.heart().z < 300.0 && !in_cave(node.heart()))
                    .min_by(|a, b| (a.heart() - from).length().total_cmp(&(b.heart() - from).length()))
            };
            let Some(node) = node.filter(|_| cargo(self) < 4) else {
                break;
            };
            if self.far(node.heart()) < 60.0 {
                let (look, _) = self.look_at(node.heart());
                self.step(Input { look, ..Input::NONE.holding(MINE) })?;
            } else {
                self.swim(node.heart())?;
            }
        }
        let took = cargo(self);
        for _ in 0..60 * 60 {
            let home = self.now().world.crafts.home().pos;
            if self.far(home) < 100.0 {
                break;
            }
            self.swim(home.ground().at_height(-14.0))?;
        }
        self.rest(240)?;
        let left = cargo(self);
        {
            let mut now = self.sea.now.write().expect("the world");
            now.say(format!("flew the PIKE: {took} cut, {left} still in her by the boat"));
            now.deeds.hauled |= took > 0 && left == 0;
        }
        self.tap(USE)
    }

    /// Take a part in hand, by the menu of them. Whether it is there to take.
    fn take_in_hand(&mut self, part: Part) -> Go<bool> {
        if self.now().world.crew.get(self.member).build.is_none() {
            self.tap(BUILD)?;
        }
        if self.now().world.crew.get(self.member).build.is_none_or(|own| own == part) {
            return Ok(self.now().world.crew.get(self.member).build.is_some());
        }
        self.tap(USE)?;
        let good = Good::of_part(part).expect("a part is a good");
        let picked = self.press(Press::Part(good))?;
        self.shut()?;
        self.step(Input::NONE)?;
        Ok(picked && self.now().world.crew.get(self.member).build == Some(part))
    }

    /// Look at a place, till the view is there.
    fn aim_at(&mut self, at: Vec3) -> Go {
        for _ in 0..40 {
            let (look, off) = self.look_at(at);
            self.step(Input { look, ..Input::NONE })?;
            if off < 0.02 {
                break;
            }
        }
        Ok(())
    }

    /// Set the part in hand by the first of some places to look at that takes it.
    fn set_by(&mut self, part: Part, places: &[Vec3]) -> Go<bool> {
        if !self.take_in_hand(part)? {
            return Ok(false);
        }
        for &at in places {
            self.aim_at(at)?;
            if self.now().world.ghost(self.member).is_some_and(|ghost| ghost.ok.is_ok()) {
                self.tap(FIRE)?;
                return Ok(true);
            }
        }
        let why = self.now().world.ghost(self.member).map(|ghost| ghost.ok);
        self.sea.now.write().expect("the world").say(format!("NO PLACE for {part:?}: {why:?}"));
        Ok(false)
    }

    /// Swim over a place, with a breath on the way.
    fn swim_over(&mut self, over: Vec3) -> Go {
        for _ in 0..60 * 60 {
            if self.far(over) < 8.0 || !self.wet() {
                break;
            }
            self.fight()?;
            self.breathe()?;
            self.swim(over)?;
        }
        self.breathe()
    }

    /// Found the base: over its ground with what it is made of in the stores, the first
    /// piece, the room and the hatch, and in by it.
    fn settle(&mut self) -> Go {
        self.sail(BASE_SITE.ground(), 260.0)?;
        self.dive()?;
        self.swim_over(BASE_SITE + vec3(-70.0, 0.0, 60.0))?;
        for part in BASE_PARTS {
            if has_piece(&self.now().world, part) {
                continue;
            }
            // Look over the ground till the ghost says it may stand there.
            let mut places = Vec::new();
            for up in [0.0, 12.0, 24.0, 36.0, -10.0] {
                for (x, y) in [(0.0, 0.0), (-30.0, 0.0), (30.0, 0.0), (0.0, 30.0), (0.0, -30.0), (-22.0, 14.0)] {
                    places.push(BASE_SITE + vec3(x, y, up));
                }
            }
            if !self.set_by(part, &places)? {
                break;
            }
        }
        if self.now().world.crew.get(self.member).build.is_some() {
            self.tap(BUILD)?;
        }
        self.enter_base()?;
        self.rest(60)
    }

    /// In by the base's hatch, from the water.
    fn enter_base(&mut self) -> Go {
        for _ in 0..60 * 40 {
            if !self.wet() {
                break;
            }
            self.breathe()?;
            let (base, out) = {
                let now = self.now();
                let Some(base) = now.world.crafts.bases.first() else {
                    return Ok(());
                };
                let hatch = base.pieces.iter().find(|piece| piece.part == Part::Hatch);
                (base.id, hatch.map(|hatch| base.frame.to_world(abyss::base::plan::hatch_out(hatch))))
            };
            let Some(out) = out else {
                return Ok(());
            };
            if self.prompt() == Some(Prompt::Climb { craft: base }) {
                self.tap(USE)?;
            } else {
                self.swim(out)?;
            }
        }
        Ok(())
    }

    /// Where one stands at a post of the rooms they are in.
    fn post(&self, post: Post) -> Option<Vec2> {
        let now = self.now();
        let id = now.world.crew.get(self.member).aboard()?;
        let feet = now.world.crafts.aboard(id)?.rooms(|_, stations, _| {
            stations.iter().find(|station| station.post == post).map(|station| station.feet.ground())
        });
        feet.flatten()
    }

    /// Make the large sub's main parts in the base: there, in, a fabricator set in a
    /// corner if there is none, and to its page for as long as there is enough.
    fn forge(&mut self) -> Go {
        self.sail(BASE_SITE.ground(), 260.0)?;
        self.dive()?;
        self.swim_over(BASE_SITE + vec3(-70.0, 0.0, 60.0))?;
        self.enter_base()?;
        if self.wet() || !matches!(self.at(), At::Deck { .. }) {
            return Ok(());
        }
        if !has_piece(&self.now().world, Part::Fabricator) {
            let corners: Vec<Vec3> = {
                let now = self.now();
                let base = &now.world.crafts.bases[0];
                let room = base.pieces.iter().find(|piece| piece.part == Part::Room).expect("a room");
                (0..4).map(|side| base.frame.to_world(place_of(Part::Fabricator, room.cell, side))).collect()
            };
            self.set_by(Part::Fabricator, &corners)?;
            if self.now().world.crew.get(self.member).build.is_some() {
                self.tap(BUILD)?;
            }
        }
        let Some(bench) = self.post(Post::Bench) else {
            return Ok(());
        };
        self.walk(bench)?;
        loop {
            let next = next_main_part(&self.now().world);
            let Some(good) = next else { break };
            self.tap(USE)?;
            self.press(Press::Page(Page::Workshop))?;
            if !self.press(Press::Make(good))? {
                self.shut()?;
                break;
            }
            self.shut()?;
            while !self.now().world.supply.jobs.is_empty() {
                self.rest(10)?;
            }
            self.sea.now.write().expect("the world").say(format!("made a {good:?} in the base"));
        }
        if let Some(hatch) = self.post(Post::Hatch) {
            self.walk(hatch)?;
        }
        Ok(())
    }

    /// An extractor on the ore by the boat: set, started, held against what comes till
    /// it has a load, and emptied.
    fn extract(&mut self) -> Go {
        let found = {
            let now = self.now();
            let boat = now.world.crafts.home().pos;
            let deep = may_dive(&now.world, self.member);
            (now.world.mining.near(boat.ground(), 900.0))
                .filter(|node| node.is_cut() && node.ore() == Ore::Copper && deep_enough(node.pos()) && -node.heart().z < deep && !in_cave(node.heart()))
                .filter(|node| !self.left.contains(&node.spot))
                .map(|node| (node.spot, node.heart()))
                .min_by(|(_, a), (_, b)| (*a - boat).length().total_cmp(&(*b - boat).length()))
        };
        let Some((spot, heart)) = found else {
            return self.rest(60);
        };
        self.sail(heart.ground(), NEAR_ENOUGH + 80.0)?;
        self.dive()?;
        self.swim_over(heart + vec3(-34.0, 0.0, 26.0))?;
        if self.now().world.crafts.works.drills.is_empty() {
            let set = self.set_by(Part::Extractor, &[heart, heart + vec3(0.0, 0.0, 6.0)])?;
            if self.now().world.crew.get(self.member).build.is_some() {
                self.tap(BUILD)?;
            }
            if !set {
                // Next time by another.
                self.left.push(spot);
                return Ok(());
            }
        }
        for _ in 0..60 * 240 {
            if !self.wet() || self.now().deeds.extracted {
                break;
            }
            self.fight()?;
            self.breathe()?;
            self.heal()?;
            let (to, load, on, broken) = {
                let now = self.now();
                let Some(drill) = now.world.crafts.works.drills.first() else { break };
                (drill.middle(), drill.load(), drill.on, drill.broken())
            };
            if (on && load < 8) && self.far(to) < 40.0 {
                self.step(Input::NONE)?;
                continue;
            }
            match self.prompt() {
                Some(Prompt::Work { does: Work::Start, .. }) if !on => self.tap(USE)?,
                Some(Prompt::Work { does: Work::Take, .. }) if load >= 8 => self.tap(USE)?,
                Some(Prompt::Work { does: Work::Mend, .. }) if broken => self.step(Input::NONE.holding(USE))?,
                _ => self.swim(to)?,
            }
        }
        // Off again, for they sail on.
        for _ in 0..60 * 20 {
            let Some((to, on)) = self.now().world.crafts.works.drills.first().map(|drill| (drill.middle(), drill.on)) else { break };
            if !on || !self.wet() {
                break;
            }
            if matches!(self.prompt(), Some(Prompt::Work { does: Work::Stop | Work::Take, .. })) {
                self.tap(USE)?;
            } else {
                self.swim(to)?;
            }
        }
        Ok(())
    }

    /// Out of the rooms of a base or the large sub.
    fn leave_rooms(&mut self) -> Go {
        for _ in 0..200 {
            if matches!(self.prompt(), Some(Prompt::Out { .. })) {
                return self.tap(USE);
            }
            // The hatch is what they came in by, behind them.
            self.step(Input { down: true, ..Input::NONE })?;
        }
        panic!("{} finds no way out from {:?}", self.member, self.now().world.crew.get(self.member).pos);
    }

    /// To the large sub, in, up to her helm, and under way.
    fn command(&mut self) -> Go {
        self.dive()?;
        let id = craft(&self.now().world, CraftKind::Grampus).expect("her").id;
        while self.wet() {
            self.fight()?;
            self.breathe()?;
            if self.prompt() == Some(Prompt::Climb { craft: id }) {
                self.tap(USE)?;
                continue;
            }
            let (way, body) = {
                let now = self.now();
                let frame = now.world.crafts.get(id).expect("her").frame();
                let body = now.world.body(self.member);
                let ways = grampus::WAYS_OUT.iter().map(|way| frame.to_world(*way));
                let near = |at: &Vec3| (*at - body).length();
                (ways.min_by(|a, b| near(a).total_cmp(&near(b))).expect("a way"), body)
            };
            let _ = body;
            self.swim(way)?;
        }
        if self.at() != (At::Deck { craft: id }) {
            return Ok(());
        }
        // Up the fore ladder and ahead.
        let ladder = grampus::LADDERS[0].at;
        self.walk(ladder)?;
        for _ in 0..400 {
            if self.now().world.crew.get(self.member).pos.z >= grampus::UPPER - 0.5 {
                break;
            }
            self.step(Input { a: true, ..Input::NONE })?;
        }
        self.walk(grampus::STATIONS[0].feet.ground())?;
        self.tap(USE)?;
        self.rest(60)
    }

    /// The whole of a player's play: one thing at a time, by where they are
    /// and what the crew needs.
    fn play(&mut self) -> Go {
        loop {
            let (awake, screen) = {
                let now = self.now();
                let diver = now.world.crew.get(self.member);
                (diver.awake() && diver.here(), diver.kit.screen.is_open())
            };
            if !awake {
                self.note.call = false;
                self.step(Input::NONE)?;
                continue;
            }
            if screen {
                self.shut()?;
                continue;
            }
            let (home, boat) = {
                let now = self.now();
                (now.world.crew.get(self.member).aboard().filter(|id| now.world.crafts.is_home(*id)), now.world.crafts.tender().map(|boat| boat.id))
            };
            match self.at() {
                At::Helm { .. } | At::Guns { .. } | At::Mount { .. } => self.tap(USE)?,
                // The rig is left for the boat once there is one.
                At::Deck { craft } if home == Some(craft) && boat.is_some_and(|boat| boat != craft) => self.cross()?,
                At::Deck { craft } if home == Some(craft) => self.on_deck()?,
                At::Deck { .. } => self.leave_rooms()?,
                At::Water | At::Ashore => self.in_water()?,
            }
        }
    }

    fn in_water(&mut self) -> Go {
        self.fight()?;
        self.heal()?;
        self.breathe()?;
        if !self.wet() {
            return Ok(());
        }
        let (called, full, hurt) = {
            let now = self.now();
            let diver = now.world.crew.get(self.member);
            let captain = now.world.crew.here().into_iter().min().unwrap_or(1);
            let gear = diver.gear(&now.world.tuning);
            let called = now.notes[usize::from(captain) - 1].call;
            (called, now.world.room(self.member) == 0, diver.health < gear.health * 2 / 5)
        };
        if called || full || hurt {
            self.note.errand = None;
            return self.homeward();
        }
        // Still wanted, with what all of them carry counted.
        let still = |hand: &Self, good: Good| lacking(&hand.now()).contains_key(&good);
        if let Some(good) = self.note.errand.filter(|good| still(self, *good)) {
            if self.gather(good)? {
                return Ok(());
            }
            self.note.errand = None;
        }
        // Something else that lies near, before the way back.
        let next = {
            let lacks: Vec<Good> = lacking(&self.now()).into_keys().collect();
            let body = self.body();
            lacks.into_iter().find(|&good| good != Good::Biogel && self.node_of(good, body, 300.0).is_some())
        };
        self.note.errand = next;
        if next.is_none() {
            return self.homeward();
        }
        Ok(())
    }

    fn on_deck(&mut self) -> Go {
        self.note.errand = None;
        self.dress()?;
        let (rested, first, called, deeds) = {
            let now = self.now();
            let diver = now.world.crew.get(self.member);
            let gear = diver.gear(&now.world.tuning);
            let first = self.captain() == self.member;
            let captain = usize::from(self.captain()) - 1;
            let rested = diver.health >= gear.health * 9 / 10 && diver.air >= gear.air * 9 / 10;
            (rested, first, now.notes[captain].call, now.deeds)
        };
        if first {
            if self.business()? {
                return Ok(());
            }
            let (pike, parts, large, main, forge, bit) = {
                let now = self.now();
                let world = &now.world;
                let parts = wants_base(world) && BASE_PARTS.iter().all(|part| world.has_part(*part));
                let main = next_main_part(world).is_some();
                let forge = has_piece(world, Part::Fabricator) || world.has_part(Part::Fabricator);
                (craft(world, CraftKind::Pike).is_some(), parts, craft(world, CraftKind::Grampus).is_some(), main, forge, world.has_part(Part::Extractor))
            };
            if rested && pike && !deeds.hauled {
                return self.fly();
            }
            if rested && pike && !deeds.extracted && (bit || !self.now().world.crafts.works.drills.is_empty()) {
                return self.extract();
            }
            let founded = !self.now().world.crafts.bases.is_empty();
            if rested && !deeds.housed && (parts || founded) {
                return self.settle();
            }
            if rested && founded && main && forge {
                return self.forge();
            }
            if rested && large && !deeds.sailed {
                return self.command();
            }
        } else if called {
            return self.rest(30);
        }
        if !rested {
            return self.rest(30);
        }
        if let Some((good, _)) = self.errand() {
            self.note.errand = Some(good);
            return self.dive();
        }
        if !first {
            return self.rest(30);
        }
        // Nothing they need lies near: the boat goes to where it does.
        if self.on_the_rig() {
            return self.rest(60);
        }
        let lacks: Vec<Good> = lacking(&self.now()).into_keys().collect();
        let boat = self.now().world.crafts.home().pos.ground();
        let to = (lacks.iter())
            .filter_map(|good| self.ground(*good).map(|at| (*good, at)))
            .min_by(|a, b| (a.1 - boat).length().total_cmp(&(b.1 - boat).length()));
        // One there already leaves it to a mate whose suit is good for that depth.
        if let Some((good, at)) = to.filter(|(_, at)| (*at - boat).length() > NEAR_ENOUGH) {
            self.sea.now.write().expect("the world").say(format!("sails for {good:?}, {} m off", ((at - boat).length() / 8.0) as i32));
            return self.sail(at, NEAR_ENOUGH);
        }
        self.rest(60)
    }
}

/// One session: the crew plays on from `world` until `goal`, or `minutes` of
/// play have gone by.
fn session(world: World, deeds: Deeds, players: usize, leaves: Option<(u8, u32)>, minutes: u32, goal: fn(&Now) -> bool) -> Now {
    let until = world.tick + minutes * 3600;
    let sea = Sea {
        now: RwLock::new(Now { world, notes: [Note::default(); 4], deeds, log: Vec::new(), lesson: None, lines: BTreeSet::new(), silent: 0 }),
        gate: Mutex::new(Gate {
            inputs: [Input { away: true, ..Input::NONE }; 4],
            notes: [Note::default(); 4],
            waits: 0,
            crew: players,
            turn: 0,
            over: false,
        }),
        next: Condvar::new(),
        goal,
        until,
    };
    std::thread::scope(|scope| {
        for member in 1..=players as u8 {
            let sea = &sea;
            scope.spawn(move || {
                let _falls = Falls(sea);
                let mut hand = Hand {
                    sea,
                    member,
                    note: Note::default(),
                    stuck: 0,
                    climbs: 0,
                    held: 0,
                    free: 700,
                    side: 1.0,
                    calm: 0,
                    left: Vec::new(),
                    tries: BTreeMap::new(),
                    leaves: leaves.filter(|(who, _)| *who == member).map(|(_, at)| at),
                };
                let _ = hand.pass(Input::NONE);
                let _ = hand.play();
            });
        }
    });
    sea.now.into_inner().expect("the world")
}

/// The world as the next session has it, from the save of this one: nothing
/// the crew had is lost by it.
fn kept(now: Now) -> (World, Deeds) {
    assert!(now.silent < 5, "for {} s someone was told nothing of what is next", now.silent);
    let world = &now.world;
    let save = world.save().expect("it saves");
    let next = World::load(1, world.tuning.clone(), &save).expect("the save loads");
    let all = |world: &World| {
        let mut all = world.supply.stores.clone();
        for diver in &world.crew.divers {
            for (good, count) in diver.kit.pack.lines() {
                all.add(good, count);
            }
        }
        for goods in world.supply.drops.iter().map(|drop| &drop.goods).chain(world.crafts.list.iter().map(|craft| &craft.hold)) {
            for (good, count) in goods.lines() {
                all.add(good, count);
            }
        }
        all
    };
    assert_eq!(all(&next), all(world), "goods are lost with a save");
    assert_eq!(next.supply.credits, world.supply.credits);
    assert_eq!(next.crafts.list.len(), world.crafts.list.len());
    assert_eq!(next.crafts.bases.len(), world.crafts.bases.len());
    (next, now.deeds)
}

fn first_tier(now: &Now) -> bool {
    now.world.supply.contracts.tier() > 1
}

fn has_sub(now: &Now) -> bool {
    now.deeds.hauled
}

fn all_done(now: &Now) -> bool {
    now.deeds == (Deeds { flown: true, hauled: true, extracted: true, housed: true, sailed: true })
}

/// Which game is played.
fn seed() -> u64 {
    std::env::var("GAME_SEED").ok().and_then(|seed| seed.parse().ok()).unwrap_or(7)
}

fn whole_game(players: usize) {
    let world = World::new(seed(), Tuning::default());
    let now = session(world, Deeds::default(), players, None, 60, first_tier);
    assert!(first_tier(&now), "an hour did not bring the first contracts");
    let (world, deeds) = kept(now);
    // One of a crew goes for a minute and comes back.
    let leaves = (players > 1).then_some((players as u8, world.tick + 4000));
    let now = session(world, deeds, players, leaves, 120, has_sub);
    assert!(has_sub(&now), "three hours did not bring a sub");
    let (world, deeds) = kept(now);
    let now = session(world, deeds, players, None, 300, all_done);
    assert!(now.silent < 5, "for {} s someone was told nothing of what is next", now.silent);
    let (minutes, losses) = (now.world.played / 3600, now.world.losses);
    println!("{players}: the whole game in {minutes} min of play, {losses} out cold, {:?}", now.deeds);
    assert!(all_done(&now), "{:?} after {minutes} min", now.deeds);
}

#[test]
fn a_crew_of_one_and_of_four_meet_the_first_tier() {
    for players in [1, 4] {
        let now = session(World::new(7, Tuning::default()), Deeds::default(), players, None, 60, first_tier);
        assert!(first_tier(&now), "{players} players: an hour did not bring the first contracts");
        kept(now);
    }
}

#[test]
#[ignore = "an hour or more of play: with --release"]
fn one_player_goes_from_the_boat_to_the_large_sub() {
    whole_game(1);
}

#[test]
#[ignore = "an hour or more of play: with --release"]
fn four_players_go_from_the_boat_to_the_large_sub() {
    whole_game(4);
}

#[test]
#[ignore = "an hour or more of play: with --release"]
fn two_players_go_from_the_boat_to_the_large_sub() {
    whole_game(2);
}
