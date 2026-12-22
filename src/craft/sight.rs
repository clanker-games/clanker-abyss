//! What an eye in rooms can see of the sea and of the rooms beside: only what
//! lies behind a window, an open door or a pool. The rest is behind a wall, so
//! it is not drawn, and a frame aboard costs a third less for it.
//!
//! It errs one way: a thing it says is out of sight can't be seen, and one it
//! says may be seen can be behind a wall.

use engine::prelude::*;

/// How much wider an opening is taken to be, on each side.
const SLACK: f32 = 0.6;

/// How near an eye is to an opening when all behind it may show.
const NEAR: f32 = 4.0;

/// What an eye sees through one opening: what is on the inner side of four
/// planes through the eye and the opening's edges.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cone {
    eye: Vec3,
    /// None for an eye so near the opening that it may see all behind it.
    sides: Option<[Vec3; 4]>,
}

impl Cone {
    /// Through an opening from its middle and half of it along two ways at
    /// right angles, each in units.
    pub fn new(eye: Vec3, middle: Vec3, half: (Vec3, Vec3)) -> Cone {
        let wider = |v: Vec3| v * ((v.length() + SLACK) / v.length().max(0.01));
        let (a, b) = (wider(half.0), wider(half.1));
        let out = unit(cross(a, b));
        let to = middle - eye;
        let beside = |edge: Vec3| to.dot(unit(edge)).abs() < edge.length() + NEAR;
        if to.dot(out).abs() < NEAR && beside(a) && beside(b) {
            return Cone { eye, sides: None };
        }
        let side = |edge: Vec3, along: Vec3| {
            let plane = unit(cross(to + edge, along));
            if plane.dot(to) < 0.0 { plane * -1.0 } else { plane }
        };
        let sides = [side(a, b), side(a * -1.0, b), side(b, a), side(b * -1.0, a)];
        Cone { eye, sides: Some(sides) }
    }

    /// Whether any of a ball may be seen.
    pub fn sees(&self, at: Vec3, radius: f32) -> bool {
        let off = at - self.eye;
        self.sides.is_none_or(|sides| sides.iter().all(|side| side.dot(off) > -radius))
    }

    /// Whether any of a box that lies along the axes may be seen, by its least
    /// and most corner.
    pub fn sees_box(&self, low: Vec3, high: Vec3) -> bool {
        let (off, half) = ((low + high) * 0.5 - self.eye, (high - low) * 0.5);
        self.sides.is_none_or(|sides| {
            sides.iter().all(|side| {
                let reach = side.x.abs() * half.x + side.y.abs() * half.y + side.z.abs() * half.z;
                side.dot(off) > -reach
            })
        })
    }
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    vec3(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x)
}

fn unit(v: Vec3) -> Vec3 {
    v * (1.0 / v.length().max(1e-6))
}

/// A way for an eye to see: through each of these openings in turn. With none
/// it is what is in the eye's own room.
pub type Through = Vec<Cone>;

/// What an eye in rooms sees of the sea, in the rooms' own frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sight {
    /// None for an eye that may see all of it.
    pub ways: Option<Vec<Through>>,
}

impl Sight {
    /// Whether any of a ball may be seen.
    pub fn sees(&self, at: Vec3, radius: f32) -> bool {
        (self.ways.as_ref()).is_none_or(|ways| ways.iter().any(|way| way.iter().all(|cone| cone.sees(at, radius))))
    }
}
