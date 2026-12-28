//! How one gets out of the water onto a boat, which the game does in a step:
//! over her side by the arms, or up the ladder at her stern. It is only drawn.
//!
//! Both are told by where things are and not by angles: where the hips, each
//! hand and each foot is at each part of the way, from the boat's own rail,
//! rungs and deck. So a hand stays on what it holds while the body goes up past
//! it, and a foot is set on the rail and not through it. Where a thing is is two
//! numbers: how far out from where one comes to stand, and how high over it.

use engine::prelude::*;

use crate::figure::{SHOULDER, STOOD};
use crate::gait::{Joints, reached, stepped};
use crate::ways::{mix, smooth};

/// What one goes up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    /// A rail so far out, and so high.
    Rail { out: f32, high: f32 },
    /// The ladder at the TENDER's stern, as `boat_ladder` and `boat_ladder_top` of `boat.mesh` have it.
    Rungs,
    /// No climb: a door so far out, by which one walks in.
    Door { out: f32 },
    /// The ladder in rooms to a hatch over it: how high the feet are of one who is in the
    /// hatch.
    Shaft { high: f32 },
}

/// How far one is on the way, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Haul {
    pub way: Way,
    pub part: f32,
}

/// Where a thing is at a part of the way.
type Key = (f32, f32, f32);

/// The stern's ladder from where one comes to stand on the platform: how far
/// out its rungs and its two rails are, how high the rungs' tops, how high the
/// rails go before they turn in to the platform, and how far to a side they are.
pub const LADDER: f32 = 5.6;
pub const RUNGS: [f32; 4] = [-11.95, -8.15, -4.35, -0.55];
pub const RAILS: f32 = 6.8;
pub const ASIDE: f32 = 3.6;

/// The way of the hips, over which is where the feet of one who stands are,
/// how far the trunk leans, and the hands and feet, the right one first.
struct Path {
    body: [Key; 6],
    leans: [(f32, f32); 6],
    hands: [[Key; 6]; 2],
    feet: [[Key; 8]; 2],
    /// How far the hands reach to a side, and from when until when they let go.
    aside: f32,
    frees: (f32, f32),
}

impl Way {
    fn path(self) -> Path {
        match self {
            Way::Door { out } => {
                let stands = |part: f32| (part, out - 1.0, 0.0);
                Path {
                    body: [0.0, 0.2, 0.4, 0.6, 0.8, 1.0].map(|part| (part, out * (1.0 - part), 0.0)),
                    leans: [0.0, 0.2, 0.4, 0.6, 0.8, 1.0].map(|part| (part, 0.0)),
                    hands: [[0.0, 0.2, 0.4, 0.6, 0.8, 1.0].map(|part| (part, out, 9.0)); 2],
                    feet: [[0.0, 0.1, 0.2, 0.4, 0.5, 0.6, 0.8, 1.0].map(stands); 2],
                    aside: 0.0,
                    frees: (0.0, 0.1),
                }
            }
            // On its rungs one is as on any ladder in rooms, `gait::Climb`.
            Way::Shaft { high } => {
                let hangs = |part: f32| (part, 0.0, high * (1.0 - part));
                Path {
                    body: [0.0, 0.2, 0.4, 0.6, 0.8, 1.0].map(hangs),
                    leans: [0.0, 0.2, 0.4, 0.6, 0.8, 1.0].map(|part| (part, 0.0)),
                    hands: [[0.0, 0.2, 0.4, 0.6, 0.8, 1.0].map(hangs); 2],
                    feet: [[0.0, 0.1, 0.2, 0.4, 0.5, 0.6, 0.8, 1.0].map(hangs); 2],
                    aside: 0.0,
                    frees: (0.0, 0.1),
                }
            }
            Way::Rail { out, high } => {
                let holds = (out + 0.3, high + 0.2);
                let hand = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0].map(|part| (part, holds.0, holds.1));
                Path {
                    body: [
                        (0.0, out + 3.3, high - 16.0),
                        (0.12, out + 3.3, high - 15.7),
                        (0.36, out + 2.7, high - 6.4),
                        (0.54, out + 2.2, high - 3.7),
                        (0.7, out - 1.2, high - 4.0),
                        (1.0, out - 5.0, 0.0),
                    ],
                    leans: [(0.0, 0.0), (0.12, 0.04), (0.36, 0.5), (0.54, 1.1), (0.7, 0.75), (1.0, 0.1)],
                    hands: [hand; 2],
                    feet: [
                        [
                            (0.0, out + 2.7, high - 15.4),
                            (0.12, out + 2.7, high - 15.2),
                            (0.34, out + 2.6, high - 4.9),
                            (0.48, out + 3.2, high + 0.2),
                            (0.58, out + 0.1, high + 0.2),
                            (0.68, out + 0.1, high + 0.2),
                            (0.77, out - 2.8, high + 0.2),
                            (0.9, out - 6.2, 0.0),
                        ],
                        [
                            (0.0, out + 2.9, high - 15.8),
                            (0.12, out + 2.9, high - 15.6),
                            (0.36, out + 2.7, high - 5.6),
                            (0.52, out + 2.9, high - 3.0),
                            (0.65, out + 2.4, high + 1.1),
                            (0.74, out - 0.4, high + 1.0),
                            (0.94, out - 5.6, 0.0),
                            (1.0, out - 5.6, 0.0),
                        ],
                    ],
                    aside: 0.0,
                    frees: (0.58, 0.72),
                }
            }
            Way::Rungs => {
                let [low, second, third, top] = RUNGS;
                let on = LADDER + 0.1;
                Path {
                    body: [
                        (0.0, 8.9, -12.6),
                        (0.1, 8.9, -12.0),
                        (0.6, 8.6, -1.4),
                        (0.74, 6.8, 0.1),
                        (0.88, 5.2, 0.0),
                        (1.0, 4.4, 0.0),
                    ],
                    leans: [(0.0, 0.1), (0.1, 0.1), (0.6, 0.15), (0.74, 0.35), (0.88, 0.2), (1.0, 0.08)],
                    hands: [
                        [
                            (0.0, LADDER, 1.2),
                            (0.26, LADDER, 1.2),
                            (0.38, LADDER, 5.2),
                            (0.56, LADDER, 5.2),
                            (0.66, LADDER, RAILS),
                            (0.85, 4.2, RAILS),
                        ],
                        [
                            (0.0, LADDER, 2.6),
                            (0.4, LADDER, 2.6),
                            (0.52, LADDER, 6.4),
                            (0.68, LADDER, RAILS),
                            (0.85, 4.2, RAILS),
                            (1.0, 4.2, RAILS),
                        ],
                    ],
                    feet: [
                        [
                            (0.0, on, low),
                            (0.14, on, low),
                            (0.28, on, third),
                            (0.46, on, third),
                            (0.59, 6.6, 0.9),
                            (0.7, 3.4, 0.0),
                            (0.9, 3.4, 0.0),
                            (1.0, 3.4, 0.0),
                        ],
                        [
                            (0.0, on, second),
                            (0.25, on, second),
                            (0.41, on, top),
                            (0.66, on, top),
                            (0.76, 5.9, 0.9),
                            (0.9, 3.9, 0.0),
                            (0.95, 3.9, 0.0),
                            (1.0, 3.9, 0.0),
                        ],
                    ],
                    aside: ASIDE - SHOULDER.y,
                    frees: (0.84, 0.97),
                }
            }
        }
    }

    /// Where one is who is part of the way: how far out from where they come to
    /// stand, and how high over it.
    pub fn place(self, part: f32) -> (f32, f32) {
        let body = self.path().body;
        (flows(&body.map(|(at, out, _)| (at, out)), part), flows(&body.map(|(at, _, up)| (at, up)), part))
    }
}

