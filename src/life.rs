//! The sea's creatures: what kinds there are, how each roams, hunts and
//! hurts, and which of them are awake.
//!
//! Where they live is [`crate::dens`], worked from the shape of the sea. Only
//! the dens near somebody are awake, so the state holds a few dozen creatures
//! however large the sea is, and remembers of the rest only which dens were
//! thinned and when they fill again.
//!
//! A hunter roams about its home until it sees prey or hears a noise, then
//! hunts it in the way of its kind: a snapper swims at its prey, bites, falls
//! back and comes again; a lancer lines up and charges, and misses what gets
//! out of its way; a clamper walks the floor and springs; a cinder spits
//! embers and an emberwing lets them fall. A jelly drifts and stings what
//! touches it, and a skate or a drifter only flees. Rock, wrecks and the
//! roofs of caves stop them all. The turtles and the whale shark are calm, and
//! theirs is [`crate::calm`].

use std::f32::consts::{PI, TAU};

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::Event;
use crate::calm::{self, Bulk};
use crate::beasts::{self, Beast, Motion};
use crate::dens::dens;
use crate::landmarks::in_landmark;
use crate::seabed::{
    CEILING, CELL, EAST, SOUTH, Zone, rock_between, floor_height, in_cave, in_rock, in_roof, roof, solid,
};
use crate::leviathans::{self, Does, Elder, LeviathanTuning};
use crate::pieces;
use crate::puffs::{self, Stuff};
use crate::sharks::{self, Blood, SharkTuning};
use crate::stirs::Hurt;
use crate::squid::{self, Arms, Grip, GripTuning};
use crate::water::{self, Hides};
use crate::supply::goods::Good;
use crate::supply::stock::Stock;
use crate::surface::swell;
use crate::ways::{heading_tilt, pointing, smooth, unit, wrapped};
use crate::wreck::in_wreck;

/// A kind of creature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Snapper,
    Lancer,
    Maw,
    Coiler,
    Clamper,
    Cinder,
    Emberwing,
    Warden,
    Jelly,
    Glow,
    Skate,
    Drifter,
    Turtle,
    WhaleShark,
    Shark,
    GreatShark,
    Squid,
}

/// How a kind goes about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// Swims at its prey, bites, falls back.
    Bite,
    /// Lines up, then charges along a line.
    Charge,
    /// Walks the floor, and springs at what is near over it.
    Spring,
    /// Walks the floor and spits embers.
    Spit,
    /// Flies over its prey and lets embers fall.
    Rain,
    /// Drifts, and stings what touches it.
    Drift,
    /// Harms nothing, and flees.
    Flee,
    /// Goes about calmly, up for a breath now and then ([`calm::glide`]).
    Glide,
    /// Goes its long round, whoever looks on ([`calm::cruise`]).
    Cruise,
    /// Rings its prey, turns in and goes through ([`sharks`]).
    Ring,
    /// Comes with its arms wide, and holds what it reaches ([`squid`]).
    Grapple,
}

impl Kind {
    pub const ALL: [Kind; 17] = [
        Kind::Snapper,
        Kind::Lancer,
        Kind::Maw,
        Kind::Coiler,
        Kind::Clamper,
        Kind::Cinder,
        Kind::Emberwing,
        Kind::Warden,
        Kind::Jelly,
        Kind::Glow,
        Kind::Skate,
        Kind::Drifter,
        Kind::Turtle,
        Kind::WhaleShark,
        Kind::Shark,
        Kind::GreatShark,
        Kind::Squid,
    ];

    /// The kind that comes when mining calls something in a zone.
    pub const fn of(zone: Zone) -> Kind {
        match zone {
            Zone::Reef | Zone::Lantern | Zone::Flats | Zone::Kelp => Kind::Snapper,
            Zone::Graveyard | Zone::BlueHole | Zone::Wall | Zone::Hollows => Kind::Lancer,
            Zone::Vents => Kind::Emberwing,
            Zone::Trench => Kind::Maw,
        }
    }

    /// Its figure, and the size it is drawn at.
    pub const fn beast(self) -> (Beast, f32) {
        match self {
            Kind::Snapper => (Beast::Snapper, 1.0),
            Kind::Lancer => (Beast::Lancer, 1.0),
            Kind::Maw => (Beast::Maw, 1.0),
            Kind::Coiler => (Beast::Coiler, 1.0),
            Kind::Clamper => (Beast::Clamper, 1.0),
            Kind::Cinder => (Beast::Cinder, 1.0),
            Kind::Emberwing => (Beast::Emberwing, 1.0),
            Kind::Warden => (Beast::Warden, 1.0),
            Kind::Jelly => (Beast::Jelly, 1.4),
            Kind::Glow => (Beast::JellyGlow, 1.6),
            Kind::Skate => (Beast::Skate, 0.8),
            Kind::Drifter => (Beast::Drifter, 1.3),
            Kind::Turtle => (Beast::Turtle, 1.0),
            Kind::WhaleShark => (Beast::WhaleShark, 1.0),
            Kind::Shark => (Beast::Shark, 1.0),
            Kind::GreatShark => (Beast::GreatShark, 1.0),
            Kind::Squid => (Beast::Squid, 1.0),
        }
    }

    pub const fn way(self) -> Way {
        match self {
            Kind::Snapper | Kind::Coiler | Kind::Maw => Way::Bite,
            Kind::Lancer | Kind::Warden => Way::Charge,
            Kind::Clamper => Way::Spring,
            Kind::Cinder => Way::Spit,
            Kind::Emberwing => Way::Rain,
            Kind::Jelly | Kind::Glow => Way::Drift,
            Kind::Skate | Kind::Drifter => Way::Flee,
            Kind::Turtle => Way::Glide,
            Kind::WhaleShark => Way::Cruise,
            Kind::Shark | Kind::GreatShark => Way::Ring,
            Kind::Squid => Way::Grapple,
        }
    }

    /// Whether it ever comes at anything.
    pub const fn hunts(self) -> bool {
        !matches!(self.way(), Way::Drift | Way::Flee | Way::Glide | Way::Cruise)
    }

    /// Whether it is there to be met and no more: nothing harms it.
    pub const fn calm(self) -> bool {
        matches!(self.way(), Way::Glide | Way::Cruise)
    }

    /// What a mark on it says. One that hurts is only that.
    pub const fn title(self) -> &'static str {
        match self {
            Kind::Skate => "SKATE",
            Kind::Drifter => "DRIFTER",
            Kind::Turtle => "TURTLE",
            Kind::WhaleShark => "WHALE SHARK",
            _ => "DANGER",
        }
    }

    /// The highest its middle ever is: under the waves, but for one that breathes.
    pub const fn top(self) -> f32 {
        match self {
            Kind::Turtle => calm::BREATHES_AT,
            // With the back fin out of the water.
            Kind::Shark => -6.5,
            Kind::GreatShark => -21.0,
            Kind::Squid => -13.0,
            _ => CEILING,
        }
    }

    /// How far from its middle there may be something of it, as it is drawn.
    pub(crate) const fn long(self) -> f32 {
        match self {
            Kind::Warden => 260.0,
            Kind::WhaleShark => calm::LONG,
            Kind::Squid => squid::LONG,
            Kind::GreatShark => 70.0,
            _ => 40.0,
        }
    }

    /// For one that walks, how far its middle is over the floor.
    const fn stands(self) -> Option<f32> {
        match self {
            Kind::Clamper => Some(6.0),
            Kind::Cinder => Some(4.0),
            _ => None,
        }
    }

    /// Whether it is large enough to come at the large sub. What is not leaves her
    /// alone, whatever it is about: it neither hunts her, nor stings or burns her in
    /// passing.
    pub const fn takes_on_large(self) -> bool {
        matches!(self, Kind::Maw | Kind::Warden | Kind::Squid)
    }

    /// Whether prey is worth its while. What the crew built is only for those a wave
    /// sent, [`Hunt::pick`].
    pub fn minds(self, prey: &Prey) -> bool {
        match prey.who {
            Quarry::Lure(_) => self.hunts(),
            Quarry::Craft(_) if prey.is_large() => self.takes_on_large(),
            Quarry::Works(_) => false,
            _ => true,
        }
    }

    /// Whether it goes so far from its home that it stays awake wherever somebody may
    /// see it.
    const fn wanders(self) -> bool {
        matches!(self, Kind::Turtle | Kind::Warden | Kind::Squid | Kind::Shark | Kind::GreatShark)
    }

    /// Whether it lives in the deep alone, and swims home from the shallows.
    const fn keeps_deep(self) -> bool {
        matches!(self, Kind::Lancer)
    }

    /// The tag of all its parts.
    pub const fn tag(self) -> &'static str {
        match self {
            Kind::Snapper => "snapper",
            Kind::Lancer => "lancer",
            Kind::Maw => "maw",
            Kind::Coiler => "coiler",
            Kind::Clamper => "clamper",
            Kind::Cinder => "cinder",
            Kind::Emberwing => "emberwing",
            Kind::Warden => "warden",
            Kind::Jelly => "jelly",
            Kind::Glow => "glow",
            Kind::Skate => "skate",
            Kind::Drifter => "drifter",
            Kind::Turtle => "turtle",
            Kind::WhaleShark => "whale_shark",
            Kind::Shark => "shark",
            Kind::GreatShark => "great_shark",
            Kind::Squid => "squid",
        }
    }
}

/// What a creature may bite.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quarry {
    /// A diver, by member.
    Diver(u8),
    /// A craft, by its id. A long hull is a row of balls, each a [`Prey`] of
    /// its own.
    Craft(u32),
    /// A decoy, by its id, which every hunter near it goes for first.
    Lure(u32),
    /// Something the crew built that a wave is sent at, by its id. Nothing else
    /// that lives in the sea minds it.
    Works(u32),
}

