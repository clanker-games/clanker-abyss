//! Abyss Miner: a sub in a small sea, seen in 3D. It mines ore with a laser,
//! the noise of mining calls the creatures of its depth, and it fights them
//! off with torpedoes. The deeper the water, the richer the ore and the
//! harder what guards it. Ore taken to the dock is banked.
//!
//! Each part is a module: [`seabed`] the floor and what stands on it, [`sub`]
//! the sub and its camera, [`life`] the creatures, [`mining`] the ore, the
//! laser and its noise, [`arms`] the torpedoes, [`water`] the water's look
//! and what drifts in it, and [`hud`] what is drawn over the scene. This file
//! holds the state, the tuning, the events and the order of a step.
//!
//! Its tuning is `tuning.toml`, its asset files are in `assets/`, and its
//! tests are in `tests/`. `cargo sim` runs it headless; `cargo play` opens
//! its window.

pub mod arms;
pub mod base;
pub mod beasts;
pub mod craft;
pub mod figure;
pub mod hud;
pub mod life;
pub mod mining;
pub mod seabed;
pub mod sub;
pub mod supply;
pub mod water;

use std::f32::consts::PI;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use arms::{Arms, TorpedoTuning};
use life::{Kind, Life, LifeTuning};
use mining::{LaserTuning, Mining};
use seabed::{DEEPEST, DOCK, Ore, SHALLOWS_END, SLOPE_END, Zone};
use sub::{CameraTuning, Sub, SubTuning, pointing};
use supply::SupplyTuning;
use water::{Bubble, WaterTuning};

/// The canvas: a scene wants the room.
pub const CANVAS_SIZE: (u32, u32) = (640, 360);

/// The dock's numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DockTuning {
    /// How near the sub comes to bank its ore and be mended.
    pub reach: f32,
    /// How near the dock nothing hunts.
    pub safe: f32,
    /// The steps a point of hull takes to mend, and a torpedo to load.
    pub mend_every: u32,
    pub load_every: u32,
}

/// The numbers a person tunes while watching, a table a system.
///
/// `tuning.toml` is the only place the values live. It is embedded here as the
/// default, `play` watches it on disk, and `sim` replaces or overrides it per run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    /// Where the game starts: `dock`, or a scenario of [`World::stage`].
    pub start: String,
    pub sub: SubTuning,
    pub camera: CameraTuning,
    pub water: WaterTuning,
    pub laser: LaserTuning,
    pub torpedo: TorpedoTuning,
    pub dock: DockTuning,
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

/// A fact the game emits during a step.
///
/// As JSON: `{"type":"mined","node":4,"ore":"copper","left":3}`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// A torpedo left the sub.
    Fired { torpedo: u32 },
    /// The sub tried to fire with none left.
    Dry,
    /// A torpedo burst here.
    Exploded { x: f32, y: f32, z: f32 },
    /// A blast hurt a creature, which has this much left.
    Hit { creature: u32, hp: i32 },
    Killed { creature: u32, kind: Kind },
    /// The laser cut a shard from a node, which has this many left.
    Mined { node: u32, ore: Ore, left: u32 },
    /// The laser was held on a node with the hold full.
    HoldFull,
    /// This many creatures heard the cutting, or a blast, and hunt.
    Alerted { count: u32 },
    /// A creature saw the sub and hunts.
    Spotted { creature: u32, kind: Kind },
    /// A shard cut in deep water called a creature from out of sight.
    Called { creature: u32, kind: Kind },
    Bitten { creature: u32, kind: Kind, damage: i32 },
    /// The hull was lost, and the ore in the hold with it.
    SubLost { ore: u32 },
    /// A new sub was launched from the dock.
    Launched,
    /// The hold was emptied at the dock.
    Banked { copper: u32, cobalt: u32, lumen: u32, credits: u32 },
}

/// The whole state of the game, a field or two a system.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    /// The steps taken.
    pub tick: u32,
    pub ids: Ids,
    pub sub: Sub,
    pub life: Life,
    pub mining: Mining,
    pub arms: Arms,
    pub bubbles: Vec<Bubble>,
    /// The pieces of ore in the hold, and those banked, each by [`Ore::index`].
    pub hold: [u32; 3],
    pub banked: [u32; 3],
    /// What the banked ore was worth.
    pub credits: u32,
    /// Whether the sub is at the dock.
    pub docked: bool,
    /// Whether the laser found the hold full at the last step.
    pub hold_full: bool,
    pub kills: u32,
    pub losses: u32,
    /// The pieces of ore ever cut, and the deepest the sub has been.
    pub mined: u32,
    pub deepest: f32,
    /// The input of the last step.
    pub prev: Input,
}

