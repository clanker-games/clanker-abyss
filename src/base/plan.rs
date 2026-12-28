//! The inside of a base, worked from its pieces: the rooms, the doors where
//! two pieces join, the ladders, what stands in the corners, the windows and
//! the stations. It is never in the state: the pieces are.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use engine::prelude::*;

use super::parts::{Goes, Part};
use super::{Base, CELL, LEVEL, Piece, cell_at};
use crate::craft::deck::{Deck, Door, Ladder, Room, Stand, Through};
use crate::craft::dress::{self, NOOK};
use crate::craft::interior::{Side, What, Window};
use crate::craft::station::{Post, Station};

/// Half the inside of a room, of a tube's middle and of a pool room, and how
/// high they are.
pub const ROOM_HALF: f32 = 22.0;
pub const TUBE_HALF: f32 = 8.0;
pub const POOL_HALF: f32 = 46.0;
pub const HIGH: f32 = 22.0;

/// The pool in a pool room's floor, half its length and breadth, where a sub
/// hangs in it, and where one is let go below.
pub const POOL: (f32, f32) = (24.0, 15.0);
pub const HANG: f32 = -2.0;
pub const DROP: f32 = -32.0;

/// The four sides of a cell in the order a piece's `side` counts them, and
/// the way to the cell beside.
pub const SIDES: [(Side, [i8; 2]); 4] = [
    (Side::Fore, [1, 0]),
    (Side::Right, [0, 1]),
    (Side::Aft, [-1, 0]),
    (Side::Left, [0, -1]),
];

/// The inside of a base, all of it owned: [`Inside::deck`] borrows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Inside {
    /// One a piece with air in it, in the order of [`Base::airy`].
    pub rooms: Vec<Room>,
    pub doors: Vec<Door>,
    pub ladders: Vec<Ladder>,
    pub stands: Vec<Stand>,
    pub whats: Vec<What>,
    pub windows: Vec<Window>,
    pub stations: Vec<Station>,
}

impl Inside {
    pub fn deck(&self) -> Deck<'_> {
        Deck {
            rooms: &self.rooms,
            doors: &self.doors,
            ladders: &self.ladders,
            stands: &self.stands,
        }
    }
}

/// How far from the middle of a suit bay, along x and along y, one stands who
/// is fitted by its rig, and how far the rig's post in the corner is.
pub const RIG_FEET: f32 = 12.0;
const RIG_POST: f32 = 18.0;

/// Half the inside of a part that fills a cell.
pub const fn half(part: Part) -> f32 {
    match part {
        Part::Tube | Part::Shaft => TUBE_HALF,
        Part::DockPool => POOL_HALF,
        _ => ROOM_HALF,
    }
}

/// The middle of a piece's floor in the base's own frame.
pub fn middle(part: Part, cell: [i8; 3]) -> Vec3 {
    let off = f32::from(part.across() - 1) * CELL / 2.0;
    cell_at(cell) + vec3(off, off, 0.0)
}

/// The middle of the floor of a corner of a room, by its number from 0 to 3.
pub fn corner(room: Vec3, spot: u8) -> Vec3 {
    let (x, y) = match spot % 4 {
        0 => (1.0, 1.0),
        1 => (-1.0, 1.0),
        2 => (-1.0, -1.0),
        _ => (1.0, -1.0),
    };
    room + vec3(x * 15.5, y * 15.5, 0.0)
}

/// Work the inside of a base out.
pub fn inside(base: &Base) -> Inside {
    let mut out = Inside::default();
    let airy: Vec<&Piece> = base.airy().collect();
    for piece in &airy {
        let (at, half) = (middle(piece.part, piece.cell), half(piece.part));
        out.rooms.push(Room {
            title: piece.part.title(),
            x: (at.x - half, at.x + half),
            y: (at.y - half, at.y + half),
            floor: at.z,
            ceiling: at.z + HIGH,
        });
    }
    joins(&airy, &mut out);
    for (index, piece) in airy.iter().enumerate() {
        fit_out(base, index, piece, &mut out);
    }
    out
}

