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
//! worked once from the shape, the same on every machine. What stands in even
//! grids is laid here, and what stands in clumps after it by [`crate::gardens`].

use std::collections::BTreeMap;
use std::f32::consts::TAU;
use std::fmt::Write as _;
use std::sync::OnceLock;

use engine::assets::{Assets, Land};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::World;
use crate::ground::{self, Ground};
use crate::patches::{self, Class, Part, SHADES, Tenths};
use crate::base::Base;
use crate::finds;
use crate::gardens;
use crate::giants;
use crate::hulls::{self, Given, Growing, Hull};
use crate::landmarks;
use crate::shoals;
use crate::sites;
use crate::surface;
use crate::pieces;
use crate::rig;
use crate::water::{self, Hidden, Hides};
use crate::wreck;
use crate::heights::{self, FIRST, Over, from_shore, noise};

pub use crate::heights::{
    ATOLL, BARGES, BASE_LEVEL, BASE_SITE, BLUE_HOLE, CAY, CELL, COLUMNS, EAST, EAST_SITE, LIGHT_ISLE, ROWS, SOUTH, LANE, LANE_HALF, START_BOAT, WRECK,
    Zone, corner_height, from_lane, mixed,
};

/// The surface is at height 0. Nothing of the deep swims above [`CEILING`], but
/// a small sub that comes up and floats, `src/sub.rs`.
pub const CEILING: f32 = -10.0;

/// The deepest the floor lies, about: the share of it a place is at is how
/// deep the place is, for the water's color and for what mining calls.
pub const DEEPEST: f32 = 1080.0;

/// The floor, as the assets hold it.
pub fn sea() -> &'static Land {
    static SEA: OnceLock<&'static Land> = OnceLock::new();
    SEA.get_or_init(|| match assets().land("sea") {
        Some(land) => land,
        None => panic!("the assets have no land `sea`"),
    })
}

/// The files that are worked from the floor's shape and what stands on it, and
/// that nothing so worked reads.
const WRITTEN: [&str; 6] = ["surface.mesh", "baked.txt", "trim.mesh", "floor.mesh", "caves.mesh", "rim.mesh"];

/// The assets without [`WRITTEN`], for a program that writes those.
static UNWRITTEN: OnceLock<Assets> = OnceLock::new();

/// Has the sea read none of the files of it that are written from code, which
/// may be of an older shape and not load. Only what writes them calls this, and
/// first of all; everything else has all of the assets or stops with why not.
pub fn write_anew() {
    UNWRITTEN.get_or_init(|| {
        let bare: Vec<_> = World::ASSETS.iter().filter(|file| !WRITTEN.contains(&file.name)).copied().collect();
        Assets::load(&bare).unwrap_or_else(|errors| panic!("the assets do not load:\n{errors}"))
    });
}

/// The game's assets.
pub(crate) fn assets() -> &'static Assets {
    UNWRITTEN.get().unwrap_or_else(|| {
        Assets::of::<World>().unwrap_or_else(|errors| panic!("the assets do not load:\n{errors}"))
    })
}

/// The floor's height under (x, y), as it is drawn. Past the sea's edge it is
/// the edge's.
pub fn floor_height(x: f32, y: f32) -> f32 {
    let (x, y) = (x.clamp(0.0, EAST - 0.01), y.clamp(0.0, SOUTH - 0.01));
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
        let across = COLUMNS + 1;
        let corners: Vec<(i32, Over)> = (0..across * (ROWS + 1))
            .map(|n| crate::heights::over(n % across, n / across))
            .collect();
        // Beside a tunnel the floor's own height is what the file has.
        let at = |i: i32, j: i32| match corners[(j * across + i) as usize] {
            (_, Over::None) => (sea().height(i as u32, j as u32).unwrap_or(0), Over::None),
            corner => corner,
        };
        let mut caves = Caves {
            cells: vec![0; (COLUMNS * ROWS) as usize],
            sheets: Vec::new(),
        };
        for j in 0..ROWS {
            for i in 0..COLUMNS {
                if let Some(sheet) = cell_sheet(&at, i, j) {
                    caves.sheets.push(sheet);
                    caves.cells[(j * COLUMNS + i) as usize] = caves.sheets.len() as u16;
                }
            }
        }
        caves
    })
}

/// The rock over a place of the sea, a tunnel's roof: the height of its
/// underside and of its top, or None where the water is open to the surface.
pub fn roof(x: f32, y: f32) -> Option<(f32, f32)> {
    if !(0.0..EAST).contains(&x) || !(0.0..SOUTH).contains(&y) {
        return None;
    }
    let (i, j) = ((x / CELL as f32) as i32, (y / CELL as f32) as i32);
    let caves = caves();
    let sheet = caves.cells[(j * COLUMNS + i) as usize].checked_sub(1)?;
    Some(sheet_at(&caves.sheets[sheet as usize], x, y))
}

/// The heights of the two sides of a cell's rock at a place in it.
fn sheet_at(sheet: &[Sheet; 4], x: f32, y: f32) -> (f32, f32) {
    (in_cell(sheet.map(|s| s.0), x, y), in_cell(sheet.map(|s| s.1), x, y))
}

/// The height at a place of a cell with these at its corners, near, across, down and
/// far, by the land's own cut: from the near corner to the far one.
fn in_cell(corners: [i32; 4], x: f32, y: f32) -> f32 {
    let (fx, fy) = ((x / CELL as f32).fract(), (y / CELL as f32).fract());
    let [near, across, down, far] = corners.map(|height| height as f32);
    if fx >= fy {
        near + (across - near) * fx + (far - across) * fy
    } else {
        near + (far - down) * fx + (down - near) * fy
    }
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
    let depth = -(low + high) / 2;
    let steep = high - low;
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
            _ if crate::rim::is_wooded(vec2(x as f32, y as f32)) => 'g',
            _ => 'h',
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
        Zone::Reef => 'M',
        Zone::Vents => 'L',
        Zone::Trench => 'L',
        Zone::Hollows => 'M',
        _ => 'M',
    };
    let zone = if zone == Zone::Lantern { Zone::Reef } else { zone };
    if steep > STEEP {
        return match zone {
            Zone::Reef if patch > 0.4 => 'M',
            Zone::Vents if fine > 0.6 && steep < 2 * STEEP => 'p',
            _ => rock,
        };
    }
    match zone {
        Zone::Reef if fine > 0.74 && steep < 7 => 'v',
        Zone::Reef if fine < -0.56 => 'b',
        Zone::Reef if patch > 0.35 => 'M',
        Zone::Reef if patch < -0.45 => 'b',
        Zone::Reef if fine > 0.45 => 'd',
        Zone::Reef => 'c',
        Zone::BlueHole if patch > 0.3 => 'b',
        Zone::BlueHole => 'c',
        Zone::Flats if patch + fine * 0.3 > 0.28 => 'g',
        Zone::Flats if fine > 0.45 => 'd',
        Zone::Flats => 'c',
        Zone::Kelp if patch > 0.2 && fine > 0.3 => 'g',
        Zone::Kelp if patch > 0.2 => 'g',
        Zone::Kelp if fine > 0.4 => 'c',
        Zone::Kelp => 'b',
        Zone::Graveyard if patch > 0.35 => 'b',
        Zone::Graveyard if fine > 0.4 => 'c',
        Zone::Graveyard => 'b',
        Zone::Wall if patch > 0.2 => 'M',
        Zone::Wall if fine > 0.4 => 'b',
        Zone::Wall => 'b',
        Zone::Hollows if patch > 0.35 => '2',
        Zone::Hollows if fine > 0.4 => 'M',
        Zone::Hollows if fine < -0.4 => 'L',
        Zone::Hollows => 'M',
        Zone::Vents if fine > 0.6 => 'p',
        Zone::Vents if patch > 0.1 && fine < -0.3 => 'M',
        Zone::Vents if patch > 0.1 => 'M',
        Zone::Vents if fine < -0.4 => 'b',
        Zone::Vents => 'a',
        Zone::Lantern => 'c',
        Zone::Trench if patch > 0.55 => 'a',
        Zone::Trench if fine > 0.35 => 'M',
        Zone::Trench if fine < -0.45 => 'L',
        Zone::Trench => 'M',
    }
}

