//! The crew: every diver there has ever been in this sea, and how one swims,
//! walks a deck, breathes and is hurt.
//!
//! A diver is a member's, 1 to [`MEMBERS`], and stays theirs from session to
//! session: what they carry is kept by member. A seat, 0 to [`SEATS`] less
//! one, is a place at the game now; [`Diver::seat`] is the seat that plays
//! the diver, or None while no one does, and then the diver is nowhere in the
//! sea. Alone, or in a match that is no shared world's, seat 0 is member 1,
//! seat 1 member 2, and each but the first comes in at the first thing its
//! player does.
//!
//! A step first puts each seat's input in its diver, [`Diver::input`], with
//! the last step's in [`Diver::prev`]. Everything a player does is read from
//! there: `diver.holds(FIRE)` and `diver.presses(USE)` are false while the
//! diver has a panel open or is out cold, so a system that asks them needs no
//! test of its own.

use std::f32::consts::TAU;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::works::Work;
use crate::base::parts::Part;
use crate::craft::{Aboard, Craft, CraftKind, Crafts, Does, Figure, deck, grampus};
use crate::seabed::{self, Ore, floor_height};
use crate::surface::swell;
use crate::figure;
use crate::keys::Learned;
use crate::supply::Kit;
use crate::vessels::hands::Open;
use crate::water::Hides;
use crate::shore::{self, Went};
use crate::ways::{aside, between, facing, heading_tilt, mix, wrapped};
use crate::{Event, Tuning, World, boat, chart, jetski, marlin, rig, sub, walker};

/// The players at once, and the members a shared world may have.
pub const SEATS: usize = 4;
pub const MEMBERS: usize = 2 * SEATS;

/// A diver standing: how wide and how high, 8 units to a metre, and how high
/// the head and the middle are over the feet.
pub const FIGURE: Figure = Figure {
    radius: 3.0,
    high: 14.0,
};
pub const HEAD: f32 = 12.5;
pub const MIDDLE: f32 = 7.0;
/// How far a camera goes up for one who comes aboard with their back to the
/// boat: over the lockers.
const OVER_DECK: f32 = 10.0;
/// How far ahead of them it looks then.
const LOOKS_DOWN: f32 = 30.0;
/// How far out of a hatch's mouth the eye of one who comes out of it is, and
/// how far a swimmer is whose fins are out of it.
const BEFORE: f32 = 4.5;
const CLEAR: f32 = 9.0;
const FINS: f32 = 14.0;

/// The highest a swimmer's middle comes: the head is out of the water.
pub const SWIM_TOP: f32 = -3.0;

/// The divers' numbers: a diver with no gear. [`Diver::gear`] is what one has
/// with what they wear.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiverTuning {
    /// Units per second swimming ahead, and up or down.
    pub swim: f32,
    pub lift: f32,
    /// The share of the speed asked for that a swimmer gains a step.
    pub response: f32,
    /// Units per second walking, the speed of a jump, and what a second of
    /// falling adds.
    pub walk: f32,
    /// The same ashore, in fins: on the sand, and up to the neck in water.
    #[serde(default = "waddle")]
    pub waddle: f32,
    #[serde(default = "wade")]
    pub wade: f32,
    pub jump: f32,
    pub gravity: f32,
    /// Radians the view turns for one count of the mouse, and its most up or
    /// down.
    pub sensitivity: f32,
    pub tilt_most: f32,
    pub health: i32,
    /// The steps of air a step at the surface gives back. How long a tank
    /// lasts is `[supply.gear]`'s.
    pub breathe: u32,
    /// The steps between two hurts with no air, and what one takes.
    pub drown_every: u32,
    pub drown: i32,
    /// The steps aboard that mend a point of health.
    pub mend_every: u32,
    /// How far the hand cutter reaches, and how fast the first of them cuts,
    /// in tenths of the sub's laser.
    pub cut_range: f32,
    pub cut_power: u32,
    /// The steps a diver out cold drifts before waking aboard.
    pub out: u32,
    /// How far behind the diver the camera stands, how far over, and how far
    /// to their right, so that they do not hide what they aim at.
    pub back: f32,
    pub up: f32,
    pub side: f32,
}

/// How fast one goes ashore in a world whose tuning is from before there was a
/// way there.
const fn waddle() -> f32 {
    28.0
}

const fn wade() -> f32 {
    17.0
}

/// What a diver can do with what they wear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gear {
    pub swim: f32,
    pub lift: f32,
    pub health: i32,
    pub air: u32,
    /// The places in the pack.
    pub carry: u32,
    pub cut_range: f32,
    pub cut_power: u32,
}

/// Where a diver is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "in", rename_all = "snake_case")]
pub enum At {
    /// Swimming: [`Diver::pos`] is the body's middle, in the world.
    Water,
    /// On a craft's deck: `pos` is the feet, in the craft's own frame, and
    /// `heading` is from the craft's.
    Deck { craft: u32 },
    /// At a craft's helm: as on its deck, standing at the wheel.
    Helm { craft: u32 },
    /// At the large sub's guns, seeing by the periscope.
    Guns { craft: u32 },
    /// On their feet on land, or in water too shallow to swim in: `pos` is the
    /// feet, in the world. `shore.rs` is how they come there and go.
    Ashore,
    /// At a gun of a MARLIN's deck, or at her winch, by its place in
    /// [`crate::marlin::MOUNTS`]: `pos` is the feet, in her frame.
    Mount { craft: u32, mount: u8 },
}

impl At {
    /// The craft or the base one is aboard.
    pub const fn aboard(self) -> Option<u32> {
        match self {
            At::Water | At::Ashore => None,
            At::Deck { craft } | At::Helm { craft } | At::Guns { craft } | At::Mount { craft, .. } => Some(craft),
        }
    }
}

/// One diver.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Diver {
    /// Whose it is, 1 to [`MEMBERS`].
    pub member: u8,
    /// The seat that plays it now.
    pub seat: Option<u8>,
    /// Whether its member has ever been here.
    pub known: bool,
    pub at: At,
    pub pos: Vec3,
    pub vel: Vec3,
    pub heading: f32,
    pub tilt: f32,
    pub health: i32,
    /// The steps of air left.
    pub air: u32,
    /// What they carry and wear, and the page they have open: `supply`'s.
    pub kit: Kit,
    /// Steps until a diver out cold wakes aboard; 0 while awake.
    pub out: u32,
    /// How far through a stroke or a stride, in 256ths. It changes only the
    /// picture.
    pub stride: u32,
    /// Whether the lamp is lit, for one who wears one.
    pub lamp: bool,
    /// Whether the last step cut at ore with no room for it.
    pub full: bool,
    /// The console of a craft or a base the diver works at.
    pub panel: Option<Open>,
    /// Their pointer on the chart, and the sign of their next pin.
    pub chart: chart::Table,
    /// The base's part in their hands, while they build.
    pub build: Option<Part>,
    /// How many metres they lift a base's first piece over the ground.
    pub lift: u8,
    /// Whether they steer the large sub by a view of her from outside, or at her guns
    /// look from under her keel.
    pub outside: bool,
    /// The bunk they wake in, by the piece of a base it is.
    pub bunk: Option<u32>,
    /// The large sub or the base whose rooms they were last in, unless they
    /// have been on the boat since: where they wake with no bunk.
    pub quarters: Option<u32>,
    /// The way a ladder is taking them that they took with `use`: up over 0, down
    /// under it, till they are off it. 0 while none does.
    #[serde(default)]
    pub climbs: i8,
    /// What they have done often enough for the hint bar to leave it out, and the steps
    /// they have done nothing for, after which it is back.
    #[serde(default)]
    pub learned: Learned,
    #[serde(default)]
    pub idle: u32,
    /// This step's input, and the last one's.
    pub input: Input,
    pub prev: Input,
}

/// What `use` would do for a diver now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prompt {
    Helm { craft: u32 },
    LeaveHelm { craft: u32 },
    Climb { craft: u32 },
    Board { craft: u32 },
    Store,
    Orders,
    Bench,
    /// A pod from orbit, on the water beside them.
    Pod,
    Revive { member: u8 },
    /// Take what lies loose at a spot of the sea, or kelp.
    Take { spot: u32, ore: Ore },
    /// Open a box of the earlier crew: its place in `finds::FINDS`.
    Find { find: usize },
    /// Take the large sub's guns.
    Guns { craft: u32 },
    LeaveGuns { craft: u32 },
    /// Out by a hatch into the sea.
    Out { hull: u32 },
    /// The consoles of a craft or a base.
    Refit { hull: u32 },
    Damage { hull: u32 },
    /// The chart of the sea.
    Chart { hull: u32 },
    /// Take the ladder to the floor over this one or under it, all the way.
    Ladder { hull: u32, up: bool },
    /// Held: weld a breach shut, or patch a wreck.
    Weld { hull: u32, breach: u32 },
    Patch { craft: u32 },
    Heal { hull: u32 },
    Bunk { piece: u32 },
    /// Dock the sub in the berth it is by.
    Dock { craft: u32 },
    /// Get astride a jetski, from the water or as she hangs from the crane, or
    /// off her; and hook her to the boat's crane.
    Ride { craft: u32 },
    Slip { craft: u32 },
    /// Leave a walking suit for the water beside it.
    ClimbOut { craft: u32 },
    Hook { craft: u32 },
    /// Lift a small sub that lies by the boat's davit out of the water.
    Lift { craft: u32 },
    /// Step on the rig of a suit bay.
    Suit,
    /// Stand to a gun or the winch of a MARLIN, and leave it.
    Mount { craft: u32, mount: u8 },
    LeaveMount { craft: u32, mount: u8 },
    /// Held: mend her hull, by the pump.
    Mend { craft: u32 },
    /// Work an extractor, a rig or a turret, by its id.
    Work { works: u32, does: Work },
}

