//! How what is soft and stands on the floor gives way to a craft's hull: kelp
//! and weed lean out from under it and lie lower, and coral only lies lower, so
//! that nothing grows through a hull or into her rooms. It is only drawn, and
//! told from where the hull is now, so every onlooker sees the same.
//!
//! A hull is a level bar with round ends, a [`Hull`], under which nothing stands
//! higher than her lowest. Round it that ceiling rises, over [`GIVES`] units, to
//! as high as the thing is itself, so it gives way little by little as she comes.

use engine::prelude::*;

use crate::ways::{mix, smooth};

/// What of a craft presses on growth: the line along the bottom of her, and how
/// far to each side of it she reaches. A long one is more than one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hull {
    pub ends: (Vec3, Vec3),
    pub round: f32,
}

/// How far from a hull a growth begins to give way.
pub const GIVES: f32 = 34.0;

/// How much room is left between a hull and what lies under it or beside it.
const SPARE: f32 = 3.0;

/// The farthest a stalk leans, in radians: past that its blades would be in
/// the ground.
const LEANS: f32 = 1.2;

/// How far from her middle line a stalk leans all the way out, at the least:
/// one a narrow hull passes right over would else be thrown from side to side.
const TURNS: f32 = 24.0;

/// A growth before it gives way: its foot, how high it is over that, how far
/// it reaches to a side, and whether it leans or only lies lower.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Growing {
    pub foot: Vec3,
    pub high: f32,
    pub wide: f32,
    pub leans: bool,
}

/// How a growth stands by a hull.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Given {
    /// Its lean, over the way it stands.
    pub turn: Turn3,
    /// How much of its size is left.
    pub size: f32,
    /// How much of its sway in the water is left.
    pub sway: f32,
}

impl Given {
    /// With no hull near.
    pub const WHOLE: Given = Given { turn: Turn3::NONE, size: 1.0, sway: 1.0 };
}

impl Hull {
    /// How much room it leaves over a place on the ground to a growth `high`
    /// tall, and the way out from under it: of length 0 over her middle
    /// line, and 1 from halfway to her side.
    fn over(&self, growth: &Growing, at: Vec2) -> (f32, Vec2) {
        let (a, b) = self.ends;
        let along = (b - a).ground();
        let share = ((at - a.ground()).dot(along) / along.dot(along).max(1.0)).clamp(0.0, 1.0);
        let off = at - (a + (b - a) * share).ground();
        let far = off.length();
        let near = 1.0 - (far - self.round - growth.wide - SPARE) / GIVES;
        if near <= 0.0 {
            return (growth.high, Vec2::ZERO);
        }
        let under = (mix(a.z, b.z, share) - SPARE - growth.foot.z).clamp(0.0, growth.high);
        (mix(growth.high, under, smooth(near)), off * (1.0 / far.max(self.round * 0.5).max(TURNS)))
    }
}

/// How a growth gives way to the hulls near it.
pub fn given(growth: &Growing, hulls: &[Hull]) -> Given {
    let (mut room, mut out, mut pressed) = (growth.high, Vec2::ZERO, 0.0);
    for hull in hulls {
        let (left, way) = hull.over(growth, growth.foot.ground());
        room = room.min(left);
        out += way * (growth.high - left);
        pressed += growth.high - left;
    }
    if pressed <= 0.0 || growth.high <= 0.0 {
        return Given::WHOLE;
    }
    let out = out * (1.0 / pressed);
    let share = out.length().min(1.0);
    let lean = if growth.leans {
        let level = room / growth.high;
        trig::atan2((1.0 - level * level).max(0.0).sqrt(), level).min(LEANS) * share
    } else { 0.0 };
    let (sin, cos) = trig::sin_cos(lean);
    // Where its head comes to, another hull may leave it less.
    let head = growth.foot.ground() + out * (growth.high * sin / share.max(0.01));
    let room = hulls.iter().map(|hull| hull.over(growth, head).0).fold(room, f32::min);
    let turn = if lean > 0.0 { Turn3::about(vec3(-out.y, out.x, 0.0), lean) } else { Turn3::NONE };
    Given {
        turn,
        size: (room / (growth.high * cos + growth.wide * sin)).min(1.0),
        sway: (1.0 - 3.0 * (1.0 - room / growth.high)).max(0.0),
    }
}
