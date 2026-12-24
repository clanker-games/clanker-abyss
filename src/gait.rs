//! How a diver's limbs go round: the kick of a swimmer, the slow paddling of
//! one who holds still, the step of one who walks or runs, a leap, a climb from
//! rung to rung, and breath. Each is a few angles worked out from a [`Going`]; `figure.rs` draws them, and
//! `motion.rs` counts the rounds.
//!
//! A step is worked from the ground up. While a foot is down, the shin rolls
//! over it from the heel to the toe, and that and where the foot stands give
//! the knee and the hips over it, so a foot does not slide: it goes back under
//! the hips just as fast as they go ahead. The other foot is swung, and its
//! knee follows from where the hips and the ankle are.

use std::f32::consts::TAU;

use engine::prelude::*;

use crate::figure::{ARM, FORE, HIP, Pose, SHIN, SHOULDER, SOLE, STOOD, THIGH};
use crate::haul::{self, Haul, Way};
use crate::ways::{mix, smooth};

/// Where a figure is in its rounds, and how hard it goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Going {
    /// The rounds of its stroke or its steps, of which the part past the whole
    /// counts: a round is a kick, or a step, of each leg.
    pub phase: f32,
    /// The rounds of its breath.
    pub breath: f32,
    /// How hard it kicks: 1 at the speed it swims, and more as it sets off.
    pub kick: f32,
    /// How fast it walks the way its legs are turned, in units a second; less
    /// than 0 is backwards.
    pub pace: f32,
    /// How far its legs are turned to the right of where it faces, in radians.
    pub way: f32,
    /// How fast one off the ground rises, beside the start of a jump: 1 as it
    /// starts, and -1 as it ends.
    pub rise: f32,
    /// How far the knees give under one who has landed, in units.
    pub sink: f32,
    pub climb: Climb,
    /// Which leg of one off the ground is ahead: 1 is the right, -1 the left.
    /// It stays as they left the ground, and until they have landed.
    pub lead: f32,
    /// How far one is on their way aboard a boat.
    pub haul: Haul,
    /// How the ground rises under one ashore, ahead and to the right of the way
    /// their legs are turned, and how deep they wade, 1 being up to the neck.
    pub ground: Vec2,
    pub wades: f32,
}

/// Where one on a ladder is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Climb {
    /// How high the feet's place is over the floor at its foot.
    pub at: f32,
    /// How high over that floor each hand and each foot is, the right one
    /// first, and how far off the rungs.
    pub limbs: [[f32; 2]; 4],
}

impl Going {
    /// At a part of its rounds, in 256ths, swimming or running at full speed.
    pub fn at(phase: u32) -> Going {
        let phase = (phase % 256) as f32 / 256.0;
        Going {
            phase,
            breath: phase,
            kick: 1.0,
            pace: RUN,
            way: 0.0,
            rise: 1.0 - phase * 2.0,
            sink: 0.0,
            climb: Climb::on(12.0 + phase * CLIMBS, 60.0, false),
            lead: 1.0,
            haul: Haul { way: Way::Rail { out: 11.1, high: 5.5 }, part: phase },
            ground: Vec2::ZERO,
            wades: 0.0,
        }
    }
}

/// The speeds of a walk and of a run, between which a step is some of each.
const WALK: f32 = 8.0;
const RUN: f32 = 42.0;

/// The ends of the sole from the ankle, ahead.
pub(crate) const HEEL: f32 = -0.8;
pub(crate) const TOE: f32 = 1.7;