/// Each member's color, that of the paint their suit's yoke has: the mark on
/// the others' screens.
pub const COLORS: [Color; MEMBERS] = [
    Color::hex(0xff_c0_3a),
    Color::hex(0xf2_7a_5a),
    Color::hex(0xf0_7a_a8),
    Color::hex(0xb0_80_f0),
    Color::hex(0x5a_9a_f0),
    Color::hex(0x49_e0_d0),
    Color::hex(0x72_c8_6a),
    Color::hex(0xf2_f0_e6),
];

impl Prompt {
    /// Whether it is supply's to do, in `Supply::turn`.
    pub const fn supplies(self) -> bool {
        matches!(self, Prompt::Store | Prompt::Orders | Prompt::Bench | Prompt::Pod | Prompt::Suit)
    }

    pub const fn words(self) -> &'static str {
        match self {
            Prompt::Helm { .. } => "take the helm",
            Prompt::LeaveHelm { .. } => "leave the helm",
            Prompt::Climb { .. } => "climb aboard",
            Prompt::Board { .. } => "board",
            Prompt::Store => "open the crew's stores",
            Prompt::Orders => "contracts and orders",
            Prompt::Bench => "make things at the bench",
            Prompt::Pod => "open the pod",
            Prompt::Revive { .. } => "revive",
            Prompt::Take { ore, .. } => match ore {
                Ore::Scrap => "take the scrap",
                Ore::Kelp => "gather kelp",
                Ore::Silica => "take the silica",
                Ore::Copper => "take the copper",
                Ore::Garnet => "take the garnet",
                Ore::Jade => "take the jade",
                Ore::Cobalt => "take the cobalt",
                Ore::Sulfur => "take the sulfur",
                Ore::Lumen => "take the lumen",
            },
            Prompt::Find { .. } => "open the box",
            Prompt::Guns { .. } => "man the guns",
            Prompt::LeaveGuns { .. } => "leave the guns",
            Prompt::Out { .. } => "dive out",
            Prompt::Refit { .. } => "refit and paint",
            Prompt::Damage { .. } => "damage control",
            Prompt::Chart { .. } => "read the chart",
            Prompt::Ladder { up: true, .. } => "climb up",
            Prompt::Ladder { up: false, .. } => "climb down",
            Prompt::Weld { .. } => "hold: weld the breach",
            Prompt::Patch { .. } => "hold: patch the wreck",
            Prompt::Heal { .. } => "mend your wounds",
            Prompt::Bunk { .. } => "sleep here from now on",
            Prompt::Dock { .. } => "dock",
            Prompt::Ride { .. } => "ride the jetski",
            Prompt::Slip { .. } => "slip off into the water",
            Prompt::ClimbOut { .. } => "climb out",
            Prompt::Hook { .. } => "hook the jetski to the boat",
            Prompt::Lift { .. } => "lift the PIKE out of the water",
            Prompt::Suit => "fit things to your suit",
            Prompt::Mount { mount: marlin::HARPOON, .. } => "man the harpoon",
            Prompt::Mount { mount: marlin::WINCH, .. } => "work the winch",
            Prompt::Mount { .. } => "climb down into the ball turret",
            Prompt::LeaveMount { mount: marlin::BALL, .. } => "climb out on deck",
            Prompt::LeaveMount { .. } => "step away",
            Prompt::Mend { .. } => "hold: mend the hull",
            Prompt::Work { does, .. } => does.words(),
        }
    }
}

impl Diver {
    fn new(member: u8, tuning: &Tuning) -> Diver {
        let kit = Kit::default();
        Diver {
            member,
            seat: None,
            known: false,
            at: At::Water,
            pos: Vec3::ZERO,
            vel: Vec3::ZERO,
            heading: 0.0,
            tilt: 0.0,
            health: tuning.diver.health,
            air: kit.stats(&tuning.supply).air,
            kit,
            out: 0,
            stride: 0,
            lamp: true,
            full: false,
            panel: None,
            chart: chart::Table::default(),
            build: None,
            lift: 0,
            outside: false,
            bunk: None,
            quarters: None,
            climbs: 0,
            learned: Learned::default(),
            idle: 0,
            input: Input::NONE,
            prev: Input::NONE,
        }
    }

    /// Whether the diver is in the sea: a seat plays it.
    pub fn here(&self) -> bool {
        self.seat.is_some()
    }

    /// What the diver can do with what they wear: the one place that gear,
    /// suits and tanks change the numbers.
    pub fn gear(&self, tuning: &Tuning) -> Gear {
        let (diver, worn) = (&tuning.diver, self.kit.stats(&tuning.supply));
        Gear {
            swim: diver.swim * worn.speed,
            lift: diver.lift * worn.speed,
            health: diver.health,
            air: worn.air,
            carry: worn.pack,
            cut_range: diver.cut_range,
            cut_power: (diver.cut_power as f32 * worn.cut).round() as u32,
        }
    }

    pub fn awake(&self) -> bool {
        self.here() && self.out == 0
    }

    /// Whether the diver's hands are free: awake, and with no page open.
    pub fn free(&self) -> bool {
        self.awake() && !self.kit.screen.is_open() && self.panel.is_none()
    }

    /// Whether the player holds an action, or has just pressed it.
    pub fn holds(&self, act: Act) -> bool {
        self.free() && self.input.held(act)
    }

    pub fn presses(&self, act: Act) -> bool {
        self.free() && self.input.newly_pressed(&self.prev).held(act)
    }

    /// The input as the body gets it: nothing held while it is not free.
    pub fn moves(&self) -> Input {
        if self.free() { self.input } else { Input::NONE }
    }

    /// The craft the diver is aboard, at its helm or not.
    pub fn aboard(&self) -> Option<u32> {
        self.at.aboard()
    }

    pub fn helm(&self) -> Option<u32> {
        match self.at {
            At::Helm { craft } => Some(craft),
            _ => None,
        }
    }

    pub fn guns(&self) -> Option<u32> {
        match self.at {
            At::Guns { craft } => Some(craft),
            _ => None,
        }
    }

    /// The pieces of goods in the pack.
    pub fn carried(&self) -> u32 {
        self.kit.pack.lines().map(|(_, count)| count).sum()
    }
}

/// Everyone, by member: the diver of member M is `divers[M - 1]`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Crew {
    pub divers: Vec<Diver>,
}

impl Crew {
    pub fn new(tuning: &Tuning) -> Crew {
        Crew {
            divers: (1..=MEMBERS as u8).map(|member| Diver::new(member, tuning)).collect(),
        }
    }

    pub fn get(&self, member: u8) -> &Diver {
        &self.divers[usize::from(member) - 1]
    }

    pub fn get_mut(&mut self, member: u8) -> &mut Diver {
        &mut self.divers[usize::from(member) - 1]
    }

    /// Those in the sea, in the order of their seats: the order every system
    /// takes them in.
    pub fn here(&self) -> Vec<u8> {
        (0..SEATS as u8)
            .filter_map(|seat| self.seated(u32::from(seat)).map(|diver| diver.member))
            .collect()
    }

    /// The diver a seat plays.
    pub fn seated(&self, seat: u32) -> Option<&Diver> {
        (self.divers.iter()).find(|diver| diver.seat.is_some_and(|at| u32::from(at) == seat))
    }

    /// The first thing that must never be true of a diver.
    pub fn check(&self, world: &World) -> Result<(), String> {
        for diver in self.divers.iter().filter(|diver| diver.here()) {
            let (member, at) = (diver.member, diver.pos);
            let gear = diver.gear(&world.tuning);
            if !(at.is_finite() && diver.vel.is_finite()) {
                return Err(format!("diver {member} is at ({}, {}, {})", at.x, at.y, at.z));
            }
            if self.divers.iter().any(|d| d.member != member && d.seat == diver.seat) {
                return Err(format!("diver {member} shares a seat"));
            }
            if !(0..=gear.health).contains(&diver.health) || diver.air > gear.air {
                return Err(format!(
                    "diver {member} has {} health of {} and {} air of {}",
                    diver.health, gear.health, diver.air, gear.air
                ));
            }
            if (diver.health == 0) != (diver.out > 0) {
                return Err(format!(
                    "diver {member} has {} health and {} steps to wake: one and only one is 0",
                    diver.health, diver.out
                ));
            }
            if diver.at == At::Water && (at.z > SWIM_TOP || seabed::solid(at, FIGURE.radius)) {
                return Err(format!(
                    "diver {member} at ({}, {}, {}) is out of the water, in the floor or in a rock",
                    at.x, at.y, at.z
                ));
            }
            if diver.at == At::Ashore
                && let Err(what) = shore::check(at)
            {
                return Err(format!("diver {member} at ({}, {}, {}) {what}", at.x, at.y, at.z));
            }
            if let Some(id) = diver.aboard() {
                let Some(aboard) = world.crafts.aboard(id) else {
                    return Err(format!("diver {member} is aboard {id}, which is gone"));
                };
                let stands = aboard.rooms(|deck, _, _| {
                    deck.on_ladder(at).is_some() || deck.stands(at, deck::DIVER_RADIUS, 0)
                });
                if stands == Some(false) {
                    return Err(format!(
                        "diver {member} at ({}, {}, {}) stands in a wall of {id}",
                        at.x, at.y, at.z
                    ));
                }
            }
            if let Some(craft) = diver.helm()
                && self.pilot(craft).is_some_and(|pilot| pilot.member != member)
            {
                return Err(format!("two divers are at the helm of craft {craft}"));
            }
        }
        Ok(())
    }

