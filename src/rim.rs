//! The land at the edge of the map, as it is seen: the woods and palms on the rim,
//! the streams that fall from it, the foam along its shore, and the hills and peaks
//! that stand behind it; and under the water the gardens on its wall.
//!
//! All of it is worked from the shape of the sea, [`from_shore`] and the floor's
//! height, and from no fixed place, so it follows the map where that changes. None of
//! it is in the state and none of it stops anything: nobody walks on the rim, and
//! what stands there stands over the water. The solids are `assets/rim.mesh`, written
//! by `cargo run -q --release --example seabed` from [`rim_mesh`].
//!
//! What is near is in the scene of what is over the water, with the land it stands on
//! ([`near_enough`]), and what is far in the scene of the sky.

use std::f32::consts::TAU;
use std::sync::OnceLock;

use engine::prelude::*;

use crate::heights::{CELL, EAST, SOUTH, from_shore, mixed, noise, on_the_rim};
use crate::hulls::{self, Given, Growing};
use crate::pieces;
use crate::seabed::floor_height;
use crate::surface::{Corner, solid_text};

/// How far a place is in from where the rim is highest, for one in the scene's units.
fn shore(at: Vec2) -> f32 {
    from_shore(f64::from(at.x), f64::from(at.y)) as f32
}

/// How much higher the rim is drawn near by than the floor's file has it: a little, so
/// that the file's own land, which is coarser from far, never shows over it.
pub(crate) fn lifted(height: i32, at: Vec2) -> f32 {
    let high = height as f32;
    if on_the_rim(at) { high + (high * 0.06).clamp(0.0, 5.0) } else { high }
}

/// The ground of the rim at a place, as it is drawn near by.
fn ground(at: Vec2) -> Vec3 {
    let height = floor_height(at.x, at.y);
    at.at_height(height + (height * 0.06).clamp(0.0, 5.0))
}

fn draw(i: i32, j: i32, salt: u32) -> f32 {
    (mixed(i, j, salt) % 1000) as f32 / 1000.0
}

fn soft(at: Vec2, wide: f64, salt: u32) -> f32 {
    noise(f64::from(at.x), f64::from(at.y), wide, salt) as f32
}

// The land's colors.

/// A kind of ground on the land over water.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Land {
    Wet,
    Sand,
    Rock,
    Grass,
    Woods,
}

/// Cuts a triangle where a field, given at its corners, goes through 0: what of it is
/// over 0, and what is not. Two triangles beside each other are cut alike.
fn cut(corners: [Vec3; 3], field: &dyn Fn(Vec3) -> f32) -> (Vec<[Vec3; 3]>, Vec<[Vec3; 3]>) {
    let values = corners.map(field);
    let part = |sign: f32| {
        let mut kept: Vec<Vec3> = Vec::new();
        for n in 0..3 {
            let (a, b) = (n, (n + 1) % 3);
            let (va, vb) = (values[a] * sign, values[b] * sign);
            if va >= 0.0 {
                kept.push(corners[a]);
            }
            if (va > 0.0 && vb < 0.0) || (va < 0.0 && vb > 0.0) {
                kept.push(corners[a] + (corners[b] - corners[a]) * (va / (va - vb)));
            }
        }
        (2..kept.len()).map(|n| [kept[0], kept[n - 1], kept[n]]).collect()
    };
    match values {
        [a, b, c] if a >= 0.0 && b >= 0.0 && c >= 0.0 => (vec![corners], Vec::new()),
        [a, b, c] if a <= 0.0 && b <= 0.0 && c <= 0.0 => (Vec::new(), vec![corners]),
        _ => (part(1.0), part(-1.0)),
    }
}