pub(crate) fn middle(i: i32, j: i32) -> (f32, f32) {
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
pub(crate) fn floor_keys(ground: &Ground) -> Vec<char> {
    let at = |i: i32, j: i32| ground.corner(i, j);
    let mut keys: Vec<char> = (0..COLUMNS * ROWS)
        .map(|n| {
            let (i, j) = (n % COLUMNS, n / COLUMNS);
            if ground.apart(i, j) { cell_key(&at, i, j) } else { ground.key((i, j)) }
        })
        .collect();
    for _ in 0..3 {
        let was = keys.clone();
        for (n, key) in keys.iter_mut().enumerate() {
            let (i, j) = (n as i32 % COLUMNS, n as i32 / COLUMNS);
            // The others' edges are cut where their fields have them.
            if !ground.apart(i, j) {
                continue;
            }
            let beside: Vec<char> = [(i - 1, j), (i + 1, j), (i, j - 1), (i, j + 1)]
                .into_iter()
                .filter(|(i, j)| (0..COLUMNS).contains(i) && (0..ROWS).contains(j))
                .map(|(i, j)| was[(j * COLUMNS + i) as usize])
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
fn sea_land(ground: &Ground) -> String {
    let (across, down) = (COLUMNS + 1, ROWS + 1);
    let at = |i: i32, j: i32| ground.corner(i, j);
    let mut text = format!(
        "# Abyss Miner's floor, written by `cargo run -q --release --example seabed`\n\
         # from `abyss::seabed::sea_land`. A test fails when this file is not that.\n\
         land sea\ncell {CELL}\npiece {}\nheights {across} {down}\n",
        ground::PIECE,
    );
    for j in 0..down {
        for i in 0..across {
            let _ = write!(text, "{}{}", if i > 0 { " " } else { "" }, at(i, j).0);
        }
        text.push('\n');
    }
    text.push_str("keys\n");
    for row in ground.keys.chunks(COLUMNS as usize) {
        text.extend(row);
        text.push('\n');
    }
    text
}

/// `sea.land` with the floor's heights and one key everywhere: enough for what stands
/// on the floor to be worked from, which the rest of the files are worked from.
pub fn bare_land() -> String {
    let (across, down) = (COLUMNS + 1, ROWS + 1);
    let mut text = format!("land sea\ncell {CELL}\npiece {}\nheights {across} {down}\n", ground::PIECE);
    for j in 0..down {
        let row: Vec<String> = (0..across).map(|i| corner_height(i, j).to_string()).collect();
        text.push_str(&row.join(" "));
        text.push('\n');
    }
    text.push_str("keys\n");
    for _ in 0..ROWS {
        text.extend((0..COLUMNS).map(|_| 'c'));
        text.push('\n');
    }
    text
}

/// The cells a side of one solid of `trim.mesh`: of the cut corners, and of
/// the layers. A solid has 256 corners at the most.
pub const TRIM_PIECE: i32 = 6;
const LAYER_PIECE: i32 = 6;

/// The most corners and triangles of a solid of a mesh file.
const MAX_CORNERS: usize = 256;
const MAX_TRIANGLES: usize = 512;

/// How far the trim lies off the ground, so the ground never shows through.
const TRIM_LIFT: f32 = 0.14;
/// And its layers, which lie on what is steep.
const LAYER_LIFT: f32 = 0.22;

/// How far a cut corner reaches over the edges of its cell onto what has its
/// color already, of a cell, so no line shows between the two.
const TRIM_OVER: f32 = 0.04;

/// `trim.mesh`: what is laid on the floor, thin as paint: where its kinds of
/// ground meet, and the layers of its cliffs. A land has one color a cell, so
/// each of the open floor's triangles is cut by [`Patches::parts`](crate::patches::Patches::parts),
/// and what is not as the land draws it is laid over it. By the tunnels and out
/// of the water only the corners of the cells are cut off, half a cell deep,
/// and an edge that runs on along the grid winds a little to each side of it.
/// The solids are `trim_COLUMN_ROW` and, the layers, `layer_COLUMN_ROW` of
/// [`TRIM_PIECE`] and [`LAYER_PIECE`] cells a side, each with its origin on the
/// ground at its first corner, and `trim2_COLUMN_ROW` and so on where one does
/// not hold it all.
fn trim_mesh(ground: &Ground, baked: &mut String) -> String {
    let at = |i: i32, j: i32| ground.corner(i, j);
    let keys = &ground.keys;
    let key = |i: i32, j: i32| {
        let on = (0..COLUMNS).contains(&i) && (0..ROWS).contains(&j);
        on.then(|| keys[(j * COLUMNS + i) as usize])
    };
    let mut text = String::from(
        "# The corners of the patches of Abyss Miner's floor, written by\n\
         # `cargo run -q --release --example seabed` from `abyss::seabed::trim_mesh`.\n\
         # A test fails when this file is not that.\n",
    );
    let squares = |size: i32| {
        let (across, down) = ((COLUMNS + size - 1) / size, (ROWS + size - 1) / size);
        (0..down).flat_map(move |row| (0..across).map(move |column| (column, row)))
    };
    // The open floor cut where its kinds meet, two triangles a cell, and what
    // the land draws each as.
    let index = |(i, j, half): (i32, i32, usize)| (j * COLUMNS + i) as usize * 2 + half;
    let tris: Vec<(i32, i32, usize)> = (0..COLUMNS * ROWS * 2).map(|n| (n / 2 % COLUMNS, n / 2 / COLUMNS, (n % 2) as usize)).collect();
    let bands: Vec<u8> = tris.iter().map(|&tri| ground.band(tri)).collect();
    let parts: Vec<Vec<Part>> = (tris.iter())
        .map(|&(i, j, half)| {
            let (x, y) = middle(i, j);
            if ground.apart(i, j) || from_shore(f64::from(x), f64::from(y)) < -40.0 {
                return Vec::new();
            }
            let place = |(a, b): (i32, i32)| vec2(((i + a) * CELL) as f32, ((j + b) * CELL) as f32);
            ground.patches.parts(ground::HALVES[half].map(place))
        })
        .collect();
    // Whether the land draws a part itself, in a triangle.
    let bare = |tri: (i32, i32, usize), part: &Part| {
        key(tri.0, tri.1) == Some(ground.key_of(part.class, (tri.0, tri.1)))
            && part.shade == bands[index(tri)]
            && ground::hue(part.class) == 0
    };
    let on = |(i, j, _): &(i32, i32, usize)| (0..COLUMNS).contains(i) && (0..ROWS).contains(j);
    // What the land draws as it is is laid too beside what is laid on ground of
    // another kind: that is a hair off the ground, which would show under its
    // edge as a line of dots.
    // So it is where the two only share a corner: a dot, there.
    let spots_of = |(i, j, half): (i32, i32, usize)| ground::HALVES[half].map(|(a, b)| ((j + b) * (COLUMNS + 1) + i + a) as usize);
    let mut under: Vec<Vec<char>> = vec![Vec::new(); ((COLUMNS + 1) * (ROWS + 1)) as usize];
    for &tri in &tris {
        if parts[index(tri)].iter().any(|part| !bare(tri, part)) {
            let own = keys[index(tri) / 2];
            for spot in spots_of(tri) {
                if !under[spot].contains(&own) {
                    under[spot].push(own);
                }
            }
        }
    }
    let meets = |tri: (i32, i32, usize), part: &Part| {
        let own = Some(ground.key_of(part.class, (tri.0, tri.1)));
        if spots_of(tri).into_iter().any(|spot| under[spot].iter().any(|&key| Some(key) != own)) {
            return true;
        }
        patches::beside(tri).into_iter().filter(on).any(|other| {
            parts[index(other)].iter().any(|beyond| {
                let same = (beyond.class, beyond.shade) == (part.class, part.shade);
                !bare(other, beyond) && (same || key(other.0, other.1) != own)
            })
        })
    };
    // What is laid on each triangle, to a tenth of a unit, and all its corners.
    let laid: Vec<Vec<(&Part, Vec<Tenths>)>> = (tris.iter())
        .map(|&tri| {
            let of = parts[index(tri)].iter().filter(|part| !bare(tri, part) || meets(tri, part));
            of.map(|part| (part, part.shape.iter().map(|&at| patches::kept(patches::tenths(at), tri)).collect())).collect()
        })
        .collect();
    let corners: Vec<Vec<Tenths>> = laid.iter().map(|of| of.iter().flat_map(|(_, shape)| shape.iter().copied()).collect()).collect();
    // A sheet with nothing laid beyond its triangle's edge ends on the land and
    // not over it: where the ground turns down there, the sheet's dark underside
    // was seen over the near side, a line along every ridge. The land under such
    // an edge has the sheet's own color, by `meets`, so none shows for it.
    let ends = Ends::new(&tris, &laid);
    let kinds = [("trim", TRIM_PIECE), ("layer", LAYER_PIECE)];
    for (name, size, (column, row)) in kinds.iter().flat_map(|&(name, size)| squares(size).map(move |at| (name, size, at))) {
        let (ci, cj) = (column * size, row * size);
        let mut solid = Trim {
            origin: vec3((ci * CELL) as f32, (cj * CELL) as f32, at(ci, cj).0 as f32),
            faces: Vec::new(),
            ground,
            cell: (0, 0),
            lowered: 0.0,
        };
        for (i, j) in (cj..cj + size).flat_map(|j| (ci..ci + size).map(move |i| (i, j))) {
            let Some(own) = key(i, j) else {
                continue;
            };
            solid.cell = (i, j);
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
                if high - low > LAYERED && low < 0 && ground::kind(own) == ground::Kind::Rock {
                    // Fainter the less steep, so a layer fades out of the cliff
                    // and does not end.
                    let share = ((high - low - LAYERED) as f32 / 20.0).clamp(0.15, 1.0);
                    for half in halves {
                        layers(half, by_rim, |band, dark| {
                            solid.lowered = dark * share;
                            solid.lay_layer(half, band, own);
                        });
                    }
                }
                continue;
            }
            // The open floor: what of each triangle is not as the land draws it.
            if !ground.apart(i, j) {
                for (half, which) in halves.into_iter().zip(0..) {
                    let tri = (i, j, which);
                    if laid[index(tri)].is_empty() {
                        continue;
                    }
                    let round: Vec<Tenths> =
                        patches::beside(tri).into_iter().filter(on).flat_map(|other| corners[index(other)].iter().copied()).collect();
                    let edges = half.map(|at| patches::tenths(at.ground()));
                    for (part, shape) in &laid[index(tri)] {
                        let shape = patches::welded(shape, &corners[index(tri)], &round, edges);
                        solid.lowered = SHADES[part.shade as usize];
                        let shape = ends.raised(tri, &shape);
                        let low = |at: Tenths| ends.at(tri, at);
                        solid.lay_class(half, which, &shape, &low, part.class, ground.key_of(part.class, (i, j)));
                    }
                }
                solid.lowered = 0.0;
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
        solid.write(name, (column, row), &mut text, baked);
    }
    text
}

/// Where what is laid on the open floor ends on the edge of a triangle, with
/// nothing laid beside it.
struct Ends {
    /// For each triangle and each of its edges, from where to where it is
    /// covered, in tenths of a unit from the edge's first corner.
    covered: Vec<[Vec<[i32; 2]>; 3]>,
    /// The corners of the grid where one of the edges that meet there is an end.
    corners: Vec<bool>,
}

impl Ends {
    const SIDE: i32 = CELL * 10;

    fn new(tris: &[(i32, i32, usize)], laid: &[Vec<(&Part, Vec<Tenths>)>]) -> Ends {
        let covered = (tris.iter().zip(laid))
            .map(|(&tri, of)| {
                let mut edges: [Vec<[i32; 2]>; 3] = Default::default();
                for (_, shape) in of {
                    for (n, &one) in shape.iter().enumerate() {
                        let two = shape[(n + 1) % shape.len()];
                        for (edge, spans) in edges.iter_mut().enumerate() {
                            if let (Some(a), Some(b)) = (Self::along(tri, edge, one), Self::along(tri, edge, two)) {
                                spans.push([a.min(b), a.max(b)]);
                            }
                        }
                    }
                }
                edges
            })
            .collect();
        let mut ends = Ends { covered, corners: vec![false; ((COLUMNS + 1) * (ROWS + 1)) as usize] };
        for &tri in tris {
            for edge in 0..3 {
                for (n, to) in [(0, 1), (1, Self::SIDE - 1)] {
                    if ends.one_sided(tri, edge, to) {
                        let (i, j) = Self::edges(tri)[edge][n];
                        ends.corners[(j * (COLUMNS + 1) + i) as usize] = true;
                    }
                }
            }
        }
        ends
    }

    /// The edges of a triangle in the order of [`patches::beside`], each from
    /// its first corner to its last, so the same from both its sides.
    fn edges((i, j, half): (i32, i32, usize)) -> [[(i32, i32); 2]; 3] {
        let (first, last) = ((i, j), (i + 1, j + 1));
        match half {
            0 => [[first, (i + 1, j)], [(i + 1, j), last], [first, last]],
            _ => [[first, (i, j + 1)], [(i, j + 1), last], [first, last]],
        }
    }

    /// How far along an edge a place is, if it is on it.
    fn along(tri: (i32, i32, usize), edge: usize, at: Tenths) -> Option<i32> {
        let [(ai, aj), (bi, bj)] = Self::edges(tri)[edge];
        let (x, y) = (at[0] - ai * Self::SIDE, at[1] - aj * Self::SIDE);
        let on = match (bi - ai, bj - aj) {
            (1, 0) => y == 0,
            (0, 1) => x == 0,
            _ => x == y,
        };
        on.then_some(x.max(y))
    }

    /// Whether only one of the two triangles at an edge has something laid on it
    /// at a place along it.
    fn one_sided(&self, tri: (i32, i32, usize), edge: usize, to: i32) -> bool {
        let on = |(i, j, half): (i32, i32, usize), edge: usize| {
            let there = (0..COLUMNS).contains(&i) && (0..ROWS).contains(&j);
            there && self.covered[(j * COLUMNS + i) as usize * 2 + half][edge].iter().any(|&[from, end]| from <= to && to <= end)
        };
        // Across an edge the other's first two are the other way round.
        on(tri, edge) != on(patches::beside(tri)[edge], [1, 0, 2][edge])
    }

    /// How far over the land a corner is where a sheet ends: a corner of the
    /// land's own is on it, and one along an edge a hair under it, or the
    /// rounding of its place had it over a ridge as a dot.
    fn lift(at: Tenths) -> f32 {
        if at.iter().all(|v| v % Self::SIDE == 0) { 0.0 } else { -0.02 }
    }

    /// A shape with one more corner on each side that goes from one end to
    /// another and is none itself: it would lie on the land all the way between,
    /// which would show there in its own color.
    fn raised(&self, tri: (i32, i32, usize), shape: &[Tenths]) -> Vec<Tenths> {
        let mut whole = Vec::new();
        for (n, &one) in shape.iter().enumerate() {
            whole.push(one);
            let two = shape[(n + 1) % shape.len()];
            // The same from both its sides.
            let middle = [0, 1].map(|n| (one[n] + two[n]).div_euclid(2));
            let is_end = (0..3).any(|edge| {
                let on = [one, two, middle].map(|at| Self::along(tri, edge, at));
                matches!(on, [Some(_), Some(_), Some(to)] if self.one_sided(tri, edge, to))
            });
            if !is_end && middle != one && middle != two && self.at(tri, one) && self.at(tri, two) && !self.at(tri, middle) {
                whole.push(middle);
            }
        }
        whole
    }

    /// Whether what is laid on a triangle ends at a corner of it.
    fn at(&self, tri: (i32, i32, usize), at: Tenths) -> bool {
        if at[0] % Self::SIDE == 0 && at[1] % Self::SIDE == 0 {
            return self.corners[(at[1] / Self::SIDE * (COLUMNS + 1) + at[0] / Self::SIDE) as usize];
        }
        (0..3).any(|edge| Self::along(tri, edge, at).is_some_and(|to| self.one_sided(tri, edge, to - 1) || self.one_sided(tri, edge, to + 1)))
    }
}

/// The files of the floor, all worked from its shape at once.
pub struct FloorFiles {
    pub land: String,
    pub trim: String,
    pub caves: String,
    pub baked: String,
}

pub fn floor_files() -> FloorFiles {
    let ground = Ground::new();
    let mut baked = String::from(
        "# How much of the light reaches each triangle of Abyss Miner's floor, written by\n\
         # `cargo run -q --release --example seabed` from `abyss::ground`.\n\
         # A test fails when this file is not that.\n",
    );
    baked.push_str(&ground.baked_land());
    let trim = trim_mesh(&ground, &mut baked);
    let caves = caves_mesh(&ground, &mut baked);
    FloorFiles { land: sea_land(&ground), trim, caves, baked }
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

/// A corner's name by its number: a letter, and then one more letter or digit.
/// There are half a million of them in the file.
fn short_name(index: usize) -> String {
    let mut name = String::from((b'a' + (index % 26) as u8) as char);
    name.extend((index / 26).checked_sub(1).and_then(|more| char::from_digit(more as u32, 36)));
    name
}

/// A face as it is laid: its corners off the piece's first, in 50ths of a unit,
/// its key, the turn of its hue and its sun.
type Laid = ([[i32; 3]; 3], char, i32, u16);

/// The most solids a piece of the trim is written as.
const TRIMS: usize = 5;

/// The prefix of the names of a piece's solids: its first's, and those of what
/// did not go into it.
const fn trim_names(name: &str) -> [&'static str; TRIMS] {
    match name.as_bytes()[0] {
        b't' => ["trim_", "trim2_", "trim3_", "trim4_", "trim5_"],
        _ => ["layer_", "layer2_", "layer3_", "layer4_", "layer5_"],
    }
}

/// One piece of `trim.mesh` as it is made.
struct Trim<'a> {
    origin: Vec3,
    faces: Vec<Laid>,
    ground: &'a Ground,
    /// The cell what is laid is in.
    cell: (i32, i32),
    /// The steps what is laid is darker than the ground there would be.
    lowered: f32,
}

impl Trim<'_> {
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

    /// Lays a flat shape with no dents of the ground's own colors on a triangle
    /// of the floor, its corners' places along the ground, `lift` off it.
    fn lay(&mut self, on: [Vec3; 3], shape: &[Vec2], lift: f32, key: char) {
        let class = match ground::kind(key) {
            ground::Kind::Weed if key == ground::BED => Class::Weed,
            _ => Class::Sand,
        };
        let ground = self.ground;
        self.put(on, shape, (lift, key, ground::hue(class)), |cell, half, at, rises| {
            ground.level(key, (cell.0, cell.1, half), at, rises)
        });
    }

    /// Lays a layer of a cliff.
    fn lay_layer(&mut self, on: [Vec3; 3], shape: &[Vec2], key: char) {
        let ground = self.ground;
        self.put(on, shape, (LAYER_LIFT, key, 0), |cell, half, at, rises| ground.level(key, (cell.0, cell.1, half), at, rises));
    }

    /// Lays a part of a triangle of the open floor, the cell's first or second
    /// half, all of it as light as the middle of that half. It lies on the land
    /// itself at the corners that are `low`.
    fn lay_class(&mut self, on: [Vec3; 3], half: usize, shape: &[Tenths], low: &dyn Fn(Tenths) -> bool, class: Class, key: char) {
        let ground = self.ground;
        let middle = (on[0] + on[1] + on[2]).ground() * (1.0 / 3.0);
        let rises = ground::rises(on);
        let level = ground.level_of(class, (self.cell.0, self.cell.1, half), middle, rises) - self.lowered;
        let sun = ground::sun_for(key, rises, level);
        let there = |at: Tenths| vec2(at[0] as f32, at[1] as f32) * 0.1;
        let laid = |at: Tenths| self.place(on, rises, there(at), if low(at) { Ends::lift(at) } else { TRIM_LIFT });
        let mut faces: Vec<[[i32; 3]; 3]> = Vec::new();
        let cut = patches::triangles(shape);
        // A cut from one low corner to another would have it on the land all
        // along the cut: then it is cut from its middle, which is over it.
        let side = |a: Tenths, b: Tenths| (0..shape.len()).any(|n| [[a, b], [b, a]].contains(&[shape[n], shape[(n + 1) % shape.len()]]));
        let dips = cut.iter().any(|three| {
            three.iter().all(|&at| low(at)) || (0..3).any(|n| low(three[n]) && low(three[(n + 1) % 3]) && !side(three[n], three[(n + 1) % 3]))
        });
        let area: f32 = cut.iter().map(|three| self.wide(three.map(laid))).sum();
        if !dips {
            faces.extend(cut.iter().map(|three| three.map(laid)));
        } else if area < 2.0 {
            // Too thin to have a middle: over the land by a hair.
            faces.extend(cut.iter().map(|three| three.map(|at| self.place(on, rises, there(at), 0.03))));
        } else {
            let middle = shape.iter().fold(Vec2::ZERO, |sum, &at| sum + there(at)) * (1.0 / shape.len() as f32);
            let middle = self.place(on, rises, middle, TRIM_LIFT);
            faces.extend((0..shape.len()).map(|n| [laid(shape[n]), laid(shape[(n + 1) % shape.len()]), middle]));
        }
        // Nothing of no width: what is thinner than a pixel ever is.
        faces.retain(|&face| self.wide(face) > 0.02);
        self.faces.extend(faces.into_iter().map(|face| (face, key, ground::hue(class), sun)));
    }

    /// Twice the area of a face, seen from above.
    fn wide(&self, corners: [[i32; 3]; 3]) -> f32 {
        let [a, b, c] = corners.map(|[x, y, _]| vec2(x as f32, y as f32) * 0.02);
        let (one, two) = (b - a, c - a);
        (one.x * two.y - one.y * two.x).abs()
    }

    /// A place on a triangle's plane, `lift` over it, as it is written.
    ///
    /// Straight up, so that what lies on two triangles shares the corners on
    /// the edge between them. Each off along its own way, they came apart
    /// where the ground folds, and it showed through as a line of dots.
    fn place(&self, on: [Vec3; 3], rises: Vec2, at: Vec2, lift: f32) -> [i32; 3] {
        let lifted = at.at_height(on[0].z + rises.dot(at - on[0].ground()) + lift) - self.origin;
        // A height half way between two is the same one from both sides.
        [lifted.x, lifted.y, lifted.z + 0.0003].map(|v| (v * 50.0).round() as i32)
    }

    fn put(
        &mut self,
        on: [Vec3; 3],
        shape: &[Vec2],
        (lift, key, hue): (f32, char, i32),
        level: impl Fn((i32, i32), usize, Vec2, Vec2) -> f32,
    ) {
        let rises = ground::rises(on);
        // To a tenth along the ground, and there on the plane.
        let corners: Vec<[i32; 3]> = (shape.iter())
            .map(|&at| self.place(on, rises, vec2((at.x * 10.0).round(), (at.y * 10.0).round()) * 0.1, lift))
            .collect();
        let place = |[x, y, z]: [i32; 3]| vec3(x as f32, y as f32, z as f32) * 0.02;
        for pair in corners[1..].windows(2) {
            let (a, b, c) = (place(corners[0]), place(pair[0]), place(pair[1]));
            // A sliver is left out: none is ever a pixel wide.
            if self.wide([corners[0], pair[0], pair[1]]) < 0.4 {
                continue;
            }
            // So is one whose middle lies past the edge of the triangle: it is
            // as thin, and the ground beyond may rise over it.
            let middle = ((a + b + c) * (1.0 / 3.0) + self.origin - on[0]).ground();
            let lower = middle.y > middle.x;
            if middle.x.min(middle.y) < 0.0 || middle.x.max(middle.y) > CELL as f32 || lower != (on[1].y > on[0].y) {
                continue;
            }
            let level = level(self.cell, usize::from(lower), middle + on[0].ground(), rises) - self.lowered;
            self.faces.push(([corners[0], pair[0], pair[1]], key, hue, ground::sun_for(key, rises, level)));
        }
    }

    /// Writes the piece, as many solids as its corners need.
    fn write(&self, name: &str, (column, row): (i32, i32), text: &mut String, baked: &mut String) {
        let mut rest = &self.faces[..];
        for prefix in trim_names(name) {
            if rest.is_empty() {
                return;
            }
            let mut places: BTreeMap<[i32; 3], usize> = BTreeMap::new();
            let (mut corners, mut faces, mut suns) = (String::new(), String::new(), Vec::new());
            for (three, key, hue, sun) in rest {
                let fresh = three.iter().filter(|place| !places.contains_key(*place)).count();
                if places.len() + fresh > MAX_CORNERS || suns.len() == MAX_TRIANGLES {
                    break;
                }
                faces.push_str("triangle");
                for place in three {
                    let next = places.len();
                    let index = *places.entry(*place).or_insert_with(|| {
                        let [x, y, z] = place.map(|v| f64::from(v) / 50.0);
                        let _ = writeln!(corners, "corner {} {x} {y} {z}", short_name(next));
                        next
                    });
                    let _ = write!(faces, " {}", short_name(index));
                }
                let _ = match hue {
                    0 => writeln!(faces, " {key}"),
                    hue => writeln!(faces, " {key} nudge {hue} 0"),
                };
                suns.push(*sun);
            }
            rest = &rest[suns.len()..];
            let _ = write!(text, "\nsolid {prefix}{column}_{row}\n{corners}{faces}");
            ground::baked_line(baked, &format!("{prefix}{column}_{row}"), &suns);
        }
        assert!(rest.is_empty(), "{name} {column} {row} needs more than {TRIMS} solids");
    }
}

/// How far a cell's corners differ, at least, for its rock to show layers.
const LAYERED: i32 = 32;

/// The layers of the rock: where each dark one starts and ends going up, of
/// every [`LAYERS_OVER`] units, and how many steps darker it is.
const LAYERS: [(f32, f32, f32); 2] = [(10.0, 24.0, 0.75), (104.0, 111.0, 0.6)];
const LAYERS_OVER: f32 = 190.0;

/// Gives `lay` what of a triangle of the floor lies in each dark layer: the
/// layers are level but for a slow wave, so they run on from cell to cell. With
/// `few`, for the long wall of the crater's rim, only the thick ones.
fn layers(half: [Vec3; 3], few: bool, mut lay: impl FnMut(&[Vec2], f32)) {
    let height = half.map(|at| {
        at.z + 16.0 * noise(f64::from(at.x), f64::from(at.y), 150.0, 91) as f32
            + 5.0 * noise(f64::from(at.x), f64::from(at.y), 40.0, 92) as f32
    });
    let low = height[0].min(height[1]).min(height[2]);
    let high = height[0].max(height[1]).max(height[2]);
    let first = (low / LAYERS_OVER).floor() as i32;
    let last = (high / LAYERS_OVER).floor() as i32;
    let kinds = if few { &LAYERS[..1] } else { &LAYERS[..] };
    for (from, to, dark) in (first..=last).flat_map(|n| {
        let foot = n as f32 * LAYERS_OVER;
        kinds.iter().map(move |(a, b, dark)| (a + foot, b + foot, *dark))
    }) {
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
            lay(&shape, dark);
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
fn caves_mesh(ground: &Ground, baked: &mut String) -> String {
    let at = |i: i32, j: i32| ground.corner(i, j);
    let sheet = |i: i32, j: i32| {
        if (0..COLUMNS).contains(&i) && (0..ROWS).contains(&j) {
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
    let (across, down) = ((COLUMNS + CAVE_PIECE - 1) / CAVE_PIECE, (ROWS + CAVE_PIECE - 1) / CAVE_PIECE);
    for row in 0..down {
        for column in 0..across {
            let (ci, cj) = (column * CAVE_PIECE, row * CAVE_PIECE);
            let mut faces: Vec<Face> = Vec::new();
            let mut under_faces: Vec<Face> = Vec::new();
            let mut suns: Vec<u16> = Vec::new();
            for j in cj..cj + CAVE_PIECE {
                for i in ci..ci + CAVE_PIECE {
                    let Some(cell) = sheet(i, j) else {
                        continue;
                    };
                    let places = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)];
                    let under = |n: usize| (places[n].0, places[n].1, cell[n].0);
                    let top = |n: usize| (places[n].0, places[n].1, cell[n].1);
                    // Its top is ground as the floor is.
                    let key = ground.key((i, j));
                    for half in 0..2 {
                        suns.push(ground.sun_of(key, (i, j, half), 0.0, |i, j| {
                            let n = places.iter().position(|place| *place == (i, j)).unwrap_or(0);
                            cell[n].1 as f32
                        }));
                    }
                    let (from, to) = span(cell.map(|c| c.0));
                    let dark = match mixed(i, j, 12) % 100 {
                        0..=13 => 'M',
                        14..=21 if to - from <= STEEP => '2',
                        _ => 'L',
                    };
                    faces.push(([top(0), top(1), top(3)], key));
                    faces.push(([top(0), top(3), top(2)], key));
                    under_faces.push(([under(0), under(1), under(3)], dark));
                    under_faces.push(([under(0), under(3), under(2)], dark));
                    // The rock's edge at a way in.
                    for (a, b, ni, nj) in [
                        (0, 1, i, j - 1),
                        (2, 3, i, j + 1),
                        (0, 2, i - 1, j),
                        (1, 3, i + 1, j),
                    ] {
                        let outside = |n: usize| at(places[n].0, places[n].1).1 == Over::None;
                        if sheet(ni, nj).is_none() && !(outside(a) && outside(b)) {
                            under_faces.push(([top(a), top(b), under(b)], 'M'));
                            under_faces.push(([top(a), under(b), under(a)], 'M'));
                        }
                    }
                }
            }
            faces.append(&mut under_faces);
            if faces.is_empty() {
                continue;
            }
            suns.resize(faces.len(), ground::WHOLE);
            ground::baked_line(baked, &format!("cave_{column}_{row}"), &suns);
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
    let side = (cells * CELL) as f32;
    (assets().meshes())
        .filter_map(|mesh| {
            let (column, row) = mesh.name().strip_prefix(prefix)?.split_once('_')?;
            let (column, row): (i32, i32) = (column.parse().ok()?, row.parse().ok()?);
            Some((mesh.name(), vec3(column as f32 * side, row as f32 * side, 0.0)))
        })
        .collect()
}

/// What is laid on each cell of the open floor: which of [`trim_solids`], and
/// which of its triangles.
pub(crate) fn laid_on(i: u32, j: u32) -> impl Iterator<Item = (&'static str, Vec3, usize)> {
    type Cells = (Vec<u32>, Vec<(u16, u16)>);
    static LAID: OnceLock<Cells> = OnceLock::new();
    let (starts, faces) = LAID.get_or_init(|| {
        let mut all: Vec<(u32, (u16, u16))> = Vec::new();
        for (solid, &(name, at, _)) in trim_solids().iter().enumerate().filter(|(_, solid)| solid.0.starts_with("trim")) {
            let Some(mesh) = assets().mesh(name) else {
                continue;
            };
            for (face, facet) in mesh.triangles().iter().enumerate() {
                let middle = facet.corners.iter().fold(at.ground(), |sum, &corner| {
                    let corner = &mesh.corners()[corner];
                    sum + vec2(corner.x, corner.y) * (1.0 / 3.0)
                });
                let cell = |v: f32, cells: i32| ((v / CELL as f32) as i32).clamp(0, cells - 1);
                all.push(((cell(middle.y, ROWS) * COLUMNS + cell(middle.x, COLUMNS)) as u32, (solid as u16, face as u16)));
            }
        }
        all.sort_unstable();
        let mut starts = vec![0; (COLUMNS * ROWS) as usize + 1];
        for (cell, _) in &all {
            starts[*cell as usize + 1] += 1;
        }
        for cell in 1..starts.len() {
            starts[cell] += starts[cell - 1];
        }
        (starts, all.into_iter().map(|(_, face)| face).collect())
    });
    let cell = (j * COLUMNS as u32 + i) as usize;
    faces[starts[cell] as usize..starts[cell + 1] as usize].iter().map(|&(solid, face)| {
        let (name, at, _) = trim_solids()[solid as usize];
        (name, at, face as usize)
    })
}

/// The solids of `trim.mesh`, each with its place and half its side.
fn trim_solids() -> &'static [(&'static str, Vec3, f32)] {
    static SOLIDS: OnceLock<Vec<(&'static str, Vec3, f32)>> = OnceLock::new();
    SOLIDS.get_or_init(|| {
        (trim_names("trim").map(|name| (name, TRIM_PIECE)).into_iter())
            .chain(trim_names("layer").map(|name| (name, LAYER_PIECE)))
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
        (assets().meshes())
            .map(|mesh| {
                let (low, high) = mesh.bounds();
                let (low, high) = (vec3(low[0], low[1], low[2]), vec3(high[0], high[1], high[2]));
                (mesh.name(), ((low + high) * 0.5, (high - low).length() * 0.5))
            })
            .collect()
    });
    balls.get(name).copied().unwrap_or((Vec3::ZERO, 400.0))
}

/// The height of the lowest corner of a solid of the assets.
fn ball_low(name: &str) -> f32 {
    let (middle, _) = ball_of(name);
    middle.z * 2.0 - size_of(name).1
}

/// How far a solid of the assets reaches from its upright line, along x or y,
/// and how high its top is.
pub(crate) fn size_of(name: &str) -> (f32, f32) {
    static SIZES: OnceLock<BTreeMap<&'static str, (f32, f32)>> = OnceLock::new();
    let sizes = SIZES.get_or_init(|| {
        (assets().meshes())
            .map(|mesh| {
                let (low, high) = mesh.bounds();
                let wide = [-low[0], -low[1], high[0], high[1]].into_iter().fold(0.0, f32::max);
                (mesh.name(), (wide, high[2]))
            })
            .collect()
    });
    sizes.get(name).copied().unwrap_or((0.0, 0.0))
}

/// How far from its upright line a solid of the assets stands on the ground:
/// its corners within two units of its lowest.
pub(crate) fn foot_of(name: &str) -> f32 {
    static FEET: OnceLock<BTreeMap<&'static str, f32>> = OnceLock::new();
    let feet = FEET.get_or_init(|| {
        (assets().meshes())
            .map(|mesh| {
                let low = mesh.bounds().0[2] + 2.0;
                let foot = mesh.corners().iter().filter(|corner| corner.height <= low);
                (mesh.name(), foot.map(|corner| vec2(corner.x, corner.y).length()).fold(0.0, f32::max))
            })
            .collect()
    });
    feet.get(name).copied().unwrap_or(0.0)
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
    Garnet,
    Jade,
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

    pub const ALL: [Ore; 9] = [
        Ore::Scrap,
        Ore::Kelp,
        Ore::Silica,
        Ore::Copper,
        Ore::Garnet,
        Ore::Jade,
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
            Ore::Copper | Ore::Garnet => 2,
            Ore::Jade => 3,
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
            Ore::Garnet => "GARNET",
            Ore::Jade => "JADE",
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
            Ore::Garnet => "shard_garnet",
            Ore::Jade => "shard_jade",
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
            Ore::Garnet => &["ore_garnet"],
            Ore::Jade => &["ore_jade"],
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
            Ore::Garnet => Color::rgb(255, 72, 88),
            Ore::Jade => Color::rgb(110, 240, 140),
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
    /// What grows in the gardens of the slope ([`crate::gardens`]).
    SeaPen,
    FeatherStar,
    Gorgon,
    GlassSponge,
    BlackCoral,
    TubeAnemone,
    /// Soft coral that hangs from a cave's roof: its foot is up there.
    Droop,
    Net,
    /// The corals of the second reef, `scripts/art_atoll.py`.
    Rose,
    Candles,
    Antlers,
    Dome,
    Plume,
    /// Lanterns of coral, which give a warm light at night.
    Glim,
    /// A torn piece of a hull, cut like a node, a plate at a time.
    Hulk,
    /// A stone with four shards of ore, which a cutter or a laser cuts.
    Node(Ore),
    /// One piece lying loose, which a diver picks up by hand.
    Loose(Ore),
}

impl Stands {
    /// How dark, in steps, it makes the ground at its foot: nothing for what
    /// is gathered, since the dark would stay when it is gone.
    pub const fn darkens(self) -> f32 {
        match self {
            Stands::Node(_) | Stands::Loose(_) | Stands::Kelp | Stands::Pebbles | Stands::Star | Stands::Shell => 0.0,
            Stands::Hulk | Stands::FeatherStar | Stands::Droop | Stands::Net => 0.0,
            Stands::SeaPen | Stands::BlackCoral | Stands::TubeAnemone | Stands::Plume => 0.4,
            // So wide that a lean on the blue hole's steep rock would bring it far out.
            Stands::Gorgon => 0.12,
            Stands::Lit | Stands::Bulb | Stands::Lantern | Stands::GlowWeed | Stands::GlowCap | Stands::Glim | Stands::Ember => 0.0,
            Stands::Grass | Stands::Weed | Stands::Whip | Stands::Urchin | Stands::Worms => 0.4,
            Stands::RockA | Stands::RockB | Stands::RockC | Stands::Boulder | Stands::Stack | Stands::Spire => 1.0,
            _ => 0.75,
        }
    }

    /// Whether a player meets it where it is, not only sees it: what stops a
    /// ball and what is cut, picked up or aimed at.
    pub const fn is_met(self) -> bool {
        self.drum().is_some() || self.gives().is_some()
    }

    /// How far it leans the way the ground does, of the whole way: loose things
    /// lie as the ground lies, and what grows or was built up stands up. What a
    /// player meets is drawn where they meet it, which is upright.
    const fn leans(self) -> f32 {
        match self {
            _ if self.is_met() => 0.0,
            Stands::Pebbles | Stands::Shell | Stands::Star => 1.0,
            Stands::Plate | Stands::Crate | Stands::Barrel | Stands::Pipe | Stands::Clam => 1.0,
            Stands::Brain | Stands::Bush | Stands::Urchin => 0.75,
            _ if self.sways() => 0.0,
            _ if self.folds() => 0.0,
            _ => 0.35,
        }
    }

    /// Whether it warms the ground round it.
    pub const fn warms(self) -> bool {
        matches!(self, Stands::Vent | Stands::SmallVent | Stands::Ember)
    }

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
            // One in five gives light.
            Stands::SeaPen => &["sea_pen", "sea_pen_v", "sea_pen", "sea_pen_v", "sea_pen_lit"],
            Stands::FeatherStar => &["feather_star", "feather_star_g"],
            Stands::Gorgon => &["gorgon", "gorgon_v"],
            Stands::GlassSponge => &["glass_sponge"],
            Stands::BlackCoral => &["black_coral"],
            Stands::TubeAnemone => &["tube_anemone", "tube_anemone_o"],
            Stands::Droop => &["droop_coral", "droop_coral_w"],
            Stands::Net => &["net"],
            Stands::Rose => &["rose_coral", "rose_coral_c"],
            Stands::Candles => &["candle_coral", "candle_coral_l"],
            Stands::Antlers => &["elk_coral", "elk_coral_c"],
            Stands::Dome => &["moon_coral", "moon_coral_r"],
            Stands::Plume => &["sea_plume", "sea_plume_r"],
            Stands::Glim => &["glim_coral", "glim_coral", "glim_coral_r"],
            Stands::Hulk => &["hulk"],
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
            Stands::SeaPen => 28.0,
            Stands::FeatherStar => 13.0,
            Stands::Gorgon => 38.0,
            Stands::GlassSponge => 20.0,
            Stands::BlackCoral => 35.0,
            Stands::TubeAnemone => 13.0,
            Stands::Droop => 24.0,
            Stands::Net => 19.0,
            Stands::Rose => 17.0,
            Stands::Candles => 28.0,
            Stands::Antlers => 16.0,
            Stands::Dome => 18.0,
            Stands::Plume => 28.0,
            Stands::Glim => 12.0,
            Stands::Hulk => 24.0,
            Stands::Node(_) => 14.0,
            Stands::Loose(_) => 4.0,
        }
    }

    /// What a diver gathers from it.
    pub const fn gives(self) -> Option<Ore> {
        match self {
            Stands::Node(ore) | Stands::Loose(ore) => Some(ore),
            Stands::Hulk => Some(Ore::Scrap),
            Stands::Kelp => Some(Ore::Kelp),
            _ => None,
        }
    }

    /// Whether it is cut with a cutter or a laser.
    pub const fn is_cut(self) -> bool {
        matches!(self, Stands::Node(_) | Stands::Hulk)
    }

    /// How many pieces one cut of it gives: a plate of a hull is more than a shard.
    pub const fn pieces(self) -> u32 {
        match self {
            Stands::Hulk => 3,
            _ => 1,
        }
    }

    /// Whether it grows in the gardens of the slope, up from the floor.
    const fn is_garden(self) -> bool {
        matches!(self, Stands::SeaPen | Stands::Gorgon | Stands::GlassSponge | Stands::BlackCoral | Stands::TubeAnemone)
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
                    | Stands::Net
                    | Stands::Hulk
                    | Stands::Node(_)
                    | Stands::Loose(_)
            )
    }

    /// Whether the water moves it.
    const fn sways(self) -> bool {
        matches!(
            self,
            Stands::Kelp | Stands::GlowWeed | Stands::Grass | Stands::Whip | Stands::Weed | Stands::Bulb | Stands::Lantern
                | Stands::SeaPen | Stands::Gorgon | Stands::Droop | Stands::Plume
        )
    }
}

/// A thing that stands on the floor: where, what, its size in hundredths of
/// its solid's, and its turn in 64ths of a full turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub x: i32,
    pub y: i32,
    /// The height it stands at: the floor's, the top of the rock over a tunnel,
    /// or that of a rock a feather star sits on; for what hangs, the roof's.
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
        // The kelp of the east is of a color of its own.
        if self.stands == Stands::Kelp && self.x > FIRST {
            return "kelp_amber";
        }
        let names = self.stands.names();
        names[mixed(self.x, self.y, 23) as usize % names.len()]
    }

    pub fn scale(&self) -> f32 {
        self.size as f32 / 100.0
    }

    /// Whether it is a fan that holds to a wall and has no ground under it.
    fn on_wall(&self) -> bool {
        let rise = |off: Vec2| floor_height(self.x as f32 + off.x, self.y as f32 + off.y) - floor_height(self.x as f32 - off.x, self.y as f32 - off.y);
        self.stands == Stands::Gorgon && vec2(rise(vec2(4.0, 0.0)), rise(vec2(0.0, 4.0))).length() > 14.0
    }

    /// Whether the ground is heaped a little against its foot: not on the
    /// rock over a tunnel, which is no part of the floor.
    fn banked(&self) -> bool {
        let loose = matches!(self.stands, Stands::Loose(_) | Stands::Pebbles | Stands::Star | Stands::Shell);
        !loose && !self.on_wall() && self.z - floor_height(self.x as f32, self.y as f32) < 1.0
    }

    /// How it stands: leaned the way the ground lies, as far as such a thing
    /// leans, and sunk until none of its foot is over the ground. What a player
    /// meets is only bedded in.
    pub fn seat(&self) -> (Turn3, f32) {
        if self.stands.is_met() {
            return (Turn3::NONE, BEDDED);
        }
        // Its place is on the rock's top already.
        if self.stands == Stands::FeatherStar {
            return (Turn3::NONE, 0.0);
        }
        let at = vec2(self.x as f32, self.y as f32);
        // Any deeper, and its stem would be in the rock between its foot and its fan.
        if self.on_wall() {
            return (Turn3::NONE, 1.0);
        }
        // What hangs is let into the roof as far as that rises round its foot.
        if self.stands == Stands::Droop {
            let rises = (0..8).filter_map(|n| {
                let at = at + Vec2::from_angle(n as f32 * TAU / 8.0) * (4.0 * self.scale());
                roof(at.x, at.y).map(|(under, _)| under - self.z)
            });
            return (Turn3::NONE, -rises.fold(0.0, f32::max).min(6.0));
        }
        let wide = foot_of(self.name()) * self.scale();
        let on_rock = self.z - floor_height(at.x, at.y) > 1.0;
        let height = |off: Vec2| {
            let at = at + off;
            if on_rock { ground_height(at.x, at.y) } else { floor_height(at.x, at.y) }
        };
        let span = wide.max(3.0);
        let along = |off: Vec2| (height(off) - height(off * -1.0)) / (span * 2.0);
        let rises = vec2(along(vec2(span, 0.0)), along(vec2(0.0, span)));
        let share = self.stands.leans();
        let turn = ground::laid(rises, share);
        let deep = (0..8).map(|n| {
            let off = Vec2::from_angle(n as f32 * TAU / 8.0) * (wide * 0.85);
            self.z + rises.dot(off) * share - height(off)
        });
        (turn, 0.6 + deep.fold(0.0, f32::max).min(6.0))
    }

    /// How high the foot of a stone hangs over the ground on its lower side: it
    /// stands upright on a slope, with more rock under it there ([`draw`]).
    fn hangs(&self) -> f32 {
        let stone = self.stands.drum().is_some() && self.stands != Stands::Container || matches!(self.stands, Stands::Node(_));
        if !stone {
            return 0.0;
        }
        let at = vec2(self.x as f32, self.y as f32);
        let wide = foot_of(self.name()) * self.scale();
        let low = ball_low(self.name()) * self.scale() + self.z - BEDDED;
        let on_rock = self.z - floor_height(at.x, at.y) > 1.0;
        (0..12).fold(0.0, |most: f32, n| {
            let at = at + Vec2::from_angle(n as f32 * TAU / 12.0) * wide;
            most.max(low - if on_rock { ground_height(at.x, at.y) } else { floor_height(at.x, at.y) })
        })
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

/// How far what a player meets is sunk in the ground.
const BEDDED: f32 = 1.0;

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
        // Shapes of its own, and enough of the first reef's to be its sister. What a
        // new crew needs lies loose, and more of it is scrap than there.
        (Zone::Lantern, _) => (
            80,
            15,
            &[
                (36, Loose(Scrap)),
                (22, Loose(Silica)),
                (24, Loose(Copper)),
                (10, Node(Copper)),
                (8, Node(Silica)),
            ],
            &[
                (17, Rose),
                (13, Candles),
                (13, Antlers),
                (7, Dome),
                (13, Plume),
                (9, Glim),
                (6, Table),
                (5, Brain),
                (4, Bush),
                (4, Anemone),
                (3, Clam),
                (3, Star),
                (3, RockB),
            ],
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

/// Which of the two passes over the sea lays a thing. A save names a spot by its
/// place in the list, so what the first crater had in v0.8 is laid first, by the
/// ground it had then, and what the sea has gained since after all of it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pass {
    First,
    Since,
}

impl Pass {
    /// The squares of a grid of a pass, row by row. A square of the first crater
    /// is laid again where its ground is new.
    pub(crate) fn squares(self, side: i32) -> impl Iterator<Item = (i32, i32)> {
        let old = FIRST / side;
        let (across, down) = match self {
            Pass::First => (old, old),
            Pass::Since => (EAST as i32 / side, SOUTH as i32 / side),
        };
        (0..across * down)
            .map(move |n| (n % across, n / across))
            .filter(move |&(gx, _)| self == Pass::First || (gx + 1) * side > FIRST - RIDGE)
    }

    /// Whether a place is this pass's to lay on.
    pub(crate) fn has(self, at: Vec2) -> bool {
        match self {
            Pass::First => true,
            Pass::Since => at.x >= (FIRST) as f32 || heights::opened(at),
        }
    }

    /// The floor's height at a place as this pass knows it, and its zone.
    pub(crate) fn floor(self, x: f32, y: f32) -> f32 {
        if self == Pass::First && is_new(vec2(x, y)) { floor_before(x, y) } else { floor_height(x, y) }
    }

    /// The same of the rock over a tunnel.
    pub(crate) fn roof(self, x: f32, y: f32) -> Option<(f32, f32)> {
        if self == Pass::First && heights::lowered(vec2(x, y)) { roof_before(x, y) } else { roof(x, y) }
    }

    pub(crate) fn zone(self, at: Vec2) -> Zone {
        if self == Pass::First { Zone::before(at) } else { Zone::at(at) }
    }

    /// How far a place is from the edge of the sea this pass knows.
    pub(crate) fn edge(self, at: Vec2) -> f32 {
        let (east, south) = if self == Pass::First { (FIRST as f32, FIRST as f32) } else { (EAST, SOUTH) };
        at.x.min(at.y).min(east - at.x).min(south - at.y)
    }
}

/// How far in from its edge any of the first crater's ground is new, at the most.
const RIDGE: i32 = 1600;

/// Whether a place of the first crater may have other ground than it was laid by:
/// where its rim was opened, and the reef, which was lowered.
fn is_new(at: Vec2) -> bool {
    heights::lowered(at) || heights::opened(at)
}

/// A corner of the first crater's cells as it was laid. Those of the reef are asked
/// for over and over, so they are worked once.
fn corner_before(i: i32, j: i32) -> (i32, Over) {
    static REEF: OnceLock<Vec<(i32, Over)>> = OnceLock::new();
    let ((left, right), (top, bottom)) = heights::REEF_CELLS;
    if !(left..right).contains(&i) || !(top..bottom).contains(&j) {
        return heights::corner_before(i, j);
    }
    let across = right - left;
    let reef = REEF.get_or_init(|| (0..across * (bottom - top)).map(|n| heights::corner_before(left + n % across, top + n / across)).collect());
    reef[((j - top) * across + i - left) as usize]
}

/// The floor's height at a place of the first crater as it was laid, between the
/// corners of its cell as the land has it.
fn floor_before(x: f32, y: f32) -> f32 {
    let (i, j) = ((x / CELL as f32) as i32, (y / CELL as f32) as i32);
    in_cell([(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)].map(|(i, j)| corner_before(i, j).0), x, y)
}

/// And the rock over a tunnel there.
fn roof_before(x: f32, y: f32) -> Option<(f32, f32)> {
    let (i, j) = ((x / CELL as f32) as i32, (y / CELL as f32) as i32);
    cell_sheet(&corner_before, i, j).map(|sheet| sheet_at(&sheet, x, y))
}

/// How high a thing of the first crater is now that its ground is new: on what it stood
/// on or hung from. What sits on another thing, as a star does, stays as high as it was.
pub(crate) fn settled(at: Vec3) -> f32 {
    let (x, y) = (at.x, at.y);
    if !is_new(at.ground()) {
        return at.z;
    }
    let near = |height: f32| (height - at.z).abs() < 0.01;
    match (roof_before(x, y), roof(x, y)) {
        _ if near(floor_before(x, y)) => floor_height(x, y),
        (Some((under, _)), Some((now, _))) if near(under) => now,
        (Some((_, top)), Some((_, now))) if near(top) => now,
        _ => at.z,
    }
}

/// The spots of one grid, squares `side` wide, in the zones it is for.
fn spots_of(side: i32, salt: u32, grid: Grid, pass: Pass, out: &mut Vec<Spot>) {
    for (gx, gy) in pass.squares(side) {
        let Some(spot) = spot_of((gx, gy), side, salt, grid, pass) else {
            continue;
        };
        // What the first pass has laid on ground that is new since stays there.
        let was = pass == Pass::Since && gx < FIRST / side && gy < FIRST / side;
        if !was || spot_of((gx, gy), side, salt, grid, Pass::First).is_none() {
            out.push(spot);
        }
    }
}

/// What stands in one square of a grid.
fn spot_of((gx, gy): (i32, i32), side: i32, salt: u32, grid: Grid, pass: Pass) -> Option<Spot> {
    let draw = |n: u32, of: u32| (mixed(gx, gy, salt + n) % of) as i32;
    let x = gx * side + draw(2, side as u32);
    let y = gy * side + draw(3, side as u32);
    let at = vec2(x as f32, y as f32);
    if pass.edge(at) < 60.0 || !pass.has(at) {
        return None;
    }
    let zone = pass.zone(at);
    if grid == Grid::Reef && !zone.is_reef() {
        return None;
    }
    let floor = pass.floor(at.x, at.y);
    let roof = pass.roof(at.x, at.y);
    // In a cave there is a diver's room under the roof.
    if grid == Grid::Caves && roof.is_none_or(|(under, _)| under - floor < 30.0) {
        return None;
    }
    // Over a tunnel, half stand in it and half on the rock over it.
    let tunnel = roof.is_some() && (grid == Grid::Caves || draw(9, 2) == 0);
    let z = match roof {
        Some((_, top)) if !tunnel => top,
        _ => floor,
    };
    let growth = growth(zone, tunnel);
    if draw(4, 100) as u32 >= growth.kept || z > -11.0 {
        return None;
    }
    let height = |dx: f32, dy: f32| match pass.roof(at.x + dx, at.y + dy) {
        Some((_, top)) if !tunnel => top,
        _ => pass.floor(at.x + dx, at.y + dy),
    };
    let steep = [(9.0, 0.0), (-9.0, 0.0), (0.0, 9.0), (0.0, -9.0)]
        .into_iter()
        .any(|(dx, dy)| (height(dx, dy) - z).abs() > if grid == Grid::Caves { 11.0 } else { 7.5 });
    // The sand lanes are bare, and so are the base site and
    // the water under the boat.
    let bare = (zone.is_reef() && z < -52.0)
        || (at - BASE_SITE.ground()).length() < BASE_LEVEL
        || (at - EAST_SITE.ground()).length() < BASE_LEVEL
        || (at - START_BOAT.ground()).length() < 40.0
        || landmarks::taken(at, 8.0)
        || finds::taken(at, 8.0);
    if steep || bare {
        return None;
    }
    let rich = if grid == Grid::Caves { 2 } else { 1 };
    let gather = (draw(8, 100) as u32) < growth.gather * rich;
    let shares = if gather { growth.gives } else { growth.stands };
    let stands = picked(shares, draw(5, 100) as u32);
    // The holds of the wreck have what the ship carried, and no weed.
    let pos = at.at_height(z);
    if (at - WRECK).length() < 440.0 && wreck::in_wreck(pos + vec3(0.0, 0.0, 9.0), 9.0) {
        return None;
    }
    // What the caves have more of leaves the way through them free.
    if grid == Grid::Caves && stands.drum().is_some() {
        return None;
    }
    // The large sub's lane has nothing in it that would stop it.
    if stands.drum().is_some() && from_lane(at) < LANE_HALF {
        return None;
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
    Some(Spot {
        x,
        y,
        z,
        stands,
        size,
        turn: draw(7, 64),
    })
}

/// Every spot there ever was, as a save numbers them, those that are cleared too.
fn laid() -> &'static [Spot] {
    static LAID: OnceLock<Vec<Spot>> = OnceLock::new();
    LAID.get_or_init(|| {
        let mut all = Vec::new();
        spots_of(SQUARE, 100, Grid::Sea, Pass::First, &mut all);
        spots_of(REEF_SQUARE, 200, Grid::Reef, Pass::First, &mut all);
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
        spots_of(CAVE_SQUARE, 300, Grid::Caves, Pass::First, &mut all);
        // A save names a spot by its place: what is new goes after the rest.
        gardens::lay(&mut all, Pass::First, 0);
        // Here ends the sea of v0.8. What stands where the ground is new since goes
        // down with it, and all else is new.
        for spot in &mut all {
            spot.z = settled(spot.pos());
        }
        let before = all.len();
        spots_of(SQUARE, 100, Grid::Sea, Pass::Since, &mut all);
        spots_of(REEF_SQUARE, 200, Grid::Reef, Pass::Since, &mut all);
        spots_of(CAVE_SQUARE, 300, Grid::Caves, Pass::Since, &mut all);
        gardens::lay(&mut all, Pass::Since, before);
        all
    })
}

/// How many of 100 of the small growth of a zone are left out, so that what is giant
/// there stands out and is no slower to draw: in one patch most, in the next few.
fn thins(zone: Zone, stands: Stands, at: Vec2) -> u32 {
    let patch = noise(f64::from(at.x), f64::from(at.y), 230.0, 2700);
    match (zone, stands) {
        (Zone::Kelp, Stands::Weed | Stands::Grass) => 55,
        (Zone::Trench, Stands::GlowWeed | Stands::Bulb | Stands::Lit | Stands::Lantern) => if patch > 0.0 { 84 } else { 40 },
        (Zone::Wall, stands) if stands.folds() => if patch > -0.1 { 78 } else { 18 },
        _ => 0,
    }
}

/// Whether a spot is left out of the sea, though it keeps its number: what stood on
/// the open ground of a site ([`crate::sites`]), and some of the small growth where
/// there are giants ([`thins`]). Never what is gathered, since a save may have some
/// of it cut.
fn cleared(spot: &Spot) -> bool {
    if spot.stands.gives().is_some() {
        return false;
    }
    let at = spot.pos().ground();
    if (mixed(spot.x, spot.y, 2701) % 100) < thins(Zone::at(at), spot.stands, at) {
        return true;
    }
    // A star goes with the rock it sits on.
    let room = match spot.stands.drum() {
        _ if spot.stands == Stands::FeatherStar => 44.0,
        Some((wide, _)) => wide * spot.scale() + 8.0,
        None => 0.0,
    };
    // Nor does anything stand where the rig does.
    if rig::takes(at, room) {
        return true;
    }
    // Nor does a rock stand in the way through a skeleton.
    if room > 0.0 && giants::among_ribs(at, room - 8.0) {
        return true;
    }
    sites::open(at, room)
}

/// Whether what is numbered so stands in the sea.
pub fn stands_there(id: u32) -> bool {
    spots().there[id as usize]
}

/// What stands in the sea now, each with its number.
pub fn standing() -> impl Iterator<Item = (u32, &'static Spot)> {
    let spots = spots();
    (0..).zip(spots.all).filter(|(id, _)| spots.there[*id as usize])
}

/// The spots, and which of them are in each square of [`NEST`] units.
struct Spots {
    all: &'static [Spot],
    /// Whether each is there: [`cleared`].
    there: Vec<bool>,
    /// How each stands: its lean, and how far it is sunk.
    seats: Vec<(Turn3, f32)>,
    /// How high the foot of each hangs.
    hangs: Vec<f32>,
    /// How far any of each is from its place ([`Spot::round`]).
    rounds: Vec<f32>,
    nests: Vec<Vec<u32>>,
    /// The ball that holds all that stands in each square.
    balls: Vec<(Vec3, f32)>,
}

const NEST: i32 = 128;
/// How many of them from west to east, and from north to south.
const NESTS: (i32, i32) = (EAST as i32 / NEST, SOUTH as i32 / NEST);

fn spots() -> &'static Spots {
    static SPOTS: OnceLock<Spots> = OnceLock::new();
    SPOTS.get_or_init(|| {
        let all = laid();
        let there: Vec<bool> = all.iter().map(|spot| !cleared(spot)).collect();
        let mut nests = vec![Vec::new(); (NESTS.0 * NESTS.1) as usize];
        for (id, spot) in all.iter().enumerate().filter(|(id, _)| there[*id]) {
            nests[(spot.y / NEST * NESTS.0 + spot.x / NEST) as usize].push(id as u32);
        }
        let seats = all.iter().map(Spot::seat).collect();
        let hangs = all.iter().map(Spot::hangs).collect();
        let rounds: Vec<f32> = all.iter().map(Spot::round).collect();
        let balls = (nests.iter())
            .map(|nest| {
                let (mut low, mut high) = (Vec3::ZERO, Vec3::ZERO);
                for (n, &id) in nest.iter().enumerate() {
                    let at = all[id as usize].pos();
                    low = if n == 0 { at } else { vec3(low.x.min(at.x), low.y.min(at.y), low.z.min(at.z)) };
                    high = if n == 0 { at } else { vec3(high.x.max(at.x), high.y.max(at.y), high.z.max(at.z)) };
                }
                let middle = (low + high) * 0.5;
                let round = |&id: &u32| (all[id as usize].pos() - middle).length() + rounds[id as usize];
                (middle, nest.iter().map(round).fold(0.0, f32::max))
            })
            .collect();
        Spots { all, there, seats, hangs, rounds, nests, balls }
    })
}

/// Everything that stands on the floor, ore among it, by its number, and what once
/// stood and is [`cleared`]: ask for [`standing`], or go by [`spots_near`].
pub fn all_spots() -> &'static [Spot] {
    laid()
}

/// The spots no farther than `reach` from a place along x and along y, each
/// with its place in [`all_spots`].
pub fn spots_near(at: Vec2, reach: f32) -> impl Iterator<Item = (u32, &'static Spot)> {
    let spots = spots();
    nests_near(at, reach)
        .flat_map(|nest| spots.nests[nest].iter())
        .map(|&id| (id, &spots.all[id as usize]))
        .filter(move |(_, spot)| {
            (spot.x as f32 - at.x).abs() <= reach && (spot.y as f32 - at.y).abs() <= reach
        })
}

/// The squares of [`NEST`] units with any of what is no farther than `reach`
/// from a place along x and along y.
fn nests_near(at: Vec2, reach: f32) -> impl Iterator<Item = usize> {
    let nest = |v: f32, nests: i32| ((v / NEST as f32).floor() as i32).clamp(0, nests - 1);
    let (left, right) = (nest(at.x - reach, NESTS.0), nest(at.x + reach, NESTS.0));
    let (top, bottom) = (nest(at.y - reach, NESTS.1), nest(at.y + reach, NESTS.1));
    (top..=bottom).flat_map(move |j| (left..=right).map(move |i| (j * NESTS.0 + i) as usize))
}

/// The spots no farther than `reach` from `eye` along the ground that are not
/// left out, each with its place in [`all_spots`]: what a picture has of them.
/// Whole squares of those out of sight are passed by at once.
pub(crate) fn spots_seen<'a>(eye: Vec3, reach: f32, hidden: Hidden<'a>) -> impl Iterator<Item = (u32, &'static Spot)> + 'a {
    let spots = spots();
    nests_near(eye.ground(), reach)
        .filter(move |&nest| {
            let (middle, round) = spots.balls[nest];
            !(hidden.unseen)(middle, round)
        })
        .flat_map(|nest| spots.nests[nest].iter())
        .map(|&id| (id, &spots.all[id as usize]))
        .filter(move |&(id, spot)| {
            let off = spot.pos().ground() - eye.ground();
            off.dot(off) <= reach * reach
                && !(hidden.stands)(spot.pos(), spots.rounds[id as usize])
                && !in_rooms(spot, hidden.bases)
        })
}

/// Whether a growth of the gardens stands so near a base that its arms would be in
/// the rooms. The fans are as wide as a room is.
fn in_rooms(spot: &Spot, bases: &[Base]) -> bool {
    if bases.is_empty() || !spot.stands.is_garden() {
        return false;
    }
    let (wide, high) = size_of(spot.name());
    bases.iter().any(|base| base.reached(spot.pos(), wide * spot.scale(), high * spot.scale()))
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
/// air, a boat, and a small sub.
pub fn solid(at: Vec3, radius: f32) -> bool {
    if at.x < MARGIN || at.y < MARGIN || at.x > EAST - MARGIN || at.y > SOUTH - MARGIN {
        return true;
    }
    in_ground(at, radius) || in_rock(at, radius)
}

/// [`solid`] but for the giants ([`crate::giants`]): what the places of those are worked
/// from, and the dens', whose numbers a save has.
pub(crate) fn solid_but_giants(at: Vec3, radius: f32) -> bool {
    let out = at.x < MARGIN || at.y < MARGIN || at.x > EAST - MARGIN || at.y > SOUTH - MARGIN;
    out || at.z < floor_height(at.x, at.y) + radius
        || in_roof(at, radius)
        || wreck::in_wreck(at, radius)
        || landmarks::in_placed(at, radius)
        || in_rock(at, radius)
}

/// [`solid`] but for the rocks, within the sea's margin.
fn in_ground(at: Vec3, radius: f32) -> bool {
    at.z < floor_height(at.x, at.y) + radius
        || in_roof(at, radius)
        || wreck::in_wreck(at, radius)
        || landmarks::in_landmark(at, radius)
}

/// The rocks that stop anything no farther than `reach` from a place, for one who
/// asks of many places there: [`solid_among`].
pub(crate) fn rocks_near(at: Vec2, reach: f32) -> Vec<&'static Spot> {
    spots_near(at, DRUM_MOST + reach).map(|(_, spot)| spot).filter(|spot| spot.stands.drum().is_some()).collect()
}

/// Whether a ball of `radius` at `at` is in the floor, a roof, the wreck, a landmark
/// or one of these rocks: [`solid`] for an eye, which may be past the sea's margin.
pub(crate) fn solid_among(rocks: &[&Spot], at: Vec3, radius: f32) -> bool {
    in_ground(at, radius) || rocks.iter().any(|spot| in_drum(spot, at, radius))
}

/// Whether a ball of `radius` at `at` is in the rock over a tunnel.
pub fn in_roof(at: Vec3, radius: f32) -> bool {
    roof(at.x, at.y).is_some_and(|(under, top)| at.z + radius > under && at.z - radius < top)
}

/// The farthest a rock's drum reaches from its spot, at its largest.
const DRUM_MOST: f32 = 30.0;

/// Whether a ball of `radius` at `at` is in a rock's drum.
pub fn in_rock(at: Vec3, radius: f32) -> bool {
    spots_near(at.ground(), DRUM_MOST + radius).any(|(_, spot)| in_drum(spot, at, radius))
}

/// Whether a ball of `radius` at `at` is in what of this spot stops things.
fn in_drum(spot: &Spot, at: Vec3, radius: f32) -> bool {
    let Some((wide, high)) = spot.stands.drum() else {
        return false;
    };
    let (dx, dy) = (at.x - spot.x as f32, at.y - spot.y as f32);
    let reach = wide * spot.scale() + radius * 0.7;
    dx * dx + dy * dy < reach * reach && at.z > spot.z - radius && at.z < spot.z + high * spot.scale() + radius * 0.6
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
    // One that hangs is gone through from below.
    let over = match spot.stands {
        Stands::Droop => spot.z + ball_low(spot.name()) * spot.scale() - eye.z - FOLDED,
        _ => eye.z - (spot.z + high * spot.scale()) - FOLDED,
    };
    let share = (round / FOLDS_ROUND).max(over / FOLDS_OVER).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// How a growth that stands at `at`, so large, gives way to the hulls near it:
/// kelp, and what [`Stands::folds`].
fn given(spot: &Spot, at: Vec3, scale: f32, near: &[Hull]) -> Given {
    if near.is_empty() || !(spot.stands.folds() || spot.stands == Stands::Kelp) {
        return Given::WHOLE;
    }
    let (wide, high) = size_of(spot.name());
    let growth = Growing { foot: at, high: high * scale, wide: wide * scale, leans: spot.stands.sways() };
    hulls::given(&growth, near)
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
/// turn about a level line, back and forth every 256 steps, `share` of it.
pub(crate) fn sway(tick: u32, salt: i32, share: f32) -> Turn3 {
    let phase = ((tick.wrapping_add(salt as u32 * 37)) % 256) as f32 / 256.0 * TAU;
    let (lean, _) = trig::sin_cos(phase);
    let (axis_y, axis_x) = trig::sin_cos(salt as f32);
    Turn3::about(vec3(axis_x, axis_y, 0.0), lean * 0.13 * share)
}

/// The seabed's part of the scene: the floor, the rock over its tunnels, and
/// what stands on it but the ore, each no farther than `reach` from `eye`
/// along the ground, since the water hides the rest.
pub fn draw(d: &mut DrawList, eye: Vec3, reach: f32, tick: u32, hidden: Hidden) {
    let unseen = |name: &str, at: Vec3| {
        let (middle, round) = ball_of(name);
        (hidden.unseen)(at + middle, round)
    };
    let over = water::over_water(eye, tick);
    for piece in sea().pieces_near(eye.x, eye.y, reach) {
        let side = piece.cells.0 as f32 * CELL as f32;
        let middle = piece.at + vec3(side * 0.5, side * 0.5, 0.0);
        let off = (middle.ground() - eye.ground()).length();
        // The edges of its patches are cut, and it is drawn whole, as far as there
        // is anything to see: nearer in, the change showed through the murk.
        let name = if off < reach + side { piece.name } else { piece.coarse[0] };
        if unseen(name, piece.at) || (over && surface::dry(&piece)) {
            continue;
        }
        d.solid(name, piece.at).no_shadow().tag("sea", piece.index);
    }
    for (index, &(name, at, half)) in trim_solids().iter().enumerate() {
        let off = (vec2(at.x + half, at.y + half) - eye.ground()).length();
        if off < reach && !unseen(name, at) {
            d.solid(name, at).no_shadow().tag("trim", index as u32);
        }
    }
    if eye.z < 0.0 {
        draw_light(d, eye, tick, hidden.stands);
    }
    ground::draw_litter(d, eye, hidden.stands);
    let half = (CAVE_PIECE * CELL) as f32 / 2.0;
    for (index, &(name, at)) in cave_solids().iter().enumerate() {
        let (dx, dy) = ((eye.x - at.x - half).abs(), (eye.y - at.y - half).abs());
        if dx < reach + half && dy < reach + half && !unseen(name, at) {
            d.solid(name, at).no_shadow().tag("cave", index as u32);
        }
    }
    wreck::draw(d, eye, reach);
    landmarks::draw(d, eye, reach);
    giants::draw(d, eye, reach, tick, hidden);
    shoals::draw_smoke(d, eye, reach, tick, hidden.unseen);
    for (id, spot) in spots_seen(eye, reach, hidden) {
        if spot.banked() {
            let foot = foot_of(spot.name()) * spot.scale();
            ground::draw_bank(d, spot.pos(), foot, (spot.pos() - eye).length(), (spot.x, spot.y));
        }
        if spots().hangs[id as usize] > 0.1 {
            // Well under it and up into it: its foot is not round.
            let wide = foot_of(spot.name()) * spot.scale() * 0.74;
            let foot = ball_low(spot.name()) * spot.scale() - BEDDED + 0.6 + wide * 0.14;
            let solid = d.solid("plinth", spot.pos() + vec3(0.0, 0.0, foot));
            solid.scale(wide).turn(spot.angle()).no_shadow().tag("plinth", id);
        }
        // What is gathered is drawn with what is left of it, by the mining.
        if spot.stands.gives().is_some() {
            continue;
        }
        draw_spot(d, id, spot, (eye, reach), (hidden.folds, hidden.hulls), tick);
    }
    crate::rim::draw_wall(d, eye, reach, tick, hidden);
}

/// The light the waves throw on a shallow floor: how far apart its patches
/// are, how far from the eye they are drawn, and how deep it reaches.
const DAPPLE: f32 = 11.0;
const DAPPLE_REACH: f32 = 110.0;
const DAPPLE_DEEP: f32 = 137.0;

/// The light through the waves on the floor round an eye under the water: knots
/// of thin lines, a little lighter than the ground they are on, that swell
/// and go out, each at its own pace. Those near one another lie one of
/// two ways, so they read as what shows of one net.
fn draw_light(d: &mut DrawList, eye: Vec3, tick: u32, hides: Hides) {
    let (day, _) = surface::daylight(tick);
    if day < 0.1 || eye.z < -DAPPLE_DEEP * 1.5 {
        return;
    }
    let span = (DAPPLE_REACH / DAPPLE) as i32 + 1;
    let (ci, cj) = ((eye.x / DAPPLE).floor() as i32, (eye.y / DAPPLE).floor() as i32);
    for (i, j) in (cj - span..=cj + span).flat_map(|j| (ci - span..=ci + span).map(move |i| (i, j))) {
        let draw = |salt: u32| (mixed(i, j, salt) % 1000) as f32 / 1000.0;
        // Where it is in its coming and going, of its own length in steps.
        let turn = |salt: u32| {
            let every = 240 + mixed(i, j, salt) % 5 * 48;
            trig::sin(((tick + mixed(i, j, salt + 1) % 720) % every) as f32 / every as f32 * TAU)
        };
        let swells = (turn(800) + 0.45).max(0.0) / 1.45;
        if swells < 0.08 {
            continue;
        }
        // Always in one place: one that wandered onto another face of the ground
        // would go out all at once.
        let at = vec2(i as f32 + draw(806) * 0.9, j as f32 + draw(807) * 0.9) * DAPPLE;
        let place = floor_under(at);
        if hides(place, 6.0) {
            continue;
        }
        // It fades with the way the light has come and to the eye, and for an
        // eye that looks down on it, which would see a figure on the sand.
        let off = (place - eye).length();
        let near = (1.0 - off / DAPPLE_REACH).clamp(0.0, 0.4) * 2.5;
        let aslant = 1.0 - (((eye.z - place.z) / off - 0.3) / 0.25).clamp(0.0, 1.0);
        // Nor from close by, for the same reason.
        let near = near * ((off - 40.0) / 25.0).clamp(0.0, 1.0);
        let share = near * aslant * (1.0 + place.z / DAPPLE_DEEP).clamp(0.0, 0.6) * 1.5 * day * swells;
        if share < 0.06 || place.z > -4.0 {
            continue;
        }
        // On sand alone: on rock it looks like a crack.
        let Some(tone) = ground::tone_at(at).filter(|tone| ground::kind(tone.key) == ground::Kind::Sand) else {
            continue;
        };
        let size = (0.5 + 0.5 * swells) * (0.7 + 0.5 * draw(808));
        let heading = 0.7 + 1.5 * noise(f64::from(at.x), f64::from(at.y), 70.0, 809) as f32 + if draw(810) < 0.5 { 0.0 } else { 1.25 };
        // Only where the ground is even and of one kind under all of it.
        let even = ground::GLIM_ARMS.into_iter().all(|(arm, long)| {
            // Along the ground, which is a little less far than along the slope.
            let off = Vec2::from_angle(heading + arm) * (ground::GLIM_LONG * long * size);
            (floor_height(at.x + off.x, at.y + off.y) - place.z - tone.rises.dot(off)).abs() < 0.4
                && ground::tone_at(at + off).is_some_and(|there| (there.key, there.hue) == (tone.key, tone.hue))
        });
        if !even || tone.rises.length() > 0.8 || in_cave(place) {
            continue;
        }
        let Some((name, sun)) = ground::glim(tone, (draw(811) * 3.0) as usize, share) else {
            continue;
        };
        d.solid(name, place + vec3(0.0, 0.0, 0.24))
            .scale(size)
            .orient(ground::laid(tone.rises, 1.0) * Turn3::about_z(heading))
            .sun(sun)
            .no_shadow()
            .tag("light", 0);
    }
}

/// How far off a thing on the floor still casts its shadow.
pub(crate) const CASTS: f32 = 420.0;

/// How far any of a thing reaches from its foot, at the least, for it to be tall.
const TALL: f32 = 36.0;

/// How far off a thing of many faces has its plainer twin in its place.
const PLAINER: f32 = 240.0;

/// One thing that stands on the floor, for an eye that sees so far, whole
/// unless it `folds` and is right by the eye, or gives way to one of `hulls`. None is left out for being far: what
/// went at a distance of its own came out of clear water all at once, and drawing
/// it costs little with its plainer twin.
pub fn draw_spot(d: &mut DrawList, id: u32, spot: &Spot, (eye, reach): (Vec3, f32), (folds, hulls): (bool, &[Hull]), tick: u32) {
    let (lean, sunk) = spots().seats[id as usize];
    let pos = spot.pos() + vec3(0.0, 0.0, -sunk);
    let off = (pos - eye).length();
    let whole = if folds { unfolded(spot, eye) } else { 1.0 };
    if whole < 0.02 {
        return;
    }
    let shine = water::shine(pos, eye, reach);
    // What is tall would come at once against the light water over the murk, however
    // well that hides its foot: it comes low, and is whole a little nearer in.
    let far = (pos - eye).ground().length() / reach;
    let tall = spots().rounds[id as usize] > TALL;
    let whole = if tall { whole * (1.0 - 0.7 * ((far - 0.85) / 0.15).clamp(0.0, 1.0)) } else { whole };
    let name = if off > PLAINER { pieces::far(spot.name()) } else { spot.name() };
    let turn = lean * Turn3::about_z(spot.angle());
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
        let given = given(spot, at, scale, hulls);
        let scale = scale * given.size;
        if scale < 0.02 {
            continue;
        }
        if spot.stands.sways() {
            (pieces::solid(d, name, at, shine).scale(scale))
                .orient(given.turn * sway(tick, spot.x + stalk * 5, given.sway) * turn)
                .no_shadow()
                .tag(name, id);
        } else if off > CASTS {
            pieces::solid(d, name, at, shine).scale(scale).orient(turn).no_shadow().tag(name, id);
        } else {
            pieces::draw(d, name, at, turn, scale, shine, (name, id));
        }
    }
}

/// Where the light of a thing is that stands on the floor and shines, as
/// [`draw_spot`] has it, and how much of it is unfolded. A vent's is over its
/// mouth, and an ember rock's over its top: inside them it would light nothing.
pub(crate) fn light_of(id: u32, spot: &Spot, eye: Vec3, hulls: &[Hull], tick: u32) -> Option<(Vec3, f32)> {
    let light = match spot.stands {
        Stands::Vent => vec3(1.0, 1.0, 47.0),
        Stands::SmallVent => vec3(1.0, 1.0, 21.0),
        Stands::Ember => vec3(0.0, 0.0, 14.0),
        _ => pieces::light(spot.name())?,
    };
    let (lean, sunk) = spots().seats[id as usize];
    let pos = spot.pos() + vec3(0.0, 0.0, -sunk);
    let whole = unfolded(spot, eye);
    let turn = lean * Turn3::about_z(spot.angle());
    let given = given(spot, pos, spot.scale() * whole, hulls);
    let turn = if spot.stands.sways() { given.turn * sway(tick, spot.x, given.sway) * turn } else { turn };
    let whole = whole * given.size;
    Some((pos + turn.apply(light) * (spot.scale() * whole), whole))
}

/// Whether the ground at a place is hot enough for a tap: by a vent.
pub fn hot(at: Vec2) -> bool {
    Zone::at(at) == Zone::Vents
}
