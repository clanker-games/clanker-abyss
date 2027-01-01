//! The MARLIN: the crew's armed fishing boat, bought from orbit beside the TENDER.
//!
//! She rides the surface as the TENDER does and is steered the same way, faster and
//! nimbler. Her deck, helm and guns are [`BLOCKS`], [`STATIONS`] and [`MOUNTS`]. One gun
//! is under her: a ball of glass that hangs from her keel and turns all round, [`BALL`],
//! which is drawn up into her hull while nobody is in it and where the water is shallow.
//! What
//! is shot from her, and how she calls up what is under her, is [`crate::hunt`]; the
//! numbers of both are `[marlin]` in the tuning. Her solids are the `marlin*` of
//! `assets/marlin.mesh`, from `scripts/art_marlin.py`, to the same measures: change
//! both together.

use std::f32::consts::{PI, TAU};

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::craft::fit::{Fitting, Stats};
use crate::craft::{Block, Craft, CraftKind, Crafts, Does, Part, Pose, Station, block};
use crate::crew::{Crew, Diver, At};
use crate::hunt::{HuntTuning, Load};
use crate::pieces;
use crate::rig;
use crate::seabed;
use crate::surface::{riding, swell};
use crate::ways::{facing, pointing, unit, wrapped};

/// How she handles, and all that is done from her deck. Her speed and her hull are
/// `[vessels.marlin]`'s.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarlinTuning {
    /// The share of the speed asked for that she gains a step.
    pub response: f32,
    /// Radians a second she turns at full speed, and at a stand.
    pub turn: f32,
    pub turn_still: f32,
    /// The steps a point of her hull takes to mend, by a hand at her pump.
    pub mend_every: u32,
    pub hunt: HuntTuning,
    #[serde(default = "ball_since")]
    pub ball: BallTuning,
}

/// The ball under her.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BallTuning {
    /// Units a second it is let down and drawn up.
    pub winds: f32,
    /// The share of her speed that whoever is in it drives her at, with nobody at the
    /// helm.
    pub creeps: f32,
    /// How far down it has to be to see and to shoot, of the whole way.
    pub opens: f32,
}

/// Today's, for a world made before she had one.
fn ball_since() -> BallTuning {
    BallTuning { winds: 24.0, creeps: 0.5, opens: 0.6 }
}

/// Today's numbers, for a shared world made before she was built.
pub(crate) fn tuning_since() -> MarlinTuning {
    crate::Tuning::default().marlin
}

pub(crate) fn stats_since() -> Stats {
    crate::Tuning::default().vessels.marlin
}

/// The height of her deck over the water, and of her foredeck.
pub const DECK: f32 = 7.0;
pub const FORE: f32 = 11.0;

pub const BLOCKS: &[Block] = &[
    // The hull, narrower toward the bow.
    block((-58.0, 34.0), (-15.2, 15.2), (-9.0, DECK)),
    block((34.0, 48.0), (-12.0, 12.0), (-9.0, FORE)),
    block((48.0, 58.0), (-7.0, 7.0), (-6.0, FORE)),
    block((58.0, 64.0), (-2.5, 2.5), (0.0, FORE)),
    // The bulwarks and the transom.
    block((-58.0, 34.0), (-17.0, -15.2), (DECK, 12.5)),
    block((-58.0, 34.0), (15.2, 17.0), (DECK, 12.5)),
    block((-58.0, -56.0), (-15.2, 15.2), (DECK, 12.0)),
    block((34.0, 42.0), (-15.4, -12.6), (FORE, 16.5)),
    block((34.0, 42.0), (12.6, 15.4), (FORE, 16.5)),
    block((42.0, 50.0), (-12.8, -9.8), (FORE, 18.0)),
    block((42.0, 50.0), (9.8, 12.8), (FORE, 18.0)),
    block((50.0, 58.0), (-9.4, -5.6), (FORE, 20.0)),
    block((50.0, 58.0), (5.6, 9.4), (FORE, 20.0)),
    block((56.0, 64.0), (-5.6, 5.6), (FORE, 21.0)),
    // The console, the seat with the pump in its back, and the roof.
    block((8.6, 18.2), (-5.9, 5.9), (DECK, 18.6)),
    block((-7.6, -2.2), (-5.0, 5.0), (DECK, 15.0)),
    block((-10.0, 20.0), (-11.5, 11.5), (28.0, 30.0)),
    // The harpoon's stand, the winch, the box of chum and the rack of charges.
    block((42.6, 45.4), (-1.4, 1.4), (FORE, 20.0)),
    block((-51.0, -42.6), (-4.6, 4.6), (DECK, 14.0)),
    block((-55.0, -43.0), (10.0, 15.2), (DECK, 15.0)),
    block((-57.0, -39.0), (-15.2, -9.6), (DECK, 11.5)),
];