/// A triangle of the land over water in parts of one kind of ground each, with the
/// key of each: wet sand and dry, grass that is lighter on the tops, darker under the
/// woods, and rock in layers where it is steep. Where one ends and the next begins is a
/// line of its own and not the triangle's. `steep` is how steep the land is at a place,
/// and `tone` tells this triangle from others.
pub(crate) fn land_parts(corners: [Vec3; 3], steep: &dyn Fn(Vec2) -> f32, tone: u32) -> Vec<([Vec3; 3], String)> {
    let light = (tone % 5) as i32 - 2;
    let sandy = |at: Vec3| 9.0 + 5.0 * soft(at.ground(), 70.0, 700) - at.z;
    // Down by the sand a slope is rock sooner, or a row of green teeth stood at its foot.
    let rocky = |at: Vec3| (steep(at.ground()) - 0.45 - 0.33 * ((at.z - 12.0) / 26.0).clamp(0.0, 1.0) + 0.25 * soft(at.ground(), 90.0, 704)).min(-sandy(at) * 0.2);
    let mut parts: Vec<(Land, [Vec3; 3])> = Vec::new();
    let (rock, rest) = cut(corners, &rocky);
    parts.extend(rock.into_iter().map(|part| (Land::Rock, part)));
    for part in rest {
        let (sand, high) = cut(part, &sandy);
        for part in sand {
            let (wet, dry) = cut(part, &|at| 2.2 - at.z);
            parts.extend(wet.into_iter().map(|part| (Land::Wet, part)));
            parts.extend(dry.into_iter().map(|part| (Land::Sand, part)));
        }
        for part in high {
            let (woods, open) = cut(part, &|at| wooded(at.ground()));
            parts.extend(woods.into_iter().map(|part| (Land::Woods, part)));
            parts.extend(open.into_iter().map(|part| (Land::Grass, part)));
        }
    }
    let middle = (corners[0] + corners[1] + corners[2]) * (1.0 / 3.0);
    let top = ((middle.z - 40.0) / 90.0).clamp(0.0, 1.0);
    let layer = ((middle.z + 5.0 * soft(middle.ground(), 60.0, 701)) / 15.0).floor() as i32;
    let key = |land: Land| match land {
        Land::Wet => format!("d nudge 0 {light}"),
        Land::Sand => format!("e nudge 0 {light}"),
        Land::Rock if layer.rem_euclid(3) == 0 => format!("M nudge 0 {}", light * 2 + 8),
        Land::Rock => format!("N nudge 0 {}", light * 2),
        Land::Woods => format!("g nudge 0 {}", light * 2 + 4),
        Land::Grass => format!("h nudge {} {}", -(top * 14.0) as i32, light * 2 + (top * 8.0) as i32),
    };
    parts.into_iter().map(|(land, part)| (part, key(land))).collect()
}

/// How thick the woods are at a place, from under 0 where there are none.
fn wooded(at: Vec2) -> f32 {
    soft(at, 210.0, 702) + 0.4 * soft(at, 80.0, 703) + 0.18
}

/// Whether the woods grow at a place of the rim: what the floor's file has too.
pub(crate) fn is_wooded(at: Vec2) -> bool {
    wooded(at) > 0.0
}

// What stands on it.

/// One thing on the rim: its solid, its plainer one for far off, and where.
struct Stood {
    name: &'static str,
    far: &'static str,
    at: Vec3,
    turn: f32,
    size: f32,
}

const TREES: [(&str, &str); 3] = [("rim_tree_0", "rim_tree_far"), ("rim_tree_1", "rim_tree_far"), ("rim_tree_2", "rim_tree_far")];
/// How far apart the woods' trees are, and the side of the squares they are kept by.
const APART: f32 = 36.0;
const SQUARE: f32 = 384.0;

/// The trees, by the square they stand in.
fn trees() -> &'static [(Vec3, f32, Vec<Stood>)] {
    static TREES_: OnceLock<Vec<(Vec3, f32, Vec<Stood>)>> = OnceLock::new();
    TREES_.get_or_init(|| {
        let (across, down) = squares_of();
        let each = (SQUARE / APART).ceil() as i32;
        let mut squares = Vec::new();
        for (sj, si) in (0..down).flat_map(|j| (0..across).map(move |i| (j, i))) {
            let corner = vec2(si as f32, sj as f32) * SQUARE;
            let mut stood = Vec::new();
            for (j, i) in (0..each).flat_map(|j| (0..each).map(move |i| (sj * each + j, si * each + i))) {
                let at = vec2(i as f32 + draw(i, j, 710), j as f32 + draw(i, j, 711)) * (SQUARE / each as f32);
                stood.extend(tree(at, (i, j)));
            }
            if !stood.is_empty() {
                let middle = corner + vec2(SQUARE, SQUARE) * 0.5;
                squares.push((middle.at_height(60.0), SQUARE * 0.72 + 90.0, stood));
            }
        }
        squares
    })
}

/// How many squares there are across the sea and down it.
fn squares_of() -> (i32, i32) {
    ((EAST / SQUARE).ceil() as i32, (SOUTH / SQUARE).ceil() as i32)
}

/// Whether a place is in the sea's file by so much each way.
fn inside(at: Vec2, by: f32) -> bool {
    at.x > by && at.y > by && at.x < EAST - by && at.y < SOUTH - by
}

