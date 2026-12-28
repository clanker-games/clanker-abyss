//! The first hour in the real sea, played by a bot with a player's inputs
//! alone: off the boat, scrap and copper for the first contract, aboard, sent
//! up, a tank ordered, the pod fetched and the tank put on. It says how long
//! each part takes: `cargo test first_hour:: -- --nocapture`. With
//! `HOUR_SHOTS=out/hour` it draws each part there too.

use abyss::crew::{At, Prompt};
use abyss::lessons::{LESSONS, line};
use abyss::life::Mood;
use abyss::supply::contracts::ContractId;
use abyss::supply::gear::Slot;
use abyss::supply::goods::Good;
use abyss::supply::screens::{Page, Press, View, widgets};
use abyss::craft::{CraftKind, Does};
use abyss::ways::{heading_tilt, wrapped};
use abyss::{rig, Event, FIRE, MINE, TABLET, Tuning, USE, World};
use engine::assets::Assets;
use engine::buttons::Names;
use engine::prelude::*;
use engine::{Device, Overlay, rasterize_at};

use crate::pilot;

struct Bot {
    world: World,
    events: Vec<Event>,
    /// The steps a swim has made no way for, and those it yet goes up for.
    stuck: u32,
    climbs: u32,
    side: f32,
}

impl Bot {
    fn new() -> Bot {
        Bot {
            world: World::new(1, Tuning::default()),
            events: Vec::new(),
            stuck: 0,
            climbs: 0,
            side: 1.0,
        }
    }

    fn step(&mut self, input: Input) {
        self.world.step(&input, &mut self.events);
        if let Err(problem) = self.world.check_invariants() {
            panic!("step {}: {problem}", self.world.tick);
        }
        self.events.clear();
        let limit = 10 * 3600;
        assert!(self.world.tick < limit, "20 minutes: {:?}", self.world.lessons.now(LESSONS).map(|now| now.step.name));
    }

    fn tap(&mut self, act: Act) {
        self.step(Input::NONE.holding(act));
        self.step(Input::NONE);
    }

