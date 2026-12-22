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

use std::f32::consts::TAU;
use std::fmt::Write as _;
use std::sync::OnceLock;

use engine::assets::{Assets, Land};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::World;
use crate::surface;
use crate::heights::{Over, corner, noise};

pub use crate::heights::{
    BASE_LEVEL, BASE_SITE, BLUE_HOLE, CAY, CELL, CELLS, LAND, LANE, LANE_HALF, START_BOAT, WRECK,
    Zone, corner_height, from_lane, mixed,
};

/// The surface is at height 0. Nothing of the deep swims above [`CEILING`].
pub const CEILING: f32 = -10.0;

/// The deepest the floor lies, about: the share of it a place is at is how
/// deep the place is, for the water's color and for what mining calls.
pub const DEEPEST: f32 = 1080.0;

/// The dock's place on the level ground of the base site.
pub const DOCK: Vec3 = vec3(BASE_SITE.x, BASE_SITE.y + 32.0, BASE_SITE.z);

/// The dock stands on the floor as a box a sub cannot pass through: half its
/// side, and its height over the floor.
pub const DOCK_HALF: f32 = 30.0;
pub const DOCK_HIGH: f32 = 34.0;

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
    let patch = noise(f64::from(x), f64::from(y), 120.0, 97);
    // Ragged at the edge, so no patch is a square.
    let fine = noise(f64::from(x), f64::from(y), 46.0, 98) + f64::from(draw) / 250.0 - 0.2;
    let patch = patch + f64::from(draw) / 400.0 - 0.125;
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
        return match draw {
            0..=11 => 'M',
            12..=17 => '2',
            _ => 'L',
        };
    }
    let zone = Zone::at(vec2(x, y));
    let rock = match zone {
        Zone::Reef => 'N',
        Zone::Vents => 'L',
        Zone::Trench => 'L',
        Zone::Hollows => 'M',
        _ => 'M',
    };
    if steep > STEEP {
        return match (zone, draw) {
            (Zone::Reef, 0..=5) => 'v',
            (Zone::Reef, 6..=8) => 'h',
            (Zone::Vents, 0..=8) => 'p',
            _ => rock,
        };
    }
    match zone {
        Zone::Reef if depth > 50 => 'e',
        Zone::Reef if fine > 0.55 => 'v',
        Zone::Reef if fine < -0.62 => 'h',
        Zone::Reef if patch > 0.35 => 'N',
        Zone::Reef if patch < -0.45 => 'c',
        Zone::Reef => 'd',
        Zone::BlueHole => 'd',
        Zone::Flats if patch + fine * 0.3 > 0.28 => 'h',
        Zone::Flats => 'd',
        Zone::Kelp if patch > 0.2 => 'g',
        Zone::Kelp => 'c',
        Zone::Graveyard if patch > 0.35 => 'a',
        Zone::Graveyard => 'c',
        Zone::Wall if fine > 0.2 => 'M',
        Zone::Wall => 'b',
        Zone::Hollows if patch > 0.25 => '2',
        Zone::Hollows => 'b',
        Zone::Vents if fine > 0.45 => 'p',
        Zone::Vents if patch > 0.1 => 'M',
        Zone::Vents => 'a',
        Zone::Trench if fine > 0.4 => 'a',
        Zone::Trench if patch > 0.25 => 'N',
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
    for j in 0..CELLS {
        for i in 0..CELLS {
            let cell = [at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1)];
            let (low, high) = span(cell.map(|c| c.0));
            let tunnel = cell.iter().any(|c| c.1 != Over::None);
            let (x, y) = middle(i, j);
            text.push(ground_key(x, y, low, high, tunnel));
        }
        text.push('\n');
    }
    text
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
                    let dark = match mixed(i, j, 12) % 100 {
                        0..=13 => 'M',
                        14..=21 => '2',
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

/// The solids of the rock over the tunnels, each with its place.
fn cave_solids() -> &'static [(&'static str, Vec3)] {
    static SOLIDS: OnceLock<Vec<(&'static str, Vec3)>> = OnceLock::new();
    SOLIDS.get_or_init(|| named_pieces("cave_", CAVE_PIECE))
}

/// An ore, by where it lies: copper in the shallows, cobalt on the
/// wall and in the caves, lumen in the deep.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ore {
    Copper,
    Cobalt,
    Lumen,
}

impl Ore {
    pub const ALL: [Ore; 3] = [Ore::Copper, Ore::Cobalt, Ore::Lumen];