    /// Who is at a craft's helm.
    pub fn pilot(&self, craft: u32) -> Option<&Diver> {
        (self.divers.iter()).find(|diver| diver.here() && diver.helm() == Some(craft))
    }
}

/// Whether a swimmer may not be at `at`: in the floor, a rock or the dock,
/// out of the water or in a craft.
pub(crate) fn stops(crafts: &Crafts, at: Vec3, tick: u32) -> bool {
    at.z > SWIM_TOP || seabed::solid(at, FIGURE.radius) || crafts.hold(at, FIGURE.radius, tick)
}

/// How high one is at the most who is put in the water beside a craft: under the
/// waves, where a swimmer has room.
const PUT_OFF: f32 = -4.5;

/// The places round a small craft, nearest first and from its middle, where one who
/// gets off it comes to when there is no room right beside it.
pub(crate) fn round_about() -> impl Iterator<Item = Vec3> {
    (3..=16).flat_map(|far| {
        (0..12).map(move |way| (Vec2::from_angle(way as f32 * TAU / 12.0) * (far as f32 * 5.0)).at_height(0.0))
    })
}

/// How far from what is solid the eye behind a sub stays, and how near it one begins
/// to draw nearer: a little nearer than the sub itself comes to a rock, so what it
/// lies against is never in its eye's way.
const SUB_CLEAR: f32 = 5.0;
const SUB_SOFT: f32 = 7.5;

/// How near their own eye a diver's head is not drawn, with all of them, and from how
/// far off it is again; and the same for a sub's middle and its pilot.
const NEAR_HEAD: (f32, f32) = (11.0, 14.0);
const NEAR_SUB: (f32, f32) = (21.0, 25.0);
/// How near it is as good as in their head: they see their own arms.
const IN_HEAD: f32 = 3.0;

/// How low the eye behind one who rides a jetski comes: over the waves, and
/// over her saddle.
const RIDER_LOW: f32 = 10.0;

/// How far from the boat or the rig the crew is still by it, to a friend who joins.
const BY_THE_BOAT: f32 = 500.0;

/// How fast two decks may go for one to step from the one to the other.
const STEPS_OVER: f32 = 12.0;

/// How much further back than in the water the eye is behind one ashore.
const FAR_ASHORE: f32 = 1.3;

/// How many whole pieces of `share` a step fall on step `tick`: 2.5 is 2 and
/// 3 by turns, and 0.1 is one step in ten.
pub(crate) fn often(share: f32, tick: u32) -> u32 {
    let parts = u64::from((share.clamp(0.0, 1000.0) * 1000.0) as u32);
    let sum = |tick: u32| u64::from(tick) * parts / 1000;
    (sum(tick) - sum(tick.saturating_sub(1))) as u32
}

/// How far along a line an eye may stand, as a share of it from 0 to 1 and to a
/// hair: by twelfths it would jump. `sees` says whether it may at a share.
fn free_to_a_hair(sees: impl Fn(f32) -> bool) -> f32 {
    to_a_hair(free_by(12, &sees), 12, sees)
}

/// The same in so many steps, and no finer.
fn free_by(parts: u32, sees: impl Fn(f32) -> bool) -> f32 {
    let free = (1..=parts).take_while(|part| sees(*part as f32 / parts as f32)).last();
    free.map_or(0.0, |part| part as f32 / parts as f32)
}

/// The same from a share that so many steps have shown to be free.
fn to_a_hair(mut free: f32, parts: u32, sees: impl Fn(f32) -> bool) -> f32 {
    let mut step = 0.5 / parts as f32;
    while free < 1.0 && step > 0.001 {
        if sees(free + step) {
            free += step;
        }
        step /= 2.0;
    }
    free
}

impl World {
    /// Where a diver's middle is in the world.
    pub fn body(&self, member: u8) -> Vec3 {
        self.lifted(member, MIDDLE)
    }

    /// Where a diver's head is.
    pub fn head(&self, member: u8) -> Vec3 {
        let diver = self.crew.get(member);
        match diver.at {
            At::Water => diver.pos + facing(diver.heading, diver.tilt) * 4.0 + vec3(0.0, 0.0, 2.0),
            _ => self.lifted(member, HEAD),
        }
    }

    fn lifted(&self, member: u8, high: f32) -> Vec3 {
        let diver = self.crew.get(member);
        match diver.aboard().and_then(|id| self.crafts.aboard(id)) {
            None if diver.at == At::Ashore => diver.pos + vec3(0.0, 0.0, high),
            None => diver.pos,
            Some(Aboard::Craft(craft)) if craft.kind.closed() => craft.pos,
            Some(aboard) => aboard.pose(self.tick).to_world(diver.pos + vec3(0.0, 0.0, high)),
        }
    }

    /// The heading and the tilt of a diver's view in the world.
    pub fn view_of(&self, member: u8) -> (f32, f32) {
        let diver = self.crew.get(member);
        match diver.aboard().and_then(|id| self.crafts.aboard(id)) {
            None => (diver.heading, diver.tilt),
            Some(Aboard::Craft(craft)) if craft.kind.closed() => (craft.heading, craft.tilt),
            Some(aboard) => (wrapped(aboard.heading() + diver.heading), diver.tilt),
        }
    }

    /// Seat the members the inputs name, and unseat those who have gone. Who
    /// came and who went.
    pub(crate) fn seat(&mut self, inputs: &[Input; SEATS]) -> (Vec<u8>, Vec<u8>) {
        let (mut came, mut went) = (Vec::new(), Vec::new());
        let mut members = [0; SEATS];
        for (seat, input) in inputs.iter().enumerate() {
            let own = seat as u8 + 1;
            members[seat] = match (input.away, input.member) {
                (true, _) => 0,
                // With no member named, a seat no one plays looks as one whose
                // player holds nothing: a game alone gives all four. So a seat
                // but the first counts from the first thing its player does.
                (false, 0) => {
                    let in_seat = self.crew.get(own).seat == Some(seat as u8);
                    if seat == 0 || in_seat || *input != Input::NONE { own } else { 0 }
                }
                (false, member) => member.min(MEMBERS as u8),
            };
        }
        for diver in &mut self.crew.divers {
            if diver.seat.is_some_and(|seat| members[usize::from(seat)] != diver.member) {
                diver.seat = None;
                diver.kit.screen.close();
                diver.panel = None;
                diver.build = None;
                went.push(diver.member);
            }
        }
        for (seat, input) in inputs.iter().enumerate() {
            let member = members[seat];
            if member == 0 {
                continue;
            }
            if self.crew.get(member).seat.is_none() {
                self.come_back(member, seat as u8);
                came.push(member);
            }
            let diver = self.crew.get_mut(member);
            diver.prev = diver.input;
            diver.input = *input;
        }
        (came, went)
    }

    /// Bring in a member who takes a seat: to where they left the crew, if it
    /// is still a place to stand; else to where the crew is, if it is far
    /// from the boat; else as one who wakes.
    fn come_back(&mut self, member: u8, seat: u8) {
        let (at, pos, heading) = {
            let diver = self.crew.get(member);
            (diver.at, diver.pos, diver.heading)
        };
        self.come_aboard(member, seat);
        if let Some(at) = self.kept_place(at, pos) {
            let diver = self.crew.get_mut(member);
            (diver.at, diver.pos, diver.heading) = (at, pos, heading);
            return;
        }
        let own = self.crew.get(member);
        if own.bunk.is_some() || own.quarters.is_some() || self.crew_by_the_boat(member) {
            return;
        }
        let mates = self.crew.divers.iter().filter(|mate| mate.here() && mate.member != member);
        let rooms = mates.filter_map(|mate| mate.quarters).find_map(|id| self.quarters(id, member));
        if let Some((id, feet)) = rooms {
            let diver = self.crew.get_mut(member);
            (diver.at, diver.pos) = (At::Deck { craft: id }, feet);
        }
    }

    /// The boat or the rig, for one who is aboard it or nearest to it.
    pub fn home_of(&self, member: u8) -> &Craft {
        let aboard = self.crew.get(member).aboard().filter(|id| self.crafts.is_home(*id));
        aboard.and_then(|id| self.crafts.get(id)).unwrap_or_else(|| self.crafts.home_by(self.body(member)))
    }

    /// Whether anyone but `member` is by the boat or the rig, or nobody else is here.
    fn crew_by_the_boat(&self, member: u8) -> bool {
        let mut mates = self.crew.here().into_iter().filter(|mate| *mate != member).peekable();
        mates.peek().is_none() || mates.any(|mate| self.crafts.homes().any(|home| home.off(self.body(mate)) < BY_THE_BOAT))
    }

    /// The place in a craft or a base, or ashore, a diver was at when they left,
    /// if they may stand there now: at the helm of a small sub or a jetski, or on
    /// a floor with air. A post of the large sub is left to whoever took it since.
    fn kept_place(&self, at: At, pos: Vec3) -> Option<At> {
        if at == At::Ashore {
            return shore::may_stand(&self.crafts, pos, self.tick).then_some(at);
        }
        let id = at.aboard()?;
        let aboard = self.crafts.aboard(id)?;
        if !aboard.roomy() {
            let Aboard::Craft(craft) = aboard else { return None };
            // On the deck of a MARLIN, off her helm and her guns.
            if craft.kind == CraftKind::Marlin {
                return craft.whole().then_some(At::Deck { craft: id });
            }
            let free = !craft.kind.walked()
                && craft.whole()
                && craft.docked.is_none()
                && self.crew.pilot(id).is_none();
            return free.then_some(At::Helm { craft: id });
        }
        let stands = aboard.rooms(|deck, _, _| {
            deck.on_ladder(pos).is_some() || deck.stands(pos, deck::DIVER_RADIUS, 0)
        });
        // To the neck in water they still stand, and are of use.
        (stands == Some(true) && self.livable(id, pos, 11.0)).then_some(At::Deck { craft: id })
    }