    /// What the lessons ask for, once they have seen this step.
    fn asked(&mut self) -> Option<&'static str> {
        self.step(Input::NONE);
        self.step(Input::NONE);
        self.world.lessons.now(LESSONS).map(|now| now.step.name)
    }

    /// The mouse's move that turns the view to a place in the world, a part
    /// of the way a step, and how far off the view is.
    fn look_at(&self, at: Vec3) -> ((i16, i16), f32) {
        let (heading, tilt) = self.world.view_of(1);
        let (want, down) = heading_tilt(at - self.world.body(1));
        let (turn, tip) = (wrapped(want - heading), down - tilt);
        let counts = |by: f32| (by * 0.4 / self.world.tuning.diver.sensitivity).clamp(-60.0, 60.0) as i16;
        ((counts(turn), counts(tip)), turn.abs().max(tip.abs()))
    }

    /// One step's swim toward a place, over and round what stands in the way.
    fn swim(&mut self, to: Vec3) {
        let was = self.world.body(1);
        let (look, off) = self.look_at(to);
        let up = self.climbs > 0;
        let input = Input {
            up: off < 1.0,
            a: up,
            left: up && self.side > 0.0,
            right: up && self.side < 0.0,
            look,
            ..Input::NONE
        };
        self.step(input);
        self.climbs = self.climbs.saturating_sub(1);
        let made = (self.world.body(1) - was).length();
        self.stuck = if made < 0.25 { self.stuck + 1 } else { 0 };
        if self.stuck > 20 {
            (self.stuck, self.climbs, self.side) = (0, 70, -self.side);
        }
    }

    fn far(&self, to: Vec3) -> f32 {
        (to - self.world.body(1)).length()
    }

    /// Up for air when it is short: straight up, and stay for a full tank.
    fn breathe(&mut self) {
        let full = self.world.crew.get(1).gear(&self.world.tuning).air;
        if self.world.crew.get(1).air > full * 2 / 5 {
            return;
        }
        while self.world.crew.get(1).air < full * 9 / 10 {
            self.step(Input { a: true, ..Input::NONE });
        }
    }

    /// Turn on what hunts them near and strike at it until it is gone.
    fn fight(&mut self) {
        for _ in 0..900 {
            let body = self.world.body(1);
            let near = (self.world.life.creatures.iter())
                .filter(|creature| creature.kind.hunts() && creature.mood != Mood::Roam)
                .map(|creature| (creature.pos, (creature.pos - body).length()))
                .filter(|(_, far)| *far < 70.0)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let Some((at, far)) = near.filter(|_| self.world.crew.get(1).at == At::Water) else {
                return;
            };
            let (look, _) = self.look_at(at);
            let input = if far < 24.0 { Input::NONE.holding(FIRE) } else { Input::NONE };
            self.step(Input { look, ..input });
        }
    }

    /// Walk on the deck to a place in the boat's own frame, or the rig's.
    fn walk(&mut self, to: Vec2) {
        for _ in 0..1200 {
            let diver = self.world.crew.get(1);
            let feet = diver.pos.ground();
            if (to - feet).length() < 3.0 || diver.at == At::Water {
                return;
            }
            let rig = self.world.crafts.rig().id;
            let go = if diver.aboard() == Some(rig) { pilot::on_foot(feet, to) } else { to } - feet;
            let turn = wrapped(trig::atan2(go.y, go.x) - diver.heading);
            let count = (turn * 0.4 / self.world.tuning.diver.sensitivity).clamp(-60.0, 60.0) as i16;
            self.step(Input {
                up: turn.abs() < 0.3,
                look: (count, 0),
                ..Input::NONE
            });
        }
        panic!("the deck stops them at {:?}, on the way to {to:?}", self.world.crew.get(1).pos);
    }

    /// Gather a good, cut or taken by hand, until the pack has so many.
    fn gather(&mut self, good: Good, count: u32) {
        let (mut last, mut tries, mut left) = (u32::MAX, 0, Vec::new());
        while self.world.crew.get(1).kit.pack.count(good) < count && self.world.room(1) > 0 {
            self.fight();
            self.breathe();
            let body = self.world.body(1);
            let node = (self.world.mining.near(body.ground(), 900.0))
                .filter(|node| Good::of_ore(node.ore()) == good && !left.contains(&node.spot))
                .min_by(|a, b| self.far(a.heart()).total_cmp(&self.far(b.heart())))
                .unwrap_or_else(|| panic!("no {good:?} near {body:?}"));
            let heart = node.heart();
            // One out of reach, in a crack or behind a rock, is left there.
            if last == node.spot { tries += 1 } else { (last, tries) = (node.spot, 0) }
            if tries > 900 {
                left.push(node.spot);
            }
            let tuning = &self.world.tuning;
            if node.is_cut() {
                let cutter = self.world.cutter(1);
                let aimed = cutter.and_then(|cutter| self.world.mining.target(&cutter, &tuning.laser));
                if aimed.is_some_and(|aimed| aimed.spot == node.spot) {
                    let (look, _) = self.look_at(heart);
                    self.step(Input { look, ..Input::NONE.holding(MINE) });
                    continue;
                }
            } else if self.world.prompt(1) == Some(Prompt::Take { spot: node.spot, ore: node.ore() }) {
                self.tap(USE);
                continue;
            }
            self.swim(heart);
        }
    }

    /// Off the rig by the gate on the reef's side, or aft by a boat's steps, and in.
    fn dive(&mut self) {
        if self.world.crafts.tender().is_none() {
            self.walk(vec2(-122.0, -7.0));
            self.walk(vec2(-160.0, -7.0));
            return;
        }
        self.walk(vec2(-66.0, 0.0));
        self.walk(vec2(-130.0, 0.0));
    }

    /// Back to the boat and up its ladder.
    fn aboard(&mut self) {
        while self.world.crew.get(1).at == At::Water {
            self.fight();
            self.breathe();
            if matches!(self.world.prompt(1), Some(Prompt::Climb { .. })) {
                self.tap(USE);
                continue;
            }
            // By the stern, just under the surface.
            let stern = match self.world.crafts.tender() {
                Some(boat) => boat.pose(self.world.tick).to_world(vec3(-119.0, 0.0, -5.0)),
                // Or by the rig's ladders on the reef's side.
                None => rig::AT + vec3(-138.0, -24.0, -5.0),
            };
            self.swim(stern);
        }
    }

    /// Walk to a station and use it.
    fn station(&mut self, does: Does) {
        let home = self.world.crafts.home();
        let to = home.kind.stations().iter().find(|station| station.does == does).expect("the station").to;
        self.walk(to.ground());
        self.tap(USE);
        assert!(self.world.crew.get(1).kit.screen.is_open(), "{does:?} opens a page");
    }

    /// Bring the pointer to a widget with the mouse, and press.
    fn press(&mut self, press: Press) {
        for _ in 0..400 {
            let diver = self.world.crew.get(1);
            let place = self.world.supply_place(1);
            let view = View {
                supply: &self.world.supply,
                kit: &diver.kit,
                place: &place,
                tuning: &self.world.tuning.supply,
            };
            let on = (widgets(&diver.kit.screen, &view).into_iter())
                .find(|widget| widget.press == press)
                .unwrap_or_else(|| panic!("{press:?} is not on the page"));
            let go = on.rect.center() - diver.kit.screen.cursor;
            if go.length() < 3.0 {
                assert!(on.live, "{press:?} does nothing now");
                self.tap(FIRE);
                return;
            }
            let count = |by: f32| (by / self.world.tuning.supply.cursor).clamp(-40.0, 40.0) as i16;
            self.step(Input {
                look: (count(go.x), count(go.y)),
                ..Input::NONE
            });
        }
        panic!("the pointer never came to {press:?}");
    }

    fn say(&self, what: &str) {
        eprintln!("{:>5.1} min  {what}", self.world.tick as f32 / 3600.0);
        self.shot(what);
    }

    /// A picture of what they see now, where pictures are asked for.
    fn shot(&self, name: &str) {
        let Ok(folder) = std::env::var("HOUR_SHOTS") else { return };
        let folder = std::path::Path::new(&folder);
        std::fs::create_dir_all(folder).expect("a folder");
        let assets = Assets::load(World::ASSETS).expect("the assets");
        let mut list = DrawList::new();
        self.world.draw(&mut list);
        list.name_marks(&Names::begin(World::ACTIONS, Device::Keyboard));
        let file = format!("{:05} {name}.png", self.world.tick).replace(' ', "_");
        let frame = rasterize_at(&list, &assets, World::CANVAS_SIZE, Overlay::Off);
        frame.write_png(folder.join(file), 1).expect("a picture");
    }
}

