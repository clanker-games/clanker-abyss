//! The shape of the sea: how deep the floor lies everywhere, where each zone
//! is, and the tunnels under it.
//!
//! The sea is two drowned craters side by side, [`EAST`] units wide and [`SOUTH`]
//! high, about 8 units to a metre, with a rim standing out of the water all
//! round. The north is deep, the south shallow. The west one was the whole sea
//! until v0.8, [`FIRST`] units a side, and is as it was; between the two its old
//! rim stands as a ridge of islands with [`GATES`] through it. [`corner_height`] is the floor's height at a
//! corner of its cells, a whole number: `sea.land` is written from it by
//! `cargo run -q --release --example seabed`, and everything else in the game
//! reads that file through [`crate::seabed`].
//!
//! What the shape is made of, in the order it is worked: a table of depths a
//! wide grid apart, bent by noise and stepped into cliffs; the reef, with its
//! sand lanes and coral heads; the blue hole; single rises and cays; the level
//! base site; the lane a large sub takes from it to the trench; the rim; and
//! last the tunnels, cut under all of it.
//!
//! It is worked in `f64` by `+`, `-`, `*`, `/` and square roots alone, which
//! give the same bits on every machine.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// The floor's cells: [`CELL`] units wide, so many from west to east and from
/// north to south, from (0, 0).
pub const CELL: i32 = 16;
pub const COLUMNS: i32 = 576;
pub const ROWS: i32 = 384;
/// The sea's sides in units: where its east edge is, and its south.
pub const EAST: f32 = (CELL * COLUMNS) as f32;
pub const SOUTH: f32 = (CELL * ROWS) as f32;
/// The side of the first crater, which was the whole sea until v0.8. What is
/// laid over the sea is laid over this square first and in the order it had, for
/// a save names a spot and a den by its place in their lists.
pub const FIRST: i32 = 6144;

/// Where the boat starts, on the surface over the reef.
pub const START_BOAT: Vec3 = vec3(3072.0, 4352.0, 0.0);
/// The middle of the level ground meant for a first base, on its floor, and
/// how far round it the floor is level.
pub const BASE_SITE: Vec3 = vec3(3712.0, 5008.0, -112.0);
pub const BASE_LEVEL: f32 = 170.0;
/// The middle of the blue hole in the reef's west, and its floor's depth.
pub const BLUE_HOLE: Vec2 = vec2(2640.0, 4470.0);
pub const HOLE_DEPTH: f32 = 330.0;
/// How much deeper the first reef lies than until v0.12: 4 m, so there is water to
/// swim in over it. What stands on it was laid by the ground it had then, for a save
/// names a spot by its place in the list, and went down with it.
const LOWERED: f64 = 32.0;
/// The sand cay that stands out of the water by the reef.
pub const CAY: Vec2 = vec2(3460.0, 4040.0);
/// Where the wrecked ship lies, on level ground.
pub const WRECK: Vec2 = vec2(4850.0, 4000.0);
/// The way a large sub takes from the base site to the trench: (x, y, depth
/// the floor is at least). [`LANE_HALF`] units each side of it are open.
pub const LANE: [(f32, f32, f32); 9] = [
    (3712.0, 5008.0, 112.0),
    (4120.0, 4720.0, 118.0),
    (4230.0, 4180.0, 128.0),
    (4000.0, 3620.0, 156.0),
    (3700.0, 3150.0, 250.0),
    (3480.0, 2620.0, 400.0),
    (3300.0, 2060.0, 560.0),
    (3100.0, 1420.0, 820.0),
    (3072.0, 900.0, 1000.0),
];
pub const LANE_HALF: f32 = 150.0;

/// The middle of the atoll in the east, the second shallow reef, and how far off
/// the crown of its ring is.
pub const ATOLL: Vec2 = vec2(7680.0, 4470.0);
pub const RING: f32 = 545.0;
/// The islet on the atoll's ring with the old lighthouse, in sight of the Gate.
pub const LIGHT_ISLE: Vec2 = vec2(7215.0, 4180.0);
/// Level ground in the east's flats, as [`BASE_SITE`] is: its middle on its floor.
pub const EAST_SITE: Vec3 = vec3(6960.0, 5330.0, -120.0);
/// Where the old barges lie.
pub const BARGES: Vec2 = vec2(7060.0, 3330.0);

/// The ways through the ridge between the two craters: from and to, half how wide
/// each is, and the depth its floor is at least. The Gate, which the boat takes;
/// the shoals; and the deep gate, for the large sub.
pub const GATES: [(Vec2, Vec2, f32, f32); 3] = [
    (vec2(5500.0, 4640.0), vec2(6640.0, 4560.0), 270.0, 132.0),
    (vec2(5560.0, 3480.0), vec2(6640.0, 3500.0), 110.0, 58.0),
    (vec2(5480.0, 2240.0), vec2(6640.0, 2280.0), 230.0, 330.0),
];

/// A whole number from two, mixed: every small rise, and where things stand,
/// come from it, so they are the same on every machine.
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

