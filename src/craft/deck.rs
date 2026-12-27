//! What a diver walks on inside a thing that moves, and how.
//!
//! A craft or a base is a [`Frame`]: a place in the sea and a heading, always
//! level. Everything inside is kept in the frame's own axes, x ahead, y to
//! the right and z up, so a diver aboard stays where they stand while the
//! frame moves under them, and nothing is worked out for being carried.
//!
//! A [`Deck`] is the inside: rooms that are boxes of air, doors between two
//! rooms on one floor, ladders between two floors, and solid things that
//! stand in the rooms. A walker is a place, its feet, and a radius. It is
//! only ever where [`Deck::stands`] says it may be, or on a ladder.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::sub::wrapped;

/// A diver's size, in units: 8 to a metre.
pub const DIVER_TALL: f32 = 14.0;
pub const DIVER_EYE: f32 = 13.0;
pub const DIVER_RADIUS: f32 = 3.0;

/// A door's opening, wide and high.
pub const DOOR_WIDE: f32 = 10.0;
pub const DOOR_HIGH: f32 = 17.0;

/// How near a ladder a diver takes hold of it.
pub const LADDER_REACH: f32 = 7.0;

/// The place and heading of a thing with its own inside.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    pub pos: Vec3,
    /// Radians clockwise seen from above from +x, kept from -pi to pi.
    pub heading: f32,
}

impl Frame {
    pub const fn new(pos: Vec3, heading: f32) -> Frame {
        Frame { pos, heading }
    }

    /// A way of the frame's own as a way of the sea.
    pub fn way_out(&self, way: Vec3) -> Vec3 {
        let (sin, cos) = trig::sin_cos(self.heading);
        vec3(way.x * cos - way.y * sin, way.x * sin + way.y * cos, way.z)
    }

    /// A way of the sea as the frame's own.
    pub fn way_in(&self, way: Vec3) -> Vec3 {
        let (sin, cos) = trig::sin_cos(self.heading);
        vec3(way.x * cos + way.y * sin, way.y * cos - way.x * sin, way.z)
    }

    /// A place of the frame's own as a place of the sea.
    pub fn to_world(&self, at: Vec3) -> Vec3 {
        self.pos + self.way_out(at)
    }

    /// A place of the sea as the frame's own.
    pub fn to_local(&self, at: Vec3) -> Vec3 {
        self.way_in(at - self.pos)
    }

    /// A heading of the frame's own as one of the sea.
    pub fn heading_out(&self, heading: f32) -> f32 {
        wrapped(heading + self.heading)
    }

    /// A heading of the sea as the frame's own.
    pub fn heading_in(&self, heading: f32) -> f32 {
        wrapped(heading - self.heading)
    }
}

/// A box of air with a floor: from `x.0` to `x.1` and `y.0` to `y.1`, wall to
/// wall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub title: &'static str,
    pub x: (f32, f32),
    pub y: (f32, f32),
    pub floor: f32,
    pub ceiling: f32,
}

impl Room {
    /// Whether a point, at any height from its floor to its ceiling, is in it.
    pub fn holds(&self, at: Vec3) -> bool {
        self.over(at.ground(), 0.0) && at.z >= self.floor - 0.5 && at.z <= self.ceiling
    }

    fn over(&self, at: Vec2, inset: f32) -> bool {
        at.x >= self.x.0 + inset
            && at.x <= self.x.1 - inset
            && at.y >= self.y.0 + inset
            && at.y <= self.y.1 - inset
    }

    pub fn middle(&self) -> Vec3 {
        vec3(
            (self.x.0 + self.x.1) / 2.0,
            (self.y.0 + self.y.1) / 2.0,
            self.floor,
        )
    }

    /// The air it holds, in cubic units.
    pub fn volume(&self) -> f32 {
        (self.x.1 - self.x.0) * (self.y.1 - self.y.0) * (self.ceiling - self.floor)
    }
}

/// Which way one walks through a door.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Through {
    X,
    Y,
}

/// A door in the wall between two rooms on one floor, by their places in the
/// deck's list. `at` is the middle of the wall's thickness.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Door {
    pub at: Vec2,
    pub through: Through,
    /// Half the wall's thickness.
    pub thick: f32,
    pub rooms: (usize, usize),
}

/// A ladder from the floor of one room up to the floor of another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ladder {
    pub at: Vec2,
    /// The room at its foot and the one at its head.
    pub rooms: (usize, usize),
}

/// A solid box that stands in a room, or a pool in its floor: no one walks
/// where it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    pub room: usize,
    pub x: (f32, f32),
    pub y: (f32, f32),
}

