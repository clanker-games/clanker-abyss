//! The water's surface: its waves, the land that stands out of it, and how a
//! frame is put together when the eye is over the water or under it.
//!
//! A scene of the engine has one haze and no clear water, so an eye over the
//! sea is three scenes, one over the other: [`sky`], far off, with the crater's
//! rim and the open sea; the water below, near, seen through the surface; and
//! what is over the water, with the waves. The waves are drawn as facets of
//! low-poly water: a few by the boat, where one looks straight down into clear
//! water, and more the flatter one looks at them, until they are all there is.
//! From under the water it is one scene, and the waves are its ceiling.
//!
//! The waves are one pattern [`TILE`] units a side that repeats and drifts, so
//! [`swell`] is the height of the water anywhere and at any step, the same on
//! every machine: a boat rides it. `assets/surface.mesh` is written from it by
//! `cargo run -q --release --example seabed`.

use std::f32::consts::TAU;
use std::fmt::Write as _;
use std::sync::OnceLock;

use engine::assets::Piece;
use engine::prelude::*;

use crate::heights::{CAY, LIGHT_ISLE, from_shore};
use crate::{night, pieces, rim};
use crate::water::Hides;
use crate::seabed::{CELL, COLUMNS, DEEPEST, EAST, ROWS, SOUTH, corner_height, floor_height, mixed, sea};

/// The side of the pattern of the waves, and its cells a side.
pub const TILE: f32 = 192.0;
const TILE_CELLS: i32 = 12;

/// The way the pattern drifts, in units a second.
const DRIFT: Vec2 = vec2(7.0, 4.0);

/// The waves of the pattern: whole waves across it along x and y, the height
/// of each, and where it starts, in turns.
const WAVES: [(f32, f32, f32, f32); 4] = [
    (1.0, 0.0, 1.3, 0.0),
    (1.0, 2.0, 0.8, 0.3),
    (-2.0, 1.0, 0.6, 0.6),
    (3.0, 1.0, 0.35, 0.1),
];

/// How far the pattern has drifted by a step, within one tile.
fn drifted(tick: u32) -> Vec2 {
    // Both ways come back to the start together, every 192 seconds.
    let at = (tick % (192 * 60)) as f32 / 60.0;
    DRIFT * at
}

/// The pattern's height at a place of it.
fn pattern(at: Vec2) -> f32 {
    WAVES.iter().fold(0.0, |height, &(across, down, high, start)| {
        let turns = (at.x * across + at.y * down) / TILE + start;
        height + trig::sin(turns.rem_euclid(1.0) * TAU) * high
    })
}

/// The water's height over a place at a step of the game: a unit or three
/// from 0. For show: a boat's rules keep it at 0.
pub fn swell(at: Vec2, tick: u32) -> f32 {
    pattern(at - drifted(tick))
}

/// How a floating thing `long` units from end to end, facing `heading`, lies
/// on the waves: its lift, and its turn from level.
pub fn riding(at: Vec2, heading: f32, long: f32, tick: u32) -> (f32, Turn3) {
    riding_by(at, heading, long, tick, 1.0)
}

/// [`riding`] for one the swell has only a `share` of a hold on, from 0 to 1, as
/// one that comes up into it or goes down out of it.
pub fn riding_by(at: Vec2, heading: f32, long: f32, tick: u32, share: f32) -> (f32, Turn3) {
    let (sin, cos) = trig::sin_cos(heading);
    let (ahead, aside) = (vec2(cos, sin) * (long * 0.5), vec2(-sin, cos) * (long * 0.2));
    let height = |off: Vec2| swell(at + off, tick);
    let (bow, stern) = (height(ahead), height(ahead * -1.0));
    let (left, right) = (height(aside * -1.0), height(aside));
    let lift = (bow + stern + left + right) * 0.25 * share;
    let pitch = trig::atan2(stern - bow, long);
    let roll = trig::atan2(right - left, long * 0.4);
    let turn = Turn3::about(vec3(-sin, cos, 0.0), pitch * 0.8 * share)
        * Turn3::about(vec3(cos, sin, 0.0), roll * 0.6 * share);
    (lift, turn)
}

// The day.

/// The steps from one dawn to the next: 24 minutes.
pub const DAY: u32 = 24 * 60 * 60;

/// How light the day is at a step of the game, from 0 to 1, and how red the
/// sky is, from 0 to 1. A game starts in the morning; the night is a fifth of
/// the day.
pub fn daylight(tick: u32) -> (f32, f32) {
    let at = (tick % DAY) as f32 / DAY as f32;
    let ramp = |from: f32, to: f32| ((at - from) / (to - from)).clamp(0.0, 1.0);
    let light = 1.0 - ramp(0.62, 0.70) + ramp(0.90, 0.97);
    let hump = |middle: f32, wide: f32| (1.0 - (at - middle).abs() / wide).max(0.0);
    (light, hump(0.645, 0.06).max(hump(0.945, 0.04)))
}

/// `a` with `share` of `b` in it.
pub fn mix(a: Color, b: Color, share: f32) -> Color {
    let share = share.clamp(0.0, 1.0);
    let part = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * share + 0.5) as u8;
    Color::rgb(part(a.r, b.r), part(a.g, b.g), part(a.b, b.b))
}