/// The angles of a figure's joints, in radians. A limb hangs down at 0; more
/// than 0 swings it ahead, and `out` and `splay` lift an arm and a leg to
/// their side.
#[derive(Clone, Copy, Default)]
pub(crate) struct Joints {
    /// The trunk's lean, its head going ahead.
    pub lean: f32,
    /// The shoulders, turned to the right on the hips.
    pub twist: f32,
    /// The head, nodding down against the trunk.
    pub nod: f32,
    pub shoulder: [f32; 2],
    pub out: [f32; 2],
    pub elbow: [f32; 2],
    pub hip: [f32; 2],
    pub splay: [f32; 2],
    pub knee: [f32; 2],
    /// How far each toe points: 0 is a foot flat, a quarter turn a foot in
    /// line with its leg.
    pub toe: [f32; 2],
    /// The hips' rise over where they are at rest, and how far to the right
    /// they are over the feet.
    pub bob: f32,
    pub sway: f32,
    /// The trunk, tipped to the left on the hips.
    pub roll: f32,
    /// How far each foot is turned by itself and not with its shin, 0 to 1, as
    /// one in a fin is that lies on the ground: its toe up and its outer edge
    /// up, in radians, and both turned out.
    pub flat: [f32; 2],
    pub pitch: [f32; 2],
    pub edge: [f32; 2],
    pub turnout: f32,
}

impl Joints {
    pub fn add(&mut self, other: &Joints, share: f32) {
        self.lean += other.lean * share;
        self.twist += other.twist * share;
        self.nod += other.nod * share;
        self.bob += other.bob * share;
        self.sway += other.sway * share;
        self.roll += other.roll * share;
        self.turnout += other.turnout * share;
        for side in 0..2 {
            self.flat[side] += other.flat[side] * share;
            self.pitch[side] += other.pitch[side] * share;
            self.edge[side] += other.edge[side] * share;
            self.shoulder[side] += other.shoulder[side] * share;
            self.out[side] += other.out[side] * share;
            self.elbow[side] += other.elbow[side] * share;
            self.hip[side] += other.hip[side] * share;
            self.splay[side] += other.splay[side] * share;
            self.knee[side] += other.knee[side] * share;
            self.toe[side] += other.toe[side] * share;
        }
    }

    /// The knees bent until the hips are `by` lower over the feet.
    pub fn sink(&mut self, by: f32) {
        for side in 0..2 {
            let (sin, cos) = trig::sin_cos(self.hip[side]);
            let (sin_shin, cos_shin) = trig::sin_cos(self.hip[side] - self.knee[side]);
            let ahead = THIGH * sin + SHIN * sin_shin;
            let up = by - THIGH * cos - SHIN * cos_shin;
            (self.hip[side], self.knee[side]) = bent(ahead, up);
        }
        self.bob -= by;
        self.lean += by * 0.12;
        for side in 0..2 {
            self.out[side] += by * 0.12;
            self.elbow[side] += by * 0.1;
        }
    }

    /// How high the hips are over the lower foot, for legs that hang straight
    /// down from them.
    pub fn stands(&self) -> f32 {
        let leg = |side: usize| {
            let shin = self.hip[side] - self.knee[side];
            THIGH * trig::cos(self.hip[side]) + SHIN * trig::cos(shin) + drop(shin)
        };
        leg(0).max(leg(1))
    }
}

/// The angles of one pose.
pub(crate) fn posed(pose: Pose, going: &Going) -> Joints {
    let (sin, cos) = trig::sin_cos(going.phase * TAU);
    let (breath, sighs) = trig::sin_cos(going.breath * TAU);
    match pose {
        Pose::Swim => swim(going),
        Pose::Tread => tread(going),
        Pose::Walk => walk(going),
        Pose::Stand => Joints {
            lean: 0.02 - breath * 0.028,
            nod: breath * 0.035,
            shoulder: [0.06 + breath * 0.05, 0.1 + breath * 0.05],
            out: [0.14 + breath * 0.05, 0.14 + breath * 0.05],
            elbow: [0.24, 0.2],
            hip: [0.05, -0.05],
            ..Joints::default()
        },
        Pose::Helm => Joints {
            lean: 0.08 - breath * 0.018,
            nod: breath * 0.02,
            shoulder: [1.0 + breath * 0.02, 1.0 + breath * 0.02],
            out: [0.05, 0.05],
            elbow: [0.45, 0.45],
            ..Joints::default()
        },
        Pose::Ride => Joints {
            lean: 0.3 - breath * 0.015,
            nod: -0.22 + breath * 0.02,
            shoulder: [1.0, 1.0],
            out: [0.3, 0.3],
            elbow: [0.6, 0.6],
            hip: [1.18, 1.18],
            splay: [0.52, 0.52],
            knee: [1.42, 1.42],
            // Down on the saddle, their feet on the boards.
            bob: -4.0,
            ..Joints::default()
        },
        Pose::Climb => climb(&going.climb),
        Pose::Leap => leap(going),
        Pose::Haul => haul::posed(&going.haul),
        Pose::Waddle => waddle(going),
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
            bob: sighs * 0.4,
            ..Joints::default()
        },
    }
}