    /// Where a diver comes to in the rooms of a craft or a base: by a station
    /// with air over it. None when it is lost or flooded.
    fn quarters(&self, id: u32, member: u8) -> Option<(u32, Vec3)> {
        let feet = self.crafts.aboard(id)?.rooms(|_, stations, _| {
            stations.iter().map(|station| station.feet).filter(|feet| self.livable(id, *feet, 8.0)).collect::<Vec<_>>()
        });
        // Each at a post of their own, and nobody at the helm before others.
        let feet = feet?;
        let last = feet.len().checked_sub(1)?;
        Some((id, feet[last - usize::from(member) % (last + 1)]))
    }

    /// Put a diver by the bunk they sleep in, or in the rooms they were last
    /// in, or on the deck of the boat or the rig, whole and with a full tank.
    pub(crate) fn come_aboard(&mut self, member: u8, seat: u8) {
        // The nearer of the boat and the rig, to where they went out cold, or to a mate
        // of one who comes in.
        let by = if self.crew.get(member).seat.is_some() {
            Some(self.body(member))
        } else {
            self.crew.here().into_iter().find(|mate| *mate != member).map(|mate| self.body(mate))
        };
        let home = by.map_or_else(|| self.crafts.home(), |by| self.crafts.home_by(by));
        let berths = if home.kind == CraftKind::Rig { rig::BERTHS } else { boat::BERTHS };
        let diver = self.crew.get(member);
        let bunk = diver.bunk.and_then(|bunk| self.berth_for(bunk));
        let rooms = diver.quarters.and_then(|id| self.quarters(id, member));
        let deck = (home.id, berths[usize::from(seat) % berths.len()]);
        let (aboard, feet) = bunk.or(rooms).unwrap_or(deck);
        let heading = if aboard == home.id && home.kind == CraftKind::Rig { rig::BERTHS_LOOK } else { 0.0 };
        let tuning = &self.tuning;
        let diver = self.crew.get_mut(member);
        let gear = diver.gear(tuning);
        diver.seat = Some(seat);
        diver.known = true;
        diver.at = At::Deck { craft: aboard };
        diver.pos = feet;
        diver.climbs = 0;
        diver.vel = Vec3::ZERO;
        diver.heading = heading;
        diver.tilt = 0.1;
        diver.health = gear.health;
        diver.air = gear.air;
        diver.out = 0;
        diver.kit.screen.close();
        diver.panel = None;
        diver.build = None;
    }

    /// One step of a diver's body: the view, then the walk or the swim. Who
    /// is at a helm moves with the craft.
    pub(crate) fn move_diver(&mut self, member: u8) -> Went {
        let tuning = &self.tuning.diver;
        let tick = self.tick;
        let crafts = &self.crafts;
        let diver = self.crew.get_mut(member);
        let input = diver.moves();
        // The sub's own hull is what turns at its helm.
        let steers = diver.helm().and_then(|id| crafts.get(id)).is_some_and(|c| c.kind.closed());
        if !steers {
            let (right, down) = input.look;
            diver.heading = wrapped(diver.heading + f32::from(right) * tuning.sensitivity);
            diver.tilt = (diver.tilt + f32::from(down) * tuning.sensitivity)
                .clamp(-tuning.tilt_most, tuning.tilt_most);
        }
        let (drive, slide) = (-input.axis_y(), input.axis_x());
        match diver.at {
            At::Helm { .. } | At::Guns { .. } => Went::On,
            At::Mount { craft, mount } => {
                let drop = crafts.get(craft).and_then(|craft| craft.rig.as_ref()).map_or(0.0, |rig| rig.drop);
                marlin::stand_to(diver, mount, drop);
                Went::On
            }
            At::Ashore => shore::walk(diver, crafts, tuning, tick),
            At::Deck { craft } => {
                let craft = match crafts.aboard(craft) {
                    // In rooms: along the floor and up and down the ladders.
                    Some(aboard) if aboard.roomy() => {
                        let go = facing(diver.heading, 0.0).ground() * drive
                            + aside(diver.heading).ground() * slide;
                        let go = if go.length() > 0.0 { go.normalized() * tuning.walk } else { Vec2::ZERO };
                        let climb = f32::from(u8::from(input.a)) - f32::from(u8::from(input.b));
                        let was = diver.pos;
                        // One whom a ladder takes goes all the way with it, unless they
                        // climb by hand.
                        if climb != 0.0 || diver.out > 0 {
                            diver.climbs = 0;
                        }
                        if diver.climbs == 0 {
                            diver.pos = aboard.go(diver.pos, go, climb, drive);
                        } else {
                            (diver.pos, diver.climbs) = aboard.taken(diver.pos, diver.climbs);
                        }
                        diver.vel = ((diver.pos - was) * (1.0 / DT)).ground().at_height(0.0);
                        diver.stride = (diver.stride + (diver.vel.length() * 0.12) as u32) % 256;
                        return Went::On;
                    }
                    Some(Aboard::Craft(craft)) => craft,
                    _ => {
                        diver.at = At::Water;
                        return Went::On;
                    }
                };
                let ahead = facing(diver.heading, 0.0).ground();
                let right = aside(diver.heading).ground();
                let go = ahead * drive + right * slide;
                let go = if go.length() > 0.0 { go.normalized() * tuning.walk } else { Vec2::ZERO };
                let mut fall = diver.vel.z - tuning.gravity * DT;
                let grounded = diver.vel.z == 0.0;
                if input.a && !diver.prev.a && grounded {
                    fall = tuning.jump;
                }
                let was = diver.pos;
                let mut walked = craft.walk(FIGURE, diver.pos, go * DT, fall);
                let pose = craft.pose(tick);
                // A cliff beside the boat stops one who jumps at it.
                if !walked.stands && shore::is_wall(pose.to_world(walked.at)) {
                    walked.at = was.ground().at_height(walked.at.z);
                }
                diver.pos = walked.at;
                diver.vel = go.at_height(walked.fall);
                diver.stride = (diver.stride + (go.length() * 0.12) as u32) % 256;
                // Off the deck and at the water: a dive.
                let middle = pose.to_world(walked.at + vec3(0.0, 0.0, MIDDLE));
                // Or by a beach at the sand, or water too shallow to swim in.
                let beach = shore::stands_up(crafts, middle.ground(), tick);
                let low = middle - vec3(0.0, 0.0, MIDDLE);
                if let Some(feet) = beach.filter(|feet| !walked.stands && low.z <= feet.z && !shore::is_wall(low)) {
                    let vel = pose.turn.apply(diver.vel);
                    (diver.at, diver.pos) = (At::Ashore, feet);
                    diver.vel = vel.ground().at_height(0.0);
                    diver.heading = wrapped(diver.heading + craft.heading);
                    return Went::Stepped;
                }
                if !walked.stands && middle.z <= SWIM_TOP + 1.0 {
                    let middle = vec3(middle.x, middle.y, middle.z.min(SWIM_TOP));
                    let middle = shore::room_by(crafts, middle, tick);
                    let vel = pose.turn.apply(diver.vel);
                    diver.at = At::Water;
                    diver.pos = middle;
                    diver.vel = craft.vel + vel * 0.6;
                    diver.heading = wrapped(diver.heading + craft.heading);
                    return Went::Dived;
                }
                Went::On
            }
            At::Water => {
                let gear = diver.gear(&self.tuning);
                let out = diver.out > 0;
                let rise = f32::from(u8::from(input.a)) - f32::from(u8::from(input.b));
                let mut wanted = facing(diver.heading, diver.tilt) * (drive * gear.swim)
                    + aside(diver.heading) * (slide * gear.swim * 0.7)
                    + vec3(0.0, 0.0, if out { 6.0 } else { rise * gear.lift });
                let mut response = tuning.response;
                // A booster pushes the way they swim, or the way they look.
                if let Some((speed, gains)) = diver.kit.rushes(&self.tuning.supply) {
                    let way = if wanted.length() > 1.0 { crate::ways::unit(wanted) } else { facing(diver.heading, diver.tilt) };
                    (wanted, response) = (way * speed.max(wanted.length()), gains);
                }
                diver.vel = diver.vel + (wanted - diver.vel) * response;
                diver.stride = (diver.stride + 2 + (diver.vel.length() * 0.12) as u32) % 256;
                let step = diver.vel * DT;
                let was = stops(crafts, diver.pos, tick);
                let mut pos = diver.pos;
                for (axis, part) in
                    [vec3(step.x, 0.0, 0.0), vec3(0.0, step.y, 0.0), vec3(0.0, 0.0, step.z)]
                        .into_iter()
                        .enumerate()
                {
                    let next = pos + part;
                    let next = vec3(next.x, next.y, next.z.min(SWIM_TOP));
                    if !stops(crafts, next, tick) {
                        pos = next;
                        continue;
                    }
                    // Up a slope it meets, as far as it was going along it.
                    let floor = floor_height(next.x, next.y) + FIGURE.radius + 0.01;
                    let over = vec3(next.x, next.y, floor);
                    let climb = floor - next.z;
                    if axis < 2
                        && climb > 0.0
                        && climb <= part.length() * 1.5 + 0.25
                        && !stops(crafts, over, tick)
                    {
                        pos = over;
                        continue;
                    }
                    match axis {
                        0 => diver.vel.x = 0.0,
                        1 => diver.vel.y = 0.0,
                        _ => diver.vel.z = 0.0,
                    }
                }
                // Held on both sides, as by a shore that lies aslant: along it,
                // the way nearest to the one they want.
                let (want, went) = (step.ground(), (pos - diver.pos).ground());
                if went.length() < want.length() * 0.2 {
                    let along = [0.5, -0.5, 0.9, -0.9, 1.3, -1.3].into_iter().find_map(|angle: f32| {
                        let (sin, cos) = trig::sin_cos(angle);
                        let way = vec2(want.x * cos - want.y * sin, want.x * sin + want.y * cos) * cos;
                        let next = pos + way.at_height(0.0);
                        (!stops(crafts, next, tick)).then_some((next, way))
                    });
                    if let Some((next, way)) = along {
                        pos = next;
                        diver.vel = (way * (1.0 / DT)).at_height(diver.vel.z);
                    }
                }
                diver.pos = pos;
                // A craft has come over the diver: they are pushed down from
                // it, or out to its side where the floor is near.
                if was && crafts.hold(pos, FIGURE.radius, tick) {
                    let over = crafts.list.iter().find(|craft| craft.holds(pos, FIGURE.radius, tick));
                    let away = over.map_or(Vec2::ZERO, |craft| (pos - craft.pos).ground().normalized());
                    // Or up a beach that rises beside them.
                    let beside = pos.ground() + away * 2.0;
                    let up = floor_height(beside.x, beside.y) + FIGURE.radius + 0.01 - pos.z;
                    let mut ways = vec![vec3(0.0, 0.0, -1.2), away.at_height(0.0) * 2.0, (away * 2.0).at_height(up.clamp(0.0, 2.5))];
                    // The large sub's hull is round: out the shortest way, or
                    // along her side where that is into the floor.
                    if let Some(craft) = over.filter(|craft| craft.kind == CraftKind::Grampus) {
                        let frame = craft.frame();
                        let out = grampus::outward(frame.to_local(pos));
                        let side = vec3(0.0, if out.y < 0.0 { -1.0 } else { 1.0 }, 0.0);
                        let turned = [out, (out + side) * 0.7, side, vec3(0.0, 0.0, 1.0)];
                        ways = turned.map(|way| frame.way_out(way) * 2.5).to_vec();
                    } else {
                        // Or along it, where the beach is too shallow to swim on up.
                        ways.extend([0.6, -0.6, 1.2, -1.2, 1.6, -1.6].map(|angle: f32| {
                            let (sin, cos) = trig::sin_cos(angle);
                            let way = vec2(away.x * cos - away.y * sin, away.x * sin + away.y * cos) * 2.0;
                            let at = pos.ground() + way;
                            way.at_height((floor_height(at.x, at.y) + FIGURE.radius + 0.01 - pos.z).clamp(0.0, 2.5))
                        }));
                    }
                    for push in ways {
                        let next = pos + push;
                        if next.z <= SWIM_TOP && !seabed::solid(next, FIGURE.radius) {
                            diver.pos = next;
                            break;
                        }
                    }
                }
                // Too shallow to swim: up on their feet.
                if !out && let Some(feet) = shore::stands_up(crafts, diver.pos.ground(), tick) {
                    (diver.at, diver.pos) = (At::Ashore, feet);
                    diver.vel = diver.vel.ground().at_height(0.0);
                    diver.build = None;
                }
                Went::On
            }
        }
    }

