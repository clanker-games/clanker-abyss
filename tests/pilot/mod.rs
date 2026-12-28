//! How hands made of code take the boat somewhere: by the water she has room
//! in, round the cay and the corals, as a helmsman sees it from the wheel. And how they
//! find their way on foot over the rig's decks.

#![allow(dead_code, reason = "each test uses a part of it")]

use std::collections::VecDeque;
use std::f32::consts::FRAC_PI_8;
use std::sync::OnceLock;

use abyss::rig;
use abyss::World;
use abyss::seabed::{EAST, SOUTH, floor_height, solid};
use abyss::ways::wrapped;
use engine::prelude::*;

/// The sea as the boat may lie in it: cells of [`CELL`], open where its hull
/// has water all round it.
const CELL: f32 = 48.0;
/// The cells from west to east, and all of them.
pub const SIDE: usize = (EAST / CELL) as usize;
const DOWN: usize = (SOUTH / CELL) as usize;
pub const ALL: usize = SIDE * DOWN;

pub fn boat_sea() -> &'static Vec<bool> {
    static SEA: OnceLock<Vec<bool>> = OnceLock::new();
    SEA.get_or_init(|| {
        let mut open = vec![false; ALL];
        for (place, open) in open.iter_mut().enumerate() {
            let at = middle(place);
            *open = (0..16).all(|way| {
                let out = at + Vec2::from_angle(way as f32 * FRAC_PI_8) * if way % 2 == 0 { 110.0 } else { 58.0 };
                let inside = out.x > 100.0 && out.y > 100.0 && out.x < EAST - 100.0 && out.y < SOUTH - 100.0;
                inside && floor_height(out.x, out.y) < -26.0 && !solid(out.at_height(-12.0), 8.0)
            });
        }
        open
    })
}

pub fn middle(place: usize) -> Vec2 {
    vec2((place % SIDE) as f32 + 0.5, (place / SIDE) as f32 + 0.5) * CELL
}

fn cell_of(at: Vec2) -> usize {
    let along = |v: f32, cells: usize| ((v / CELL) as usize).min(cells - 1);
    along(at.y, DOWN) * SIDE + along(at.x, SIDE)
}

/// The boat's way to a place, cell by cell, to the open cell nearest to it.
pub fn course(from: Vec2, to: Vec2) -> Vec<Vec2> {
    let open = boat_sea();
    let mut came: Vec<Option<usize>> = vec![None; ALL];
    let start = cell_of(from);
    came[start] = Some(start);
    let mut queue = VecDeque::from([start]);
    let mut best = (f32::MAX, start);
    while let Some(place) = queue.pop_front() {
        let off = (middle(place) - to).length();
        if off < best.0 && open[place] {
            best = (off, place);
        }
        let (x, y) = ((place % SIDE) as i32, (place / SIDE) as i32);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let (x, y) = (x + dx, y + dy);
            if x < 0 || y < 0 || x >= SIDE as i32 || y >= DOWN as i32 {
                continue;
            }
            let next = y as usize * SIDE + x as usize;
            // Out of a berth among the corals, by any way at all.
            let close = (middle(next) - from).length() < 150.0;
            if came[next].is_none() && (open[next] || close) {
                came[next] = Some(place);
                queue.push_back(next);
            }
        }
    }
    let mut way = vec![middle(best.1)];
    let mut place = best.1;
    while let Some(back) = came[place].filter(|back| *back != place) {
        place = back;
        way.push(middle(place));
    }
    way.reverse();
    way
}

/// The boat's way to a place, and out of the rig's drydock first by its mouth, in the
/// north, if that is where she lies.
pub fn course_out(from: Vec2, to: Vec2) -> Vec<Vec2> {
    let off = from - (rig::AT + rig::DOCK).ground();
    if off.x.abs() > 60.0 || off.y.abs() > 280.0 {
        return course(from, to);
    }
    let mouth = (rig::AT + rig::DOCK).ground() - vec2(0.0, 420.0);
    let mut way = vec![mouth];
    way.extend(course(mouth, to));
    way
}

