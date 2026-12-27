//! A diver's figure: the parts of `diver.mesh` put together in a pose.
//!
//! It holds no state. A game gives [`draw`] where the diver is, how they are
//! turned, what they wear and how they stand, a [`Stance`] whose [`Going`]
//! says where they are in their rounds, and gets the figure moving. Each part hangs from the joint
//! it turns on, so a pose is a few angles: `docs/art.md` lists the parts.
//!
//! A [`Stance`] may be between poses, a share of each, whose limbs go round as
//! `gait.rs` has them, and on top of them go a strike, a [`Blow`] read from the keys of `[moves]` in `tuning.toml`, a
//! [`Knock`] that throws the body about, and a left hand that reaches out.
//! `motion.rs` is what moves them from step to step.

use std::f32::consts::PI;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::gait::{self, Going, HEEL, Joints, TOE, posed};
use crate::pieces;
use crate::ways::{heading_tilt, mix, pointing, smooth, unit};

/// What a diver wears, each a number from 0, the plainest. A number past the
/// last is the last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Gear {
    /// Shorty, ribbed, plated, thermal, abyssal.
    pub suit: usize,
    /// One small bottle to a rebreather, 0 to 4.
    pub tank: usize,
    /// 0 to 2. Fins show only in the water and ashore.
    pub fins: usize,
    /// 0 to 2.
    pub lamp: usize,
    /// What a suit bay has fitted, a number a place of the suit as `rig::Mount` has
    /// them: 0 for nothing, 1 or 2 for the first or the second made for it.
    pub rig: [u8; 4],
    /// The color of the yoke over the shoulders, one of [`PAINTS`], by which a
    /// crew tells its divers apart.
    pub paint: usize,
    /// The skin where a suit shows it, 0 to 3.
    pub skin: usize,
}

/// The paints of `diver_band`, `boat_paint` and every other solid that comes
/// in paints, in the order of their numbers.
pub const PAINTS: [&str; 8] = [
    "AMBER", "CORAL", "ROSE", "VIOLET", "BLUE", "TEAL", "GREEN", "WHITE",
];

/// What a diver is doing. In the water a figure's place is its hips, the
/// middle of it; out of the water it is the ground under its feet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pose {
    /// Swimming along +x of the turn given, kicking.
    Swim,
    /// Upright in the water, holding still.
    Tread,
    /// On their feet, still.
    Stand,
    /// Walking or running, by the pace of its [`Going`].
    Walk,
    /// On their feet at a wheel, both hands out.
    Helm,
    /// On a ladder that is ahead of them.
    Climb,
    /// Out cold in the water: on their back, with the limbs adrift.
    Limp,
    /// Off the ground, in a jump or a fall.
    Leap,
    /// Over the side of a boat, out of the water.
    Haul,
    /// Ashore in fins, by the pace of its [`Going`]: still with none.
    Waddle,
    /// Astride a saddle, their hands ahead of them.
    Ride,
}

impl Pose {
    pub const ALL: [Pose; 11] = [
        Pose::Swim,
        Pose::Tread,
        Pose::Stand,
        Pose::Walk,
        Pose::Helm,
        Pose::Climb,
        Pose::Limp,
        Pose::Leap,
        Pose::Haul,
        Pose::Waddle,
        Pose::Ride,
    ];

    /// Whether a figure in it is in the water, its place its hips.
    pub const fn wet(self) -> bool {
        matches!(self, Pose::Swim | Pose::Tread | Pose::Limp)
    }
}

/// How much of each pose a figure is in, in the order of [`Pose::ALL`]. They
/// add up to 1.
pub type Shares = [f32; Pose::ALL.len()];

/// All of one pose.
pub const fn wholly(pose: Pose) -> Shares {
    let mut shares = [0.0; Pose::ALL.len()];
    shares[pose as usize] = 1.0;
    shares
}

/// What a hand holds: a solid whose grip is its origin and which points
/// along +x.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Cutter,
    Knife,
    Scanner,
    Welder,
    Torch,
    Builder,
    Speargun,
    BoltGun,
    ShockLance,
    RailSpear,
    Flare,
    /// Held in both hands, towing the diver.
    Scooter,
    Brimstone,
}