    /// What `use` would do for a diver now.
    pub fn prompt(&self, member: u8) -> Option<Prompt> {
        let diver = self.crew.get(member);
        if !diver.free() {
            return None;
        }
        match diver.at {
            _ if diver.build.is_some() => None,
            At::Helm { craft } if self.dock_near(craft).is_some() => Some(Prompt::Dock { craft }),
            At::Helm { craft } if self.hook_near(craft).is_some() => Some(Prompt::Hook { craft }),
            At::Helm { craft } => Some(match self.crafts.get(craft)?.kind {
                CraftKind::Jetski => Prompt::Slip { craft },
                CraftKind::Walker => Prompt::ClimbOut { craft },
                _ => Prompt::LeaveHelm { craft },
            }),
            At::Guns { craft } => Some(Prompt::LeaveGuns { craft }),
            At::Mount { craft, mount } => Some(Prompt::LeaveMount { craft, mount }),
            At::Deck { craft: id } => {
                let aboard = self.crafts.aboard(id)?;
                if aboard.roomy() {
                    return self.room_prompt(member, id, &aboard);
                }
                let craft = self.crafts.get(id)?;
                let station = craft.station_for(diver.pos, diver.heading).filter(|station| station.does != Does::Ladder);
                let Some(station) = station else {
                    return self.step_across(member, craft);
                };
                match station.does {
                    Does::Helm => self.crew.pilot(id).is_none().then_some(Prompt::Helm { craft: id }),
                    Does::Store => Some(Prompt::Store),
                    Does::Orders => Some(Prompt::Orders),
                    Does::Bench => Some(Prompt::Bench),
                    Does::Refit => Some(Prompt::Refit { hull: id }),
                    Does::Chart => Some(Prompt::Chart { hull: id }),
                    Does::Crane => self.crane_prompt(),
                    Does::Davit => self.davit_prompt(),
                    does @ (Does::Mount(_) | Does::Mend) => self.deck_prompt(member, craft, does),
                    Does::Ladder => None,
                }
            }
            At::Water | At::Ashore => {
                // The middle of them, on their feet or not.
                let body = self.body(member);
                let near = |at: Vec3| (at - body).length();
                let mate = (self.crew.divers.iter())
                    .filter(|mate| mate.here() && mate.out > 0 && matches!(mate.at, At::Water | At::Ashore))
                    .find(|mate| near(mate.pos) < 26.0);
                if let Some(mate) = mate {
                    return Some(Prompt::Revive { member: mate.member });
                }
                if self.supply.pod_near(body, self.tick, &self.tuning.supply).is_some() {
                    return Some(Prompt::Pod);
                }
                // What they look at within reach goes before a ladder over it:
                // it is gone once they have it, and the ladder is still there.
                let way = facing(diver.heading, diver.tilt);
                if diver.at == At::Water
                    && let Some(prompt) = self.works_prompt(member, body, way)
                {
                    return Some(prompt);
                }
                let loose = || {
                    if let Some(find) = self.find_in_hand(body, way) {
                        return Some(Prompt::Find { find });
                    }
                    let node = self.mining.in_hand(body, way).filter(|_| self.room(member) > 0)?;
                    Some(Prompt::Take { spot: node.spot, ore: node.ore() })
                };
                let free = |craft: &&Craft| {
                    craft.kind.small() && craft.whole() && craft.docked.is_none() && self.crew.pilot(craft.id).is_none()
                };
                let sub = (self.crafts.list.iter().filter(free))
                    .filter(|craft| near(craft.pos) < craft.kind.bound() + 16.0)
                    .min_by(|a, b| near(a.pos).total_cmp(&near(b.pos)));
                let ladder = (self.crafts.list.iter())
                    .filter_map(|craft| Some((craft.id, craft.pose(self.tick).to_world(self.ladder(craft, body)?))))
                    .min_by(|a, b| near(a.1).total_cmp(&near(b.1)));
                // A sub may lie by the boat's ladder: it is the one of the two that is
                // nearer to the way they look.
                let looks = |at: Vec3| (at - body).ground().normalized().dot(way.ground());
                let small = match (sub, ladder) {
                    (Some(sub), Some((_, to))) if looks(sub.pos) > looks(to) => Some(Prompt::Board { craft: sub.id }),
                    (_, Some((craft, _))) => Some(loose().unwrap_or(Prompt::Climb { craft })),
                    (Some(sub), None) => Some(Prompt::Board { craft: sub.id }),
                    (None, None) => None,
                };
                let way_in = small.or_else(|| self.hull_prompt(body));
                // A jetski may lie by the boat's ladder: it is the one of the
                // two that they face.
                if let Some(craft) = self.ride_near(body)
                    && (way_in.is_none() || self.faces(craft, body, way))
                {
                    return Some(loose().unwrap_or(Prompt::Ride { craft }));
                }
                way_in.or_else(loose)
            }
        }
    }

    /// Over to the deck of another craft that lies beside the one a diver stands on: from
    /// the rig's quay to a boat in the drydock, and back.
    fn step_across(&self, member: u8, from: &Craft) -> Option<Prompt> {
        let (body, way) = (self.body(member), self.view_of(member).0);
        let way = facing(way, 0.0).ground();
        let slow = |craft: &Craft| craft.vel.length() < STEPS_OVER;
        if !slow(from) {
            return None;
        }
        (self.crafts.list.iter())
            .filter(|craft| craft.id != from.id && craft.kind.walked() && craft.kind != CraftKind::Grampus && craft.whole() && slow(craft))
            .filter_map(|craft| Some((craft, craft.pose(self.tick).to_world(self.ladder(craft, body)?))))
            .filter(|(_, to)| (*to - body).ground().normalized().dot(way) > 0.4)
            .min_by(|a, b| (a.1 - body).length().total_cmp(&(b.1 - body).length()))
            .map(|(craft, _)| Prompt::Climb { craft: craft.id })
    }

