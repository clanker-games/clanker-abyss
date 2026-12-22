//! Abyss Miner: a crew of up to four divers on a boat, seen in 3D. They dive
//! for ore, the noise of cutting it calls the creatures of its depth, and
//! they fight those off. The deeper the water, the richer the ore and the
//! harder what guards it. What is brought aboard is banked, and buys more.
//!
//! Each part is a module: [`crew`] the divers, [`craft`] whatever they board,
//! drive or walk in, [`boat`] and [`sub`] two kinds of it, [`seabed`] the
//! floor and what stands on it, [`life`] the creatures, [`mining`] the ore,
//! the cutters and their noise, [`arms`] torpedoes, [`water`] the water's
//! look, [`supply`] all that is bought, made, carried and worn, [`save`] what is kept between sessions, and [`hud`] what is
//! drawn over the scene. This file holds the state, the tuning, the events
//! and the order of a step.
//!
//! Its tuning is `tuning.toml`, its asset files are in `assets/`, and its
//! tests are in `tests/`. `cargo sim` runs it headless; `cargo play` opens
//! its window.

pub mod arms;
pub mod base;
pub mod beasts;
pub mod boat;
pub mod craft;
pub mod crew;
pub mod figure;
pub mod hud;
pub mod life;
pub mod mining;
pub mod save;
pub mod seabed;
pub mod sub;
pub mod supply;
pub mod voices;
pub mod water;
pub mod ways;

use std::f32::consts::PI;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use arms::{Arms, Shot, Torpedo, TorpedoTuning};
use boat::BoatTuning;
use craft::{Craft, CraftKind, Crafts, Part};
use crew::{At, Crew, DiverTuning, Prompt, SEATS, SWIM_TOP};
use life::{Kind, Life, LifeTuning, Prey, Quarry};
use mining::{Cutter, LaserTuning, Mining};
use seabed::{DEEPEST, Ore, SHALLOWS_END, SLOPE_END, START_BOAT, Zone};
use sub::{CameraTuning, SubTuning};
use supply::goods::Good;
use supply::{Supply, SupplyEvent, SupplyTuning};
use water::{Bubble, WaterTuning};
use ways::{facing, pointing};

/// The canvas: a scene wants the room.
pub const CANVAS_SIZE: (u32, u32) = (640, 360);

/// Where a game begins: the crew comes aboard the boat as their seats are
/// taken. Any other start is a scenario of [`World::stage`].
pub const START: &str = "boat";

/// The numbers a person tunes while watching, a table a system.
///
/// `tuning.toml` is the only place the values live. It is embedded here as the
/// default, `play` watches it on disk, and `sim` replaces or overrides it per run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    /// Where the game starts: `boat`, or a scenario of [`World::stage`].
    pub start: String,
    pub diver: DiverTuning,
    pub boat: BoatTuning,
    pub sub: SubTuning,
    pub camera: CameraTuning,
    pub water: WaterTuning,
    pub laser: LaserTuning,
    pub torpedo: TorpedoTuning,
    pub life: LifeTuning,
    pub supply: SupplyTuning,
    pub vessels: craft::VesselTuning,
    pub base: base::BaseTuning,
}

impl Default for Tuning {
    /// The embedded `tuning.toml`. Panics if that file is not a complete tuning,
    /// which any test that makes a world would catch.
    fn default() -> Self {
        match parse_tuning(include_str!("../tuning.toml")) {
            Ok(tuning) => tuning,
            Err(error) => panic!("tuning.toml: {error}"),
        }
    }
}

/// A place in an event, for its sound: x, y and z.
pub type Place3 = [f32; 3];

/// A fact the game emits during a step. One that concerns a diver names the
/// member; one that is heard where it happens has the place.
///
/// As JSON: `{"type":"mined","member":1,"node":4,"ore":"copper","left":3,"at":[..]}`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// A member took a seat and came aboard, or left theirs.
    Joined { member: u8, seat: u8 },
    Left { member: u8 },
    /// A diver went from a deck into the water, or came out of it.
    Dived { member: u8, at: Place3 },
    Boarded { member: u8, craft: u32, at: Place3 },
    /// A shot left.
    Fired { shot: Shot, member: u8, at: Place3 },
    /// A member tried to fire with none left.
    Dry { member: u8, at: Place3 },
    /// A torpedo burst here.
    Exploded { at: Place3 },
    /// A shot hurt a creature, which has this much left.
    Hit { creature: u32, hp: i32, at: Place3 },
    Killed { creature: u32, kind: Kind, at: Place3 },
    /// A cutter cut a shard from a node, which has this many left.
    Mined { member: u8, node: u32, ore: Ore, left: u32, at: Place3 },
    /// A cutter was held on a node with no room for what it cuts.
    HoldFull { member: u8 },
    /// This many creatures heard the cutting, or a blast, and hunt.
    Alerted { count: u32, at: Place3 },
    /// A creature saw prey and hunts.
    Spotted { creature: u32, kind: Kind, at: Place3 },
    /// A shard cut in deep water called a creature from out of sight.
    Called { creature: u32, kind: Kind, at: Place3 },
    Bitten { creature: u32, kind: Kind, damage: i32, who: Quarry, at: Place3 },
    /// A diver's tank is down to a quarter.
    AirLow { member: u8, at: Place3 },
    /// A diver went out cold, with this many pieces of ore lost.
    BlackedOut { member: u8, ore: u32, at: Place3 },
    /// They woke aboard, or a friend revived them.
    Woke { member: u8 },
    Revived { member: u8, by: u8, at: Place3 },
    /// A craft's hull was lost.
    CraftLost { craft: u32, kind: CraftKind, at: Place3 },
    /// A sub's hold was emptied into the crew's stores.
    Banked { pieces: u32, at: Place3 },
    /// Something of supply, and where it is heard from. As JSON its type is
    /// its own: `{"type":"ordered","by":1,"cost":40,"drops":1,"at":[..]}`.
    #[serde(untagged)]
    Supply {
        #[serde(flatten)]
        what: SupplyEvent,
        at: Place3,
    },
}

