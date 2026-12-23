//! The wreck of the graveyard: a freighter that came down out of the sky,
//! slid along the floor and broke in three. A diver swims in at a break, a
//! hatch or a torn plate, and through its holds.
//!
//! A part is a hull of plates in a frame of its own: x along the ship, 0
//! amidships, y across, z up from the keel. [`Part::plate`] says of each plate
//! whether it is there, and both the mesh, `assets/ship.mesh`, and what stops
//! a ball, [`in_wreck`], are worked from it, so a hole that is seen is a hole
//! that is swum through.

use std::f32::consts::PI;
use std::fmt::Write as _;
use std::sync::OnceLock;

use engine::prelude::*;

use crate::heights::{WRECK, mixed};
use crate::seabed::floor_height;

/// The plates of a part along the ship and their length, the heights of the
/// rows of plates up its side, and the plates across its deck.
const ALONG: i32 = 10;
const PLATE: f32 = 18.0;
const LEVELS: [f32; 4] = [0.0, 16.0, 38.0, 60.0];
const ACROSS: i32 = 4;
/// Half a part's length, half its width at its widest, and its deck's height.
pub const HALF: f32 = ALONG as f32 * PLATE / 2.0;
const BEAM: f32 = 37.0;
const DECK: f32 = 60.0;

/// Half the ship's width at each of [`LEVELS`], of the widest.
const FLARE: [f32; 4] = [0.62, 0.94, 1.0, 1.0];

/// A part of the ship.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Bow,
    Middle,
    Stern,
}

/// Where a part lies.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub shape: Shape,
    /// Its place off [`WRECK`], and how far its keel is sunk in the floor.
    at: (f32, f32),
    sunk: f32,
    /// Its heading, and how far it lies over on its side and by the head.
    heading: f32,
    list: f32,
    trim: f32,
}

pub const PARTS: [Part; 3] = [
    Part {
        shape: Shape::Bow,
        at: (-128.0, 128.0),
        sunk: 9.0,
        heading: 2.42,
        list: 0.24,
        trim: 0.05,
    },
    Part {
        shape: Shape::Middle,
        at: (0.0, -22.0),
        sunk: 5.0,
        heading: 2.06,
        list: -0.10,
        trim: 0.0,
    },
    Part {
        shape: Shape::Stern,
        at: (176.0, -212.0),
        sunk: 8.0,
        heading: 2.28,
        list: 0.13,
        trim: -0.07,
    },
];

/// The frames that cross a part inside, each a wall with a door, by the plate
/// they stand at.
const WALLS: [i32; 2] = [3, 7];
const DOOR_HALF: f32 = 9.0;
const DOOR_HIGH: f32 = 30.0;

/// Which face of the hull a plate is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Face {
    /// The side at -y or at +y, by the row up it.
    Side { right: bool, row: i32 },
    /// The keel's plates and the deck's, by the place across.
    Keel { across: i32 },
    Deck { across: i32 },
}

const BOW_BLOCKS: [(Vec3, Vec3); 1] = [(vec3(-18.0, 0.0, 66.0), vec3(9.0, 12.0, 6.0))];
const MIDDLE_BLOCKS: [(Vec3, Vec3); 2] = [
    (vec3(-44.0, 0.0, 92.0), vec3(2.5, 2.5, 32.0)),
    (vec3(-44.0, 0.0, 65.0), vec3(8.0, 10.0, 5.0)),
];
const STERN_BLOCKS: [(Vec3, Vec3); 3] = [
    (vec3(-34.0, 0.0, 76.0), vec3(24.0, 26.0, 16.0)),
    (vec3(-28.0, 0.0, 100.0), vec3(13.0, 30.0, 8.0)),
    (vec3(-60.0, 0.0, 88.0), vec3(8.0, 8.0, 28.0)),
];

