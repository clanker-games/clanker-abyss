//! The seabed: its heights, its solids, and what stands on it.
//!
//! The sea is a basin [`LAND`] units a side. Its floor falls from a shelf in
//! the south, about 80 units under the surface, down a slope to a trench in
//! the north, over 500 under, and walls rise round it past the surface. The
//! heights are whole numbers by [`corner_height`], drawn as 25 solids of
//! `seabed.mesh`, which [`seabed_mesh`] writes: `cargo run -q --example seabed`
//! puts the file in the assets folder, and a test fails when it is not what
//! the function gives. So the floor a sub is stopped by and the floor that is
//! drawn cannot differ.
//!
//! What stands on the floor is [`all_spots`]: kelp, coral, rocks and ore, a
//! const worked from the heights, the same on every machine.

use std::f32::consts::TAU;
use std::fmt::Write as _;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// The seabed's cells: [`CELL`] units wide, [`CELLS`] a side, from (0, 0).
pub const CELL: i32 = 32;
pub const CELLS: i32 = 40;
/// The basin's side, in units.
pub const LAND: f32 = (CELL * CELLS) as f32;
/// The cells a side of one solid, the solids a side, and their names, row by
/// row from the top-left.
pub const CHUNK: i32 = 8;
pub const CHUNKS: i32 = CELLS / CHUNK;
pub const SEA_NAMES: [&str; (CHUNKS * CHUNKS) as usize] = [
    "sea_0", "sea_1", "sea_2", "sea_3", "sea_4", "sea_5", "sea_6", "sea_7", "sea_8", "sea_9",
    "sea_10", "sea_11", "sea_12", "sea_13", "sea_14", "sea_15", "sea_16", "sea_17", "sea_18",
    "sea_19", "sea_20", "sea_21", "sea_22", "sea_23", "sea_24",
];

/// The surface is at height 0. Nothing swims above [`CEILING`].
pub const CEILING: f32 = -10.0;
/// The cells from the basin's edge over which its wall rises, and the height
/// the wall reaches at the edge, above the surface.
pub const WALL: i32 = 4;
pub const RIM: i32 = 40;
/// Off the walls the floor is never nearer the surface than this.
pub const SHOAL: i32 = -24;

/// Where the shallows end and where the slope ends, in units under the
/// surface. Past the slope is the trench.
pub const SHALLOWS_END: f32 = 190.0;
pub const SLOPE_END: f32 = 380.0;
/// The deepest the floor lies, about: the share of it a place is at is how
/// deep the place is, for the water's color and for what mining calls.
pub const DEEPEST: f32 = 540.0;

/// The dock's corner of the cells, the floor's height round it, which is
/// level, and the dock's place on that floor.
pub const DOCK_CELL: (i32, i32) = (20, 33);
pub const DOCK_FLOOR: i32 = -86;
pub const DOCK: Vec3 = vec3(
    (DOCK_CELL.0 * CELL) as f32,
    (DOCK_CELL.1 * CELL) as f32,
    DOCK_FLOOR as f32,
);

/// The dock stands on the floor as a box a sub cannot pass through: half its
/// side, and its height over the floor.
pub const DOCK_HALF: f32 = 30.0;
pub const DOCK_HIGH: f32 = 34.0;

/// A band of the sea by its depth: each has its own creatures and its own ore.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Zone {
    Shallows,
    Slope,
    Trench,
}

impl Zone {
    /// The zone of a place `depth` units under the surface.
    pub fn of(depth: f32) -> Zone {
        if depth < SHALLOWS_END {
            Zone::Shallows
        } else if depth < SLOPE_END {
            Zone::Slope
        } else {
            Zone::Trench
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Zone::Shallows => "SHALLOWS",
            Zone::Slope => "THE SLOPE",
            Zone::Trench => "THE TRENCH",
        }
    }
}

/// A whole number from two, mixed: the floor's small rises and where things
/// stand come from it, so they are the same on every machine.
pub const fn mixed(a: i32, b: i32, salt: u32) -> u32 {
    let mut h = (a as u32)
        .wrapping_mul(0x9e37_79b1)
        .wrapping_add((b as u32).wrapping_mul(0x85eb_ca77))
        .wrapping_add(salt.wrapping_mul(0xc2b2_ae3d));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    h
}