impl Tool {
    pub const fn solid(self) -> &'static str {
        match self {
            Tool::Cutter => "tool_cutter",
            Tool::Knife => "tool_knife",
            Tool::Scanner => "tool_scanner",
            Tool::Welder => "tool_welder",
            Tool::Torch => "tool_torch",
            Tool::Builder => "tool_builder",
            Tool::Speargun => "tool_speargun",
            Tool::BoltGun => "tool_bolt_gun",
            Tool::ShockLance => "tool_shock_lance",
            Tool::RailSpear => "tool_rail_spear",
            Tool::Flare => "tool_flare",
            Tool::Scooter => "tool_scooter",
            Tool::Brimstone => "tool_brimstone",
        }
    }

    /// Where its beam, spark or dart leaves it, from the grip.
    pub const fn tip(self) -> Vec3 {
        match self {
            Tool::Cutter => vec3(6.4, 0.0, 0.7),
            Tool::Knife => vec3(4.4, 0.0, 0.3),
            Tool::Scanner => vec3(2.8, 0.0, 0.9),
            Tool::Welder => vec3(5.3, 0.0, 0.9),
            Tool::Torch => vec3(2.8, 0.0, 0.0),
            Tool::Builder => vec3(4.2, 0.0, 0.8),
            Tool::Speargun => vec3(8.4, 0.0, 1.3),
            Tool::BoltGun => vec3(6.6, 0.0, 0.9),
            Tool::ShockLance => vec3(12.4, 0.0, 0.0),
            Tool::RailSpear => vec3(13.0, 0.0, 1.0),
            Tool::Flare => vec3(3.6, 0.0, 0.0),
            Tool::Scooter => vec3(5.6, 0.0, 0.0),
            Tool::Brimstone => vec3(9.6, 0.0, 0.9),
        }
    }
}

/// How a strike has the body at one moment, over the pose it is struck from.
/// All 0 is at rest.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Blow {
    /// The striking arm to the right, in radians; less than 0 is across the
    /// body.
    pub across: f32,
    /// The hand drawn back by its elbow, still pointing ahead; less than 0
    /// is thrust out.
    pub pull: f32,
    /// What is held, tipped up.
    pub kick: f32,
    /// The shoulders turned to the right, behind the striking arm.
    pub twist: f32,
    /// The trunk's lean ahead.
    pub lean: f32,
    /// The whole body back, in units.
    pub back: f32,
}

impl Blow {
    /// A share of it, from rest at 0 to all of it at 1.
    #[must_use]
    pub fn faded(self, share: f32) -> Blow {
        Blow::between(Blow::default(), self, share)
    }

    fn between(a: Blow, b: Blow, t: f32) -> Blow {
        Blow {
            across: mix(a.across, b.across, t),
            pull: mix(a.pull, b.pull, t),
            kick: mix(a.kick, b.kick, t),
            twist: mix(a.twist, b.twist, t),
            lean: mix(a.lean, b.lean, t),
            back: mix(a.back, b.back, t),
        }
    }
}

/// Where a strike has the body `at` steps after it was struck: a [`Blow`],
/// whatever is not named at rest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Key {
    pub at: f32,
    pub across: f32,
    pub pull: f32,
    pub kick: f32,
    pub twist: f32,
    pub lean: f32,
    pub back: f32,
}

impl Key {
    pub const fn blow(&self) -> Blow {
        let Key { across, pull, kick, twist, lean, back, .. } = *self;
        Blow { across, pull, kick, twist, lean, back }
    }
}

/// The strikes of a diver's weapons, `[moves]`: the picture only, which
/// nothing in the game reads. A blade hurts at the step it is struck, so what
/// is seen has to land within a few.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveTuning {
    pub knife: Vec<Key>,
    pub bolt: Vec<Key>,
    pub lance: Vec<Key>,
    pub spear: Vec<Key>,
}

impl MoveTuning {
    /// The strike of a weapon, `since` steps after it was struck: from rest
    /// through each key, and at rest after the last.
    pub fn blow(&self, tool: Tool, since: f32) -> Blow {
        let keys = match tool {
            Tool::Knife => &self.knife,
            Tool::BoltGun => &self.bolt,
            Tool::Brimstone => &self.spear,
            Tool::ShockLance => &self.lance,
            Tool::RailSpear => &self.spear,
            _ => return Blow::default(),
        };
        let mut from = Key::default();
        for &key in keys {
            if since < key.at {
                // Keys out of order, as a file being edited may have them,
                // go to the later at once.
                let part = (since - from.at) / (key.at - from.at).max(1e-3);
                return Blow::between(from.blow(), key.blow(), smooth(part));
            }
            from = key;
        }
        Blow::default()
    }
}

/// What throws a body about, over its pose: a bite, a stop. In radians.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Knock {
    /// The head going ahead.
    pub lean: f32,
    /// The head going to the left.
    pub roll: f32,
    /// The shoulders turning to the right.
    pub twist: f32,
    /// The arms flung out and the knees drawn up.
    pub limbs: f32,
}