/// The posts of her deck, by their place in [`MOUNTS`].
pub const HARPOON: u8 = 0;
pub const BALL: u8 = 1;
pub const WINCH: u8 = 2;
/// How many of them are guns, which are the first.
pub const GUNS: usize = 2;

/// A gun one stands to, or the winch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mount {
    /// Where it turns, in her frame, and the height of the deck there.
    pub pivot: Vec3,
    pub deck: f32,
    /// The way it faces at rest, and how far to each side of that it turns.
    pub faces: f32,
    pub arc: f32,
    /// How far behind its pivot one stands to it, and how far ahead its muzzle is.
    pub stands: f32,
    pub muzzle: f32,
    /// Its right grip, from its pivot, as it points: the left is across from it.
    pub grips: Vec3,
}

pub const MOUNTS: [Mount; 3] = [
    Mount { pivot: vec3(44.0, 0.0, 20.4), deck: FORE, faces: 0.0, arc: 1.5, stands: 10.4, muzzle: 13.0, grips: vec3(-7.4, 2.2, -0.4) },
    // The ball as it lies drawn up: its middle.
    Mount { pivot: vec3(-24.0, 0.0, -2.4), deck: -2.4 - SEAT, faces: 0.0, arc: TAU, stands: 0.0, muzzle: 13.4, grips: vec3(4.2, 2.6, -2.2) },
    Mount { pivot: vec3(-47.4, 0.0, 14.0), deck: DECK, faces: PI, arc: 1.1, stands: 9.6, muzzle: 0.0, grips: vec3(-4.6, 2.0, 1.0) },
];

/// How far up a gun on deck points at the most, and how far down.
pub const TILTS: (f32, f32) = (-0.25, 1.15);

/// The ball's glass, how far under its middle one stands in it, and how far it is let
/// down: its top is just under her keel then.
pub const BALL_ROUND: f32 = 8.6;
const SEAT: f32 = 7.6;
pub const BALL_DOWN: f32 = 17.6;
/// How far down the ball points at the most.
const BALL_TILT: f32 = 1.35;
/// How near the floor or a rock the ball may be, past its glass, and how many seconds
/// ahead of her way she looks for one.
const BALL_CLEAR: f32 = 2.0;
const BALL_AHEAD: f32 = 0.5;
/// How far under her keel the eye in the ball is at the least, in her frame.
const BALL_EYE: f32 = -12.0;
/// How far to each side of the ball's middle its barrels are, and how far under it.
pub const BARRELS: (f32, f32) = (5.4, 4.2);
/// The same of the torpedo tubes on its yoke.
pub const TUBES: (f32, f32) = (10.6, 1.0);

/// Where the middle of the ball is that is `drop` units down, in her frame.
pub fn ball_at(drop: f32) -> Vec3 {
    MOUNTS[usize::from(BALL)].pivot - vec3(0.0, 0.0, drop)
}

/// Where the eye of one in it is: never in her hull.
pub fn ball_eye(drop: f32) -> Vec3 {
    let at = ball_at(drop);
    at.ground().at_height(at.z.min(BALL_EYE))
}

/// How far up the ball may point toward a heading in her frame: past her keel, which is
/// farther to her ends than to her sides.
fn under_her(heading: f32) -> f32 {
    let (sin, cos) = trig::sin_cos(heading);
    let ends = if cos > 0.0 { 74.0 } else { 36.0 };
    let far = (17.0 / sin.abs().max(1e-3)).min(ends / cos.abs().max(1e-3));
    -trig::atan2(BALL_DOWN - 7.6, far)
}

/// How far up a gun may point that turns to a heading in her frame, and how far down.
pub fn tilts(mount: u8, heading: f32) -> (f32, f32) {
    if mount == BALL { (under_her(heading), BALL_TILT) } else { TILTS }
}