/// Something in the water that is hunted: what it is, where, and the ball it
/// is to a bite.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prey {
    pub who: Quarry,
    pub pos: Vec3,
    pub radius: f32,
}

impl Prey {
    /// Whether it is a part of the large sub's hull.
    pub fn is_large(&self) -> bool {
        matches!(self.who, Quarry::Craft(_)) && self.radius >= LARGE
    }
}

/// What a step's creatures have round them besides the sea itself.
#[derive(Clone, Copy)]
pub struct Around<'a> {
    pub prey: &'a [Prey],
    /// Whether a ball is in something the crew has built.
    pub walls: &'a dyn Fn(Vec3, f32) -> bool,
    /// The crew's hulls and those who swim, which the calm ones give way to.
    pub bulks: &'a [Bulk],
    /// Those that something holds already.
    pub held: Option<&'a [Quarry]>,
}

/// One bite, sting, blow or burn of a step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bite {
    pub who: Quarry,
    /// Which of the step's prey it struck, for a hull of many balls.
    pub prey: usize,
    pub damage: i32,
    /// Where it came from.
    pub at: Vec3,
    pub kind: Kind,
}

/// A kind's numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Breed {
    /// The hits it takes.
    pub hp: i32,
    /// Units per second it hunts at.
    pub speed: f32,
    /// What its bite, or its ember, takes from a diver, and from a hull.
    pub damage: i32,
    pub hull: i32,
    /// How near prey comes before it is seen, with no sound made.
    pub sight: f32,
    /// The ball it is to what strikes it and to what it bites.
    pub radius: f32,
    /// The biogel left of it.
    pub biogel: u32,
}

/// Every kind's numbers, and those they share.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LifeTuning {
    /// The share of the speed asked for that a creature gains a step.
    pub agility: f32,
    /// How far off its prey is when a hunter gives up.
    pub lose: f32,
    /// The steps between bites of one creature, and those it falls back for.
    pub bite_wait: u32,
    pub recoil: u32,
    /// The steps a diver just bitten is let be, by all of them.
    pub spare: u32,
    /// The same for a craft, and the steps between the bites of one creature
    /// on a large hull.
    pub spare_hull: u32,
    pub hull_wait: u32,
    /// A charge: the steps it lines up for, how far off it starts, how many
    /// times its speed it goes at, and the steps it lasts at the most.
    pub wind: u32,
    pub charge_from: f32,
    pub charge_speed: f32,
    pub charge_steps: u32,
    /// The steps one that keeps to the deep hunts in the shallows, or at what is in
    /// them, before it turns for home; and those it then lets all be for, back in
    /// deep water.
    #[serde(default = "shallow_stay")]
    pub shallow_stay: u32,
    #[serde(default = "shallow_rest")]
    pub shallow_rest: u32,
    /// An ember: how far off it is spat, how fast it goes, the steps between
    /// two of one creature.
    pub ember_from: f32,
    pub ember_speed: f32,
    pub ember_wait: u32,
    /// A den wakes when somebody is nearer than `wake`, which is past what is
    /// seen, and sleeps when nobody is nearer than `sleep`: both as they are for
    /// one at the surface, and less for one who is deep.
    pub wake: f32,
    pub sleep: f32,
    /// The steps between looks at which dens are awake; the steps a thinned
    /// den takes to fill again; and the most creatures awake at once, those a
    /// mine calls among them.
    pub upkeep_every: u32,
    pub refill: u32,
    pub most: usize,
    pub snapper: Breed,
    pub lancer: Breed,
    pub maw: Breed,
    pub coiler: Breed,
    pub clamper: Breed,
    pub cinder: Breed,
    pub emberwing: Breed,
    pub warden: Breed,
    pub jelly: Breed,
    pub glow: Breed,
    pub skate: Breed,
    pub drifter: Breed,
    #[serde(default = "turtle")]
    pub turtle: Breed,
    #[serde(default = "whale_shark")]
    pub whale_shark: Breed,
    #[serde(default = "shark")]
    pub shark: Breed,
    #[serde(default = "great_shark")]
    pub great_shark: Breed,
    #[serde(default = "squid_breed")]
    pub squid: Breed,
    /// What the leviathans share, how the squid and the coiler hold, and the sharks.
    #[serde(default = "leviathans::since_v0_9")]
    pub leviathan: LeviathanTuning,
    #[serde(default = "squid::grip_since_v0_9")]
    pub grip: GripTuning,
    #[serde(default = "sharks::since_v0_9")]
    pub shark_ways: SharkTuning,
    /// The steps one that charges into rock lies dazed, and hurt twice as much.
    #[serde(default = "dazed")]
    pub dazed: u32,
}

/// Today's numbers, for a shared world made before v0.5, whose tuning has none.
fn shallow_stay() -> u32 {
    240
}

fn shallow_rest() -> u32 {
    900
}

fn turtle() -> Breed {
    Breed { hp: 1, speed: 58.0, damage: 0, hull: 0, sight: 110.0, radius: 10.0, biogel: 0 }
}

fn whale_shark() -> Breed {
    Breed { hp: 1, speed: 25.0, damage: 0, hull: 0, sight: 0.0, radius: 17.0, biogel: 0 }
}

fn shark() -> Breed {
    Breed { hp: 9, speed: 92.0, damage: 22, hull: 12, sight: 260.0, radius: 9.0, biogel: 3 }
}

fn great_shark() -> Breed {
    Breed { hp: 34, speed: 88.0, damage: 48, hull: 30, sight: 330.0, radius: 16.0, biogel: 8 }
}

fn squid_breed() -> Breed {
    Breed { hp: 150, speed: 84.0, damage: 17, hull: 34, sight: 430.0, radius: 18.0, biogel: 16 }
}

fn dazed() -> u32 {
    130
}

impl LifeTuning {
    /// What floats where one of a kind died.
    pub fn leaves(&self, kind: Kind) -> Stock {
        let mut left = self.leaves_alone(kind);
        left.add(Good::Biogel, self.breed(kind).biogel);
        left
    }

    /// What floats where a gun that works by itself, a sentry or a turret, killed it: no
    /// biogel, or a base left to itself would earn without end. A maw's heart is there.
    pub fn leaves_alone(&self, kind: Kind) -> Stock {
        Stock::of(&[(Good::Bait, u32::from(kind == Kind::Maw))])
    }

    pub fn breed(&self, kind: Kind) -> &Breed {
        match kind {
            Kind::Snapper => &self.snapper,
            Kind::Lancer => &self.lancer,
            Kind::Maw => &self.maw,
            Kind::Coiler => &self.coiler,
            Kind::Clamper => &self.clamper,
            Kind::Cinder => &self.cinder,
            Kind::Emberwing => &self.emberwing,
            Kind::Warden => &self.warden,
            Kind::Jelly => &self.jelly,
            Kind::Glow => &self.glow,
            Kind::Skate => &self.skate,
            Kind::Drifter => &self.drifter,
            Kind::Turtle => &self.turtle,
            Kind::WhaleShark => &self.whale_shark,
            Kind::Shark => &self.shark,
            Kind::GreatShark => &self.great_shark,
            Kind::Squid => &self.squid,
        }
    }
}

/// What a creature is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "snake_case")]
pub enum Mood {
    /// About its home, slowly.
    Roam,
    /// At its prey.
    Hunt,
    /// Still, its nose on its prey, before a charge or a spring.
    Wind { steps: u32 },
    /// On its way to where its prey was.
    Charge { steps: u32 },
    /// Back from its prey after a bite or a hit, for this many steps more.
    Recoil { steps: u32 },
    /// Away from what frightened it, or home out of the shallows.
    Flee { steps: u32 },
    /// It has run into rock, and lies there.
    Dazed { steps: u32 },
}

/// One creature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Creature {
    pub id: u32,
    pub kind: Kind,
    /// The den it is of, by its place in [`dens`], if it is of one.
    pub den: Option<u32>,
    pub pos: Vec3,
    pub vel: Vec3,
    /// Where it roams about, and where it is going now.
    pub home: Vec3,
    pub goal: Vec3,
    pub hp: i32,
    pub mood: Mood,
    /// Steps until it may bite, charge or spit again.
    pub bite_wait: u32,
    /// The steps something has stood in its way.
    pub stuck: u32,
    /// The steps one that keeps to the deep has hunted in the shallows of late.
    #[serde(default)]
    pub ashore: u32,
    /// The place a wave sent it at ([`Life::send_wave`]), until there is nothing left
    /// there to go for.
    #[serde(default)]
    pub raids: Option<Vec3>,
    /// What it holds and how its arms are, for one that can hold.
    #[serde(default)]
    pub grip: Option<Grip>,
    /// For how long a leviathan has not seen what it hunts, in steps.
    #[serde(default)]
    pub unseen: u32,
    /// The way it faces, as it is drawn, and how hard it turns.
    pub heading: f32,
    pub tilt: f32,
    pub bend: f32,
    /// Where it is in its stroke, in 256ths of a round ([`Motion::beat`]).
    #[serde(default)]
    pub beat: u32,
}

impl Creature {
    /// Where one is drawn, how it lies and how it moves.
    pub(crate) fn drawn(&self, eye: Vec3, reach: f32, tick: u32) -> (Vec3, Turn3, Motion) {
        let mut pos = self.pos;
        let (mut bite, mut roll) = (stroke(self.mood).1, 0.0);
        if self.kind.calm() {
            // They lean into a turn; and a turtle that breathes lies on the waves and
            // lifts its head out of them.
            roll = self.bend * if self.kind == Kind::Turtle { -0.5 } else { -0.3 };
            bite = 0.0;
            if self.kind == Kind::Turtle {
                bite = smooth((pos.z + 14.0) / 9.0);
                pos.z += swell(pos.ground(), tick) * bite;
            }
        } else if self.kind.way() == Way::Ring || self.kind == Kind::Squid {
            // Up by the waves it goes with them.
            pos.z += swell(pos.ground(), tick) * smooth((pos.z + 44.0) / 26.0);
        }
        let turn = pointing(self.heading, self.tilt);
        let motion = Motion { beat: self.beat, bite, bend: self.bend, seen: Some((eye, reach)), arms: Arms::of(self, turn), ..Motion::default() };
        (pos, turn * Turn3::about(vec3(1.0, 0.0, 0.0), roll), motion)
    }