/// How a figure stands on one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stance {
    pub shares: Shares,
    /// Whether it is in the water: its place is its hips.
    pub wet: bool,
    /// Whether it has its fins on: in the water, and ashore.
    pub fins: bool,
    /// Where it is in its strokes, its steps and its breath.
    pub going: Going,
    /// What the right hand holds, and how far the arm is raised to hold it
    /// out ahead, 0 to 1.
    pub tool: Option<Tool>,
    pub hold: f32,
    /// How far the held tool and the head are tipped down from level, in
    /// radians, for a figure that stands or treads.
    pub aim: f32,
    pub blow: Blow,
    pub knock: Knock,
    /// How fast a figure that treads goes ahead, to its right and up, as
    /// shares of a swimmer's speed: its body gives to it.
    pub drift: Vec3,
    /// How far the left hand reaches out, 0 to 1, and which way, in the
    /// figure's own frame.
    pub reach: f32,
    pub reach_to: Vec3,
    /// How far the head is turned to the right of the way the body faces, and
    /// how far down it is bent, both beside the pose.
    pub look: f32,
    pub nod: f32,
    /// How far the trunk is bent over what the hands are at, in radians.
    pub bends: f32,
    /// What each hand is at, the right one first.
    pub grips: [Grip; 2],
    /// How far the left hand holds what the right one does, 0 to 1.
    pub both: f32,
    /// Whether the left hand holds a tablet.
    pub tablet: bool,
    /// The way a shoulder gun points in the scene, of length 1; None for ahead.
    pub gun: Option<Vec3>,
    /// How hard a booster burns, 0 to 1.
    pub burns: f32,
}

/// A place a hand is put on, in the figure's own frame, and how far it is
/// there, 0 to 1. The elbow follows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grip {
    pub at: Vec3,
    pub share: f32,
    /// Whether it is the tip of the held tool that is put there.
    pub tip: bool,
}

impl Grip {
    pub const NONE: Grip = Grip { at: Vec3::ZERO, share: 0.0, tip: false };
}

impl Stance {
    /// In a pose, `phase` 256ths through its round.
    pub fn new(pose: Pose, phase: u32) -> Stance {
        Stance {
            shares: wholly(pose),
            wet: pose.wet(),
            fins: pose.wet() || matches!(pose, Pose::Waddle),
            going: Going::at(phase),
            tool: None,
            hold: 0.0,
            aim: 0.0,
            blow: Blow { across: 0.0, pull: 0.0, kick: 0.0, twist: 0.0, lean: 0.0, back: 0.0 },
            knock: Knock { lean: 0.0, roll: 0.0, twist: 0.0, limbs: 0.0 },
            drift: Vec3::ZERO,
            reach: 0.0,
            reach_to: Vec3::ZERO,
            look: 0.0,
            nod: 0.0,
            bends: 0.0,
            grips: [Grip::NONE; 2],
            both: 0.0,
            tablet: false,
            gun: None,
            burns: 0.0,
        }
    }

    /// The same with a tool held out ahead.
    #[must_use]
    pub const fn holding(self, tool: Tool) -> Stance {
        Stance { tool: Some(tool), hold: 1.0, ..self }
    }

    pub const fn share(&self, pose: Pose) -> f32 {
        self.shares[pose as usize]
    }
}

const BODIES: [&str; 5] = [
    "diver_body_0",
    "diver_body_1",
    "diver_body_2",
    "diver_body_3",
    "diver_body_4",
];
const ARMS: [&str; 5] = [
    "diver_arm_0",
    "diver_arm_1",
    "diver_arm_2",
    "diver_arm_3",
    "diver_arm_4",
];
const FORES: [&str; 5] = [
    "",
    "diver_fore_1",
    "diver_fore_2",
    "diver_fore_3",
    "diver_fore_4",
];
const FORES_BARE: [&str; 4] = [
    "diver_fore_0_0",
    "diver_fore_0_1",
    "diver_fore_0_2",
    "diver_fore_0_3",
];
const THIGHS: [&str; 5] = [
    "diver_thigh_0",
    "diver_thigh_1",
    "diver_thigh_2",
    "diver_thigh_3",
    "diver_thigh_4",
];
const SHINS: [&str; 5] = [
    "",
    "diver_shin_1",
    "diver_shin_2",
    "diver_shin_3",
    "diver_shin_4",
];
const SHINS_BARE: [&str; 4] = [
    "diver_shin_0_0",
    "diver_shin_0_1",
    "diver_shin_0_2",
    "diver_shin_0_3",
];
const FACES: [[&str; 4]; 2] = [
    [
        "diver_head_0_0",
        "diver_head_0_1",
        "diver_head_0_2",
        "diver_head_0_3",
    ],
    [
        "diver_head_1_0",
        "diver_head_1_1",
        "diver_head_1_2",
        "diver_head_1_3",
    ],
];
const HELMETS: [&str; 5] = ["", "", "diver_head_2", "diver_head_3", "diver_head_4"];
const TANKS: [&str; 5] = [
    "diver_tank_0",
    "diver_tank_1",
    "diver_tank_2",
    "diver_tank_3",
    "diver_tank_4",
];
const FINS: [&str; 3] = ["diver_fin_0", "diver_fin_1", "diver_fin_2"];
const LAMPS: [&str; 3] = ["diver_lamp_0", "diver_lamp_1", "diver_lamp_2"];
const BANDS: [&str; 8] = [
    "diver_band_0",
    "diver_band_1",
    "diver_band_2",
    "diver_band_3",
    "diver_band_4",
    "diver_band_5",
    "diver_band_6",
    "diver_band_7",
];