/// The whole state of the game, a field or two a system.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    /// The steps taken this session, and in every session of this world.
    pub tick: u32,
    pub played: u32,
    pub ids: Ids,
    pub crew: Crew,
    pub crafts: Crafts,
    pub supply: Supply,
    pub life: Life,
    pub mining: Mining,
    pub arms: Arms,
    pub bubbles: Vec<Bubble>,
    pub kills: u32,
    /// Times a diver went out cold or a craft was lost.
    pub losses: u32,
    /// The pieces of ore ever cut, and the deepest a diver has been.
    pub mined: u32,
    pub deepest: f32,
}

/// The game's own actions, by name. New ones go at the end of
/// [`World::ACTIONS`].
pub const FIRE: Act = Act::of(World::ACTIONS, "fire");
pub const MINE: Act = Act::of(World::ACTIONS, "mine");
pub const USE: Act = Act::of(World::ACTIONS, "use");
pub const TABLET: Act = Act::of(World::ACTIONS, "tablet");
pub const BUILD: Act = Act::of(World::ACTIONS, "build");
pub const LAMP: Act = Act::of(World::ACTIONS, "lamp");

impl World {
    /// The cutter in a diver's hand, or the laser of the sub they pilot. None
    /// for one who has neither to hand: on a deck, or at the boat's wheel.
    pub fn cutter(&self, member: u8) -> Option<Cutter> {
        let diver = self.crew.get(member);
        if !diver.awake() {
            return None;
        }
        match diver.at {
            At::Water => {
                let gear = diver.gear(&self.tuning);
                let way = facing(diver.heading, diver.tilt);
                Some(Cutter {
                    by: member,
                    nose: diver.pos + way * 6.0,
                    from: diver.pos,
                    facing: way,
                    range: gear.cut_range,
                    power: gear.cut_power,
                })
            }
            At::Helm { craft } => {
                let craft = self.crafts.get(craft).filter(|c| c.kind == CraftKind::Pike && c.whole())?;
                Some(Cutter {
                    by: member,
                    nose: sub::nose(craft),
                    from: craft.pos,
                    facing: facing(craft.heading, craft.tilt),
                    range: self.tuning.laser.range,
                    power: 10,
                })
            }
            At::Deck { .. } => None,
        }
    }

    /// The places a diver has room for: in the sub they pilot, or on
    /// them.
    pub fn room(&self, member: u8) -> u32 {
        let diver = self.crew.get(member);
        match diver.helm().and_then(|id| self.crafts.get(id)) {
            Some(craft) => self.tuning.sub.hold.saturating_sub(craft.held()),
            None => diver.kit.room(&self.tuning.supply),
        }
    }

    /// Whether a craft is near enough the boat to be mended, loaded and
    /// emptied.
    pub fn serviced(&self, craft: &Craft) -> bool {
        craft.whole()
            && craft.kind != CraftKind::Tender
            && (craft.pos - self.crafts.home().pos).length() <= self.tuning.boat.reach
    }

    /// Whether nothing hunts at a place: it is by the boat.
    fn safe(&self, at: Vec3) -> bool {
        (at - self.crafts.home().pos).length() <= self.tuning.boat.safe
    }

    /// What the creatures may hunt now: divers in the water, and subs with
    /// someone in them.
    fn prey(&self) -> Vec<Prey> {
        let divers = (self.crew.divers.iter())
            .filter(|diver| diver.awake() && diver.at == At::Water)
            .map(|diver| Prey {
                who: Quarry::Diver(diver.member),
                pos: diver.pos,
                radius: crew::FIGURE.radius,
            });
        let crafts = (self.crafts.list.iter())
            .filter(|craft| craft.kind == CraftKind::Pike && craft.whole())
            .filter(|craft| self.crew.pilot(craft.id).is_some())
            .map(|craft| Prey {
                who: Quarry::Craft(craft.id),
                pos: craft.pos,
                radius: self.tuning.sub.radius,
            });
        divers.chain(crafts).filter(|prey| !self.safe(prey.pos)).collect()
    }

    /// Put a craft in the sea: the way every new one comes. Its id.
    pub fn add_craft(&mut self, kind: CraftKind, pos: Vec3, heading: f32) -> u32 {
        let id = self.ids.next_id();
        self.crafts.list.push(Craft::new(id, kind, pos, heading, &self.tuning));
        id
    }