    pub fn hunting(&self) -> bool {
        !matches!(self.mood, Mood::Roam | Mood::Flee { .. })
    }

    /// The balls it is to what strikes it, each its middle and how wide: one of
    /// `radius`, but for the long ones, each of which is a row of its own.
    pub fn balls(&self, radius: f32) -> impl Iterator<Item = (Vec3, f32)> {
        const ONE: [(f32, f32); 1] = [(0.0, 0.0)];
        const GREAT: [(f32, f32); 3] = [(28.0, 10.0), (4.0, 13.0), (-20.0, 10.0)];
        let row: &'static [(f32, f32)] = match self.kind {
            Kind::WhaleShark => &calm::SPINE,
            Kind::Squid => &squid::SPINE,
            Kind::GreatShark => &GREAT,
            _ => &ONE,
        };
        let long = row.len() > 1;
        let (pos, way) = (self.pos, crate::ways::facing(self.heading, self.tilt));
        row.iter().map(move |&(along, wide)| (pos + way * along, if long { wide } else { radius }))
    }

    /// A blow that takes `damage` of it, and throws it at a speed for so many steps.
    pub fn struck(&mut self, damage: i32, thrown: Vec3, steps: u32) {
        if self.kind.calm() {
            return calm::struck(self, thrown);
        }
        // One that lies dazed takes it whole and more, and lies on.
        if let Mood::Dazed { .. } = self.mood {
            self.hp -= damage * 2;
            return;
        }
        self.hp -= damage;
        // One that holds is not thrown: it lets go once it has had enough.
        if let Some(grip) = self.grip.as_mut().filter(|grip| grip.holds()) {
            grip.hurt += damage * BLOW;
            return;
        }
        // The great ones hardly feel it, and come on.
        if self.kind.leviathan() {
            self.vel = self.vel + (thrown - self.vel) * 0.15;
            return;
        }
        self.vel = thrown;
        self.mood = Mood::Recoil { steps };
    }

    /// A small hit that does not stop it or turn it.
    pub fn nicked(&mut self, damage: i32) {
        if !self.kind.calm() {
            self.hp -= damage;
        }
    }

    /// How fast its stroke goes, in 256ths of a round a step.
    fn rate(&self) -> u32 {
        match (self.kind, self.mood) {
            (Kind::Turtle, Mood::Flee { .. }) => 5,
            (Kind::Turtle, _) => 2,
            (Kind::WhaleShark, _) => 1,
            // The large beat slower.
            (Kind::Warden | Kind::GreatShark, mood) => stroke(mood).0 / 2,
            (Kind::Squid, Mood::Charge { .. }) => 7,
            (Kind::Squid, Mood::Flee { .. }) => 6,
            (Kind::Squid, _) => 2,
            (_, mood) => stroke(mood).0,
        }
    }
}

/// How fast one in a mood strokes, and how far its mouth is open.
fn stroke(mood: Mood) -> (u32, f32) {
    match mood {
        Mood::Roam => (4, 0.05),
        Mood::Hunt => (9, 0.5),
        Mood::Wind { .. } => (2, 1.0),
        Mood::Charge { .. } => (18, 0.9),
        Mood::Recoil { .. } => (12, 0.2),
        Mood::Flee { .. } => (12, 0.0),
        Mood::Dazed { .. } => (1, 0.8),
    }
}

/// An ember on its way.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ember {
    pub id: u32,
    pub kind: Kind,
    pub pos: Vec3,
    pub vel: Vec3,
    pub left: u32,
}

/// The steps an ember lasts, how wide it is, and how fast it sinks more each
/// second.
const EMBER_STEPS: u32 = 210;
const EMBER_RADIUS: f32 = 3.0;
const EMBER_SINK: f32 = 16.0;

/// A den short of some of its creatures, until a step of the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Thinned {
    pub den: u32,
    pub lost: u32,
    pub until: u32,
}

/// The creatures' part of the state.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Life {
    /// In the order they came, each with its id.
    pub creatures: Vec<Creature>,
    /// The dens awake, in order.
    pub awake: Vec<u32>,
    pub thinned: Vec<Thinned>,
    pub embers: Vec<Ember>,
    /// Who has just been bitten, and the step it was.
    #[serde(default)]
    pub spared: Vec<(Quarry, u32)>,
    /// The leviathans that somebody has met, dead or alive.
    #[serde(default)]
    pub elders: Vec<Elder>,
    /// The great bait in the water.
    #[serde(default)]
    pub baits: Vec<Bait>,
    /// Blood in the water, and the clouds of ink, each with the step it was let go.
    #[serde(default)]
    pub blood: Vec<Blood>,
    #[serde(default)]
    pub ink: Vec<(Vec3, u32)>,
}

/// A maw's heart hung in the water, which the giant squid comes for.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bait {
    pub id: u32,
    pub pos: Vec3,
    pub hp: i32,
    /// The steps until it is spent.
    pub left: u32,
}

/// What a hit counts toward being let go of, against 1 for a pull of who is held.
const BLOW: i32 = 3;

/// The steps a cloud of ink lasts.
pub const INK_STEPS: u32 = 900;

/// How near a creature is for a line of what is next to lead to it, and not to
/// a den.
const ABOUT: f32 = 320.0;

/// How near the sea's edge a creature swims, and how near the floor and the
/// surface past its own body.
const EDGE: f32 = (CELL * 4) as f32;
const CLEAR: f32 = 2.0;

/// The ball a creature is to rock and floor: less than what it bites with, so
/// that a large one is not shut out of the caves it lives in.
pub(crate) fn body(breed: &Breed) -> f32 {
    breed.radius * 0.7
}

/// `at` held to where a creature of `body` may be: over the floor, under the
/// surface or no higher than its kind's `top`, and on its own side of the rock over
/// a cave.
pub(crate) fn held(at: Vec3, body: f32, top: f32) -> Vec3 {
    let (x, y) = (at.x.clamp(EDGE, EAST - EDGE), at.y.clamp(EDGE, SOUTH - EDGE));
    let mut low = floor_height(x, y) + body + CLEAR;
    let mut high = (CEILING - body - CLEAR).max(if top != CEILING { top } else { f32::MIN });
    if let Some((under, over)) = roof(x, y) {
        if at.z < (under + over) * 0.5 {
            high = under - body - CLEAR;
        } else {
            low = low.max(over + body + CLEAR);
        }
    }
    // Where the water is too thin for it, in the middle of what there is.
    let z = if low > high { ((low + high) * 0.5).min(CEILING) } else { at.z.min(high).max(low) };
    vec3(x, y, z)
}

/// Whether the water at a place is too thin for a creature.
fn too_thin(at: Vec3, body: f32) -> bool {
    floor_height(at.x, at.y) + body * 2.0 > CEILING
}

/// Whether a place is of the shallows, where nothing that keeps to the deep stays.
fn shallows(at: Vec3) -> bool {
    Zone::at(at.ground()).is_shallow()
}

/// Whether a place is of the reef where a crew starts: no shark comes there unless it
/// is called.
pub(crate) fn sunlit(at: Vec3) -> bool {
    matches!(Zone::at(at.ground()), Zone::Reef | Zone::Lantern | Zone::BlueHole)
}

/// Whether something that stands is where a creature would be.
pub(crate) fn in_way(at: Vec3, body: f32) -> bool {
    too_thin(at, body)
        || in_roof(at, body * 0.4)
        || in_rock(at, body)
        || in_wreck(at, body)
        || in_landmark(at, body)
}

/// How far from a leviathan on the hunt a shark leaves everybody be.
const KEEPS_OFF: f32 = 300.0;
/// How high a cave is that a leviathan comes into: the great hall and no less.
const HALL: f32 = 128.0;

/// Whether a place is in a cave that no leviathan comes into: who is there is safe.
fn too_narrow(at: Vec3) -> bool {
    roof(at.x, at.y).is_some_and(|(under, over)| at.z < (under + over) * 0.5 && under - floor_height(at.x, at.y) < HALL)
}

fn newborn(id: u32, kind: Kind, breed: &Breed, at: Vec3, heading: f32) -> Creature {
    Creature {
        id,
        kind,
        den: None,
        pos: at,
        vel: vec3(0.0, 0.0, 0.0),
        home: at,
        goal: at,
        hp: breed.hp,
        mood: Mood::Roam,
        bite_wait: 0,
        stuck: 0,
        ashore: 0,
        raids: None,
        grip: None,
        unseen: 0,
        heading,
        tilt: 0.0,
        bend: 0.0,
        beat: id.wrapping_mul(53),
    }
}

/// How far a place is from the nearest of some, and more than any sea where
/// there are none: for one who is deep, where less far is seen, as if it were farther.
pub(crate) fn nearest(at: Vec3, eyes: &[Vec3]) -> f32 {
    (eyes.iter())
        .map(|&eye| (eye - at).length() / water::closes_in(-eye.z))
        .fold(EAST * 4.0, f32::min)
}

/// What a step of the creatures works with.
pub(crate) struct Hunt<'a> {
    pub(crate) prey: &'a [Prey],
    pub(crate) around: Around<'a>,
    pub(crate) tuning: &'a LifeTuning,
    pub(crate) tick: u32,
    pub(crate) rng: &'a mut Rng,
    bites: Vec<Bite>,
    spared: &'a mut Vec<(Quarry, u32)>,
    embers: Vec<(Kind, Vec3, Vec3)>,
    pub(crate) events: &'a mut Vec<Event>,
    /// The blood that is in the water, and what a step adds to it and to the ink.
    pub(crate) blood: Vec<Blood>,
    spilt: Vec<Vec3>,
    pub(crate) ink: Vec<Vec3>,
    /// Where the leviathans hunt: no shark takes from one.
    greats: Vec<Vec3>,
}