/// How wide each suit's shoulders are beside the plainest's, for the yoke and
/// the lamp over them.
const BROAD: [f32; 5] = [1.0, 1.03, 1.12, 1.2, 1.3];

/// The hips over the ground of a figure that stands.
pub(crate) const STOOD: f32 = THIGH + SHIN - SOLE;
/// The joints on the trunk, from the hips.
pub(crate) const SHOULDER: Vec3 = vec3(0.0, 2.1, 4.5);
const NECK: Vec3 = vec3(0.0, 0.0, 5.1);
pub(crate) const HIP: Vec3 = vec3(0.0, 0.9, 0.0);
/// How long an upper arm, a forearm to its grip, a thigh and a shin are.
pub(crate) const ARM: f32 = 2.7;
pub(crate) const FORE: f32 = 2.9;
pub(crate) const THIGH: f32 = 3.2;
pub(crate) const SHIN: f32 = 3.0;
/// The sole's height from the ankle, and the share of the way its legs are
/// turned that a figure's trunk turns with them.
pub(crate) const SOLE: f32 = -0.75;
const TURNS: f32 = 0.45;

/// How a tool in both hands is held: how far it is drawn in, and the shoulders
/// turned behind it, in radians; and where on it the left hand is, from the
/// grip.
const DRAWN_IN: f32 = 0.75;
const TURNED_IN: f32 = 0.5;
const FOREGRIP: Vec3 = vec3(1.6, -0.5, -0.1);

fn joints(stance: &Stance) -> Joints {
    let mut j = Joints::default();
    for pose in Pose::ALL {
        let share = stance.share(pose);
        if share > 0.0 {
            j.add(&posed(pose, &stance.going), share);
        }
    }

    // One who treads leans the way they go, with their legs behind; going up
    // they are long and thin, and going down their arms float.
    let tread = stance.share(Pose::Tread);
    let (ahead, right, up) = (stance.drift.x * tread, stance.drift.y * tread, stance.drift.z * tread);
    j.lean += ahead * 0.35;
    for side in 0..2 {
        j.hip[side] -= ahead * 0.25 + up.max(0.0) * 0.2;
        j.knee[side] *= 1.0 - up.clamp(0.0, 1.0) * 0.5;
        j.out[side] -= up * 0.45;
        j.splay[side] -= right * if side == 0 { 0.4 } else { -0.4 };
    }

    // The right arm holds a tool out; it is hand 0, on the +y side. A swimmer
    // lies along the way they go, so there it is over their head.
    let swims = stance.share(Pose::Swim);
    let level = PI / 2.0 - 0.25 - stance.aim * (1.0 - swims);
    let (shoulder, out, elbow, hands) = if stance.tool == Some(Tool::Scooter) {
        (mix(level, 2.75, swims), 0.0, 0.25, 2)
    } else {
        (mix(level, 2.55, swims), 0.05 * swims, mix(0.25, 0.3, swims), 1)
    };
    for side in 0..hands {
        j.shoulder[side] = mix(j.shoulder[side], shoulder, stance.hold);
        j.out[side] = mix(j.out[side], out, stance.hold);
        j.elbow[side] = mix(j.elbow[side], elbow, stance.hold);
    }
    j.nod += stance.aim * 0.7 * stance.hold * (1.0 - swims);

    // Held in both hands it is drawn in to the chest.
    let Blow { pull, kick, lean, .. } = stance.blow;
    let pull = pull + stance.both * DRAWN_IN;
    j.shoulder[0] += kick - pull;
    j.elbow[0] = (j.elbow[0] + pull).max(0.0);
    j.lean += lean + stance.bends;
    j.nod += stance.nod;

    let Knock { lean, limbs, .. } = stance.knock;
    j.lean += lean;
    j.nod -= lean * 0.6;
    for side in 0..2 {
        // The arm that holds a thing holds on to it.
        let free = if side == 0 { 1.0 - stance.hold * 0.7 } else { 1.0 };
        j.out[side] += limbs * free;
        j.elbow[side] = (j.elbow[side] + limbs * 0.6 * free).max(0.0);
        j.hip[side] += limbs * if side == 0 { 0.7 } else { 0.4 };
        j.knee[side] = (j.knee[side] + limbs * 0.9).max(0.0);
    }
    // One who waddles gives at the knees by the same step.
    let sink = stance.going.sink * (1.0 - stance.share(Pose::Waddle));
    if !stance.wet && sink > 0.0 {
        j.sink(sink);
    }
    j
}

/// About the figure's own y: more than 0 brings what hangs down ahead.
fn swing(angle: f32) -> Turn3 {
    Turn3::about(vec3(0.0, 1.0, 0.0), -angle)
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    vec3(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x)
}

