//! The seabed as the game meets it: its heights, the rock over its tunnels,
//! what stands on it, and what it stops.
//!
//! The shape is [`crate::heights`]'s. This module writes it out as
//! `assets/sea.land` and `assets/caves.mesh`, `cargo run -q --release
//! --example seabed`, and a test fails when either file is not what the
//! functions give. The floor a diver or a sub is stopped by is read from the
//! same land that is drawn, so the two cannot differ.
//!
//! What stands on the floor is [`all_spots`]: plants, coral, rocks and ore,
//! worked once from the shape, the same on every machine.

use std::collections::BTreeMap;
use std::f32::consts::TAU;
use std::fmt::Write as _;
use std::sync::OnceLock;

use engine::assets::{Assets, Land};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::World;
use crate::finds;
use crate::landmarks;
use crate::shoals;
use crate::surface;
use crate::pieces;
use crate::water::{self, Hidden, Hides};
use crate::wreck;
use crate::heights::{Over, corner, from_shore, noise};

pub use crate::heights::{
    BASE_LEVEL, BASE_SITE, BLUE_HOLE, CAY, CELL, CELLS, LAND, LANE, LANE_HALF, START_BOAT, WRECK,
    Zone, corner_height, from_lane, mixed,
};

/// The surface is at height 0. Nothing of the deep swims above [`CEILING`].
pub const CEILING: f32 = -10.0;

/// The deepest the floor lies, about: the share of it a place is at is how
/// deep the place is, for the water's color and for what mining calls.
pub const DEEPEST: f32 = 1080.0;

/// The floor, as the assets hold it.
pub fn sea() -> &'static Land {
    static SEA: OnceLock<&'static Land> = OnceLock::new();
    SEA.get_or_init(|| match Assets::of::<World>() {
        Ok(assets) => match assets.land("sea") {
            Some(land) => land,
            None => panic!("the assets have no land `sea`"),
        },
        Err(errors) => panic!("the assets do not load:\n{errors}"),
    })
}

/// The floor's height under (x, y), as it is drawn. Past the sea's edge it is
/// the edge's.
pub fn floor_height(x: f32, y: f32) -> f32 {
    let most = LAND - 0.01;
    let (x, y) = (x.clamp(0.0, most), y.clamp(0.0, most));
    match sea().height_at(x, y) {
        Some(height) => height,
        None => panic!("the floor has no height at ({x}, {y})"),
    }
}

/// The floor under a place, as a place.
pub fn floor_under(at: Vec2) -> Vec3 {
    at.at_height(floor_height(at.x, at.y))
}

// The rock over the tunnels.

/// How far under the ground the rock's top and underside are tucked where
/// they meet the side of a tunnel, so the ground hides their edge.
const TUCK_TOP: i32 = 1;
const TUCK_UNDER: i32 = 6;

/// The rock over one corner: its underside's height and its top's.
type Sheet = (i32, i32);

/// The rock over the cell (i, j) at its four corners, near, across, down and
/// far, or None where no rock is over it.
fn cell_sheet(at: &dyn Fn(i32, i32) -> (i32, Over), i: i32, j: i32) -> Option<[Sheet; 4]> {
    let corners = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)].map(|(i, j)| at(i, j));
    let rock = corners.iter().any(|(_, over)| matches!(over, Over::Rock { .. }));
    if !rock || corners.iter().any(|(_, over)| *over == Over::Open) {
        return None;
    }
    Some(corners.map(|(floor, over)| match over {
        Over::Rock { under, top } => (under, top),
        _ => (floor - TUCK_UNDER, floor - TUCK_TOP),
    }))
}

/// The rock over every cell that has some, by the cell's place in its rows.
struct Caves {
    /// For each cell, 0 for none or one more than its place in `sheets`.
    cells: Vec<u16>,
    sheets: Vec<[Sheet; 4]>,
}

fn caves() -> &'static Caves {
    static CAVES: OnceLock<Caves> = OnceLock::new();
    CAVES.get_or_init(|| {
        let across = CELLS + 1;
        let corners: Vec<(i32, Over)> = (0..across * across)
            .map(|n| crate::heights::over(n % across, n / across))
            .collect();
        // Beside a tunnel the floor's own height is what the file has.
        let at = |i: i32, j: i32| match corners[(j * across + i) as usize] {
            (_, Over::None) => (sea().height(i as u32, j as u32).unwrap_or(0), Over::None),
            corner => corner,
        };
        let mut caves = Caves {
            cells: vec![0; (CELLS * CELLS) as usize],
            sheets: Vec::new(),
        };
        for j in 0..CELLS {
            for i in 0..CELLS {
                if let Some(sheet) = cell_sheet(&at, i, j) {
                    caves.sheets.push(sheet);
                    caves.cells[(j * CELLS + i) as usize] = caves.sheets.len() as u16;
                }
            }
        }
        caves
    })
}

/// The rock over a place of the sea, a tunnel's roof: the height of its
/// underside and of its top, or None where the water is open to the surface.
pub fn roof(x: f32, y: f32) -> Option<(f32, f32)> {
    if !(0.0..LAND).contains(&x) || !(0.0..LAND).contains(&y) {
        return None;
    }
    let (i, j) = ((x / CELL as f32) as i32, (y / CELL as f32) as i32);
    let caves = caves();
    let sheet = caves.cells[(j * CELLS + i) as usize].checked_sub(1)?;
    let sheet = &caves.sheets[sheet as usize];
    let (fx, fy) = (x / CELL as f32 - i as f32, y / CELL as f32 - j as f32);
    // The land's own cut: from the near corner to the far one.
    let height = |of: &dyn Fn(Sheet) -> i32| {
        let [near, across, down, far] = sheet.map(|s| of(s) as f32);
        if fx >= fy {
            near + (across - near) * fx + (far - across) * fy
        } else {
            near + (far - down) * fx + (down - near) * fy
        }
    };
    Some((height(&|s| s.0), height(&|s| s.1)))
}

/// Whether a place is in a tunnel, under its roof.
pub fn in_cave(at: Vec3) -> bool {
    roof(at.x, at.y).is_some_and(|(under, _)| at.z < under)
}

/// The highest ground at a place, seen from above: the rock over a tunnel, or
/// the floor.
pub fn ground_height(x: f32, y: f32) -> f32 {
    let floor = floor_height(x, y);
    roof(x, y).map_or(floor, |(_, top)| top.max(floor))
}

/// How far a cell's corners may differ before it is rock, and before nothing
/// stands on it.
const STEEP: i32 = 15;

/// The palette key of the ground's cell at (x, y), `low` and `high` its
/// corners' heights: sand, weed or rock by the zone, rock where it is steep.
pub fn ground_key(x: f32, y: f32, low: i32, high: i32, tunnel: bool) -> char {
    let (i, j) = ((x / CELL as f32) as i32, (y / CELL as f32) as i32);
    let depth = -(low + high) / 2;
    let steep = high - low;
    let draw = mixed(i, j, 9) % 100;
    // Patches with winding edges: the places the noise is read at are pushed
    // about by another, or every patch would lie along the grid.
    let (x, y) = (f64::from(x), f64::from(y));
    let push = |salt: u32| noise(x, y, 70.0, salt) * 34.0;
    let (px, py) = (x + push(95), y + push(96));
    let patch = noise(px, py, 120.0, 97);
    let fine = noise(px, py, 60.0, 98);
    if depth < 0 {
        // Out of the water: beach, then grass on what is not cliff.
        return match (steep, depth) {
            (13.., _) => 'N',
            (_, -11..) => 'e',
            _ if draw < 80 => 'h',
            _ => 'g',
        };
    }
    if tunnel {
        return match fine {
            0.42.. => 'M',
            // Never on a wall, which draws a cell out into a long band.
            ..-0.62 if steep <= STEEP => '2',
            _ => 'L',
        };
    }
    let zone = Zone::at(vec2(x as f32, y as f32));
    let rock = match zone {
        Zone::Reef => 'N',
        Zone::Vents => 'L',
        Zone::Trench => 'L',
        Zone::Hollows => 'M',
        _ => 'M',
    };
    if steep > STEEP {
        return match zone {
            Zone::Reef if patch > 0.4 => 'M',
            Zone::Vents if fine > 0.6 && steep < 2 * STEEP => 'p',
            _ => rock,
        };
    }
    match zone {
        Zone::Reef if fine > 0.74 && steep < 7 => 'v',
        Zone::Reef if fine < -0.56 => 'c',
        Zone::Reef if patch > 0.35 => 'N',
        Zone::Reef if patch < -0.45 => 'c',
        Zone::Reef if fine > 0.45 => 'e',
        Zone::Reef => 'd',
        Zone::BlueHole if patch > 0.3 => 'c',
        Zone::BlueHole => 'd',
        Zone::Flats if patch + fine * 0.3 > 0.28 => 'h',
        Zone::Flats if fine > 0.45 => 'e',
        Zone::Flats => 'd',
        Zone::Kelp if patch > 0.2 && fine > 0.3 => 'h',
        Zone::Kelp if patch > 0.2 => 'g',
        Zone::Kelp if fine > 0.4 => 'd',
        Zone::Kelp => 'c',
        Zone::Graveyard if patch > 0.35 => 'b',
        Zone::Graveyard if fine > 0.4 => 'd',
        Zone::Graveyard => 'c',
        Zone::Wall if patch > 0.2 => 'M',
        Zone::Wall if fine > 0.4 => 'c',
        Zone::Wall => 'b',
        Zone::Hollows if patch > 0.35 => '2',
        Zone::Hollows if fine > 0.4 => 'N',
        Zone::Hollows if fine < -0.4 => 'L',
        Zone::Hollows => 'M',
        Zone::Vents if fine > 0.6 => 'p',
        Zone::Vents if patch > 0.1 && fine < -0.3 => 'N',
        Zone::Vents if patch > 0.1 => 'M',
        Zone::Vents if fine < -0.4 => 'b',
        Zone::Vents => 'a',
        Zone::Trench if patch > 0.55 => 'a',
        Zone::Trench if fine > 0.35 => 'N',
        Zone::Trench if fine < -0.45 => 'L',
        Zone::Trench => 'M',
    }
}