/// One leg of a kick, `round` in radians: a wave that runs down from the hip,
/// the knee after it and the fin last, each bent by the water it is swept
/// through. The hip's swing, the knee's bend and the toe's.
fn kicks(round: f32) -> (f32, f32, f32) {
    let hip = trig::sin(round);
    let knee = 0.5 + 0.5 * trig::cos(round + 0.9);
    let toe = trig::cos(round - 0.35);
    (hip, knee, toe)
}

/// Lying along the way they go, a flutter of long fins.
fn swim(going: &Going) -> Joints {
    let round = going.phase * TAU;
    let hard = 0.5 + 0.5 * going.kick;
    let (sin, cos) = trig::sin_cos(round);
    let mut j = Joints {
        lean: 1.42 + trig::sin(round * 2.0 - 0.6) * 0.015 * hard,
        // The hips roll with the leg that kicks, and the shoulders against it.
        twist: sin * 0.13 * hard,
        nod: -1.0,
        // The free arm lies back along the body.
        shoulder: [-0.02 + cos * 0.05, -0.02 - cos * 0.05],
        out: [0.24, 0.24 + sin * 0.03],
        elbow: [0.22, 0.22 + cos * 0.05],
        bob: trig::cos(round * 2.0) * 0.1 * hard,
        ..Joints::default()
    };
    for side in 0..2 {
        let (hip, knee, toe) = kicks(round + side as f32 * TAU / 2.0);
        j.hip[side] = -0.06 + hip * 0.29 * hard;
        j.knee[side] = 0.07 + knee * 0.42 * hard;
        j.toe[side] = 1.36 + toe * 0.34 * hard;
        j.splay[side] = 0.05;
    }
    j
}

/// Upright and holding still: a wide slow scissor of the legs, and hands that
/// press the water down and out.
fn tread(going: &Going) -> Joints {
    let round = going.phase * TAU;
    let hard = 0.7 + 0.5 * going.kick;
    let (sin, cos) = trig::sin_cos(round);
    let (breath, sighs) = trig::sin_cos(going.breath * TAU);
    let mut j = Joints {
        lean: 0.12 - breath * 0.02,
        twist: sin * 0.06 * hard,
        // The hands go round in a flat eight, one behind the other.
        shoulder: [0.42 + cos * 0.2, 0.42 - cos * 0.2],
        out: [0.72 + sin * 0.24, 0.72 - sin * 0.24],
        elbow: [0.72 - cos * 0.16, 0.72 + cos * 0.16],
        bob: sighs * 0.3,
        ..Joints::default()
    };
    for side in 0..2 {
        let (hip, knee, toe) = kicks(round + side as f32 * TAU / 2.0);
        j.hip[side] = 0.22 + hip * 0.4 * hard;
        j.knee[side] = 0.25 + knee * 0.62 * hard;
        j.toe[side] = 0.95 + toe * 0.3 * hard;
        j.splay[side] = 0.14;
    }
    j
}