/// The colors of the sky and of the open sea at a step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    pub top: Color,
    pub horizon: Color,
    /// The sea far off, and the water looked down into.
    pub sea: Color,
    pub water: Color,
    /// How light it is, from 0 to 1.
    pub light: f32,
}

pub fn sky_at(tick: u32) -> Sky {
    let (light, red) = daylight(tick);
    let by_day = |night: Color, day: Color, dusk: Color| mix(mix(night, day, light), dusk, red);
    Sky {
        top: by_day(Color::rgb(10, 16, 44), Color::rgb(66, 146, 222), Color::rgb(74, 78, 150)),
        horizon: by_day(
            Color::rgb(34, 54, 92),
            Color::rgb(206, 234, 240),
            Color::rgb(248, 176, 128),
        ),
        sea: by_day(Color::rgb(14, 36, 66), Color::rgb(36, 128, 168), Color::rgb(92, 96, 140)),
        water: by_day(Color::rgb(8, 34, 58), Color::rgb(20, 112, 150), Color::rgb(40, 84, 122)),
        light,
    }
}

// The mesh file.

/// The shares of the pattern's facets that each of its meshes has, few to all: so
/// many that a tile that goes on to the next as one rides by is not seen to jump.
const SHARES: [i32; 18] = [7, 10, 13, 16, 19, 22, 25, 29, 33, 37, 41, 46, 52, 58, 65, 73, 85, 100];
const SWELLS: [&str; SHARES.len()] = [
    "swell_0", "swell_1", "swell_2", "swell_3", "swell_4", "swell_5", "swell_6", "swell_7", "swell_8",
    "swell_9", "swell_10", "swell_11", "swell_12", "swell_13", "swell_14", "swell_15", "swell_16", "swell_17",
];
/// The share seen at a look as flat as each of these steps of [`level`], and between
/// two of them what lies between.
const BY_LOOK: [f32; 7] = [7.0, 13.0, 19.0, 25.0, 46.0, 72.0, 100.0];

/// The cells of the sea's land a side of one solid of the land over water.
pub const ISLE_CELLS: i32 = 6;

/// A corner of a solid being written, to hundredths of a unit.
pub(crate) type Corner = (i32, i32, i32);

/// The text of one solid, from its faces: each corner once.
pub(crate) fn solid_text(name: &str, faces: &[([Corner; 3], String)]) -> String {
    let mut text = format!("\nsolid {name}\n");
    let mut named: Vec<Corner> = Vec::new();
    let mut rows = String::new();
    for (corners, key) in faces {
        rows.push_str("triangle");
        for corner in corners {
            let index = named.iter().position(|known| known == corner).unwrap_or_else(|| {
                named.push(*corner);
                let (x, y, z) = *corner;
                let part = |v: i32| f64::from(v) / 100.0;
                let _ = writeln!(text, "corner c{} {} {} {}", named.len() - 1, part(x), part(y), part(z));
                named.len() - 1
            });
            let _ = write!(rows, " c{index}");
        }
        let _ = writeln!(rows, " {key}");
    }
    text + &rows
}

/// The key of a facet of the water, seen from below or from above, a little
/// lighter or darker by its tone, from -4 to 4.
fn tone_key(below: bool, tone: i32) -> String {
    if below {
        format!("7 nudge 8 {}", tone * 2 + 12)
    } else {
        format!("5 nudge 24 {}", tone * 2 + 4)
    }
}