impl Part {
    /// Its solid.
    pub const fn name(&self) -> &'static str {
        match self.shape {
            Shape::Bow => "ship_bow",
            Shape::Middle => "ship_middle",
            Shape::Stern => "ship_stern",
        }
    }

    /// The middle of its keel.
    pub fn pos(&self) -> Vec3 {
        let at = WRECK + vec2(self.at.0, self.at.1);
        at.at_height(floor_height(at.x, at.y) - self.sunk)
    }

    pub fn turn(&self) -> Turn3 {
        Turn3::about_z(self.heading)
            * Turn3::about(vec3(0.0, 1.0, 0.0), self.trim)
            * Turn3::about(vec3(1.0, 0.0, 0.0), self.list)
    }

    /// Half the ship's width at a place along it, of the widest: the bow runs
    /// to a point.
    fn wide(&self, x: f32) -> f32 {
        let t = (x / HALF).clamp(-1.0, 1.0);
        match self.shape {
            Shape::Bow => (1.0 - ((t + 0.35) / 1.35).max(0.0).powi(2)).max(0.03).sqrt(),
            Shape::Middle => 1.0,
            Shape::Stern => 1.0 - 0.28 * ((-t - 0.1) / 0.9).max(0.0).powi(2),
        }
    }

    /// Half its width at a height of its side.
    fn wide_at(&self, x: f32, z: f32) -> f32 {
        let mut row = 0;
        while row + 2 < LEVELS.len() && z > LEVELS[row + 1] {
            row += 1;
        }
        let t = ((z - LEVELS[row]) / (LEVELS[row + 1] - LEVELS[row])).clamp(0.0, 1.0);
        BEAM * self.wide(x) * (FLARE[row] + (FLARE[row + 1] - FLARE[row]) * t)
    }

    /// Whether a plate is there, at `along` of its length: torn off near a
    /// break, cut for a hatch, or whole.
    fn plate(&self, along: i32, face: Face) -> bool {
        let salt = self.shape as u32 * 16 + 500;
        // How many plates from an end the ship broke at.
        let from_break = match self.shape {
            Shape::Bow => along,
            Shape::Middle => along.min(ALONG - 1 - along),
            Shape::Stern => ALONG - 1 - along,
        };
        let (row, number) = match face {
            Face::Side { right, row } => (row, row + if right { 10 } else { 0 }),
            Face::Keel { across } => return from_break > 0 || mixed(along, across, salt).is_multiple_of(2),
            Face::Deck { across } => {
                // Two hatches over the holds.
                let hatch = (along == 5 || (along == 1 && self.shape != Shape::Middle)) && (across == 1 || across == 2);
                return !hatch && (from_break > 1 || mixed(along, across, salt + 1).is_multiple_of(3));
            }
        };
        let torn = match from_break {
            0 => 70,
            1 => 34,
            2 => 14,
            _ => 5,
        };
        // The lowest row stays: it is what the rest stands on.
        row == 0 || mixed(along, number, salt + 2) % 100 >= torn
    }

    /// Whether a ball of `radius` at `at`, in the part's own frame, is in a
    /// plate, a wall or what stands on its deck.
    fn stops(&self, at: Vec3, radius: f32) -> bool {
        let r = radius * 0.85 + 1.0;
        if at.x.abs() > HALF + r || at.z < -r - 2.0 {
            return false;
        }
        for &(middle, half) in self.blocks() {
            let (dx, dy) = ((at.x - middle.x).abs(), (at.y - middle.y).abs());
            let dz = (at.z - middle.z).abs();
            if dx < half.x + r && dy < half.y + r && dz < half.z + r {
                return true;
            }
        }
        let most = BEAM * self.wide(at.x);
        if at.z > DECK + r || at.y.abs() > most + r || at.x.abs() > HALF {
            return false;
        }
        let along = (((at.x + HALF) / PLATE) as i32).clamp(0, ALONG - 1);
        let across = (((at.y / most.max(1.0) + 1.0) * 0.5 * ACROSS as f32) as i32).clamp(0, ACROSS - 1);
        if (at.z - DECK).abs() < r && self.plate(along, Face::Deck { across }) {
            return true;
        }
        if at.z.abs() < r && self.plate(along, Face::Keel { across }) {
            return true;
        }
        let row = if at.z < LEVELS[1] {
            0
        } else if at.z < LEVELS[2] {
            1
        } else {
            2
        };
        let side = self.wide_at(at.x, at.z.clamp(0.0, DECK));
        if at.z < DECK && (at.y.abs() - side).abs() < r && self.plate(along, Face::Side { right: at.y > 0.0, row }) {
            return true;
        }
        // The walls across it, each with a door.
        let inside = at.z > 0.0 && at.z < DECK && at.y.abs() < side;
        inside
            && WALLS.into_iter().any(|wall| {
                let x = wall as f32 * PLATE - HALF;
                let door = at.y.abs() < DOOR_HALF - r * 0.6 && at.z < DOOR_HIGH - r * 0.6;
                (at.x - x).abs() < r && !door
            })
    }

    /// The closed blocks that stand on its deck, each its middle and half its
    /// size: the bridge and the funnel aft, a winch house, the masts' feet.
    const fn blocks(&self) -> &'static [(Vec3, Vec3)] {
        match self.shape {
            Shape::Bow => &BOW_BLOCKS,
            Shape::Middle => &MIDDLE_BLOCKS,
            Shape::Stern => &STERN_BLOCKS,
        }
    }

    /// Its solid, as the mesh file has it.
    fn mesh(&self) -> String {
        let mut faces: Vec<([Vec3; 3], &'static str)> = Vec::new();
        let edge = |along: i32| along as f32 * PLATE - HALF;
        let side = |along: i32, level: usize, right: bool| {
            let (x, z) = (edge(along), LEVELS[level]);
            let y = BEAM * self.wide(x) * FLARE[level];
            vec3(x, if right { y } else { -y }, z)
        };
        let flat = |along: i32, across: i32, z: f32, flare: f32| {
            let x = edge(along);
            let y = (across as f32 / ACROSS as f32 * 2.0 - 1.0) * BEAM * self.wide(x) * flare;
            vec3(x, y, z)
        };
        let salt = self.shape as u32 * 16 + 500;
        // A plate is one tone all over. What is left of the paint, a grey blue,
        // lies in stretches of a few plates; weed grows along the foot.
        let key = |a: i32, b: i32, low: bool| {
            let painted = mixed((a + b % 3) / 3, b, salt + 5) % 5 < 2;
            match mixed(a, b, salt + 7) % 10 {
                0 | 3 | 6 if low => "g nudge 0 -4",
                _ if low => "p nudge -14 -12",
                0 | 1 => "p nudge -16 2",
                9 => "p nudge -14 -10",
                _ if painted => "M nudge 0 -6",
                _ => "p nudge -15 -4",
            }
        };
        let deck_key = |a: i32, b: i32| match mixed(a, b, salt + 6) % 9 {
            0 => "p nudge -14 -8",
            1..=3 => "N nudge -40 -10",
            _ => "N nudge -40 -7",
        };
        let mut quad = |corners: [Vec3; 4], key: &'static str| {
            let [a, b, c, d] = corners;
            faces.push(([a, b, d], key));
            faces.push(([a, d, c], key));
        };
        for along in 0..ALONG {
            for right in [false, true] {
                for row in 0..3 {
                    if self.plate(along, Face::Side { right, row }) {
                        let level = row as usize;
                        let number = row + if right { 10 } else { 0 };
                        quad(
                            [
                                side(along, level, right),
                                side(along + 1, level, right),
                                side(along, level + 1, right),
                                side(along + 1, level + 1, right),
                            ],
                            key(along, number, row == 0),
                        );
                    }
                }
            }
            for across in 0..ACROSS {
                for (z, flare, face) in [
                    (0.0, FLARE[0], Face::Keel { across }),
                    (DECK, 1.0, Face::Deck { across }),
                ] {
                    if self.plate(along, face) {
                        let corners = [
                            flat(along, across, z, flare),
                            flat(along + 1, across, z, flare),
                            flat(along, across + 1, z, flare),
                            flat(along + 1, across + 1, z, flare),
                        ];
                        let deck = z > 0.0;
                        quad(corners, if deck { deck_key(along, across) } else { key(along, 20 + across, true) });
                    }
                }
            }
        }
        // The walls: a piece each side of the door and one over it.
        for wall in WALLS {
            let x = edge(wall);
            let wide = BEAM * self.wide(x);
            let door = DOOR_HALF.min(wide * 0.6);
            for (left, right, low, high) in [
                (-wide, -door, 0.0, DECK),
                (door, wide, 0.0, DECK),
                (-door, door, DOOR_HIGH, DECK),
            ] {
                let foot = |y: f32| if low < 1.0 { y * if y.abs() > door + 0.1 { FLARE[0] } else { 1.0 } } else { y };
                quad(
                    [
                        vec3(x, foot(left), low),
                        vec3(x, foot(right), low),
                        vec3(x, left, high),
                        vec3(x, right, high),
                    ],
                    "p nudge -14 -14",
                );
            }
        }
        for &(middle, half) in self.blocks() {
            let at = |sx: f32, sy: f32, sz: f32| middle + vec3(half.x * sx, half.y * sy, half.z * sz);
            // The bridge in what is left of its cream paint, the rest in rust.
            let house = half.y > 20.0;
            let key = if house { "8 nudge 0 -16" } else { "p nudge -15 -4" };
            if house {
                // A band of dark windows, just proud of each side.
                for side in [-1.0, 1.0] {
                    let x = middle.x + side * (half.x + 0.3);
                    let glass = |y: f32, z: f32| vec3(x, middle.y + y * half.y * 0.86, middle.z + z);
                    quad([glass(-1.0, 0.0), glass(1.0, 0.0), glass(-1.0, 5.0), glass(1.0, 5.0)], "K");
                }
            }
            for [a, b, c, d] in [
                [(-1.0, -1.0, 1.0), (1.0, -1.0, 1.0), (-1.0, 1.0, 1.0), (1.0, 1.0, 1.0)],
                [(-1.0, -1.0, -1.0), (1.0, -1.0, -1.0), (-1.0, -1.0, 1.0), (1.0, -1.0, 1.0)],
                [(-1.0, 1.0, -1.0), (1.0, 1.0, -1.0), (-1.0, 1.0, 1.0), (1.0, 1.0, 1.0)],
                [(-1.0, -1.0, -1.0), (-1.0, 1.0, -1.0), (-1.0, -1.0, 1.0), (-1.0, 1.0, 1.0)],
                [(1.0, -1.0, -1.0), (1.0, 1.0, -1.0), (1.0, -1.0, 1.0), (1.0, 1.0, 1.0)],
            ] {
                quad([a, b, c, d].map(|(x, y, z)| at(x, y, z)), key);
            }
        }
        let mut text = format!("\nsolid {}\n", self.name());
        let mut named: Vec<(i32, i32, i32)> = Vec::new();
        let mut rows = String::new();
        for (corners, key) in faces {
            let cells = corners.map(|v| {
                let part = |v: f32| (v * 100.0).round() as i32;
                (part(v.x), part(v.y), part(v.z))
            });
            if cells[0] == cells[1] || cells[1] == cells[2] || cells[0] == cells[2] {
                continue;
            }
            rows.push_str("triangle");
            for cell in cells {
                let index = named.iter().position(|known| *known == cell).unwrap_or_else(|| {
                    named.push(cell);
                    let part = |v: i32| f64::from(v) / 100.0;
                    let _ = writeln!(text, "corner c{} {} {} {}", named.len() - 1, part(cell.0), part(cell.1), part(cell.2));
                    named.len() - 1
                });
                let _ = write!(rows, " c{index}");
            }
            let _ = writeln!(rows, " {key}");
        }
        text + &rows
    }
}