/// How a step goes, some of a walk and some of a run.
struct Step {
    /// The way made in a round, and the share of the round a foot is down.
    long: f32,
    down: f32,
    /// The way made while it is down, and the share of that it lands ahead of
    /// the hips.
    under: f32,
    ahead: f32,
    /// The shin's lean over a foot that is down, its top going back, as it
    /// lands, halfway and as it leaves the ground.
    shin: [f32; 3],
    /// How high the hips rise between steps, and a foot as it is swung.
    hop: f32,
    lift: f32,
}

impl Step {
    /// The step of one going at `pace`, one way or the other.
    fn of(pace: f32) -> Step {
        let run = running(pace);
        let under = mix(4.8, 7.0, run);
        let long = mix(11.0, 27.0, run);
        Step {
            long,
            down: under / long,
            under,
            ahead: mix(0.42, 0.3, run),
            shin: [0.15, mix(-0.3, -0.75, run), mix(-0.7, -0.95, run)],
            hop: 0.3 * run,
            // One who goes backwards keeps their feet low.
            lift: if pace < 0.0 { mix(0.7, 1.1, run) } else { mix(0.8, 2.1, run) },
        }
    }

    /// A foot that has been down for `part` of the time it is: its ankle, how
    /// far ahead of the hips and how high, the shin, and the hips' height.
    fn stance(&self, part: f32) -> (f32, f32, f32, f32) {
        let [lands, halfway, leaves] = self.shin;
        let shin = lands * (1.0 - part) * (1.0 - 2.0 * part)
            + halfway * 4.0 * part * (1.0 - part)
            + leaves * part * (2.0 * part - 1.0);
        // It turns about its heel, and then its toe: neither slides.
        let end = if shin > 0.0 { HEEL } else { TOE };
        let (sin, cos) = trig::sin_cos(shin);
        let ankle = self.under * (self.ahead - part) + end - (end * cos - SOLE * sin);
        let high = drop(shin);
        let knee = ankle - SHIN * sin;
        (ankle, high, shin, high + SHIN * cos + (THIGH * THIGH - knee * knee).max(0.0).sqrt())
    }

    /// The hips over the ground, which go up and down twice a round.
    fn hips(&self, phase: f32) -> f32 {
        let half = phase.rem_euclid(0.5);
        if half < self.down {
            return self.stance(half / self.down).3;
        }
        let part = (half - self.down) / (0.5 - self.down);
        mix(self.stance(1.0).3, self.stance(0.0).3, smooth(part)) + self.hop * 4.0 * part * (1.0 - part)
    }

    /// One leg: its hip's swing and its knee's bend.
    fn leg(&self, phase: f32, hips: f32) -> (f32, f32) {
        let phase = phase.rem_euclid(1.0);
        if phase < self.down {
            let (ankle, _, shin, _) = self.stance(phase / self.down);
            let knee = ankle - SHIN * trig::sin(shin);
            let hip = trig::atan2(knee, (THIGH * THIGH - knee * knee).max(0.0).sqrt());
            return (hip, hip - shin);
        }
        // From where it left the ground to where it lands, trailing on a
        // little at first and drawn back a little at the last.
        let part = (phase - self.down) / (1.0 - self.down);
        let ((from, low, ..), (to, high, ..)) = (self.stance(1.0), self.stance(0.0));
        let trails = -0.25 * self.long * (1.0 - self.down);
        let ahead = mix(from, to, smooth(part))
            + trails * part * (1.0 - part) * (1.0 - 2.0 * part);
        let up = trig::sin(TAU / 2.0 * part * (1.6 - 0.6 * part)) * self.lift;
        bent(ahead, mix(low, high, part) + up - hips)
    }
}

/// How much of a run one going at `pace` is in, 0 to 1.
fn running(pace: f32) -> f32 {
    ((pace.abs() - WALK) / (RUN - WALK)).clamp(0.0, 1.0)
}

/// The units one going at `pace` makes in a round of their steps.
pub fn stride(pace: f32) -> f32 {
    Step::of(pace).long
}