/// `surface.mesh`: the pattern of the waves from above, at each share of its
/// facets, and from below; and the land that stands out of the water, cut off
/// at it, as solids `isle_COLUMN_ROW`.
pub fn surface_mesh() -> String {
    let mut text = String::from(
        "# The water's surface and the land over it, written by\n\
         # `cargo run -q --release --example seabed` from `abyss::surface::surface_mesh`.\n\
         # A test fails when this file is not that.\n",
    );
    let side = TILE / TILE_CELLS as f32;
    let corner = |i: i32, j: i32| {
        let (wi, wj) = (i.rem_euclid(TILE_CELLS), j.rem_euclid(TILE_CELLS));
        let nudge = |salt: u32| (mixed(wi, wj, salt) % 100) as f32 / 100.0 - 0.5;
        let at = vec2(i as f32 + nudge(401) * 0.7, j as f32 + nudge(402) * 0.7) * side;
        let hundredths = |v: f32| (v * 100.0).round() as i32;
        (hundredths(at.x), hundredths(at.y), hundredths(pattern(at)))
    };
    // A facet of a pattern of few is small and drawn out: a glint on clear
    // water. One of a pattern of many is whole, and meets those beside it.
    let glint = |corners: [Corner; 3], share: i32| {
        if share > 28 {
            return corners;
        }
        // It widens faster toward the whole ones, so none grows at a jump.
        let more = (share - 19).max(0) as f32;
        let (long, wide) = (0.4 + share as f32 * 0.019 + more * 0.008, 0.1 + share as f32 * 0.023 + more * 0.022);
        let mid = |of: &dyn Fn(Corner) -> i32| corners.iter().map(|c| of(*c)).sum::<i32>() / 3;
        let (mx, my, mz) = (mid(&|c| c.0), mid(&|c| c.1), mid(&|c| c.2));
        corners.map(|(x, y, z)| {
            // Along the crests, which lie across the drift.
            let (dx, dy) = ((x - mx) as f32, (y - my) as f32);
            let (across, along) = (dx * 0.8 + dy * 0.6, dy * 0.8 - dx * 0.6);
            let (across, along) = (across * wide, along * long);
            let x = mx + (across * 0.8 - along * 0.6) as i32;
            let y = my + (across * 0.6 + along * 0.8) as i32;
            (x, y, mz + ((z - mz) as f32 * wide) as i32)
        })
    };
    let facets = |share: i32, below: bool| {
        let mut faces = Vec::new();
        for j in 0..TILE_CELLS {
            for i in 0..TILE_CELLS {
                let (a, b, c, d) = (corner(i, j), corner(i + 1, j), corner(i, j + 1), corner(i + 1, j + 1));
                let pair = if (i + j) % 2 == 0 { [[a, b, d], [a, d, c]] } else { [[a, b, c], [b, d, c]] };
                for (half, corners) in pair.into_iter().enumerate() {
                    let salt = 410 + half as u32;
                    if (mixed(i, j, salt) % 100) as i32 >= share {
                        continue;
                    }
                    let tone = (mixed(i, j, salt + 10) % 9) as i32 - 4;
                    let key = if !below && mixed(i, j, salt + 20) % 100 < 5 {
                        "7 nudge 12 -4".to_string()
                    } else {
                        tone_key(below, tone)
                    };
                    faces.push((glint(corners, share), key));
                }
            }
        }
        faces
    };
    for (name, share) in SWELLS.into_iter().zip(SHARES) {
        text.push_str(&solid_text(name, &facets(share, false)));
    }
    text.push_str(&solid_text("swell_under", &facets(100, true)));
    // The same waves cut twice as coarse, for the water far off.
    for (name, below) in [("swell_far", false), ("swell_under_far", true)] {
        let mut faces = Vec::new();
        for j in (0..TILE_CELLS).step_by(2) {
            for i in (0..TILE_CELLS).step_by(2) {
                let (a, b, c, d) = (corner(i, j), corner(i + 2, j), corner(i, j + 2), corner(i + 2, j + 2));
                let last = TILE_CELLS - 2;
                // Where a side lies on the tile's edge: the corner in its middle.
                let (over, under) = ((j == 0).then(|| corner(i + 1, j)), (j == last).then(|| corner(i + 1, j + 2)));
                let (left, right) = ((i == 0).then(|| corner(i, j + 1)), (i == last).then(|| corner(i + 2, j + 1)));
                let halves = [([a, b, d], [over, right]), ([d, c, a], [under, left])];
                for (half, (corners, middles)) in halves.into_iter().enumerate() {
                    let tone = (mixed(i, j, 420 + half as u32) % 9) as i32 - 4;
                    // From above it lies on the sea far off, which shows no gap.
                    let middles = if below { middles } else { [None; 2] };
                    faces.extend(edged(corners, middles).into_iter().map(|face| (face, tone_key(below, tone))));
                }
            }
        }
        text.push_str(&solid_text(name, &faces));
    }

    for (index, name) in CLOUDS.into_iter().enumerate() {
        text.push_str(&solid_text(name, &cloud(index as i32)));
    }

    for (index, name) in SMOKE.into_iter().enumerate() {
        text.push_str(&solid_text(name, &wisp(index as i32)));
    }

    for (name, faces) in [("moon", moon()), ("glint", glint_of_light()), ("spark", spark())] {
        text.push_str(&solid_text(name, &faces));
    }

    let across = COLUMNS + 1;
    let heights: Vec<i32> = (0..across * (ROWS + 1))
        .map(|n| corner_height(n % across, n / across))
        .collect();
    let height = |i: i32, j: i32| heights[(j * across + i) as usize];
    for row in 0..ROWS / ISLE_CELLS {
        for column in 0..COLUMNS / ISLE_CELLS {
            let (ci, cj) = (column * ISLE_CELLS, row * ISLE_CELLS);
            let mut faces = Vec::new();
            let mut foam = Vec::new();
            for (j, i) in (cj..cj + ISLE_CELLS).flat_map(|j| (ci..ci + ISLE_CELLS).map(move |i| (j, i))) {
                let at = |di: i32, dj: i32| {
                    let (i, j) = (i + di, j + dj);
                    let place = vec2((i * CELL) as f32, (j * CELL) as f32);
                    let up = (rim::lifted(height(i, j), place) * 100.0).round() as i32;
                    ((i - ci) * CELL * 100, (j - cj) * CELL * 100, up)
                };
                let (a, b, c, d) = (at(0, 0), at(1, 0), at(0, 1), at(1, 1));
                // Nobody sees the land well behind the crater's crest.
                let place = |v: i32| f64::from(v) * f64::from(CELL);
                if a.2.max(b.2).max(c.2).max(d.2) <= 0 || from_shore(place(i), place(j)) < -130.0 {
                    continue;
                }
                let corner = vec2((ci * CELL) as f32, (cj * CELL) as f32);
                // How steep the land is, the same from each side of an edge.
                let steep = |at: Vec2| {
                    let rises = |dx: f32, dy: f32| floor_height(at.x + dx, at.y + dy) - floor_height(at.x - dx, at.y - dy);
                    vec2(rises(12.0, 0.0), rises(0.0, 12.0)).length() / 24.0
                };
                for (half, corners) in [[a, b, d], [a, d, c]].into_iter().enumerate() {
                    if corners.iter().any(|c| c.2 < 0) && corners.iter().any(|c| c.2 > 0) {
                        foam.extend(surf(corners, mixed(i, j, 448 + half as u32)));
                    }
                    for shape in over_water(corners) {
                        let shape = shape.map(|(x, y, z)| vec3(x as f32, y as f32, z as f32) * 0.01 + corner.at_height(0.0));
                        for (part, key) in rim::land_parts(shape, &steep, mixed(i, j, 446 + half as u32)) {
                            let part = part.map(|at| rim::corner(at - corner.at_height(0.0)));
                            if !flat(&part) {
                                faces.push((part, key));
                            }
                        }
                    }
                }
            }
            if !foam.is_empty() {
                text.push_str(&solid_text(&format!("surf_{column}_{row}"), &foam));
            }
            if !faces.is_empty() {
                text.push_str(&solid_text(&format!("isle_{column}_{row}"), &faces));
            }
        }
    }
    text
}