/// `ship.mesh`: the three parts of the ship.
pub fn wreck_mesh() -> String {
    PARTS.iter().fold(
        String::from(
            "# The wreck, written by `cargo run -q --release --example seabed` from\n\
             # `abyss::wreck::wreck_mesh`. A test fails when this file is not that.\n",
        ),
        |text, part| text + &part.mesh(),
    )
}

/// How far from [`WRECK`] any of the ship reaches, along the ground.
const REACH: f32 = 420.0;

/// Each part with its place and its turn, worked once.
fn lying() -> &'static [(Part, Vec3, Turn3)] {
    static LYING: OnceLock<Vec<(Part, Vec3, Turn3)>> = OnceLock::new();
    LYING.get_or_init(|| PARTS.map(|part| (part, part.pos(), part.turn())).to_vec())
}

/// Whether a ball of `radius` at `at` is in the wreck's plates.
pub fn in_wreck(at: Vec3, radius: f32) -> bool {
    (at.ground() - WRECK).length() < REACH
        && (lying().iter()).any(|(part, pos, turn)| part.stops(turn.inverse().apply(at - *pos), radius))
}

/// How far a place on the floor is from the hull along the ground, 0 under it:
/// from its outline, whichever of its plates are gone.
pub fn from_hull(at: Vec3) -> f32 {
    (lying().iter())
        .map(|(part, pos, turn)| {
            let at = turn.inverse().apply(at - *pos);
            let long = (at.x.abs() - HALF).max(0.0);
            let across = (at.y.abs() - part.wide_at(at.x, at.z.clamp(0.0, DECK))).max(0.0);
            vec2(long, across).length()
        })
        .fold(f32::MAX, f32::min)
}