/// `t` from 0 to 1, eased at both ends.
fn eased(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn blend(a: f64, b: f64, share: f64) -> f64 {
    a + (b - a) * share
}

/// Smooth noise from -1 to 1, its lumps about `wide` units across.
pub fn noise(x: f64, y: f64, wide: f64, salt: u32) -> f64 {
    let (gx, gy) = (x / wide, y / wide);
    let (i, j) = (gx.floor(), gy.floor());
    let (fx, fy) = (eased(gx - i), eased(gy - j));
    let at = |di: i32, dj: i32| {
        f64::from(mixed(i as i32 + di, j as i32 + dj, salt) % 2001) / 1000.0 - 1.0
    };
    let top = blend(at(0, 0), at(1, 0), fx);
    let bottom = blend(at(0, 1), at(1, 1), fx);
    blend(top, bottom, fy)
}

/// How deep the floor lies, in units, at the points of a grid 512 units
/// apart, north to south and west to east. The heights run smoothly between. The
/// fourteenth column is the thirteenth again, where the first crater ended.
const DEPTHS: [[i32; 19]; 13] = [
    [300, 400, 600, 800, 900, 950, 950, 950, 900, 800, 600, 400, 300, 300, 340, 380, 380, 340, 300],
    [300, 480, 700, 900, 1000, 1050, 1080, 1050, 1000, 900, 700, 480, 300, 300, 400, 460, 460, 400, 320],
    [320, 520, 640, 800, 980, 1080, 1100, 1080, 980, 820, 640, 460, 300, 300, 460, 540, 560, 480, 360],
    [320, 560, 620, 620, 780, 960, 1000, 960, 800, 640, 520, 420, 280, 280, 490, 610, 620, 540, 380],
    [300, 540, 600, 580, 580, 680, 760, 700, 560, 440, 400, 360, 260, 260, 470, 600, 610, 510, 370],
    [240, 380, 460, 450, 420, 440, 480, 460, 400, 350, 340, 320, 240, 240, 390, 500, 520, 430, 320],
    [180, 220, 270, 290, 270, 270, 290, 280, 280, 290, 290, 270, 200, 200, 270, 330, 350, 320, 260],
    [130, 160, 170, 160, 140, 130, 130, 150, 200, 240, 260, 240, 170, 170, 185, 195, 205, 215, 205],
    [120, 150, 160, 135, 110, 100, 96, 115, 165, 225, 250, 230, 160, 160, 145, 135, 142, 165, 165],
    [120, 150, 145, 120, 104, 96, 94, 104, 145, 190, 215, 195, 150, 150, 132, 118, 126, 146, 146],
    [110, 130, 124, 112, 104, 98, 96, 98, 112, 140, 160, 150, 120, 120, 120, 112, 118, 132, 128],
    [100, 112, 108, 102, 98, 94, 92, 92, 98, 112, 122, 112, 100, 100, 108, 104, 108, 114, 110],
    [100, 100, 100, 100, 95, 90, 90, 90, 95, 105, 110, 105, 100, 100, 100, 100, 100, 100, 100],
];
const APART: f64 = 512.0;

/// The table's depth at a place, by a cubic B-spline through its points: no
/// flat steps at them, and no edge between.
fn table_depth(x: f64, y: f64) -> f64 {
    let weights = |t: f64| {
        let u = 1.0 - t;
        [
            u * u * u / 6.0,
            (3.0 * t * t * t - 6.0 * t * t + 4.0) / 6.0,
            (-3.0 * t * t * t + 3.0 * t * t + 3.0 * t + 1.0) / 6.0,
            t * t * t / 6.0,
        ]
    };
    let (gx, gy) = ((x / APART).clamp(0.0, 17.999), (y / APART).clamp(0.0, 11.999));
    let (i, j) = (gx.floor(), gy.floor());
    let (wx, wy) = (weights(gx - i), weights(gy - j));
    let mut depth = 0.0;
    for (dj, wy) in wy.into_iter().enumerate() {
        for (di, wx) in wx.into_iter().enumerate() {
            let row = (j as i32 + dj as i32 - 1).clamp(0, 12) as usize;
            let column = (i as i32 + di as i32 - 1).clamp(0, 18) as usize;
            depth += f64::from(DEPTHS[row][column]) * wx * wy;
        }
    }
    depth
}

/// A cliff between two depths: the floor holds near `from`, then falls to
/// `to` over a short way.
fn cliff(depth: f64, from: f64, to: f64) -> f64 {
    if depth <= from || depth >= to {
        return depth;
    }
    let t = eased(eased((depth - from) / (to - from)));
    blend(from, to, t)
}

/// How far a place is within the reef: 1 on its top, 0 off it, between on its
/// edge, which runs out in spurs and back in bays.
fn reef_share(x: f64, y: f64) -> f64 {
    let out = from_reef(x, y)
        + 0.20 * noise(x, y, 290.0, 41)
        + 0.09 * noise(x, y, 95.0, 42);
    eased((1.0 - out) / 0.12)
}

/// How far a place is from the middle of the reef, 1 at its edge but for the spurs
/// and the bays of it.
fn from_reef(x: f64, y: f64) -> f64 {
    let (dx, dy) = ((x - 3060.0) / 830.0, (y - 4330.0) / 660.0);
    (dx * dx + dy * dy).sqrt()
}

/// The cells round the first reef, west to east and north to south, outside which no
/// ground was lowered with it.
pub(crate) const REEF_CELLS: ((i32, i32), (i32, i32)) = ((122, 262), (210, 331));

/// Whether a place may have other ground than until v0.12, when the reef lay higher.
pub(crate) fn lowered(at: Vec2) -> bool {
    from_reef(f64::from(at.x), f64::from(at.y)) < 1.33
}

/// How far a place is within a sand lane of the reef, 0 to 1: the lanes wind
/// where a noise is near 0, so they join up.
fn lane_share(x: f64, y: f64) -> f64 {
    let wave = noise(x, y, 250.0, 43) + 0.25 * noise(x, y, 80.0, 44);
    eased((0.17 - wave.abs()) / 0.10)
}

/// The ways a boat gets in over the atoll's ring: which way from its middle, as a
/// step of length 1, and half how wide each is. The first faces the Gate.
const MOUTHS: [((f64, f64), f64); 3] = [((-0.995, 0.1), 80.0), ((0.8, 0.6), 62.0), ((0.28, -0.96), 56.0)];

/// The atoll's ground at a place, over what it stands on: its ring, crowned with
/// coral heads and cut by [`MOUTHS`], round a lagoon with a floor of pale sand and
/// a few heads in it. The depth of its top, and how far the place is in it, 0 to 1.
fn atoll(x: f64, y: f64) -> Option<(f64, f64)> {
    let (dx, dy) = (x - f64::from(ATOLL.x), y - f64::from(ATOLL.y));
    // Longer from the north-west to the south-east than across.
    const DIAGONAL: f64 = std::f64::consts::FRAC_1_SQRT_2;
    let (along, across) = ((dx + dy) * DIAGONAL, (dy - dx) * DIAGONAL);
    let far = (along * along / 1.16 + across * across * 1.1).sqrt();
    if far > 900.0 {
        return None;
    }
    let far = far + 92.0 * noise(x, y, 270.0, 140) + 34.0 * noise(x, y, 95.0, 141);
    let ring = f64::from(RING);
    let share = eased((ring + 175.0 - far) / 120.0);
    if share <= 0.0 {
        return None;
    }
    let lagoon = eased((ring - 85.0 - far) / 90.0);
    let mut crown = 27.0 + 6.0 * noise(x, y, 150.0, 142) + 3.0 * noise(x, y, 44.0, 143);
    crown = blend(crown, 12.0, heads(x, y, 104.0, 150, (22.0, 48.0)) * 0.9);
    let mut floor = 45.0 + 5.0 * noise(x, y, 210.0, 144) + 1.6 * noise(x, y, 60.0, 145);
    floor = blend(floor, 19.0, heads(x, y, 190.0, 160, (20.0, 58.0)) * 0.95);
    let mut top = blend(crown, floor, lagoon);
    // The mouths: straight lanes of sand from the lagoon out over the ring.
    for ((cos, sin), half) in MOUTHS {
        let (out, aside) = (dx * cos + dy * sin, (dy * cos - dx * sin).abs());
        if out > 0.0 {
            let aside = aside + 14.0 * noise(x, y, 110.0, 146);
            let open = eased((half + 34.0 - aside) / 44.0) * eased((far - ring + 190.0) / 60.0);
            top = blend(top, top.max(47.0), open);
        }
    }
    Some((top, share))
}

/// The height a round thing on a grid adds: the most, over the grid's points
/// near, of `high` eased off to nothing at its reach.
fn heads(x: f64, y: f64, apart: f64, salt: u32, wide: (f64, f64)) -> f64 {
    let (gi, gj) = ((x / apart).floor() as i32, (y / apart).floor() as i32);
    let mut most = 0.0f64;
    for j in gj - 1..=gj + 1 {
        for i in gi - 1..=gi + 1 {
            let draw = |n: u32| f64::from(mixed(i, j, salt + n) % 1000) / 1000.0;
            if draw(0) > 0.62 {
                continue;
            }
            let cx = (f64::from(i) + 0.15 + 0.7 * draw(1)) * apart;
            let cy = (f64::from(j) + 0.15 + 0.7 * draw(2)) * apart;
            let reach = blend(wide.0, wide.1, draw(3));
            let far = ((x - cx) * (x - cx) + (y - cy) * (y - cy)).sqrt() / reach;
            most = most.max(eased((1.0 - far) / 0.55) * blend(0.6, 1.0, draw(4)));
        }
    }
    most
}

/// A rise of the floor: its middle, its reach, how high its top stands over
/// the surface (under 0, a depth), and how much of its reach is the slope.
const RISES: [(f64, f64, f64, f64, f64); 20] = [
    // Stacks that stand out of the water, to steer by.
    (1890.0, 3700.0, 84.0, 74.0, 0.75),
    (1965.0, 3772.0, 50.0, 38.0, 0.8),
    (4530.0, 5010.0, 92.0, 58.0, 0.8),
    (2170.0, 5240.0, 70.0, 44.0, 0.8),
    (3300.0, 3420.0, 60.0, 30.0, 0.85),
    // Seamounts in the deep.
    (2150.0, 1180.0, 330.0, -560.0, 0.95),
    (4150.0, 1050.0, 360.0, -500.0, 0.95),
    (2750.0, 2250.0, 230.0, -330.0, 0.9),
    // The vents' cones.
    (1310.0, 1820.0, 170.0, -470.0, 0.8),
    (1560.0, 2060.0, 130.0, -500.0, 0.8),
    (1160.0, 2130.0, 140.0, -480.0, 0.8),
    (1600.0, 1650.0, 120.0, -520.0, 0.8),
    // The massif the hollows run through.
    (4420.0, 2520.0, 620.0, -205.0, 0.55),
    // The east: the Gate's two posts, a stack off the atoll and one by the kelp.
    (6130.0, 4255.0, 96.0, 128.0, 0.7),
    (6170.0, 4985.0, 88.0, 104.0, 0.72),
    (7010.0, 3890.0, 58.0, 46.0, 0.8),
    (8560.0, 3920.0, 82.0, 66.0, 0.78),
    // The massif the galleries run through, and two seamounts beside it.
    (7980.0, 2260.0, 700.0, -215.0, 0.55),
    (7060.0, 1420.0, 300.0, -330.0, 0.92),
    (8420.0, 1130.0, 260.0, -290.0, 0.9),
];
/// The isles of the atoll's ring, each its middle, its reach and how high it is. The
/// first is [`LIGHT_ISLE`].
const ISLETS: [(f64, f64, f64, f64); 3] = [
    (LIGHT_ISLE.x as f64, LIGHT_ISLE.y as f64, 232.0, 11.0),
    (8060.0, 4900.0, 130.0, 6.0),
    (7905.0, 4015.0, 112.0, 5.0),
];
/// Which of [`RISES`] are the vents' cones, whose tops are sunk.
const CONES: std::ops::Range<usize> = 8..12;

/// How near a place is to a line of points: how far off it, and the third
/// number of the points there.
fn to_line(x: f64, y: f64, line: &[(f32, f32, f32)]) -> (f64, f64) {
    let mut best = (f64::MAX, 0.0);
    for pair in line.windows(2) {
        let [a, b] = [pair[0], pair[1]].map(|(x, y, z)| (f64::from(x), f64::from(y), f64::from(z)));
        let (wx, wy) = (b.0 - a.0, b.1 - a.1);
        let t = (((x - a.0) * wx + (y - a.1) * wy) / (wx * wx + wy * wy)).clamp(0.0, 1.0);
        let (dx, dy) = (x - a.0 - wx * t, y - a.1 - wy * t);
        let far = (dx * dx + dy * dy).sqrt();
        if far < best.0 {
            best = (far, blend(a.2, b.2, t));
        }
    }
    best
}

/// How far a place is, along the ground, from the middle of the large sub's
/// lane.
pub fn from_lane(at: Vec2) -> f32 {
    to_line(f64::from(at.x), f64::from(at.y), &LANE).0 as f32
}

fn off(x: f64, y: f64, at: Vec2) -> f64 {
    let (dx, dy) = (x - f64::from(at.x), y - f64::from(at.y));
    (dx * dx + dy * dy).sqrt()
}

/// How wide the crater's rim is, from the sea's edge in.
const RIM: f64 = 330.0;
/// How round its corners are, and how far a headland comes in from the edge.
const CORNER: f64 = 1500.0;
const HEADLAND: f64 = 330.0;

/// How far a place is in from where the rim of a crater is highest that lies from
/// the sea's west edge to `east`: under 0 behind it.
fn from_rim(x: f64, y: f64, east: f64) -> f64 {
    let (wide, high) = (east / 2.0, f64::from(SOUTH) / 2.0);
    let (dx, dy) = ((x - wide).abs() - wide + CORNER, (y - high).abs() - high + CORNER);
    let out = (dx.max(0.0) * dx.max(0.0) + dy.max(0.0) * dy.max(0.0)).sqrt();
    let edge = CORNER - out - dx.max(dy).min(0.0);
    let wide = 0.5 + 0.62 * noise(x, y, 760.0, 50) + 0.24 * noise(x, y, 260.0, 63);
    edge - HEADLAND * wide.clamp(0.0, 1.0)
}

/// How far a place is in from where the rim round the whole sea is highest: under
/// 0 behind it. The ridge between the craters is not of it.
pub(crate) fn from_shore(x: f64, y: f64) -> f64 {
    from_rim(x, y, f64::from(EAST))
}

/// How wide the crest of the ridge is, past where the first crater's rim is
/// highest, and how far it falls away to the east.
const CREST: f64 = 40.0;
const FALLS: f64 = 300.0;

/// How much of its height the ridge between the craters has at a place, 0 to 1,
/// and how far a way through it is open there. West of its crest it is the first
/// crater's own rim.
fn ridge(x: f64, y: f64) -> (f64, f64) {
    let edge = from_rim(x, y, f64::from(FIRST));
    if edge >= RIM || edge <= -CREST - FALLS {
        return (0.0, 0.0);
    }
    let share = eased((RIM - edge) / RIM) * (1.0 - eased((-edge - CREST) / FALLS));
    (share, gate(x, y).0)
}

/// How far a place is in one of [`GATES`], 0 to 1, and how deep that is.
fn gate(x: f64, y: f64) -> (f64, f64) {
    let mut most = (0.0, 0.0);
    for (from, to, half, deep) in GATES {
        let line = [(from.x, from.y, 0.0), (to.x, to.y, 0.0)];
        let far = to_line(x, y, &line).0 + 34.0 * noise(x, y, 180.0, 147);
        let open = eased((f64::from(half) + 130.0 - far) / 130.0);
        if open > most.0 {
            most = (open, f64::from(deep));
        }
    }
    most
}

/// Whether a place is on the rim, which nobody walks on: its shore and all that is
/// behind it, and the ridge between the craters.
pub(crate) fn on_the_rim(at: Vec2) -> bool {
    let (x, y) = (f64::from(at.x), f64::from(at.y));
    let (share, open) = ridge(x, y);
    from_shore(x, y) < RIM || share > 0.0 && open < 0.5
}

/// Whether a place of the first crater has other ground than until v0.8, when its
/// rim was whole: a way through it, or the back of what is the ridge now.
pub(crate) fn opened(at: Vec2) -> bool {
    let (x, y) = (f64::from(at.x), f64::from(at.y));
    let edge = from_rim(x, y, f64::from(FIRST));
    // A cell more each way, for the height of a place comes from the corners round it.
    x < f64::from(FIRST) && (edge < -CREST + 24.0 || edge < RIM + 24.0 && {
        let side = f64::from(CELL);
        [(0.0, 0.0), (side, 0.0), (-side, 0.0), (0.0, side), (0.0, -side), (side, side), (-side, -side)].iter().any(|(dx, dy)| gate(x + dx, y + dy).0 > 0.0)
    })
}

/// The ground's height at a place with no tunnel cut in it: the floor, and
/// the roof of a tunnel.
pub fn ground(x: f64, y: f64) -> f64 {
    ground_when(x, y, false)
}

/// The same, or, of the first crater, as it was `before` the sea grew and its reef
/// was lowered.
fn ground_when(x: f64, y: f64, before: bool) -> f64 {
    let bend = |salt: u32| 150.0 * noise(x, y, 560.0, salt) + 45.0 * noise(x, y, 170.0, salt + 1);
    let mut depth = table_depth(x + bend(51), y + bend(53));
    depth += 16.0 * noise(x, y, 330.0, 55);
    depth = cliff(depth, 175.0, 345.0);
    depth = cliff(depth, 640.0, 880.0);
    let rough = 1.0 + (depth / 300.0).min(2.2);
    depth += rough * (4.0 * noise(x, y, 96.0, 56) + 2.0 * noise(x, y, 40.0, 57));

    // The reef.
    let lower = if before { 0.0 } else { LOWERED };
    let reef = reef_share(x, y);
    if reef > 0.0 {
        let mut top = 38.0 + lower + 7.0 * noise(x, y, 170.0, 45) + 3.0 * noise(x, y, 48.0, 46);
        let lane = lane_share(x, y);
        let by_boat = eased((150.0 - off(x, y, START_BOAT.ground())) / 60.0);
        let heads = heads(x, y, 118.0, 60, (22.0, 46.0)) * (1.0 - lane) * (1.0 - by_boat);
        top = blend(top, 13.0 + lower, heads);
        top = blend(top, 60.0 + lower + 3.0 * noise(x, y, 60.0, 47), lane);
        top = blend(top, 50.0 + lower + 2.0 * noise(x, y, 60.0, 47), by_boat);
        depth = blend(depth, top.min(depth), reef);
    } else {
        // Patches of coral rock on the flats round it.
        let near = eased((190.0 - depth) / 60.0);
        depth -= 26.0 * near * heads(x, y, 310.0, 70, (30.0, 90.0));
    }

    // The atoll.
    if let Some((top, share)) = atoll(x, y) {
        depth = blend(depth, top.min(depth), share);
    }

    // The blue hole: a rim, a shaft, a ledge and the floor, which lie where they did.
    let far = off(x, y, BLUE_HOLE) + 14.0 * noise(x, y, 80.0, 48);
    if far < 170.0 {
        depth = blend(depth, 30.0 + lower, eased((170.0 - far) / 40.0) * 0.8);
        let shaft = eased((136.0 - far) / 26.0) * (122.0 - lower);
        let well = eased((96.0 - far) / 24.0) * (f64::from(HOLE_DEPTH) - 152.0);
        depth += shaft + well;
    }

    // Single rises.
    for (index, &(cx, cy, reach, top, slope)) in RISES.iter().enumerate() {
        let far = ((x - cx) * (x - cx) + (y - cy) * (y - cy)).sqrt() / reach
            + 0.13 * noise(x, y, 64.0, 80 + index as u32);
        if far >= 1.0 {
            continue;
        }
        let mut share = eased((1.0 - far) / slope);
        if CONES.contains(&index) && far < 0.3 {
            share -= 0.45 * eased((0.3 - far) / 0.16);
        }
        let top = top + 9.0 * noise(x, y, 40.0, 58);
        depth = depth.min(blend(depth, -top, share));
    }
    // The cay: a gentle beach, as long as makes it as wide over the water and no
    // steeper than while the reef lay higher.
    let far = off(x, y, CAY) + 16.0 * noise(x, y, 90.0, 49);
    let wide = if before { 190.0 } else { 252.0 };
    if far < wide {
        let beach = eased((wide - far) / wide);
        depth = depth.min(blend(depth, -9.0, beach));
        if !before {
            // And nowhere shallower than it was, where its longer foot would reach out
            // over the reef's edge.
            depth = depth.max(-ground_when(x, y, true));
        }
    }
    // The light's isle, and two bars of sand on the ring, awash at their tops.
    for (n, (cx, cy, reach, high)) in ISLETS.into_iter().enumerate() {
        let far = ((x - cx) * (x - cx) + (y - cy) * (y - cy)).sqrt() + 15.0 * noise(x, y, 84.0, 148 + n as u32);
        if far < reach {
            depth = depth.min(blend(depth, -high, eased((reach - far) / reach)));
        }
    }

    // Level ground for a base and for the wreck, and the wreck's long scar.
    let level = |far: f64, wide: f64| eased((wide + 110.0 - far) / 110.0);
    let scar = [(5290.0, 3180.0, 262.0), (WRECK.x, WRECK.y, 246.0)];
    let (far, floor) = to_line(x, y, &scar);
    depth = blend(depth, floor + 3.0 * noise(x, y, 60.0, 59), eased((130.0 - far) / 70.0));
    depth = blend(depth, 244.0, level(off(x, y, WRECK), 190.0));
    depth = blend(depth, f64::from(-EAST_SITE.z), level(off(x, y, EAST_SITE.ground()), f64::from(BASE_LEVEL) + 24.0));
    depth = blend(depth, 236.0 + 3.0 * noise(x, y, 60.0, 59), level(off(x, y, BARGES), 210.0));
    let site = off(x, y, BASE_SITE.ground());
    depth = blend(depth, f64::from(-BASE_SITE.z), level(site, f64::from(BASE_LEVEL) + 24.0));

    // The large sub's lane, no shallower than it says.
    let (far, floor) = to_line(x, y, &LANE);
    if site > f64::from(BASE_LEVEL) + 24.0 {
        let far = far + 26.0 * noise(x, y, 150.0, 61);
        let open = eased((f64::from(LANE_HALF) + 230.0 - far) / 200.0);
        depth = depth.max(blend(depth, floor, open));
    }

    // The crater's rim: up out of the water, higher here and lower there.
    // Its corners are round, and its shore runs in and out: headlands and
    // coves, a shelf of shoals before the one and the other.
    let shore = |edge: f64| eased((RIM - edge) / RIM);
    let rim = if before {
        shore(from_rim(x, y, f64::from(FIRST)))
    } else {
        let (share, open) = ridge(x, y);
        // The floor of a way through is no shallower than it says, right through.
        if share > 0.0 && open > 0.0 {
            let (_, deep) = gate(x, y);
            depth = blend(depth, depth.max(deep + 5.0 * noise(x, y, 90.0, 149)), open * eased(share * 4.0));
        }
        shore(from_shore(x, y)).max(share * (1.0 - open))
    };
    if rim > 0.0 {
        let crest = 95.0 + 75.0 * noise(x, y, 520.0, 52) + 26.0 * noise(x, y, 90.0, 54);
        depth = blend(depth, -crest.max(22.0), rim);
    }
    -depth
}

/// A tunnel: points of its middle line, each its place, its floor's depth,
/// half its width and its height. Straight between them.
type Tunnel = &'static [(f32, f32, f32, f32, f32)];

/// Every tunnel, those of the first crater first. The throat runs from the blue hole's ledge under the reef
/// and out through the wall; the hollows are halls and passages through the
/// massif in the first crater's north-east, with three ways in; the kiln runs
/// under the vents between two cones. In the east the keyhole is a swim under the
/// atoll's ring, and the galleries are halls in a massif of their own.
const TUNNELS: [Tunnel; 11] = [
    // The throat.
    &[
        (2640.0, 4470.0, 312.0, 70.0, 90.0),
        (2600.0, 4290.0, 300.0, 44.0, 64.0),
        (2470.0, 4060.0, 285.0, 52.0, 74.0),
        (2520.0, 3800.0, 290.0, 88.0, 100.0),
        (2430.0, 3560.0, 300.0, 50.0, 70.0),
        (2400.0, 3300.0, 312.0, 46.0, 66.0),
        (2380.0, 3050.0, 326.0, 60.0, 70.0),
    ],
    // The hollows: the south door to the great hall.
    &[
        (4230.0, 3190.0, 322.0, 66.0, 80.0),
        (4290.0, 2960.0, 332.0, 52.0, 70.0),
        (4400.0, 2760.0, 345.0, 62.0, 84.0),
        (4430.0, 2530.0, 366.0, 170.0, 140.0),
    ],
    // The hall to the west door, on the large sub's lane.
    &[
        (4430.0, 2530.0, 366.0, 170.0, 140.0),
        (4200.0, 2440.0, 380.0, 58.0, 74.0),
        (4010.0, 2470.0, 400.0, 90.0, 96.0),
        (3800.0, 2400.0, 440.0, 60.0, 76.0),
        (3600.0, 2380.0, 520.0, 60.0, 76.0),
    ],
    // The hall to the crystal chamber, a dead end.
    &[
        (4430.0, 2530.0, 366.0, 170.0, 140.0),
        (4610.0, 2400.0, 390.0, 46.0, 60.0),
        (4760.0, 2300.0, 410.0, 110.0, 120.0),
    ],
    // The chamber to the north door, down toward the trench.
    &[
        (4760.0, 2300.0, 410.0, 110.0, 120.0),
        (4640.0, 2110.0, 440.0, 44.0, 58.0),
        (4500.0, 1930.0, 480.0, 60.0, 70.0),
        (4400.0, 1720.0, 560.0, 60.0, 70.0),
    ],
    // The hall's chimney side: a small loop east.
    &[
        (4430.0, 2530.0, 366.0, 170.0, 140.0),
        (4650.0, 2640.0, 372.0, 48.0, 64.0),
        (4860.0, 2620.0, 372.0, 76.0, 84.0),
        (5080.0, 2700.0, 366.0, 56.0, 70.0),
        (5330.0, 2790.0, 368.0, 60.0, 74.0),
    ],
    // The kiln, under the vents.
    &[
        (1310.0, 1820.0, 610.0, 70.0, 90.0),
        (1430.0, 1930.0, 628.0, 90.0, 86.0),
        (1560.0, 2060.0, 615.0, 60.0, 90.0),
        (1760.0, 2140.0, 612.0, 50.0, 60.0),
        (1960.0, 2160.0, 600.0, 56.0, 60.0),
    ],
    // The keyhole: from the atoll's lagoon under its ring, out to the south.
    &[
        (7640.0, 4800.0, 50.0, 40.0, 40.0),
        (7620.0, 4905.0, 66.0, 34.0, 36.0),
        (7650.0, 5010.0, 84.0, 36.0, 40.0),
        (7640.0, 5130.0, 104.0, 44.0, 50.0),
    ],
    // The galleries: the south door, by the way of the barges, to their hall.
    &[
        (7760.0, 2890.0, 318.0, 64.0, 80.0),
        (7830.0, 2660.0, 330.0, 50.0, 70.0),
        (7800.0, 2440.0, 350.0, 58.0, 78.0),
        (7950.0, 2260.0, 368.0, 140.0, 124.0),
    ],
    // The hall to the west door, over the drop.
    &[
        (7950.0, 2260.0, 368.0, 140.0, 124.0),
        (7710.0, 2160.0, 388.0, 52.0, 70.0),
        (7480.0, 2190.0, 430.0, 70.0, 84.0),
        (7300.0, 2120.0, 500.0, 60.0, 74.0),
    ],
    // The hall to the east door.
    &[
        (7950.0, 2260.0, 368.0, 140.0, 124.0),
        (8180.0, 2330.0, 380.0, 50.0, 66.0),
        (8330.0, 2180.0, 402.0, 84.0, 92.0),
        (8540.0, 2050.0, 440.0, 58.0, 70.0),
    ],
];
/// How many of them are the first crater's.
const FIRST_TUNNELS: usize = 7;

/// Where a tunnel is at a place: its floor's height and its roof's, or None
/// outside every one.
fn hollow(x: f64, y: f64) -> Option<(f64, f64)> {
    let mut found: Option<(f64, f64)> = None;
    for tunnel in TUNNELS {
        for pair in tunnel.windows(2) {
            let [a, b] = [pair[0], pair[1]]
                .map(|(x, y, z, w, h)| [x, y, z, w, h].map(f64::from));
            let (wx, wy) = (b[0] - a[0], b[1] - a[1]);
            let t = (((x - a[0]) * wx + (y - a[1]) * wy) / (wx * wx + wy * wy)).clamp(0.0, 1.0);
            let (dx, dy) = (x - a[0] - wx * t, y - a[1] - wy * t);
            let part = |n: usize| blend(a[n], b[n], t);
            let half = part(3) * (1.0 + 0.16 * noise(x, y, 70.0, 90));
            let q = (dx * dx + dy * dy).sqrt() / half;
            if q >= 1.0 {
                continue;
            }
            let floor = -part(2) + 5.0 * noise(x, y, 46.0, 91) + 14.0 * q * q * q;
            let arch = part(4) * (0.35 + 0.65 * (1.0 - q * q).sqrt());
            let roof = floor + arch + 7.0 * noise(x, y, 38.0, 92);
            found = Some(match found {
                Some((low, high)) => (low.min(floor), high.max(roof)),
                None => (floor, roof),
            });
        }
    }
    found
}

/// How thick the rock over a tunnel is at its thinnest: thinner is open.
const THIN: f64 = 9.0;

/// A corner of the floor's cells, as the tunnels have it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Over {
    /// No tunnel: the floor is the ground.
    None,
    /// A tunnel with no roof: a way in, or a cut.
    Open,
    /// A tunnel under rock: the heights of the rock's underside and its top.
    Rock { under: i32, top: i32 },
}