impl Life {
    /// Wake the dens near `eyes`, the places of everybody and everything of
    /// the crew's, and put those far from all of them to sleep. Called every
    /// step, it looks once in `upkeep_every`.
    pub fn tend(&mut self, eyes: &[Vec3], tuning: &LifeTuning, tick: u32, ids: &mut Ids) {
        if tick.is_multiple_of(tuning.upkeep_every.max(1)) {
            self.tend_now(eyes, tuning, tick, ids);
            self.free_the_trapped(eyes, tuning);
        }
    }

    /// One of a wave that swam into a cave, and cannot get on, wakes anew in open water
    /// on the other side of what it was sent at: it would stay in the rock for good, and
    /// the next wave wait for it. Only where nobody sees it go.
    fn free_the_trapped(&mut self, eyes: &[Vec3], tuning: &LifeTuning) {
        for creature in &mut self.creatures {
            let Some(at) = creature.raids.filter(|at| creature.stuck > 0 && in_cave(creature.pos) && !in_cave(*at)) else {
                continue;
            };
            if eyes.iter().any(|&eye| !rock_between(eye, creature.pos)) {
                continue;
            }
            let from = (creature.pos - at).ground();
            // Not all by one way, each a little aside of the others.
            let angle = wrapped(trig::atan2(from.y, from.x) + PI + (creature.id % 7) as f32 * 0.3 - 0.9);
            if let Some(place) = raids_from(at, angle, eyes, tuning) {
                (creature.pos, creature.vel, creature.stuck) = (place, Vec3::ZERO, 0);
            }
        }
    }

    /// Where to go for one of a kind: the nearest that is about, or else the
    /// nearest den that has some left, no deeper than `deep` where there is
    /// one.
    pub fn nearest_of(&self, kind: Kind, from: Vec3, deep: f32, tick: u32) -> Option<Vec3> {
        let near = |at: &Vec3| (*at - from).length();
        let about = (self.creatures.iter()).filter(|c| c.kind == kind).map(|c| c.pos).filter(|at| near(at) < ABOUT);
        if let Some(at) = about.min_by(|a, b| near(a).total_cmp(&near(b))) {
            return Some(at);
        }
        let empty = |den: usize, count: u32| {
            self.thinned.iter().any(|thin| thin.den as usize == den && thin.lost >= count && tick < thin.until)
        };
        let homes = || {
            let of = dens().iter().enumerate().filter(|(place, den)| den.kind == kind && !empty(*place, den.count));
            of.map(|(_, den)| den.home)
        };
        let least = |a: &Vec3, b: &Vec3| near(a).total_cmp(&near(b));
        (homes().filter(|at| at.z > -deep).min_by(least)).or_else(|| homes().min_by(least))
    }

    pub fn tend_now(&mut self, eyes: &[Vec3], tuning: &LifeTuning, tick: u32, ids: &mut Ids) {
        let all = dens();
        // What a den lacks is noted while it is awake, however it was lost.
        for &den in &self.awake {
            // What is dead of the great ones is an elder's to say.
            if all[den as usize].kind.leviathan() {
                continue;
            }
            let count = all[den as usize].count;
            let living = (self.creatures.iter()).filter(|c| c.den == Some(den)).count() as u32;
            let lost = count.saturating_sub(living);
            let noted = self.thinned.iter_mut().find(|thin| thin.den == den);
            match noted {
                Some(thin) if thin.lost < lost => {
                    thin.lost = lost;
                    thin.until = tick.wrapping_add(tuning.refill);
                }
                None if lost > 0 => self.thinned.push(Thinned {
                    den,
                    lost,
                    until: tick.wrapping_add(tuning.refill),
                }),
                _ => {}
            }
        }
        let gone: Vec<u32> = (self.awake.iter().copied())
            .filter(|&den| all[den as usize].far(tick, eyes) > tuning.sleep)
            // Some go far from their home, and stay while they may be in sight.
            .filter(|&den| {
                !all[den as usize].kind.wanders()
                    || self.creatures.iter().all(|c| c.den != Some(den) || nearest(c.pos, eyes) > tuning.wake)
            })
            .collect();
        self.awake.retain(|den| !gone.contains(den));
        self.creatures.retain(|c| match c.den {
            Some(den) => !gone.contains(&den),
            None => nearest(c.pos, eyes) <= tuning.sleep,
        });
        for (den, home) in all.iter().enumerate() {
            let id = den as u32;
            let far = home.far(tick, eyes);
            if far > tuning.wake {
                continue;
            }
            let thin = self.thinned.iter().position(|thin| thin.den == id);
            let lost = thin.map_or(0, |at| self.thinned[at].lost);
            let filled = thin.is_some_and(|at| tick >= self.thinned[at].until);
            let asleep = !self.awake.contains(&id);
            // Of the great ones there is one: not while it is dead, or about already.
            if home.kind.leviathan() && (self.gone(home.kind) || self.creatures.iter().any(|c| c.kind == home.kind)) {
                continue;
            }
            // A den that wakes is filled if it is time; one that is awake
            // fills only where nobody sees it.
            let (first, last) = match (asleep, filled) {
                (true, true) => (0, home.count),
                (true, false) => (lost, home.count),
                (false, true) if far > tuning.wake * 0.9 => (0, lost),
                _ => continue,
            };
            // The calm ones leave room for those that hunt; for the one giant there
            // always is some.
            let kept = match home.kind {
                Kind::WhaleShark | Kind::Warden | Kind::Squid => 0,
                Kind::Turtle => LEFT_OPEN,
                _ => 1,
            };
            if self.creatures.len() + (last - first) as usize + kept > tuning.most {
                continue;
            }
            if asleep {
                self.awake.push(id);
            }
            if filled && let Some(at) = thin {
                self.thinned.remove(at);
            }
            let breed = tuning.breed(home.kind);
            for n in first..last {
                let (at, heading) = home.place(n);
                // Beside a shore some of a den's places are in water too thin
                // to swim in, or on land.
                let at = if too_thin(at, body(breed)) { home.home } else { at };
                let at = held(at, body(breed), CEILING);
                let mut creature = newborn(ids.next_id(), home.kind, breed, at, heading);
                creature.den = Some(id);
                if home.kind == Kind::WhaleShark {
                    calm::begin(&mut creature, tick);
                }
                if home.kind.leviathan() {
                    self.woken(&mut creature);
                }
                self.creatures.push(creature);
            }
        }
        self.awake.sort_unstable();
    }

    /// One of a kind put at a place, already hunting: a scenario's, and what
    /// a mine in deep water calls.
    pub fn loose(&mut self, ids: &mut Ids, tuning: &LifeTuning, kind: Kind, at: Vec3) -> u32 {
        let breed = tuning.breed(kind);
        let id = ids.next_id();
        let mut creature = newborn(id, kind, breed, held(at, body(breed), CEILING), 0.0);
        if kind.hunts() {
            creature.mood = Mood::Hunt;
        }
        if kind.leviathan() {
            self.woken(&mut creature);
        }
        self.creatures.push(creature);
        id
    }

    /// Send a wave of hunters at a place, of the kinds of its zone, so the deeper the
    /// harder: as many as take about `strength` hits to kill. [`Life::send`] says how
    /// they come and what they go for.
    pub fn send_wave(
        &mut self,
        at: Vec3,
        strength: u32,
        eyes: &[Vec3],
        tuning: &LifeTuning,
        rng: &mut Rng,
        ids: &mut Ids,
    ) -> Vec<(u32, Kind)> {
        let of = raiders(Zone::at(at.ground()));
        let mut kinds = Vec::new();
        let mut left = strength as i32;
        while left > 0 && kinds.len() < WAVE_MOST {
            // The first few are of the least; the larger come with a larger wave.
            let open = (1 + kinds.len() / 2).min(of.len());
            let kind = of[rng.range_i32(0, open as i32) as usize];
            kinds.push(kind);
            left -= tuning.breed(kind).hp.max(1);
        }
        self.send(&kinds, at, eyes, tuning, rng, ids)
    }

    /// Send some hunters at a place, one of each kind named: from one side, and from
    /// two or three where they are many. They wake out of sight of `eyes`, a thousand
    /// units off or behind rock, and swim to `at` whatever is between. What of the
    /// crew's is near them on the way or there they go for, and [`Quarry::Works`]
    /// too, which nothing else minds; and they do not give up while any of that is
    /// within [`RAID`] of `at`. Each that came: its id and its kind. Fewer come, or
    /// none, where the sea has no room for more ([`LifeTuning::most`]).
    ///
    /// They are awake only near somebody, as all are: with nobody within
    /// [`LifeTuning::sleep`] they are gone.
    pub fn send(
        &mut self,
        kinds: &[Kind],
        at: Vec3,
        eyes: &[Vec3],
        tuning: &LifeTuning,
        rng: &mut Rng,
        ids: &mut Ids,
    ) -> Vec<(u32, Kind)> {
        let sides = 1 + (kinds.len() / 5).min(2);
        let first = rng.range_f32(-PI, PI);
        let from: Vec<Vec3> = (0..sides)
            .filter_map(|n| raids_from(at, wrapped(first + n as f32 * TAU / sides as f32), eyes, tuning))
            .collect();
        let mut sent = Vec::new();
        for (n, &kind) in kinds.iter().enumerate() {
            if from.is_empty() || self.creatures.len() + 1 >= tuning.most {
                break;
            }
            let breed = tuning.breed(kind);
            // Each beside the last, as far as there is water.
            let round = Vec2::from_angle(wrapped(n as f32 * 2.4)) * (12.0 + n as f32 * 4.0);
            let start = from[n % from.len()];
            let near = held(start + round.at_height((n % 3) as f32 * 8.0), body(breed), CEILING);
            let place = if in_way(near, body(breed)) || in_cave(near) && !in_cave(at) || !unseen(near, eyes, tuning) { start } else { near };
            let id = self.loose(ids, tuning, kind, place);
            if let Some(creature) = self.creatures.last_mut() {
                creature.raids = Some(at);
                creature.home = held(at, body(breed), CEILING);
            }
            sent.push((id, kind));
        }
        sent
    }