/// The doors and ladders between the pieces that join.
fn joins(airy: &[&Piece], out: &mut Inside) {
    let holder = |cell: [i8; 3]| airy.iter().position(|piece| piece.fills(cell));
    for (a, piece) in airy.iter().enumerate() {
        for cell in piece.cells() {
            // Each join once: from the cell on its lesser side.
            for way in [[1, 0], [0, 1]] {
                let beside = [cell[0] + way[0], cell[1] + way[1], cell[2]];
                let Some(b) = holder(beside).filter(|b| *b != a) else {
                    continue;
                };
                let (one, other) = (&out.rooms[a], &out.rooms[b]);
                let middle = cell_at(cell);
                let (through, from, to, aside) = if way[0] == 1 {
                    (Through::X, one.x.1, other.x.0, middle.y)
                } else {
                    (Through::Y, one.y.1, other.y.0, middle.x)
                };
                let along = (from + to) / 2.0;
                out.doors.push(Door {
                    at: if way[0] == 1 { vec2(along, aside) } else { vec2(aside, along) },
                    through,
                    thick: (to - from) / 2.0,
                    rooms: (a, b),
                });
            }
        }
        // What stands on another has a ladder between the two, one at the most: up
        // the middle of the first cell they share, which nothing ever stands in.
        let mut joined: Vec<usize> = Vec::new();
        for cell in piece.cells() {
            let over = [cell[0], cell[1], cell[2] + 1];
            if let Some(b) = holder(over).filter(|b| !joined.contains(b)) {
                joined.push(b);
                out.ladders.push(Ladder { at: cell_at(cell).ground(), rooms: (a, b) });
            }
        }
    }
}