/// What stands at a place of the rim, if anything.
fn tree(at: Vec2, (i, j): (i32, i32)) -> Option<Stood> {
    if !inside(at, CELL as f32) {
        return None;
    }
    // The far side of the outer crest is seen by nobody. An isle has what is put there.
    let foot = ground(at);
    if foot.z < 6.0 || shore(at) < -45.0 || !on_the_rim(at) {
        return None;
    }
    let near = |x: f32, y: f32| ground(at + vec2(x, y)).z;
    let steep = (near(8.0, 0.0) - near(-8.0, 0.0)).abs().max((near(0.0, 8.0) - near(0.0, -8.0)).abs());
    let turn = draw(i, j, 712) * TAU;
    let size = 0.75 + draw(i, j, 713) * 0.6;
    let chance = draw(i, j, 714);
    if foot.z < 22.0 && steep < 9.0 && chance < 0.2 {
        return Some(Stood { name: "cay_palm", far: "cay_palm", at: foot, turn, size: size * 1.05 });
    }
    if foot.z < 13.0 || steep > 16.0 {
        return None;
    }
    let thick = wooded(at);
    if chance > if thick > 0.0 { 0.55 + thick } else { 0.07 } {
        return None;
    }
    let (name, far) = TREES[(mixed(i, j, 715) % 3) as usize];
    Some(Stood { name, far, at: foot + vec3(0.0, 0.0, -2.0), turn, size: size * (1.0 + thick.clamp(0.0, 0.5)) })
}

/// The hills behind the rim and the peaks behind those: on a wide grid, wherever that
/// is so far out from the shore.
fn ranges() -> &'static [Stood] {
    static RANGES: OnceLock<Vec<Stood>> = OnceLock::new();
    RANGES.get_or_init(|| {
        let mut all = Vec::new();
        for (cell, out, names, salt) in [(330.0_f32, 330.0..640.0_f32, ["rim_hill_0", "rim_hill_1"], 720), (640.0, 1250.0..1900.0, ["rim_peak_0", "rim_peak_1"], 730)] {
            let [first, right, last] = [-2600.0, EAST + 2600.0, SOUTH + 2600.0].map(|end| (end / cell) as i32);
            for (j, i) in (first..=last).flat_map(|j| (first..=right).map(move |i| (j, i))) {
                let at = vec2(i as f32 + 0.2 + 0.6 * draw(i, j, salt), j as f32 + 0.2 + 0.6 * draw(i, j, salt + 1)) * cell;
                if !out.contains(&-shore(at)) {
                    continue;
                }
                // High here and low there, so the line of them has a shape.
                let high = 0.86 + 0.34 * soft(at, 1500.0, salt + 2) + 0.24 * draw(i, j, salt + 3);
                let name = names[(mixed(i, j, salt + 4) % 2) as usize];
                all.push(Stood { name, far: name, at: at.at_height(-12.0), turn: draw(i, j, salt + 5) * TAU, size: high * 2.0 });
            }
        }
        all
    })
}

// The streams.

/// A stream that falls down the rim: the places of its middle, from the top to the sea.
type Stream = Vec<Vec2>;

const STREAM_STEP: f32 = 7.0;
/// The pictures a stream goes through as it falls, and the steps each stays.
const FALLS: [[&str; 3]; 8] = [
    ["rim_fall_0_0", "rim_fall_0_1", "rim_fall_0_2"],
    ["rim_fall_1_0", "rim_fall_1_1", "rim_fall_1_2"],
    ["rim_fall_2_0", "rim_fall_2_1", "rim_fall_2_2"],
    ["rim_fall_3_0", "rim_fall_3_1", "rim_fall_3_2"],
    ["rim_fall_4_0", "rim_fall_4_1", "rim_fall_4_2"],
    ["rim_fall_5_0", "rim_fall_5_1", "rim_fall_5_2"],
    ["rim_fall_6_0", "rim_fall_6_1", "rim_fall_6_2"],
    ["rim_fall_7_0", "rim_fall_7_1", "rim_fall_7_2"],
];
const FALL_STEPS: u32 = 7;

