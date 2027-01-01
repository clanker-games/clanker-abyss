//! The creatures' figures: the parts of `life.mesh` put together and moved.
//!
//! It holds no state. A game gives [`draw`] a creature's place, how it is
//! turned, and a [`Motion`] from its own count of steps, and gets it swimming,
//! walking or biting. The parts' joints are in the mesh file's notes and here,
//! and nowhere else.

use std::f32::consts::TAU;

use engine::prelude::*;

use crate::squid::{self, Arms};
use crate::surface::swell;
use crate::{pieces, water};

/// A creature that has a figure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beast {
    /// The shallows' biter, 17 long and a tail.
    Snapper,
    /// The slope's rusher, 44 long.
    Lancer,
    /// The trench's mouth, 52 long.
    Maw,
    /// An eel of the caves, 60 long: its body follows its head in a wave.
    Coiler,
    /// A crab of the wrecks, 27 across. Its place is 6 over the ground.
    Clamper,
    /// A ray of the vents, 62 across.
    Emberwing,
    /// A calm ray of the sand, 40 across.
    Skate,
    /// Armored and low, of the vents, 26 long. Its place is 4 over the ground.
    Cinder,
    /// The old one of the trench, about 260 long. Its place is its neck.
    Warden,
    /// A jelly, 16 tall, its place under its bell; and its lit kin.
    Jelly,
    JellyGlow,
    /// A slow grazer of the reef under a shell, 28 long.
    Drifter,
    /// A glider of the reef, 27 long and 44 across its flippers.
    Turtle,
    /// The giant that harms nothing, 187 long. Its place is its neck: 64 of it are
    /// ahead of that.
    WhaleShark,
    /// A lean one of the slopes, 46 long, and the great one, 104.
    Shark,
    GreatShark,
    /// 118 long behind its place, and its arms ahead of it ([`crate::squid`]).
    Squid,
}

impl Beast {
    pub const ALL: [Beast; 17] = [
        Beast::Snapper,
        Beast::Lancer,
        Beast::Maw,
        Beast::Coiler,
        Beast::Clamper,
        Beast::Emberwing,
        Beast::Skate,
        Beast::Cinder,
        Beast::Warden,
        Beast::Jelly,
        Beast::JellyGlow,
        Beast::Drifter,
        Beast::Turtle,
        Beast::WhaleShark,
        Beast::Shark,
        Beast::GreatShark,
        Beast::Squid,
    ];
}

/// How a creature moves on one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Motion {
    /// Where it is in its stroke, in 256ths of a round, of the game's count: a
    /// creature in a hurry counts faster.
    pub beat: u32,
    /// How far its mouth is open, from 0 to 1; a turtle's is how far it lifts its head.
    pub bite: f32,
    /// How hard it turns, from -1, to its left, to 1: a long one bends.
    pub bend: f32,
    /// The eye it is drawn for and how far that sees, by which each part's
    /// lights shine ([`crate::water::shine`]), or none for lights that are whole.
    pub seen: Option<(Vec3, f32)>,
    /// How the arms of a squid are, or the coils of a coiler.
    pub arms: Option<Arms>,
    /// The step of the game, to draw only what of it is out of the water.
    pub dry: Option<u32>,
    /// Whether it is dead, so that nothing of it gives light, and how much of it is
    /// gone, from 0 to 1, in the murk it sinks through.
    pub dead: bool,
    pub gone: f32,
    /// How much of a hit it still shows, from 0 to 1: it is bright by it.
    pub hurt: f32,
}

/// A whale shark's links behind its neck: each its solid, what is painted on it, and
/// how far behind its front the next joins.
const GIANT: [(&str, &str, f32); 4] = [
    ("whale_link_0", "whale_link_0_marks", 30.0),
    ("whale_link_1", "whale_link_1_marks", 26.0),
    ("whale_link_2", "whale_link_2_marks", 24.0),
    ("whale_tail", "whale_tail_marks", 38.0),
];

/// The way a stroke of a whale shark goes down it: how far each link turns on the
/// one ahead, and how much later than that one.
const GIANT_WAVE: [f32; 4] = [0.035, 0.075, 0.13, 0.22];
const GIANT_LATE: f32 = 0.75;

/// The harmless small fish, each one solid with its nose at +x.
pub const FISH: [&str; 6] = [
    "minnow",
    "fish_disc",
    "fish_dart",
    "fish_blush",
    "fish_lamp",
    "fish_puff",
];

