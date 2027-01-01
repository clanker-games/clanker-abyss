//! How a sub is drawn from outside: its hull, its paint and trim over it,
//! what is fitted that shows, and its screws.

use std::f32::consts::TAU;

use engine::prelude::*;

use super::fit::{Class, Fits, Fitting};
use super::look::Look;
use crate::ways::heading_tilt;
use crate::{jetski, marlin, pieces, walker};

/// What of the large sub is never painted: as many solids as its corners
/// need.
const GRAMPUS: [&str; 16] = [
    "grampus", "grampus_2", "grampus_3", "grampus_4", "grampus_5", "grampus_6", "grampus_7", "grampus_8",
    "grampus_9", "grampus_10", "grampus_11", "grampus_12", "grampus_13", "grampus_14", "grampus_15", "grampus_16",
];

/// The painted solids of a kind, by [`super::look::Paint::ALL`].
const GRAMPUS_PAINT: [&str; 8] = [
    "grampus_paint_0",
    "grampus_paint_1",
    "grampus_paint_2",
    "grampus_paint_3",
    "grampus_paint_4",
    "grampus_paint_5",
    "grampus_paint_6",
    "grampus_paint_7",
];
const GRAMPUS_TRIM: [&str; 8] = [
    "grampus_trim_0",
    "grampus_trim_1",
    "grampus_trim_2",
    "grampus_trim_3",
    "grampus_trim_4",
    "grampus_trim_5",
    "grampus_trim_6",
    "grampus_trim_7",
];
const PIKE_PAINT: [&str; 8] = [
    "sub_paint_0",
    "sub_paint_1",
    "sub_paint_2",
    "sub_paint_3",
    "sub_paint_4",
    "sub_paint_5",
    "sub_paint_6",
    "sub_paint_7",
];

/// How high the least of a slab of a small sub is that is out of the water, over
/// where the water lies on its hull.
const AWASH: f32 = -1.0;

/// The solids of a small sub but its propeller.
fn pike(fits: &Fits, look: &Look) -> impl Iterator<Item = &'static str> {
    let plate = fits.has(Fitting::PikePlating) || fits.has(Fitting::PikeRibs);
    let more = [
        plate.then_some("sub_plate"),
        fits.has(Fitting::PikeHold).then_some("sub_hold"),
        fits.has(Fitting::RivetGun).then_some("sub_gun"),
    ];
    ["sub", "sub_2", PIKE_PAINT[look.paint as usize], "sub_pods", "sub_pods_2"].into_iter().chain(more.into_iter().flatten())
}

/// A sub's hull at `pos`, turned by `turn`, its screws turned by `prop`
/// 256ths of a turn, its lamps as strong as `shine` says
/// of where each is. The boat draws itself. A small sub `afloat` with its middle
/// at that height is only what of it is out of the water.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    d: &mut DrawList,
    fits: &Fits,
    look: &Look,
    (pos, turn): (Vec3, Turn3),
    prop: u32,
    shine: &dyn Fn(Vec3) -> f32,
    tag: u32,
    afloat: Option<f32>,
) {
    if let (Class::Pike, Some(high)) = (fits.class, afloat) {
        for solid in pike(fits, look) {
            for (_, pieces) in pieces::dry(solid).filter(|(from, _)| high + from >= AWASH) {
                for piece in pieces {
                    pieces::draw_long(d, piece, pos, turn, shine, ("sub", tag));
                }
            }
        }
        return;
    }
    if fits.class == Class::Walker {
        // As a cradle holds it.
        let (heading, _) = heading_tilt(turn.apply(vec3(1.0, 0.0, 0.0)));
        walker::draw(&walker::Body::held(tag, pos, heading), (fits, look), d, 0, shine);
        return;
    }
    let mut part = |solid: &'static str, at: Vec3, spin: f32, name: &'static str| {
        let spun = Turn3::about(vec3(1.0, 0.0, 0.0), spin * prop as f32 / 256.0 * TAU);
        pieces::draw_long(d, solid, pos + turn.apply(at), turn * spun, shine, (name, tag));
    };
    let middle = vec3(0.0, 0.0, 0.0);
    match fits.class {
        // The first boat, too, is drawn by its own module: `crate::boat`.
        Class::Tender | Class::Walker | Class::Rig => {}
        // As a cradle holds her: on the water `src/jetski.rs` draws her.
        Class::Jetski => {
            for solid in ["jetski", "jetski_2", jetski::PAINT[look.paint as usize]] {
                part(solid, middle, 0.0, "jetski");
            }
            part("jetski_bars", jetski::BARS, 0.0, "jetski");
        }
        // As a cradle holds her: `src/marlin.rs` draws her on the water.
        Class::Marlin => {
            for solid in marlin::hung(look.paint as usize) {
                part(solid, middle, 0.0, "marlin");
            }
        }
        Class::Pike => {
            for solid in pike(fits, look) {
                part(solid, middle, 0.0, "sub");
            }
            part("sub_prop", vec3(-17.2, 0.0, 0.4), 1.0, "sub");
        }
        Class::Grampus => {
            let coats = [
                GRAMPUS_PAINT[look.paint as usize],
                GRAMPUS_TRIM[look.trim as usize],
            ];
            for solid in GRAMPUS.into_iter().chain(coats) {
                part(solid, middle, 0.0, "grampus");
            }
            for side in [-1.0, 1.0] {
                part("grampus_screw", vec3(-168.0, side * 45.0, -4.0), side, "grampus");
            }
        }
    }
}