fn middle(i: i32, j: i32) -> (f32, f32) {
    let side = CELL as f32;
    ((i as f32 + 0.5) * side, (j as f32 + 0.5) * side)
}

fn span(heights: [i32; 4]) -> (i32, i32) {
    let [a, b, c, d] = heights;
    (a.min(b).min(c).min(d), a.max(b).max(c).max(d))
}

/// The key of the cell (i, j), `at` its corners.
fn cell_key(at: &dyn Fn(i32, i32) -> (i32, Over), i: i32, j: i32) -> char {
    let cell = [at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1)];
    let (low, high) = span(cell.map(|c| c.0));
    let tunnel = cell.iter().any(|c| c.1 != Over::None);
    let (x, y) = middle(i, j);
    ground_key(x, y, low, high, tunnel)
}

/// A key a cell, row by row. A cell alone among others, or at the end of a
/// spike, takes the color most of those beside it have, twice over.
fn floor_keys(at: &dyn Fn(i32, i32) -> (i32, Over)) -> Vec<char> {
    let mut keys: Vec<char> = (0..CELLS * CELLS).map(|n| cell_key(at, n % CELLS, n / CELLS)).collect();
    for _ in 0..3 {
        let was = keys.clone();
        for (n, key) in keys.iter_mut().enumerate() {
            let (i, j) = (n as i32 % CELLS, n as i32 / CELLS);
            let beside: Vec<char> = [(i - 1, j), (i + 1, j), (i, j - 1), (i, j + 1)]
                .into_iter()
                .filter(|(i, j)| (0..CELLS).contains(i) && (0..CELLS).contains(j))
                .map(|(i, j)| was[(j * CELLS + i) as usize])
                .collect();
            let like = |key: char| beside.iter().filter(|other| **other == key).count();
            if like(*key) < 2
                && let Some(most) = beside.iter().copied().max_by_key(|other| like(*other))
                && like(most) > like(*key)
            {
                *key = most;
            }
        }
    }
    keys
}

/// `sea.land`: the floor's heights and a key a cell.
pub fn sea_land() -> String {
    let across = CELLS + 1;
    let corners: Vec<(i32, Over)> = (0..across * across)
        .map(|n| corner(n % across, n / across))
        .collect();
    let at = |i: i32, j: i32| corners[(j * across + i) as usize];
    let mut text = format!(
        "# Abyss Miner's floor, written by `cargo run -q --release --example seabed`\n\
         # from `abyss::seabed::sea_land`. A test fails when this file is not that.\n\
         land sea\ncell {CELL}\npiece 15\nheights {across} {across}\n"
    );
    for j in 0..across {
        for i in 0..across {
            let _ = write!(text, "{}{}", if i > 0 { " " } else { "" }, at(i, j).0);
        }
        text.push('\n');
    }
    text.push_str("keys\n");
    for row in floor_keys(&at).chunks(CELLS as usize) {
        text.extend(row);
        text.push('\n');
    }
    text
}

/// The cells a side of one solid of `trim.mesh`: of the cut corners, and of
/// the layers. A solid has 256 corners at the most.
const TRIM_PIECE: i32 = 6;
const LAYER_PIECE: i32 = 6;

/// How far the trim lies off the ground, so the ground never shows through.
const TRIM_LIFT: f32 = 0.1;

/// How far a cut corner reaches over the edges of its cell onto what has its
/// color already, of a cell, so no line shows between the two.
const TRIM_OVER: f32 = 0.04;

/// `trim.mesh`: what is laid on the floor, thin as paint: the corners of the
/// ground's patches cut off, and the layers of its cliffs. A land has one
/// color a cell, so a patch's edge is a stair of squares; where a cell has the
/// same other color on both sides of a corner, that corner takes it too, half
/// a cell deep, and the stairs of a slanting edge are one straight line. An
/// edge that runs on along the grid winds a little to each side of it. The
/// solids are `trim_COLUMN_ROW` and, the layers, `layer_COLUMN_ROW` of
/// [`TRIM_PIECE`] and [`LAYER_PIECE`] cells a side, each with its origin on the ground at its first corner.
pub fn trim_mesh() -> String {
    let across = CELLS + 1;
    let corners: Vec<(i32, Over)> = (0..across * across)
        .map(|n| corner(n % across, n / across))
        .collect();
    let at = |i: i32, j: i32| corners[(j * across + i) as usize];
    let keys = floor_keys(&at);
    let key = |i: i32, j: i32| {
        let on = (0..CELLS).contains(&i) && (0..CELLS).contains(&j);
        on.then(|| keys[(j * CELLS + i) as usize])
    };
    let mut text = String::from(
        "# The corners of the patches of Abyss Miner's floor, written by\n\
         # `cargo run -q --release --example seabed` from `abyss::seabed::trim_mesh`.\n\
         # A test fails when this file is not that.\n",
    );
    let squares = |size: i32| {
        let pieces = (CELLS + size - 1) / size;
        (0..pieces).flat_map(move |row| (0..pieces).map(move |column| (column, row)))
    };
    let kinds = [("trim", TRIM_PIECE), ("layer", LAYER_PIECE)];
    for (name, size, (column, row)) in kinds.iter().flat_map(|&(name, size)| squares(size).map(move |at| (name, size, at))) {
        let (ci, cj) = (column * size, row * size);
        let mut solid = Trim {
            origin: vec3((ci * CELL) as f32, (cj * CELL) as f32, at(ci, cj).0 as f32),
            places: Vec::new(),
            faces: String::new(),
        };
        for (i, j) in (cj..cj + size).flat_map(|j| (ci..ci + size).map(move |i| (i, j))) {
            let Some(own) = key(i, j) else {
                continue;
            };
            // Nobody comes behind the crater's crest.
            let (x, y) = middle(i, j);
            let shore = from_shore(f64::from(x), f64::from(y));
            if shore < -40.0 {
                continue;
            }
            let by_rim = shore < 420.0;
            let place = |(di, dj): (i32, i32)| {
                let (i, j) = (i + di, j + dj);
                vec3((i * CELL) as f32, (j * CELL) as f32, at(i, j).0 as f32)
            };
            // A cell is two triangles, cut from its first corner to its last.
            let halves = [[(0, 0), (1, 0), (1, 1)], [(0, 0), (1, 1), (0, 1)]].map(|half| half.map(place));
            let (low, high) = span([at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1)].map(|c| c.0));
            if name == "layer" {
                if let (true, Some(dark)) = (high - low > LAYERED && low < 0, darker(own)) {
                    for half in halves {
                        layers(half, by_rim, |band| solid.lay(half, band, 0.12, dark));
                    }
                }
                continue;
            }
            for (right, down) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let beside = key(i + right * 2 - 1, j);
                let other = key(i, j + down * 2 - 1);
                let (Some(taken), true) = (beside, beside == other && beside != Some(own)) else {
                    continue;
                };
                // Places in the cell, 0 to 1 each way: the corner, a little
                // out over the cell's edges, and half way along both.
                let (u, v) = (right as f32, down as f32);
                // Less on a cliff, where a little way out is a long way off.
                let over = TRIM_OVER * (12.0 / (high - low).max(1) as f32).min(1.0);
                let (over_u, over_v) = ((u * 2.0 - 1.0) * over, (v * 2.0 - 1.0) * over);
                let tip = (u + over_u, v + over_v);
                let (one, two) = ((0.5 - over_u, tip.1), (tip.0, 0.5 - over_v));
                let half = (0.25 + u * 0.5, 0.25 + v * 0.5);
                let first = halves[0][0].ground();
                let on = |(u, v): (f32, f32)| first + vec2(u, v) * CELL as f32;
                match (right, down) {
                    (1, 0) => solid.lay(halves[0], &[on(tip), on(one), on(two)], TRIM_LIFT, taken),
                    (0, 1) => solid.lay(halves[1], &[on(tip), on(one), on(two)], TRIM_LIFT, taken),
                    (0, 0) => {
                        solid.lay(halves[0], &[on(tip), on(one), on(half)], TRIM_LIFT, taken);
                        solid.lay(halves[1], &[on(tip), on(half), on(two)], TRIM_LIFT, taken);
                    }
                    _ => {
                        solid.lay(halves[1], &[on(tip), on(one), on(half)], TRIM_LIFT, taken);
                        solid.lay(halves[0], &[on(tip), on(half), on(two)], TRIM_LIFT, taken);
                    }
                }
            }
            let over = TRIM_OVER * (12.0 / (high - low).max(1) as f32).min(1.0);
            // Where three colors meet, the one that has two of the four cells
            // round the corner takes a wedge of each of the others.
            for (right, down) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (across, up) = (right * 2 - 1, down * 2 - 1);
                let (beside, other, far) = (key(i + across, j), key(i, j + up), key(i + across, j + up));
                let (Some(taken), true) = (far, beside != other && beside != Some(own) && other != Some(own)) else {
                    continue;
                };
                let (u, v) = (right as f32, down as f32);
                let tip = (u + across as f32 * over, v + up as f32 * over);
                let (long, short) = if far == beside {
                    ((tip.0, 0.5), (0.25 + u * 0.5, tip.1))
                } else if far == other {
                    ((0.5, tip.1), (tip.0, 0.25 + v * 0.5))
                } else {
                    continue;
                };
                solid.lay_cut(halves, &[tip, long, short], taken);
            }
            // Cliffs have their layers to look at, and nobody is by the rim.
            for side in (0..4).filter(|_| high - low <= STEEP && !by_rim) {
                // What the edge along this side of the cell gives of it to
                // the color beyond.
                let Some((taken, shape)) = winding(&key, (i, j), side) else {
                    continue;
                };
                let shape = shape.map(|(along, deep)| on_side(side, along, if deep > 0.0 { deep } else { -over }));
                solid.lay_cut(halves, &shape, taken);
            }
        }
        if solid.places.is_empty() {
            continue;
        }
        let _ = writeln!(text, "\nsolid {name}_{column}_{row}");
        for (index, place) in solid.places.iter().enumerate() {
            let _ = writeln!(text, "corner c{index} {place}");
        }
        text.push_str(&solid.faces);
    }
    text
}