/// How deep the floor lies by its row, north to south: (row, units under the
/// surface), straight between them. The trench, the slope's foot, a terrace,
/// the drop-off and the shelf.
const PROFILE: [(i32, i32); 6] = [
    (0, 520),
    (10, 500),
    (16, 340),
    (22, 290),
    (28, 120),
    (40, 76),
];

const fn row_depth(j: i32) -> i32 {
    let mut at = 1;
    while at < PROFILE.len() {
        let (j0, d0) = PROFILE[at - 1];
        let (j1, d1) = PROFILE[at];
        if j <= j1 {
            return d0 + (d1 - d0) * (j - j0) / (j1 - j0);
        }
        at += 1;
    }
    PROFILE[PROFILE.len() - 1].1
}

/// A swell's height at a point of its lattice, from -28 to 28.
const fn lattice(a: i32, b: i32) -> i32 {
    (mixed(a, b, 11) % 57) as i32 - 28
}

/// The floor's wide swells at the corner (i, j): a lattice every 5 cells,
/// straight between its points.
const fn swell(i: i32, j: i32) -> i32 {
    let (gi, gj) = (i / 5, j / 5);
    let (fi, fj) = (i % 5, j % 5);
    let top = lattice(gi, gj) * (5 - fi) + lattice(gi + 1, gj) * fi;
    let bottom = lattice(gi, gj + 1) * (5 - fi) + lattice(gi + 1, gj + 1) * fi;
    (top * (5 - fj) + bottom * fj) / 25
}

/// A rise of the floor: its middle and reach in cells, and its height in the
/// middle, less than 0 for a hollow. Seamounts in the trench, stacks on the
/// slope, a reef and a gully on the shelf.
const RISES: [(i32, i32, i32, i32); 9] = [
    (9, 6, 3, 150),
    (30, 5, 3, 190),
    (19, 9, 2, 110),
    (25, 11, 2, 90),
    (12, 19, 3, 80),
    (29, 20, 4, 100),
    (20, 25, 3, -50),
    (9, 31, 4, 34),
    (31, 32, 3, 30),
];

const fn rise_height(i: i32, j: i32) -> i32 {
    let mut height = 0;
    let mut at = 0;
    while at < RISES.len() {
        let (ci, cj, reach, most) = RISES[at];
        let within = reach * reach - ((i - ci) * (i - ci) + (j - cj) * (j - cj));
        if within > 0 {
            height += most * within * within / (reach * reach * reach * reach);
        }
        at += 1;
    }
    height
}

const fn least(a: i32, b: i32) -> i32 {
    if a < b { a } else { b }
}

/// How many cells the corner (i, j) is from the basin's edge.
const fn from_edge(i: i32, j: i32) -> i32 {
    least(least(i, j), least(CELLS - i, CELLS - j))
}

/// The floor's height at the corner (i, j) of its cells, each from 0 to
/// [`CELLS`]: under 0, but for the wall at the edge.
pub const fn corner_height(i: i32, j: i32) -> i32 {
    let edge = from_edge(i, j);
    if edge <= 0 {
        return RIM;
    }
    let by_dock = (i - DOCK_CELL.0).abs() <= 1 && (j - DOCK_CELL.1).abs() <= 1;
    let mut z = if by_dock {
        DOCK_FLOOR
    } else {
        rise_height(i, j) - row_depth(j) - swell(i, j) + (mixed(i, j, 1) % 7) as i32 - 3
    };
    if z > SHOAL {
        z = SHOAL;
    }
    if edge < WALL {
        z += (WALL - edge) * (RIM - z) / WALL;
    }
    z
}

/// Whether the cell (i, j) is cut from its corner (i, j) to the far one, or
/// across the other way: every other cell, as a board's squares.
const fn cut_down(i: i32, j: i32) -> bool {
    (i + j) % 2 == 0
}