/// How far the lower end of a sole is under its ankle, for a shin swung ahead.
fn drop(shin: f32) -> f32 {
    let (sin, cos) = trig::sin_cos(shin);
    -(SOLE * cos + if shin > 0.0 { HEEL } else { TOE } * sin)
}

/// The hip's swing and the knee's bend that put an ankle there, from the hip.
fn bent(ahead: f32, up: f32) -> (f32, f32) {
    let far = (ahead * ahead + up * up).sqrt().clamp(1.0, (THIGH + SHIN) * 0.998);
    let cos = ((far * far - THIGH * THIGH - SHIN * SHIN) / (2.0 * THIGH * SHIN)).clamp(-1.0, 1.0);
    let sin = (1.0 - cos * cos).sqrt();
    let hip = trig::atan2(ahead, -up) + trig::atan2(SHIN * sin, THIGH + SHIN * cos);
    (hip, trig::atan2(sin, cos))
}

fn walk(going: &Going) -> Joints {
    let step = Step::of(going.pace);
    let run = running(going.pace);
    let hips = step.hips(going.phase);
    // The right leg lands at 0, with the right arm back.
    let cos = trig::cos(going.phase * TAU);
    let lean = if going.pace < 0.0 { -0.04 } else { mix(0.04, 0.2, run) };
    let arms = mix(0.35, 0.75, run) * cos;
    let elbow = mix(0.35, 1.35, run);
    let legs = [step.leg(going.phase, hips), step.leg(going.phase + 0.5, hips)];
    Joints {
        lean,
        twist: cos * mix(0.06, 0.18, run),
        nod: -lean * 0.7,
        shoulder: [0.02 - arms, 0.02 + arms],
        out: [mix(0.12, 0.2, run); 2],
        elbow: [elbow - arms * 0.3, elbow + arms * 0.3],
        hip: [legs[0].0, legs[1].0],
        knee: [legs[0].1, legs[1].1],
        bob: hips - STOOD,
        ..Joints::default()
    }
}

/// The speeds of the shortest steps in fins and of the longest.
const PADS: f32 = 6.0;
const WADDLES: f32 = 28.0;
/// How long a leg is with the knee hardly bent, how far from the middle a fin
/// is put down, and how far out its toe is turned.
const LEG: f32 = 6.0;
const APART: f32 = 1.6;
const OUT: f32 = 0.36;
/// How far a fin reaches from its ankle, and how thick it is under it.
const WEB: f32 = 7.4;

fn waddling(pace: f32) -> f32 {
    ((pace.abs() - PADS) / (WADDLES - PADS)).clamp(0.0, 1.0)
}

/// The units one who waddles at `pace` makes in a round of their steps.
pub fn waddled(pace: f32) -> f32 {
    mix(8.5, 15.0, waddling(pace))
}

/// Where in a round the right fin of one who goes at `pace` comes down.
pub fn lands(pace: f32) -> f32 {
    if pace < 0.0 { mix(4.4, 6.4, waddling(pace)) / waddled(pace) } else { 0.0 }
}