    /// The ore of a zone.
    pub const fn of(zone: Zone) -> Ore {
        match zone {
            Zone::Reef | Zone::Flats | Zone::Kelp => Ore::Copper,
            Zone::Graveyard | Zone::BlueHole | Zone::Wall | Zone::Hollows => Ore::Cobalt,
            Zone::Vents | Zone::Trench => Ore::Lumen,
        }
    }

    /// Its place in a count of the three.
    pub const fn index(self) -> usize {
        self as usize
    }

    /// What a piece of it is worth at the dock.
    pub const fn worth(self) -> u32 {
        match self {
            Ore::Copper => 1,
            Ore::Cobalt => 3,
            Ore::Lumen => 8,
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Ore::Copper => "COPPER",
            Ore::Cobalt => "COBALT",
            Ore::Lumen => "LUMEN",
        }
    }

    /// The solid of one of its shards.
    pub const fn shard(self) -> &'static str {
        match self {
            Ore::Copper => "shard_copper",
            Ore::Cobalt => "shard_cobalt",
            Ore::Lumen => "shard_lumen",
        }
    }

    /// The color it glints through the water.
    pub const fn glint(self) -> Color {
        match self {
            Ore::Copper => Color::rgb(255, 170, 80),
            Ore::Cobalt => Color::rgb(90, 150, 255),
            Ore::Lumen => Color::rgb(170, 255, 240),
        }
    }
}

/// What stands at a [`Spot`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands {
    Kelp,
    Fan,
    FanOrange,
    Tube,
    Brain,
    RockA,
    RockB,
    Boulder,
    GlowWeed,
    Ore(Ore),
}

impl Stands {
    /// Its solid, which is its tag too. An ore's is the stone its shards
    /// stand in.
    pub const fn name(self) -> &'static str {
        match self {
            Stands::Kelp => "kelp",
            Stands::Fan => "coral_fan",
            Stands::FanOrange => "coral_fan_o",
            Stands::Tube => "coral_tube",
            Stands::Brain => "coral_brain",
            Stands::RockA => "rock_a",
            Stands::RockB => "rock_b",
            Stands::Boulder => "boulder",
            Stands::GlowWeed => "glow_weed",
            Stands::Ore(_) => "ore_base",
        }
    }

    /// For a thing a sub cannot pass through, its radius and its height at a
    /// size of 1: an upright drum about the rock.
    pub const fn drum(self) -> Option<(f32, f32)> {
        match self {
            Stands::RockA => Some((9.5, 11.0)),
            Stands::RockB => Some((9.0, 6.5)),
            Stands::Boulder => Some((7.5, 27.0)),
            _ => None,
        }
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

    pub fn scale(&self) -> f32 {
        self.size as f32 / 100.0
    }

    pub fn angle(&self) -> f32 {
        self.turn as f32 * TAU / 64.0
    }
}

/// The squares spots stand in, one to a square at most: over the whole sea,
/// and a finer grid more on the reef.
const SQUARE: i32 = 48;
const REEF_SQUARE: i32 = 26;

/// How tall the solid of kelp is.
const KELP_HIGH: f32 = 60.0;

/// What stands in a zone, each with its share of 100, and how much of the
/// squares hold something, of 100, and how much of that is ore.
struct Growth {
    kept: u32,
    ore: u32,
    stands: &'static [(u32, Stands)],
}

const fn growth(zone: Zone, tunnel: bool) -> Growth {
    use Stands::{Boulder, Brain, Fan, FanOrange, GlowWeed, Kelp, RockA, RockB, Tube};
    let (kept, ore, stands): (u32, u32, &'static [(u32, Stands)]) = if tunnel {
        (56, 26, &[(44, GlowWeed), (24, RockB), (20, RockA), (12, Boulder)])
    } else {
        match zone {
            Zone::Reef => (
                80,
                3,
                &[(26, Fan), (20, FanOrange), (20, Tube), (20, Brain), (6, Kelp), (8, RockB)],
            ),
            Zone::Flats => (
                38,
                9,
                &[(34, Kelp), (14, Fan), (12, Tube), (10, Brain), (18, RockA), (12, RockB)],
            ),
            Zone::Kelp => (82, 7, &[(84, Kelp), (6, RockA), (6, RockB), (4, Tube)]),
            Zone::Graveyard => (36, 8, &[(34, RockB), (30, RockA), (20, Kelp), (16, Boulder)]),
            Zone::BlueHole => (60, 14, &[(40, Fan), (30, Tube), (30, RockB)]),
            Zone::Wall => (52, 14, &[(28, RockA), (22, RockB), (30, Boulder), (20, Tube)]),
            Zone::Hollows => (58, 12, &[(30, Boulder), (28, RockA), (22, RockB), (20, GlowWeed)]),
            Zone::Vents => (52, 14, &[(50, Boulder), (30, RockA), (20, RockB)]),
            Zone::Trench => (44, 13, &[(36, Boulder), (22, RockA), (42, GlowWeed)]),
        }
    };
    Growth { kept, ore, stands }
}