    /// Set a scenario up, for a test, a screenshot or a try in the window,
    /// with member 1 in seat 0: `deck`, on the boat; `dive`, a diver at a node
    /// of copper, facing it; `sub`, on the boat with a sub beside it; `ore`,
    /// `slope` and `trench`, in a sub at copper, at cobalt and at lumen;
    /// `hunt`, in the sub at the copper with a snapper coming.
    fn stage(&mut self, name: &str) {
        self.come_aboard(1, 0);
        let ore = match name {
            "deck" => return,
            "sub" => {
                let boat = self.crafts.home().pos;
                self.add_craft(CraftKind::Pike, boat + vec3(-60.0, -60.0, -20.0), 0.0);
                return;
            }
            "ore" | "hunt" | "dive" => Ore::Copper,
            "slope" => Ore::Cobalt,
            "trench" => Ore::Lumen,
            _ => panic!(
                "tuning.toml: start = \"{name}\" is no scenario: \
                 boat, deck, dive, sub, ore, slope, trench or hunt"
            ),
        };
        let dive = name == "dive";
        let (radius, off) = if dive { (3.0, 26.0) } else { (self.tuning.sub.radius, 56.0) };
        // The node nearest the boat that is well away from it, where things
        // hunt, and has room beside it.
        let boat = self.crafts.home().pos;
        let away = self.tuning.boat.safe + 120.0;
        let mut nodes: Vec<&mining::Node> = (self.mining.nodes.iter())
            .filter(|node| node.ore == ore && (node.pos() - boat).length() > away)
            .collect();
        nodes.sort_by(|a, b| {
            let far = |node: &mining::Node| (node.pos() - boat).length();
            far(a).total_cmp(&far(b)).then(a.id.cmp(&b.id))
        });
        let found = nodes.into_iter().find_map(|node| {
            let heart = node.heart();
            (0..8).find_map(|way| {
                let out = Vec2::from_angle(PI / 2.0 + way as f32 * PI / 4.0) * off;
                let at = heart + out.at_height(off * 0.35);
                (!seabed::blocked(at, radius) && !seabed::floor_between(at, heart))
                    .then_some((at, heart))
            })
        });
        let Some((at, heart)) = found else {
            panic!("no node of {ore:?} has room beside it");
        };
        if dive {
            let (heading, tilt) = ways::heading_tilt(heart - at);
            let diver = self.crew.get_mut(1);
            diver.at = At::Water;
            diver.pos = at;
            diver.heading = heading;
            diver.tilt = tilt;
        } else {
            let id = self.add_craft(CraftKind::Pike, at, 0.0);
            let tuning = self.tuning.sub.clone();
            if let Some(craft) = self.crafts.get_mut(id) {
                sub::face(craft, heart, &tuning);
            }
            let diver = self.crew.get_mut(1);
            diver.at = At::Helm { craft: id };
            diver.pos = Vec3::ZERO;
        }
        // Nothing starts on top of them.
        let keep = self.tuning.life.lose * 0.5;
        self.life.creatures.retain(|creature| (creature.pos - at).length() > keep);
        if name == "hunt" {
            // It comes from the side the basin's middle is on, from behind.
            let middle = vec2(seabed::LAND / 2.0, seabed::LAND / 2.0);
            let from = at + (middle - at.ground()).normalized().at_height(0.0) * 150.0;
            self.life.loose(&mut self.ids, &self.tuning.life, Kind::Snapper, from);
        }
    }

    /// What a diver's hands do this step: supply's pages and weapons, the
    /// torpedoes, and `use`. An open page has the input alone.
    fn act(&mut self, member: u8, events: &mut Vec<Event>) {
        let diver = self.crew.get(member);
        if diver.out > 0 {
            return;
        }
        let (fires, uses) = (diver.holds(FIRE), diver.presses(USE));
        if diver.presses(LAMP) {
            let diver = self.crew.get_mut(member);
            diver.lamp = !diver.lamp;
        }
        let prompt = self.prompt(member);
        if self.supply_turn(member, events).busy {
            return;
        }
        if fires {
            self.fire(member, events);
        }
        let Some(prompt) = prompt.filter(|_| uses) else {
            return;
        };
        self.use_prompt(member, prompt);
        let at = self.body(member).into();
        match prompt {
            Prompt::Climb { craft } | Prompt::Board { craft } => {
                events.push(Event::Boarded { member, craft, at });
            }
            Prompt::Revive { member: mate } => {
                events.push(Event::Revived { member: mate, by: member, at });
            }
            Prompt::LeaveHelm { .. } if self.crew.get(member).at == At::Water => {
                events.push(Event::Dived { member, at });
            }
            _ => {}
        }
    }

    /// Fire a torpedo of the sub a diver pilots. What is in their own hand
    /// is supply's.
    fn fire(&mut self, member: u8, events: &mut Vec<Event>) {
        let Some(id) = self.crew.get(member).helm() else {
            return;
        };
        let tuning = &self.tuning.torpedo;
        let Some(craft) = (self.crafts.get_mut(id))
            .filter(|craft| craft.kind == CraftKind::Pike && craft.whole() && craft.fire_wait == 0)
        else {
            return;
        };
        craft.fire_wait = tuning.wait;
        let from = sub::nose(craft);
        if craft.torpedoes == 0 {
            events.push(Event::Dry { member, at: from.into() });
            return;
        }
        craft.torpedoes -= 1;
        let torpedo = Torpedo {
            id: 0,
            shot: Shot::Torpedo,
            by: member,
            pos: from,
            way: facing(craft.heading, craft.tilt),
            left: tuning.life,
        };
        self.arms.fire(&mut self.ids, torpedo, events);
    }