/// How far an edge that runs along the grid may wind off it, of a cell: under
/// a half, which is where the cut corners across the cell begin.
const WINDS: f32 = 0.42;

/// A place in a cell, 0 to 1 each way, from how far it is along one of its
/// sides, over the top, under the foot, left and right, and how deep in.
fn on_side(side: i32, along: f32, deep: f32) -> (f32, f32) {
    match side {
        0 => (along, deep),
        1 => (along, 1.0 - deep),
        2 => (deep, along),
        _ => (1.0 - deep, along),
    }
}

/// How far the edge of two patches winds at a corner of the grid that it runs
/// straight through, and through the next both ways, toward more x or y, in
/// cells; None elsewhere, since a short run does not look ruled.
fn winds(key: &dyn Fn(i32, i32) -> Option<char>, (i, j): (i32, i32), level: bool) -> Option<f32> {
    let along = |n: i32| if level { [(i + n, j - 1), (i + n, j)] } else { [(i - 1, j + n), (i, j + n)] };
    let two = along(0).map(|(i, j)| key(i, j));
    let straight = two[0] != two[1] && [-2, -1, 1].into_iter().all(|n| along(n).map(|(i, j)| key(i, j)) == two);
    let (x, y) = (f64::from(i * CELL), f64::from(j * CELL));
    straight.then(|| (noise(x, y, 52.0, 93) as f32 * 0.9).clamp(-WINDS, WINDS))
}

/// What the edge along a side of a cell gives of the cell to the color beyond
/// it, and that color: shapes of four places, each how far along the side and
/// how deep in, 0 on the side itself.
fn winding(key: &dyn Fn(i32, i32) -> Option<char>, (i, j): (i32, i32), side: i32) -> Option<(char, [(f32, f32); 4])> {
    let level = side < 2;
    let (beyond, from, to, way) = match side {
        0 => ((i, j - 1), (i, j), (i + 1, j), 1.0),
        1 => ((i, j + 1), (i, j + 1), (i + 1, j + 1), -1.0),
        2 => ((i - 1, j), (i, j), (i, j + 1), 1.0),
        _ => ((i + 1, j), (i + 1, j), (i + 1, j + 1), -1.0),
    };
    let taken = key(beyond.0, beyond.1).filter(|&other| Some(other) != key(i, j))?;
    // At a corner it does not run straight through, it is on the grid from the
    // middle of the side on, where a cut corner begins.
    let ends = [(from, 0.0), (to, 1.0)].map(|(at, along)| match winds(key, at, level) {
        Some(off) => (along, off * way),
        None => (0.5, 0.0),
    });
    let [(s, a), (t, b)] = ends;
    if a.max(b) < 0.08 {
        return None;
    }
    // Where it crosses the side, if it does.
    let cross = s + (t - s) * a / (a - b);
    let (start, end) = match (a >= 0.0, b >= 0.0) {
        (true, true) => ((s, a), (t, b)),
        (true, false) => ((s, a), (cross, 0.0)),
        _ => ((cross, 0.0), (t, b)),
    };
    let deep = |deep: f32| deep.max(0.001);
    Some((taken, [(start.0, 0.0), (end.0, 0.0), (end.0, deep(end.1)), (start.0, deep(start.1))]))
}

/// What of a shape with no dents lies where `side` is not under 0.
fn cut(shape: &[Vec2], side: impl Fn(Vec2) -> f32) -> Vec<Vec2> {
    let mut kept = Vec::new();
    for n in 0..shape.len() {
        let (a, b) = (shape[n], shape[(n + 1) % shape.len()]);
        let (at_a, at_b) = (side(a), side(b));
        if at_a >= 0.0 {
            kept.push(a);
        }
        if (at_a >= 0.0) != (at_b >= 0.0) {
            kept.push(a + (b - a) * (at_a / (at_a - at_b)));
        }
    }
    kept
}

/// One solid of `trim.mesh` as it is made.
struct Trim {
    origin: Vec3,
    places: Vec<String>,
    faces: String,
}

impl Trim {
    /// Lays a flat shape with no dents on a cell's two triangles, each its
    /// part: the places are in the cell, 0 to 1 each way.
    fn lay_cut(&mut self, halves: [[Vec3; 3]; 2], shape: &[(f32, f32)], key: char) {
        let first = halves[0][0].ground();
        let shape: Vec<Vec2> = shape.iter().map(|&(u, v)| first + vec2(u, v) * CELL as f32).collect();
        for (half, way) in halves.into_iter().zip([1.0, -1.0]) {
            // The cell is cut where a place is as far along as down.
            let kept = cut(&shape, |at| ((at.x - first.x) - (at.y - first.y)) * way);
            if kept.len() >= 3 {
                self.lay(half, &kept, TRIM_LIFT, key);
            }
        }
    }

    /// Lays a flat shape with no dents, its corners' places along the ground,
    /// on the plane of a triangle of the floor, `lift` off it.
    fn lay(&mut self, on: [Vec3; 3], shape: &[Vec2], lift: f32, key: char) {
        let (one, two) = (on[1] - on[0], on[2] - on[0]);
        let across = one.x * two.y - two.x * one.y;
        // What the plane rises by a unit along x and along y.
        let along = (one.z * two.y - two.z * one.y) / across;
        let down = (two.z * one.x - one.z * two.x) / across;
        let up = vec3(-along, -down, 1.0);
        let up = up * (lift / up.length());
        let corners: Vec<Vec3> = (shape.iter())
            .map(|&at| {
                let off = at - on[0].ground();
                let lifted = at.at_height(on[0].z + along * off.x + down * off.y) + up - self.origin;
                vec3(short(lifted.x), short(lifted.y), short(lifted.z))
            })
            .collect();
        for pair in corners[1..].windows(2) {
            let (a, b, c) = (corners[0], pair[0], pair[1]);
            // A sliver is left out: none is ever a pixel wide.
            let (one, two) = ((b - a).ground(), (c - a).ground());
            if (one.x * two.y - one.y * two.x).abs() < 0.4 {
                continue;
            }
            // So is one whose middle lies past the edge of the cell: it is as
            // thin, and the ground beyond may rise over it.
            let middle = ((a + b + c) * (1.0 / 3.0) + self.origin - on[0]).ground();
            if middle.x.min(middle.y) < 0.0 || middle.x.max(middle.y) > CELL as f32 {
                continue;
            }
            let _ = write!(self.faces, "triangle");
            for corner in [a, b, c] {
                let place = format!("{} {} {}", corner.x, corner.y, corner.z);
                let index = self.places.iter().position(|known| *known == place).unwrap_or_else(|| {
                    self.places.push(place);
                    self.places.len() - 1
                });
                let _ = write!(self.faces, " c{index}");
            }
            let _ = writeln!(self.faces, " {key}");
        }
    }
}

/// A number to a fiftieth, with no more digits than it needs.
fn short(value: f32) -> f32 {
    (value * 50.0).round() / 50.0
}

/// How far a cell's corners differ, at least, for its rock to show layers.
const LAYERED: i32 = 32;

/// The layers of the rock: where each dark one starts and ends going up, of
/// every [`LAYERS_OVER`] units.
const LAYERS: [(f32, f32); 2] = [(10.0, 24.0), (104.0, 111.0)];
const LAYERS_OVER: f32 = 190.0;

/// The next color down of a rock's.
const fn darker(key: char) -> Option<char> {
    match key {
        'N' => Some('M'),
        'M' => Some('L'),
        'L' => Some('K'),
        _ => None,
    }
}