fn place(i: i32, j: i32) -> (f64, f64) {
    (f64::from(i * CELL), f64::from(j * CELL))
}

fn whole(z: f64) -> i32 {
    (z + 0.5).floor() as i32
}

/// The floor's height at the corner (i, j) of its cells, from 0 to [`COLUMNS`] and
/// to [`ROWS`], and what is over it.
pub fn corner(i: i32, j: i32) -> (i32, Over) {
    corner_when(i, j, false)
}

fn corner_when(i: i32, j: i32, before: bool) -> (i32, Over) {
    let (x, y) = place(i, j);
    let ground = ground_when(x, y, before);
    let Some((floor, roof)) = hollow(x, y) else {
        return (whole(ground), Over::None);
    };
    if floor >= ground {
        return (whole(ground), Over::Open);
    }
    if ground - roof < THIN {
        return (whole(floor), Over::Open);
    }
    let over = Over::Rock {
        under: whole(roof),
        top: whole(ground),
    };
    (whole(floor), over)
}

pub fn corner_height(i: i32, j: i32) -> i32 {
    corner(i, j).0
}

/// [`corner`] as it was in the first crater before the sea grew and the reef was
/// lowered.
pub(crate) fn corner_before(i: i32, j: i32) -> (i32, Over) {
    corner_when(i, j, true)
}

