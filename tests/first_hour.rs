//! The first hour in the real sea, played by a bot with a player's inputs
//! alone: off the boat, scrap and copper for the first contract, aboard, sent
//! up, a tank ordered, the pod fetched and the tank put on. It says how long
//! each part takes: `cargo test --test first_hour -- --nocapture`.

use abyss::crew::{At, Prompt};
use abyss::lessons::LESSONS;
use abyss::life::Mood;
use abyss::supply::contracts::ContractId;
use abyss::supply::gear::Slot;
use abyss::supply::goods::Good;
use abyss::supply::screens::{Page, Press, View, widgets};
use abyss::craft::Does;
use abyss::ways::{heading_tilt, wrapped};
use abyss::{Event, FIRE, MINE, TABLET, Tuning, USE, World};
use engine::prelude::*;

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
        for event in &self.events {
            if std::env::var("BOT").is_ok() && matches!(event, Event::Bitten { .. } | Event::BlackedOut { .. } | Event::Supply { .. }) {
                let diver = self.world.crew.get(1);
                eprintln!("{} {event:?} health {} air {}", self.world.tick, diver.health, diver.air);
            }
        }
        if std::env::var("BOT").is_ok() && self.world.tick.is_multiple_of(600) {
            let diver = self.world.crew.get(1);
            eprintln!("{} {:?} {:?} {:?} {:?}", self.world.tick, diver.pos, diver.kit.pack, self.world.prompt(1), diver.air);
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

    /// Walk on the deck to a place in the boat's own frame.
    fn walk(&mut self, to: Vec2) {
        for _ in 0..1200 {
            let diver = self.world.crew.get(1);
            let go = to - diver.pos.ground();
            if go.length() < 3.0 || diver.at == At::Water {
                return;
            }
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
        while self.world.crew.get(1).kit.pack.count(good) < count {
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
                if std::env::var("BOT").is_ok() {
                    eprintln!("left {node:?} at {heart:?}, {} off", self.far(heart));
                }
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
            let stern = self.world.crafts.home().pose(self.world.tick).to_world(vec3(-95.0, 0.0, -5.0));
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
    }
}

#[test]
fn a_new_player_can_gather_send_order_fetch_and_wear() {
    let mut bot = Bot::new();
    bot.step(Input::NONE);
    assert_eq!(bot.asked(), Some("first_dive"));
    // Aft by the steps, and in.
    bot.walk(vec2(-66.0, 0.0));
    bot.walk(vec2(-130.0, 0.0));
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
    bot.press(Press::Launch);
    bot.tap(USE);
    assert_eq!(bot.asked(), Some("first_fetch"));
    // It falls while they go in again.
    bot.walk(vec2(-66.0, 0.0));
    bot.walk(vec2(-130.0, 0.0));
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
    bot.press(Press::Packed(Good::SteelTank));
    assert_eq!(bot.world.crew.get(1).kit.worn.at(Slot::Tank), Some(Good::SteelTank));
    bot.tap(TABLET);
    bot.say("a better tank");
    assert_eq!(bot.asked(), Some("workshop_make"));
    assert!(bot.world.crew.get(1).gear(&bot.world.tuning).air > 45 * 60);
    assert_eq!(bot.world.losses, 0, "they went out cold on the way");
}