/// A triangle of the coarse waves with the corners the fine ones have in the middle
/// of its first side and its second, where those lie on a tile's edge: a tile of
/// either kind beside it then has the same edge, and no dark shows between them.
fn edged([p, q, r]: [Corner; 3], middles: [Option<Corner>; 2]) -> Vec<[Corner; 3]> {
    match middles {
        [None, None] => vec![[p, q, r]],
        [Some(m), None] => vec![[p, m, r], [m, q, r]],
        [None, Some(n)] => vec![[p, q, n], [p, n, r]],
        [Some(m), Some(n)] => vec![[m, q, n], [m, n, r], [m, r, p]],
    }
}

/// The solid of the old camp.
pub(crate) const CAMP: &str = "cay_camp";

type Stood = (&'static str, f32, f32, f32, f32);

/// What stands on the sand cay, each its solid, its place off [`CAY`], its
/// heading and its size. `shore::things` is what of it stops a walker.
const ON_THE_CAY: [Stood; 5] = [
    (CAMP, -2.0, -8.0, 0.4, 1.0),
    ("cay_palm", -14.0, -26.0, -2.2, 1.0),
    ("cay_palm", 17.0, 4.0, 0.5, 0.86),
    ("cay_palm", -24.0, 10.0, 2.6, 0.7),
    ("cay_palm", -18.0, -20.0, 1.9, 0.58),
];

/// The solids of the second reef's isle: the keeper's hut and the old lighthouse.
pub(crate) const HUT: &str = "keeper_hut";
pub(crate) const LIGHTHOUSE: &str = "lighthouse";

/// What stands on the isle of the atoll, each its place off [`LIGHT_ISLE`].
const ON_THE_ISLE: [Stood; 6] = [
    (LIGHTHOUSE, -26.0, -20.0, 0.9, 1.0),
    (HUT, 14.0, 20.0, 0.5, 1.0),
    ("cay_palm", 22.0, -18.0, -0.4, 1.0),
    ("cay_palm", 30.0, -10.0, 0.6, 0.72),
    ("cay_palm", -20.0, 24.0, 2.4, 0.9),
    ("cay_palm", -4.0, 40.0, 1.4, 0.62),
];

/// The isles one can walk on.
pub(crate) const ISLES: [Vec2; 2] = [CAY, LIGHT_ISLE];

/// What stands on the isles: each its solid, where, its heading and its size.
pub(crate) fn stood() -> &'static [(&'static str, Vec3, f32, f32)] {
    static STOOD: OnceLock<Vec<(&'static str, Vec3, f32, f32)>> = OnceLock::new();
    STOOD.get_or_init(|| {
        let of = |isle: Vec2, all: &'static [Stood]| {
            all.iter().map(move |&(name, x, y, heading, size)| {
                let at = isle + vec2(x, y);
                (name, at.at_height(floor_height(at.x, at.y)), heading, size)
            })
        };
        of(CAY, &ON_THE_CAY).chain(of(LIGHT_ISLE, &ON_THE_ISLE)).collect()
    })
}

/// How high the lighthouse's lamp is over its foot.
const LAMP_AT: f32 = 103.0;

/// How strongly the lighthouse shines at a step, 0 to 1: a long flash and a short one
/// every seven seconds, for whoever looks for the second reef.
pub(crate) fn flashes(tick: u32) -> f32 {
    let at = (tick % 420) as f32 / 60.0;
    let flash = |from: f32, long: f32| (1.0 - ((at - from - long * 0.5).abs() / (long * 0.5)).powi(4)).max(0.0);
    flash(0.3, 1.5).max(flash(2.4, 0.7))
}