/// The streams: from the highest places of the crest, down the steepest way, the ones
/// that fall furthest for their length and stand well apart.
fn streams() -> &'static [Stream] {
    static STREAMS: OnceLock<Vec<Stream>> = OnceLock::new();
    STREAMS.get_or_init(|| {
        let mut found: Vec<(f32, Stream)> = Vec::new();
        let (across, down) = ((EAST / 96.0) as i32, (SOUTH / 96.0) as i32);
        for (j, i) in (1..down).flat_map(|j| (1..across).map(move |i| (j, i))) {
            let mut at = vec2(i as f32, j as f32) * 96.0;
            if shore(at) < 20.0 || !on_the_rim(at) || floor_height(at.x, at.y) < 85.0 {
                continue;
            }
            let top = floor_height(at.x, at.y);
            let mut way = vec![at];
            let mut heading = Vec2::ZERO;
            while way.len() < 70 && floor_height(at.x, at.y) > -3.0 {
                let rise = |dx: f32, dy: f32| floor_height(at.x + dx, at.y + dy);
                let down = vec2(rise(-12.0, 0.0) - rise(12.0, 0.0), rise(0.0, -12.0) - rise(0.0, 12.0)).normalized();
                heading = (heading * 0.55 + down * 0.45).normalized();
                let next = at + heading * STREAM_STEP;
                if floor_height(next.x, next.y) > floor_height(at.x, at.y) + 0.4 {
                    break;
                }
                at = next;
                way.push(at);
            }
            if floor_height(at.x, at.y) <= -3.0 && way.len() > 12 {
                found.push((top / way.len() as f32 + top * 0.02, way));
            }
        }
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut kept: Vec<Stream> = Vec::new();
        for (_, way) in found {
            if kept.len() < FALLS.len() && kept.iter().all(|other| (other[0] - way[0]).length() > 1500.0) {
                kept.push(way);
            }
        }
        kept
    })
}

/// Where the streams meet the sea.
pub fn stream_feet() -> impl Iterator<Item = Vec2> {
    streams().iter().map(|way| way[way.len() - 1])
}

// Drawing.

/// How far from an eye over the water the trees of the rim are drawn. They grow as one
/// comes, so none is there at once.
const TREES_SEEN: f32 = 2600.0;
const TREES_GROW: f32 = 700.0;
/// How far off a tree has its plainer twin in its place.
const TREES_PLAINER: f32 = 620.0;

/// Which part of the rim is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// What is so far that the land under it is the sky's scene's.
    Far,
    /// What stands on the land of the scene over the water.
    Near,
}

/// Draws the part of the rim's things for an eye over the water. `near` says whether
/// the land at a place is of the scene over the water.
pub fn draw_rim(d: &mut DrawList, eye: Vec3, tick: u32, part: Part, camera: &Camera3, near: &dyn Fn(Vec2) -> bool) {
    let cone = crate::water::Cone::of(camera);
    let unseen = |at: Vec3, round: f32| cone.is_some_and(|cone| cone.off(at) > round);
    if part == Part::Far {
        for (index, stood) in ranges().iter().enumerate() {
            if !unseen(stood.at, 450.0 * stood.size) {
                d.solid(stood.name, stood.at).turn(stood.turn).scale(stood.size).no_shadow().tag("range", index as u32);
            }
        }
    }
    let mut id = 0;
    for (middle, round, stood) in trees() {
        let off = (*middle - eye).ground().length();
        id += 1;
        if off > TREES_SEEN + round || unseen(*middle, *round) {
            continue;
        }
        for (n, tree) in stood.iter().enumerate() {
            let far = (tree.at - eye).ground().length();
            let grown = ((TREES_SEEN - far) / TREES_GROW).clamp(0.0, 1.0);
            let here = if near(tree.at.ground()) { Part::Near } else { Part::Far };
            if here != part || grown < 0.05 || unseen(tree.at, 80.0) {
                continue;
            }
            let name = if far > TREES_PLAINER { tree.far } else { tree.name };
            d.solid(name, tree.at).turn(tree.turn).scale(tree.size * grown).no_shadow().tag("tree", id * 256 + n as u32);
        }
    }
    for (index, way) in streams().iter().enumerate() {
        let foot = way[way.len() - 1];
        let here = if near(foot) { Part::Near } else { Part::Far };
        if here != part || unseen(foot.at_height(60.0), 420.0) {
            continue;
        }
        let picture = (tick / FALL_STEPS % 3) as usize;
        d.solid(FALLS[index][picture], foot.at_height(0.0)).no_shadow().tag("stream", index as u32);
        // Where it meets the sea: a few lumps of foam that swell in turn.
        for n in 0..5 {
            let (sin, cos) = trig::sin_cos(n as f32 * 1.9 + index as f32);
            let swells = trig::sin(((tick + n * 17) % 68) as f32 / 68.0 * TAU);
            let at = foot + vec2(cos, sin) * (4.0 + n as f32 * 2.6);
            d.solid("rim_foam", at.at_height(crate::surface::swell(at, tick)))
                .turn(n as f32)
                .scale(5.0 + n as f32 * 0.8 + swells * 1.6)
                .no_shadow()
                .tag("foam", index as u32 * 8 + n);
        }
    }
}