    /// Whether one at `at` who looks along `way` has a craft before them.
    fn faces(&self, craft: u32, at: Vec3, way: Vec3) -> bool {
        self.crafts.get(craft).is_some_and(|craft| (craft.pos - at).ground().dot(way.ground()) > 0.0)
    }

    /// Where a swimmer at `at` stands who climbs a craft's nearest ladder.
    fn ladder(&self, craft: &Craft, at: Vec3) -> Option<Vec3> {
        let at = craft.pose(self.tick).to_local(at);
        let far = |s: &&crate::craft::Station| (s.at - at).length();
        (craft.kind.stations().iter())
            .filter(|s| s.does == Does::Ladder && far(s) <= s.reach)
            .min_by(|a, b| far(a).total_cmp(&far(b)))
            .map(|s| s.to)
    }

    /// Do what `use` does for a diver, once, as it is pressed.
    pub(crate) fn use_prompt(&mut self, member: u8, prompt: Prompt, events: &mut Vec<Event>) {
        if self.use_aboard(member, prompt, events) {
            return;
        }
        match prompt {
            Prompt::Helm { craft } => {
                let to = self.crafts.get(craft).and_then(|craft| {
                    (craft.kind.stations().iter()).find(|s| s.does == Does::Helm).map(|s| s.to)
                });
                let diver = self.crew.get_mut(member);
                diver.at = At::Helm { craft };
                diver.pos = to.unwrap_or(diver.pos);
                diver.vel = Vec3::ZERO;
                diver.heading = 0.0;
                diver.tilt = 0.12;
            }
            Prompt::LeaveHelm { craft: id } => {
                let Some(craft) = self.crafts.get(id) else {
                    return;
                };
                if craft.kind.walked() {
                    self.crew.get_mut(member).at = At::Deck { craft: id };
                } else if self.crafts.hangs(craft) {
                    self.stand_by_the_davit(member);
                } else {
                    let craft = craft.clone();
                    self.put_off(member, &craft);
                }
            }
            Prompt::Slip { craft } | Prompt::ClimbOut { craft } => {
                if let Some(craft) = self.crafts.get(craft).cloned() {
                    self.put_off(member, &craft);
                }
            }
            Prompt::Climb { craft: id } => {
                let Some(craft) = self.crafts.get(id) else {
                    return;
                };
                let Some(to) = self.ladder(craft, self.body(member)) else {
                    return;
                };
                let heading = craft.heading;
                let diver = self.crew.get_mut(member);
                diver.at = At::Deck { craft: id };
                diver.pos = to;
                diver.vel = Vec3::ZERO;
                diver.heading = wrapped(diver.heading - heading);
                diver.tilt = diver.tilt.clamp(-0.4, 0.4);
            }
            Prompt::Board { craft } => {
                let diver = self.crew.get_mut(member);
                diver.at = At::Helm { craft };
                diver.pos = Vec3::ZERO;
                diver.vel = Vec3::ZERO;
            }
            Prompt::Revive { member: mate } => {
                let gear = self.crew.get(mate).gear(&self.tuning);
                let mate = self.crew.get_mut(mate);
                mate.out = 0;
                mate.health = (gear.health / 3).max(1);
                mate.air = mate.air.max(gear.air / 3);
            }
            Prompt::Work { works, does } => self.use_works(member, works, does, events),
            // The rest is done by whoever's it is: `World::use_aboard`, and
            // `World::act` for the store.
            _ => {}
        }
    }

    /// Whether a swimmer may not be at a place.
    pub(crate) fn stops_diver(&self, at: Vec3) -> bool {
        stops(&self.crafts, at, self.tick)
    }

    /// Put a small sub's pilot, or who rides a jetski, in the water beside it,
    /// where there is room.
    pub(crate) fn put_off(&mut self, member: u8, craft: &Craft) {
        let tick = self.tick;
        if craft.kind == CraftKind::Jetski {
            let room = jetski::beside(craft).find(|at| !stops(&self.crafts, *at, tick));
            let diver = self.crew.get_mut(member);
            diver.at = At::Water;
            diver.pos = room.unwrap_or(craft.pos.ground().at_height(PUT_OFF));
            diver.vel = craft.vel * 0.5;
            diver.heading = wrapped(diver.heading + craft.heading);
            return;
        }
        let room = [
            aside(craft.heading) * 14.0,
            aside(craft.heading) * -14.0,
            vec3(0.0, 0.0, 14.0),
            facing(craft.heading, 0.0) * -22.0,
            vec3(0.0, 0.0, -14.0),
        ]
        .into_iter()
        .chain(round_about())
        .map(|off| craft.pos + off)
        .map(|at| at.ground().at_height(at.z.min(PUT_OFF)))
        .find(|at| !stops(&self.crafts, *at, tick));
        let diver = self.crew.get_mut(member);
        diver.at = At::Water;
        // With no room at all they float where the sub is, and swim out of it.
        diver.pos = room.unwrap_or(craft.pos.ground().at_height(craft.pos.z.min(PUT_OFF)));
        diver.vel = craft.vel * 0.5;
        diver.heading = craft.heading;
        diver.tilt = craft.tilt;
    }

    /// One step of a diver's breath and wounds. Whether they went out cold at
    /// this step, whether they woke, and whether their air has just run low.
    pub(crate) fn breathe(&mut self, member: u8) -> (bool, bool, bool) {
        let tick = self.tick;
        let breathes = self.breathes(member);
        let diver = self.crew.get_mut(member);
        let gear = diver.gear(&self.tuning);
        let tuning = &self.tuning.diver;
        let seat = diver.seat.unwrap_or(0);
        if diver.out > 0 {
            diver.out -= 1;
            let woke = diver.out == 0;
            if woke {
                self.come_aboard(member, seat);
            }
            return (false, woke, false);
        }
        let mut low = false;
        if breathes {
            diver.air = (diver.air + tuning.breathe).min(gear.air);
            let supply = &self.tuning.supply;
            diver.kit.rig.spare = (diver.kit.rig.spare + supply.rig.lung_fills).min(diver.kit.lung(supply));
        } else {
            let was = diver.air;
            // The cold makes a breath cost more, and the deep crushes a suit
            // that is not made for it.
            let worn = diver.kit.stats(&self.tuning.supply);
            let strain = worn.strain(-diver.pos.z, &self.tuning.supply.gear);
            // The spare lung keeps the last of the tank till it is empty itself.
            let breath = often(strain.air, tick);
            let spares = diver.air <= breath.max(1) && diver.kit.draw_spare(breath, &self.tuning.supply);
            if spares {
                diver.kit.note("On your spare lung");
            } else {
                diver.air = diver.air.saturating_sub(breath);
            }
            diver.health -= often(strain.crush, tick) as i32;
            low = was > gear.air / 4 && diver.air <= gear.air / 4;
            if diver.air == 0 && tick.is_multiple_of(tuning.drown_every.max(1)) {
                diver.health -= tuning.drown;
            }
        }
        // On the bare sand it takes longer than by the camp or aboard.
        let slower = if diver.at == At::Ashore && !shore::by_camp(diver.pos.ground()) { shore::MENDS } else { 1 };
        if breathes && diver.at != At::Water && tick.is_multiple_of(tuning.mend_every.max(1) * slower) {
            diver.health = (diver.health + 1).min(gear.health);
        }
        if diver.health <= 0 {
            diver.health = 0;
            diver.out = tuning.out.max(1);
            diver.kit.screen.close();
            diver.panel = None;
            diver.build = None;
            return (true, false, false);
        }
        (false, false, low)
    }

    /// Whether the camera may stand at `at`.
    fn sees_from(&self, at: Vec3) -> bool {
        at.z > floor_height(at.x, at.y) + 2.5
            && !self.crafts.hold(at, 1.5, self.tick)
            && !self.crafts.in_a_hung_sub(at, 1.5, self.tick)
            && (at.z > 0.0 || !seabed::solid(at, 1.5))
    }

    /// How far back from a diver's head toward a place their eye may stand, as
    /// a share of the way. One who swims up against a stone has their face in it:
    /// that is ahead of them, so what of it is no farther back than their own
    /// body is not in the way.
    fn free_behind(&self, from: Vec3, to: Vec3) -> f32 {
        let sees = |part: i32| self.sees_from(between(from, to, part as f32 / 12.0));
        let first = if sees(0) { 1 } else { (1..=3).find(|part| sees(*part)).unwrap_or(1) };
        let free = (first..=12).take_while(|part| sees(*part));
        free.last().map_or(0.0, |part| part as f32 / 12.0)
    }

    /// The same to a hair for one on their feet ashore: by a hull an eye that went
    /// back by twelfths would jump. It is kept over the sand and the water, so
    /// neither is in the way, nor a stone under them.
    fn free_ashore(&self, from: Vec3, to: Vec3) -> f32 {
        free_to_a_hair(|part: f32| {
            let at = between(from, to, part);
            self.sees_from(self.over_shore(at, 1.0))
        })
    }