    /// The cutters' part of a step, and what hears them.
    fn cut(&mut self, here: &[u8], events: &mut Vec<Event>) {
        let mut cutters = Vec::new();
        for &member in here {
            let mines = self.crew.get(member).holds(MINE);
            let cutter = self.cutter(member).filter(|_| mines);
            let room = self.room(member) > 0;
            let full = !room && cutter.is_some_and(|c| self.mining.target(&c, &self.tuning.laser).is_some());
            let diver = self.crew.get_mut(member);
            if full && !diver.full {
                events.push(Event::HoldFull { member });
            }
            diver.full = full;
            cutters.extend(cutter.filter(|_| room));
        }
        for cut in self.mining.step(&cutters, &self.tuning.laser, events) {
            let safe = self.safe(cut.at);
            if !safe {
                let count = self.life.alert(cut.at, self.mining.heard(&self.tuning.laser));
                if count > 0 {
                    events.push(Event::Alerted { count, at: cut.at.into() });
                }
            }
            if self.tick.is_multiple_of(6) {
                water::bubble(&mut self.bubbles, cut.at, self.tick);
            }
            let Some(ore) = cut.loose else {
                continue;
            };
            let good = Good::of_ore(ore);
            let diver = self.crew.get_mut(cut.by);
            diver.kit.note_goods(good, 1);
            match diver.helm().and_then(|id| self.crafts.get_mut(id)) {
                Some(craft) => craft.hold.add(good, 1),
                None => {
                    diver.kit.gather(good, 1, &self.tuning.supply);
                }
            }
            self.mined += 1;
            // The deeper the cut, the likelier it calls one more from the dark.
            let body = self.body(cut.by);
            let chance = self.tuning.laser.calls * (-body.z / DEEPEST).clamp(0.0, 1.0);
            let angle = self.rng.range_f32(-PI, PI);
            let called = self.rng.chance(chance);
            if called && !safe && self.life.creatures.len() < self.tuning.life.most {
                let kind = Kind::of(Zone::of(-body.z));
                let from = body + Vec2::from_angle(angle).at_height(0.2) * 330.0;
                let creature = self.life.loose(&mut self.ids, &self.tuning.life, kind, from);
                events.push(Event::Called { creature, kind, at: from.into() });
            }
        }
    }

    /// Take the bites of a step from what they bit.
    fn bitten(&mut self, bites: &[(Quarry, i32)], events: &mut Vec<Event>) {
        for &(who, damage) in bites {
            match who {
                // One who is hurt past the last goes out cold as they breathe.
                Quarry::Diver(member) => {
                    let diver = self.crew.get_mut(member);
                    let stops = diver.kit.stats(&self.tuning.supply).armor;
                    diver.health -= ((damage as f32 * (1.0 - stops)).round() as i32).max(1);
                }
                Quarry::Craft(id) => {
                    let Some(craft) = self.crafts.get_mut(id).filter(|craft| craft.whole()) else {
                        continue;
                    };
                    craft.hull = (craft.hull - damage).max(0);
                    if craft.hull > 0 {
                        continue;
                    }
                    craft.sinking = self.tuning.sub.sinks.max(1);
                    let craft = craft.clone();
                    self.losses += 1;
                    events.push(Event::CraftLost { craft: id, kind: craft.kind, at: craft.pos.into() });
                    // Whoever was in it swims.
                    let aboard: Vec<u8> = (self.crew.divers.iter())
                        .filter(|diver| diver.aboard() == Some(id))
                        .map(|diver| diver.member)
                        .collect();
                    for member in aboard {
                        self.leave_sub(member, &craft);
                    }
                }
            }
        }
    }

    /// Each craft by the boat emptied, mended and loaded.
    fn service(&mut self, events: &mut Vec<Event>) {
        let near: Vec<u32> = (self.crafts.list.iter())
            .filter(|craft| self.serviced(craft))
            .map(|craft| craft.id)
            .collect();
        for id in near {
            let tick = self.tick;
            let (boat, sub) = (self.tuning.boat.clone(), self.tuning.sub.clone());
            let Some(craft) = self.crafts.get_mut(id) else {
                continue;
            };
            if tick.is_multiple_of(boat.mend_every.max(1)) && craft.hull < sub.hull {
                craft.hull += 1;
            }
            if tick.is_multiple_of(boat.load_every.max(1))
                && craft.torpedoes < sub.torpedoes
                && self.supply.stores.take(Good::Torpedo, 1)
            {
                craft.torpedoes += 1;
            }
            let at = craft.pos.into();
            let hold = std::mem::take(&mut craft.hold);
            let mut pieces = 0;
            for (good, count) in hold.lines() {
                self.supply.stores.add(good, count);
                pieces += count;
            }
            if pieces > 0 {
                events.push(Event::Banked { pieces, at });
            }
        }
    }