fn outward(angle: f32) -> Turn3 {
    Turn3::about(vec3(1.0, 0.0, 0.0), angle)
}

/// Part of the way from one turn to another, by the shorter way round.
fn turned(a: Turn3, b: Turn3, t: f32) -> Turn3 {
    let t = f64::from(t);
    let near = if a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w < 0.0 { -t } else { t };
    let mix = |a: f64, b: f64| a * (1.0 - t) + b * near;
    Turn3::new(mix(a.x, b.x), mix(a.y, b.y), mix(a.z, b.z), mix(a.w, b.w)).unit().unwrap_or(b)
}

/// A figure's joints put in the scene.
struct Rig {
    j: Joints,
    hips: Vec3,
    /// The way the figure faces, upright; the shoulders, leaned and turned
    /// from there; and what the legs hang from: the trunk in the water, and on
    /// the ground straight down, along the way they step.
    level: Turn3,
    chest: Turn3,
    legs: Turn3,
    /// The way the legs step, level: what a fin on the ground lies along.
    along: Turn3,
    /// How far the head is turned back on the shoulders to look ahead.
    looks: f32,
    /// How far the arm that holds a thing is turned back, to stay on its mark.
    steady: f32,
    blow: Blow,
    reach: f32,
    reach_to: Vec3,
    /// What the hands are at, in the scene.
    grips: [Grip; 2],
    both: f32,
    /// From the right hand's grip to the tip of what it holds, in the
    /// forearm's frame.
    tip: Vec3,
}

/// An arm in the scene: its two joints and their turns.
struct Arm {
    shoulder: Vec3,
    upper: Turn3,
    elbow: Vec3,
    fore: Turn3,
}

/// A leg in the scene: its joints and their turns, the last a fin's.
struct Leg {
    hip: Vec3,
    thigh: Turn3,
    knee: Vec3,
    shin: Turn3,
    ankle: Vec3,
    foot: Turn3,
}

impl Arm {
    /// The hand's grip and the way what it holds points.
    fn hand(&self) -> (Vec3, Turn3) {
        let grip = self.elbow + self.fore.apply(vec3(0.0, 0.0, -FORE));
        (grip, self.fore * swing(-PI / 2.0))
    }
}

impl Rig {
    fn new(at: Vec3, turn: Turn3, stance: &Stance) -> Rig {
        let j = joints(stance);
        // On the ground the lower foot is on it, or over it in a run.
        let stood = STOOD + j.bob;
        let lift = if stance.wet { j.bob } else { mix(stood.max(j.stands()), stood, stance.share(Pose::Waddle)) };
        // One out cold ashore lies on the ground.
        let lift = if stance.wet { lift } else { lift * (1.0 - 0.8 * stance.share(Pose::Limp)) };
        // A swimmer's place is the middle of them, not their hips.
        let slide = -2.0 * stance.share(Pose::Swim) - stance.blow.back - gait::HANGS * stance.share(Pose::Climb);
        let Knock { lean, roll, twist, .. } = stance.knock;
        // What throws a body turns it and carries it a little.
        let level = turn * Turn3::about(vec3(1.0, 0.0, 0.0), roll);
        let way = stance.going.way * (stance.share(Pose::Walk) + stance.share(Pose::Leap) + stance.share(Pose::Waddle));
        let along = level * Turn3::about_z(way);
        let hips = at + turn.apply(vec3(slide + lean * 3.0, -roll * 3.0, lift)) + along.apply(vec3(0.0, j.sway, 0.0));
        let hung = level * Turn3::about_z(way * TURNS);
        let body = hung * outward(j.roll) * swing(-j.lean);
        let afloat: f32 = Pose::ALL.into_iter().filter(|pose| pose.wet()).map(|pose| stance.share(pose)).sum();
        let held = stance.both * TURNED_IN;
        let turns = stance.blow.twist + j.twist + held;
        Rig {
            j,
            hips,
            level,
            chest: body * Turn3::about_z(turns + twist),
            legs: turned(along, body, afloat),
            along,
            looks: turns + way * TURNS - stance.look,
            steady: stance.blow.twist + held + j.twist * stance.hold,
            blow: stance.blow,
            reach: stance.reach,
            reach_to: stance.reach_to,
            grips: stance.grips.map(|grip| Grip { at: at + turn.apply(grip.at), ..grip }),
            both: stance.both,
            // Only a torch is held by where its tip is, and it may be put
            // away before the hand is.
            tip: swing(-PI / 2.0).apply(Tool::Welder.tip()),
        }
    }