/// The floor's height under (x, y), on the triangle of its cell that the
/// place is over, as the solids draw it. Past the basin's edge it is the
/// edge's.
pub fn floor_height(x: f32, y: f32) -> f32 {
    let most = LAND - 0.01;
    let (x, y) = (x.clamp(0.0, most), y.clamp(0.0, most));
    let (i, j) = ((x / CELL as f32) as i32, (y / CELL as f32) as i32);
    let (fx, fy) = (x / CELL as f32 - i as f32, y / CELL as f32 - j as f32);
    let a = corner_height(i, j) as f32;
    let b = corner_height(i + 1, j) as f32;
    let c = corner_height(i, j + 1) as f32;
    let d = corner_height(i + 1, j + 1) as f32;
    if cut_down(i, j) {
        if fx >= fy {
            a + (b - a) * fx + (d - b) * fy
        } else {
            a + (d - c) * fx + (c - a) * fy
        }
    } else if fx + fy <= 1.0 {
        a + (b - a) * fx + (c - a) * fy
    } else {
        d + (c - d) * (1.0 - fx) + (b - d) * (1.0 - fy)
    }
}

/// The floor under a place, as a place.
pub fn floor_under(at: Vec2) -> Vec3 {
    at.at_height(floor_height(at.x, at.y))
}

/// The lowest and the highest corner of the cell (i, j).
const fn cell_span(i: i32, j: i32) -> (i32, i32) {
    let corners = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)];
    let (mut low, mut high) = (i32::MAX, i32::MIN);
    let mut at = 0;
    while at < 4 {
        let height = corner_height(corners[at].0, corners[at].1);
        if height < low {
            low = height;
        }
        if height > high {
            high = height;
        }
        at += 1;
    }
    (low, high)
}

/// How far a cell's corners may differ before it is rock, and before nothing
/// stands on it.
const STEEP: i32 = 30;

/// The palette key of the two triangles of the cell (i, j): rock where it is
/// steep, sand on the shelf, darker sand on the slope and dark rock in the
/// trench.
const fn cell_key(i: i32, j: i32) -> char {
    let (low, high) = cell_span(i, j);
    let depth = -(low + high) / 2;
    if high - low > STEEP {
        if depth < SLOPE_END as i32 { 'M' } else { 'L' }
    } else if depth < SHALLOWS_END as i32 {
        if mixed(i, j, 9).is_multiple_of(6) { 'd' } else { 'c' }
    } else if depth < SLOPE_END as i32 {
        if mixed(i, j, 9).is_multiple_of(5) { 'M' } else { 'b' }
    } else if mixed(i, j, 9).is_multiple_of(5) {
        'M'
    } else {
        'L'
    }
}

/// `seabed.mesh`: the floor as 25 solids, `sea_0` to `sea_24`, each
/// [`CHUNK`] cells a side with its own corner at its origin, row by row from
/// the top-left.
pub fn seabed_mesh() -> String {
    let mut text = String::from(
        "# Abyss Miner's seabed, 25 solids of 8 by 8 cells of 32 units, written by\n\
         # `cargo run -q --example seabed` from `abyss::seabed::seabed_mesh`.\n\
         # A test fails when this file is not what that function gives.\n",
    );
    for chunk in 0..CHUNKS * CHUNKS {
        let (ci, cj) = ((chunk % CHUNKS) * CHUNK, (chunk / CHUNKS) * CHUNK);
        let _ = writeln!(text, "\nsolid sea_{chunk}");
        for j in 0..=CHUNK {
            for i in 0..=CHUNK {
                let _ = writeln!(
                    text,
                    "corner c{i}_{j} {} {} {}",
                    i * CELL,
                    j * CELL,
                    corner_height(ci + i, cj + j)
                );
            }
        }
        for j in 0..CHUNK {
            for i in 0..CHUNK {
                let at = |di: i32, dj: i32| (i + di, j + dj);
                let (a, b, c, d) = (at(0, 0), at(1, 0), at(0, 1), at(1, 1));
                let pair = if cut_down(ci + i, cj + j) {
                    [[a, b, d], [a, d, c]]
                } else {
                    [[a, b, c], [b, d, c]]
                };
                let key = cell_key(ci + i, cj + j);
                for corners in pair {
                    let [a, b, c] = corners.map(|(i, j)| format!("c{i}_{j}"));
                    let _ = writeln!(text, "triangle {a} {b} {c} {key}");
                }
            }
        }
    }
    text
}