#[test]
fn a_new_player_can_gather_send_order_fetch_and_wear() {
    let mut bot = Bot::new();
    bot.step(Input::NONE);
    assert_eq!(bot.asked(), Some("first_dive"));
    bot.dive();
    assert_eq!(bot.world.crew.get(1).at, At::Water);
    bot.say("in the water");
    bot.gather(Good::Copper, 6);
    bot.say("six copper");
    bot.gather(Good::Scrap, 6);
    bot.say("six scrap");
    assert_eq!(bot.asked(), Some("first_stow"));
    bot.aboard();
    bot.step(Input::NONE);
    assert_eq!(bot.asked(), Some("first_send"));
    bot.station(Does::Orders);
    assert_eq!(bot.world.crew.get(1).kit.screen.page, Some(Page::Contracts));
    bot.shot("contracts");
    bot.press(Press::Send(ContractId::FirstClaim));
    assert!(bot.world.supply.contracts.is_met(ContractId::FirstClaim));
    bot.say("the first contract");
    assert_eq!(bot.asked(), Some("first_order"));
    bot.press(Press::Page(Page::Orders));
    let shelf = bot.world.crew.get(1).kit.screen.shelf;
    let gear = abyss::supply::screens::Shelf::Of(Good::SteelTank.class());
    if shelf != gear {
        bot.press(Press::Shelf(gear));
    }
    bot.press(Press::Buy(Good::SteelTank));
    bot.shot("orders");
    bot.press(Press::Launch);
    bot.shot("ordered");
    bot.tap(USE);
    assert_eq!(bot.asked(), Some("first_fetch"));
    // It falls, and they watch it from the rail.
    bot.walk(vec2(-118.0, -7.0));
    while bot.world.supply.drops[0].lands > bot.world.tick {
        let drop = &bot.world.supply.drops[0];
        let sky = drop.pos(bot.world.tick, &bot.world.tuning.supply.drop);
        let look = sky.map_or((0, 0), |sky| bot.look_at(sky).0);
        if sky.is_some() && drop.seconds(bot.world.tick).is_multiple_of(2) && bot.world.tick.is_multiple_of(60) {
            bot.shot("drop");
        }
        bot.step(Input { look, ..Input::NONE });
    }
    bot.dive();
    while bot.world.crew.get(1).kit.pack.count(Good::SteelTank) == 0 {
        bot.fight();
        bot.breathe();
        if bot.world.prompt(1) == Some(Prompt::Pod) {
            bot.tap(USE);
        } else {
            let pod = bot.world.supply.drops[0].at.at_height(-6.0);
            if bot.far(pod) > 12.0 { bot.swim(pod) } else { bot.step(Input::NONE) }
        }
    }
    bot.say("the pod is open");
    assert_eq!(bot.asked(), Some("first_wear"));
    bot.tap(TABLET);
    bot.shot("pack");
    bot.press(Press::Packed(Good::SteelTank));
    assert_eq!(bot.world.crew.get(1).kit.worn.at(Slot::Tank), Some(Good::SteelTank));
    bot.tap(TABLET);
    bot.say("a better tank");
    assert_eq!(bot.asked(), None);
    assert!(bot.world.crew.get(1).gear(&bot.world.tuning).air > 45 * 60);
    // No lesson is left, and the line goes on: what the next contract wants,
    // down to what lies on the seabed.
    let told = |bot: &Bot| line(&bot.world, 1).map(|(text, _, _)| text).unwrap_or_default();
    assert_eq!(told(&bot), "Gather 6 scrap, 6 copper, 4 silica");
    bot.gather(Good::Silica, 4);
    bot.shot("silica for the next");
    loop {
        let pack = bot.world.crew.get(1).kit.pack.clone();
        let Some(&(good, count)) = bot.world.supply.needs(ContractId::WorkingKit, &pack).gather.first() else {
            break;
        };
        if bot.world.room(1) == 0 {
            // What hunted them has filled the pack: home with it first.
            assert_eq!(told(&bot), "Your pack is full: take it aboard");
            bot.aboard();
            bot.dive();
        }
        bot.gather(good, pack.count(good) + count);
    }
    assert_eq!(told(&bot), "Climb up on the rig: you have all for Working kit");
    bot.aboard();
    bot.step(Input::NONE);
    assert_eq!(told(&bot), "Make the parts for Working kit");
    bot.shot("make the parts");
    bot.station(Does::Orders);
    if bot.world.crew.get(1).kit.screen.page != Some(Page::Contracts) {
        bot.press(Press::Page(Page::Contracts));
    }
    bot.shot("parts");
    bot.press(Press::Parts(ContractId::WorkingKit));
    bot.shot("parts pressed");
    assert_eq!(bot.world.supply.jobs.len(), 8, "one press makes all of them");
    while !bot.world.supply.jobs.is_empty() {
        bot.step(Input::NONE);
    }
    bot.press(Press::Send(ContractId::WorkingKit));
    bot.shot("working kit sent");
    bot.tap(USE);
    bot.shot("footing next");
    bot.say("the second contract");
    assert_eq!(bot.world.losses, 0, "they went out cold on the way");
}