/// The spots of one grid, squares `side` wide, in the zones it is for.
fn spots_of(side: i32, salt: u32, on_reef: bool, out: &mut Vec<Spot>) {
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
            if on_reef && zone != Zone::Reef {
                continue;
            }
            let floor = floor_height(at.x, at.y);
            let roof = roof(at.x, at.y);
            // Over a tunnel, half stand in it and half on the rock over it.
            let tunnel = roof.is_some() && draw(9, 2) == 0;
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
                .any(|(dx, dy)| (height(dx, dy) - z).abs() > 7.5);
            // The sand lanes are bare, and so are the base site, the dock and
            // the water under the boat.
            let bare = (zone == Zone::Reef && z < -52.0)
                || (at - BASE_SITE.ground()).length() < BASE_LEVEL
                || (at - DOCK.ground()).length() < 80.0
                || (at - START_BOAT.ground()).length() < 40.0;
            if steep || bare {
                continue;
            }
            let ore = (draw(8, 100) as u32) < growth.ore;
            let mut pick = draw(5, 100) as u32;
            let mut stands = Stands::Ore(Ore::of(zone));
            if !ore {
                for &(share, kind) in growth.stands {
                    stands = kind;
                    if pick < share {
                        break;
                    }
                    pick -= share;
                }
            }
            // The large sub's lane has nothing in it that would stop it.
            if stands.drum().is_some() && from_lane(at) < LANE_HALF {
                continue;
            }
            let wide = match stands {
                Stands::Boulder => 160,
                Stands::RockA | Stands::RockB => 110,
                Stands::Ore(_) => 1,
                _ => 70,
            };
            let mut size = 90 + draw(6, wide);
            if stands == Stands::Kelp {
                // As tall as the water lets it be, and no taller.
                size = size.min(((-z - 6.0) / KELP_HIGH * 100.0) as i32).max(12);
            }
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
        spots_of(SQUARE, 100, false, &mut all);
        spots_of(REEF_SQUARE, 200, true, &mut all);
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
/// above [`CEILING`], past the sea's margin, in a rock or in a tunnel's roof.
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
        || in_dock(at, radius)
        || in_rock(at, radius)
}

/// Whether a ball of `radius` at `at` is in the rock over a tunnel.
pub fn in_roof(at: Vec3, radius: f32) -> bool {
    roof(at.x, at.y).is_some_and(|(under, top)| at.z + radius > under && at.z - radius < top)
}