/// What a room holds: its corners' things, its walls' windows and hatches,
/// and a pool room's pool.
fn fit_out(base: &Base, index: usize, piece: &Piece, out: &mut Inside) {
    let at = middle(piece.part, piece.cell);
    let walls = |side: usize| base.joined(piece, side);
    let half = half(piece.part);
    let glass = |out: &mut Inside, side: usize, wide: f32, z: (f32, f32)| {
        let along = if side.is_multiple_of(2) { at.y } else { at.x };
        out.windows.push(Window {
            room: index,
            side: SIDES[side].0,
            along: (along - wide, along + wide),
            z: (at.z + z.0, at.z + z.1),
            hatch: false,
        });
    };
    if piece.part == Part::Dome {
        for side in 0..4 {
            if !walls(side) {
                glass(out, side, half - 2.0, (3.0, 20.0));
            }
        }
    }
    if piece.part == Part::SuitBay {
        // The rig in one corner, whose post alone stands in the way, and the
        // suits by the next: the middle of the floor is free.
        out.stands.push(Stand {
            room: index,
            x: (at.x + RIG_POST, at.x + half),
            y: (at.y + RIG_POST, at.y + half),
        });
        out.whats.push(What::Rig);
        out.stations.push(Station {
            post: Post::Rig,
            feet: at + vec3(RIG_FEET, RIG_FEET, 0.0),
            facing: FRAC_PI_4,
        });
        out.stands.push(Stand {
            room: index,
            x: (at.x - 20.5, at.x - 8.5),
            y: (at.y + half - 6.0, at.y + half),
        });
        out.whats.push(What::Suits);
        out.stations.push(Station {
            post: Post::Suits,
            feet: at + vec3(-14.5, half - 10.0, 0.0),
            facing: FRAC_PI_2,
        });
    }
    if piece.part == Part::DockPool {
        out.stands.push(Stand {
            room: index,
            x: (at.x - POOL.0, at.x + POOL.0),
            y: (at.y - POOL.1, at.y + POOL.1),
        });
        out.whats.push(What::Pool);
        for (x, what, post) in [(-34.0, What::Console, Post::Refit), (34.0, What::Suits, Post::Suits)] {
            out.stands.push(Stand {
                room: index,
                x: (at.x + x - 7.0, at.x + x + 7.0),
                y: (at.y - half, at.y - half + 6.0),
            });
            out.whats.push(what);
            out.stations.push(Station {
                post,
                feet: at + vec3(x, -half + 10.0, 0.0),
                facing: -FRAC_PI_2,
            });
        }
        out.stations.push(Station {
            post: Post::Bay,
            feet: at + vec3(0.0, -POOL.1 - 5.0, 0.0),
            facing: FRAC_PI_2,
        });
    }
    for held in base.pieces.iter().filter(|held| held.cell == piece.cell) {
        match held.part.goes() {
            Goes::Wall => {
                let side = held.side as usize % 4;
                let (_, way) = SIDES[side];
                let out_way = vec3(f32::from(way[0]), f32::from(way[1]), 0.0);
                match held.part {
                    Part::Window => glass(out, side, 14.0, (6.0, 18.0)),
                    Part::Hatch => {
                        out.stations.push(Station {
                            post: Post::Hatch,
                            feet: at + out_way * (half - 5.0),
                            facing: side as f32 * FRAC_PI_2 - if side == 3 { 2.0 * PI } else { 0.0 },
                        });
                        glass(out, side, 3.0, (9.0, 14.0));
                        if let Some(pane) = out.windows.last_mut() {
                            pane.hatch = true;
                        }
                    }
                    _ => {}
                }
            }
            Goes::Corner => {
                let place = corner(at, held.side);
                // Against the wall to its left or right, facing the middle.
                let to_wall = if place.y > at.y { 1.0 } else { -1.0 };
                let deep = if held.part == Part::Bunk { 8.0 } else { 6.0 };
                let wall = at.y + to_wall * half;
                let (y0, y1) = (wall, wall - to_wall * deep);
                out.stands.push(Stand {
                    room: index,
                    x: (place.x - 6.5, place.x + 6.5),
                    y: (y0.min(y1), y0.max(y1)),
                });
                let (what, post) = match held.part {
                    Part::Locker => (What::Locker, Some(Post::Stores)),
                    Part::Fabricator => (What::Bench, Some(Post::Bench)),
                    Part::Bunk => (What::Bunk, Some(Post::Bunk)),
                    Part::Uplink => (What::Uplink, Some(Post::Uplink)),
                    _ => (What::Console, Some(Post::Control)),
                };
                out.whats.push(what);
                out.stations.extend(post.map(|post| Station {
                    post,
                    feet: vec3(place.x, wall - to_wall * (deep + 4.0), at.z),
                    facing: to_wall * FRAC_PI_2,
                }));
            }
            _ => {}
        }
    }
    // The corners no part is in, once what the room is for is known.
    let whats: Vec<What> = (out.stands.iter().zip(&out.whats))
        .filter(|(stand, _)| stand.room == index)
        .map(|(_, what)| *what)
        .collect();
    let room = out.rooms[index];
    for spot in 0..4 {
        let held = |held: &Piece| held.cell == piece.cell && held.part.goes() == Goes::Corner && held.side % 4 == spot;
        // By a pool, the console and the suits have the other two, and in a
        // suit bay the rig and the suits.
        let own = match piece.part {
            Part::DockPool => spot > 1,
            Part::SuitBay => spot < 2,
            _ => false,
        };
        if base.pieces.iter().any(held) || own {
            continue;
        }
        let Some(nook) = dress::nook(&room, &whats, spot) else {
            continue;
        };
        let way = (corner(at, spot) - at).ground();
        let (x, y) = (at.x + way.x.signum() * (half - 0.5 - NOOK / 2.0), at.y + way.y.signum() * (half - 0.5 - NOOK / 2.0));
        out.stands.push(Stand {
            room: index,
            x: (x - NOOK / 2.0, x + NOOK / 2.0),
            y: (y - NOOK / 2.0, y + NOOK / 2.0),
        });
        out.whats.push(What::Nook(nook));
    }
}

/// Where a diver comes out by a hatch, and takes hold of it from the water:
/// a place in the base's own frame.
pub fn hatch_out(piece: &Piece) -> Vec3 {
    let (_, way) = SIDES[piece.side as usize % 4];
    middle(Part::Room, piece.cell)
        + vec3(f32::from(way[0]), f32::from(way[1]), 0.0) * (ROOM_HALF + 14.0)
        + vec3(0.0, 0.0, 3.0)
}

const _: () = assert!(LEVEL > HIGH);