/// The game's own actions: a torpedo and the mining laser.
pub const FIRE: Act = Act::of(World::ACTIONS, "fire");
pub const MINE: Act = Act::of(World::ACTIONS, "mine");

impl World {
    /// Where the sub banks and is mended: over the dock's deck.
    pub fn dock_point() -> Vec3 {
        DOCK + vec3(0.0, 0.0, 30.0)
    }

    /// The pieces of ore in the hold.
    pub fn held(&self) -> u32 {
        self.hold.iter().sum()
    }

    /// The camera, behind the sub.
    pub fn camera(&self) -> Camera3 {
        self.sub.camera(&self.tuning.camera)
    }

    /// Set a scenario up, for a test, a screenshot or a try in the window:
    /// `ore`, the sub at a node of copper, facing it; `slope` and `trench`,
    /// the same at cobalt and at lumen; `hunt`, at the copper with a snapper
    /// coming.
    fn stage(&mut self, name: &str) {
        let ore = match name {
            "ore" | "hunt" => Ore::Copper,
            "slope" => Ore::Cobalt,
            "trench" => Ore::Lumen,
            _ => panic!("tuning.toml: start = \"{name}\" is no scenario: dock, ore, slope, trench or hunt"),
        };
        let radius = self.tuning.sub.radius;
        // The node nearest the basin's middle line that is well away from
        // the dock, where nothing hunts, and has room beside it.
        let away = self.tuning.dock.safe + 120.0;
        let mut nodes: Vec<&mining::Node> = (self.mining.nodes.iter())
            .filter(|node| node.ore == ore && (node.pos() - DOCK).length() > away)
            .collect();
        nodes.sort_by(|a, b| {
            let off = |node: &mining::Node| (node.pos().x - seabed::LAND / 2.0).abs();
            off(a).total_cmp(&off(b)).then(a.id.cmp(&b.id))
        });
        let found = nodes.into_iter().find_map(|node| {
            let heart = node.heart();
            (0..8).find_map(|way| {
                let off = Vec2::from_angle(PI / 2.0 + way as f32 * PI / 4.0) * 56.0;
                let at = heart + off.at_height(20.0);
                (!seabed::blocked(at, radius) && !seabed::floor_between(at, heart))
                    .then_some((at, heart))
            })
        });
        let Some((at, heart)) = found else {
            panic!("no node of {ore:?} has room beside it for the sub");
        };
        self.sub.pos = at;
        self.sub.face(heart, &self.tuning.sub);
        // Nothing starts on top of the sub.
        let keep = self.tuning.life.lose * 0.5;
        self.life.creatures.retain(|creature| (creature.pos - at).length() > keep);
        if name == "hunt" {
            // It comes from the side the basin's middle is on, from behind.
            let middle = vec2(seabed::LAND / 2.0, seabed::LAND / 2.0);
            let from = at + (middle - at.ground()).normalized().at_height(0.0) * 150.0;
            self.life.loose(&mut self.ids, &self.tuning.life, Kind::Snapper, from);
        }
    }

    /// The dock's part of a step: the hold banked, the hull mended and the
    /// tubes loaded while the sub is there.
    fn dock(&mut self, events: &mut Vec<Event>) {
        if !self.docked {
            return;
        }
        if self.held() > 0 {
            let credits: u32 = Ore::ALL.iter().map(|ore| self.hold[ore.index()] * ore.worth()).sum();
            for ore in Ore::ALL {
                self.banked[ore.index()] += self.hold[ore.index()];
            }
            self.credits += credits;
            events.push(Event::Banked {
                copper: self.hold[0],
                cobalt: self.hold[1],
                lumen: self.hold[2],
                credits,
            });
            self.hold = [0; 3];
        }
        let (dock, sub) = (&self.tuning.dock, &self.tuning.sub);
        if self.tick.is_multiple_of(dock.mend_every.max(1)) && self.sub.hull < sub.hull {
            self.sub.hull += 1;
        }
        if self.tick.is_multiple_of(dock.load_every.max(1)) && self.sub.torpedoes < sub.torpedoes {
            self.sub.torpedoes += 1;
        }
    }
}

impl Game for World {
    const NAME: &'static str = "abyss";
    const TITLE: &'static str = "Abyss Miner";

    const CANVAS_SIZE: (u32, u32) = CANVAS_SIZE;

    /// Mouse look: the window holds the mouse, and each step's input has how
    /// far it moved.
    const LOOK: bool = true;