/// Whether a place is inside one of the ship's holds.
pub fn in_hold(at: Vec3) -> bool {
    (at.ground() - WRECK).length() < REACH
        && (lying().iter()).any(|(part, pos, turn)| {
            let at = turn.inverse().apply(at - *pos);
            at.x.abs() < HALF && at.z > 0.0 && at.z < DECK && at.y.abs() < part.wide_at(at.x, at.z)
        })
}

/// Places on the floors of the holds where salvage lies: each part's, along
/// its middle and to its sides, with the way it lies.
pub fn salvage() -> Vec<Vec3> {
    let mut places = Vec::new();
    for (index, (part, pos, turn)) in lying().iter().enumerate() {
        for n in 0..9 {
            let draw = |salt: u32| (mixed(index as i32, n, 520 + salt) % 100) as f32 / 100.0;
            let x = (n as f32 + 0.2 + draw(0) * 0.6) / 9.0 * 2.0 * HALF - HALF;
            let wide = part.wide_at(x, 2.0) - 7.0;
            if wide < 4.0 {
                continue;
            }
            let at = vec3(x, (draw(1) * 2.0 - 1.0) * wide, 1.0);
            let at = *pos + turn.apply(at);
            places.push(at.ground().at_height(at.z.max(floor_height(at.x, at.y))));
        }
    }
    places
}

/// The wreck's part of the scene.
pub fn draw(d: &mut DrawList, eye: Vec3, reach: f32) {
    for (index, (part, pos, turn)) in lying().iter().enumerate() {
        if (pos.ground() - eye.ground()).length() < reach + HALF {
            d.solid(part.name(), *pos)
                .orient(*turn)
                .no_shadow()
                .tag("wreck", index as u32);
        }
    }
}

/// The heading of a part's bow end, for a test to swim in by.
pub fn along(part: &Part) -> Vec2 {
    Vec2::from_angle(part.heading.clamp(-PI, PI))
}