/// Gives `lay` what of a triangle of the floor lies in each dark layer: the
/// layers are level but for a slow wave, so they run on from cell to cell. With
/// `few`, for the long wall of the crater's rim, only the thick ones.
fn layers(half: [Vec3; 3], few: bool, mut lay: impl FnMut(&[Vec2])) {
    let height = half.map(|at| {
        at.z + 16.0 * noise(f64::from(at.x), f64::from(at.y), 150.0, 91) as f32
            + 5.0 * noise(f64::from(at.x), f64::from(at.y), 40.0, 92) as f32
    });
    let low = height[0].min(height[1]).min(height[2]);
    let high = height[0].max(height[1]).max(height[2]);
    let first = (low / LAYERS_OVER).floor() as i32;
    let last = (high / LAYERS_OVER).floor() as i32;
    let kinds = if few { &LAYERS[..1] } else { &LAYERS[..] };
    for (from, to) in (first..=last).flat_map(|n| kinds.iter().map(move |(a, b)| (a + n as f32 * LAYERS_OVER, b + n as f32 * LAYERS_OVER))) {
        // The triangle cut by the layer's floor, then by its top.
        let mut shape: Vec<(Vec2, f32)> = half.iter().zip(height).map(|(at, z)| (at.ground(), z)).collect();
        for (edge, way) in [(from, 1.0), (to, -1.0)] {
            let mut kept = Vec::new();
            for n in 0..shape.len() {
                let ((a, za), (b, zb)) = (shape[n], shape[(n + 1) % shape.len()]);
                let (ina, inb) = ((za - edge) * way >= 0.0, (zb - edge) * way >= 0.0);
                if ina {
                    kept.push((a, za));
                }
                if ina != inb {
                    kept.push((a + (b - a) * ((edge - za) / (zb - za)), edge));
                }
            }
            shape = kept;
        }
        if shape.len() >= 3 {
            let shape: Vec<Vec2> = shape.into_iter().map(|(at, _)| at).collect();
            lay(&shape);
        }
    }
}

/// The cells a side of one solid of `caves.mesh`.
const CAVE_PIECE: i32 = 10;

/// A face of that file: its corners' cells and heights, and its key.
type Face = ([(i32, i32, i32); 3], char);

/// `caves.mesh`: the rock over the tunnels, its top and its underside, as
/// solids `cave_COLUMN_ROW` of [`CAVE_PIECE`] cells a side, each with its
/// origin at its first corner and the surface.
pub fn caves_mesh() -> String {
    let across = CELLS + 1;
    let corners: Vec<(i32, Over)> = (0..across * across)
        .map(|n| corner(n % across, n / across))
        .collect();
    let at = |i: i32, j: i32| corners[(j * across + i) as usize];
    let sheet = |i: i32, j: i32| {
        if (0..CELLS).contains(&i) && (0..CELLS).contains(&j) {
            cell_sheet(&at, i, j)
        } else {
            None
        }
    };
    let mut text = String::from(
        "# The rock over Abyss Miner's tunnels, written by\n\
         # `cargo run -q --release --example seabed` from `abyss::seabed::caves_mesh`.\n\
         # A test fails when this file is not that.\n",
    );
    let pieces = (CELLS + CAVE_PIECE - 1) / CAVE_PIECE;
    for row in 0..pieces {
        for column in 0..pieces {
            let (ci, cj) = (column * CAVE_PIECE, row * CAVE_PIECE);
            let mut faces: Vec<Face> = Vec::new();
            for j in cj..cj + CAVE_PIECE {
                for i in ci..ci + CAVE_PIECE {
                    let Some(cell) = sheet(i, j) else {
                        continue;
                    };
                    let places = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)];
                    let under = |n: usize| (places[n].0, places[n].1, cell[n].0);
                    let top = |n: usize| (places[n].0, places[n].1, cell[n].1);
                    let (low, high) = span(cell.map(|c| c.1));
                    let (x, y) = middle(i, j);
                    let key = ground_key(x, y, low, high, false);
                    let (from, to) = span(cell.map(|c| c.0));
                    let dark = match mixed(i, j, 12) % 100 {
                        0..=13 => 'M',
                        14..=21 if to - from <= STEEP => '2',
                        _ => 'L',
                    };
                    faces.push(([top(0), top(1), top(3)], key));
                    faces.push(([top(0), top(3), top(2)], key));
                    faces.push(([under(0), under(1), under(3)], dark));
                    faces.push(([under(0), under(3), under(2)], dark));
                    // The rock's edge at a way in.
                    for (a, b, ni, nj) in [
                        (0, 1, i, j - 1),
                        (2, 3, i, j + 1),
                        (0, 2, i - 1, j),
                        (1, 3, i + 1, j),
                    ] {
                        let outside = |n: usize| at(places[n].0, places[n].1).1 == Over::None;
                        if sheet(ni, nj).is_none() && !(outside(a) && outside(b)) {
                            faces.push(([top(a), top(b), under(b)], 'M'));
                            faces.push(([top(a), under(b), under(a)], 'M'));
                        }
                    }
                }
            }
            if faces.is_empty() {
                continue;
            }
            let _ = writeln!(text, "\nsolid cave_{column}_{row}");
            let mut named: Vec<(i32, i32, i32)> = Vec::new();
            for corner in faces.iter().flat_map(|(corners, _)| corners) {
                if !named.contains(corner) {
                    named.push(*corner);
                    let (i, j, z) = *corner;
                    let _ = writeln!(
                        text,
                        "corner c{} {} {} {z}",
                        named.len() - 1,
                        (i - ci) * CELL,
                        (j - cj) * CELL
                    );
                }
            }
            for (corners, key) in &faces {
                let [a, b, c] = corners
                    .map(|corner| named.iter().position(|known| *known == corner).unwrap_or(0));
                let _ = writeln!(text, "triangle c{a} c{b} c{c} {key}");
            }
        }
    }
    text
}

/// The solids named `PREFIX` and then their column and row of squares `cells`
/// cells a side, each with its place.
pub(crate) fn named_pieces(prefix: &str, cells: i32) -> Vec<(&'static str, Vec3)> {
    let Ok(assets) = Assets::of::<World>() else {
        return Vec::new();
    };
    let side = (cells * CELL) as f32;
    (assets.meshes())
        .filter_map(|mesh| {
            let (column, row) = mesh.name().strip_prefix(prefix)?.split_once('_')?;
            let (column, row): (i32, i32) = (column.parse().ok()?, row.parse().ok()?);
            Some((mesh.name(), vec3(column as f32 * side, row as f32 * side, 0.0)))
        })
        .collect()
}

/// The solids of `trim.mesh`, each with its place and half its side.
fn trim_solids() -> &'static [(&'static str, Vec3, f32)] {
    static SOLIDS: OnceLock<Vec<(&'static str, Vec3, f32)>> = OnceLock::new();
    SOLIDS.get_or_init(|| {
        [("trim_", TRIM_PIECE), ("layer_", LAYER_PIECE)]
            .into_iter()
            .flat_map(|(prefix, size)| named_pieces(prefix, size).into_iter().map(move |(name, at)| (name, at, size)))
            .map(|(name, at, size)| (name, at.ground().at_height(floor_height(at.x, at.y)), (size * CELL) as f32 * 0.5))
            .collect()
    })
}

/// The ball round a solid of the assets: its middle in the solid's own frame,
/// and how far it reaches. One that is unknown is taken to be large.
fn ball_of(name: &str) -> (Vec3, f32) {
    static BALLS: OnceLock<BTreeMap<&'static str, (Vec3, f32)>> = OnceLock::new();
    let balls = BALLS.get_or_init(|| {
        let Ok(assets) = Assets::of::<World>() else {
            return BTreeMap::new();
        };
        (assets.meshes())
            .map(|mesh| {
                let (low, high) = mesh.bounds();
                let (low, high) = (vec3(low[0], low[1], low[2]), vec3(high[0], high[1], high[2]));
                (mesh.name(), ((low + high) * 0.5, (high - low).length() * 0.5))
            })
            .collect()
    });
    balls.get(name).copied().unwrap_or((Vec3::ZERO, 400.0))
}

/// How far a solid of the assets reaches from its upright line, along x or y,
/// and how high its top is.
fn size_of(name: &str) -> (f32, f32) {
    static SIZES: OnceLock<BTreeMap<&'static str, (f32, f32)>> = OnceLock::new();
    let sizes = SIZES.get_or_init(|| {
        let Ok(assets) = Assets::of::<World>() else {
            return BTreeMap::new();
        };
        (assets.meshes())
            .map(|mesh| {
                let (low, high) = mesh.bounds();
                let wide = [-low[0], -low[1], high[0], high[1]].into_iter().fold(0.0, f32::max);
                (mesh.name(), (wide, high[2]))
            })
            .collect()
    });
    sizes.get(name).copied().unwrap_or((0.0, 0.0))
}

/// The solids of the rock over the tunnels, each with its place.
fn cave_solids() -> &'static [(&'static str, Vec3)] {
    static SOLIDS: OnceLock<Vec<(&'static str, Vec3)>> = OnceLock::new();
    SOLIDS.get_or_init(|| named_pieces("cave_", CAVE_PIECE))
}

/// What the sea gives: ore and the rest a diver gathers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ore {
    Scrap,
    Kelp,
    Silica,
    Copper,
    Cobalt,
    Sulfur,
    Lumen,
}

/// A count of each, by [`Ore::index`].
pub type Ores = [u32; Ore::COUNT];