    fn arm(&self, side: usize) -> Arm {
        let j = &self.j;
        let sign = if side == 0 { 1.0 } else { -1.0 };
        let shoulder = self.hips + self.chest.apply(vec3(SHOULDER.x, SHOULDER.y * sign, SHOULDER.z));
        // The shoulders turn behind the arm that holds a thing or strikes,
        // which keeps to its mark.
        let chest = if side == 0 { self.chest * Turn3::about_z(-self.steady) } else { self.chest };
        let mut upper = chest * outward(j.out[side] * sign) * swing(j.shoulder[side]);
        let mut elbow = j.elbow[side];
        if side == 0 && self.blow != Blow::default() {
            // It goes to a side about the figure's own up, however its trunk
            // lies.
            upper = self.level * Turn3::about_z(self.blow.across) * self.level.inverse() * upper;
        }
        if side == 1 && self.reach > 0.0 {
            let (heading, tilt) = heading_tilt(self.reach_to);
            let to = self.level * Turn3::about_z(heading) * swing(PI / 2.0 - tilt);
            upper = turned(upper, to, self.reach);
            elbow += (0.15 - elbow) * self.reach;
        }
        let mut to = |place: Vec3, end: Vec3, share: f32| {
            let (arm, bend) = self.reaches(side, shoulder, place, end);
            upper = turned(upper, arm, share);
            elbow += (bend - elbow) * share;
        };
        let palm = vec3(0.0, 0.0, -FORE);
        if side == 1 && self.both > 0.0 {
            let (grip, points) = self.arm(0).hand();
            to(grip + points.apply(FOREGRIP), palm, self.both);
        }
        let grip = &self.grips[side];
        if grip.share > 0.0 {
            to(grip.at, if grip.tip { palm + self.tip } else { palm }, grip.share);
        }
        let fore = upper * swing(elbow);
        let elbow = shoulder + upper.apply(vec3(0.0, 0.0, -ARM));
        Arm { shoulder, upper, elbow, fore }
    }

    /// How an upper arm is turned and its elbow bent, for the `end` of the
    /// forearm, told in its own frame, to be at a place, or as near to it as an
    /// arm is long. The elbow is under it and out to its side.
    fn reaches(&self, side: usize, shoulder: Vec3, to: Vec3, end: Vec3) -> (Turn3, f32) {
        let lower = vec2(end.x, end.z).length();
        let way = to - shoulder;
        let far = way.length().clamp((ARM - lower).abs() + 0.2, ARM + lower - 0.02);
        let way = if way.length() > 0.01 { unit(way) } else { self.chest.apply(vec3(1.0, 0.0, 0.0)) };
        let cos = (far * far - ARM * ARM - lower * lower) / (2.0 * ARM * lower);
        let sin = (1.0 - cos * cos).max(0.0).sqrt();
        // The way to the end, and square to it that to the elbow, as the upper
        // arm hangs; the same two as they are to be.
        let ends = unit(vec3(lower * sin, 0.0, -ARM - lower * cos));
        let bends = vec3(ends.z, 0.0, -ends.x);
        let out = if side == 0 { 0.7 } else { -0.7 };
        let low = self.level.apply(vec3(-0.3, out, -1.0));
        let low = unit(low - way * low.dot(way));
        let across = cross(ends, way);
        let axis = if across.length() > 1e-4 { unit(across) } else { bends };
        let there = Turn3::about(axis, trig::atan2(across.length(), ends.dot(way)));
        let bent = there.apply(bends);
        let rolled = Turn3::about(way, trig::atan2(way.dot(cross(bent, low)), bent.dot(low)));
        (rolled * there, trig::atan2(sin, cos) - trig::atan2(end.x, -end.z))
    }

    fn leg(&self, side: usize) -> Leg {
        let j = &self.j;
        let sign = if side == 0 { 1.0 } else { -1.0 };
        let hip = self.hips + self.legs.apply(vec3(HIP.x, HIP.y * sign, HIP.z));
        let thigh = self.legs * outward(j.splay[side] * sign) * swing(j.hip[side]);
        let knee = hip + thigh.apply(vec3(0.0, 0.0, -THIGH));
        let shin = thigh * swing(-j.knee[side]);
        let ankle = knee + shin.apply(vec3(0.0, 0.0, -SHIN));
        let mut foot = shin * swing(-j.toe[side]);
        if j.flat[side] > 0.0 {
            let own = self.along * Turn3::about_z(j.turnout * sign) * outward(j.edge[side]) * swing(j.pitch[side]);
            foot = turned(foot, own, j.flat[side]);
        }
        Leg { hip, thigh, knee, shin, ankle, foot }
    }
}

/// Where a held tool's beam, spark or dart leaves it, in the scene.
pub fn tool_tip(at: Vec3, turn: Turn3, stance: &Stance) -> Option<Vec3> {
    let tool = stance.tool?;
    let (grip, points) = Rig::new(at, turn, stance).arm(0).hand();
    Some(grip + points.apply(tool.tip()))
}

/// Where a figure's head is: the joint of its neck.
pub fn neck(at: Vec3, turn: Turn3, stance: &Stance) -> Vec3 {
    let rig = Rig::new(at, turn, stance);
    rig.hips + rig.chest.apply(NECK)
}