/// On land in fins, or on their feet in shallow water. A fin is too long to roll
/// over, so it is put down flat, turned out, and picked up knee first with its
/// tip trailing; the whole diver tips from the one to the other. A foot that is
/// down stays where it is, as in a walk: its leg is worked from it and the hips.
fn waddle(going: &Going) -> Joints {
    let full = waddling(going.pace);
    // One who has stopped stands with both down.
    let goes = smooth(going.pace.abs() / 4.0);
    let (long, under) = (waddled(going.pace), mix(4.4, 6.4, full));
    let down = under / long;
    let hop = mix(0.0, 0.3, full);
    let lift = mix(1.2, 2.7, full) * if going.pace < 0.0 { 0.7 } else { 1.0 };
    // 1 as they stand on the right foot, and -1 on the left.
    let tips = trig::cos((going.phase - down / 2.0) * TAU) * goes;
    let (sway, breath) = (tips * 0.8, trig::sin(going.breath * TAU));
    // Over a foot that is down for a part of its time, the hips rise and sink.
    let over = |part: f32| {
        let ahead = under * (0.5 - part) * goes;
        (LEG * LEG - ahead * ahead - 0.6).sqrt() - SOLE
    };
    let half = going.phase.rem_euclid(0.5);
    let hips = if half < down {
        over(half / down)
    } else {
        let part = (half - down) / (0.5 - down);
        over(0.0) + hop * goes * 4.0 * part * (1.0 - part)
    };
    // Lower on a slope, or the leg downhill would not reach.
    let hips = hips - going.sink - (going.ground.x.abs() * 1.6 + going.ground.y.abs() * 0.8).min(1.6) - breath.max(0.0) * 0.05;

    let base = mix(0.3, mix(0.55, 0.75, full), goes) + going.wades * 0.55;
    let swing = trig::cos(going.phase * TAU) * goes * 0.22;
    let mut j = Joints {
        lean: mix(0.03 - breath * 0.028, if going.pace < 0.0 { -0.05 } else { 0.13 }, goes),
        nod: breath * 0.03 * (1.0 - goes) - 0.06 * goes,
        twist: trig::cos(going.phase * TAU) * goes * 0.16,
        // Each arm goes up as they tip to the other side.
        shoulder: [0.12 - swing, 0.12 + swing],
        out: [base - tips * 0.24 + breath * 0.04, base + tips * 0.24 + breath * 0.04],
        elbow: [0.45 + swing * 0.4, 0.45 - swing * 0.4],
        bob: hips - STOOD,
        sway,
        roll: -tips * mix(0.13, 0.21, full),
        flat: [1.0; 2],
        turnout: OUT,
        ..Joints::default()
    };
    let (sin_out, cos_out) = trig::sin_cos(OUT);
    for side in 0..2 {
        let sign = if side == 0 { 1.0 } else { -1.0 };
        let phase = (going.phase + side as f32 * 0.5).rem_euclid(1.0);
        let (ahead, up, wide, pitch) = if phase < down {
            let part = phase / down;
            // The tip slaps down just after the heel.
            (under * (0.5 - part), 0.0, 0.0, 0.32 * (1.0 - part / 0.16).max(0.0))
        } else {
            let part = (phase - down) / (1.0 - down);
            let trails = -0.25 * long * (1.0 - down);
            let ahead = mix(-under / 2.0, under / 2.0, smooth(part))
                + trails * part * (1.0 - part) * (1.0 - 2.0 * part);
            let round = trig::sin(part * TAU / 2.0);
            let up = round * lift;
            // The tip trails on the ground until the fin is well up.
            let droops = trig::atan2(up, WEB) * (1.0 - smooth(part / 0.6));
            (ahead, up, round * 0.8, 0.32 * smooth((part - 0.45) / 0.45) - droops)
        };
        let (ahead, up, wide) = (ahead * goes, up * goes, APART + wide * goes);
        let rises = going.ground.x * ahead + going.ground.y * wide * sign;
        // The ankle beside the hip and under it, and the leg swung out to it.
        let (beside, under) = (wide - HIP.y - sway * sign, up + rises - SOLE - hips);
        j.splay[side] = trig::atan2(beside, -under);
        (j.hip[side], j.knee[side]) = bent(ahead, -(beside * beside + under * under).sqrt());
        j.pitch[side] = pitch * goes + trig::atan2(going.ground.x * cos_out + going.ground.y * sin_out * sign, 1.0);
        j.edge[side] = trig::atan2(going.ground.y * cos_out - going.ground.x * sin_out * sign, 1.0);
    }
    j
}