// The wall under the water.

/// A growth on the rim's wall under the water. It is soft and stops nobody, and no save
/// knows of it.
struct Growth {
    name: &'static str,
    at: Vec3,
    /// How it stands: out from the wall and up.
    turn: Turn3,
    size: f32,
    sways: bool,
}

/// How far apart the wall's growths are, and how far down they go.
const WALL_APART: f32 = 42.0;
const WALL_DEEP: f32 = 620.0;
/// The farthest any of one is from its foot.
const WALL_ROUND: f32 = 150.0;

/// What grows on the wall down to each depth, the lightest first: its solid, how large
/// it is at the least and at the most, and whether it sways.
type Grows = (&'static str, f32, f32, bool);
const WALL: [(f32, &[Grows]); 4] = [
    (75.0, &[
        ("coral_table", 1.5, 3.0, false),
        ("coral_table_p", 1.4, 2.8, false),
        ("coral_shelf_v", 1.4, 2.6, false),
        ("coral_fan", 1.3, 2.4, false),
        ("coral_fan_o", 1.3, 2.4, false),
        ("coral_pillar", 1.0, 1.9, false),
        ("coral_brain_g", 1.2, 2.2, false),
        ("weed_ribbon", 1.3, 2.4, true),
    ]),
    (190.0, &[
        ("gorgon", 1.0, 2.3, false),
        ("gorgon_v", 1.0, 2.3, false),
        ("coral_table", 1.8, 3.6, false),
        ("coral_fan_v", 1.6, 3.0, false),
        ("sponge_vase", 1.4, 2.4, false),
        ("sea_whip", 1.3, 2.3, true),
        ("coral_shelf", 1.6, 3.0, false),
    ]),
    (380.0, &[
        ("gorgon_v", 1.4, 2.8, false),
        ("black_coral", 1.2, 2.4, false),
        ("sea_whip", 1.6, 2.8, true),
        ("sponge_barrel", 1.4, 2.6, false),
        ("glass_sponge", 1.2, 2.2, false),
    ]),
    (WALL_DEEP, &[("black_coral", 1.4, 2.8, false), ("glass_sponge", 1.4, 3.0, false), ("gorgon_v", 1.4, 2.4, false)]),
];

/// The growths of the wall, by the square they stand in.
fn wall() -> &'static [(Vec3, f32, Vec<Growth>)] {
    static WALLS: OnceLock<Vec<(Vec3, f32, Vec<Growth>)>> = OnceLock::new();
    WALLS.get_or_init(|| {
        let (across, down) = squares_of();
        let each = (SQUARE / WALL_APART).ceil() as i32;
        let mut squares = Vec::new();
        for (sj, si) in (0..down).flat_map(|j| (0..across).map(move |i| (j, i))) {
            let grown: Vec<Growth> = (0..each)
                .flat_map(|j| (0..each).map(move |i| (sj * each + j, si * each + i)))
                .filter_map(|(j, i)| {
                    let at = vec2(i as f32 + draw(i, j, 770), j as f32 + draw(i, j, 771)) * (SQUARE / each as f32);
                    growth(at, (i, j))
                })
                .collect();
            if let Some(first) = grown.first() {
                let (low, high) = grown.iter().fold((first.at.z, first.at.z), |(low, high), one| (low.min(one.at.z), high.max(one.at.z)));
                let middle = (vec2(si as f32 + 0.5, sj as f32 + 0.5) * SQUARE).at_height((low + high) * 0.5);
                let half = SQUARE * 0.5;
                squares.push((middle, (half * half * 2.0 + (high - low) * (high - low) * 0.25).sqrt() + WALL_ROUND, grown));
            }
        }
        squares
    })
}