/// Where the soles of a figure's feet are, the right one's and the left's: the
/// heel and the toe of each.
pub fn soles(at: Vec3, turn: Turn3, stance: &Stance) -> [[Vec3; 2]; 2] {
    let rig = Rig::new(at, turn, stance);
    [0, 1].map(|side| {
        let Leg { shin, ankle, .. } = rig.leg(side);
        [HEEL, TOE].map(|end| ankle + shin.apply(vec3(end, 0.0, SOLE)))
    })
}

/// Where the hands of a figure are, the right one's grip and the left's.
pub fn hands(at: Vec3, turn: Turn3, stance: &Stance) -> [Vec3; 2] {
    let rig = Rig::new(at, turn, stance);
    [0, 1].map(|side| rig.arm(side).hand().0)
}

/// Where the ends of a swimmer's fins are, the right one's and the left's,
/// about: fins are of several lengths.
pub fn fins(at: Vec3, turn: Turn3, stance: &Stance) -> [Vec3; 2] {
    let rig = Rig::new(at, turn, stance);
    [0, 1].map(|side| {
        let Leg { foot, ankle, .. } = rig.leg(side);
        ankle + foot.apply(vec3(5.0, 0.0, -0.4))
    })
}

/// Where the undersides of a figure's fins are, the right one's and the left's:
/// under the heel and near the tip of each.
pub fn webs(at: Vec3, turn: Turn3, stance: &Stance) -> [[Vec3; 2]; 2] {
    let rig = Rig::new(at, turn, stance);
    [0, 1].map(|side| {
        let Leg { foot, ankle, .. } = rig.leg(side);
        [vec3(0.0, 0.0, SOLE), vec3(5.0, 0.0, -0.55)].map(|end| ankle + foot.apply(end))
    })
}

/// Draw a diver, tagged `kind` and `id`. `turn` is the way they face and are
/// tipped: `Turn3::about_z(heading)` for one on their feet, the way they swim
/// for one in the water. `shine` is how strongly their lamp shines, and what
/// else of theirs gives light.
pub fn draw(
    d: &mut DrawList,
    at: Vec3,
    turn: Turn3,
    gear: &Gear,
    stance: &Stance,
    shine: (f32, f32),
    tag: (&'static str, u32),
) {
    draw_where(d, at, turn, gear, stance, shine, tag, &|_| true);
}

/// The same, but only those parts of them whose joints are where `shows` says.
#[allow(clippy::too_many_arguments)]
pub fn draw_where(
    d: &mut DrawList,
    at: Vec3,
    turn: Turn3,
    gear: &Gear,
    stance: &Stance,
    shine: (f32, f32),
    (kind, id): (&'static str, u32),
    shows: &dyn Fn(Vec3) -> bool,
) {
    let rig = Rig::new(at, turn, stance);
    let (hips, chest) = (rig.hips, rig.chest);
    let suit = gear.suit.min(4);
    let skin = gear.skin.min(3);
    let mut part = |name: &'static str, pos: Vec3, turn: Turn3, scale: f32| {
        // The deepest suit has two more lamps on its helmet.
        let shine = if LAMPS.contains(&name) || name == "diver_head_4" { shine.0 } else { shine.1 };
        if shows(pos) {
            pieces::draw(d, name, pos, turn, scale, shine, (kind, id));
        }
    };

    part(BODIES[suit], hips, chest, 1.0);
    part(TANKS[gear.tank.min(4)], hips, chest, 1.0);
    // The yoke grows with the suit's shoulders, about its own middle.
    let broad = BROAD[suit];
    let yoke = hips + chest.apply(vec3(0.0, 0.0, 5.0 * (1.0 - broad) + (broad - 1.0) * 0.8));
    part(BANDS[gear.paint % BANDS.len()], yoke, chest, broad);
    let lamp = vec3(0.4, -SHOULDER.y * broad, 5.3 + (broad - 1.0) * 1.2);
    part(LAMPS[gear.lamp.min(2)], hips + chest.apply(lamp), chest, 1.0);

    let head = if suit < 2 {
        FACES[suit][skin]
    } else {
        HELMETS[suit]
    };
    // The eyes stay on what is ahead as the shoulders turn.
    let looks = chest * Turn3::about_z(-rig.looks) * outward(-rig.j.roll * 0.8) * swing(-rig.j.nod);
    part(head, hips + chest.apply(NECK), looks, 1.0);

    draw_fitted(d, &rig, gear, stance, looks, shine, (kind, id), shows);
    draw_limbs(d, &rig, gear, stance, shine.1, (kind, id), shows);
    let mut part = |name: &'static str, pos: Vec3, turn: Turn3, scale: f32| {
        if shows(pos) {
            pieces::draw(d, name, pos, turn, scale, shine.1, (kind, id));
        }
    };
    for side in 0..2 {
        let Leg { hip, thigh, knee, shin, ankle, foot } = rig.leg(side);
        part(THIGHS[suit], hip, thigh, 1.0);
        part(
            if suit == 0 {
                SHINS_BARE[skin]
            } else {
                SHINS[suit]
            },
            knee,
            shin,
            1.0,
        );
        if stance.fins {
            part(FINS[gear.fins.min(2)], ankle, foot, 1.0);
        }
    }
}