/// The member in the ball of a boat.
pub(crate) fn in_the_ball(crew: &Crew, craft: u32) -> Option<&Diver> {
    crew.divers.iter().find(|diver| diver.here() && diver.at == At::Mount { craft, mount: BALL })
}

/// How far down the ball may be where she is: the floor and the rocks keep it up, those
/// she comes to in a moment too.
pub(crate) fn ball_room(craft: &Craft) -> f32 {
    let frame = craft.frame();
    let free = |drop: f32| {
        [0.0, 0.5, 1.0].iter().all(|share| !seabed::solid(frame.to_world(ball_at(drop)) + craft.vel * (BALL_AHEAD * share), BALL_ROUND + BALL_CLEAR))
    };
    // From the top down, for a ledge may stand over deep water.
    let steps = 6;
    let held = (0..=steps).find(|step| !free(BALL_DOWN * *step as f32 / steps as f32));
    held.map_or(BALL_DOWN, |step| BALL_DOWN * (step as f32 - 1.0).max(0.0) / steps as f32)
}

impl Mount {
    /// The way it may face that is nearest to one asked for.
    pub fn held(&self, heading: f32) -> f32 {
        wrapped(self.faces + wrapped(heading - self.faces).clamp(-self.arc, self.arc))
    }

    /// Where one stands to it who turns it so. The winch stays where it is.
    pub fn feet(&self, heading: f32) -> Vec3 {
        let way = if self.muzzle > 0.0 { heading } else { self.faces };
        (self.pivot - facing(way, 0.0) * self.stands).ground().at_height(self.deck)
    }
}

/// Hold one who stands to a gun or the winch to the way it turns, and keep them behind
/// it.
pub(crate) fn stand_to(diver: &mut Diver, post: u8, drop: f32) {
    let Some(mount) = MOUNTS.get(usize::from(post)) else { return };
    diver.heading = mount.held(diver.heading);
    let (up, down) = tilts(post, diver.heading);
    diver.tilt = diver.tilt.clamp(up, down);
    diver.pos = mount.feet(diver.heading) - vec3(0.0, 0.0, if post == BALL { drop } else { 0.0 });
    diver.vel = Vec3::ZERO;
}

/// Where one stands who leaves a post of hers.
pub(crate) fn off_the_mount(mount: u8) -> Option<Vec3> {
    STATIONS.iter().find(|station| station.does == Does::Mount(mount)).map(|station| station.to)
}

/// Where the line of the call leaves her frame, over the stern.
pub const SHEAVE: Vec3 = vec3(-65.6, 0.0, 30.0);
/// Where the depth charges roll off.
pub const RACK: Vec3 = vec3(-60.0, -12.2, 9.6);
/// The pump in the back of the helm's seat, which mends her.
pub const PUMP: Vec3 = vec3(-8.2, 0.0, 10.6);

pub const STATIONS: &[Station] = &[
    Station { does: Does::Helm, at: vec3(3.6, 0.0, DECK), reach: 7.0, to: vec3(3.6, 0.0, DECK), sight: None },
    Station { does: Does::Mend, at: vec3(-12.0, 0.0, DECK), reach: 5.0, to: vec3(-12.0, 0.0, DECK), sight: None },
    Station { does: Does::Mount(HARPOON), at: vec3(36.0, 0.0, FORE), reach: 9.0, to: vec3(33.6, 0.0, FORE), sight: None },
    // The hatch over the ball.
    Station { does: Does::Mount(BALL), at: vec3(-24.0, 0.0, DECK), reach: 9.4, to: vec3(-24.0, 7.4, DECK), sight: None },
    Station { does: Does::Mount(WINCH), at: vec3(-37.8, 0.0, DECK), reach: 6.4, to: vec3(-37.8, 0.0, DECK), sight: None },
    Station { does: Does::Ladder, at: vec3(LADDER, -20.0, -4.0), reach: 46.0, to: vec3(LADDER, -10.0, DECK), sight: None },
    Station { does: Does::Ladder, at: vec3(LADDER, 20.0, -4.0), reach: 46.0, to: vec3(LADDER, 10.0, DECK), sight: None },
];

/// How far along her the ladders hang, one over each side.
pub const LADDER: f32 = -12.0;