/// Off the ground: one leg flung ahead by a runner, both drawn up by one who
/// jumps from a stand, and both reaching for the ground on the way down.
fn leap(going: &Going) -> Joints {
    let lead = going.lead;
    let falls = 1.0 - smooth((going.rise + 1.0) / 2.0);
    let mut j = Joints {
        lean: mix(0.06 + 0.12 * running(going.pace), 0.1, falls),
        nod: mix(0.0, 0.12, falls),
        twist: -lead * 0.12,
        ..Joints::default()
    };
    for side in 0..2 {
        let ahead = if side == 0 { lead } else { -lead };
        // With no leg ahead both are drawn up, and high: a foot points down as
        // its knee bends.
        let both = 1.0 - ahead.abs();
        j.hip[side] = mix(0.35 + ahead * 0.65 + both * 0.45, 0.32 + ahead * 0.25, falls);
        j.knee[side] = mix(1.1 + ahead * 0.1 + both * 0.4, 0.45 + ahead * 0.1, falls);
        j.shoulder[side] = mix(0.9 - ahead * 0.5, 0.5, falls);
        j.out[side] = mix(0.4, 0.95, falls);
        j.elbow[side] = mix(0.9, 0.5, falls);
    }
    j
}

/// Which leg of one who leaves the ground at a phase of their steps is ahead,
/// the one that was on its way there: 1 is the right, -1 the left, and between
/// them, and for one who stands, neither is much.
pub(crate) fn leading(phase: f32, pace: f32) -> f32 {
    (trig::cos((phase - 0.93) * TAU) * 2.0).clamp(-1.0, 1.0) * running(pace)
}

/// The way up a ladder in a round, in which each hand and each foot goes from
/// one rung to the fourth over it, and the share of the round it holds one.
const CLIMBS: f32 = 12.0;
const HOLDS: f32 = 0.36;
/// How far apart the rungs are, the first over a floor, and the last over the
/// floor at the ladder's head: as `craft::interior` draws them.
pub const RUNG: f32 = 3.0;
pub const FIRST: f32 = 2.2;
const LAST: f32 = 8.2;
/// How far ahead of the ladder's place its rungs are, and how far back of it a
/// climber hangs.
pub const RUNGS_AHEAD: f32 = 3.3;
pub(crate) const HANGS: f32 = 0.4;
/// How high over a climber's place a hand takes a rung, and a foot; it lets go
/// of it when it has come as far down as a climber goes up in the meantime.
/// One who hangs still holds on about the second height, and a rung lower.
const HAND: (f32, f32) = (13.9, 13.6);
const FOOT: (f32, f32) = (4.7, 5.3);
/// The most a hand or a foot goes in a step: a little more than one does who
/// climbs as fast as they can.
const GRASPS: f32 = 1.4;

/// The rung nearest a height over the floor at the ladder's foot. Between the
/// ceiling of the one room and the floor of the next, where none is seen, they
/// go on as they were.
fn rung(at: f32, high: f32) -> f32 {
    let nearest = |from: f32, to: f32| {
        let up = ((at - from) / RUNG).round().max(0.0);
        from + up.min(((to - from) / RUNG).floor()) * RUNG
    };
    let (under, over) = (nearest(FIRST, high - 1.0), nearest(high + FIRST, high + LAST + 0.01));
    if (at - under).abs() <= (at - over).abs() { under } else { over }
}

/// Where a hand or a foot of one who goes up or down is, that takes hold
/// `takes` over the climber's place, `late` behind the first of them: how high
/// over the ladder's foot, and how far off its rungs.
fn climbs(at: f32, high: f32, takes: f32, late: f32) -> [f32; 2] {
    let rounds = (at + late) / CLIMBS;
    let round = rounds.floor();
    let part = rounds - round;
    let taken = |round: f32| rung(round * CLIMBS - late + takes, high);
    if part < HOLDS {
        return [taken(round), 0.0];
    }
    let part = (part - HOLDS) / (1.0 - HOLDS);
    [mix(taken(round), taken(round + 1.0), smooth(part)), trig::sin(part * TAU / 2.0) * 1.1]
}