const Y: Vec3 = vec3(0.0, 1.0, 0.0);
const X: Vec3 = vec3(1.0, 0.0, 0.0);

/// The parts of a fish: a body, a jaw, a tail and a pair of fins, and where
/// each joins.
struct Fish {
    body: &'static str,
    jaw: Option<(&'static str, Vec3)>,
    tail: (&'static str, Vec3),
    fin: (&'static str, Vec3),
    /// How far its tail and its fins go, in radians.
    wag: f32,
    flap: f32,
    /// How far its fins hang down.
    hang: f32,
}

const SNAPPER: Fish = Fish {
    body: "snapper",
    jaw: Some(("snapper_jaw", vec3(3.6, 0.0, 0.0))),
    tail: ("snapper_tail", vec3(-8.0, 0.0, 0.2)),
    fin: ("snapper_fin", vec3(1.6, 2.0, -0.6)),
    wag: 0.5,
    flap: 0.35,
    hang: 0.5,
};
const LANCER: Fish = Fish {
    body: "lancer",
    jaw: None,
    tail: ("lancer_tail", vec3(-17.6, 0.0, 0.0)),
    fin: ("lancer_fin", vec3(2.0, 2.3, -0.6)),
    wag: 0.45,
    flap: 0.18,
    hang: 0.3,
};
const MAW: Fish = Fish {
    body: "maw",
    jaw: Some(("maw_jaw", vec3(9.0, 0.0, -4.0))),
    tail: ("maw_tail", vec3(-30.4, 0.0, 0.0)),
    fin: ("maw_fin", vec3(-2.0, 10.0, -3.0)),
    wag: 0.42,
    flap: 0.3,
    hang: 0.25,
};

const SHARK: Fish = Fish {
    body: "shark",
    jaw: Some(("shark_jaw", vec3(13.0, 0.0, -0.9))),
    tail: ("shark_tail", vec3(-17.6, 0.0, 0.3)),
    fin: ("shark_fin", vec3(7.0, 3.4, -1.8)),
    wag: 0.46,
    flap: 0.07,
    hang: 0.24,
};
const GREAT_SHARK: Fish = Fish {
    body: "great",
    jaw: Some(("great_jaw", vec3(31.0, 0.0, -2.4))),
    tail: ("great_tail", vec3(-41.0, 0.0, 0.6)),
    fin: ("great_fin", vec3(17.0, 10.0, -5.4)),
    wag: 0.4,
    flap: 0.05,
    hang: 0.26,
};

/// Draw a creature with its place at `at`, its nose along +x of `turn`, at
/// `size` times its solids', each part tagged `kind` and `id`.
pub fn draw(
    d: &mut DrawList,
    beast: Beast,
    at: Vec3,
    turn: Turn3,
    size: f32,
    motion: &Motion,
    (kind, id): (&'static str, u32),
) {
    let mut rig = Rig {
        d,
        at,
        turn,
        size,
        seen: motion.seen,
        dry: motion.dry,
        dead: motion.dead,
        gone: motion.gone,
        hurt: motion.hurt,
        kind,
        id,
    };
    let round = |of: u32| (of % 256) as f32 / 256.0 * TAU;
    let beat = round(motion.beat);
    let bite = motion.bite.clamp(0.0, 1.0);
    let bend = motion.bend.clamp(-1.0, 1.0);
    match beast {
        Beast::Snapper => rig.fish(&SNAPPER, beat, bite, bend),
        Beast::Lancer => rig.fish(&LANCER, beat, bite, bend),
        Beast::Maw => rig.fish(&MAW, beat, bite, bend),
        Beast::Coiler => {
            rig.solid("coiler_head", vec3(0.0, 0.0, 0.0), Turn3::NONE, 1.0, true);
            let jaw = Turn3::about(Y, 0.08 + bite * 0.75);
            rig.solid("coiler_jaw", vec3(1.5, 0.0, -0.8), jaw, 1.0, false);
            let links = ["coiler_link"; 9];
            // Round a diver its body turns in on itself.
            let round = motion.arms.map_or(0.0, |arms| arms.share);
            let bend = bend + round * COILED;
            rig.chain(
                &links,
                "coiler_tip",
                vec3(-1.0, 0.0, 0.0),
                6.0,
                (1.0, 0.45),
                beat,
                0.36,
                bend,
            );
        }
        Beast::Warden => {
            rig.solid("warden_head", vec3(0.0, 0.0, 0.0), Turn3::NONE, 1.0, true);
            let jaw = Turn3::about(Y, 0.05 + bite * 0.6);
            rig.solid("warden_jaw", vec3(14.0, 0.0, -6.0), jaw, 1.0, false);
            let links = ["warden_link"; 7];
            rig.chain(
                &links,
                "warden_tail",
                vec3(-4.0, 0.0, 0.0),
                25.0,
                (1.0, 0.5),
                beat,
                0.2,
                bend,
            );
        }
        Beast::Clamper => {
            let (bob, _) = trig::sin_cos(beat * 2.0);
            rig.solid("clamper", vec3(0.0, 0.0, bob * 0.3), Turn3::NONE, 1.0, true);
            for side in 0..2 {
                for (leg, (x, y)) in [(3.4, 6.0), (-0.6, 6.8), (-4.6, 5.8)]
                    .into_iter()
                    .enumerate()
                {
                    // Three legs of the six are down while the others step.
                    let phase = beat + (leg + side) as f32 * TAU / 2.0;
                    let (swing, lift) = trig::sin_cos(phase);
                    let way = 0.5 - leg as f32 * 0.5 + swing * 0.28;
                    rig.pair(
                        "clamper_leg",
                        vec3(x, y, -0.4),
                        Turn3::about_z(-way) * Turn3::about(X, lift.max(0.0) * 0.3),
                        side == 1,
                    );
                }
                let open = 0.25 + bite * 0.5;
                rig.pair(
                    "clamper_claw",
                    vec3(5.0, 4.6, 0.0),
                    Turn3::about_z(open),
                    side == 1,
                );
            }
        }
        Beast::Emberwing => {
            let parts = ("emberwing", "emberwing_wing", "emberwing_tip");
            rig.ray(parts, beat, 1.2, vec3(0.0, 5.0, 0.0), 9.0);
        }
        Beast::Skate => {
            let parts = ("skate", "skate_wing", "skate_tip");
            rig.ray(parts, beat, 0.8, vec3(0.0, 3.4, 0.0), 8.0);
        }
        Beast::Cinder => {
            let (roll, _) = trig::sin_cos(beat);
            rig.solid("cinder", vec3(0.0, 0.0, 0.0), Turn3::about_z(roll * 0.05), 1.0, true);
            for side in 0..2 {
                for leg in 0..4 {
                    // A wave of steps runs up each side.
                    let phase = beat + leg as f32 * 1.6 + side as f32 * TAU / 2.0;
                    let (swing, lift) = trig::sin_cos(phase);
                    let turn = Turn3::about_z(swing * 0.4 + leg as f32 * 0.16 - 0.24)
                        * Turn3::about(X, lift.max(0.0) * 0.35);
                    let hip = vec3(7.0 - leg as f32 * 5.6, 4.6, -0.8);
                    rig.pair("cinder_leg", hip, turn, side == 1);
                }
                let open = Turn3::about_z(0.1 + bite * 0.6);
                rig.pair("cinder_jaw", vec3(15.0, 1.6, -1.2), open, side == 1);
            }
        }
        Beast::Jelly | Beast::JellyGlow => {
            let (pulse, _) = trig::sin_cos(beat);
            let (bell, arms) = if beast == Beast::Jelly {
                ("jelly", "jelly_arms")
            } else {
                ("jelly_glow", "jelly_glow_arms")
            };
            rig.solid(
                bell,
                vec3(0.0, 0.0, pulse * 0.5),
                Turn3::NONE,
                1.0 + pulse * 0.08,
                true,
            );
            let (lag, _) = trig::sin_cos(beat - 1.1);
            let sway = Turn3::about(X, lag * 0.08) * Turn3::about(Y, bend * 0.2);
            rig.solid(
                arms,
                vec3(0.0, 0.0, lag * 0.5),
                sway,
                1.0 - lag * 0.06,
                false,
            );
        }
        Beast::Drifter => {
            let (row, _) = trig::sin_cos(beat);
            let (late, _) = trig::sin_cos(beat - 0.8);
            rig.solid(
                "drifter",
                vec3(0.0, 0.0, late * 0.4),
                Turn3::NONE,
                1.0,
                true,
            );
            for side in 0..2 {
                let fore = Turn3::about_z(late * 0.35) * Turn3::about(X, row * 0.6);
                rig.pair("drifter_fore", vec3(5.0, 6.0, -0.6), fore, side == 1);
                let hind = Turn3::about_z(-late * 0.3) * Turn3::about(X, late * 0.25);
                rig.pair("drifter_hind", vec3(-6.0, 5.0, -0.8), hind, side == 1);
            }
        }
        Beast::Turtle => rig.turtle(beat, motion.beat, bite, bend),
        Beast::WhaleShark => rig.giant(beat, bend),
        Beast::Shark if motion.dry.is_some() => rig.sail("shark_sail", beat, SHARK.wag),
        Beast::GreatShark if motion.dry.is_some() => rig.sail("great_sail", beat, GREAT_SHARK.wag),
        Beast::Shark => rig.fish(&SHARK, beat, bite, bend),
        Beast::GreatShark => rig.fish(&GREAT_SHARK, beat, bite, bend),
        // With no arms told of, they open with its mouth.
        Beast::Squid => {
            let arms = motion.arms.unwrap_or(Arms { flare: bite, flash: bite, ..Arms::default() });
            squid::draw(&mut rig, beat, bite, bend, &arms);
        }
    }
}

/// How hard a coiler bends that is round a diver: a turn in seven of its links.
const COILED: f32 = 5.4;

/// How bright a whole hit makes one.
const FLASH: f32 = 1.0;

/// A creature being drawn: where its own frame is in the scene.
pub(crate) struct Rig<'a> {
    d: &'a mut DrawList,
    at: Vec3,
    turn: Turn3,
    size: f32,
    seen: Option<(Vec3, f32)>,
    /// The step of the game, where only what of it is out of the water is drawn.
    dry: Option<u32>,
    dead: bool,
    gone: f32,
    hurt: f32,
    kind: &'static str,
    id: u32,
}

impl Rig<'_> {
    /// Whether a part is left out, for it is in the water and only the rest is drawn.
    fn wet(&self, at: Vec3) -> bool {
        self.dry.is_some_and(|tick| at.z < swell(at.ground(), tick) + 1.0)
    }

    /// The back fin of a shark, over the water it cuts.
    fn sail(&mut self, name: &'static str, beat: f32, wag: f32) {
        let yaw = Turn3::about_z(-trig::sin(beat) * wag * 0.16);
        self.d.solid(name, self.at).orient(self.turn * yaw).scale(self.size).no_shadow().tag(self.kind, self.id);
    }

    /// A part at a place and a turn of the creature's own frame.
    pub(crate) fn solid(&mut self, name: &'static str, place: Vec3, turn: Turn3, scale: f32, shadow: bool) {
        let at = self.at + self.turn.apply(place * self.size);
        if self.wet(at) {
            return;
        }
        // The warden is so long that its links fade one by one.
        let shine = if self.dead { 0.0 } else { self.seen.map_or(1.0, |(eye, reach)| water::shine(at, eye, reach)) };
        // The engine takes no light from what is seen through.
        let solid = if self.gone > 0.0 { self.d.solid(name, at).glass(1.0 - self.gone) } else { pieces::solid(self.d, name, at, shine) };
        let solid = solid.orient(self.turn * turn).scale(self.size * scale);
        // A hit lights the whole of it up, in its own colors, which shows in the dark too.
        let bright = self.hurt > 0.0 && self.gone <= 0.0 && pieces::light(name).is_none();
        let solid = if bright { solid.shine((self.hurt * FLASH).min(1.0)) } else { solid };
        let solid = if shadow && self.gone <= 0.0 { solid } else { solid.no_shadow() };
        solid.tag(self.kind, self.id);
    }

    /// A part that is all light, as strong as `share` of its whole.
    pub(crate) fn lit(&mut self, name: &'static str, place: Vec3, turn: Turn3, scale: f32, share: f32) {
        let at = self.at + self.turn.apply(place * self.size);
        if self.wet(at) || self.gone > 0.0 {
            return;
        }
        let share = if self.dead { 0.0 } else { share };
        let shine = self.seen.map_or(1.0, |(eye, reach)| water::shine(at, eye, reach));
        pieces::solid(self.d, name, at, shine * share).orient(self.turn * turn).scale(self.size * scale).no_shadow().tag(self.kind, self.id);
    }

    /// A part made for the +y side, there, or its mirror on the other side.
    pub(crate) fn pair(&mut self, name: &'static str, place: Vec3, turn: Turn3, other: bool) {
        if other {
            let place = vec3(place.x, -place.y, place.z);
            self.solid(mirrored_name(name), place, mirror(turn), 1.0, true);
        } else {
            self.solid(name, place, turn, 1.0, true);
        }
    }

    fn fish(&mut self, fish: &Fish, beat: f32, bite: f32, bend: f32) {
        let (wag, _) = trig::sin_cos(beat);
        // The body yaws a little against its tail.
        let yaw = Turn3::about_z(-wag * fish.wag * 0.16);
        self.solid(fish.body, vec3(0.0, 0.0, 0.0), yaw, 1.0, true);
        if let Some((jaw, joint)) = fish.jaw {
            let open = yaw * Turn3::about(Y, 0.04 + bite * 0.6);
            self.solid(jaw, yaw.apply(joint), open, 1.0, false);
        }
        let (tail, joint) = fish.tail;
        let swing = yaw * Turn3::about_z(wag * fish.wag - bend * 0.4);
        self.solid(tail, yaw.apply(joint), swing, 1.0, false);
        let (flap, _) = trig::sin_cos(beat * 0.5 + 0.7);
        let (fin, joint) = fish.fin;
        for other in [false, true] {
            let hang = Turn3::about(X, -(fish.hang + flap * fish.flap));
            let place = if other {
                vec3(joint.x, -joint.y, joint.z)
            } else {
                joint
            };
            let turn = if other { mirror(hang) } else { hang };
            let name = if other { mirrored_name(fin) } else { fin };
            self.solid(name, yaw.apply(place), yaw * turn, 1.0, false);
        }
    }

    /// A ray: a body that lifts as its wings beat down, each wing an inner
    /// part from `root` and an outer one, `wide` farther out, that lags it.
    fn ray(
        &mut self,
        (body, wing, tip): (&'static str, &'static str, &'static str),
        beat: f32,
        lift: f32,
        root: Vec3,
        wide: f32,
    ) {
        let (flap, _) = trig::sin_cos(beat);
        let (late, _) = trig::sin_cos(beat - 0.9);
        let rise = vec3(0.0, 0.0, -flap * lift);
        self.solid(body, rise, Turn3::NONE, 1.0, true);
        for other in [false, true] {
            let inner = Turn3::about(X, flap * 0.42);
            self.pair(wing, root + rise, inner, other);
            let joint = root + rise + inner.apply(vec3(0.0, wide, 0.0));
            self.pair(tip, joint, inner * Turn3::about(X, late * 0.5), other);
        }
    }

    /// A turtle flies: its front flippers go down hard and up at their ease, the ends
    /// after the arms, each turned to push the water back; every few strokes it lets
    /// itself glide. Its hind ones steer. `nods` is how far it lifts its head.
    fn turtle(&mut self, beat: f32, count: u32, nods: f32, bend: f32) {
        let slow = (count % 1536) as f32 / 1536.0 * TAU;
        let much = 0.66 + 0.34 * trig::sin(slow);
        // The way down takes less of a round than the way up.
        let stroke = |late: f32| trig::sin_cos(beat - late + 0.42 * trig::sin(beat - late));
        let ((flap, going), (late, _)) = (stroke(0.0), stroke(0.85));
        let rise = vec3(0.0, 0.0, -going * 0.5 * much);
        self.solid("turtle", rise, Turn3::NONE, 1.0, true);
        let look = Turn3::about_z(bend * 0.5) * Turn3::about(Y, -nods * 0.6 + 0.05 * trig::sin(slow * 3.0));
        self.solid("turtle_head", rise + vec3(9.0, 0.0, 0.2), look, 1.0, false);
        for other in [false, true] {
            let side = if other { -1.0 } else { 1.0 };
            // On the way down its fore edge is low, on the way up high.
            let arm = Turn3::about_z(-0.12 + 0.2 * going * much)
                * Turn3::about(X, 0.02 + flap * 0.52 * much)
                * Turn3::about(Y, -going * 0.34 * much);
            let root = rise + vec3(6.0, 6.4, -0.4);
            self.pair("turtle_fore", root, arm, other);
            let tip = arm * Turn3::about(X, late * 0.42 * much) * Turn3::about(Y, -going * 0.22 * much);
            self.pair("turtle_tip", root + arm.apply(vec3(-1.5, 9.0, 0.0)), tip, other);
            let hind = Turn3::about_z(0.25 - bend * side * 0.5) * Turn3::about(X, -late * 0.2);
            self.pair("turtle_hind", rise + vec3(-7.4, 4.0, -0.8), hind, other);
        }
    }

    /// A whale shark: a slow wave from its shoulders to its tail, more of it the
    /// farther back, its head swaying a little the other way.
    fn giant(&mut self, beat: f32, bend: f32) {
        let yaw = Turn3::about_z(-0.03 * trig::sin(beat + 0.6) + bend * 0.1);
        for name in ["whale_head", "whale_shoulder"] {
            self.solid(name, Vec3::ZERO, yaw, 1.0, true);
        }
        for name in ["whale_head_marks", "whale_shoulder_marks"] {
            self.solid(name, Vec3::ZERO, yaw, 1.0, false);
        }
        let (breath, _) = trig::sin_cos(beat * 0.5);
        for other in [false, true] {
            // They hang a little, and tip as it turns.
            let side = if other { -1.0 } else { 1.0 };
            let fin = Turn3::about(X, -0.3 - breath * 0.07 - bend * side * 0.16) * Turn3::about(Y, 0.08);
            let turn = yaw * if other { mirror(fin) } else { fin };
            let [name, marks] = if other { ["whale_fin_l", "whale_fin_marks_l"] } else { ["whale_fin", "whale_fin_marks"] };
            let root = yaw.apply(vec3(8.0, 14.6 * side, -5.4));
            self.solid(name, root, turn, 1.0, true);
            self.solid(marks, root, turn, 1.0, false);
        }
        let (mut place, mut heading) = (Vec3::ZERO, 0.0_f32);
        for (k, (name, marks, long)) in GIANT.into_iter().enumerate() {
            heading += trig::sin(beat - k as f32 * GIANT_LATE) * GIANT_WAVE[k] - bend * 0.13;
            let turn = Turn3::about_z(heading);
            self.solid(name, place, turn, 1.0, true);
            self.solid(marks, place, turn, 1.0, false);
            place = place + turn.apply(vec3(-long, 0.0, 0.0));
        }
    }

    /// Links one behind another from `start`, each `long` at a scale of 1 and
    /// smaller from `scales.0` to `scales.1`, a wave going down them.
    #[allow(clippy::too_many_arguments)]
    fn chain(
        &mut self,
        links: &[&'static str],
        tip: &'static str,
        start: Vec3,
        long: f32,
        scales: (f32, f32),
        beat: f32,
        wave: f32,
        bend: f32,
    ) {
        let mut place = start;
        let mut heading = 0.0_f32;
        let count = links.len();
        for (k, &name) in links.iter().chain(std::iter::once(&tip)).enumerate() {
            let share = k as f32 / count as f32;
            let scale = scales.0 + (scales.1 - scales.0) * share;
            let (sway, _) = trig::sin_cos(beat - k as f32 * 0.85);
            heading += sway * wave * (0.35 + share * 0.65) - bend * 0.16;
            let turn = Turn3::about_z(heading);
            self.solid(name, place, turn, scale, true);
            place = place + turn.apply(vec3(-long * scale, 0.0, 0.0));
        }
    }
}

/// The turn that does to the other side what `turn` does to this one: its
/// mirror across the creature's middle.
pub(crate) fn mirror(turn: Turn3) -> Turn3 {
    // A turn about an axis (x, y, z) mirrors to the opposite turn about
    // (x, -y, z): of its four numbers, those of x and z change sign.
    Turn3 {
        x: -turn.x,
        z: -turn.z,
        ..turn
    }
}

/// The other side's part: each is in the file as `NAME_l`, its own mirror.
fn mirrored_name(name: &'static str) -> &'static str {
    match name {
        "snapper_fin" => "snapper_fin_l",
        "lancer_fin" => "lancer_fin_l",
        "maw_fin" => "maw_fin_l",
        "clamper_leg" => "clamper_leg_l",
        "clamper_claw" => "clamper_claw_l",
        "emberwing_wing" => "emberwing_wing_l",
        "emberwing_tip" => "emberwing_tip_l",
        "skate_wing" => "skate_wing_l",
        "skate_tip" => "skate_tip_l",
        "cinder_leg" => "cinder_leg_l",
        "cinder_jaw" => "cinder_jaw_l",
        "drifter_fore" => "drifter_fore_l",
        "drifter_hind" => "drifter_hind_l",
        "turtle_fore" => "turtle_fore_l",
        "turtle_tip" => "turtle_tip_l",
        "turtle_hind" => "turtle_hind_l",
        "shark_fin" => "shark_fin_l",
        "great_fin" => "great_fin_l",
        "squid_eye" => "squid_eye_l",
        _ => name,
    }
}