impl Ore {
    /// How many pieces of it a diver has in one grab at what lies loose or
    /// grows. Scrap is the scarcest of what a crew needs first.
    pub const fn a_handful(self) -> u32 {
        match self {
            Ore::Scrap => 2,
            _ => 1,
        }
    }

    pub const ALL: [Ore; 7] = [
        Ore::Scrap,
        Ore::Kelp,
        Ore::Silica,
        Ore::Copper,
        Ore::Cobalt,
        Ore::Sulfur,
        Ore::Lumen,
    ];
    pub const COUNT: usize = Ore::ALL.len();

    /// Its place in a count of them all.
    pub const fn index(self) -> usize {
        self as usize
    }

    /// What a piece of it is worth at the dock.
    pub const fn worth(self) -> u32 {
        match self {
            Ore::Scrap | Ore::Kelp | Ore::Silica => 1,
            Ore::Copper => 2,
            Ore::Cobalt => 4,
            Ore::Sulfur => 6,
            Ore::Lumen => 10,
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Ore::Scrap => "SCRAP",
            Ore::Kelp => "KELP",
            Ore::Silica => "SILICA",
            Ore::Copper => "COPPER",
            Ore::Cobalt => "COBALT",
            Ore::Sulfur => "SULFUR",
            Ore::Lumen => "LUMEN",
        }
    }

    /// The solid of one of its shards in a node.
    pub const fn shard(self) -> &'static str {
        match self {
            Ore::Scrap | Ore::Kelp => "shard_iron",
            Ore::Silica => "shard_quartz",
            Ore::Copper => "shard_copper",
            Ore::Cobalt => "shard_cobalt",
            Ore::Sulfur => "shard_sulfur",
            Ore::Lumen => "shard_lumen",
        }
    }

    /// The solid of a piece of it lying loose.
    pub const fn piece(self) -> &'static [&'static str] {
        match self {
            Ore::Scrap => &["item_salvage"],
            Ore::Kelp => &["weed_red"],
            Ore::Silica => &["ore_quartz"],
            Ore::Copper => &["ore_copper"],
            Ore::Cobalt => &["ore_cobalt"],
            Ore::Sulfur => &["ore_sulfur"],
            Ore::Lumen => &["ore_lumen"],
        }
    }

    /// The color it glints through the water.
    pub const fn glint(self) -> Color {
        match self {
            Ore::Scrap => Color::rgb(200, 206, 214),
            Ore::Kelp => Color::rgb(120, 220, 120),
            Ore::Silica => Color::rgb(236, 244, 255),
            Ore::Copper => Color::rgb(255, 170, 80),
            Ore::Cobalt => Color::rgb(90, 150, 255),
            Ore::Sulfur => Color::rgb(250, 226, 70),
            Ore::Lumen => Color::rgb(170, 255, 240),
        }
    }
}

/// What stands at a [`Spot`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands {
    Kelp,
    Fan,
    Stag,
    Tube,
    Brain,
    Table,
    Shelves,
    Pillar,
    Bush,
    Anemone,
    Sponge,
    Whip,
    Clam,
    Star,
    Urchin,
    Shell,
    Grass,
    Weed,
    Pebbles,
    RockA,
    RockB,
    RockC,
    Boulder,
    Spire,
    Stack,
    Plate,
    Crate,
    Barrel,
    Pipe,
    Container,
    Crystal,
    Lit,
    GlowCap,
    GlowWeed,
    Bulb,
    Stalagmite,
    Tall,
    Vent,
    SmallVent,
    Worms,
    Ember,
    Lantern,
    /// A stone with four shards of ore, which a cutter or a laser cuts.
    Node(Ore),
    /// One piece lying loose, which a diver picks up by hand.
    Loose(Ore),
}

impl Stands {
    /// The solids it is drawn as, one of them a spot.
    pub const fn names(self) -> &'static [&'static str] {
        match self {
            Stands::Kelp => &["kelp"],
            Stands::Fan => &["coral_fan", "coral_fan_o", "coral_fan_v"],
            Stands::Stag => &["coral_stag", "coral_stag_b", "coral_stag_p"],
            Stands::Tube => &["coral_tube", "coral_tube_o"],
            Stands::Brain => &["coral_brain", "coral_brain_g"],
            Stands::Table => &["coral_table", "coral_table_p"],
            Stands::Shelves => &["coral_shelf", "coral_shelf_v"],
            Stands::Pillar => &["coral_pillar", "coral_pillar_p"],
            Stands::Bush => &["coral_bubble", "coral_bush", "coral_bush_v"],
            Stands::Anemone => &["anemone", "anemone_o"],
            Stands::Sponge => &["sponge_barrel", "sponge_vase", "sponge"],
            Stands::Whip => &["sea_whip"],
            Stands::Clam => &["clam", "clam_shut"],
            Stands::Star => &["sea_star"],
            Stands::Urchin => &["urchin"],
            Stands::Shell => &["shell_spiral"],
            Stands::Grass => &["sea_grass", "sea_grass_tall"],
            Stands::Weed => &["weed_ribbon", "weed_red"],
            Stands::Pebbles => &["pebbles"],
            Stands::RockA => &["rock_a"],
            Stands::RockB => &["rock_b"],
            Stands::RockC => &["rock_c"],
            Stands::Boulder => &["boulder"],
            Stands::Spire => &["rock_spire"],
            Stands::Stack => &["rock_stack"],
            Stands::Plate => &["wreck_plate"],
            Stands::Crate => &["crate_a", "crate", "crate_c"],
            Stands::Barrel => &["barrel"],
            Stands::Pipe => &["wreck_pipe"],
            Stands::Container => &["container", "container_open"],
            Stands::Crystal => &["crystal_blue", "crystal_rose"],
            Stands::Lit => &["crystal_lit"],
            Stands::GlowCap => &["glow_cap"],
            Stands::GlowWeed => &["glow_weed"],
            Stands::Bulb => &["glow_bulb"],
            Stands::Stalagmite => &["stalagmite"],
            Stands::Tall => &["stalagmite_tall"],
            Stands::Vent => &["vent"],
            Stands::SmallVent => &["vent_small"],
            Stands::Worms => &["tube_worms"],
            Stands::Ember => &["ember_rock"],
            Stands::Lantern => &["lantern_stalk"],
            Stands::Node(ore) => match ore {
                Ore::Scrap => &["scrap_heap"],
                _ => &["ore_base"],
            },
            Stands::Loose(ore) => ore.piece(),
        }
    }

    /// For a thing nothing passes through, its radius and its height at a
    /// size of 1: an upright drum about it.
    pub const fn drum(self) -> Option<(f32, f32)> {
        match self {
            Stands::RockA => Some((9.5, 12.0)),
            Stands::RockB => Some((10.0, 7.0)),
            Stands::RockC => Some((10.0, 16.0)),
            Stands::Boulder => Some((7.5, 32.0)),
            Stands::Spire => Some((14.0, 90.0)),
            Stands::Stack => Some((22.0, 36.0)),
            Stands::Container => Some((14.0, 19.0)),
            Stands::Stalagmite => Some((5.0, 24.0)),
            Stands::Tall => Some((7.0, 48.0)),
            Stands::Vent => Some((9.0, 44.0)),
            Stands::SmallVent => Some((6.0, 18.0)),
            Stands::Ember => Some((8.0, 9.0)),
            _ => None,
        }
    }

    /// How tall it is at a size of 1, about.
    pub const fn high(self) -> f32 {
        match self {
            Stands::Kelp => 50.0,
            Stands::Fan => 19.0,
            Stands::Stag => 12.0,
            Stands::Tube => 15.0,
            Stands::Brain => 8.0,
            Stands::Table => 13.0,
            Stands::Shelves => 15.0,
            Stands::Pillar => 22.0,
            Stands::Bush => 8.0,
            Stands::Anemone => 8.0,
            Stands::Sponge => 18.0,
            Stands::Whip => 30.0,
            Stands::Clam => 5.0,
            Stands::Star => 1.0,
            Stands::Urchin => 4.0,
            Stands::Shell => 3.0,
            Stands::Grass => 14.0,
            Stands::Weed => 21.0,
            Stands::Pebbles => 2.0,
            Stands::RockA => 14.0,
            Stands::RockB => 8.0,
            Stands::RockC => 18.0,
            Stands::Boulder => 34.0,
            Stands::Spire => 96.0,
            Stands::Stack => 40.0,
            Stands::Plate => 5.0,
            Stands::Crate => 6.0,
            Stands::Barrel => 5.0,
            Stands::Pipe => 13.0,
            Stands::Container => 20.0,
            Stands::Crystal => 16.0,
            Stands::Lit => 20.0,
            Stands::GlowCap => 12.0,
            Stands::GlowWeed => 17.0,
            Stands::Bulb => 26.0,
            Stands::Stalagmite => 26.0,
            Stands::Tall => 52.0,
            Stands::Vent => 46.0,
            Stands::SmallVent => 20.0,
            Stands::Worms => 15.0,
            Stands::Ember => 11.0,
            Stands::Lantern => 42.0,
            Stands::Node(_) => 14.0,
            Stands::Loose(_) => 4.0,
        }
    }

    /// What a diver gathers from it.
    pub const fn gives(self) -> Option<Ore> {
        match self {
            Stands::Node(ore) | Stands::Loose(ore) => Some(ore),
            Stands::Kelp => Some(Ore::Kelp),
            _ => None,
        }
    }

    /// How far off it is still worth drawing, at the most.
    const fn seen_from(self) -> f32 {
        match self {
            Stands::Star | Stands::Urchin | Stands::Shell | Stands::Grass | Stands::Pebbles | Stands::Crate | Stands::Barrel => 170.0,
            Stands::Kelp | Stands::RockA | Stands::RockC | Stands::Boulder | Stands::Spire | Stands::Stack | Stands::Plate | Stands::Container | Stands::Crystal | Stands::Lit | Stands::Bulb | Stands::Stalagmite | Stands::Tall | Stands::Vent | Stands::SmallVent | Stands::Ember | Stands::Lantern => 1000.0,
            // Those of many faces go first into the murk.
            Stands::Tube | Stands::Pillar | Stands::Stag | Stands::Anemone | Stands::Bush => 215.0,
            _ => 300.0,
        }
    }

    /// Whether it casts a shadow when near: a thing of many small faces costs
    /// more to shade by than its shadow shows.
    const fn casts(self) -> bool {
        !matches!(
            self,
            Stands::Tube | Stands::Anemone | Stands::Bush | Stands::Stag | Stands::Star | Stands::Shell | Stands::Pebbles
        )
    }

    /// Whether it folds out of the way of an eye that would go through it:
    /// coral and soft plants. Not rock, which stops the eye, nor wreckage and
    /// crystal, which do not bend, nor what is gathered, which a diver looks
    /// for; and a forest of kelp that sank as they swam would never be still.
    pub const fn folds(self) -> bool {
        self.drum().is_none()
            && !matches!(
                self,
                Stands::Kelp
                    | Stands::Pebbles
                    | Stands::Plate
                    | Stands::Crate
                    | Stands::Barrel
                    | Stands::Pipe
                    | Stands::Crystal
                    | Stands::Lit
                    | Stands::Node(_)
                    | Stands::Loose(_)
            )
    }

    /// Whether the water moves it.
    const fn sways(self) -> bool {
        matches!(
            self,
            Stands::Kelp | Stands::GlowWeed | Stands::Grass | Stands::Whip | Stands::Weed | Stands::Bulb | Stands::Lantern
        )
    }
}

