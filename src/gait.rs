//! How a diver's limbs go round: the kick of a swimmer, the slow paddling of
//! one who holds still, the step of one who walks or runs, and breath. Each is
//! a few angles worked out from a [`Going`]; `figure.rs` draws them, and
//! `motion.rs` counts the rounds.
//!
//! A step is worked from the ground up. While a foot is down, the shin rolls
//! over it from the heel to the toe, and that and where the foot stands give
//! the knee and the hips over it, so a foot does not slide: it goes back under
//! the hips just as fast as they go ahead. The other foot is swung, and its
//! knee follows from where the hips and the ankle are.

use std::f32::consts::TAU;

use engine::prelude::*;

use crate::figure::{Pose, SHIN, SOLE, STOOD, THIGH};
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
}

impl Going {
    /// At a part of its rounds, in 256ths, swimming or running at full speed.
    pub const fn at(phase: u32) -> Going {
        let phase = (phase % 256) as f32 / 256.0;
        Going { phase, breath: phase, kick: 1.0, pace: RUN, way: 0.0 }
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
    /// The hips' rise over where they are at rest.
    pub bob: f32,
}

impl Joints {
    pub fn add(&mut self, other: &Joints, share: f32) {
        self.lean += other.lean * share;
        self.twist += other.twist * share;
        self.nod += other.nod * share;
        self.bob += other.bob * share;
        for side in 0..2 {
            self.shoulder[side] += other.shoulder[side] * share;
            self.out[side] += other.out[side] * share;
            self.elbow[side] += other.elbow[side] * share;
            self.hip[side] += other.hip[side] * share;
            self.splay[side] += other.splay[side] * share;
            self.knee[side] += other.knee[side] * share;
            self.toe[side] += other.toe[side] * share;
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
        Pose::Climb => Joints {
            lean: 0.05,
            nod: -0.35,
            shoulder: [2.0 + sin * 0.45, 2.0 - sin * 0.45],
            out: [0.05, 0.05],
            elbow: [0.5 - sin * 0.35, 0.5 + sin * 0.35],
            hip: [0.6 - sin * 0.45, 0.6 + sin * 0.45],
            knee: [0.9 - sin * 0.6, 0.9 + sin * 0.6],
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