/// The nearest open water to a place that she can come to from there.
pub fn open_near(from: Vec2) -> Option<Vec2> {
    let near = (0..ALL).filter(|place| boat_sea()[*place]).map(middle);
    let near = near.filter(|at| (*at - from).length() < 500.0).filter(|at| course(from, *at).last() == Some(at));
    near.min_by(|a, b| (*a - from).length().total_cmp(&(*b - from).length()))
}

/// The wheel and the throttle for a step on the way to a place: round first,
/// then ahead, and astern for a while when she is held.
pub fn steer(world: &World, to: Vec2) -> Input {
    let boat = world.crafts.home();
    let at = boat.pos.ground();
    let way = course_out(at, to);
    let next = way.iter().find(|next| (**next - at).length() > 130.0).or(way.last()).copied().unwrap_or(to);
    let go = next - at;
    let turn = wrapped(trig::atan2(go.y, go.x) - boat.heading);
    let speed = boat.vel.length();
    if speed < 40.0 && (world.tick / 300) % 4 == 3 {
        return Input { down: true, right: turn < 0.0, left: turn > 0.0, ..Input::NONE };
    }
    Input { up: turn.abs() < 0.5, down: turn.abs() > 0.9 && speed > 20.0, left: turn < -0.06, right: turn > 0.06, ..Input::NONE }
}

/// The rig's work deck as cells to walk over, [`TILE`] a side.
const TILE: f32 = 4.0;
const TILES: (usize, usize) = (68, 76);

fn tile(place: usize) -> Vec2 {
    vec2((place % TILES.0) as f32 + 0.5, (place / TILES.0) as f32 + 0.5) * TILE + vec2(-134.0, -152.0)
}

fn tile_of(at: Vec2) -> usize {
    let at = (at + vec2(134.0, 152.0)) * (1.0 / TILE);
    (at.y as usize).min(TILES.1 - 1) * TILES.0 + (at.x as usize).min(TILES.0 - 1)
}

/// Whether one may stand on the rig's work deck at a place in its frame, or step off it.
fn may_walk(at: Vec2) -> bool {
    let wide = 3.6;
    !rig::BLOCKS.iter().any(|block| {
        block.min.z < rig::DECK + 14.0
            && block.max.z > rig::DECK + 1.0
            && at.x > block.min.x - wide
            && at.x < block.max.x + wide
            && at.y > block.min.y - wide
            && at.y < block.max.y + wide
    })
}

/// Where one on the rig's work deck goes next who wants to come to `to`, both in its
/// frame: straight there, or to the last place of the way that they can go straight to.
pub fn on_foot(from: Vec2, to: Vec2) -> Vec2 {
    static OPEN: OnceLock<Vec<bool>> = OnceLock::new();
    let open = OPEN.get_or_init(|| (0..TILES.0 * TILES.1).map(|place| may_walk(tile(place))).collect());
    let clear = |a: Vec2, b: Vec2| {
        let parts = ((b - a).length() / 2.0).ceil().max(1.0) as u32;
        (1..=parts).all(|n| may_walk(a + (b - a) * (n as f32 / parts as f32)))
    };
    if clear(from, to) {
        return to;
    }
    let (start, end) = (tile_of(from), tile_of(to));
    let mut next: Vec<Option<usize>> = vec![None; TILES.0 * TILES.1];
    next[end] = Some(end);
    let mut queue = VecDeque::from([end]);
    while let Some(place) = queue.pop_front() {
        let (x, y) = ((place % TILES.0) as i32, (place / TILES.0) as i32);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (x, y) = (x + dx, y + dy);
            if x < 0 || y < 0 || x >= TILES.0 as i32 || y >= TILES.1 as i32 {
                continue;
            }
            let at = y as usize * TILES.0 + x as usize;
            if next[at].is_none() && (open[at] || at == start) {
                next[at] = Some(place);
                queue.push_back(at);
            }
        }
    }
    let mut place = start;
    let mut best = to;
    for step in 0..200 {
        let Some(on) = next[place].filter(|on| *on != place) else { break };
        if step > 0 && !clear(from, tile(on)) {
            break;
        }
        (place, best) = (on, tile(on));
    }
    best
}