/// A thing that stands on the floor: where, what, its size in hundredths of
/// its solid's, and its turn in 64ths of a full turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub x: i32,
    pub y: i32,
    /// The height it stands at: the floor's, or the top of the rock over a
    /// tunnel.
    pub z: f32,
    pub stands: Stands,
    pub size: i32,
    pub turn: i32,
}

impl Spot {
    /// Where it stands.
    pub fn pos(&self) -> Vec3 {
        vec3(self.x as f32, self.y as f32, self.z)
    }

    /// Its solid.
    pub fn name(&self) -> &'static str {
        let names = self.stands.names();
        names[mixed(self.x, self.y, 23) as usize % names.len()]
    }

    pub fn scale(&self) -> f32 {
        self.size as f32 / 100.0
    }

    /// How far any of it is from its place on the floor, at most.
    pub fn round(&self) -> f32 {
        let (middle, reach) = ball_of(self.name());
        // The stalks of a stand of kelp are set apart, and lean.
        let apart = if self.stands == Stands::Kelp { 24.0 } else { 4.0 };
        (middle.length() + reach) * self.scale() + apart
    }

    pub fn angle(&self) -> f32 {
        self.turn as f32 * TAU / 64.0
    }
}

/// The squares spots stand in, one to a square at most: over the whole sea,
/// and finer grids more on the reef.
const SQUARE: i32 = 48;
const REEF_SQUARE: i32 = 26;
/// And one in the caves, which are where the cobalt is.
const CAVE_SQUARE: i32 = 34;

/// Which part of the sea a grid of spots is for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Grid {
    Sea,
    Reef,
    Caves,
}

/// What stands in a zone: how much of the squares hold something, of 100;
/// how much of that is a node or a loose piece to gather, of 100; the shares
/// of each of those; and the shares of all else.
struct Growth {
    kept: u32,
    gather: u32,
    gives: &'static [(u32, Stands)],
    stands: &'static [(u32, Stands)],
}

const fn growth(zone: Zone, tunnel: bool) -> Growth {
    use Ore::{Cobalt, Copper, Lumen, Scrap, Silica, Sulfur};
    use Stands::*;
    type Shares = &'static [(u32, Stands)];
    let (kept, gather, gives, stands): (u32, u32, Shares, Shares) = match (zone, tunnel) {
        (Zone::Vents, true) => (
            60,
            30,
            &[(50, Node(Sulfur)), (30, Node(Lumen)), (20, Loose(Sulfur))],
            &[(26, SmallVent), (28, Stalagmite), (24, Worms), (22, Ember)],
        ),
        (_, true) => (
            60,
            24,
            &[(46, Node(Cobalt)), (28, Node(Silica)), (16, Loose(Cobalt)), (10, Node(Copper))],
            &[(24, GlowCap), (28, Crystal), (18, Stalagmite), (8, Tall), (10, GlowWeed), (12, RockB)],
        ),
        (Zone::Reef, _) => (
            82,
            13,
            &[
                (26, Loose(Scrap)),
                (24, Loose(Silica)),
                (32, Loose(Copper)),
                (12, Node(Copper)),
                (6, Node(Silica)),
            ],
            &[
                (12, Fan),
                (15, Stag),
                (9, Tube),
                (11, Brain),
                (12, Table),
                (7, Shelves),
                (6, Pillar),
                (9, Bush),
                (7, Anemone),
                (3, Sponge),
                (2, Clam),
                (4, Star),
                (3, RockB),
            ],
        ),
        (Zone::Flats, _) => (
            44,
            18,
            &[
                (34, Node(Copper)),
                (24, Loose(Silica)),
                (20, Loose(Scrap)),
                (22, Node(Silica)),
            ],
            &[
                (42, Grass),
                (5, Kelp),
                (9, Weed),
                (6, Sponge),
                (6, Urchin),
                (6, Shell),
                (6, Bush),
                (6, Pebbles),
                (5, RockA),
                (5, RockB),
                (4, RockC),
            ],
        ),
        (Zone::Kelp, _) => (
            84,
            8,
            &[(60, Node(Copper)), (20, Loose(Scrap)), (20, Node(Silica))],
            &[(70, Kelp), (14, Weed), (8, Grass), (4, RockC), (4, RockB)],
        ),
        (Zone::Graveyard, _) => (
            46,
            42,
            &[(46, Loose(Scrap)), (34, Node(Scrap)), (20, Node(Cobalt))],
            &[
                (15, Plate),
                (12, Pipe),
                (14, Crate),
                (14, Barrel),
                (5, Container),
                (12, Weed),
                (12, Pebbles),
                (8, RockB),
                (8, RockC),
            ],
        ),
        (Zone::BlueHole, _) => (
            64,
            22,
            &[(60, Node(Silica)), (40, Node(Cobalt))],
            &[(34, Fan), (28, Whip), (20, Sponge), (18, Shelves)],
        ),
        (Zone::Wall, _) => (
            54,
            18,
            &[(70, Node(Cobalt)), (20, Node(Copper)), (10, Loose(Cobalt))],
            &[(24, Whip), (14, RockA), (14, RockB), (14, RockC), (4, Spire), (6, Stack), (12, Sponge), (12, Fan)],
        ),
        (Zone::Hollows, _) => (
            56,
            24,
            &[(80, Node(Cobalt)), (20, Node(Silica))],
            &[(18, Boulder), (18, RockA), (18, RockB), (20, Crystal), (6, Stack), (20, Whip)],
        ),
        (Zone::Vents, _) => (
            56,
            20,
            &[(74, Node(Sulfur)), (16, Loose(Sulfur)), (10, Node(Lumen))],
            &[(16, Vent), (20, SmallVent), (30, Worms), (18, Ember), (8, RockA), (8, RockB)],
        ),
        (Zone::Trench, _) => (
            48,
            17,
            &[(86, Node(Lumen)), (14, Loose(Lumen))],
            &[(24, Boulder), (12, RockC), (16, GlowWeed), (12, Bulb), (12, Lit), (14, Lantern), (10, Pebbles)],
        ),
    };
    Growth {
        kept,
        gather,
        gives,
        stands,
    }
}

/// The one of some shares of 100 that a draw picks.
fn picked(shares: &[(u32, Stands)], mut draw: u32) -> Stands {
    for &(share, stands) in shares {
        if draw < share {
            return stands;
        }
        draw -= share;
    }
    shares[shares.len() - 1].1
}