/// What a suit bay has fitted: each part where its place on the suit is, which
/// stands further out on a bulkier one. `looks` is how the head is turned.
#[allow(clippy::too_many_arguments)]
fn draw_fitted(d: &mut DrawList, rig: &Rig, gear: &Gear, stance: &Stance, looks: Turn3, shine: (f32, f32), (kind, id): (&'static str, u32), shows: &dyn Fn(Vec3) -> bool) {
    let suit = gear.suit.min(4);
    let (hips, chest) = (rig.hips, rig.chest);
    let mut part = |name: &'static str, pos: Vec3, turn: Turn3, scale: f32, shine: f32| {
        if shows(pos) {
            pieces::draw(d, name, pos, turn, scale, shine, (kind, id));
        }
    };
    let [helmet, shoulder, back, belt] = gear.rig;
    let brow = hips + chest.apply(NECK);
    match helmet {
        1 => part("rig_headlamp", brow, looks, HEADS[suit], shine.0),
        2 => part("rig_echo", brow, looks, HEADS[suit], shine.1),
        _ => {}
    }
    let broad = BROAD[suit];
    let on = hips + chest.apply(vec3(-0.2, SHOULDER.y * broad, 5.3 + (broad - 1.0) * 1.2));
    match shoulder {
        1 => {
            part("rig_gun", on, chest, 1.0, shine.1);
            let ahead = chest.apply(vec3(1.0, 0.0, 0.0));
            let (heading, tilt) = heading_tilt(stance.gun.unwrap_or(ahead));
            part("rig_gun_head", on + chest.apply(vec3(0.0, 0.0, 1.5)), pointing(heading, tilt), 1.0, shine.1);
        }
        2 => part("rig_coil", on, chest, 1.0, shine.1),
        _ => {}
    }
    let low = hips + chest.apply(vec3((1.0 - broad) * 1.2, 0.0, -0.3));
    match back {
        1 => {
            part("rig_booster", low, chest, 1.0, shine.1);
            if stance.burns > 0.02 {
                part("rig_booster_fire", low, chest, stance.burns, 1.0);
            }
        }
        2 => part("rig_lung", low, chest, 1.0, shine.1),
        _ => {}
    }
    match belt {
        1 => part("rig_magnet", hips + chest.apply(vec3(0.0, 1.5 * broad, 0.2)), chest, 1.0, shine.1),
        2 => part("rig_muffler", hips + chest.apply(vec3(0.0, -1.5 * broad, 0.2)), chest, 1.0, shine.1),
        _ => {}
    }
}

/// How much wider than a plated suit's helmet each head is.
const HEADS: [f32; 5] = [0.92, 0.96, 1.0, 1.16, 1.26];

/// Draw the arms of a diver and what is in their hands, and no more of them, as
/// they see them themself.
pub fn draw_arms(d: &mut DrawList, at: Vec3, turn: Turn3, gear: &Gear, stance: &Stance, shine: f32, tag: (&'static str, u32)) {
    draw_limbs(d, &Rig::new(at, turn, stance), gear, stance, shine, tag, &|_| true);
}

fn draw_limbs(d: &mut DrawList, rig: &Rig, gear: &Gear, stance: &Stance, shine: f32, (kind, id): (&'static str, u32), shows: &dyn Fn(Vec3) -> bool) {
    let suit = gear.suit.min(4);
    for side in 0..2 {
        let Arm { shoulder, upper, elbow, fore } = rig.arm(side);
        let bare = if suit == 0 { FORES_BARE[gear.skin.min(3)] } else { FORES[suit] };
        for (name, pos, turn) in [(ARMS[suit], shoulder, upper), (bare, elbow, fore)] {
            if shows(pos) {
                pieces::draw(d, name, pos, turn, 1.0, shine, (kind, id));
            }
        }
    }
    let (left, _) = rig.arm(1).hand();
    if stance.tablet && shows(left) {
        // Its lit side to their face.
        let grip = left;
        let to = rig.hips + rig.chest.apply(NECK + vec3(0.8, 0.0, 1.2)) - grip;
        let (heading, tilt) = heading_tilt(to);
        pieces::solid(d, "tool_tablet", grip, shine).orient(pointing(heading, tilt)).tag(kind, id);
    }

    if let Some(tool) = stance.tool {
        let (mut grip, points) = rig.arm(0).hand();
        if tool == Tool::Scooter {
            grip = (grip + left) * 0.5;
        }
        if shows(grip) {
            pieces::solid(d, tool.solid(), grip, shine).orient(points).tag(kind, id);
        }
    }
}