/// What grows at a place of the wall, if anything.
fn growth(at: Vec2, (i, j): (i32, i32)) -> Option<Growth> {
    if !inside(at, CELL as f32 * 2.0) || shore(at) < 0.0 || !(on_the_rim(at) || shore(at) < 430.0) {
        return None;
    }
    let height = |dx: f32, dy: f32| floor_height(at.x + dx, at.y + dy);
    let foot = height(0.0, 0.0);
    let out = vec2(height(-10.0, 0.0) - height(10.0, 0.0), height(0.0, -10.0) - height(0.0, 10.0)) * 0.05;
    let steep = out.length();
    // Where the ground is level the sea's own gardens grow. In a cave there is no wall.
    if !(-WALL_DEEP..-16.0).contains(&foot) || steep < 0.45 || crate::seabed::roof(at.x, at.y).is_some() {
        return None;
    }
    // In patches, thinner the deeper.
    let thick = 0.62 - foot.abs() / WALL_DEEP * 0.34 + 0.4 * soft(at, 260.0, 772);
    if draw(i, j, 773) > thick {
        return None;
    }
    let (_, grows) = WALL.iter().find(|(deep, _)| -foot < *deep)?;
    // The same few near one another, as a garden has.
    let pick = ((soft(at, 170.0, 774) * 0.5 + 0.5) * grows.len() as f32 + draw(i, j, 775) * 2.4) as usize % grows.len();
    let (name, least, most, sways) = grows[pick];
    let size = least + (most - least) * draw(i, j, 776) * draw(i, j, 777).max(0.35);
    // It leans out from the wall as far as the wall does from the level, but for a
    // third, and a fan stands across the way out.
    let heading = trig::atan2(out.y, out.x);
    let lean = trig::atan2(steep, 1.0) * 0.62;
    let lean = Turn3::about(vec3(-out.y / steep, out.x / steep, 0.0), lean);
    let about = Turn3::about_z(heading + TAU * 0.25 + (draw(i, j, 778) - 0.5) * 0.9);
    let (_, high) = crate::seabed::size_of(name);
    // None comes out of the water.
    let size = size.min((-foot - 5.0) / high.max(1.0));
    Some(Growth { name, at: at.at_height(foot - 1.0), turn: lean * about, size, sways })
}

/// Draws what grows on the rim's wall, for an eye that sees `reach`.
pub fn draw_wall(d: &mut DrawList, eye: Vec3, reach: f32, tick: u32, hidden: crate::water::Hidden) {
    let mut id = 0;
    for (middle, round, grown) in wall() {
        id += 1;
        if (*middle - eye).length() > reach + round || (hidden.unseen)(*middle, *round) {
            continue;
        }
        for (n, one) in grown.iter().enumerate() {
            let off = (one.at - eye).length();
            let (wide, high) = crate::seabed::size_of(one.name);
            let (wide, high) = (wide * one.size, high * one.size);
            let ball = wide.max(high);
            if off > reach || (hidden.stands)(one.at, ball) || hidden.bases.iter().any(|base| base.reached(one.at, wide, high)) {
                continue;
            }
            // It folds right by an eye that swims, as the sea's own does, and rises
            // little by little at the end of sight.
            let folds = if hidden.folds { ((off - ball * 0.75) / 24.0).clamp(0.0, 1.0) } else { 1.0 };
            let comes = 1.0 - 0.7 * ((off / reach - 0.85) / 0.15).clamp(0.0, 1.0);
            let growing = Growing { foot: one.at, high, wide, leans: one.sways };
            let given = if hidden.hulls.is_empty() { Given::WHOLE } else { hulls::given(&growing, hidden.hulls) };
            let size = one.size * folds * comes * given.size;
            if size < 0.04 {
                continue;
            }
            let sways = if one.sways { crate::seabed::sway(tick, n as i32, given.sway) } else { Turn3::NONE };
            d.solid(if off > 240.0 { pieces::far(one.name) } else { one.name }, one.at)
                .orient(given.turn * sways * one.turn)
                .scale(size)
                .no_shadow()
                .tag("growth", id * 256 + n as u32);
        }
    }
}

// The mesh file.

type Faces = Vec<([Corner; 3], String)>;

pub(crate) fn corner(at: Vec3) -> Corner {
    let part = |v: f32| (v * 100.0).round() as i32;
    (part(at.x), part(at.y), part(at.z))
}

/// A face, but for one so thin that its corners are one.
fn face(faces: &mut Faces, corners: [Vec3; 3], key: String) {
    let corners = corners.map(corner);
    if corners[0] != corners[1] && corners[1] != corners[2] && corners[2] != corners[0] {
        faces.push((corners, key));
    }
}