/// The lighthouse for the scene of an eye over the water, near or far.
fn draw_lighthouse(d: &mut DrawList, eye: Vec3, tick: u32) {
    let Some(&(_, at, heading, size)) = stood().iter().find(|stood| stood.0 == LIGHTHOUSE) else {
        return;
    };
    let shine = flashes(tick);
    let lamp = if shine > 0.05 { "lighthouse_lamp" } else { "lighthouse_lamp_dark" };
    for name in [LIGHTHOUSE, "lighthouse_top", lamp] {
        pieces::solid(d, name, at, shine).turn(heading).scale(size).no_shadow().tag("lighthouse", 0);
    }
    // From far off the lamp is less than a point of the picture, and its glare is what
    // one sees, most of all by night.
    let lamp = at + vec3(0.0, 0.0, LAMP_AT * size);
    let glare = ((lamp - eye).length() - 700.0).max(0.0) * crate::ways::mix(0.012, 0.005, daylight(tick).0) * shine;
    if glare > 0.5 {
        d.solid("blast_core", lamp).scale(glare).no_shadow().shine(shine).tag("lighthouse", 1);
    }
}

/// The clouds' solids.
const CLOUDS: [&str; 3] = ["cloud_0", "cloud_1", "cloud_2"];

/// The lumps of a vent's smoke, `shoals::draw_smoke`'s.
pub const SMOKE: [&str; 4] = ["smoke_0", "smoke_1", "smoke_2", "smoke_3"];

/// One lump of smoke: a ragged disc 1 across that is turned to the eye, so
/// that it has an edge and one tone, as smoke has, and no facets of a stone.
fn wisp(index: i32) -> Vec<([Corner; 3], String)> {
    const POINTS: i32 = 11;
    let point = |n: i32| {
        let n = n % POINTS;
        let (sin, cos) = trig::sin_cos(n as f32 / POINTS as f32 * TAU);
        let out = 40.0 + (mixed(n, index, 440) % 17) as f32;
        (0, (cos * out).round() as i32, (sin * out).round() as i32)
    };
    let key = ["K nudge 6 0", "L nudge 4 -3", "L nudge 4 0", "K nudge 6 4"][index as usize % 4];
    (0..POINTS)
        .map(|n| ([(4, 0, 0), point(n), point(n + 1)], key.to_string()))
        .collect()
}

/// The moon: a disc 2 across that is turned to the eye, with its dark seas.
fn moon() -> Vec<([Corner; 3], String)> {
    const POINTS: i32 = 16;
    let ring = |out: f32, n: i32| {
        let (sin, cos) = trig::sin_cos((n % POINTS) as f32 / POINTS as f32 * TAU);
        (0, (cos * out).round() as i32, (sin * out).round() as i32)
    };
    let mut faces = Vec::new();
    for n in 0..POINTS {
        let seas = |level: i32| if mixed(n / 2, level, 445).is_multiple_of(3) { "O nudge 0 34" } else { "8" };
        faces.push(([(0, 0, 0), ring(48.0, n), ring(48.0, n + 1)], seas(0).to_string()));
        for corners in [[ring(48.0, n), ring(100.0, n), ring(100.0, n + 1)], [ring(48.0, n), ring(100.0, n + 1), ring(48.0, n + 1)]] {
            faces.push((corners, seas(1).to_string()));
        }
    }
    faces
}

/// A scrap of light on the water: a flat sliver 2 long.
fn glint_of_light() -> Vec<([Corner; 3], String)> {
    let (left, right, near, far) = ((-100, 0, 0), (100, 0, 0), (10, 20, 0), (-14, -18, 0));
    vec![([left, right, near], "8".to_string()), ([left, far, right], "8".to_string())]
}

/// A spark of small life in the water, 2 across.
fn spark() -> Vec<([Corner; 3], String)> {
    let round = [(100, 0, 0), (0, 100, 0), (-100, 0, 0), (0, -100, 0)];
    (0..4)
        .flat_map(|n| [(0, 0, 100), (0, 0, -100)].map(|tip| ([round[n], round[(n + 1) % 4], tip], "6".to_string())))
        .collect()
}

/// The faces of a cloud: a few round lumps with flat undersides, about 700
/// units long, drawn far off.
fn cloud(index: i32) -> Vec<([Corner; 3], String)> {
    let mut faces = Vec::new();
    let lumps = 4 + index;
    for lump in 0..lumps {
        let draw = |n: i32| (mixed(index, lump * 8 + n, 440) % 1000) as f32 / 1000.0;
        let along = (lump as f32 + 0.5) / lumps as f32 - 0.5;
        let middle = vec3(along * 620.0, (draw(0) - 0.5) * 150.0, 0.0);
        let wide = (1.0 - along * along * 2.4) * (110.0 + 80.0 * draw(1));
        let ring = |level: usize, n: usize| -> Corner {
            let (out, up) = [(0.92, 0.0), (1.0, 0.26), (0.66, 0.62), (0.0, 0.8)][level];
            let turn = Vec2::from_angle(((n % 7) as f32 + draw(2) + level as f32 * 0.5) / 7.0 * TAU - TAU * 0.5);
            let at = middle + (turn * (wide * out)).at_height(wide * up);
            let hundredths = |v: f32| (v * 100.0).round() as i32;
            (hundredths(at.x), hundredths(at.y), hundredths(at.z))
        };
        for n in 0..7 {
            for level in 0..2 {
                let (a, b) = (ring(level, n), ring(level, n + 1));
                let (c, e) = (ring(level + 1, n), ring(level + 1, n + 1));
                faces.push(([a, b, c], "8".to_string()));
                faces.push(([b, e, c], "8".to_string()));
            }
            faces.push(([ring(2, n), ring(2, n + 1), ring(3, 0)], "8".to_string()));
            if n > 0 && n < 6 {
                faces.push(([ring(0, 0), ring(0, n), ring(0, n + 1)], "8 nudge 0 -8".to_string()));
            }
        }
    }
    faces
}