/// The places of the hull that the floor and the rocks stop.
const KEEL: [Vec3; 9] = [
    vec3(60.0, 0.0, -2.0),
    vec3(42.0, -11.0, -7.0),
    vec3(42.0, 11.0, -7.0),
    vec3(8.0, -15.0, -9.0),
    vec3(8.0, 15.0, -9.0),
    vec3(-28.0, -15.0, -9.0),
    vec3(-28.0, 15.0, -9.0),
    vec3(-57.0, -14.0, -10.0),
    vec3(-57.0, 14.0, -10.0),
];

/// Her bottom, to what grows under her.
pub const BOTTOMS: &[(Vec3, Vec3, f32)] = &[(vec3(-46.0, 0.0, -10.0), vec3(42.0, 0.0, -10.0), 18.0)];

/// The balls she is to other hulls: how far along her, and how wide.
pub const BALLS: [(f32, f32); 6] = [(-44.0, 17.0), (-24.0, 17.0), (-4.0, 17.0), (16.0, 17.0), (34.0, 15.0), (50.0, 10.0)];

/// Her length, as the waves lift it.
const LONG: f32 = 122.0;

/// How far another hull that is in her shoves her in a step.
const SHOVED: f32 = 2.5;
/// How fast she goes down once her hull is gone.
const SINKS: f32 = 11.0;

const PAINT: [&str; 8] = [
    "marlin_paint_0",
    "marlin_paint_1",
    "marlin_paint_2",
    "marlin_paint_3",
    "marlin_paint_4",
    "marlin_paint_5",
    "marlin_paint_6",
    "marlin_paint_7",
];

/// Where she is on the waves. Her bow comes up with her speed.
pub fn pose(craft: &Craft, tick: u32) -> Pose {
    let way = craft.vel.dot(facing(craft.heading, 0.0)) / 160.0;
    // The swell lets go of one that sinks.
    let held = (1.0 + craft.pos.z / 24.0).clamp(0.0, 1.0);
    let (lift, waves) = riding(craft.pos.ground(), craft.heading, LONG, tick);
    let turn = Turn3::about_z(craft.heading)
        * Turn3::about(vec3(0.0, 1.0, 0.0), way * -0.055 + craft.tilt)
        * Turn3::about(vec3(1.0, 0.0, 0.0), craft.lean.x * 1.6);
    Pose {
        pos: craft.pos + vec3(0.0, 0.0, lift * held + way.max(0.0) * 0.8),
        turn: if held > 0.0 { waves * turn } else { turn },
    }
}

/// Whether she would be in one of the rig's decks.
fn decked(pos: Vec3, heading: f32) -> bool {
    rig::meets(pos, heading, (-62.0, 66.0), 17.5)
}

pub fn aground(pos: Vec3, heading: f32) -> bool {
    let turn = Turn3::about_z(heading);
    decked(pos, heading) || KEEL.iter().any(|at| seabed::solid(pos + turn.apply(*at), 1.0))
}

/// How far a ball of hers is in another hull, at the most, and the way out of it.
fn fouled(pos: Vec3, heading: f32, others: &[(Vec3, f32)]) -> Option<(f32, Vec3)> {
    let ahead = facing(heading, 0.0);
    let mut worst: Option<(f32, Vec3)> = None;
    for &(at, wide) in others {
        for (along, own) in BALLS {
            let off = (pos + ahead * along - at).ground();
            // What lies far under her keel, or hangs over her, she goes clear of.
            let up = (at.z - pos.z).abs();
            let deep = wide + own - off.length() - (up - 14.0).max(0.0);
            if deep > 0.0 && worst.is_none_or(|(most, _)| deep > most) {
                worst = Some((deep, unit(off.at_height(0.0))));
            }
        }
    }
    worst
}

/// One step of her after the TENDER and the large subs have moved, under a hand at her
/// helm or none. `others` are the balls of all other hulls; she gives way to them.
pub fn step(craft: &mut Craft, input: &Input, stats: &Stats, tuning: &MarlinTuning, others: &[(Vec3, f32)]) {
    let was = fouled(craft.pos, craft.heading, others);
    if let Some((deep, out)) = was {
        let to = craft.pos + out * deep.min(SHOVED);
        if !aground(to, craft.heading) {
            craft.pos = to;
        }
    }
    let deep = |pos: Vec3, heading: f32| fouled(pos, heading, others).map_or(0.0, |(deep, _)| deep);
    // What she is in already does not hold her, as long as she goes no deeper.
    let least = deep(craft.pos, craft.heading) + 0.01;
    let held = |pos: Vec3, heading: f32| aground(pos, heading) || deep(pos, heading) > least;
    crate::boat::go(craft, input, stats.speed, (tuning.response, tuning.turn, tuning.turn_still), &held, &decked);
}