/// A round shape of rings, each a radius and a height, uneven by `rough`, about
/// `middle`: a tree's crown, a hill. `key` says a face's from its ring and its number.
fn lathe(faces: &mut Faces, middle: Vec3, points: i32, rings: &[(f32, f32)], rough: f32, salt: i32, key: &dyn Fn(usize, i32) -> String) {
    let place = |ring: usize, n: i32| {
        let n = n.rem_euclid(points);
        let (out, up) = rings[ring];
        let uneven = 1.0 + rough * (draw(n, ring as i32 * 7 + salt, 740) * 2.0 - 1.0);
        let turn = Vec2::from_angle((n as f32 + ring as f32 * 0.5) / points as f32 * TAU);
        middle + (turn * (out * uneven)).at_height(up)
    };
    for (ring, at) in rings.iter().enumerate().skip(1) {
        for n in 0..points {
            let (a, b, c, e) = (place(ring - 1, n), place(ring - 1, n + 1), place(ring, n), place(ring, n + 1));
            face(faces, [a, b, c], key(ring, n * 2));
            if at.0 > 0.0 {
                face(faces, [b, e, c], key(ring, n * 2 + 1));
            }
        }
    }
}

/// A tree of the woods: a stem and a few rounds of leaves, some 50 tall.
fn wood(index: i32) -> Faces {
    let mut faces = Vec::new();
    lathe(&mut faces, Vec3::ZERO, 4, &[(2.4, -5.0), (1.5, 15.0)], 0.1, index, &|_, _| "a nudge -6 -16".into());
    let lumps = [3, 2, 4][index as usize % 3];
    for lump in 0..lumps {
        let at = |salt: u32| draw(index, lump, salt);
        let turn = Vec2::from_angle(lump as f32 / lumps as f32 * TAU + at(741));
        let middle = (turn * (7.0 + at(742) * 4.0)).at_height(7.0 + at(743) * 12.0);
        let wide = 11.5 + at(744) * 4.5;
        let key = |ring: usize, n: i32| {
            let light = (mixed(n, lump * 9 + ring as i32, 745) % 5) as i32 * 2 - 4;
            match ring {
                1 => format!("f nudge 0 {}", light + 8),
                2 => format!("g nudge -4 {light}"),
                _ => format!("h nudge -8 {light}"),
            }
        };
        let rings = [(0.0, 0.0), (wide * 0.8, 2.0), (wide, wide * 0.5), (wide * 0.62, wide * 1.05), (0.0, wide * 1.3)];
        lathe(&mut faces, middle, 6, &rings, 0.16, index * 5 + lump, &key);
    }
    faces
}

/// The same from far off: one round of leaves.
fn wood_far() -> Faces {
    let mut faces = Vec::new();
    let key = |ring: usize, n: i32| if ring == 1 { "g nudge -4 -2".to_string() } else { format!("h nudge -8 {}", n % 3 * 2 - 6) };
    lathe(&mut faces, vec3(0.0, 0.0, 3.0), 5, &[(8.0, 0.0), (19.0, 13.0), (0.0, 33.0)], 0.16, 3, &key);
    faces
}

/// A hill or a peak behind the rim at half its size, for a corner of a file is no
/// farther than 1,024 from its middle, by its foot's reach and its height: buttresses and
/// gullies run down it, green where it lies and rock where it stands.
fn mountain(index: i32, wide: f32, high: f32, points: i32, sharp: f32) -> Faces {
    const RINGS: usize = 6;
    let place = |ring: usize, n: i32| -> Vec3 {
        let n = n.rem_euclid(points);
        let up = ring as f32 / RINGS as f32;
        // Steeper the higher, and a crest that is long one way.
        let out = (1.0 - up).max(0.0) * (1.0 - sharp * trig::sin(up * TAU * 0.5));
        let spur = if n % 2 == 0 { 1.12 } else { 0.8 };
        let spur = 1.0 + (spur - 1.0) * (1.0 - up * 0.4);
        let uneven = 1.0 + 0.24 * (draw(n, index, 750) * 2.0 - 1.0) + 0.1 * (draw(n, index * 16 + ring as i32, 751) * 2.0 - 1.0);
        let turn = Vec2::from_angle(n as f32 / points as f32 * TAU);
        let at = turn * (wide * (out * spur * uneven + 0.03));
        let up = up + if ring > 0 { 0.07 * (draw(n, index * 16 + ring as i32, 752) - 0.5) } else { 0.0 };
        vec3(at.x * 1.35 + (up * up) * wide * 0.12, at.y * 0.85, up * high)
    };
    let mut faces = Vec::new();
    for ring in 0..RINGS {
        for n in 0..points {
            let corners = [place(ring, n), place(ring, n + 1), place(ring + 1, n), place(ring + 1, n + 1)];
            let halves = if (n + ring as i32) % 2 == 0 { [[0, 1, 2], [1, 3, 2]] } else { [[0, 1, 3], [0, 3, 2]] };
            for (half, order) in halves.into_iter().enumerate() {
                let [a, b, c] = order.map(|k| corners[k]);
                let (u, v) = (b - a, c - a);
                let across = vec3(u.y * v.z - u.z * v.y, u.z * v.x - u.x * v.z, u.x * v.y - u.y * v.x);
                let level = across.z.abs() / across.length().max(0.001);
                let light = (mixed(n * 2 + half as i32, ring as i32 + index * 32, 753) % 5) as i32 * 2 - 4;
                let grows = level + 0.3 * (0.55 - ring as f32 / RINGS as f32);
                let key = match grows {
                    0.56.. => format!("h nudge -6 {light}"),
                    0.40.. => format!("g nudge -4 {}", light + 4),
                    _ if light > 0 => format!("N nudge 0 {}", light - 4),
                    _ => format!("M nudge 0 {}", light + 6),
                };
                face(&mut faces, [a, b, c], key);
            }
        }
    }
    let tip = vec3(wide * 0.12, 0.0, high * 1.02);
    for n in 0..points {
        face(&mut faces, [place(RINGS, n), place(RINGS, n + 1), tip], "N".into());
    }
    faces
}