/// The spots of one grid, squares `side` wide, in the zones it is for.
fn spots_of(side: i32, salt: u32, grid: Grid, out: &mut Vec<Spot>) {
    let squares = LAND as i32 / side;
    for gy in 0..squares {
        for gx in 0..squares {
            let draw = |n: u32, of: u32| (mixed(gx, gy, salt + n) % of) as i32;
            let x = gx * side + draw(2, side as u32);
            let y = gy * side + draw(3, side as u32);
            let edge = x.min(y).min(LAND as i32 - x).min(LAND as i32 - y);
            if edge < 60 {
                continue;
            }
            let at = vec2(x as f32, y as f32);
            let zone = Zone::at(at);
            if grid == Grid::Reef && zone != Zone::Reef {
                continue;
            }
            let floor = floor_height(at.x, at.y);
            let roof = roof(at.x, at.y);
            // In a cave there is a diver's room under the roof.
            if grid == Grid::Caves && roof.is_none_or(|(under, _)| under - floor < 30.0) {
                continue;
            }
            // Over a tunnel, half stand in it and half on the rock over it.
            let tunnel = roof.is_some() && (grid == Grid::Caves || draw(9, 2) == 0);
            let z = match roof {
                Some((_, top)) if !tunnel => top,
                _ => floor,
            };
            let growth = growth(zone, tunnel);
            if draw(4, 100) as u32 >= growth.kept || z > -11.0 {
                continue;
            }
            let height = |dx: f32, dy: f32| match self::roof(at.x + dx, at.y + dy) {
                Some((_, top)) if !tunnel => top,
                _ => floor_height(at.x + dx, at.y + dy),
            };
            let steep = [(9.0, 0.0), (-9.0, 0.0), (0.0, 9.0), (0.0, -9.0)]
                .into_iter()
                .any(|(dx, dy)| (height(dx, dy) - z).abs() > if grid == Grid::Caves { 11.0 } else { 7.5 });
            // The sand lanes are bare, and so are the base site and
            // the water under the boat.
            let bare = (zone == Zone::Reef && z < -52.0)
                || (at - BASE_SITE.ground()).length() < BASE_LEVEL
                || (at - START_BOAT.ground()).length() < 40.0
                || landmarks::taken(at, 8.0)
                || finds::taken(at, 8.0);
            if steep || bare {
                continue;
            }
            let rich = if grid == Grid::Caves { 2 } else { 1 };
            let gather = (draw(8, 100) as u32) < growth.gather * rich;
            let shares = if gather { growth.gives } else { growth.stands };
            let stands = picked(shares, draw(5, 100) as u32);
            // The holds of the wreck have what the ship carried, and no weed.
            let pos = at.at_height(z);
            if (at - WRECK).length() < 440.0 && wreck::in_wreck(pos + vec3(0.0, 0.0, 9.0), 9.0) {
                continue;
            }
            // What the caves have more of leaves the way through them free.
            if grid == Grid::Caves && stands.drum().is_some() {
                continue;
            }
            // The large sub's lane has nothing in it that would stop it.
            if stands.drum().is_some() && from_lane(at) < LANE_HALF {
                continue;
            }
            let wide = match stands {
                Stands::Boulder => 160,
                Stands::RockA | Stands::RockB | Stands::RockC => 110,
                Stands::Node(_) | Stands::Loose(_) => 1,
                Stands::Vent | Stands::Stalagmite | Stands::Tall | Stands::Crystal | Stands::Kelp => 90,
                _ => 60,
            };
            let mut size = 85 + draw(6, wide);
            // As tall as the water over it lets it be, and no taller.
            size = size.min(((-z - 6.0) / stands.high() * 100.0) as i32).max(12);
            out.push(Spot {
                x,
                y,
                z,
                stands,
                size,
                turn: draw(7, 64),
            });
        }
    }
}

/// The spots, and which of them are in each square of [`NEST`] units.
struct Spots {
    all: Vec<Spot>,
    nests: Vec<Vec<u32>>,
}

const NEST: i32 = 128;
const NESTS: i32 = LAND as i32 / NEST;

fn spots() -> &'static Spots {
    static SPOTS: OnceLock<Spots> = OnceLock::new();
    SPOTS.get_or_init(|| {
        let mut all = Vec::new();
        spots_of(SQUARE, 100, Grid::Sea, &mut all);
        spots_of(REEF_SQUARE, 200, Grid::Reef, &mut all);
        for (n, at) in wreck::salvage().into_iter().enumerate() {
            let stands = [Stands::Node(Ore::Scrap), Stands::Loose(Ore::Scrap), Stands::Crate][n % 3];
            all.push(Spot {
                x: at.x as i32,
                y: at.y as i32,
                z: at.z,
                stands,
                size: 100,
                turn: (mixed(n as i32, 1, 530) % 64) as i32,
            });
        }
        spots_of(CAVE_SQUARE, 300, Grid::Caves, &mut all);
        let mut nests = vec![Vec::new(); (NESTS * NESTS) as usize];
        for (id, spot) in all.iter().enumerate() {
            nests[(spot.y / NEST * NESTS + spot.x / NEST) as usize].push(id as u32);
        }
        Spots { all, nests }
    })
}

/// Everything that stands on the floor, ore among it.
pub fn all_spots() -> &'static [Spot] {
    &spots().all
}

/// The spots no farther than `reach` from a place along x and along y, each
/// with its place in [`all_spots`].
pub fn spots_near(at: Vec2, reach: f32) -> impl Iterator<Item = (u32, &'static Spot)> {
    let nest = |v: f32| ((v / NEST as f32).floor() as i32).clamp(0, NESTS - 1);
    let (left, right) = (nest(at.x - reach), nest(at.x + reach));
    let (top, bottom) = (nest(at.y - reach), nest(at.y + reach));
    (top..=bottom)
        .flat_map(move |j| (left..=right).map(move |i| (j * NESTS + i) as usize))
        .flat_map(|nest| spots().nests[nest].iter())
        .map(|&id| (id, &spots().all[id as usize]))
        .filter(move |(_, spot)| {
            (spot.x as f32 - at.x).abs() <= reach && (spot.y as f32 - at.y).abs() <= reach
        })
}

/// The edge a swimmer is kept from, each way, whatever the walls do.
pub const MARGIN: f32 = CELL as f32;

/// Whether a ball of `radius` at `at` is where nothing can be: in the floor,
/// above [`CEILING`], past the sea's margin, in a rock, a tunnel's roof or the
/// wreck.
pub fn blocked(at: Vec3, radius: f32) -> bool {
    at.z > CEILING || solid(at, radius)
}

/// [`blocked`], but for the surface: what stops a diver, who may come up for
/// air, and a boat.
pub fn solid(at: Vec3, radius: f32) -> bool {
    if at.x < MARGIN || at.y < MARGIN || at.x > LAND - MARGIN || at.y > LAND - MARGIN {
        return true;
    }
    at.z < floor_height(at.x, at.y) + radius
        || in_roof(at, radius)
        || in_rock(at, radius)
        || wreck::in_wreck(at, radius)
        || landmarks::in_landmark(at, radius)
}

/// Whether a ball of `radius` at `at` is in the rock over a tunnel.
pub fn in_roof(at: Vec3, radius: f32) -> bool {
    roof(at.x, at.y).is_some_and(|(under, top)| at.z + radius > under && at.z - radius < top)
}

/// The farthest a rock's drum reaches from its spot, at its largest.
const DRUM_MOST: f32 = 30.0;

/// Whether a ball of `radius` at `at` is in a rock's drum.
pub fn in_rock(at: Vec3, radius: f32) -> bool {
    spots_near(at.ground(), DRUM_MOST + radius).any(|(_, spot)| {
        let Some((wide, high)) = spot.stands.drum() else {
            return false;
        };
        let (dx, dy) = (at.x - spot.x as f32, at.y - spot.y as f32);
        let reach = wide * spot.scale() + radius * 0.7;
        dx * dx + dy * dy < reach * reach
            && at.z > spot.z - radius
            && at.z < spot.z + high * spot.scale() + radius * 0.6
    })
}

/// How far round a growth, and over it, an eye has it begin to fold, and how
/// far off it is folded whole.
const FOLDS_ROUND: f32 = 16.0;
const FOLDS_OVER: f32 = 9.0;
const FOLDED: f32 = 2.0;