    /// How many of the waves sent at a place are still at it.
    pub fn raiders_at(&self, at: Vec3) -> usize {
        self.creatures.iter().filter(|creature| creature.raids == Some(at)).count()
    }

    pub fn hunters(&self) -> usize {
        (self.creatures.iter())
            .filter(|creature| creature.hunting())
            .count()
    }

    /// Every roaming hunter within `reach` of a noise at `at` starts to hunt,
    /// and what only flees flees. How many hunt. What lives far below lets a
    /// noise in the shallows be, and so does what keeps to the deep: neither comes
    /// up to a reef.
    pub fn alert(&mut self, at: Vec3, reach: f32) -> u32 {
        let mut count = 0;
        let up = shallows(at);
        for creature in &mut self.creatures {
            if creature.mood != Mood::Roam || (creature.pos - at).length() > reach {
                continue;
            }
            match creature.kind.way() {
                Way::Drift | Way::Glide | Way::Cruise => {}
                Way::Flee => creature.mood = Mood::Flee { steps: FLEES },
                _ if creature.home.z < at.z - RISES => {}
                _ if up && creature.kind.keeps_deep() && !shallows(creature.home) => {}
                _ => {
                    creature.mood = Mood::Hunt;
                    count += 1;
                }
            }
        }
        count
    }

    /// Every hunter goes back to roaming.
    pub fn calm(&mut self) {
        for creature in &mut self.creatures {
            creature.mood = Mood::Roam;
        }
    }

    /// One step of every creature and ember, among all that they may come at.
    /// The bites of this step, each with whom it struck.
    pub fn step(
        &mut self,
        around: Around,
        tuning: &LifeTuning,
        tick: u32,
        rng: &mut Rng,
        ids: &mut Ids,
        events: &mut Vec<Event>,
    ) -> Vec<Bite> {
        let Around { prey, walls, .. } = around;
        self.spared.retain(|&(who, bitten)| {
            let spare = if matches!(who, Quarry::Craft(_) | Quarry::Works(_)) { tuning.spare_hull } else { tuning.spare };
            tick.wrapping_sub(bitten) < spare
        });
        let mut hunt = Hunt {
            prey,
            around,
            tuning,
            tick,
            rng,
            bites: Vec::new(),
            spared: &mut self.spared,
            embers: Vec::new(),
            events,
            blood: std::mem::take(&mut self.blood),
            spilt: Vec::new(),
            ink: Vec::new(),
            greats: self.creatures.iter().filter(|c| c.kind.leviathan() && c.hunting()).map(|c| c.pos).collect(),
        };
        // Where they all were, so that the order of the list does not matter
        // to how they keep apart.
        let were: Vec<(u32, Vec3, f32)> = (self.creatures.iter())
            .flat_map(|c| c.balls(tuning.breed(c.kind).radius).map(|(at, wide)| (c.id, at, wide)))
            .collect();
        for creature in &mut self.creatures {
            creature.beat = creature.beat.wrapping_add(creature.rate());
            if creature.kind == Kind::WhaleShark {
                calm::cruise(creature, &around, tick);
                continue;
            }
            if hunt.creature(creature) {
                continue;
            }
            advance(creature, tuning.breed(creature.kind), &were, tuning.agility, walls);
        }
        self.embers.retain_mut(|ember| hunt.ember(ember));
        for (kind, pos, vel) in hunt.embers {
            self.embers.push(Ember {
                id: ids.next_id(),
                kind,
                pos,
                vel,
                left: EMBER_STEPS,
            });
        }
        let Hunt { bites, mut blood, spilt, ink, .. } = hunt;
        for at in spilt {
            sharks::spill(&mut blood, at);
        }
        self.blood = blood;
        self.step_blood(&tuning.shark_ways);
        self.ink.retain(|(_, born)| tick.wrapping_sub(*born) < INK_STEPS);
        self.ink.extend(ink.into_iter().map(|at| (at, tick)));
        bites
    }

    /// What of the creatures is out of the water, for an eye over it: the back fins of
    /// sharks, and the arms of the squid.
    pub fn draw_dry(&self, d: &mut DrawList, eye: Vec3, reach: f32, tick: u32, hides: Hides) {
        for creature in &self.creatures {
            let up = match creature.kind {
                Kind::Shark => 8.0,
                Kind::GreatShark => 24.0,
                Kind::Squid => squid::LONG,
                _ => continue,
            };
            let (pos, turn, motion) = creature.drawn(eye, reach, tick);
            if pos.z + up < 0.0 || (pos - eye).length() > reach || hides(pos, creature.kind.long()) {
                continue;
            }
            let motion = Motion { seen: None, dry: Some(tick), ..motion };
            let (beast, size) = creature.kind.beast();
            beasts::draw(d, beast, pos, turn, size, &motion, (creature.kind.tag(), creature.id));
        }
    }

    /// The creatures' part of the scene. None farther than `reach` from `eye`.
    /// Those of `hurts` were hit of late, and flinch.
    pub fn draw(&self, d: &mut DrawList, eye: Vec3, reach: f32, tick: u32, hides: Hides, hurts: &[Hurt]) {
        for creature in &self.creatures {
            let long = creature.kind.long();
            if (creature.pos - eye).length() > reach + long || hides(creature.pos, long * 1.6) {
                continue;
            }
            let (mut pos, mut turn, mut motion) = creature.drawn(eye, reach, tick);
            let tag = (creature.kind.tag(), creature.id);
            let (beast, mut size) = creature.kind.beast();
            if let Some(hurt) = hurts.iter().find(|hurt| hurt.id == creature.id) {
                // A jolt through it, soon over: less of one the larger it is.
                let left = hurt.left(tick) * if creature.kind.leviathan() { 0.4 } else { 1.0 };
                let shakes = trig::sin(tick.wrapping_sub(hurt.born) as f32 * 2.1) * left;
                pos = pos + turn.apply(vec3(0.0, shakes * 1.6, shakes * 0.7));
                turn = turn * Turn3::about(vec3(1.0, 0.0, 0.0), shakes * 0.35);
                motion.bend = (motion.bend + shakes * 0.8).clamp(-1.0, 1.0);
                motion.bite = (motion.bite + left * 0.7).min(1.0);
                size *= 1.0 + 0.06 * left;
                motion.hurt = hurt.left(tick);
            }
            beasts::draw(d, beast, pos, turn, size, &motion, tag);
            if let Some(hurt) = hurts.iter().find(|hurt| hurt.id == creature.id) {
                // And a pale burst where the blow fell, for by day it is as bright already.
                let left = hurt.left(tick);
                let wide = hurt.wide.min(18.0) * (1.9 - 0.9 * left);
                let at = creature.pos + unit(eye - creature.pos) * (hurt.wide * 0.9 + 2.0);
                for (size, salt) in [(1.0, 0), (0.6, 1)] {
                    puffs::cloud(d, Stuff::Foam, at, eye, (wide * size, left), creature.id + salt, tick, ("hit", creature.id));
                }
            }
            if creature.kind == Kind::WhaleShark {
                for (n, &(x, y, z)) in (0_u32..).zip(&calm::PILOTS) {
                    let phase = |slow: u32| trig::sin((tick.wrapping_add(n * 137) % slow) as f32 / slow as f32 * TAU);
                    let off = vec3(x + phase(460) * 4.0, y + phase(390) * 3.0, z + phase(330) * 1.5);
                    pieces::solid(d, "fish_dart", pos + turn.apply(off), 0.0)
                        .orient(turn * Turn3::about_z(phase(26) * 0.16))
                        .scale(0.7)
                        .no_shadow()
                        .tag("fish", creature.id);
                }
            }
        }
        for bait in self.baits.iter().filter(|bait| (bait.pos - eye).length() < reach) {
            let sway = trig::sin((tick % 210) as f32 / 210.0 * TAU);
            pieces::solid(d, "bait", bait.pos + vec3(0.0, 0.0, sway), water::shine(bait.pos, eye, reach))
                .orient(Turn3::about_z((tick % 900) as f32 / 900.0 * TAU) * Turn3::about(vec3(1.0, 0.0, 0.0), sway * 0.15))
                .no_shadow()
                .tag("bait", bait.id);
        }
        draw_ink(d, &self.ink, eye, reach, tick);
        for ember in &self.embers {
            if (ember.pos - eye).length() > reach {
                continue;
            }
            let turn = Turn3::about_z((tick % 32) as f32 * TAU / 32.0 - PI);
            pieces::solid(d, "ore_ember", ember.pos, water::shine(ember.pos, eye, reach))
                .scale(1.8)
                .orient(turn)
                .no_shadow()
                .tag("ember", ember.id);
        }
    }
}

/// The ball from which on a hull is a large one, which the small leave alone.
const LARGE: f32 = 24.0;

/// How many balls of ink a cloud is, how wide the widest is and how far it spreads.
const INK: u32 = 13;
const INK_WIDE: f32 = 30.0;
const INK_OUT: f32 = 46.0;