#[test]
fn a_patch_kit_mends_the_hull_beside_a_diver_and_is_kept_where_none_needs_it() {
    let tuning = Tuning {
        start: "sub".into(),
        ..Tuning::default()
    };
    let mut bot = Bot::new();
    bot.world = World::new(1, tuning);
    let sub = bot.world.crafts.list.iter().position(|craft| !craft.kind.walked()).expect("the sub");
    let at = bot.world.crafts.list[sub].pos + vec3(0.0, 26.0, 0.0);
    let diver = bot.world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Water, at);
    diver.kit.pack.add(Good::Patch, 2);
    let whole = bot.world.crafts.list[sub].hull.points;
    let used = |bot: &mut Bot| {
        bot.tap(TABLET);
        bot.press(Press::Packed(Good::Patch));
        bot.tap(TABLET);
    };
    used(&mut bot);
    assert_eq!(bot.world.crew.get(1).kit.pack.count(Good::Patch), 2);
    bot.world.crafts.list[sub].hull.points = 10;
    used(&mut bot);
    assert_eq!(bot.world.crew.get(1).kit.pack.count(Good::Patch), 1);
    assert!(bot.world.crafts.list[sub].hull.points >= 70.min(whole));
}

/// Order a vessel at the console and let it land: the bot, and the craft.
fn delivered(good: Good, lengths: f32) -> Bot {
    let mut bot = Bot::new();
    bot.world = World::new(1, Tuning {
        start: "shop".into(),
        ..Tuning::default()
    });
    for contract in abyss::supply::contracts::CONTRACTS {
        bot.world.supply.contracts.met.insert(contract.id);
    }
    // Where the boat lies among the reef there may be no room for a large one.
    bot.world.crafts.list[0].pos = abyss::seabed::BLUE_HOLE.at_height(0.0) + vec3(0.0, lengths, 0.0);
    bot.step(Input::NONE);
    bot.station(Does::Orders);
    bot.press(Press::Page(Page::Orders));
    bot.press(Press::Shelf(abyss::supply::screens::Shelf::Of(good.class())));
    bot.press(Press::Buy(good));
    bot.shot(&format!("order {good:?}"));
    bot.press(Press::Launch);
    bot.tap(USE);
    assert!(bot.world.supply.drops.iter().any(|drop| drop.vessel == Some(good)), "{:?}", bot.world.crew.get(1).kit.screen.said);
    while let Some(drop) = bot.world.supply.drops.first() {
        let tick = bot.world.tick;
        let sky = drop.pos(tick, &bot.world.tuning.supply.drop);
        let left = drop.lands.saturating_sub(tick);
        let look = sky.map_or((0, 0), |sky| bot.look_at(sky).0);
        if left > 0 && left < 400 && left.is_multiple_of(120) {
            bot.shot(&format!("{good:?} comes down"));
        }
        bot.step(Input { look, ..Input::NONE });
    }
    bot
}

#[test]
fn a_small_and_a_large_sub_come_down_from_orbit_and_float() {
    for (good, kind, off) in [(Good::Pike, CraftKind::Pike, 0.0), (Good::Grampus, CraftKind::Grampus, 0.0)] {
        let bot = delivered(good, off);
        let craft = bot.world.crafts.list.iter().find(|craft| craft.kind == kind);
        let craft = craft.unwrap_or_else(|| panic!("the {good:?} is a craft"));
        assert!(craft.whole() && craft.pos.z > -40.0, "{:?}", craft.pos);
        bot.shot(&format!("{good:?} floats"));
    }
}
