//! Ways through the water: headings, tilts and the turns that go with them.

use std::f32::consts::{PI, TAU};

use engine::prelude::*;

/// `angle` brought into -pi to pi, from however many turns away: one step's
/// look can be several.
pub fn wrapped(angle: f32) -> f32 {
    let turned = (angle + PI).rem_euclid(TAU) - PI;
    turned.clamp(-PI, PI)
}

/// The way a heading and a tilt face, of length 1.
pub fn facing(heading: f32, tilt: f32) -> Vec3 {
    let (sin, cos) = trig::sin_cos(heading);
    let (down, level) = trig::sin_cos(tilt);
    vec3(cos * level, sin * level, -down)
}

/// `v` at a length of 1, or nothing for a `v` of no length.
pub fn unit(v: Vec3) -> Vec3 {
    let length = v.length();
    if length > 1e-5 {
        v * (1.0 / length)
    } else {
        vec3(0.0, 0.0, 0.0)
    }
}

/// The heading and the tilt of a way: [`facing`] the other way round.
pub fn heading_tilt(way: Vec3) -> (f32, f32) {
    let level = way.ground().length();
    (trig::atan2(way.y, way.x), trig::atan2(-way.z, level))
}

/// The turn that has a solid's +x along a heading and a tilt, never rolled.
pub fn pointing(heading: f32, tilt: f32) -> Turn3 {
    Turn3::about_z(heading) * Turn3::about(vec3(0.0, 1.0, 0.0), tilt)
}

/// The way to the right of a heading, level, of length 1.
pub fn aside(heading: f32) -> Vec3 {
    let (sin, cos) = trig::sin_cos(heading);
    vec3(-sin, cos, 0.0)
}

/// From `a` to `b` by `share` of the way.
pub fn mix(a: f32, b: f32, share: f32) -> f32 {
    a + (b - a) * share
}

/// `share`, held in 0 to 1, starting and ending gently.
pub fn smooth(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// From `a` to `b` by `share` of the way.
pub fn between(a: Vec3, b: Vec3, share: f32) -> Vec3 {
    a + (b - a) * share
}