/// An ore, by where it lies: copper on the shelf, cobalt on the slope and
/// lumen in the trench.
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
            Zone::Shallows => Ore::Copper,
            Zone::Slope => Ore::Cobalt,
            Zone::Trench => Ore::Lumen,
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub x: i32,
    pub y: i32,
    pub stands: Stands,
    pub size: i32,
    pub turn: i32,
}

impl Spot {
    /// Where it stands, on the floor.
    pub fn pos(&self) -> Vec3 {
        floor_under(vec2(self.x as f32, self.y as f32))
    }

    pub fn scale(&self) -> f32 {
        self.size as f32 / 100.0
    }

    pub fn angle(&self) -> f32 {
        self.turn as f32 * TAU / 64.0
    }
}

/// The squares a side of the grid spots stand in, their width, and the most
/// spots there are.
const SQUARES: i32 = 20;
const SQUARE: i32 = 64;
pub const MAX_SPOTS: usize = (SQUARES * SQUARES) as usize;

const fn square(v: i32) -> i32 {
    v * v
}

/// What stands in a square, by how deep the floor is there and a draw of 100.
const fn stands_at(depth: i32, pick: u32, ore: bool) -> Stands {
    if depth < SHALLOWS_END as i32 {
        if ore {
            return Stands::Ore(Ore::Copper);
        }
        match pick {
            0..=37 => Stands::Kelp,
            38..=51 => Stands::Fan,
            52..=61 => Stands::FanOrange,
            62..=73 => Stands::Tube,
            74..=83 => Stands::Brain,
            84..=92 => Stands::RockA,
            _ => Stands::RockB,
        }
    } else if depth < SLOPE_END as i32 {
        if ore {
            return Stands::Ore(Ore::Cobalt);
        }
        match pick {
            0..=27 => Stands::RockA,
            28..=47 => Stands::RockB,
            48..=71 => Stands::Boulder,
            72..=87 => Stands::Kelp,
            _ => Stands::Tube,
        }
    } else {
        if ore {
            return Stands::Ore(Ore::Lumen);
        }
        match pick {
            0..=37 => Stands::Boulder,
            38..=57 => Stands::RockA,
            _ => Stands::GlowWeed,
        }
    }
}

/// Every spot, and how many of the array they are: one in most
/// of the squares of a grid of 64 units, moved within its square, and none on
/// the walls, on a steep cell or at the dock.
const fn spots() -> ([Spot; MAX_SPOTS], usize) {
    let none = Spot {
        x: 0,
        y: 0,
        stands: Stands::RockA,
        size: 0,
        turn: 0,
    };
    let mut out = [none; MAX_SPOTS];
    let mut count = 0;
    let mut gy = 0;
    while gy < SQUARES {
        let mut gx = 0;
        while gx < SQUARES {
            let x = SQUARE / 2 + gx * SQUARE + (mixed(gx, gy, 2) % 44) as i32 - 22;
            let y = SQUARE / 2 + gy * SQUARE + (mixed(gx, gy, 3) % 44) as i32 - 22;
            let (ci, cj) = (x / CELL, y / CELL);
            let (low, high) = cell_span(ci, cj);
            let kept = mixed(gx, gy, 4) % 100 < 88
                && from_edge(ci, cj) > WALL
                && from_edge(ci + 1, cj + 1) > WALL
                && high - low <= STEEP
                && square(x - DOCK.x as i32) + square(y - DOCK.y as i32) > square(70);
            if kept {
                let ore = mixed(gx, gy, 8) % 100 < 16;
                let stands = stands_at(-(low + high) / 2, mixed(gx, gy, 5) % 100, ore);
                let wide = match stands {
                    Stands::Boulder => 160,
                    Stands::RockA | Stands::RockB => 110,
                    Stands::Ore(_) => 1,
                    _ => 70,
                };
                out[count] = Spot {
                    x,
                    y,
                    stands,
                    size: 90 + (mixed(gx, gy, 6) % wide) as i32,
                    turn: (mixed(gx, gy, 7) % 64) as i32,
                };
                count += 1;
            }
            gx += 1;
        }
        gy += 1;
    }
    (out, count)
}

const SPOTS: ([Spot; MAX_SPOTS], usize) = spots();

/// Everything that stands on the floor, ore among it.
pub fn all_spots() -> &'static [Spot] {
    &SPOTS.0[..SPOTS.1]
}