/// The foam where a triangle of the land goes under the water: a strip along the line
/// it does so at, wide here and narrow there, and none in some places.
fn surf(corners: [Corner; 3], draw: u32) -> Vec<([Corner; 3], String)> {
    if draw % 100 < 12 {
        return Vec::new();
    }
    let of = |c: Corner| vec3(c.0 as f32, c.1 as f32, c.2 as f32);
    let mut line = Vec::new();
    for n in 0..3 {
        let (a, b) = (of(corners[n]), of(corners[(n + 1) % 3]));
        if (a.z > 0.0) != (b.z > 0.0) {
            line.push((a + (b - a) * (a.z / (a.z - b.z))).ground());
        }
    }
    let (&[from, to], Some(low)) = (&line[..], corners.into_iter().min_by_key(|c| c.2)) else {
        return Vec::new();
    };
    let along = (to - from).normalized();
    let mut out = vec2(-along.y, along.x);
    if out.dot(of(low).ground() - from) < 0.0 {
        out *= -1.0;
    }
    let place = |at: Vec2, off: f32| {
        let at = at + out * (off * 100.0);
        (at.x.round() as i32, at.y.round() as i32, 0)
    };
    let (near, wide) = (-2.5, 2.0 + (draw / 100 % 40) as f32 * 0.1);
    let [a, b, c, d] = [place(from, near), place(to, near), place(from, wide), place(to, wide)];
    [[a, b, d], [a, d, c]].into_iter().filter(|face| !flat(face)).map(|face| (face, "8".to_string())).collect()
}

/// Whether a face has no area: its corners lie on one line.
fn flat(face: &[Corner; 3]) -> bool {
    let [a, b, c] = face.map(|(x, y, z)| [i64::from(x), i64::from(y), i64::from(z)]);
    let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
    u[1] * v[2] == u[2] * v[1] && u[2] * v[0] == u[0] * v[2] && u[0] * v[1] == u[1] * v[0]
}

/// The part of a triangle over height 0, as triangles.
fn over_water(corners: [Corner; 3]) -> Vec<[Corner; 3]> {
    let mut kept: Vec<Corner> = Vec::new();
    for n in 0..3 {
        let (a, b) = (corners[n], corners[(n + 1) % 3]);
        if a.2 >= 0 {
            kept.push(a);
        }
        if (a.2 > 0 && b.2 < 0) || (a.2 < 0 && b.2 > 0) {
            // From the end over the water, so two triangles agree on the place.
            let (over, under) = if a.2 > 0 { (a, b) } else { (b, a) };
            let part = |o: i32, u: i32| {
                o + ((i64::from(u - o) * i64::from(over.2)) / i64::from(over.2 - under.2)) as i32
            };
            kept.push((part(over.0, under.0), part(over.1, under.1), 0));
        }
    }
    (2..kept.len())
        .map(|n| [kept[0], kept[n - 1], kept[n]])
        .filter(|face| !flat(face) && face.iter().any(|corner| corner.2 > 0))
        .collect()
}

// Drawing.

/// The solids of the land over the water, each with its place.
fn isles() -> &'static [(&'static str, Vec3)] {
    static ISLES: OnceLock<Vec<(&'static str, Vec3)>> = OnceLock::new();
    ISLES.get_or_init(|| crate::seabed::named_pieces("isle_", ISLE_CELLS))
}

/// The solids of the foam along the shores, each with its place.
fn surfs() -> &'static [(&'static str, Vec3)] {
    static SURFS: OnceLock<Vec<(&'static str, Vec3)>> = OnceLock::new();
    SURFS.get_or_init(|| crate::seabed::named_pieces("surf_", ISLE_CELLS))
}

/// The pieces of the sea's land with a part over the water: what is seen of
/// the land from far.
fn shores() -> &'static [Piece<'static>] {
    static SHORES: OnceLock<Vec<Piece<'static>>> = OnceLock::new();
    SHORES.get_or_init(|| {
        let span = sea().piece_cells();
        (sea().pieces())
            .filter(|piece| {
                (0..=piece.cells.1).any(|j| {
                    (0..=piece.cells.0).any(|i| {
                        let (i, j) = (piece.column * span + i, piece.row * span + j);
                        sea().height(i, j).is_some_and(|height| height > 0)
                    })
                })
            })
            .collect()
    })
}