    /// How far back the eye behind a sub may stand, as a share of its line, and how
    /// far it would with a little more room about it: nearer where rock stands between
    /// them or round it, and where the boat does; on the water every hull with decks is in
    /// the way, and what hangs from the crane. What grows is not, nor a jetski that goes
    /// by, or the eye would jump for it; nor, under the water, a large sub or a base, in
    /// whose bay or pool it docks.
    pub(crate) fn free_sub(&self, craft: &Craft, (from, eye): (Vec3, Vec3)) -> (f32, f32) {
        let middle = between(from, eye, 0.5);
        let rocks = seabed::rocks_near(middle.ground(), (eye - middle).ground().length() + SUB_SOFT);
        let up = sub::up(craft);
        let hangs = self.crafts.hangs(craft);
        let in_a_hull = |at: Vec3| {
            let mut hulls = self.crafts.list.iter().filter(|hull| if up { hull.kind.walked() } else { hull.kind == CraftKind::Tender });
            hulls.any(|hull| hull.holds(at, 1.5, self.tick)) || (up && !hangs && self.crafts.in_a_hung_sub(at, 1.5, self.tick))
        };
        let free = |room: f32| {
            let sees = |part: f32| {
                let at = sub::eye(craft, (from, eye), part);
                !seabed::solid_among(&rocks, at, room) && !in_a_hull(at)
            };
            // So fine that no bulwark or plate lies between two of them.
            to_a_hair(free_by(24, sees), 24, sees)
        };
        let hard = free(SUB_CLEAR);
        (hard, free(SUB_SOFT).min(hard))
    }

    /// The line of the eye behind a sub, lifted by so much, or by what the floor there
    /// asks for where that is not known.
    pub(crate) fn sub_line(&self, craft: &Craft, lift: Option<f32>) -> (Vec3, Vec3) {
        let camera = &self.tuning.camera;
        sub::eye_line(craft, camera, lift.unwrap_or_else(|| sub::lift(craft, camera)))
    }

    /// The line from the head of one on a deck to where their eye would be, and by
    /// what share it goes over them who come aboard with their back to the boat.
    fn deck_line(&self, member: u8) -> (Vec3, Vec3) {
        let (head, wanted) = self.eye_line(member);
        let (_, _, over) = self.over_who_boards(member, head, facing(self.view_of(member).0, self.view_of(member).1));
        (head + vec3(0.0, 0.0, over), wanted + vec3(0.0, 0.0, over))
    }

    /// One who comes aboard with their back to the boat is seen from over what stands
    /// on her deck: how far they are from where they will stand, what share of that is
    /// ahead of them, and how high over them the eye goes.
    fn over_who_boards(&self, member: u8, from: Vec3, ahead: Vec3) -> (f32, f32, f32) {
        let behind = self.figure_behind(member);
        let off = if self.boards(member) { behind.ground().length() } else { 0.0 };
        let away = if off > 0.0 { (ahead.dot(behind) / off * (off / 5.0).min(1.0)).max(0.0) } else { 0.0 };
        // No higher than there is room for: there may be a roof.
        let over = OVER_DECK * away;
        (off, away, over * self.free_behind(from, from + vec3(0.0, 0.0, over)))
    }

    /// Whether a member on a deck is still seen on their way there.
    pub(crate) fn boards(&self, member: u8) -> bool {
        let deck = self.passing(member).is_none() && matches!(self.crew.get(member).at, At::Deck { .. });
        deck && self.figure_behind(member).ground() != Vec2::ZERO
    }

    /// How far back from their head the eye of one on a deck may stand now, as a share
    /// of the way. In the wheelhouse, which is as narrow as a room, they see by their
    /// own eyes, and by the door it goes in after them with their steps.
    pub(crate) fn free_on_deck(&self, member: u8) -> f32 {
        let out = 1.0 - self.in_the_wheelhouse(member);
        if out <= 0.0 {
            return 0.0;
        }
        let (from, to) = self.deck_line(member);
        let free = self.free_behind(from, to);
        let free = if free > 0.0 { to_a_hair(free, 12, |part| self.sees_from(between(from, to, part))) } else { free };
        free.min(out)
    }

    /// How far a member's figure is in at the wheelhouse's door, 0 to 1.
    fn in_the_wheelhouse(&self, member: u8) -> f32 {
        if self.figure_aboard(member) != self.crafts.tender().map(|boat| boat.id) {
            return 0.0;
        }
        boat::in_the_house(self.figure_feet(member))
    }

    /// Whether a member's own figure, or the sub they are in, is left out of what they
    /// see themself: their eye is so near it that it would fill the picture. It is seen
    /// again from a little farther off than it goes, or it would flicker.
    pub(crate) fn too_near(&self, member: u8, eye: Vec3) -> bool {
        let Some((off, (near, far))) = self.off_themself(member, eye) else { return false };
        let mut is = false;
        self.close.show(&mut is, |close, is| *is = close.is(member));
        off < near || (is && off < far)
    }

    /// How far a member's eye is from what is drawn of them, and how near is too near
    /// and how far is not. None for one in rooms, and for one on their way aboard, who
    /// sees themself come.
    pub(crate) fn off_themself(&self, member: u8, eye: Vec3) -> Option<(f32, (f32, f32))> {
        let diver = self.crew.get(member);
        match diver.aboard().and_then(|id| self.crafts.aboard(id)) {
            Some(Aboard::Craft(craft)) if craft.kind.closed() => Some(((craft.pos - eye).length(), NEAR_SUB)),
            Some(aboard) if aboard.roomy() => None,
            _ if self.boards(member) => None,
            _ => Some(((self.figure_head(member) - eye).length(), NEAR_HEAD)),
        }
    }

    /// The place of an eye, over the sand and, by the share its diver is `up` on
    /// their feet, over the water: they see by their head, which is out of it, and
    /// one who looks up is seen from low over the ground.
    fn over_shore(&self, eye: Vec3, up: f32) -> Vec3 {
        if up == 0.0 {
            return eye;
        }
        let dry = mix(eye.z, eye.z.max(swell(eye.ground(), self.tick) + 2.0), up);
        eye.ground().at_height(dry.max(floor_height(eye.x, eye.y) + 3.0))
    }

    /// How far behind them a diver's eye is: further ashore, to see their fins.
    fn back(&self, member: u8) -> f32 {
        self.tuning.diver.back * mix(1.0, FAR_ASHORE, self.stands_ashore(member))
    }

    /// The line from the head of one in the world by themself to where their eye
    /// would be, with nothing in the way.
    pub(crate) fn eye_line(&self, member: u8) -> (Vec3, Vec3) {
        let tuning = &self.tuning.diver;
        let (heading, tilt) = self.view_of(member);
        let askew = self.passing(member).map_or((0.0, 0.0), |passing| passing.pass.askew());
        let (heading, tilt) = (heading + askew.0, tilt + askew.1);
        let head = self.eye_root(member);
        (head, head - facing(heading, tilt) * self.back(member) + aside(heading) * tuning.side + vec3(0.0, 0.0, tuning.up))
    }

    /// How far back from the head of a swimmer who is by a hatch their eye may
    /// stand now, as a share of the way.
    pub(crate) fn free_by_hatch(&self, member: u8) -> f32 {
        let (head, wanted) = self.eye_line(member);
        if self.crew.get(member).at == At::Ashore { self.free_ashore(head, wanted) } else { self.free_behind(head, wanted) }
    }