/// The clouds of ink: they swell fast, hang, and thin out.
fn draw_ink(d: &mut DrawList, clouds: &[(Vec3, u32)], eye: Vec3, reach: f32, tick: u32) {
    for (id, &(at, born)) in clouds.iter().enumerate() {
        if (at - eye).length() > reach + INK_OUT * 2.0 {
            continue;
        }
        let age = tick.wrapping_sub(born) as f32;
        let grown = 1.0 - 1.0 / (1.0 + age * 0.045);
        let thins = 1.0 - smooth((age / INK_STEPS as f32 - 0.55) / 0.45);
        for n in 0..INK {
            let draw = |salt: u32| (crate::seabed::mixed(n as i32, id as i32, 900 + salt) % 1000) as f32 / 500.0 - 1.0;
            let off = vec3(draw(0), draw(1), draw(2) * 0.7) * (INK_OUT * grown * (1.0 + age * 0.0006));
            let size = INK_WIDE * (0.55 + 0.45 * draw(3).abs()) * grown;
            if size < 0.3 {
                continue;
            }
            puffs::cloud(d, Stuff::Ink, at + off, eye, (size * (2.4 + 0.7 * (1.0 - thins)), thins), n * 17 + id as u32, tick, ("ink", id as u32));
        }
    }
}

/// How far under a noise a hunter may live and still come up for it.
const RISES: f32 = 50.0;

/// How far from the place a wave is sent at it goes for what is the crew's, and how
/// far from itself on the way.
pub const RAID: f32 = 420.0;
const ON_THE_WAY: f32 = 150.0;

/// The most that come in one wave.
const WAVE_MOST: usize = 24;

/// Who comes in a wave in a zone, the least first.
const fn raiders(zone: Zone) -> &'static [Kind] {
    use Kind::*;
    match zone {
        Zone::Reef | Zone::Lantern => &[Snapper],
        Zone::Flats => &[Snapper, Snapper, Clamper],
        Zone::Kelp => &[Snapper, Snapper, Coiler],
        Zone::Graveyard => &[Snapper, Clamper, Lancer],
        Zone::BlueHole => &[Snapper, Coiler],
        Zone::Wall => &[Snapper, Lancer, Coiler, Lancer],
        Zone::Hollows => &[Clamper, Lancer, Coiler],
        Zone::Vents => &[Emberwing, Cinder, Emberwing, Lancer],
        Zone::Trench => &[Lancer, Lancer, Maw],
    }
}

/// Whether nobody can see a creature wake at a place: it is past what is seen, or
/// behind rock and not near.
fn unseen(place: Vec3, eyes: &[Vec3], tuning: &LifeTuning) -> bool {
    let off = nearest(place, eyes);
    off > tuning.wake * 0.95 || off > 380.0 && eyes.iter().all(|&eye| rock_between(eye, place))
}

/// Where a side of a wave wakes: out of everybody's sight, in water it can swim in,
/// as near the way asked for as there is such a place, or none anywhere. In no cave
/// but for what is in one itself: few find the way out.
fn raids_from(at: Vec3, angle: f32, eyes: &[Vec3], tuning: &LifeTuning) -> Option<Vec3> {
    // Off to one side of the angle and the other, farther each time; and at each
    // from near to far.
    let ways = (0..24).map(|n| angle + (n / 2 + n % 2) as f32 * if n % 2 == 0 { 0.26 } else { -0.26 });
    let places = ways.flat_map(|way| (0..6).map(move |n| (way, 400.0 + n as f32 * 145.0)));
    let caved = in_cave(at);
    let water = places.map(|(way, far)| at + (Vec2::from_angle(wrapped(way)) * far).at_height(20.0)).filter_map(|place| {
        let inside = place.x.min(place.y) > EDGE * 2.0 && place.x < EAST - EDGE * 2.0 && place.y < SOUTH - EDGE * 2.0;
        let place = held(place, 14.0, CEILING);
        (inside && !in_way(place, 14.0) && (caved || !in_cave(place))).then_some(place)
    });
    let mut spare = None;
    for place in water {
        let off = nearest(place, eyes);
        if off > tuning.sleep * 0.97 {
            continue;
        }
        if unseen(place, eyes, tuning) {
            return Some(place);
        }
        if spare.is_none_or(|(least, _)| off > least) {
            spare = Some((off, place));
        }
    }
    spare.map(|(_, place)| place)
}

/// The steps a frightened one flees for, and those a hunter tries to pass
/// what stands in its way before it gives up.
const FLEES: u32 = 150;
const STUCK: u32 = 240;

/// The places of the most awake that the turtles leave open.
const LEFT_OPEN: usize = 24;