/// [`corner`], but with no height, 0, where no tunnel is: what the game works
/// at its start, when it has the floor from its file.
pub fn over(i: i32, j: i32) -> (i32, Over) {
    let (x, y) = place(i, j);
    if hollow(x, y).is_none() {
        return (0, Over::None);
    }
    corner(i, j)
}

/// A part of the sea, with a look, resources and dangers of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Zone {
    /// The bright reef the boat starts over.
    Reef,
    /// Sand and seagrass round the reef, where a first base goes.
    Flats,
    /// The kelp forest in the west.
    Kelp,
    /// The wrecked ship in the east.
    Graveyard,
    /// The shaft in the reef and the throat under it.
    BlueHole,
    /// The cliffs and slopes between the shallows and the deep.
    Wall,
    /// The caves in the north-east, and the rock over them.
    Hollows,
    /// The hot vents in the north-west.
    Vents,
    /// The deep floor along the north.
    Trench,
    /// The atoll in the east, the second shallow reef.
    Lantern,
}

impl Zone {
    pub const ALL: [Zone; 10] = [
        Zone::Reef,
        Zone::Flats,
        Zone::Kelp,
        Zone::Graveyard,
        Zone::BlueHole,
        Zone::Wall,
        Zone::Hollows,
        Zone::Vents,
        Zone::Trench,
        Zone::Lantern,
    ];