/// One picture of a stream, about its foot: a band on the ground with lighter and
/// darker water in it that is further down in each next picture.
fn fall(way: &Stream, picture: i32) -> Faces {
    let foot = way[way.len() - 1].at_height(0.0);
    let place = |n: usize, side: f32| {
        let (from, to) = (way[n.saturating_sub(1)], way[(n + 1).min(way.len() - 1)]);
        let along = (to - from).normalized();
        let share = n as f32 / way.len() as f32;
        let wide = 2.6 + share * 4.4 + 1.2 * draw(n as i32, 0, 760);
        let at = way[n] + vec2(-along.y, along.x) * (wide * side);
        // Over the land beside it too, which is not as finely cut.
        let height = [0.0, 5.0, -5.0].map(|off| ground(at + vec2(off, off * 0.6)).z).into_iter().fold(f32::MIN, f32::max);
        at.at_height(height + 1.0) - foot
    };
    let mut faces = Vec::new();
    for n in 1..way.len() {
        for side in 0..2 {
            let (left, right) = (side as f32 - 1.0, side as f32);
            let tone = (n as i32 * 2 + side - picture * 2 + side * 3).rem_euclid(6);
            let key = ["8", "8", "7 nudge 10 4", "7 nudge 16 -6", "8", "7 nudge 10 0"][tone as usize];
            face(&mut faces, [place(n - 1, left), place(n - 1, right), place(n, left)], key.into());
            face(&mut faces, [place(n - 1, right), place(n, right), place(n, left)], key.into());
        }
    }
    faces
}

/// `rim.mesh`: the trees, the hills and the peaks, the streams and their foam.
pub fn rim_mesh() -> String {
    let mut text = String::from(
        "# The land at the edge of the map, written by\n\
         # `cargo run -q --release --example seabed` from `abyss::rim::rim_mesh`.\n\
         # A test fails when this file is not that.\n",
    );
    for (n, (name, _)) in TREES.into_iter().enumerate() {
        text.push_str(&solid_text(name, &wood(n as i32)));
    }
    text.push_str(&solid_text("rim_tree_far", &wood_far()));
    text.push_str(&solid_text("rim_hill_0", &mountain(0, 165.0, 165.0, 14, 0.12)));
    text.push_str(&solid_text("rim_hill_1", &mountain(1, 180.0, 135.0, 14, 0.05)));
    text.push_str(&solid_text("rim_peak_0", &mountain(2, 320.0, 450.0, 18, 0.34)));
    text.push_str(&solid_text("rim_peak_1", &mountain(3, 350.0, 360.0, 18, 0.26)));
    let mut foam = Vec::new();
    lathe(&mut foam, Vec3::ZERO, 6, &[(1.0, -0.2), (0.8, 0.35), (0.0, 0.6)], 0.2, 9, &|_, _| "8".into());
    text.push_str(&solid_text("rim_foam", &foam));
    for (index, way) in streams().iter().enumerate() {
        for (picture, name) in FALLS[index].into_iter().enumerate() {
            text.push_str(&solid_text(name, &fall(way, picture as i32)));
        }
    }
    text
}