/// The edge a swimmer is kept from, each way, whatever the walls do.
pub const MARGIN: f32 = CELL as f32;

/// Where the crew's boat lies when a game begins.
pub const START_BOAT: Vec2 = vec2(440.0, 1000.0);

/// Whether a ball of `radius` at `at` is where nothing under water can be:
/// [`solid`], or above [`CEILING`].
pub fn blocked(at: Vec3, radius: f32) -> bool {
    at.z > CEILING || solid(at, radius)
}

/// Whether a ball of `radius` at `at` is in something: in the floor, past the
/// basin's margin, in the dock or in a rock. For what may be at the surface.
pub fn solid(at: Vec3, radius: f32) -> bool {
    if at.x < MARGIN || at.y < MARGIN || at.x > LAND - MARGIN || at.y > LAND - MARGIN {
        return true;
    }
    if at.z < floor_height(at.x, at.y) + radius {
        return true;
    }
    in_dock(at, radius) || in_rock(at, radius)
}

/// Whether a ball of `radius` at `at` is in the dock.
pub fn in_dock(at: Vec3, radius: f32) -> bool {
    let reach = DOCK_HALF + radius * 0.7;
    (at.x - DOCK.x).abs() < reach
        && (at.y - DOCK.y).abs() < reach
        && at.z < DOCK.z + DOCK_HIGH + radius * 0.6
}

/// Whether a ball of `radius` at `at` is in a rock's drum.
pub fn in_rock(at: Vec3, radius: f32) -> bool {
    all_spots().iter().any(|spot| {
        let Some((wide, high)) = spot.stands.drum() else {
            return false;
        };
        let (dx, dy) = (at.x - spot.x as f32, at.y - spot.y as f32);
        let reach = wide * spot.scale() + radius * 0.7;
        if dx.abs() >= reach || dy.abs() >= reach || dx * dx + dy * dy >= reach * reach {
            return false;
        }
        at.z < floor_height(spot.x as f32, spot.y as f32) + high * spot.scale() + radius * 0.6
    })
}

/// Whether the floor stands between two places: the line between them, tried
/// every 12 units or so.
pub fn floor_between(a: Vec3, b: Vec3) -> bool {
    let steps = ((b - a).length() / 12.0) as i32 + 1;
    (1..steps).any(|step| {
        let at = a + (b - a) * (step as f32 / steps as f32);
        at.z < floor_height(at.x, at.y)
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

/// The seabed's part of the scene that is open: the floor's solids and what
/// stands on it but the ore, each no farther than `reach` from `eye` along
/// the ground, since the water hides the rest.
pub fn draw(d: &mut DrawList, eye: Vec3, reach: f32, tick: u32) {
    let side = (CHUNK * CELL) as f32;
    for chunk in 0..CHUNKS * CHUNKS {
        let at = vec2((chunk % CHUNKS) as f32 * side, (chunk / CHUNKS) as f32 * side);
        let (dx, dy) = (
            (eye.x - (at.x + side / 2.0)).abs() - side / 2.0,
            (eye.y - (at.y + side / 2.0)).abs() - side / 2.0,
        );
        if dx > reach || dy > reach {
            continue;
        }
        d.solid(SEA_NAMES[chunk as usize], at.at_height(0.0))
            .no_shadow()
            .tag("sea", chunk as u32);
    }
    for (id, spot) in all_spots().iter().enumerate() {
        if matches!(spot.stands, Stands::Ore(_)) {
            continue;
        }
        let pos = spot.pos() + vec3(0.0, 0.0, -1.0);
        if (pos.x - eye.x).abs() > reach || (pos.y - eye.y).abs() > reach {
            continue;
        }
        let (name, id) = (spot.stands.name(), id as u32);
        match spot.stands {
            Stands::Kelp => {
                // A stand of three stalks, each leaning its own way.
                for stalk in 0..3 {
                    let off = vec3(
                        (mixed(spot.x, stalk, 21) % 21) as f32 - 10.0,
                        (mixed(spot.y, stalk, 22) % 21) as f32 - 10.0,
                        0.0,
                    );
                    let at = floor_under((pos + off).ground()) + vec3(0.0, 0.0, -1.0);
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
