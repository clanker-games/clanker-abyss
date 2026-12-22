//! A diver's figure: the parts of `diver.mesh` put together in a pose.
//!
//! It holds no state. A game gives [`draw`] where the diver is, how they are
//! turned, what they wear and what they are doing, with a phase of its own
//! count of steps, and gets the figure moving. Each part hangs from the joint
//! it turns on, so a pose is a few angles: `docs/art.md` lists the parts.

use std::f32::consts::{PI, TAU};

use engine::prelude::*;

use crate::pieces;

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

/// How a figure stands on one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stance {
    pub pose: Pose,
    /// Where it is in its stroke, step or breath, in 256ths of a round, of the
    /// game's own count: a diver faster in the water counts faster.
    pub phase: u32,
    /// What the right hand holds, out ahead.
    pub tool: Option<Tool>,
    /// How far the held tool and the head are tipped down from level, in
    /// radians, for a figure that stands or treads.
    pub aim: f32,
}

impl Stance {
    pub const fn new(pose: Pose, phase: u32) -> Stance {
        Stance {
            pose,
            phase,
            tool: None,
            aim: 0.0,
        }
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

fn joints(stance: &Stance) -> Joints {
    let angle = (stance.phase % 256) as f32 / 256.0 * TAU;
    let (sin, cos) = trig::sin_cos(angle);
    let mut j = match stance.pose {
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
    };
    if let Some(tool) = stance.tool {
        // The right arm holds the tool out; it is hand 0, on the +y side.
        let level = PI / 2.0 - 0.25 - stance.aim;
        if tool == Tool::Scooter {
            let level = if stance.pose == Pose::Swim {
                2.75
            } else {
                level
            };
            j.shoulder = [level; 2];
            j.out = [0.0; 2];
            j.elbow = [0.25; 2];
        } else if stance.pose == Pose::Swim {
            j.shoulder[0] = 2.55;
            j.out[0] = 0.05;
            j.elbow[0] = 0.3;
        } else {
            j.shoulder[0] = level;
            j.out[0] = 0.0;
            j.elbow[0] = 0.25;
        }
        if stance.pose != Pose::Swim {
            j.nod += stance.aim * 0.7;
        }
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

/// Where a figure's trunk is and how it is turned: the hips.
fn trunk(at: Vec3, turn: Turn3, stance: &Stance, j: &Joints) -> (Vec3, Turn3) {
    let lift = match stance.pose {
        Pose::Swim | Pose::Tread => 0.0,
        _ => HIPS,
    };
    // A swimmer's place is the middle of them, not their hips.
    let slide = if stance.pose == Pose::Swim { -2.0 } else { 0.0 };
    let hips = at + turn.apply(vec3(slide, 0.0, lift + j.bob));
    (hips, turn * swing(-j.lean))
}

/// The right hand's grip and the way what it holds points.
fn hand(hips: Vec3, trunk: Turn3, j: &Joints, side: usize) -> (Vec3, Turn3) {
    let sign = if side == 0 { 1.0 } else { -1.0 };
    let shoulder = hips + trunk.apply(vec3(SHOULDER.x, SHOULDER.y * sign, SHOULDER.z));
    let upper = trunk * outward(j.out[side] * sign) * swing(j.shoulder[side]);
    let elbow = shoulder + upper.apply(vec3(0.0, 0.0, -ARM));
    let fore = upper * swing(j.elbow[side]);
    (
        elbow + fore.apply(vec3(0.0, 0.0, -FORE)),
        fore * swing(-PI / 2.0),
    )
}

/// Where a held tool's beam, spark or dart leaves it, in the scene.
pub fn tool_tip(at: Vec3, turn: Turn3, stance: &Stance) -> Option<Vec3> {
    let tool = stance.tool?;
    let j = joints(stance);
    let (hips, body) = trunk(at, turn, stance, &j);
    let (grip, points) = hand(hips, body, &j, 0);
    Some(grip + points.apply(tool.tip()))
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
    let j = joints(stance);
    let (hips, body) = trunk(at, turn, stance, &j);
    let suit = gear.suit.min(4);
    let skin = gear.skin.min(3);
    let wet = matches!(stance.pose, Pose::Swim | Pose::Tread);
    let mut part = |name: &'static str, pos: Vec3, turn: Turn3, scale: f32| {
        // The deepest suit has two more lamps on its helmet.
        let shine = if LAMPS.contains(&name) || name == "diver_head_4" { shine.0 } else { shine.1 };
        pieces::draw(d, name, pos, turn, scale, shine, (kind, id));
    };

    part(BODIES[suit], hips, body, 1.0);
    part(TANKS[gear.tank.min(4)], hips, body, 1.0);
    // The yoke grows with the suit's shoulders, about its own middle.
    let broad = BROAD[suit];
    let yoke = hips + body.apply(vec3(0.0, 0.0, 5.0 * (1.0 - broad) + (broad - 1.0) * 0.8));
    part(BANDS[gear.paint % BANDS.len()], yoke, body, broad);
    let lamp = vec3(0.4, -SHOULDER.y * broad, 5.3 + (broad - 1.0) * 1.2);
    part(LAMPS[gear.lamp.min(2)], hips + body.apply(lamp), body, 1.0);

    let head = if suit < 2 {
        FACES[suit][skin]
    } else {
        HELMETS[suit]
    };
    part(head, hips + body.apply(NECK), body * swing(-j.nod), 1.0);

    for side in 0..2 {
        let sign = if side == 0 { 1.0 } else { -1.0 };
        let mirrored = |place: Vec3| vec3(place.x, place.y * sign, place.z);

        let shoulder = hips + body.apply(mirrored(SHOULDER));
        let upper = body * outward(j.out[side] * sign) * swing(j.shoulder[side]);
        part(ARMS[suit], shoulder, upper, 1.0);
        let elbow = shoulder + upper.apply(vec3(0.0, 0.0, -ARM));
        let fore = upper * swing(j.elbow[side]);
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
        if wet {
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
        let (mut grip, points) = hand(hips, body, &j, 0);
        if tool == Tool::Scooter {
            let (left, _) = hand(hips, body, &j, 1);
            grip = (grip + left) * 0.5;
        }
        pieces::solid(d, tool.solid(), grip, shine.1).orient(points).tag(kind, id);
    }
}
