//! The small crabs of the shallows' sand and of the cay: in no state, as the fish
//! are not (`shoals.rs`), and worked from the step and from where the crew is.
//!
//! Each has a place and a line it keeps to, and faces across it, as a crab goes
//! sideways. Now and then it scuttles a little way along it. Who comes near it has
//! it run along its line away from them, the farther the nearer they come; and one
//! whom that does not take out of the way digs itself in until they have gone. So
//! where a crab is follows smoothly from where the crew is, and its legs go by the
//! way it has gone.

use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::OnceLock;

use engine::prelude::*;

use crate::ground;
use crate::surface::ISLES;
use crate::seabed::{CELL, EAST, SOUTH, Zone, floor_height, ground_key, in_rock, mixed, roof};
use crate::shore::in_thing;
use crate::water::Hides;
use crate::ways::smooth;

/// The squares of the sea that hold a crab or none, and how deep they live.
const SQUARE: i32 = 60;
const SQUARES: (i32, i32) = (EAST as i32 / SQUARE, SOUTH as i32 / SQUARE);
const DEEPEST: f32 = -104.0;
/// How many places of the cay are tried, and how far from its middle.
const ON_CAY: u32 = 90;
const CAY_WIDE: f32 = 74.0;
/// How near one comes before a crab runs, how far it runs at the most, and how
/// near they are where it has dug itself in.
const SHY: f32 = 40.0;
const RUNS: f32 = 24.0;
const RUNS_ASHORE: f32 = 13.0;
const DIGS: (f32, f32) = (20.0, 11.0);
/// How far off they are seen: over the last of the way they grow from nothing.
const SEEN: (f32, f32) = (270.0, 200.0);

struct Crab {
    home: Vec2,
    /// The line it keeps to.
    line: Vec2,
    /// How far along it, each way, it runs at the most.
    runs: f32,
    size: f32,
    salt: u32,
    shore: bool,
}

/// Whether a crab may live at a place: sand, near enough level, with nothing on it.
fn sandy(at: Vec2) -> bool {
    let corner = |x: f32, y: f32| floor_height((x / CELL as f32).floor() * CELL as f32, (y / CELL as f32).floor() * CELL as f32) as i32;
    let side = CELL as f32;
    let all = [corner(at.x, at.y), corner(at.x + side, at.y), corner(at.x, at.y + side), corner(at.x + side, at.y + side)];
    let (low, high) = (all.into_iter().min().unwrap_or(0), all.into_iter().max().unwrap_or(0));
    let key = ground_key(at.x, at.y, low, high, false);
    high - low < 8 && ground::kind(key) == ground::Kind::Sand
}

fn crabs() -> &'static [Vec<Crab>] {
    static CRABS: OnceLock<Vec<Vec<Crab>>> = OnceLock::new();
    CRABS.get_or_init(|| {
        let (squares, rows) = SQUARES;
        let mut all: Vec<Vec<Crab>> = (0..squares * rows).map(|_| Vec::new()).collect();
        let mut put = |at: Vec2, salt: u32, shore: bool| {
            let line = Vec2::from_angle((salt % 628) as f32 / 100.0 - TAU / 2.0);
            let runs = if shore { RUNS_ASHORE } else { RUNS };
            // Its whole line is free, and all of it wet or all of it dry.
            let free = (-4..=4).map(|n| at + line * (n as f32 * runs / 4.0)).all(|at| {
                let ground = at.at_height(floor_height(at.x, at.y));
                let shore = if shore { ground.z > 1.0 } else { ground.z < -8.0 };
                shore && !in_rock(ground, 3.5) && !in_thing(ground + vec3(0.0, 0.0, 1.0), 3.0)
            });
            if roof(at.x, at.y).is_some() || !free || !sandy(at) {
                return;
            }
            let square = (at.y as i32 / SQUARE).min(squares - 1) * squares + (at.x as i32 / SQUARE).min(squares - 1);
            let square = &mut all[square as usize];
            if square.iter().any(|other| (other.home - at).length() < if shore { 20.0 } else { 15.0 }) {
                return;
            }
            square.push(Crab {
                home: at,
                line,
                runs,
                size: 0.6 + (salt / 1000 % 100) as f32 * 0.003,
                salt,
                shore,
            });
        };
        for j in 0..squares {
            for i in 0..squares {
                let draw = |n: u32| mixed(i, j, 760 + n);
                let part = |n: u32| (draw(n) % 1000) as f32 / 1000.0;
                let at = vec2(i as f32 + part(0), j as f32 + part(1)) * SQUARE as f32;
                let kept = match Zone::at(at) {
                    Zone::Reef | Zone::Lantern => 80,
                    Zone::Flats => 45,
                    _ => 0,
                };
                let floor = floor_height(at.x, at.y);
                if (DEEPEST..-14.0).contains(&floor) && draw(2) % 100 < kept {
                    put(at, draw(3), false);
                }
            }
        }
        for (isle, n) in ISLES.into_iter().flat_map(|isle| (0..ON_CAY).map(move |n| (isle, n))) {
            let draw = |salt: u32| mixed(n as i32, 5, 770 + salt);
            let way = Vec2::from_angle((draw(0) % 628) as f32 / 100.0 - TAU / 2.0);
            let at = isle + way * (CAY_WIDE * (0.25 + (draw(1) % 750) as f32 / 1000.0));
            let floor = floor_height(at.x, at.y);
            // Dry sand, over the reach of the waves.
            if (3.0..12.0).contains(&floor) {
                put(at, draw(2), true);
            }
        }
        all
    })
}