impl Hunt<'_> {
    /// The prey it goes for: the nearest it minds, a lure before all else,
    /// and a hull before a diver for the warden. What is in the shallows comes
    /// after all else for one of the deep, or a friend up there would keep it off
    /// those down here. Its place in the list, how far its edge is, and the way
    /// there.
    pub(crate) fn pick(&self, creature: &Creature) -> Option<(usize, f32, Vec3)> {
        let deep = creature.kind.keeps_deep() && !shallows(creature.home);
        let mut best: Option<(f32, usize, f32, Vec3)> = None;
        for (index, prey) in self.prey.iter().enumerate() {
            let to = prey.pos - creature.pos;
            let far = (to.length() - prey.radius).max(0.0);
            // One sent in a wave has eyes for what is where it was sent, and on its way.
            let raided = |at: Vec3| (prey.pos - at).length() < RAID + prey.radius || far < ON_THE_WAY;
            let minded = match (creature.raids, prey.who) {
                (Some(at), Quarry::Works(_)) => raided(at),
                (Some(at), _) => creature.kind.minds(prey) && raided(at),
                (None, _) => creature.kind.minds(prey),
            };
            if !minded || creature.raids.is_none() && creature.kind.way() == Way::Ring && (sunlit(prey.pos) || self.of_a_great_one(prey.pos)) {
                continue;
            }
            let rank = match prey.who {
                Quarry::Lure(_) => far * 0.3,
                Quarry::Craft(_) if creature.kind == Kind::Warden => far * 0.6,
                _ => far,
            };
            let lose = self.tuning.lose;
            let rank = if deep && far < lose && shallows(prey.pos) { rank + lose } else { rank };
            if best.is_none_or(|(least, ..)| rank < least) {
                best = Some((rank, index, far, unit(to)));
            }
        }
        best.map(|(_, index, far, toward)| (index, far, toward))
    }

    fn bite(&mut self, index: usize, at: Vec3, kind: Kind, creature: u32) {
        let who = self.prey[index].who;
        // A pack does not land its bites all at once: one just bitten is let
        // be for a moment, whoever comes next.
        if !matches!(who, Quarry::Lure(_)) {
            if self.spared.iter().any(|&(spared, _)| spared == who) {
                return;
            }
            self.spared.push((who, self.tick));
        }
        self.lands(index, at, kind, creature);
    }

    fn of_a_great_one(&self, at: Vec3) -> bool {
        self.greats.iter().any(|great| (*great - at).length() < KEEPS_OFF)
    }

    /// What holds a prey squeezes it, whoever else has just bitten it.
    pub(crate) fn squeeze(&mut self, index: usize, at: Vec3, kind: Kind, creature: u32) {
        self.lands(index, at, kind, creature);
    }

    fn lands(&mut self, index: usize, at: Vec3, kind: Kind, creature: u32) {
        let breed = self.tuning.breed(kind);
        let who = self.prey[index].who;
        if matches!(who, Quarry::Diver(_)) {
            self.spilt.push(self.prey[index].pos);
        }
        let damage = match who {
            Quarry::Diver(_) => breed.damage,
            Quarry::Craft(_) | Quarry::Lure(_) | Quarry::Works(_) => breed.hull,
        };
        self.bites.push(Bite {
            who,
            prey: index,
            damage,
            at,
            kind,
        });
        self.events.push(Event::Bitten {
            creature,
            kind,
            damage,
            who,
            at: at.into(),
        });
    }

    /// One creature's mind for a step: what it is doing, and the speed it
    /// asks for. Whether it has moved itself, as one does that holds another.
    fn creature(&mut self, creature: &mut Creature) -> bool {
        if creature.kind.way() == Way::Grapple {
            creature.bite_wait = creature.bite_wait.saturating_sub(1);
            return self.grapple(creature);
        }
        if creature.grip.is_some() && creature.kind == Kind::Coiler && self.coiled(creature) {
            return true;
        }
        self.minds(creature);
        false
    }

    fn minds(&mut self, creature: &mut Creature) {
        let tuning = self.tuning;
        let kind = creature.kind;
        let breed = tuning.breed(kind);
        creature.bite_wait = creature.bite_wait.saturating_sub(1);
        if kind.way() == Way::Glide {
            calm::glide(creature, breed, &self.around, self.tick);
            return;
        }
        let Some((index, far, toward)) = self.pick(creature) else {
            if let Some(at) = creature.raids {
                raid(creature, at, breed, tuning.agility);
                return;
            }
            creature.mood = Mood::Roam;
            roam(creature, breed, self.rng);
            return;
        };
        let touches = far <= breed.radius + 2.0;
        // Who looks this step: each one step in eight, in its turn.
        let looks = (self.tick.wrapping_add(creature.id)).is_multiple_of(8);
        let sees = |creature: &Creature| !rock_between(creature.pos, self.prey[index].pos);
        match kind.way() {
            Way::Drift => {
                if touches && creature.bite_wait == 0 {
                    self.bite(index, creature.pos, kind, creature.id);
                    creature.bite_wait = tuning.bite_wait;
                }
                if let Mood::Recoil { steps } = creature.mood {
                    steer(creature, vec3(0.0, 0.0, 0.0), 0.05);
                    creature.mood = left(steps, Mood::Roam, |steps| Mood::Recoil { steps });
                } else {
                    creature.mood = Mood::Roam;
                    roam(creature, breed, self.rng);
                }
                return;
            }
            Way::Flee => {
                match creature.mood {
                    Mood::Roam if looks && far <= breed.sight && sees(creature) => {
                        creature.mood = Mood::Flee { steps: FLEES };
                    }
                    Mood::Roam => roam(creature, breed, self.rng),
                    Mood::Flee { steps } => {
                        let away = vec3(-toward.x, -toward.y, (-toward.z).clamp(-0.2, 0.2));
                        steer(creature, unit(away) * breed.speed, tuning.agility);
                        creature.mood = left(steps, Mood::Roam, |steps| Mood::Flee { steps });
                        if creature.mood == Mood::Roam {
                            creature.goal = creature.home;
                        }
                    }
                    _ => creature.mood = Mood::Flee { steps: FLEES },
                }
                return;
            }
            _ => {}
        }
        // One of the deep, unless it was put in the shallows to live, or sent there.
        let deep = kind.keeps_deep() && looks && creature.raids.is_none() && !shallows(creature.home);
        let up = deep && shallows(creature.pos);
        let after = deep && shallows(self.prey[index].pos);
        if deep {
            if !creature.hunting() {
                creature.goal = if up { creature.home } else { creature.goal };
                if creature.mood == Mood::Roam {
                    creature.ashore = creature.ashore.saturating_sub(4);
                }
            } else if up || after {
                creature.ashore = (creature.ashore + 8).min(tuning.shallow_stay);
            } else {
                creature.ashore = creature.ashore.saturating_sub(4);
            }
        }
        // Thrown back by a hit, it turns for home once it has its way again; in the
        // deep, by one who is there too, it has had less than enough by then, and
        // fights: else it could be followed home and killed at no risk.
        let had_enough = kind.keeps_deep() && creature.ashore >= tuning.shallow_stay;
        if had_enough && creature.hunting() && !matches!(creature.mood, Mood::Recoil { .. }) {
            creature.mood = Mood::Flee { steps: tuning.shallow_rest.max(1) };
        }
        match creature.mood {
            Mood::Flee { steps } if had_enough => {
                let home = creature.home - creature.pos;
                if home.length() > 60.0 {
                    steer(creature, unit(home) * breed.speed, tuning.agility);
                } else {
                    roam(creature, breed, self.rng);
                }
                // Its rest begins in deep water.
                if !shallows(creature.pos) {
                    creature.mood = left(steps, Mood::Roam, |steps| Mood::Flee { steps });
                }
                if creature.mood == Mood::Roam {
                    creature.ashore = 0;
                    creature.goal = creature.home;
                }
            }
            Mood::Dazed { steps } => {
                steer(creature, vec3(0.0, 0.0, -4.0), 0.1);
                creature.mood = left(steps, Mood::Recoil { steps: tuning.recoil.max(1) }, |steps| Mood::Dazed { steps });
            }
            Mood::Roam | Mood::Flee { .. } => {
                creature.mood = Mood::Roam;
                if looks && far <= breed.sight && !after && sees(creature) {
                    creature.mood = Mood::Hunt;
                    self.events.push(Event::Spotted {
                        creature: creature.id,
                        kind,
                        at: creature.pos.into(),
                    });
                    match kind.way() {
                        Way::Ring => creature.bite_wait = tuning.shark_ways.wary,
                        _ if kind.leviathan() => {
                            creature.bite_wait = tuning.leviathan.warns;
                            creature.unseen = 0;
                            self.tell(creature, Does::Stirs);
                        }
                        _ => {}
                    }
                }
                if kind.way() != Way::Ring || !self.follows_blood(creature, breed) {
                    roam(creature, breed, self.rng);
                }
            }
            Mood::Hunt => {
                if creature.raids.is_some() && creature.stuck > STUCK / 4 {
                    // Up and over what is in its way.
                    steer(creature, vec3(toward.x * 0.3, toward.y * 0.3, 1.0) * breed.speed, tuning.agility);
                } else if kind.leviathan() && creature.stuck > STUCK / 4 {
                    steer(creature, vec3(toward.x * 0.3, toward.y * 0.3, 1.0) * breed.speed, tuning.agility);
                    creature.stuck -= 1;
                } else if kind.leviathan() && {
                    let hid = looks && !sees(creature);
                    self.gives_up(creature, far, hid, looks)
                } {
                    creature.mood = Mood::Roam;
                    creature.goal = creature.home;
                } else if creature.raids.is_none() && !kind.leviathan() && (far > tuning.lose || creature.stuck > STUCK) {
                    creature.mood = Mood::Roam;
                    creature.goal = creature.home;
                    creature.stuck = 0;
                } else if touches && creature.bite_wait == 0 {
                    self.strike(creature, index, toward);
                } else {
                    self.close_in(creature, index, far, toward);
                }
            }
            Mood::Wind { steps } => {
                // Its nose stays on its prey, and it hangs back a little.
                steer(creature, toward * (breed.speed * 0.08), 0.2);
                creature.goal = self.prey[index].pos + toward * 40.0;
                creature.mood = left(
                    steps,
                    Mood::Charge {
                        steps: tuning.charge_steps,
                    },
                    |steps| Mood::Wind { steps },
                );
            }
            Mood::Charge { steps } => {
                let to = creature.goal - creature.pos;
                let done = Mood::Hunt;
                // A shark bends after its prey for the first of it.
                if kind.way() == Way::Ring && steps + 20 > tuning.charge_steps {
                    creature.goal = self.prey[index].pos + toward * 40.0;
                }
                // It veers before it is asked: what stopped it lies on its way.
                let hits_rock = creature.stuck > 0 && kind.way() == Way::Charge && in_rock(creature.pos + unit(to) * (breed.radius * 1.5), body(breed));
                if touches {
                    self.strike(creature, index, toward);
                } else if hits_rock {
                    creature.mood = Mood::Dazed { steps: tuning.dazed.max(1) };
                    creature.vel = creature.vel * -0.2;
                    creature.bite_wait = tuning.bite_wait;
                    creature.stuck = 0;
                    self.events.push(Event::Stunned { creature: creature.id, kind, at: creature.pos.into() });
                } else if to.length() < 14.0 || creature.stuck > 0 {
                    creature.bite_wait = tuning.bite_wait;
                    creature.mood = done;
                } else {
                    // Along its line: what steps aside is missed.
                    let fast = breed.speed * tuning.charge_speed;
                    steer(creature, unit(to) * fast, 0.25);
                    creature.mood = left(steps, done, |steps| Mood::Charge { steps });
                    if creature.mood == done {
                        creature.bite_wait = tuning.bite_wait;
                    }
                }
            }
            Mood::Recoil { steps } => {
                // Back and round, to one side by its id, then at it again.
                let side = side_of(creature);
                let round = vec3(-toward.y * side, toward.x * side, 0.25);
                let away = unit(toward * -0.7 + round);
                if kind.way() == Way::Ring {
                    // On past them, and out into its ring.
                    let on = unit(creature.vel.ground().at_height(0.0));
                    steer(creature, unit(on + away * 0.35) * breed.speed, 0.04);
                } else {
                    steer(creature, away * (breed.speed * 0.8), tuning.agility);
                }
                creature.mood = left(steps, Mood::Hunt, |steps| Mood::Recoil { steps });
            }
        }
    }

    /// A bite that lands, and the falling back after it.
    fn strike(&mut self, creature: &mut Creature, index: usize, toward: Vec3) {
        self.bite(index, creature.pos, creature.kind, creature.id);
        let prey = &self.prey[index];
        // Round a large hull it circles a good while between its charges.
        creature.bite_wait = if prey.is_large() {
            self.tuning.hull_wait
        } else {
            self.tuning.bite_wait
        };
        creature.mood = Mood::Recoil {
            steps: self.tuning.recoil.max(1),
        };
        if creature.kind.way() == Way::Ring {
            creature.bite_wait = self.tuning.shark_ways.wait;
            return;
        }
        creature.vel = toward * (-self.tuning.breed(creature.kind).speed);
        // An eel goes round who it has bitten, unless another has them.
        let diver = matches!(prey.who, Quarry::Diver(_));
        let alone = self.around.held.is_none_or(|held| !held.contains(&prey.who));
        if creature.kind == Kind::Coiler && diver && alone {
            self.coil(creature, index);
        }
    }

    /// A hunter nearing its prey in the way of its kind.
    fn close_in(&mut self, creature: &mut Creature, index: usize, far: f32, toward: Vec3) {
        let tuning = self.tuning;
        let breed = tuning.breed(creature.kind);
        let side = side_of(creature);
        let round = vec3(-toward.y * side, toward.x * side, 0.0);
        let at = self.prey[index].pos;
        let ready = creature.bite_wait == 0;
        let wind = Mood::Wind {
            steps: tuning.wind.max(1),
        };
        let clear = |creature: &Creature| !rock_between(creature.pos, at);
        let wanted = match creature.kind.way() {
            Way::Charge => {
                if ready && far <= tuning.charge_from && far > 30.0 && clear(creature) {
                    creature.mood = wind;
                    return;
                }
                // Round it, a charge's length off, until it is ready.
                let off = (far - tuning.charge_from * 0.75) / (tuning.charge_from * 0.4);
                unit(toward * off.clamp(-1.0, 1.0) + round * if off > 1.0 { 0.0 } else { 0.8 })
            }
            Way::Ring => {
                self.rings(creature, at, far, toward);
                return;
            }
            Way::Spring => {
                if ready && far <= 62.0 && clear(creature) {
                    creature.mood = Mood::Wind {
                        steps: (tuning.wind / 2).max(1),
                    };
                    return;
                }
                toward
            }
            Way::Spit => {
                if ready && far <= tuning.ember_from && clear(creature) {
                    creature.bite_wait = tuning.ember_wait;
                    let mouth = creature.pos + toward * breed.radius + vec3(0.0, 0.0, 4.0);
                    // Thrown up a little, as it sinks on the way.
                    let up = EMBER_SINK * far / tuning.ember_speed.max(1.0) * 0.5;
                    let thrown = toward * tuning.ember_speed + vec3(0.0, 0.0, up);
                    self.embers.push((creature.kind, mouth, thrown));
                }
                // It keeps its distance.
                if far > tuning.ember_from * 0.6 { toward } else { round }
            }
            Way::Rain => {
                let over = at + vec3(0.0, 0.0, self.prey[index].radius + 58.0);
                let to = over - creature.pos;
                if ready && to.ground().length() < 46.0 && to.z < 30.0 && clear(creature) {
                    creature.bite_wait = tuning.ember_wait / 3;
                    let mouth = creature.pos - vec3(0.0, 0.0, 5.0);
                    let down = unit(at - mouth) * (tuning.ember_speed * 0.5);
                    self.embers.push((creature.kind, mouth, down));
                }
                // Passes over it, and round again.
                if to.length() > 90.0 {
                    unit(to)
                } else {
                    unit(creature.vel.ground().at_height(0.0) + to * 0.4 + round * 20.0)
                }
            }
            _ => {
                // A pack comes from all sides.
                let wide = if far > 50.0 { 0.45 } else { 0.0 };
                unit(toward + round * wide)
            }
        };
        steer(creature, wanted * breed.speed, tuning.agility);
    }

    /// One step of an ember. Whether it goes on.
    fn ember(&mut self, ember: &mut Ember) -> bool {
        ember.vel.z -= EMBER_SINK * DT;
        ember.pos = ember.pos + ember.vel * DT;
        ember.left = ember.left.saturating_sub(1);
        let struck = (self.prey.iter())
            .position(|prey| (prey.pos - ember.pos).length() <= prey.radius + EMBER_RADIUS);
        if let Some(index) = struck {
            // On the large sub's plates it goes out.
            if !self.prey[index].is_large() {
                self.bite(index, ember.pos, ember.kind, ember.id);
            }
            return false;
        }
        ember.left > 0 && ember.pos.z < CEILING && !solid(ember.pos, 1.0) && !(self.around.walls)(ember.pos, 1.0)
    }
}