/// Tow her by a speed, as what is on her harpoon's line does, where there is water.
pub(crate) fn tow(craft: &mut Craft, by: Vec3) {
    let to = craft.pos + by.ground().at_height(0.0) * DT;
    if !aground(to, craft.heading) {
        craft.pos = to;
    }
}

/// One step of one whose hull is gone: down by the stern, to the floor.
pub fn sink(craft: &mut Craft) {
    craft.vel = craft.vel * 0.97;
    craft.vel.z += (-SINKS - craft.vel.z) * 0.012;
    let next = craft.pos + craft.vel * DT;
    if !seabed::solid(next + vec3(0.0, 0.0, -8.0), 4.0) {
        craft.pos = next;
    }
    craft.tilt += (-0.55 - craft.tilt) * 0.006;
    craft.lean *= 0.98;
}

/// The balls of the hulls she keeps clear of.
pub(crate) fn others(crafts: &Crafts, own: u32) -> Vec<(Vec3, f32)> {
    let hulls = crafts.list.iter().filter(|craft| craft.id != own && craft.docked.is_none());
    let mut balls: Vec<(Vec3, f32)> = hulls
        .flat_map(|craft| {
            let frame = craft.frame();
            let row: Vec<(f32, f32)> = match craft.kind {
                CraftKind::Tender => [-84.0, -55.0, -26.0, 3.0, 32.0, 60.0].map(|x| (x, 24.0)).to_vec(),
                CraftKind::Marlin => BALLS.to_vec(),
                CraftKind::Grampus => crate::craft::grampus::BALLS.to_vec(),
                // The rig is ground to her: `aground`.
                CraftKind::Pike | CraftKind::Jetski | CraftKind::Walker | CraftKind::Rig => Vec::new(),
            };
            row.into_iter().map(move |(x, wide)| (frame.to_world(vec3(x, 0.0, 0.0)), wide))
        })
        .collect();
    // One she is far from is nothing to her.
    let near = crafts.get(own).map_or(Vec3::ZERO, |craft| craft.pos);
    balls.retain(|(at, _)| (*at - near).length() < 420.0);
    balls
}

/// Where the call is, and where its line leaves her frame: `out` units of it let out
/// hang straight down.
pub fn call_at(craft: &Craft, tick: u32) -> (Vec3, Vec3) {
    let top = craft.pose(tick).to_world(SHEAVE);
    let out = craft.rig.as_ref().map_or(0.0, |rig| rig.out);
    // Up in the frame it hangs a hand under the sheave.
    (top, top - vec3(0.0, 0.0, 2.0 + out + if out > 0.0 { SHEAVE.z } else { 0.0 }))
}