    /// Whether it is one of the shallow reefs, where a new crew is at home.
    pub const fn is_reef(self) -> bool {
        matches!(self, Zone::Reef | Zone::Lantern)
    }

    /// Whether its floor is near the light: the reefs and what lies round them.
    pub const fn is_shallow(self) -> bool {
        matches!(self, Zone::Reef | Zone::Lantern | Zone::Flats | Zone::Kelp)
    }

    /// The zone over a place of the sea, whatever the depth.
    pub fn at(at: Vec2) -> Zone {
        Zone::when(at, false)
    }

    /// The same as it was before the sea grew, for what was laid by it.
    pub(crate) fn before(at: Vec2) -> Zone {
        Zone::when(at, true)
    }

    fn when(at: Vec2, before: bool) -> Zone {
        let (x, y) = (f64::from(at.x), f64::from(at.y));
        let ragged = 90.0 * noise(x, y, 210.0, 95) + 34.0 * noise(x, y, 70.0, 96);
        let within = |cx: f64, cy: f64, rx: f64, ry: f64| {
            let (dx, dy) = ((x - cx) / rx, (y - cy) / ry);
            (dx * dx + dy * dy).sqrt() * rx.min(ry) + ragged < rx.min(ry)
        };
        if off(x, y, BLUE_HOLE) < 150.0 {
            return Zone::BlueHole;
        }
        if reef_share(x, y) > 0.35 {
            return Zone::Reef;
        }
        if x > f64::from(FIRST) {
            if atoll(x, y).is_some_and(|(_, share)| share > 0.35) {
                return Zone::Lantern;
            }
            if within(f64::from(BARGES.x), f64::from(BARGES.y), 520.0, 400.0) {
                return Zone::Graveyard;
            }
            if within(7980.0, 2270.0, 700.0, 620.0) {
                return Zone::Hollows;
            }
            if within(8560.0, 4760.0, 400.0, 760.0) {
                return Zone::Kelp;
            }
            return if -ground(x, y) > 185.0 { Zone::Wall } else { Zone::Flats };
        }
        if within(1430.0, 1950.0, 640.0, 560.0) {
            return Zone::Vents;
        }
        if within(4560.0, 2560.0, 860.0, 780.0) {
            return Zone::Hollows;
        }
        if within(4900.0, 3900.0, 640.0, 780.0) {
            return Zone::Graveyard;
        }
        if within(1330.0, 4130.0, 830.0, 900.0) {
            return Zone::Kelp;
        }
        let depth = -ground_when(x, y, before);
        if depth > 760.0 || (y < 1100.0 && depth > 300.0) {
            Zone::Trench
        } else if depth > 185.0 {
            Zone::Wall
        } else {
            Zone::Flats
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Zone::Reef => "SUNLIT REEF",
            Zone::Flats => "THE FLATS",
            Zone::Kelp => "KELP FOREST",
            Zone::Graveyard => "SHIP GRAVEYARD",
            Zone::BlueHole => "THE BLUE HOLE",
            Zone::Wall => "THE WALL",
            Zone::Hollows => "THE HOLLOWS",
            Zone::Vents => "EMBER VENTS",
            Zone::Trench => "THE TRENCH",
            Zone::Lantern => "LANTERN REEF",
        }
    }

