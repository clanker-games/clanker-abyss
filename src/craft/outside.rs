//! How a sub is drawn from outside: its hull, its paint and trim over it,
//! what is fitted that shows, and its screws.

use std::f32::consts::TAU;

use engine::prelude::*;

use super::fit::{Class, Fits, Fitting};
use super::look::Look;
use crate::{jetski, pieces};

/// What of the large sub is never painted: as many solids as its corners
/// need.
const GRAMPUS: [&str; 6] = [
    "grampus", "grampus_2", "grampus_3", "grampus_4", "grampus_5", "grampus_6",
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

/// A sub's hull at `pos`, turned by `turn`, its screws turned by `prop`
/// 256ths of a turn, its lamps as strong as `shine` says
/// of where each is. The boat draws itself.
pub fn draw(
    d: &mut DrawList,
    fits: &Fits,
    look: &Look,
    (pos, turn): (Vec3, Turn3),
    prop: u32,
    shine: &dyn Fn(Vec3) -> f32,
    tag: u32,
) {
    let mut part = |solid: &'static str, at: Vec3, spin: f32, name: &'static str| {
        let spun = Turn3::about(vec3(1.0, 0.0, 0.0), spin * prop as f32 / 256.0 * TAU);
        pieces::draw_long(d, solid, pos + turn.apply(at), turn * spun, shine, (name, tag));
    };
    let middle = vec3(0.0, 0.0, 0.0);
    match fits.class {
        Class::Tender => {}
        // As a cradle holds her: on the water `src/jetski.rs` draws her.
        Class::Jetski => {
            for solid in ["jetski", jetski::PAINT[look.paint as usize]] {
                part(solid, middle, 0.0, "jetski");
            }
            part("jetski_bars", jetski::BARS, 0.0, "jetski");
        }
        Class::Pike => {
            for solid in ["sub", PIKE_PAINT[look.paint as usize], "sub_pods"] {
                part(solid, middle, 0.0, "sub");
            }
            if fits.has(Fitting::PikePlating) || fits.has(Fitting::PikeRibs) {
                part("sub_plate", middle, 0.0, "sub");
            }
            if fits.has(Fitting::PikeHold) {
                part("sub_hold", middle, 0.0, "sub");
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