    /// Where a seat's camera stands, and the camera. A seat with no diver
    /// sees the boat.
    pub fn view(&self, seat: u32) -> (Vec3, Camera3) {
        let angle = self.tuning.camera.view_angle;
        let Some(diver) = self.crew.seated(seat) else {
            let boat = self.crafts.home();
            if boat.kind == CraftKind::Rig {
                return rig::title_view(angle);
            }
            // Near enough that her bow and stern show past the title's panel.
            let round = facing(boat.heading + 2.0, 0.0);
            // Of the whole of her: more of her lies aft of her place than ahead of it.
            let middle = boat.frame().to_world(vec3(-36.0, 0.0, 12.0));
            let eye = middle + round * 132.0 + vec3(0.0, 0.0, 14.0);
            return (eye, Camera3::look(eye, middle).angle(angle));
        };
        // At a gun of a deck they see over it, by the state alone: shots go by it.
        if let Some((eye, ahead)) = self.deck_sight(diver.member) {
            // The frame of the ball is all round their head.
            let near = if matches!(diver.at, At::Mount { mount: marlin::BALL, .. }) { 0.4 } else { 1.0 };
            return (eye, Camera3::look(eye, eye + ahead * 400.0).angle(angle).near(near));
        }
        let craft = diver.helm().and_then(|id| self.crafts.get(id));
        if let Some(craft) = craft.filter(|craft| craft.kind.closed()) {
            let line = self.sub_line(craft, self.drawn_up(diver.member));
            let eye = sub::eye(craft, line, self.drawn(diver.member).min(self.free_sub(craft, line).0));
            // What reaches no farther than its arms has the cross on what is before them.
            let far = if craft.kind == CraftKind::Walker { walker::AIM_AHEAD } else { sub::AIM_AHEAD };
            let at = craft.pos + facing(craft.heading, craft.tilt) * far;
            return (eye, Camera3::look(eye, at).angle(angle));
        }
        // At a suit bay's rig they see themself.
        if let Some((eye, at)) = self.rig_view(diver.member) {
            return (eye, Camera3::look(eye, at).angle(angle).near(0.4));
        }
        // One who goes through a hatch sees from the side of the wall they are
        // seen on.
        let passing = self.passing(diver.member);
        let (heading, tilt) = self.view_of(diver.member);
        let askew = passing.as_ref().map_or((0.0, 0.0), |passing| passing.pass.askew());
        // One who rides a jetski sees her turn before the eye comes round.
        let rides = craft.filter(|craft| craft.kind == CraftKind::Jetski).map(jetski::seen_from);
        let lags = rides.map_or(0.0, |(.., lags)| lags);
        let (heading, tilt) = (heading + askew.0 + lags, tilt + askew.1);
        let ahead = facing(heading, tilt);
        // In rooms a diver sees by their own eyes; at the guns, by the
        // periscope over the hull; and at the helm, if they like, from behind.
        let aboard = self.figure_aboard(diver.member).and_then(|id| self.crafts.aboard(id));
        if let Some(aboard) = aboard.filter(|aboard| aboard.roomy()) {
            let pose = aboard.pose(self.tick);
            let eye = match diver.at {
                At::Guns { .. } => self.gun_sight(diver.member).map_or(pose.to_world(grampus::PERISCOPE), |(eye, _)| eye),
                At::Helm { .. } if diver.outside => {
                    let round = pose.to_world(vec3(0.0, 0.0, 20.0));
                    let mut eye = round;
                    for part in 1..=12 {
                        let next = round - ahead * (part as f32 * 25.0) + vec3(0.0, 0.0, part as f32 * 4.0);
                        if part > 3 && next.z < floor_height(next.x, next.y) + 4.0 {
                            break;
                        }
                        eye = next;
                    }
                    eye
                }
                _ => {
                    // In the pool the eye is never under its water, nor in the ceiling
                    // on the ladder to a hatch.
                    let feet = self.figure_feet(diver.member);
                    let eye = feet.z + deck::DIVER_EYE;
                    let low = if aboard.is_large() { grampus::LOWER + 2.0 } else { eye };
                    let high = if aboard.is_large() { grampus::UPPER + grampus::HIGH - 1.5 } else { eye };
                    let eye = pose.to_world(feet.ground().at_height(eye.max(low).min(high)));
                    // Nor over the water, as she lies afloat.
                    if aboard.is_large() { vec3(eye.x, eye.y, eye.z.min(-2.0)) } else { eye }
                }
            };
            let eye = if eye.z.abs() < 2.0 { vec3(eye.x, eye.y, -2.0) } else { eye };
            return (eye, Camera3::look(eye, eye + ahead * 100.0).angle(angle).near(0.4));
        }
        let tuning = &self.tuning.diver;
        // Behind the boat and over it at its wheel, else at the diver's
        // shoulder.
        let (from, back, up, reach) = match craft {
            _ if let Some((from, back, up, _)) = rides => (from, back, up, 300.0),
            Some(craft) => (craft.pos + vec3(0.0, 0.0, 40.0), 190.0, 34.0, 400.0),
            // One who comes aboard is on the deck at once, and is seen to come:
            // the eye goes with what is seen.
            None => (self.eye_root(diver.member), mix(self.back(diver.member), crate::squid::SEEN_FROM, self.drawn_by_it(diver.member)), tuning.up, sub::AIM_AHEAD),
        };
        let (off, away, over) = self.over_who_boards(diver.member, from, ahead);
        let side = if craft.is_some() { 0.0 } else { tuning.side };
        let wanted = from - ahead * back + aside(heading) * side + vec3(0.0, 0.0, up);
        let (rise, mut wanted) = (from + vec3(0.0, 0.0, over), wanted + vec3(0.0, 0.0, over));
        if rides.is_some() {
            wanted.z = wanted.z.max(RIDER_LOW);
        }
        let hatch = self.by_hatch(diver.member);
        let ashore = self.stands_ashore(diver.member);
        // It draws back little by little, and not at once.
        let swims = passing.is_some() || matches!(diver.at, At::Water | At::Ashore);
        let deck = passing.is_none() && matches!(diver.at, At::Deck { .. });
        let far = if craft.is_some() && rides.is_none() {
            1.0
        } else if diver.at == At::Ashore {
            self.free_ashore(rise, wanted)
        } else if ashore > 0.0 && swims {
            // They have just begun to swim, and it is still drawing nearer.
            1.0
        } else if deck {
            self.free_on_deck(diver.member)
        } else {
            self.free_behind(rise, wanted)
        };
        let drawn = if swims || deck { self.drawn(diver.member).min(far) } else { far };
        let mut eye = between(rise, wanted, drawn);
        if craft.is_some() && rides.is_none() {
            eye.z = eye.z.max(16.0);
        }
        // One who comes out of a hatch is not seen from in it.
        if let Some((pass, left)) = hatch.filter(|(pass, _)| pass.leaves) {
            let (off, out) = pass.out_of(eye);
            eye = eye + out * ((BEFORE - off).max(0.0) * pass.kept_out(left));
        }
        // Never in the skin of the water, where neither side can be drawn.
        let sea = swell(eye.ground(), self.tick);
        if off > 0.0 {
            eye.z = eye.z.max(sea + 2.0);
        }
        eye = self.over_shore(eye, ashore);
        if (eye.z - sea).abs() < 2.0 {
            let over = from.z > sea - 1.0;
            eye.z = if over { sea + 2.0 } else { sea - 2.0 };
        }
        if let Some(passing) = &passing {
            // It turns to look after one who swims in, from the way they looked.
            let (heading, tilt) = heading_tilt(from + ahead * reach - eye);
            // To the hatch, and not to them: they may swim round behind it.
            let to = passing.pass.mouth() - eye;
            let (after, down) = if to.length() > 1.0 { heading_tilt(to) } else { (heading, tilt) };
            let turned = passing.pass.looks_after();
            let ahead = facing(heading + wrapped(after - heading) * turned, mix(tilt, down, turned));
            return (eye, Camera3::look(eye, eye + ahead * reach).angle(angle));
        }
        // And it looks down at them.
        let reach = reach + (LOOKS_DOWN - reach) * away.min(1.0).sqrt();
        (eye, Camera3::look(eye, from + ahead * reach).angle(angle))
    }

    /// The arms of a diver in rooms who sees by their own eyes, while their
    /// hands are at something.
    fn draw_own_arms(&self, d: &mut DrawList, diver: &Diver) {
        let (at, turn, stance) = self.figure(diver.member);
        let busy = stance.grips.iter().map(|grip| grip.share).fold(stance.both, f32::max);
        if busy.max(if stance.tool.is_some() { stance.hold } else { 0.0 }) < 0.05 || self.passing(diver.member).is_some() {
            return;
        }
        let gear = diver.kit.figure(usize::from(diver.member) - 1, usize::from(diver.member) % 4);
        figure::draw_arms(d, at, turn, &gear, &stance, 1.0, ("diver", u32::from(diver.member)));
    }

    /// Every diver's part of a scene but those inside a sub, for the eye of
    /// member `own`. In the scene `over` the water what of them is in it is drawn too, in
    /// the clear, but for what is behind a small sub that floats: it would lie on the half
    /// of her that is seen through the water, as they are there.
    pub(crate) fn draw_crew(&self, d: &mut DrawList, eye: Vec3, reach: f32, own: Option<u8>, over: bool, hides: Hides) {
        let within = self.crafts.within(eye);
        let afloat: Vec<&Craft> = self.crafts.list.iter().filter(|craft| over && craft.kind == CraftKind::Pike).collect();
        let shows = |at: Vec3| {
            afloat.is_empty() || at.z > swell(at.ground(), self.tick) || !afloat.iter().any(|craft| sub::covers(craft, eye, at, self.tick))
        };
        for diver in self.crew.divers.iter().filter(|diver| diver.here()) {
            let hull = self.figure_aboard(diver.member);
            let craft = hull.and_then(|id| self.crafts.aboard(id));
            if craft.is_some_and(|craft| craft.closed()) {
                continue;
            }
            // Who is in the ball is under a keel that this scene has not.
            if over && matches!(diver.at, At::Mount { mount: marlin::BALL, .. }) {
                continue;
            }
            // Those in rooms show only to an eye in them, and never to their
            // own, or to one of another who stands in the same place.
            let own = own == Some(diver.member);
            let same = (self.figure_head(diver.member) - eye).length() < 2.5;
            // At a suit bay's rig one sees oneself.
            let own = own && !(hull.is_some() && self.at_the_rig(diver));
            if craft.is_some_and(|craft| craft.roomy()) && (within != hull || own || same) {
                if own && within == hull {
                    self.draw_own_arms(d, diver);
                }
                continue;
            }
            let shown = match craft {
                Some(craft) if craft.roomy() => {
                    // One in the pool is in the room it is in.
                    let feet = self.figure_feet(diver.member);
                    let low = if craft.is_large() { grampus::LOWER } else { feet.z };
                    self.rooms_show(&craft, eye, feet.ground().at_height(feet.z.max(low)))
                }
                _ => !hides(self.body(diver.member) + self.figure_behind(diver.member), 24.0),
            };
            // From the rooms no one is seen through a shut door who is in the
            // mouth of it.
            let by = self.by_hatch(diver.member);
            let mouth = by.filter(|(pass, _)| within == Some(pass.gate.hull));
            let middle = self.body(diver.member) + self.figure_behind(diver.member);
            // An eye that is still as good as in their head sees past them.
            let in_it = by.is_some() && (self.figure_head(diver.member) - eye).length() < CLEAR;
            // Nor does one who cannot help but have it by their own head.
            if own && self.too_near(diver.member, eye) {
                if (self.figure_head(diver.member) - eye).length() < IN_HEAD {
                    self.draw_own_arms(d, diver);
                }
                continue;
            }
            // Two may stand in one place, at the chart.
            if !shown || in_it || (same && !own) || mouth.is_some_and(|(pass, _)| pass.out_of(middle).0 < FINS) {
                continue;
            }
            let gear = diver.kit.figure(usize::from(diver.member) - 1, usize::from(diver.member) % 4);
            let (at, turn, stance) = self.figure(diver.member);
            let shine = crate::water::shine(at, eye, reach);
            let shine = (if diver.lamp { shine } else { 0.0 }, shine);
            figure::draw_where(d, at, turn, &gear, &stance, shine, ("diver", u32::from(diver.member)), &shows);
        }
    }
}
