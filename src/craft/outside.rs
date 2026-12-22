//! How a craft is drawn from outside: its hull, its paint and trim over it,
//! and its screws.

use std::f32::consts::TAU;

use engine::prelude::*;

use super::fit::Class;
use super::look::{Look, Paint};

/// What of a kind is never painted: as many solids as its corners need.
const GRAMPUS_PLAIN: [&str; 3] = ["grampus", "grampus_2", "grampus_3"];
const PIKE_PLAIN: [&str; 1] = ["pike"];

/// The painted solids of a kind, `NAME_paint_COLOR`, by [`Paint::ALL`].
const GRAMPUS_PAINT: [&str; 7] = [
    "grampus_paint_yellow",
    "grampus_paint_white",
    "grampus_paint_coral",
    "grampus_paint_green",
    "grampus_paint_violet",
    "grampus_paint_teal",
    "grampus_paint_slate",
];
const GRAMPUS_TRIM: [&str; 7] = [
    "grampus_trim_yellow",
    "grampus_trim_white",
    "grampus_trim_coral",
    "grampus_trim_green",
    "grampus_trim_violet",
    "grampus_trim_teal",
    "grampus_trim_slate",
];
const PIKE_PAINT: [&str; 7] = [
    "pike_paint_yellow",
    "pike_paint_white",
    "pike_paint_coral",
    "pike_paint_green",
    "pike_paint_violet",
    "pike_paint_teal",
    "pike_paint_slate",
];
const PIKE_TRIM: [&str; 7] = [
    "pike_trim_yellow",
    "pike_trim_white",
    "pike_trim_coral",
    "pike_trim_green",
    "pike_trim_violet",
    "pike_trim_teal",
    "pike_trim_slate",
];

/// A paint's color, for what is drawn as blocks: the inside's bands.
pub const fn color(paint: Paint) -> Color {
    match paint {
        Paint::Yellow => Color::hex(0xe3_ad_27),
        Paint::White => Color::hex(0xf2_f0_e6),
        Paint::Coral => Color::hex(0xe8_70_8a),
        Paint::Green => Color::hex(0x3f_90_58),
        Paint::Violet => Color::hex(0x85_44_a0),
        Paint::Teal => Color::hex(0x1f_a7_a0),
        Paint::Slate => Color::hex(0x5f_67_7a),
    }
}

/// A sub's hull at `pos`, turned by `turn`, its screws turned by `prop`
/// 256ths of a turn. The boat draws itself.
pub fn draw(d: &mut DrawList, class: Class, look: &Look, pos: Vec3, turn: Turn3, prop: u32, tag: u32) {
    let (name, plain, paint, trim): (_, &[&str], _, _) = match class {
        Class::Tender => return,
        Class::Pike => ("pike", &PIKE_PLAIN, PIKE_PAINT, PIKE_TRIM),
        Class::Grampus => ("grampus", &GRAMPUS_PLAIN, GRAMPUS_PAINT, GRAMPUS_TRIM),
    };
    let coats = [paint[look.paint as usize], trim[look.trim as usize]];
    for solid in plain.iter().copied().chain(coats) {
        d.solid(solid, pos).orient(turn).tag(name, tag);
    }
    let spin = |way: f32| Turn3::about(vec3(1.0, 0.0, 0.0), way * prop as f32 / 256.0 * TAU);
    if class == Class::Grampus {
        for side in [-1.0, 1.0] {
            d.solid("grampus_screw", pos + turn.apply(vec3(-168.0, side * 45.0, -4.0)))
                .orient(turn * spin(side))
                .no_shadow()
                .tag(name, tag);
        }
    } else {
        d.solid("pike_screw", pos + turn.apply(vec3(-17.4, 0.0, 0.0)))
            .orient(turn * spin(1.0))
            .no_shadow()
            .tag(name, tag);
    }
}