/// The keys either side of a part, and how far it is from the one to the other.
fn between<K: Copy>(keys: &[K], at: impl Fn(&K) -> f32, part: f32) -> (usize, f32) {
    let next = keys.iter().position(|key| at(key) > part).unwrap_or(keys.len() - 1).max(1);
    let (from, to) = (at(&keys[next - 1]), at(&keys[next]));
    (next, ((part - from) / (to - from)).clamp(0.0, 1.0))
}

/// A hand or a foot, which rests at each key.
fn rests(keys: &[Key], part: f32) -> (f32, f32) {
    let (next, share) = between(keys, |key| key.0, part);
    let ((_, out, up), (_, to_out, to_up)) = (keys[next - 1], keys[next]);
    (mix(out, to_out, smooth(share)), mix(up, to_up, smooth(share)))
}

/// A body, which goes on through each key but the first and the last.
fn flows(keys: &[(f32, f32)], part: f32) -> f32 {
    let (next, t) = between(keys, |key| key.0, part);
    let ((from, a), (to, b)) = (keys[next - 1], keys[next]);
    let slope = |key: usize| {
        if key == 0 || key + 1 == keys.len() {
            return 0.0;
        }
        let steep = |a: (f32, f32), b: (f32, f32)| (b.1 - a.1) / (b.0 - a.0);
        let (before, after) = (steep(keys[key - 1], keys[key]), steep(keys[key], keys[key + 1]));
        // No further than either key where it turns back.
        if before * after <= 0.0 { 0.0 } else { 2.0 * before * after / (before + after) }
    };
    let (left, right) = (slope(next - 1) * (to - from), slope(next) * (to - from));
    let (t2, t3) = (t * t, t * t * t);
    a * (2.0 * t3 - 3.0 * t2 + 1.0) + left * (t3 - 2.0 * t2 + t) + b * (3.0 * t2 - 2.0 * t3) + right * (t3 - t2)
}

/// The limbs of one who is part of the way.
pub(crate) fn posed(haul: &Haul) -> Joints {
    let path = haul.way.path();
    let part = haul.part;
    let (out, up) = haul.way.place(part);
    let lean = flows(&path.leans, part);
    let mut j = Joints { lean, nod: -0.15 - lean * 0.5, ..Joints::default() };
    let free = smooth((part - path.frees.0) / (path.frees.1 - path.frees.0));
    let (sin, cos) = trig::sin_cos(lean);
    for side in 0..2 {
        let (hand, high) = rests(&path.hands[side], part);
        // From the shoulder, as the trunk leans.
        let (ahead, over) = (out - hand, high - up - STOOD);
        let (ahead, over) = (ahead * cos - over * sin, ahead * sin + over * cos - SHOULDER.z);
        // An arm goes to its side about the way ahead: hardly at all when it
        // is level, where it would turn over.
        let aside = -path.aside * over / (over * over + 1.0);
        let (shoulder, elbow) = reached(ahead, over * (1.0 + aside * aside).sqrt());
        j.shoulder[side] = mix(shoulder, 0.3, free);
        j.out[side] = mix(trig::atan2(aside, 1.0), 0.02, free);
        j.elbow[side] = mix(elbow, 0.5, free);

        let (foot, high) = rests(&path.feet[side], part);
        (j.hip[side], j.knee[side]) = stepped(out - foot, high - up - STOOD);
    }
    j
}