    const ACTIONS: &'static [Action] = &[
        Action::new("fire", "Torpedo")
            .key(Bind::MouseLeft)
            .key(Bind::F)
            .pad(Bind::PadRT),
        Action::new("mine", "Mining laser")
            .key(Bind::MouseRight)
            .key(Bind::E)
            .pad(Bind::PadLT),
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
        let mining = Mining::new(&mut ids);
        let sub = Sub::launched(&tuning.sub);
        let life = Life::stocked(&mut rng, &mut ids, &tuning.life, sub.pos);
        let start = tuning.start.clone();
        let mut world = World {
            rng,
            tuning,
            tick: 0,
            ids,
            sub,
            life,
            mining,
            arms: Arms::new(),
            bubbles: Vec::new(),
            hold: [0; 3],
            banked: [0; 3],
            credits: 0,
            docked: true,
            hold_full: false,
            kills: 0,
            losses: 0,
            mined: 0,
            deepest: 0.0,
            prev: Input::NONE,
        };
        if start != "dock" {
            world.stage(&start);
            world.docked = false;
        }
        world.deepest = world.sub.depth();
        world
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.tick = self.tick.wrapping_add(1);
        let tick = self.tick;

        // The sub: under the player's hand, or sinking with its hull lost.
        if self.sub.alive() {
            self.sub.steer(input, &self.tuning.sub);
            self.sub.fire_wait = self.sub.fire_wait.saturating_sub(1);
            if input.held(FIRE) {
                self.arms.fire(&mut self.sub, &mut self.ids, &self.tuning.torpedo, events);
            }
        } else {
            self.sub.sink(&self.tuning.sub);
            self.sub.lost_wait -= 1;
            if self.sub.lost_wait == 0 {
                self.sub = Sub::launched(&self.tuning.sub);
                events.push(Event::Launched);
            }
        }
        let from_dock = (self.sub.pos - World::dock_point()).length();
        self.docked = self.sub.alive() && from_dock <= self.tuning.dock.reach;
        let safe = from_dock <= self.tuning.dock.safe;

        // The laser, and what hears it.
        let room = self.held() < self.tuning.sub.hold;
        let mining = input.held(MINE);
        let cut = self.mining.step(&self.sub, mining, room, &self.tuning.laser, events);
        let full = mining && !room && self.mining.target(&self.sub, &self.tuning.laser).is_some();
        if full && !self.hold_full {
            events.push(Event::HoldFull);
        }
        self.hold_full = full;
        if let Some(at) = cut.at {
            if !safe {
                let count = self.life.alert(at, self.mining.heard(&self.tuning.laser));
                if count > 0 {
                    events.push(Event::Alerted { count });
                }
            }
            if tick.is_multiple_of(6) {
                water::bubble(&mut self.bubbles, at, tick);
            }
        }
        if let Some(ore) = cut.loose {
            self.hold[ore.index()] += 1;
            self.mined += 1;
            // The deeper the cut, the likelier it calls one more from the dark.
            let depth = self.sub.depth();
            let chance = self.tuning.laser.calls * (depth / DEEPEST).clamp(0.0, 1.0);
            let angle = self.rng.range_f32(-PI, PI);
            let called = self.rng.chance(chance);
            if called && !safe && self.life.creatures.len() < self.tuning.life.most {
                let kind = Kind::of(Zone::of(depth));
                let from = self.sub.pos + Vec2::from_angle(angle).at_height(0.2) * 330.0;
                let creature = self.life.loose(&mut self.ids, &self.tuning.life, kind, from);
                events.push(Event::Called { creature, kind });
            }
        }

        // The creatures, and their bites.
        let prey = (self.sub.alive() && !safe).then_some((self.sub.pos, self.tuning.sub.radius));
        let bitten = self.life.step(prey, &self.tuning.life, &mut self.rng, events);
        if bitten > 0 && self.sub.alive() {
            self.sub.hull = (self.sub.hull - bitten).max(0);
            if self.sub.hull == 0 {
                events.push(Event::SubLost { ore: self.held() });
                self.hold = [0; 3];
                self.losses += 1;
                self.sub.lost_wait = self.tuning.sub.relaunch.max(1);
                self.docked = false;
            }
        }

        // The torpedoes.
        self.kills += self.arms.step(&mut self.life, tick, &self.tuning.torpedo, &self.tuning.life, events);

        self.dock(events);

        // The sea kept stocked, out of the sub's sight.
        if tick.is_multiple_of(self.tuning.life.upkeep_every.max(1)) {
            for kind in Kind::ALL {
                let have = self.life.creatures.iter().filter(|c| c.kind == kind).count();
                if have < self.tuning.life.breed(kind).count as usize {
                    let keep = self.tuning.life.lose;
                    self.life.add(&mut self.rng, &mut self.ids, &self.tuning.life, kind, self.sub.pos, keep);
                }
            }
        }