/// Whether none of a piece of the sea's land is under the water: an eye over it is
/// shown that by [`sky`] and [`draw_over`] alone.
pub(crate) fn dry(piece: &Piece) -> bool {
    static DRY: OnceLock<Vec<u32>> = OnceLock::new();
    let all = DRY.get_or_init(|| {
        let span = sea().piece_cells();
        let over = |piece: &Piece| {
            let heights = |j: u32| (0..=piece.cells.0).map(move |i| (piece.column * span + i, piece.row * span + j));
            (0..=piece.cells.1).flat_map(heights).all(|(i, j)| sea().height(i, j).is_none_or(|height| height >= 0))
        };
        sea().pieces().filter(over).map(|piece| piece.index).collect()
    });
    all.binary_search(&piece.index).is_ok()
}

/// How far from the eye, along the ground, every facet of the water shows and
/// how far the waves are drawn at all; past it the sea is flat.
const WAVES_WHOLE: f32 = 430.0;
const WAVES_REACH: f32 = 760.0;

/// How far under the surface is looked down into from over it.
pub const SEEN_BELOW: f32 = 600.0;

/// How near an isle what stands on it is drawn with the water round the eye, and not
/// with what is far.
const NEAR_ISLE: f32 = SEEN_BELOW + 400.0;

/// What is far from an eye over the water: the sky, the crater's rim and the
/// open sea, a scene of its own.
pub fn sky(d: &mut DrawList, camera: Camera3, eye: Vec3, sky: &Sky, light: Vec3, tint: (Color, Color), tick: u32) {
    d.clear(sky.horizon);
    d.scene(camera)
        .light(light)
        .soft()
        .tint(tint.0, tint.1)
        .haze(sky.horizon, 500.0, 6400.0)
        .sky(sky.top, sky.horizon);
    d.block(vec3(EAST / 2.0, SOUTH / 2.0, -4.0), vec3(EAST * 3.0, EAST * 3.0, 4.0), sky.sea)
        .no_shadow()
        .tag("open_sea", 0);
    for piece in shores() {
        let side = 240.0;
        let far = (piece.at + vec3(side / 2.0, side / 2.0, 0.0) - eye).ground().length();
        let name = if far < 900.0 { piece.name } else { piece.coarse[usize::from(far > 1800.0)] };
        d.solid(name, piece.at).no_shadow().tag("shore", piece.index);
    }
    rim::draw_rim(d, eye, tick, rim::Part::Far, &camera, &|at| near_land(at, eye));
    // Near by it is of the scene before this one.
    if (LIGHT_ISLE - eye.ground()).length() >= NEAR_ISLE {
        draw_lighthouse(d, eye, tick);
    }
    for n in 0..11 {
        let draw = |salt: i32| (mixed(n, salt, 450) % 1000) as f32 / 1000.0;
        // Each creeps round the sky, all the way in some hours.
        let round = (draw(0) + (tick % (DAY * 9)) as f32 / (DAY * 9) as f32).fract();
        let turn = Vec2::from_angle((round - 0.5) * TAU);
        let far = 3300.0 + draw(1) * 1500.0;
        let at = eye + (turn * far).at_height(420.0 + draw(2) * 900.0);
        d.solid(CLOUDS[n as usize % CLOUDS.len()], at)
            .scale(0.8 + draw(3) * 1.1)
            .turn((round - 0.5) * TAU + 1.3 + draw(4) * 0.6)
            .no_shadow()
            .tag("cloud", n as u32);
    }
    if sky.light < 0.5 {
        for star in 0..70 {
            let turn = Vec2::from_angle(((mixed(star, 0, 430) % 1000) as f32 / 1000.0 - 0.5) * TAU);
            let up = (mixed(star, 1, 430) % 100) as f32 / 100.0;
            let at = eye + (turn * (1.0 - up * 0.6)).at_height(0.12 + up * 0.8) * 5000.0;
            let size = 9.0 + (mixed(star, 2, 430) % 14) as f32;
            d.block(at, vec3(size, size, size), Color::rgb(238, 244, 255))
                .no_shadow()
                .shine(1.0 - sky.light * 2.0)
                .tag("star", star as u32);
        }
    }
    night::draw_moon(d, eye, 1.0 - sky.light);
    d.end_scene();
}

/// The dark of deep water under the waves about an eye over them, for the scene of what
/// is seen below: past [`SEEN_BELOW`] all is of one color, so the floor comes out of
/// it and has no edge. It is a well with a bottom, wider than any floor that is drawn,
/// and is seen no farther up than to the waves that hide all, short of the open sea.
pub fn draw_dark(d: &mut DrawList, eye: Vec3, water: Color) {
    let wide = SEEN_BELOW + sea().piece_cells() as f32 * CELL as f32 * 1.5;
    let (top, bottom) = (-eye.z.max(0.0) * (wide / (WAVES_WHOLE * 1.15) - 1.0), -DEEPEST - 40.0);
    let middle = eye.ground().at_height((top + bottom) * 0.5);
    let high = top - bottom;
    let sides = [(wide, 0.0), (-wide, 0.0), (0.0, wide), (0.0, -wide)].map(|(x, y): (f32, f32)| {
        (middle + vec3(x, y, 0.0), vec3(if x == 0.0 { wide * 2.0 } else { 4.0 }, if y == 0.0 { wide * 2.0 } else { 4.0 }, high))
    });
    let under = (eye.ground().at_height(bottom), vec3(wide * 2.0, wide * 2.0, 4.0));
    for (n, (at, size)) in sides.into_iter().chain([under]).enumerate() {
        d.block(at, size, water).no_shadow().tag("deep_water", n as u32);
    }
}