    /// The name of the zone at a place: those that the east has too have names of
    /// their own there.
    pub fn title_at(at: Vec2) -> &'static str {
        let zone = Zone::at(at);
        let east = at.x > FIRST as f32;
        match zone {
            Zone::Flats if east => "THE EAST FLATS",
            Zone::Kelp if east => "AMBER KELP",
            Zone::Graveyard if east => "THE BARGES",
            Zone::Wall if east => "THE EAST DROP",
            Zone::Hollows if east => "THE GALLERIES",
            _ => zone.title(),
        }
    }

    pub const fn index(self) -> usize {
        self as usize
    }
}

/// The turns of the tunnels, each a place midway between floor and roof, and
/// how wide the tunnel is there. One that two tunnels share comes once.
pub fn tunnel_places() -> impl Iterator<Item = (Vec3, f32)> {
    turns_of(&TUNNELS)
}

/// The same of the first crater's tunnels alone, and of those of the east.
pub(crate) fn first_tunnel_places() -> impl Iterator<Item = (Vec3, f32)> {
    turns_of(&TUNNELS[..FIRST_TUNNELS])
}

pub(crate) fn east_tunnel_places() -> impl Iterator<Item = (Vec3, f32)> {
    turns_of(&TUNNELS[FIRST_TUNNELS..])
}

fn turns_of(tunnels: &'static [Tunnel]) -> impl Iterator<Item = (Vec3, f32)> {
    let turns = || tunnels.iter().flat_map(|tunnel| tunnel.iter());
    turns().enumerate().filter_map(move |(n, &(x, y, depth, wide, high))| {
        let first = turns().take(n).all(|&(a, b, ..)| (a - x).abs() + (b - y).abs() > 1.0);
        first.then(|| (vec3(x, y, high * 0.45 - depth), wide))
    })
}