/// Whether a ball of `radius` at `at` is in the dock.
pub fn in_dock(at: Vec3, radius: f32) -> bool {
    let reach = DOCK_HALF + radius * 0.7;
    (at.x - DOCK.x).abs() < reach
        && (at.y - DOCK.y).abs() < reach
        && at.z < DOCK.z + DOCK_HIGH + radius * 0.6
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

/// Whether the floor or a tunnel's roof stands between two places: the line
/// between them, tried every 8 units or so.
pub fn floor_between(a: Vec3, b: Vec3) -> bool {
    let steps = ((b - a).length() / 8.0) as i32 + 1;
    (1..steps).any(|step| {
        let at = a + (b - a) * (step as f32 / steps as f32);
        at.z < floor_height(at.x, at.y) || in_roof(at, 0.0)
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

/// Whether a piece of the floor is shallow enough for the light through the
/// waves to show on it.
fn lit_by_waves(piece: u32) -> bool {
    static LIT: OnceLock<Vec<bool>> = OnceLock::new();
    LIT.get_or_init(|| {
        let span = sea().piece_cells();
        (sea().pieces())
            .map(|piece| {
                (0..=piece.cells.1).all(|j| {
                    (0..=piece.cells.0).all(|i| {
                        let (i, j) = (piece.column * span + i, piece.row * span + j);
                        sea().height(i, j).is_none_or(|height| height > -130)
                    })
                })
            })
            .collect()
    })[piece as usize]
}

/// How far a small thing is drawn, whatever the water shows.
const SMALL_REACH: f32 = 330.0;

/// The seabed's part of the scene: the floor, the rock over its tunnels, and
/// what stands on it but the ore, each no farther than `reach` from `eye`
/// along the ground, since the water hides the rest.
pub fn draw(d: &mut DrawList, eye: Vec3, reach: f32, tick: u32) {
    let still = surface::drifted_light(tick);
    for piece in sea().pieces_near(eye.x, eye.y, reach) {
        let side = piece.cells.0 as f32 * CELL as f32;
        let middle = piece.at + vec3(side * 0.5, side * 0.5, 0.0);
        let off = (middle.ground() - eye.ground()).length();
        let name = if off < reach * 0.8 + side { piece.name } else { piece.coarse[0] };
        let solid = d.solid(name, piece.at).no_shadow();
        // Near and shallow, the light through the waves plays on the floor.
        if off < 300.0 && lit_by_waves(piece.index) {
            solid.surface("ripples").surface_at(piece.at + still).tag("sea", piece.index);
        } else {
            solid.tag("sea", piece.index);
        }
    }
    let half = (CAVE_PIECE * CELL) as f32 / 2.0;
    for (index, &(name, at)) in cave_solids().iter().enumerate() {
        let (dx, dy) = ((eye.x - at.x - half).abs(), (eye.y - at.y - half).abs());
        if dx < reach + half && dy < reach + half {
            d.solid(name, at).no_shadow().tag("cave", index as u32);
        }
    }
    for (id, spot) in spots_near(eye.ground(), reach) {
        if matches!(spot.stands, Stands::Ore(_)) {
            continue;
        }
        let pos = spot.pos() + vec3(0.0, 0.0, -1.0);
        let small = !matches!(spot.stands, Stands::Boulder | Stands::Kelp | Stands::RockA);
        if small && (pos - eye).length() > SMALL_REACH {
            continue;
        }
        let name = spot.stands.name();
        match spot.stands {
            Stands::Kelp => {
                // A stand of three stalks, each leaning its own way.
                for stalk in 0..3 {
                    let off = vec3(
                        (mixed(spot.x, stalk, 21) % 21) as f32 - 10.0,
                        (mixed(spot.y, stalk, 22) % 21) as f32 - 10.0,
                        0.0,
                    );
                    let at = pos + off;
                    let turn = Turn3::about_z(spot.angle() + stalk as f32 * 1.3);
                    d.solid(name, at)
                        .scale(spot.scale() * (1.0 - stalk as f32 * 0.18))
                        .orient(sway(tick, spot.x + stalk * 5) * turn)
                        .no_shadow()
                        .tag(name, id);
                }
            }
            Stands::GlowWeed => {
                d.solid(name, pos)
                    .scale(spot.scale())
                    .orient(sway(tick, spot.x) * Turn3::about_z(spot.angle()))
                    .no_shadow()
                    .tag(name, id);
            }
            _ => {
                d.solid(name, pos)
                    .scale(spot.scale())
                    .turn(spot.angle())
                    .tag(name, id);
            }
        }
    }
}

/// The dock's colors: its legs and deck, and its rails.
const DOCK_STEEL: Color = Color::hex(0x83_8b_9c);
const DOCK_LEG: Color = Color::hex(0x5f_67_7a);
const DOCK_RAIL: Color = Color::hex(0xe3_ad_27);

/// The dock: a deck on four legs with a dome of glass, rails, and a mast
/// whose lamp blinks.
pub fn draw_dock(d: &mut DrawList, tick: u32) {
    for (id, (x, y)) in [(-24.0, -24.0), (24.0, -24.0), (-24.0, 24.0), (24.0, 24.0)]
        .into_iter()
        .enumerate()
    {
        d.block(DOCK + vec3(x, y, 8.0), vec3(5.0, 5.0, 18.0), DOCK_LEG)
            .tag("dock", id as u32);
    }
    d.block(DOCK + vec3(0.0, 0.0, 17.5), vec3(60.0, 60.0, 3.0), DOCK_STEEL)
        .tag("dock", 4);
    for (id, (x, y, wide, deep)) in [
        (0.0, -29.0, 60.0, 2.0),
        (0.0, 29.0, 60.0, 2.0),
        (-29.0, 0.0, 2.0, 60.0),
        (29.0, 0.0, 2.0, 60.0),
    ]
    .into_iter()
    .enumerate()
    {
        d.block(DOCK + vec3(x, y, 20.0), vec3(wide, deep, 2.0), DOCK_RAIL)
            .tag("dock", 5 + id as u32);
    }
    d.solid("dock_dome", DOCK + vec3(0.0, 5.0, 19.0)).tag("dock", 9);
    d.block(DOCK + vec3(-23.0, -23.0, 31.0), vec3(2.0, 2.0, 24.0), DOCK_LEG)
        .tag("dock", 10);
    if (tick / 30).is_multiple_of(2) {
        d.solid("bubble", DOCK + vec3(-23.0, -23.0, 45.0))
            .scale(2.6)
            .no_shadow()
            .tag("dock", 11);
    }
}