/// Where it is when they hang still: all four hold on, and of two hands or two
/// feet the second is a rung under the first, or on the floor.
fn hangs(at: f32, high: f32, holds: f32, second: bool) -> [f32; 2] {
    let first = rung(at + holds, high);
    let next = rung(at + holds - RUNG, high);
    let next = match () {
        () if next < first => next,
        () if first > FIRST + 0.1 => rung(first - RUNG, high),
        () => 0.0,
    };
    [if second { next } else { first }, 0.0]
}

impl Climb {
    /// One so high up a ladder, who goes on or hangs still.
    pub(crate) fn on(at: f32, high: f32, still: bool) -> Climb {
        let limb = |(takes, holds): (f32, f32), second: bool| match still {
            true => hangs(at, high, holds, second),
            false => climbs(at, high, takes, if second { CLIMBS / 2.0 } else { 0.0 }),
        };
        // A hand goes up with the other side's foot.
        let hands = [limb(HAND, false), limb(HAND, true)];
        Climb { at, limbs: [hands[0], hands[1], limb(FOOT, true), limb(FOOT, false)] }
    }

    /// A step on from here to `to`: a hand or a foot that has far to go, as when
    /// one stops or sets off, is not thrown there.
    pub(crate) fn toward(&self, to: Climb) -> Climb {
        let mut limbs = to.limbs;
        for (limb, was) in limbs.iter_mut().zip(self.limbs) {
            let [up, off] = [limb[0] - was[0], limb[1] - was[1]];
            let share = (GRASPS / (up * up + off * off).sqrt().max(GRASPS)).min(1.0);
            *limb = [was[0] + up * share, was[1] + off * share];
        }
        Climb { at: to.at, limbs }
    }
}

/// On a ladder that is ahead, each hand and foot where [`Climb`] has it.
fn climb(climb: &Climb) -> Joints {
    let lean = 0.08;
    let mut j = Joints { lean, nod: -0.25, ..Joints::default() };
    let shoulder = swung(SHOULDER.z, lean);
    for side in 0..2 {
        let [up, off] = climb.limbs[side];
        let (reach, elbow) = reached(RUNGS_AHEAD + HANGS - off - shoulder.0, up - climb.at - STOOD - shoulder.1);
        (j.shoulder[side], j.elbow[side]) = (reach + lean, elbow);

        // On top of the rung.
        let [up, off] = climb.limbs[2 + side];
        let up = if up > 0.0 { up + 0.2 } else { up };
        (j.hip[side], j.knee[side]) = stepped(RUNGS_AHEAD + HANGS - off, up - climb.at - STOOD);
    }
    j
}

/// The end of a thing `long` that stands up and leans ahead: how far ahead it
/// is, and how high.
fn swung(long: f32, lean: f32) -> (f32, f32) {
    let (sin, cos) = trig::sin_cos(lean);
    (long * sin, long * cos)
}

/// The shoulder's swing and the elbow's bend that put a hand there, from the
/// shoulder.
pub(crate) fn reached(ahead: f32, up: f32) -> (f32, f32) {
    let far = (ahead * ahead + up * up).sqrt().clamp(1.0, (ARM + FORE) * 0.998);
    let cos = ((far * far - ARM * ARM - FORE * FORE) / (2.0 * ARM * FORE)).clamp(-1.0, 1.0);
    let sin = (1.0 - cos * cos).sqrt();
    let shoulder = trig::atan2(ahead, -up) - trig::atan2(FORE * sin, ARM + FORE * cos);
    (shoulder, trig::atan2(sin, cos))
}

/// The hip's swing and the knee's bend that put the ball of a foot there, from
/// the hip: a foot turns with its shin, so it is come to by steps.
pub(crate) fn stepped(ahead: f32, up: f32) -> (f32, f32) {
    let mut leg = (0.0, 0.3);
    for _ in 0..4 {
        let (sin, cos) = trig::sin_cos(leg.0 - leg.1);
        leg = bent(ahead - (BALL * cos - SOLE * sin), up - (SOLE * cos + BALL * sin));
    }
    leg
}

/// The part of a sole that stands on a rung, from the ankle.
pub(crate) const BALL: f32 = 0.9;