/// How far along its line a crab has gone of itself by a step.
fn wanders(crab: &Crab, tick: u32) -> f32 {
    let long = 360 + crab.salt % 420;
    let tick = tick.wrapping_add(crab.salt % 9000);
    let (turn, at) = (tick / long, tick % long);
    let place = |turn: u32| ((mixed(crab.salt as i32, turn as i32, 780) % 200) as f32 / 100.0 - 1.0) * crab.runs * 0.42;
    let (from, to) = (place(turn.wrapping_sub(1)), place(turn));
    from + (to - from) * smooth(at as f32 / (14.0 + (to - from).abs() * 4.0))
}

/// Where a crab is along its line with the crew at `who`, and how far it has dug
/// itself in, from 0 to 1.
fn flees(crab: &Crab, along: f32, floor: f32, who: &[Vec3]) -> (f32, f32) {
    let at = crab.home + crab.line * along;
    let mut runs = 0.0;
    for one in who {
        let off = at - one.ground();
        // One who swims high over it does not matter.
        let near = SHY - off.length() - ((one.z - floor).abs() - 24.0).max(0.0);
        if near > 0.0 {
            // To the side of its line that leads away from them, and hardly from
            // one who comes across it: then it digs in where it is.
            let side = off.dot(crab.line) / off.length().max(1.0);
            runs += side * near * 0.8;
        }
    }
    // It comes to its other side only while it is dug in, so the sand hides it by how
    // near they are to where it was.
    let least = (who.iter())
        .map(|one| (at - one.ground()).length() + ((one.z - floor).abs() - 24.0).max(0.0))
        .fold(f32::MAX, f32::min);
    ((along + runs).clamp(-crab.runs, crab.runs), smooth((DIGS.0 - least) / (DIGS.0 - DIGS.1)))
}

/// Which crabs of a scene are drawn: all, or those on one side of the water.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    All,
    Wet,
    Dry,
}

/// The crabs within sight, `who` the crew's middles.
pub fn draw(d: &mut DrawList, eye: Vec3, tick: u32, who: &[Vec3], which: Which, hides: Hides) {
    let (squares, rows) = SQUARES;
    let square = |v: f32, most: i32| ((v / SQUARE as f32).floor() as i32).clamp(0, most - 1);
    for j in square(eye.y - SEEN.0, rows)..=square(eye.y + SEEN.0, rows) {
        for i in square(eye.x - SEEN.0, squares)..=square(eye.x + SEEN.0, squares) {
            for crab in &crabs()[(j * squares + i) as usize] {
                let floor = floor_height(crab.home.x, crab.home.y);
                let far = (crab.home.at_height(floor) - eye).length();
                let dry = floor > 0.0;
                if far > SEEN.0 || which == Which::Wet && dry || which == Which::Dry && !dry {
                    continue;
                }
                let (along, dug) = flees(crab, wanders(crab, tick), floor, who);
                let ground = crab.home + crab.line * along;
                let at = ground.at_height(floor_height(ground.x, ground.y) - dug * 3.4);
                if dug >= 1.0 || hides(at, 6.0) {
                    continue;
                }
                let size = crab.size * smooth((SEEN.0 - far) / (SEEN.0 - SEEN.1));
                // It lies as the sand does, and faces across its line.
                let rise = |way: Vec2| (floor_height(ground.x + way.x * 3.0, ground.y + way.y * 3.0) - floor_height(ground.x - way.x * 3.0, ground.y - way.y * 3.0)) / 6.0;
                let heading = trig::atan2(crab.line.y, crab.line.x) - FRAC_PI_2;
                let ahead = Vec2::from_angle(heading);
                let lies = Turn3::about_z(heading)
                    * Turn3::about(vec3(0.0, 1.0, 0.0), -trig::atan2(rise(ahead), 1.0))
                    * Turn3::about(vec3(1.0, 0.0, 0.0), trig::atan2(rise(crab.line), 1.0));
                // Three legs are down while the three others go.
                let (swing, lifts) = trig::sin_cos((along * 1.5 / crab.size).rem_euclid(TAU));
                let names = if crab.shore { ["crab_shore", "crab_shore_legs", "crab_shore_legs_l"] } else { ["crab", "crab_legs", "crab_legs_l"] };
                for (n, name) in names.into_iter().enumerate() {
                    let step = [0.0, swing, -swing][n];
                    let up = [0.0, lifts.max(0.0), (-lifts).max(0.0)][n];
                    let off = vec3(0.0, step * 0.55, up * 0.35 + 0.05 * swing.abs());
                    let solid = d.solid(name, at + lies.apply(off * size)).orient(lies).scale(size);
                    let solid = if far > 110.0 || n > 0 { solid.no_shadow() } else { solid };
                    solid.tag("crab", crab.salt);
                }
            }
        }
    }
}

/// Where each of them lives, on the ground: what a test asks.
pub fn homes() -> impl Iterator<Item = Vec3> {
    crabs().iter().flatten().map(|crab| crab.home.at_height(floor_height(crab.home.x, crab.home.y)))
}