    /// Bubbles behind what goes through the water.
    fn bubble(&mut self) {
        let tick = self.tick;
        for craft in &self.crafts.list {
            if craft.kind == CraftKind::Pike && craft.vel.length() > 25.0 && tick.is_multiple_of(5) {
                let tail = pointing(craft.heading, craft.tilt).apply(vec3(-19.0, 0.0, 0.0));
                water::bubble(&mut self.bubbles, craft.pos + tail, tick);
            }
        }
        for diver in self.crew.divers.iter().filter(|diver| diver.awake() && diver.at == At::Water) {
            // A breath now and then, from the mouth.
            let breath = tick.wrapping_add(u32::from(diver.member) * 37) % 150;
            if breath < 24 && breath.is_multiple_of(6) && diver.pos.z < SWIM_TOP - 2.0 {
                let mouth = diver.pos + facing(diver.heading, diver.tilt) * 5.0;
                water::bubble(&mut self.bubbles, mouth, tick);
            }
        }
        if tick.is_multiple_of(3) {
            for torpedo in self.arms.torpedoes.iter().filter(|t| t.shot == Shot::Torpedo) {
                water::bubble(&mut self.bubbles, torpedo.pos, tick);
            }
        }
        water::step_bubbles(&mut self.bubbles, tick);
    }

    /// What is under the water, for a camera at `eye` that sees `reach`.
    fn draw_deep(&self, d: &mut DrawList, eye: Vec3, reach: f32) {
        seabed::draw(d, eye, reach, self.tick);
        seabed::draw_dock(d, self.tick);
        self.mining.draw(d, eye, reach);
        self.life.draw(d, eye, reach, self.tick);
        self.arms.draw(d, self.tick);
        self.supply.hands.draw(d, eye, reach, self.tick);
        water::draw_bubbles(d, &self.bubbles, self.tick);
        water::draw_schools(d, eye, reach, self.tick);
        self.mining.draw_beams(d, self.tick);
    }

    fn draw_crafts(&self, d: &mut DrawList, part: Part, eye: Vec3) {
        for craft in &self.crafts.list {
            // A sub is under the water, or lies in it.
            if part != Part::Over || craft.kind == CraftKind::Tender || craft.pos.z > -14.0 {
                craft.draw(d, part, self.tick, eye);
            }
        }
    }

    /// The scene from under the water.
    fn draw_from_under(&self, d: &mut DrawList, eye: Vec3, camera: Camera3) {
        let water = &self.tuning.water;
        let look = water::look(-eye.z, water);
        d.clear(look.far);
        d.scene(camera)
            .light(water::LIGHT)
            .shadows(water.shadow_reach)
            .shadow_steps(water.shadow_steps)
            .soft()
            .tint(water::LIT, water::SHADE)
            .haze(Color::rgba(look.far.r, look.far.g, look.far.b, 255), look.from, look.full)
            .sky(look.up, look.far);
        // The murk hides everything past its end, so nothing past it is drawn.
        self.draw_deep(d, eye, look.full);
        water::draw_specks(d, eye, self.tick);
        water::draw_ceiling(d, eye, look.full);
        self.draw_crafts(d, Part::Under, eye);
        self.draw_drops(d, eye, look.full);
        self.draw_crew(d);
        d.end_scene();
    }

    /// What orbit sent, and what goes up to it.
    fn draw_drops(&self, d: &mut DrawList, eye: Vec3, reach: f32) {
        let boat = self.crafts.home().pos + vec3(0.0, 0.0, boat::DECK);
        supply::show::draw(d, &self.supply, &[boat], eye, reach, self.tick, &self.tuning.supply.drop);
    }

    /// The scene from over the water: what is under it, the water's skin over
    /// that, and then what stands out of it.
    fn draw_from_over(&self, d: &mut DrawList, eye: Vec3, camera: Camera3) {
        let water = &self.tuning.water;
        let under = water::FROM_ABOVE;
        d.clear(under);
        d.scene(camera)
            .light(water::LIGHT)
            .soft()
            .tint(water::LIT, water::SHADE)
            .haze(Color::rgba(under.r, under.g, under.b, 255), 20.0, water::ABOVE_REACH);
        self.draw_deep(d, eye, water::ABOVE_REACH);
        self.draw_crafts(d, Part::Under, eye);
        self.draw_crew(d);
        d.end_scene();
        water::draw_skin(d, eye, camera.at, self.tuning.camera.view_angle, CANVAS_SIZE);
        let far = water::HORIZON;
        d.scene(camera)
            .light(water::LIGHT)
            .shadows(water.shadow_reach)
            .shadow_steps(water.shadow_steps)
            .soft()
            .tint(water::SUN, water::COOL)
            .haze(Color::rgba(far.r, far.g, far.b, 220), 300.0, 2600.0);
        water::draw_crests(d, eye, self.tick);
        self.draw_crafts(d, Part::Over, eye);
        self.draw_drops(d, eye, 2600.0);
        self.draw_crew(d);
        d.end_scene();
    }
}

impl Game for World {
    const NAME: &'static str = "abyss";
    const TITLE: &'static str = "Abyss Miner";