/// Her part of a scene. `eye` is in her own frame, `wheel` how her wheel is held.
pub fn draw(craft: &Craft, d: &mut DrawList, part: Part, tick: u32, eye: Vec3, shine: f32) {
    let pose = pose(craft, tick);
    let tag = ("marlin", craft.id);
    let whole = Turn3::NONE;
    let mut solid = |name: &'static str, at: Vec3, own: Turn3, shine: f32| {
        pieces::draw(d, name, pose.to_world(at), pose.turn * own, 1.0, shine, tag);
    };
    let half = Turn3::about_z(PI);
    if part != Part::Over {
        solid("marlin_keel", Vec3::ZERO, whole, shine);
        let spin = Turn3::about(vec3(1.0, 0.0, 0.0), craft.prop as f32 / 256.0 * TAU);
        for side in [-7.0, 7.0] {
            solid("marlin_screw", vec3(-55.6, side, -9.7), spin, shine);
        }
        for turn in [whole, half] {
            solid("marlin_ladder", vec3(LADDER, 0.0, 0.0), turn, shine);
        }
        if let Some(rig) = &craft.rig {
            let at = ball_at(rig.drop);
            let (heading, tilt) = rig.guns[usize::from(BALL)].aim;
            solid("marlin_yoke", at, Turn3::about_z(heading), shine);
            for name in ["marlin_ball", "marlin_shell", "marlin_barrels"] {
                solid(name, at, pointing(heading, tilt), shine);
            }
            if craft.fits.has(Fitting::Tubes) {
                solid("marlin_tubes", at, pointing(heading, tilt), shine);
            }
        }
    }
    let rig = craft.rig.as_ref();
    if part != Part::Under {
        for name in [
            "marlin_hull", "marlin_hull_2", PAINT[craft.look.paint as usize], "marlin_top", "marlin_top_2", "marlin_frame",
            "marlin_rails", "marlin_rails_2", "marlin_gear",
        ] {
            solid(name, Vec3::ZERO, whole, shine);
        }
        // From under her roof the screen would hide the way ahead.
        if !(eye.x.abs() < 14.0 && eye.y.abs() < 10.0 && eye.z < 28.0) {
            solid("marlin_glass", Vec3::ZERO, whole, shine);
        }
        for turn in [whole, half] {
            solid("marlin_ladder_top", vec3(LADDER, 0.0, 0.0), turn, shine);
        }
        let out = rig.map_or(0.0, |rig| rig.out);
        solid("marlin_drum", vec3(-47.4, 0.0, 11.0), Turn3::about(vec3(0.0, 1.0, 0.0), out / 2.2), shine);
        let mount = &MOUNTS[usize::from(HARPOON)];
        let (heading, tilt) = rig.map_or((mount.faces, 0.0), |rig| rig.guns[usize::from(HARPOON)].aim);
        let turn = pointing(heading, tilt);
        solid("marlin_harpoon", mount.pivot, turn, shine);
        if rig.is_none_or(|rig| rig.loaded()) {
            solid("marlin_spear", mount.pivot + turn.apply(vec3(-3.4, 0.0, 0.0)), turn, shine);
        }
        // The charges that are left, six in the rack at the most.
        for n in 0..craft.torpedoes.min(6) {
            solid("marlin_charge", vec3(-54.0 + n as f32 * 3.8, -12.2, 10.2), whole, shine);
        }
    }
    // The glass of the ball, from outside it.
    if let Some(rig) = craft.rig.as_ref().filter(|rig| part != Part::Over && rig.drop > 1.0 && (eye - ball_at(rig.drop)).length() > BALL_ROUND * 1.5) {
        d.solid("marlin_pane", pose.to_world(ball_at(rig.drop))).orient(pose.turn).glass(0.22).tag(tag.0, tag.1);
    }
}

/// The line of the call and what hangs from it, on the side of the water that is drawn.
pub(crate) fn draw_call(craft: &Craft, d: &mut DrawList, part: Part, tick: u32, shine: &dyn Fn(Vec3) -> f32) {
    let Some(rig) = &craft.rig else { return };
    if !craft.whole() {
        return;
    }
    let (top, at) = call_at(craft, tick);
    let sea = swell(at.ground(), tick);
    let (over, under) = (part != Part::Under, part != Part::Over);
    let mut line = |from: f32, to: f32| {
        if from - to > 0.05 {
            let middle = at.ground().at_height((from + to) * 0.5);
            d.block(middle, vec3(0.5, 0.5, from - to), LINE).no_shadow().tag("call", craft.id);
        }
    };
    if over {
        line(top.z, at.z.max(sea));
    }
    if under {
        line(top.z.min(sea), at.z.min(sea));
    }
    if (at.z - 6.0 > sea && over) || (at.z - 6.0 <= sea && under) {
        // It turns on its line, and shakes with the drum in it while it calls.
        let shakes = if rig.calls > 0 { trig::sin((tick % 20) as f32 / 20.0 * TAU) * 0.05 } else { 0.0 };
        let turn = Turn3::about(vec3(1.0, 0.0, 0.0), shakes) * Turn3::about_z((tick % 720) as f32 / 720.0 * TAU);
        let name = if rig.load == Load::Bait { "marlin_bait" } else { "marlin_pot" };
        pieces::draw(d, name, at, turn, 1.0, shine(at), ("call", craft.id));
    }
}

const LINE: Color = Color::hex(0x2b_33_40);

/// Her solids as a cradle holds her: on the water she draws herself.
pub(crate) fn hung(paint: usize) -> [&'static str; 11] {
    [
        "marlin_hull", "marlin_hull_2", "marlin_keel", PAINT[paint], "marlin_top", "marlin_top_2", "marlin_frame",
        "marlin_rails", "marlin_rails_2", "marlin_gear", "marlin_glass",
    ]
}