/// How much of its size a soft growth keeps for an eye so near: 1 but right by
/// the eye, and 0 where the eye would be in it. A swimmer's camera goes through
/// the reef as they do, and one whole coral would fill the picture. It folds
/// toward its foot little by little, since what is left out all at once, or
/// anywhere near the diver, flickers as they swim. Only what is soft
/// folds ([`Stands::folds`]).
pub fn unfolded(spot: &Spot, eye: Vec3) -> f32 {
    if !spot.stands.folds() {
        return 1.0;
    }
    let off = (spot.pos() - eye).ground().length();
    if off > 80.0 {
        return 1.0;
    }
    let (wide, high) = size_of(spot.name());
    let round = off - wide * spot.scale() - FOLDED;
    let over = eye.z - (spot.z + high * spot.scale()) - FOLDED;
    let share = (round / FOLDS_ROUND).max(over / FOLDS_OVER).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// [`floor_between`], and the rocks: what stops an ember or a shot.
pub fn rock_between(a: Vec3, b: Vec3) -> bool {
    let steps = ((b - a).length() / 8.0) as i32 + 1;
    floor_between(a, b)
        || (1..steps).any(|step| in_rock(a + (b - a) * (step as f32 / steps as f32), 0.0))
}

/// Whether the floor, a tunnel's roof or the wreck stands between two places: the line
/// between them, tried every 8 units or so.
pub fn floor_between(a: Vec3, b: Vec3) -> bool {
    let steps = ((b - a).length() / 8.0) as i32 + 1;
    (1..steps).any(|step| {
        let at = a + (b - a) * (step as f32 / steps as f32);
        at.z < floor_height(at.x, at.y) || in_roof(at, 0.0) || wreck::in_wreck(at, 0.0) || landmarks::in_landmark(at, 0.0)
    })
}

/// A stalk's lean as the water moves it, by the game's count of steps: a
/// turn about a level line, back and forth every 256 steps.
fn sway(tick: u32, salt: i32) -> Turn3 {
    let phase = ((tick.wrapping_add(salt as u32 * 37)) % 256) as f32 / 256.0 * TAU;
    let (lean, _) = trig::sin_cos(phase);
    let (axis_y, axis_x) = trig::sin_cos(salt as f32);
    Turn3::about(vec3(axis_x, axis_y, 0.0), lean * 0.13)
}

/// How far off the edges of the floor's patches are still cut, and the share
/// of the reach in which they are and the floor is drawn whole: past it the
/// murk hides the stairs, which a window's size shows where the canvas did not.
const TRIM: f32 = 480.0;
const WHOLE: f32 = 0.85;

/// The seabed's part of the scene: the floor, the rock over its tunnels, and
/// what stands on it but the ore, each no farther than `reach` from `eye`
/// along the ground, since the water hides the rest.
pub fn draw(d: &mut DrawList, eye: Vec3, reach: f32, tick: u32, hidden: Hidden) {
    let unseen = |name: &str, at: Vec3| {
        let (middle, round) = ball_of(name);
        (hidden.unseen)(at + middle, round)
    };
    for piece in sea().pieces_near(eye.x, eye.y, reach) {
        let side = piece.cells.0 as f32 * CELL as f32;
        let middle = piece.at + vec3(side * 0.5, side * 0.5, 0.0);
        let off = (middle.ground() - eye.ground()).length();
        let name = if off < reach * WHOLE + side { piece.name } else { piece.coarse[0] };
        if unseen(name, piece.at) {
            continue;
        }
        d.solid(name, piece.at).no_shadow().tag("sea", piece.index);
    }
    for (index, &(name, at, half)) in trim_solids().iter().enumerate() {
        let off = (vec2(at.x + half, at.y + half) - eye.ground()).length();
        if off < TRIM.min(reach * WHOLE) && !unseen(name, at) {
            d.solid(name, at).no_shadow().tag("trim", index as u32);
        }
    }
    if eye.z < 0.0 {
        draw_light(d, eye, tick, hidden.stands);
    }
    let half = (CAVE_PIECE * CELL) as f32 / 2.0;
    for (index, &(name, at)) in cave_solids().iter().enumerate() {
        let (dx, dy) = ((eye.x - at.x - half).abs(), (eye.y - at.y - half).abs());
        if dx < reach + half && dy < reach + half && !unseen(name, at) {
            d.solid(name, at).no_shadow().tag("cave", index as u32);
        }
    }
    wreck::draw(d, eye, reach);
    landmarks::draw(d, eye, reach);
    shoals::draw_smoke(d, eye, reach, tick, hidden.unseen);
    for (id, spot) in spots_near(eye.ground(), reach) {
        // What is gathered is drawn with what is left of it, by the mining.
        if matches!(spot.stands, Stands::Node(_) | Stands::Loose(_) | Stands::Kelp) || (hidden.stands)(spot.pos(), spot.round()) {
            continue;
        }
        draw_spot(d, id, spot, (eye, reach), hidden.folds, tick);
    }
}

/// The net of light the waves throw on a shallow floor: how far apart its
/// knots are, how far from the eye it is drawn, and how deep it reaches.
const NET: f32 = 19.0;
const NET_REACH: f32 = 125.0;
const NET_DEEP: f32 = 105.0;

/// The light through the waves on the floor round an eye under the water: a
/// net of thin bright bars between knots that wander, laid on the ground.
/// Bars and not a pattern on the floor, since a pattern costs by the pixel.
fn draw_light(d: &mut DrawList, eye: Vec3, tick: u32, hides: Hides) {
    let (day, _) = surface::daylight(tick);
    if day < 0.1 || eye.z < -NET_DEEP * 1.5 {
        return;
    }
    // A knot's place now: it goes round its own at its own pace.
    let knot = |i: i32, j: i32| {
        let turn = |salt: u32| {
            let (every, from) = (300 + mixed(i, j, salt) % 5 * 60, mixed(i, j, salt + 1) % 720);
            trig::sin((tick % (every * 4) + from) as f32 / every as f32 * TAU)
        };
        let off = vec2(turn(800), turn(810)) * 0.36;
        let row = if j.rem_euclid(2) == 0 { 0.0 } else { 0.5 };
        floor_under(vec2(i as f32 + row + off.x, j as f32 + off.y) * NET)
    };
    let span = (NET_REACH / NET) as i32 + 1;
    let (ci, cj) = ((eye.x / NET).floor() as i32, (eye.y / NET).floor() as i32);
    for j in cj - span..=cj + span {
        for i in ci - span..=ci + span {
            let from = knot(i, j);
            // Six-sided cells: each knot has one bar on in its row, and every
            // second one has another down to the next row.
            let down = (i + j / 2).rem_euclid(2) == 0;
            for to in [Some((i + 1, j)), down.then_some((i, j + 1))].into_iter().flatten() {
                let to = knot(to.0, to.1);
                let middle = floor_under((from + to).ground() * 0.5);
                let way = to - from;
                let (long, far) = (way.length(), (middle - eye).length());
                // It fades with the way the light has come and to the eye.
                let share = (1.0 - far / NET_REACH).min(0.5) * 2.0 * (1.0 + middle.z / NET_DEEP).min(0.6) * day;
                let steep = way.z.abs() > way.ground().length() * 0.8;
                let bent = steep || (middle.z - (from.z + to.z) * 0.5).abs() > 2.5;
                if share < 0.04 || long < 2.0 || bent || middle.z > -4.0 || hides(middle, long) || in_cave(middle) {
                    continue;
                }
                let Some(key) = sea().key((middle.x / CELL as f32) as u32, (middle.y / CELL as f32) as u32) else {
                    continue;
                };
                // Thinner far off, in the deep and in the evening.
                let width = ((share + 0.3 * trig::sin((tick % 7200) as f32 / 360.0 * TAU + (i * 2 + j * 3) as f32)) * 3.0).clamp(0.0, 2.0) as usize;
                let name = match key {
                    'K'..='O' => ["light_rock_0", "light_rock_1", "light_rock_2"],
                    'f'..='i' => ["light_weed_0", "light_weed_1", "light_weed_2"],
                    _ => ["light_sand_0", "light_sand_1", "light_sand_2"],
                }[width];
                // Laid along the ground, and across it as it lies there.
                let heading = trig::atan2(way.y, way.x);
                let across = vec2(-way.y, way.x) * (1.0 / long);
                let side = floor_under(middle.ground() + across) - floor_under(middle.ground() - across);
                let turn = Turn3::about_z(heading)
                    * Turn3::about(vec3(0.0, 1.0, 0.0), -trig::atan2(way.z, way.ground().length()))
                    * Turn3::about(vec3(1.0, 0.0, 0.0), trig::atan2(side.z, 2.0));
                d.solid(name, middle + vec3(0.0, 0.0, 0.25))
                    .scale(long / 10.0)
                    .orient(turn)
                    .no_shadow()
                    .tag("light", 0);
            }
        }
    }
}

/// How far off a thing on the floor still casts its shadow.
pub(crate) const CASTS: f32 = 60.0;

/// How far off a thing of many faces has its plainer twin in its place.
const PLAINER: f32 = 200.0;

/// One thing that stands on the floor, for an eye that sees so far, whole
/// unless it `folds` and is right by the eye.
pub fn draw_spot(d: &mut DrawList, id: u32, spot: &Spot, (eye, reach): (Vec3, f32), folds: bool, tick: u32) {
    let pos = spot.pos() + vec3(0.0, 0.0, -1.0);
    let off = (pos - eye).length();
    if off > spot.stands.seen_from() {
        return;
    }
    let whole = if folds { unfolded(spot, eye) } else { 1.0 };
    if whole < 0.02 {
        return;
    }
    let shine = water::shine(pos, eye, reach.min(spot.stands.seen_from()));
    let name = if off > PLAINER { pieces::far(spot.name()) } else { spot.name() };
    let turn = Turn3::about_z(spot.angle());
    // A stand of kelp is three stalks, each leaning its own way.
    let stalks = if spot.stands == Stands::Kelp { 3 } else { 1 };
    for stalk in 0..stalks {
        let mut at = pos;
        if stalks > 1 {
            at.x += (mixed(spot.x, stalk, 21) % 21) as f32 - 10.0;
            at.y += (mixed(spot.y, stalk, 22) % 21) as f32 - 10.0;
        }
        let scale = spot.scale() * whole * (1.0 - stalk as f32 * 0.18);
        let turn = Turn3::about_z(stalk as f32 * 1.3) * turn;
        if spot.stands.sways() {
            (pieces::solid(d, name, at, shine).scale(scale))
                .orient(sway(tick, spot.x + stalk * 5) * turn)
                .no_shadow()
                .tag(name, id);
        } else if off > CASTS || !spot.stands.casts() {
            pieces::solid(d, name, at, shine).scale(scale).orient(turn).no_shadow().tag(name, id);
        } else {
            pieces::draw(d, name, at, turn, scale, shine, (name, id));
        }
    }
}

/// Whether the ground at a place is hot enough for a tap: by a vent.
pub fn hot(at: Vec2) -> bool {
    Zone::at(at) == Zone::Vents
}