/// The inside of a craft or a base.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deck<'a> {
    pub rooms: &'a [Room],
    pub doors: &'a [Door],
    pub ladders: &'a [Ladder],
    pub stands: &'a [Stand],
}

/// The inside of a craft that has none.
pub const NONE: Deck<'static> = Deck {
    rooms: &[],
    doors: &[],
    ladders: &[],
    stands: &[],
};

/// Doors that are shut, a bit each by the door's place in the deck's list.
pub type Shut = u64;

/// Whether the door at `index` of the list is shut.
pub fn is_shut(shut: Shut, index: usize) -> bool {
    index < 64 && shut >> index & 1 == 1
}

impl Deck<'_> {
    /// The room a point is in, by its place in the list.
    pub fn room_at(&self, at: Vec3) -> Option<usize> {
        self.rooms.iter().position(|room| room.holds(at))
    }

    /// The room a diver whose feet are at `at` is in: in a doorway or on a
    /// ladder, the nearer of the two.
    pub fn room_of(&self, at: Vec3) -> Option<usize> {
        let chest = at + vec3(0.0, 0.0, DIVER_TALL * 0.5);
        self.room_at(at).or_else(|| self.room_at(chest)).or_else(|| {
            let door = self.doors.iter().find(|door| {
                self.in_doorway(door, at.ground(), 0.0)
                    && (self.rooms[door.rooms.0].floor - at.z).abs() < 1.0
            })?;
            let near = |room: usize| (self.rooms[room].middle() - at).ground().length();
            let (a, b) = door.rooms;
            Some(if near(a) <= near(b) { a } else { b })
        })
    }

    fn in_doorway(&self, door: &Door, at: Vec2, radius: f32) -> bool {
        let off = at - door.at;
        let (along, aside) = match door.through {
            Through::X => (off.x, off.y),
            Through::Y => (off.y, off.x),
        };
        along.abs() <= door.thick + radius && aside.abs() <= DOOR_WIDE / 2.0 - radius
    }

    /// Whether a walker of `radius` may stand with its feet at `at`: on the
    /// floor of a room, clear of its walls and of what stands in it, or in an
    /// open doorway.
    pub fn stands(&self, at: Vec3, radius: f32, shut: Shut) -> bool {
        let ground = at.ground();
        let on = |room: usize| (self.rooms[room].floor - at.z).abs() < 0.5;
        let in_room = (0..self.rooms.len())
            .any(|room| on(room) && self.rooms[room].over(ground, radius));
        let in_door = (self.doors.iter().enumerate()).any(|(index, door)| {
            on(door.rooms.0) && !is_shut(shut, index) && self.in_doorway(door, ground, radius)
        });
        if !in_room && !in_door {
            return false;
        }
        !self.stands.iter().any(|stand| {
            on(stand.room)
                && ground.x > stand.x.0 - radius
                && ground.x < stand.x.1 + radius
                && ground.y > stand.y.0 - radius
                && ground.y < stand.y.1 + radius
        })
    }

    /// A walk of `by` along the floor from `at`, along x and then along y,
    /// each only where the walker may stand. On a ladder it is held.
    pub fn walk(&self, at: Vec3, by: Vec2, radius: f32, shut: Shut) -> Vec3 {
        if self.on_ladder(at).is_some() {
            return at;
        }
        let mut now = at;
        // No longer a stride than a wall is thick, whatever is asked.
        let by = vec2(by.x.clamp(-2.0, 2.0), by.y.clamp(-2.0, 2.0));
        for part in [vec3(by.x, 0.0, 0.0), vec3(0.0, by.y, 0.0)] {
            if self.stands(now + part, radius, shut) {
                now = now + part;
            } else if let Some(ease) = self.eased_through(now, part, radius, shut)
                && self.stands(now + ease, radius, shut)
            {
                now = now + ease;
            }
        }
        now
    }

    /// For a walker stopped by the edge of an open door they walk at: the
    /// stride along the wall toward the middle of it, or they would catch on
    /// every door they are a hand's breadth off.
    fn eased_through(&self, at: Vec3, by: Vec3, radius: f32, shut: Shut) -> Option<Vec3> {
        self.doors.iter().enumerate().find_map(|(index, door)| {
            if is_shut(shut, index) || (self.rooms[door.rooms.0].floor - at.z).abs() > 0.5 {
                return None;
            }
            let off = door.at - at.ground();
            let (ahead, aside, go) = match door.through {
                Through::X => (off.x, off.y, by.x),
                Through::Y => (off.y, off.x, by.y),
            };
            let faced = ahead * go > 0.0 && ahead.abs() <= door.thick + radius + 3.0;
            if !faced || aside.abs() > DOOR_WIDE / 2.0 + radius {
                return None;
            }
            let ease = aside.signum() * aside.abs().min(go.abs());
            Some(match door.through {
                Through::X => vec3(0.0, ease, 0.0),
                Through::Y => vec3(ease, 0.0, 0.0),
            })
        })
    }

    /// The ladder a walker is part of the way up.
    pub fn on_ladder(&self, at: Vec3) -> Option<&Ladder> {
        self.ladders.iter().find(|ladder| {
            let (low, high) = self.ends(ladder);
            at.z > low + 0.01 && at.z < high - 0.01 && (at.ground() - ladder.at).length() < 0.5
        })
    }

    /// How high a walker who is part of the way up a ladder is over the floor
    /// at its foot, and how high the floor at its head is.
    pub fn climbed(&self, at: Vec3) -> Option<(f32, f32)> {
        let (low, high) = self.ends(self.on_ladder(at)?);
        Some((at.z - low, high - low))
    }

    fn ends(&self, ladder: &Ladder) -> (f32, f32) {
        (
            self.rooms[ladder.rooms.0].floor,
            self.rooms[ladder.rooms.1].floor,
        )
    }

    /// The ladder within reach of a walker, and whether it leads up from
    /// there.
    pub fn ladder_near(&self, at: Vec3) -> Option<(&Ladder, bool)> {
        self.ladders.iter().find_map(|ladder| {
            let (low, high) = self.ends(ladder);
            let near = (at.ground() - ladder.at).length() <= LADDER_REACH;
            if !near || at.z < low - 0.5 || at.z > high + 0.5 {
                return None;
            }
            Some((ladder, at.z < high - 0.5))
        })
    }

    /// The ladder within reach of a walker that leads the way asked for: at one
    /// place there may be two, one down from a floor and one up from it.
    fn ladder_going(&self, at: Vec3, up: bool) -> Option<&Ladder> {
        self.ladders.iter().find(|ladder| {
            let (low, high) = self.ends(ladder);
            let near = (at.ground() - ladder.at).length() <= LADDER_REACH;
            near && at.z >= low - 0.5 && at.z <= high + 0.5 && up == (at.z < high - 0.5)
        })
    }

    /// A climb of `by`, up over 0, on the ladder in reach. None when there is
    /// none that way. Off its ends the climber stands on the floor there.
    pub fn climb(&self, at: Vec3, by: f32) -> Option<Vec3> {
        let ladder = match self.on_ladder(at) {
            Some(ladder) => ladder,
            None => self.ladder_going(at, by > 0.0)?,
        };
        let (low, high) = self.ends(ladder);
        let z = (at.z + by).clamp(low, high);
        // Within a hair of an end one is there.
        let z = if high - z < 0.02 {
            high
        } else if z - low < 0.02 {
            low
        } else {
            z
        };
        Some(ladder.at.at_height(z))
    }

    /// The first thing wrong with the deck, for a test: a door or a ladder
    /// that does not join its rooms, or one that no one can stand at.
    pub fn check(&self) -> Result<(), String> {
        for (index, door) in self.doors.iter().enumerate() {
            let (a, b) = door.rooms;
            if a >= self.rooms.len() || b >= self.rooms.len() || a == b {
                return Err(format!("door {index} joins rooms {a} and {b}"));
            }
            let (one, other) = (&self.rooms[a], &self.rooms[b]);
            if one.floor != other.floor {
                return Err(format!(
                    "door {index} joins a floor at {} and one at {}",
                    one.floor, other.floor
                ));
            }
            let past = door.thick + DIVER_RADIUS;
            let way = match door.through {
                Through::X => vec2(past, 0.0),
                Through::Y => vec2(0.0, past),
            };
            for side in [door.at - way, door.at + way] {
                let feet = side.at_height(one.floor);
                if !self.stands(feet, DIVER_RADIUS, 0) || self.room_at(feet).is_none() {
                    return Err(format!(
                        "door {index} at ({}, {}) opens on a wall at ({}, {})",
                        door.at.x, door.at.y, side.x, side.y
                    ));
                }
            }
        }
        for (index, ladder) in self.ladders.iter().enumerate() {
            let (low, high) = self.ends(ladder);
            if low >= high {
                return Err(format!("ladder {index} goes from {low} to {high}"));
            }
            for (room, z) in [(ladder.rooms.0, low), (ladder.rooms.1, high)] {
                let feet = ladder.at.at_height(z);
                if self.room_at(feet) != Some(room) || !self.stands(feet, DIVER_RADIUS, 0) {
                    return Err(format!(
                        "ladder {index} at ({}, {}) has no room to stand in {}",
                        ladder.at.x, ladder.at.y, self.rooms[room].title
                    ));
                }
            }
        }
        Ok(())
    }
}