/// Whether the land about a place is of the scene of what is over the water: as far as
/// any of a piece of the floor is drawn in the water's color, or that would show over
/// the land. It goes by the whole square of the land's solids.
fn near_land(at: Vec2, eye: Vec3) -> bool {
    let square = (ISLE_CELLS * CELL) as f32;
    let side = sea().piece_cells() as f32 * CELL as f32;
    let middle = |v: f32| ((v / square).floor() + 0.5) * square;
    let off = vec2(middle(at.x + 0.5), middle(at.y + 0.5)) - eye.ground();
    off.x.abs().max(off.y.abs()) < SEEN_BELOW + square * 0.5 + side
}

/// The waves about an eye over the water, and the land that stands out of it
/// near: for the open scene of what is over the water.
pub fn draw_over(d: &mut DrawList, camera: &Camera3, eye: Vec3, tick: u32) {
    for (index, &(name, at)) in isles().iter().enumerate() {
        if near_land(at.ground(), eye) {
            d.solid(name, at).no_shadow().tag("isle", index as u32);
        }
    }
    // The foam goes up and down the beach as the sea does.
    let wash = trig::sin((tick % 300) as f32 / 300.0 * TAU);
    for (index, &(name, at)) in surfs().iter().enumerate() {
        if near_land(at.ground(), eye) {
            d.solid(name, at + vec3(0.0, 0.0, 1.1 + wash * 0.9)).no_shadow().tag("surf", index as u32);
        }
    }
    rim::draw_rim(d, eye, tick, rim::Part::Near, camera, &|at| near_land(at, eye));
    for (index, &(name, at, heading, size)) in stood().iter().enumerate() {
        if name != LIGHTHOUSE && (at - eye).ground().length() < NEAR_ISLE {
            // Somebody has left a lamp on in the hut.
            pieces::solid(d, name, at, 1.0).turn(heading).scale(size).tag("cay", index as u32);
        }
    }
    if (LIGHT_ISLE - eye.ground()).length() < NEAR_ISLE {
        draw_lighthouse(d, eye, tick);
    }
    let dark = 1.0 - daylight(tick).0;
    night::draw_path(d, eye, tick, dark);
    for (at, far) in tiles(eye, tick, WAVES_REACH) {
        // The flatter the look at the water, the more of it shows.
        // By the moon it is a mirror from nearer than by day.
        let near = (far / (eye.z.max(12.0) * 2.4 + 100.0)).min(far / WAVES_WHOLE * 2.0) * (1.0 + 0.35 * dark);
        let level = level(near);
        let name = if far > WAVES_WHOLE { "swell_far" } else { SWELLS[level] };
        d.solid(name, at).no_shadow().tag("wave", level as u32);
    }
}

/// Which of [`SWELLS`] a tile is drawn as, by how flat the look at it is, `near`.
fn level(near: f32) -> usize {
    let flat = (near * near * 1.7 - 0.5).clamp(0.0, (BY_LOOK.len() - 1) as f32);
    let step = (flat as usize).min(BY_LOOK.len() - 2);
    let share = BY_LOOK[step] + (BY_LOOK[step + 1] - BY_LOOK[step]) * (flat - step as f32);
    SHARES.iter().rposition(|&has| has as f32 <= share).unwrap_or(0)
}

/// The surface over an eye under the water, for its scene: nothing from
/// deeper than the murk shows it.
pub fn draw_under(d: &mut DrawList, eye: Vec3, reach: f32, tick: u32, hides: Hides) {
    if -eye.z > reach {
        return;
    }
    for (at, far) in tiles(eye, tick, reach) {
        if hides(at + vec3(TILE, TILE, 0.0) * 0.5, TILE * 0.75) {
            continue;
        }
        let name = if far > 150.0 { "swell_under_far" } else { "swell_under" };
        d.solid(name, at).no_shadow().tag("wave", 100);
    }
}

/// The places of the pattern's tiles within `reach` of the eye along the
/// ground, each with how far its middle is.
fn tiles(eye: Vec3, tick: u32, reach: f32) -> impl Iterator<Item = (Vec3, f32)> {
    let off = drifted(tick);
    let first = |v: f32, off: f32| ((v - reach - off) / TILE).floor() as i32;
    let last = |v: f32, off: f32| ((v + reach - off) / TILE).floor() as i32;
    let (left, right) = (first(eye.x, off.x), last(eye.x, off.x));
    let (top, bottom) = (first(eye.y, off.y), last(eye.y, off.y));
    (top..=bottom)
        .flat_map(move |j| (left..=right).map(move |i| vec2(i as f32, j as f32) * TILE + off))
        .map(move |at| {
            let middle = at + vec2(TILE, TILE) * 0.5;
            (at.at_height(0.0), (middle - eye.ground()).length())
        })
        .filter(move |&(_, far)| far < reach + TILE)
}