        // Bubbles: behind the sub under way, and behind each torpedo.
        if self.sub.alive() && self.sub.vel.length() > 25.0 && tick.is_multiple_of(5) {
            let tail = pointing(self.sub.heading, self.sub.tilt).apply(vec3(-19.0, 0.0, 0.0));
            water::bubble(&mut self.bubbles, self.sub.pos + tail, tick);
        }
        if tick.is_multiple_of(3) {
            for torpedo in &self.arms.torpedoes {
                water::bubble(&mut self.bubbles, torpedo.pos, tick);
            }
        }
        water::step_bubbles(&mut self.bubbles, tick);

        self.deepest = self.deepest.max(self.sub.depth());
        self.prev = *input;
    }

    fn draw(&self, d: &mut DrawList) {
        let camera = self.camera();
        let eye = self.sub.eye(&self.tuning.camera);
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
        let reach = look.full;
        seabed::draw(d, eye, reach, self.tick);
        seabed::draw_dock(d, self.tick);
        self.mining.draw(d, eye, reach);
        self.life.draw(d, eye, reach, self.tick);
        self.arms.draw(d, self.tick);
        water::draw_bubbles(d, &self.bubbles, self.tick);
        water::draw_schools(d, eye, reach, self.tick);
        water::draw_specks(d, eye, self.tick);
        self.sub.draw(d);
        if self.sub.alive() {
            self.mining.draw_beam(d, &self.sub, self.tick);
        }
        d.end_scene();
        hud::draw(self, &camera, eye, d);
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }

    fn check_invariants(&self) -> Result<(), String> {
        let (sub, tuning) = (&self.sub, &self.tuning);
        let pos = sub.pos;
        if !(pos.is_finite() && sub.vel.is_finite()) {
            return Err(format!(
                "the sub is at ({}, {}, {}) moving ({}, {}, {})",
                pos.x, pos.y, pos.z, sub.vel.x, sub.vel.y, sub.vel.z
            ));
        }
        if !(-PI..=PI).contains(&sub.heading) || sub.tilt.abs() > tuning.sub.tilt_most {
            return Err(format!(
                "the sub faces {} tilted {}, outside -pi to pi or past {}",
                sub.heading, sub.tilt, tuning.sub.tilt_most
            ));
        }
        if seabed::blocked(pos, tuning.sub.radius) {
            return Err(format!(
                "the sub at ({}, {}, {}) is in the floor, a rock or the dock, above the surface or out of the basin",
                pos.x, pos.y, pos.z
            ));
        }
        if !(0..=tuning.sub.hull).contains(&sub.hull) || sub.torpedoes > tuning.sub.torpedoes {
            return Err(format!(
                "the sub has {} hull of {} and {} torpedoes of {}",
                sub.hull, tuning.sub.hull, sub.torpedoes, tuning.sub.torpedoes
            ));
        }
        if sub.alive() == (sub.hull == 0) {
            return Err(format!(
                "the sub has {} hull and {} steps to its launch: one and only one is 0",
                sub.hull, sub.lost_wait
            ));
        }
        if self.held() > tuning.sub.hold {
            return Err(format!("{} pieces in a hold of {}", self.held(), tuning.sub.hold));
        }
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
            if node.left > mining::SHARDS || node.cut >= tuning.laser.shard_steps.max(1) {
                return Err(format!(
                    "node {} has {} shards and {} steps of cutting",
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
            Event::Dry => Some("dry"),
            Event::Exploded { .. } => Some("blast"),
            Event::Killed { .. } => Some("killed"),
            Event::Mined { .. } => Some("mined"),
            Event::Alerted { .. } | Event::Spotted { .. } | Event::Called { .. } => Some("alerted"),
            Event::Bitten { .. } => Some("bitten"),
            Event::SubLost { .. } => Some("lost"),
            Event::Banked { .. } => Some("banked"),
            Event::Hit { .. } | Event::HoldFull | Event::Launched => None,
        }
    }

    fn goals(&self, goals: &mut Goals) {
        goals.reach("mined", self.mined > 0);
        goals.reach("banked", self.credits > 0);
        goals.reach("kill", self.kills > 0);
        goals.reach("slope", self.deepest >= SHALLOWS_END);
        goals.reach("trench", self.deepest >= SLOPE_END);
        goals.reach("lost", self.losses > 0);
    }

    /// The cube of water the sub is in, and which of eight ways it faces.
    fn place(&self, place: &mut Place) {
        place.key("x", (self.sub.pos.x / 64.0) as i32);
        place.key("y", (self.sub.pos.y / 64.0) as i32);
        place.key("z", (self.sub.pos.z / 64.0) as i32);
        place.key("way", ((self.sub.heading + PI) / (2.0 * PI) * 8.0) as i32 % 8);
        place.at(self.sub.pos.x as i32, self.sub.pos.y as i32);
    }
}
