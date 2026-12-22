//! A diver's figure: the parts of `diver.mesh` put together in a pose.
//!
//! It holds no state. A game gives [`draw`] where the diver is, how they are
//! turned, what they wear and what they are doing, with a phase of its own
//! count of steps, and gets the figure moving. Each part hangs from the joint
//! it turns on, so a pose is a few angles: `docs/art.md` lists the parts.
//!
//! A [`Stance`] may be between poses, a share of each, and on top of them go a
//! strike, a [`Blow`] read from the keys of `[moves]` in `tuning.toml`, a
//! [`Knock`] that throws the body about, and a left hand that reaches out.
//! `motion.rs` is what moves them from step to step.

use std::f32::consts::{PI, TAU};

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::pieces;
use crate::ways::{heading_tilt, mix, smooth};

/// What a diver wears, each a number from 0, the plainest. A number past the
/// last is the last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Gear {
    /// Shorty, ribbed, plated, thermal, abyssal.
    pub suit: usize,
    /// One small bottle to a rebreather, 0 to 4.
    pub tank: usize,
    /// 0 to 2. Fins show only in the water.
    pub fins: usize,
    /// 0 to 2.
    pub lamp: usize,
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
    /// Walking, or running with a faster phase.
    Walk,
    /// On their feet at a wheel, both hands out.
    Helm,
    /// On a ladder that is ahead of them.
    Climb,
    /// Out cold in the water: on their back, with the limbs adrift.
    Limp,
}

impl Pose {
    pub const ALL: [Pose; 7] =
        [Pose::Swim, Pose::Tread, Pose::Stand, Pose::Walk, Pose::Helm, Pose::Climb, Pose::Limp];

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
    /// Whether it is in the water: its place is its hips, and its fins show.
    pub wet: bool,
    /// Where it is in its stroke, step or breath, in 256ths of a round, of the
    /// game's own count: a diver faster in the water counts faster.
    pub phase: u32,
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
}