/// A mood with a step less to go, or the one after it.
pub(crate) fn left(steps: u32, after: Mood, with: impl Fn(u32) -> Mood) -> Mood {
    if steps <= 1 { after } else { with(steps - 1) }
}

/// The side a creature goes round by.
fn side_of(creature: &Creature) -> f32 {
    if creature.id.is_multiple_of(2) { 1.0 } else { -1.0 }
}

/// A roaming creature swims to its goal near home, then draws another.
fn roam(creature: &mut Creature, breed: &Breed, rng: &mut Rng) {
    let to_goal = creature.goal - creature.pos;
    let near = 8.0 + body(breed);
    let flat = creature.kind.stands().is_some();
    let far = if flat { to_goal.ground().length() } else { to_goal.length() };
    if far < near || creature.stuck > 40 {
        creature.stuck = 0;
        let wide = match creature.kind.way() {
            Way::Ring => 330.0,
            _ => 60.0 + breed.radius * 5.0,
        };
        let goal = creature.home
            + vec3(
                rng.range_f32(-wide, wide),
                rng.range_f32(-wide, wide),
                rng.range_f32(-18.0, 18.0),
            );
        creature.goal = held(goal, body(breed), CEILING);
    }
    let easy = if creature.kind.way() == Way::Ring { 0.42 } else { 0.3 };
    let wanted = unit(creature.goal - creature.pos) * (breed.speed * easy);
    steer(creature, wanted, 0.04);
}

/// One of a wave on its way to the place it was sent at, with nothing to go for yet.
/// There with nothing left to go for, it is of the wave no more.
fn raid(creature: &mut Creature, at: Vec3, breed: &Breed, agility: f32) {
    let to = at - creature.pos;
    creature.mood = Mood::Hunt;
    if to.ground().length() < 160.0 || creature.stuck > STUCK * 2 {
        creature.raids = None;
        creature.mood = Mood::Roam;
        return;
    }
    let over = if creature.stuck > STUCK / 4 { vec3(0.0, 0.0, 1.5) } else { Vec3::ZERO };
    steer(creature, unit(unit(to) + over) * breed.speed, agility);
}

/// Turn a part of the way toward a speed.
pub(crate) fn steer(creature: &mut Creature, wanted: Vec3, share: f32) {
    creature.vel = creature.vel + (wanted - creature.vel) * share;
}

/// A speed turned about the upright, and lifted.
fn veered(vel: Vec3, by: f32, lift: f32) -> Vec3 {
    let (sin, cos) = trig::sin_cos(by);
    vec3(
        vel.x * cos - vel.y * sin,
        vel.x * sin + vel.y * cos,
        vel.z + lift,
    )
}

/// How it goes round what stands in its way: how far it veers, to its own
/// side first, and how much it lifts, of its speed.
const ROUND: [(f32, f32); 8] = [
    (0.6, 0.0),
    (-0.6, 0.0),
    (0.0, 1.0),
    (1.3, 0.2),
    (-1.3, 0.2),
    (0.0, -1.0),
    (2.1, 0.3),
    (-2.1, 0.3),
];

/// Move a creature by its speed, round what stands in its way and pushed off
/// the others it overlaps, and face it the way it goes.
fn advance(
    creature: &mut Creature,
    breed: &Breed,
    were: &[(u32, Vec3, f32)],
    agility: f32,
    walls: &dyn Fn(Vec3, f32) -> bool,
) {
    let mut push = vec3(0.0, 0.0, 0.0);
    for &(id, pos, radius) in were {
        if id == creature.id {
            continue;
        }
        let apart = creature.pos - pos;
        let (far, least) = (apart.length(), (breed.radius + radius) * 0.9);
        if far < least {
            // Two on one place part by their ids.
            let way = if far > 0.01 {
                apart * (1.0 / far)
            } else if creature.id < id {
                vec3(1.0, 0.0, 0.0)
            } else {
                vec3(-1.0, 0.0, 0.0)
            };
            push = push + way * ((least - far) * agility);
        }
    }
    let body = body(breed);
    let great = creature.kind.leviathan();
    let in_way = |at: Vec3, body: f32| in_way(at, body) || walls(at, body) || great && too_narrow(at);
    let from = creature.pos;
    let stands = creature.kind.stands();
    let springs = matches!(creature.mood, Mood::Charge { .. });
    let place = |vel: Vec3| {
        let mut at = held(from + vel * DT + push, body, creature.kind.top());
        if let Some(high) = stands {
            let floor = floor_height(at.x, at.y) + high;
            // One that walks stays on the floor, or falls back to it.
            at.z = if springs { at.z.max(floor) } else { floor.max(from.z - 60.0 * DT) };
        }
        at
    };
    // A cliff is a wall to a turtle, which would be shot up it otherwise.
    let cliff = |vel: Vec3, at: Vec3| creature.kind == Kind::Turtle && at.z - from.z > (vel.z.max(0.0) + 24.0) * DT;
    let mut next = place(creature.vel);
    if in_way(next, body) || cliff(creature.vel, next) {
        creature.stuck += 1;
        let fast = creature.vel.length().max(breed.speed * 0.3);
        let side = side_of(creature);
        let round = (ROUND.iter())
            .map(|&(by, lift)| veered(creature.vel, by * side, lift * fast))
            .map(|vel| (vel, place(vel)))
            .find(|&(vel, at)| !in_way(at, body) && !cliff(vel, at));
        next = match round {
            Some((vel, at)) => {
                creature.vel = vel * (fast / vel.length().max(1.0)).min(1.0);
                at
            }
            // Nowhere to go: it lets itself out upward, or stays.
            None if in_way(from, body) => held(from + vec3(0.0, 0.0, 40.0 * DT), body, creature.kind.top()),
            None => {
                creature.vel = creature.vel * -0.5;
                from
            }
        };
    } else {
        creature.stuck = creature.stuck.saturating_sub(1);
    }
    // Never out of the water, whatever pushed it.
    let out = next.z > creature.kind.top() || next.z < floor_height(next.x, next.y);
    creature.pos = if out { from } else { next };
    // It turns itself, or lies as it fell.
    if creature.kind == Kind::Squid || matches!(creature.mood, Mood::Dazed { .. }) {
        return;
    }
    face(creature, stands.is_some() && !springs);
}

/// Face a creature the way it goes, a part of the way each step.
fn face(creature: &mut Creature, walks: bool) {
    let mut turned = 0.0;
    if creature.vel.length() > 4.0 {
        let (heading, tilt) = heading_tilt(creature.vel);
        turned = wrapped(heading - creature.heading) * 0.16;
        if creature.kind == Kind::Turtle {
            // Never round in a jerk, even where a rock turns it.
            turned = turned.clamp(-0.05, 0.05);
        }
        creature.heading = wrapped(creature.heading + turned);
        creature.tilt += (tilt.clamp(-0.9, 0.9) - creature.tilt) * 0.2;
    }
    if walks {
        // As the floor lies under it.
        let ahead = Vec2::from_angle(creature.heading) * 9.0;
        let (x, y) = (creature.pos.x, creature.pos.y);
        let rise = floor_height(x + ahead.x, y + ahead.y) - floor_height(x - ahead.x, y - ahead.y);
        creature.tilt = heading_tilt(vec3(18.0, 0.0, rise)).1.clamp(-0.9, 0.9);
    }
    if matches!(creature.kind.way(), Way::Drift) {
        creature.tilt = 0.0;
    }
    let (much, share) = if creature.kind == Kind::Turtle { (70.0, 0.04) } else { (12.0, 0.1) };
    sways(creature, turned * much, share);
}

/// Bend a creature a part of the way toward how hard it turns.
pub(crate) fn sways(creature: &mut Creature, turns: f32, share: f32) {
    creature.bend += (turns.clamp(-1.0, 1.0) - creature.bend) * share;
}