    const CANVAS_SIZE: (u32, u32) = CANVAS_SIZE;

    /// Four divers at once, by rollback over iroh. A friend may join a match
    /// that runs, and a world may be shared by twice as many.
    const PLAYERS: u32 = SEATS as u32;
    const NETCODE: Netcode = Netcode::Rollback;
    /// Two frames, a thirtieth of a second, for the others' inputs to arrive:
    /// co-op does not turn on a frame.
    const ROLLBACK_DELAY: u32 = 2;
    const JOIN_RUNNING: Joining = Joining::Friends;
    const SHARED_WORLDS: u32 = 3;

    /// The shipped game opens on a title screen with three saves, and its menu
    /// saves at any moment.
    const SLOTS: u32 = 3;
    const SAVE_ANYWHERE: bool = true;

    /// Mouse look: the window holds the mouse, and each step's input has how
    /// far it moved.
    const LOOK: bool = true;

    /// How far a sound carries.
    const HEARING: f32 = 520.0;

    const ACTIONS: &'static [Action] = &[
        Action::new("fire", "Fire").key(Bind::MouseLeft).key(Bind::F).pad(Bind::PadRT),
        Action::new("mine", "Cut ore").key(Bind::MouseRight).key(Bind::R).pad(Bind::PadLT),
        Action::new("use", "Use").key(Bind::E).pad(Bind::PadWest),
        Action::new("tablet", "Tablet").key(Bind::Tab).pad(Bind::PadNorth).menu(),
        Action::new("build", "Build").key(Bind::B).pad(Bind::PadLB),
        Action::new("lamp", "Lamp").key(Bind::L).pad(Bind::PadRB),
    ];

    /// Every file in `assets/`, by its path from that folder,
    /// embedded with `include_bytes!`. A test fails on a file there that this list
    /// leaves out.
    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile {
            name: "palette.txt",
            bytes: include_bytes!("../assets/palette.txt"),
        },
        AssetFile {
            name: "seabed.mesh",
            bytes: include_bytes!("../assets/seabed.mesh"),
        },
        AssetFile {
            name: "models.mesh",
            bytes: include_bytes!("../assets/models.mesh"),
        },
        AssetFile {
            name: "vessels.mesh",
            bytes: include_bytes!("../assets/vessels.mesh"),
        },
        AssetFile {
            name: "base.mesh",
            bytes: include_bytes!("../assets/base.mesh"),
        },
        AssetFile {
            name: "boat.mesh",
            bytes: include_bytes!("../assets/boat.mesh"),
        },
        AssetFile {
            name: "diver.mesh",
            bytes: include_bytes!("../assets/diver.mesh"),
        },
        AssetFile {
            name: "life.mesh",
            bytes: include_bytes!("../assets/life.mesh"),
        },
        AssetFile {
            name: "rooms.mesh",
            bytes: include_bytes!("../assets/rooms.mesh"),
        },
        AssetFile {
            name: "reef.mesh",
            bytes: include_bytes!("../assets/reef.mesh"),
        },
        AssetFile {
            name: "sounds.toml",
            bytes: include_bytes!("../assets/sounds.toml"),
        },
        AssetFile {
            name: "icons.sprites",
            bytes: include_bytes!("../assets/icons.sprites"),
        },
        AssetFile {
            name: "icons.png",
            bytes: include_bytes!("../assets/icons.png"),
        },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        let mut rng = Rng::new(seed);
        let mut ids = Ids::new();
        let boat = START_BOAT.at_height(0.0);
        let id = ids.next_id();
        let crafts = Crafts {
            list: vec![Craft::new(id, CraftKind::Tender, boat, -PI / 2.0, &tuning)],
        };
        let mining = Mining::new(&mut ids);
        let life = Life::stocked(&mut rng, &mut ids, &tuning.life, boat);
        let start = tuning.start.clone();
        let mut world = World {
            rng,
            crew: Crew::new(&tuning),
            supply: Supply::new(&tuning.supply),
            tuning,
            tick: 0,
            played: 0,
            ids,
            crafts,
            life,
            mining,
            arms: Arms::new(),
            bubbles: Vec::new(),
            kills: 0,
            losses: 0,
            mined: 0,
            deepest: 0.0,
        };
        if start != START {
            world.stage(&start);
            world.deepest = (-world.body(1).z).max(0.0);
        }
        world
    }

    /// Seat 0 alone.
    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.step_players(&[*input], events);
    }

    /// Every player moves, then every one acts, in the order of their seats.
    fn step_players(&mut self, inputs: &[Input], events: &mut Vec<Event>) {
        self.tick = self.tick.wrapping_add(1);
        self.played = self.played.wrapping_add(1);

        // Who is here, each with their input of this step.
        let seats: [Input; SEATS] = std::array::from_fn(|seat| inputs.get(seat).copied().unwrap_or(Input::AWAY));
        let (came, went) = self.seat(&seats);
        events.extend(went.into_iter().map(|member| Event::Left { member }));
        for member in came {
            let seat = self.crew.get(member).seat.unwrap_or(0);
            events.push(Event::Joined { member, seat });
        }
        let here = self.crew.here();

        // The craft, each under the hand at its helm, then the divers.
        let crew = &self.crew;
        let helm = |craft: u32| crew.pilot(craft).map_or(Input::NONE, |diver| diver.moves());
        self.crafts.step(helm, &self.tuning);
        for &member in &here {
            if self.move_diver(member) {
                let at = self.body(member).into();
                events.push(Event::Dived { member, at });
            }
        }

        // What orbit sends and the boat makes, then what each of them does.
        self.supply_step(events);
        for &member in &here {
            self.act(member, events);
        }
        self.cut(&here, events);

        // The creatures, and their bites.
        let prey = self.prey();
        let bites = self.life.step(&prey, &self.tuning.life, &mut self.rng, events);
        self.bitten(&bites, events);

        // The shots.
        let torpedo = &self.tuning.torpedo;
        self.kills += self.arms.step(&mut self.life, self.tick, torpedo, &self.tuning.life, events);

        for &member in &here {
            let (out, woke, low) = self.breathe(member);
            let at = self.body(member).into();
            if out {
                let ore = self.lost_pack(member);
                self.losses += 1;
                events.push(Event::BlackedOut { member, ore, at });
            }
            if woke {
                events.push(Event::Woke { member });
            }
            if low {
                events.push(Event::AirLow { member, at });
            }
            self.deepest = self.deepest.max(-self.body(member).z);
        }
        self.service(events);

        // The sea kept stocked, out of everyone's sight.
        if self.tick.is_multiple_of(self.tuning.life.upkeep_every.max(1)) {
            let eyes: Vec<Vec3> = here.iter().map(|&member| self.body(member)).collect();
            let from = eyes.first().copied().unwrap_or(self.crafts.home().pos);
            for kind in Kind::ALL {
                let have = self.life.creatures.iter().filter(|c| c.kind == kind).count();
                if have < self.tuning.life.breed(kind).count as usize {
                    let keep = self.tuning.life.lose;
                    let life = &self.tuning.life;
                    let id = self.life.add(&mut self.rng, &mut self.ids, life, kind, from, keep);
                    // One that would show to someone else is not put there.
                    self.life.creatures.retain(|c| {
                        Some(c.id) != id || eyes.iter().all(|eye| (c.pos - *eye).length() >= keep)
                    });
                }
            }
        }
        self.bubble();
    }

    /// Seat 0's view.
    fn draw(&self, d: &mut DrawList) {
        self.draw_seat(0, d);
    }

    fn draw_seat(&self, seat: u32, d: &mut DrawList) {
        let (eye, camera) = self.view(seat);
        if eye.z > 0.0 {
            self.draw_from_over(d, eye, camera);
        } else {
            self.draw_from_under(d, eye, camera);
        }
        if let Some(diver) = self.crew.seated(seat) {
            hud::draw(self, diver.member, &camera, eye, d);
            let view = supply::screens::View {
                supply: &self.supply,
                kit: &diver.kit,
                place: &self.supply_place(diver.member),
                tuning: &self.tuning.supply,
            };
            supply::pages::draw(&view, self.tick, d);
        }
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }

    fn check_invariants(&self) -> Result<(), String> {
        self.crafts.check(&self.tuning)?;
        self.crew.check(self)?;
        let kits: Vec<_> = self.crew.divers.iter().map(|diver| &diver.kit).collect();
        self.supply.check(&kits, self.tick, &self.tuning.supply)?;
        let tuning = &self.tuning;
        if self.life.creatures.len() > tuning.life.most {
            return Err(format!(
                "{} creatures, more than {}",
                self.life.creatures.len(),
                tuning.life.most
            ));
        }
        for creature in &self.life.creatures {
            let at = creature.pos;
            if !(at.is_finite() && creature.vel.is_finite()) || creature.hp <= 0 {
                return Err(format!(
                    "creature {} at ({}, {}, {}) has {} hp",
                    creature.id, at.x, at.y, at.z, creature.hp
                ));
            }
            if at.z > seabed::CEILING || at.z < seabed::floor_height(at.x, at.y) {
                return Err(format!(
                    "creature {} at ({}, {}, {}) is above the surface or under the floor",
                    creature.id, at.x, at.y, at.z
                ));
            }
        }
        for node in &self.mining.nodes {
            if node.left > mining::SHARDS || node.cut >= tuning.laser.shard_steps.max(1) * 10 {
                return Err(format!(
                    "node {} has {} shards and {} tenths of cutting",
                    node.id, node.left, node.cut
                ));
            }
        }
        if !(0.0..=1.0).contains(&self.mining.noise) {
            return Err(format!("the noise is {}, outside 0 to 1", self.mining.noise));
        }
        if let Some(torpedo) = (self.arms.torpedoes.iter()).find(|t| !t.pos.is_finite()) {
            return Err(format!("torpedo {} is nowhere", torpedo.id));
        }
        if (self.arms.blasts.iter()).any(|b| self.tick.wrapping_sub(b.born) >= arms::BLAST_STEPS) {
            return Err("a blast that is over is still in the state".to_string());
        }
        let stale = |b: &Bubble| self.tick.wrapping_sub(b.born) >= water::BUBBLE_STEPS;
        if self.bubbles.len() > water::MAX_BUBBLES || self.bubbles.iter().any(stale) {
            return Err(format!(
                "{} bubbles, more than {} or one that has burst",
                self.bubbles.len(),
                water::MAX_BUBBLES
            ));
        }
        Ok(())
    }

    fn sound(event: &Event) -> Option<&'static str> {
        match event {
            Event::Fired { .. } => Some("fire"),
            Event::Dry { .. } => Some("dry"),
            Event::Exploded { .. } => Some("blast"),
            Event::Killed { .. } => Some("killed"),
            Event::Mined { .. } => Some("mined"),
            Event::Alerted { .. } | Event::Spotted { .. } | Event::Called { .. } => Some("alerted"),
            Event::Bitten { who: Quarry::Diver(_), .. } => Some("hurt"),
            Event::Bitten { .. } => Some("bitten"),
            Event::CraftLost { .. } | Event::BlackedOut { .. } => Some("lost"),
            Event::Banked { .. } => Some("banked"),
            Event::Supply { what, .. } => what.sound(),
            Event::Joined { .. } => Some("horn"),
            Event::Dived { .. } => Some("splash_in"),
            Event::Boarded { .. } => Some("board"),
            Event::Hit { .. } => Some("struck"),
                        Event::AirLow { .. } => Some("air_low"),
            Event::Woke { .. } | Event::Revived { .. } => Some("wake"),
            Event::Left { .. } | Event::HoldFull { .. } => None,
        }
    }

    fn sound_place(event: &Event) -> Option<[f32; 3]> {
        match *event {
            Event::Dived { at, .. }
            | Event::Boarded { at, .. }
            | Event::Fired { at, .. }
            | Event::Dry { at, .. }
            | Event::Exploded { at }
            | Event::Hit { at, .. }
            | Event::Killed { at, .. }
            | Event::Mined { at, .. }
            | Event::Alerted { at, .. }
            | Event::Spotted { at, .. }
            | Event::Called { at, .. }
            | Event::Bitten { at, .. }
            | Event::AirLow { at, .. }
            | Event::BlackedOut { at, .. }
            | Event::Revived { at, .. }
            | Event::CraftLost { at, .. }
            | Event::Banked { at, .. } => Some(at),
            // What concerns the whole crew is heard by all of it.
            Event::Supply { ref what, at } => what.placed().then_some(at),
            Event::Joined { .. } | Event::Left { .. } | Event::HoldFull { .. } | Event::Woke { .. } => None,
        }
    }

    /// Each seat hears from its diver's head, or from the sub they are in.
    fn listener(&self, seat: u32) -> Option<Listener> {
        let (eye, camera) = self.view(seat);
        let head = self.crew.seated(seat).map_or(eye, |diver| self.head(diver.member));
        Some(camera.listener(head))
    }

    /// The sounds that last: the engines, the cutters and the breath, each at
    /// its place, and the water round this seat's ears.
    fn voices(&self, seat: u32, voices: &mut Voices) {
        voices::name(self, seat, voices);
    }

    fn saves(event: &Event) -> bool {
        match event {
            Event::Banked { .. } => true,
            Event::Supply { what, .. } => matches!(
                what,
                SupplyEvent::Ordered { .. }
                    | SupplyEvent::Stowed { .. }
                    | SupplyEvent::Sent { .. }
                    | SupplyEvent::Arrived { .. }
            ),
            _ => false,
        }
    }

    fn save(&self) -> Option<Save> {
        Some(Save::of(&self.kept()))
    }

    fn load(seed: u64, tuning: Tuning, save: &Save) -> Result<Self, String> {
        World::from_kept(seed, tuning, save.read()?)
    }

    fn summary(&self) -> Option<String> {
        let minutes = self.played / 3600;
        let tier = self.supply.contracts.tier() + 1;
        Some(format!("{}h{:02} tier {tier}, {} cr", minutes / 60, minutes % 60, self.supply.credits))
    }

    fn goals(&self, goals: &mut Goals) {
        goals.reach("mined", self.mined > 0);
        goals.reach("banked", !self.supply.stores.is_empty());
        goals.reach("contract", !self.supply.contracts.met.is_empty());
        goals.reach("ordered", !self.supply.drops.is_empty());
        goals.reach("kill", self.kills > 0);
        goals.reach("slope", self.deepest >= SHALLOWS_END);
        goals.reach("trench", self.deepest >= SLOPE_END);
        goals.reach("lost", self.losses > 0);
        goals.reach("dived", self.crew.divers.iter().any(|d| d.here() && d.at == At::Water));
        goals.reach("helm", self.crew.divers.iter().any(|d| d.here() && d.helm().is_some()));
    }

    /// The cube of water seat 0's diver is in, and which of eight ways they
    /// face.
    fn place(&self, place: &mut Place) {
        let member = self.crew.seated(0).map_or(1, |diver| diver.member);
        let (at, (heading, _)) = (self.body(member), self.view_of(member));
        place.key("x", (at.x / 64.0) as i32);
        place.key("y", (at.y / 64.0) as i32);
        place.key("z", (at.z / 64.0) as i32);
        place.key("way", ((heading + PI) / (2.0 * PI) * 8.0) as i32 % 8);
        place.at(at.x as i32, at.y as i32);
    }
}