impl Stance {
    pub const fn new(pose: Pose, phase: u32) -> Stance {
        Stance {
            shares: wholly(pose),
            wet: pose.wet(),
            phase,
            tool: None,
            hold: 0.0,
            aim: 0.0,
            blow: Blow { across: 0.0, pull: 0.0, kick: 0.0, twist: 0.0, lean: 0.0, back: 0.0 },
            knock: Knock { lean: 0.0, roll: 0.0, twist: 0.0, limbs: 0.0 },
            drift: Vec3::ZERO,
            reach: 0.0,
            reach_to: Vec3::ZERO,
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

/// The hips over the ground of a figure that stands, and the joints on the
/// trunk, from the hips.
pub const HIPS: f32 = 6.8;
const SHOULDER: Vec3 = vec3(0.0, 2.1, 4.5);
const NECK: Vec3 = vec3(0.0, 0.0, 5.1);
const HIP: Vec3 = vec3(0.0, 0.9, 0.0);
/// How long an upper arm, a forearm to its grip, a thigh and a shin are.
const ARM: f32 = 2.7;
const FORE: f32 = 2.9;
const THIGH: f32 = 3.2;
const SHIN: f32 = 3.0;

/// The angles of a figure's joints, in radians. A limb hangs down at 0; more
/// than 0 swings it ahead, and `out` lifts an arm to its side.
#[derive(Clone, Copy, Default)]
struct Joints {
    /// The trunk's lean, its head going ahead.
    lean: f32,
    /// The head, nodding down against the trunk.
    nod: f32,
    shoulder: [f32; 2],
    out: [f32; 2],
    elbow: [f32; 2],
    hip: [f32; 2],
    knee: [f32; 2],
    /// How far each toe points: 0 is a foot flat, a quarter turn a foot in
    /// line with its leg.
    toe: [f32; 2],
    /// The trunk's rise and fall.
    bob: f32,
}

/// The angles of one pose, `sin` and `cos` of where it is in its round.
fn posed(pose: Pose, (sin, cos): (f32, f32)) -> Joints {
    match pose {
        Pose::Swim => Joints {
            lean: 1.42 + sin * 0.03,
            nod: -1.0,
            shoulder: [0.35, 0.35],
            out: [0.25, 0.25],
            elbow: [0.35, 0.35],
            hip: [sin * 0.3 - 0.02, -sin * 0.3 - 0.02],
            knee: [0.28 - cos * 0.26, 0.28 + cos * 0.26],
            toe: [1.25 - cos * 0.3, 1.25 + cos * 0.3],
            bob: 0.0,
        },
        Pose::Tread => Joints {
            lean: 0.12,
            nod: 0.0,
            shoulder: [0.3 + sin * 0.2, 0.3 + sin * 0.2],
            out: [0.75 + cos * 0.22, 0.75 + cos * 0.22],
            elbow: [0.6, 0.6],
            hip: [0.25 + sin * 0.3, 0.25 - sin * 0.3],
            knee: [0.6 - cos * 0.25, 0.6 + cos * 0.25],
            toe: [0.8, 0.8],
            bob: sin * 0.3,
        },
        Pose::Stand => Joints {
            shoulder: [0.08 + sin * 0.02, 0.08 + sin * 0.02],
            out: [0.12, 0.12],
            elbow: [0.18, 0.18],
            ..Joints::default()
        },
        Pose::Walk => Joints {
            lean: 0.08,
            shoulder: [-sin * 0.5, sin * 0.5],
            out: [0.12, 0.12],
            elbow: [0.45, 0.45],
            hip: [sin * 0.55, -sin * 0.55],
            knee: [(cos * 0.5 + 0.15).max(0.05), (-cos * 0.5 + 0.15).max(0.05)],
            bob: -(sin * sin) * 0.35,
            ..Joints::default()
        },
        Pose::Helm => Joints {
            lean: 0.08,
            shoulder: [1.0 + sin * 0.02, 1.0 + sin * 0.02],
            out: [0.05, 0.05],
            elbow: [0.45, 0.45],
            ..Joints::default()
        },
        Pose::Climb => Joints {
            lean: 0.05,
            nod: -0.35,
            shoulder: [2.0 + sin * 0.45, 2.0 - sin * 0.45],
            out: [0.05, 0.05],
            elbow: [0.5 - sin * 0.35, 0.5 + sin * 0.35],
            hip: [0.6 - sin * 0.45, 0.6 + sin * 0.45],
            knee: [0.9 - sin * 0.6, 0.9 + sin * 0.6],
            bob: 0.0,
            ..Joints::default()
        },
        // Face up; what hangs from the trunk floats up from it.
        Pose::Limp => Joints {
            lean: -1.2 + sin * 0.04,
            nod: -0.3,
            shoulder: [0.55 + sin * 0.08, 0.45 - cos * 0.08],
            out: [1.05 + cos * 0.06, 0.95 + sin * 0.06],
            elbow: [0.5, 0.6],
            hip: [0.35 + cos * 0.05, 0.2 - sin * 0.05],
            knee: [0.7, 0.45],
            toe: [1.0, 1.0],
            bob: sin * 0.4,
        },
    }
}

impl Joints {
    fn add(&mut self, other: &Joints, share: f32) {
        self.lean += other.lean * share;
        self.nod += other.nod * share;
        self.bob += other.bob * share;
        for side in 0..2 {
            self.shoulder[side] += other.shoulder[side] * share;
            self.out[side] += other.out[side] * share;
            self.elbow[side] += other.elbow[side] * share;
            self.hip[side] += other.hip[side] * share;
            self.knee[side] += other.knee[side] * share;
            self.toe[side] += other.toe[side] * share;
        }
    }
}

fn joints(stance: &Stance) -> Joints {
    let round = trig::sin_cos((stance.phase % 256) as f32 / 256.0 * TAU);
    let mut j = Joints::default();
    for pose in Pose::ALL {
        let share = stance.share(pose);
        if share > 0.0 {
            j.add(&posed(pose, round), share);
        }
    }

    // One who treads leans the way they go, with their legs behind; going up
    // they are long and thin, and going down their arms float.
    let tread = stance.share(Pose::Tread);
    let (ahead, up) = (stance.drift.x * tread, stance.drift.z * tread);
    j.lean += ahead * 0.35;
    for side in 0..2 {
        j.hip[side] -= ahead * 0.25 + up.max(0.0) * 0.2;
        j.knee[side] *= 1.0 - up.clamp(0.0, 1.0) * 0.5;
        j.out[side] -= up * 0.45;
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

    let Blow { pull, kick, lean, .. } = stance.blow;
    j.shoulder[0] += kick - pull;
    j.elbow[0] = (j.elbow[0] + pull).max(0.0);
    j.lean += lean;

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
    j
}

/// About the figure's own y: more than 0 brings what hangs down ahead.
fn swing(angle: f32) -> Turn3 {
    Turn3::about(vec3(0.0, 1.0, 0.0), -angle)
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
    /// The way the figure faces, upright; the trunk from there, which the
    /// legs hang from; and the shoulders, turned on it.
    level: Turn3,
    body: Turn3,
    chest: Turn3,
    blow: Blow,
    reach: f32,
    reach_to: Vec3,
}

/// An arm in the scene: its two joints and their turns.
struct Arm {
    shoulder: Vec3,
    upper: Turn3,
    elbow: Vec3,
    fore: Turn3,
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
        let lift = if stance.wet { 0.0 } else { HIPS };
        // A swimmer's place is the middle of them, not their hips.
        let slide = -2.0 * stance.share(Pose::Swim) - stance.blow.back;
        let Knock { lean, roll, twist, .. } = stance.knock;
        // What throws a body turns it and carries it a little.
        let hips = at + turn.apply(vec3(slide + lean * 3.0, -roll * 3.0, lift + j.bob));
        let level = turn * Turn3::about(vec3(1.0, 0.0, 0.0), roll);
        let body = level * swing(-j.lean);
        Rig {
            j,
            hips,
            level,
            body,
            chest: body * Turn3::about_z(stance.blow.twist + twist),
            blow: stance.blow,
            reach: stance.reach,
            reach_to: stance.reach_to,
        }
    }

    fn arm(&self, side: usize) -> Arm {
        let j = &self.j;
        let sign = if side == 0 { 1.0 } else { -1.0 };
        let shoulder = self.hips + self.chest.apply(vec3(SHOULDER.x, SHOULDER.y * sign, SHOULDER.z));
        let mut upper = self.chest * outward(j.out[side] * sign) * swing(j.shoulder[side]);
        let mut elbow = j.elbow[side];
        if side == 0 && self.blow != Blow::default() {
            // The shoulders turn behind the arm that strikes, which keeps to
            // its mark, and goes to a side about the figure's own up, however
            // its trunk lies.
            let chest = self.chest * Turn3::about_z(-self.blow.twist);
            let across = self.level * Turn3::about_z(self.blow.across) * self.level.inverse();
            upper = across * chest * outward(j.out[side] * sign) * swing(j.shoulder[side]);
        }
        if side == 1 && self.reach > 0.0 {
            let (heading, tilt) = heading_tilt(self.reach_to);
            let to = self.level * Turn3::about_z(heading) * swing(PI / 2.0 - tilt);
            upper = turned(upper, to, self.reach);
            elbow += (0.15 - elbow) * self.reach;
        }
        let fore = upper * swing(elbow);
        let elbow = shoulder + upper.apply(vec3(0.0, 0.0, -ARM));
        Arm { shoulder, upper, elbow, fore }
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
    (kind, id): (&'static str, u32),
) {
    let rig = Rig::new(at, turn, stance);
    let Rig { j, hips, body, chest, .. } = &rig;
    let (hips, body, chest) = (*hips, *body, *chest);
    let suit = gear.suit.min(4);
    let skin = gear.skin.min(3);
    let mut part = |name: &'static str, pos: Vec3, turn: Turn3, scale: f32| {
        // The deepest suit has two more lamps on its helmet.
        let shine = if LAMPS.contains(&name) || name == "diver_head_4" { shine.0 } else { shine.1 };
        pieces::draw(d, name, pos, turn, scale, shine, (kind, id));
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
    let looks = chest * Turn3::about_z(-stance.blow.twist) * swing(-j.nod);
    part(head, hips + chest.apply(NECK), looks, 1.0);

    for side in 0..2 {
        let sign = if side == 0 { 1.0 } else { -1.0 };
        let mirrored = |place: Vec3| vec3(place.x, place.y * sign, place.z);

        let Arm { shoulder, upper, elbow, fore } = rig.arm(side);
        part(ARMS[suit], shoulder, upper, 1.0);
        part(
            if suit == 0 {
                FORES_BARE[skin]
            } else {
                FORES[suit]
            },
            elbow,
            fore,
            1.0,
        );

        let hip = hips + body.apply(mirrored(HIP));
        let thigh = body * swing(j.hip[side]);
        part(THIGHS[suit], hip, thigh, 1.0);
        let knee = hip + thigh.apply(vec3(0.0, 0.0, -THIGH));
        let shin = thigh * swing(-j.knee[side]);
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
        if stance.wet {
            let ankle = knee + shin.apply(vec3(0.0, 0.0, -SHIN));
            part(
                FINS[gear.fins.min(2)],
                ankle,
                shin * swing(-j.toe[side]),
                1.0,
            );
        }
    }

    if let Some(tool) = stance.tool {
        let (mut grip, points) = rig.arm(0).hand();
        if tool == Tool::Scooter {
            let (left, _) = rig.arm(1).hand();
            grip = (grip + left) * 0.5;
        }
        pieces::solid(d, tool.solid(), grip, shine.1).orient(points).tag(kind, id);
    }
}
