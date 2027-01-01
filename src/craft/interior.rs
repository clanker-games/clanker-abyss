//! How the inside of a craft or a base is drawn: walls with their doors and
//! windows cut out, floors and ceilings, worked from its [`Deck`], and what
//! stands in the rooms.
//!
//! Only the rooms that can be seen are drawn: the one the eye is in, those up to
//! two open doors away, and those over and under it through the wells its ladders
//! go by. The hull's outside is not drawn from inside, so
//! the sea shows through the windows, which are holes in the walls.

use std::f32::consts::FRAC_PI_2;

use engine::prelude::*;

use super::deck::{DIVER_EYE, DIVER_TALL, DOOR_HIGH, DOOR_WIDE, Deck, Door, Frame, Ladder, Shut, Through, is_shut};
use super::dress::{self, Nook, Theme};
use crate::base::plan::RIG_FEET;
use super::sight::{Cone, Sight, Through as Ways};
use crate::gait;
use crate::surface::mix;
use crate::work::yoke;

/// What stands in the rooms, as it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// A console, its screens toward the diver.
    Console,
    /// The chart table, with the sonar's picture on it.
    Chart,
    Bench,
    Locker,
    Bunk,
    /// A bed under a scanning arch, in the bunks' place.
    Medbay,
    /// The power room's column.
    Core,
    Engine,
    Pump,
    Crates,
    Suits,
    /// The rig of a suit bay: a footplate, two bars to hold and a post with arms.
    Rig,
    /// Water, open to the sea below.
    Pool,
    /// Where the walking suit stands, over its own hatch.
    Cradle,
    /// A base's uplink: a desk, and the drum of its cable.
    Uplink,
    /// The ladder to the hatch in her back, and the hatch over it.
    TopHatch,
    /// What fills an empty corner of a base's room.
    Nook(Nook),
}

/// A wall of a room, by the way out through it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Fore,
    Aft,
    Left,
    Right,
}

/// A window: in which room's wall, from where to where along it and in
/// height. The wall is the side of the room it lies on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    pub room: usize,
    pub side: Side,
    /// From where to where along the wall, on x or on y.
    pub along: (f32, f32),
    pub z: (f32, f32),
    /// Whether it is the pane in a hatch's door, whose frame is about it.
    pub hatch: bool,
}

/// The colors a craft's inside is drawn in, each in a ramp of the palette.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skin {
    pub wall: Color,
    pub floor: Color,
    pub steel: Color,
    pub dark: Color,
    /// The band along the walls and the doors' frames: the craft's paint.
    pub trim: Color,
    pub lamp: Color,
    pub screen: Color,
}

/// How thick a wall is drawn, outward from its room.
const THICK: f32 = 2.0;

/// From where to where over the floor a passage's sides are glass.
const GLASS: (f32, f32) = (7.0, 15.0);

/// Whether a door is a passage, long enough to have sides of its own.
pub fn is_passage(door: &Door) -> bool {
    door.thick > 3.0
}

/// The water's surface inside: in no ramp, so its light hardly moves it.
const WATER: Color = Color::hex(0x2a_86_9c);

/// A craft's inside, ready to draw.
#[derive(Clone, Copy, Debug)]
pub struct Inside<'a> {
    pub frame: Frame,
    pub deck: &'a Deck<'a>,
    pub windows: &'a [Window],
    /// What each of the deck's stands is.
    pub whats: &'a [What],
    /// The share of water in each room, and the doors that are shut.
    pub water: &'a [f32],
    pub shut: Shut,
    /// How far open each of the deck's doors is seen to be, 0 to 1; one not
    /// told of is open unless it is shut.
    pub doors: &'a [f32],
    /// How far open the grating over the well of each of the deck's ladders is, 0 to
    /// 1; one not told of is shut. One sees through it either way.
    pub lids: &'a [f32],
    /// How the wheel of a helm is held, to the right and up.
    pub wheel: Vec2,
    /// Whether there is power for the lamps.
    pub lit: bool,
    pub skin: Skin,
    pub tag: u32,
    pub tick: u32,
    /// The ways the eye sees to what is being drawn: [`Inside::draw`] sets
    /// them, room by room.
    pub ways: &'a [Ways],
}

/// A way on from a room.
enum Opening<'a> {
    Door(&'a Door),
    /// The well of a ladder, and 1 where it goes up or -1 where it goes down.
    Well(&'a Ladder, i32),
}

impl Opening<'_> {
    /// How many doors and floors a look has gone by past this one, or None for one that
    /// goes no further: past two doors, or down again after it went up.
    fn after(&self, doors: u32, floors: i32) -> Option<(u32, i32)> {
        match *self {
            Opening::Door(_) => (doors < 2).then_some((doors + 1, floors)),
            Opening::Well(_, up) => (floors * up >= 0 && floors.abs() < FLOORS).then_some((doors, floors + up)),
        }
    }
}

/// The way to what is in the eye's own room.
pub const HERE: &[Ways] = &[Vec::new()];

/// The well a ladder goes by from one floor to the next, from its place: from where
/// to where along x and along y. The ladder hangs in the back of it.
pub const WELL: ((f32, f32), (f32, f32)) = ((-5.0, 5.0), (-4.2, 5.0));

/// Where the grating over a well begins: before the ladder.
const LID: f32 = -2.6;

/// The most floors an eye sees into, up or down one shaft.
const FLOORS: i32 = 8;

/// The well of a ladder as a place on the floors' plan, from corner to corner.
fn well(ladder: &Ladder) -> (Vec2, Vec2) {
    let ((x0, x1), (y0, y1)) = WELL;
    (ladder.at + vec2(x0, y0), ladder.at + vec2(x1, y1))
}

/// How far open the grating of a well is for one who has climbed `up` from the lower
/// floor, `high` under the other: open before their head comes to it, and shut again
/// as they stand on it.
pub fn lid_for(up: f32, high: f32) -> f32 {
    let (over, under) = (up - (high - DIVER_TALL - 9.0), high - up);
    (over / 5.0).min(under / 2.0).clamp(0.0, 1.0)
}

/// What is left of a floor or a ceiling, from corner to corner, round the holes in it.
fn round_holes(whole: (Vec2, Vec2), holes: &[(Vec2, Vec2)]) -> Vec<(Vec2, Vec2)> {
    let mut parts = vec![whole];
    for &(a, b) in holes {
        parts = (parts.into_iter())
            .flat_map(|(low, high)| {
                let (a, b) = (vec2(a.x.max(low.x), a.y.max(low.y)), vec2(b.x.min(high.x), b.y.min(high.y)));
                if a.x >= b.x || a.y >= b.y {
                    return vec![(low, high)];
                }
                vec![
                    (low, vec2(a.x, high.y)),
                    (vec2(b.x, low.y), high),
                    (vec2(a.x, low.y), vec2(b.x, a.y)),
                    (vec2(a.x, b.y), vec2(b.x, high.y)),
                ]
            })
            .filter(|(low, high)| high.x - low.x > 0.01 && high.y - low.y > 0.01)
            .collect();
    }
    parts
}

/// How far a thing in a room reaches from its place on the floor.
const STANDS: f32 = 34.0;

/// A hole in a wall: from where to where along it, and in height.
type Hole = ((f32, f32), (f32, f32));

/// A way on through one more opening, or None where the way so far shows none
/// of it.
fn on(way: &Ways, eye: Vec3, middle: Vec3, half: (Vec3, Vec3)) -> Option<Ways> {
    let reach = half.0 + half.1;
    way.iter().all(|cone| cone.sees_box(middle - reach, middle + reach)).then(|| {
        let mut on = way.clone();
        on.push(Cone::new(eye, middle, half));
        on
    })
}

/// A part of a leaf of a door that slides apart: from where to where it is from
/// the door's middle, in height, and out of the leaf's own middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leaf {
    pub aside: (f32, f32),
    pub z: (f32, f32),
    pub deep: (f32, f32),
    pub color: Color,
    /// Whether it gives light.
    pub lit: bool,
}

/// What shows of a door of two leaves, each `half` wide, as they slide apart
/// into the walls beside it: every part of both that is not in the wall yet,
/// with where it is from the door's middle, the lesser side first.
pub fn slid(half: f32, open: f32, parts: &[Leaf], mut each: impl FnMut((f32, f32), &Leaf)) {
    for part in parts {
        let gone = open.clamp(0.0, 1.0) * half;
        let (near, far) = (part.aside.0 + gone, (part.aside.1 + gone).min(half));
        if far - near > 0.01 {
            each((-far, -near), part);
            each((near, far), part);
        }
    }
}

impl Inside<'_> {
    /// How far open a door is seen to be.
    fn ajar(&self, index: usize) -> f32 {
        let open = f32::from(u8::from(!is_shut(self.shut, index)));
        self.doors.get(index).copied().unwrap_or(open)
    }

    /// A box by its least and most corner in the craft's own frame.
    fn cuboid(&self, d: &mut DrawList, low: Vec3, high: Vec3, color: Color) {
        self.lit_box(d, low, high, color, 0.0);
    }

    /// A box that gives light: a lamp, white or the emergency's red.
    fn lamp(&self, d: &mut DrawList, low: Vec3, high: Vec3, color: Color) {
        self.lit_box(d, low, high, color, 1.0);
    }

    fn lit_box(&self, d: &mut DrawList, low: Vec3, high: Vec3, color: Color, shine: f32) {
        let size = high - low;
        if size.x <= 0.01 || size.y <= 0.01 || size.z <= 0.01 {
            return;
        }
        if !self.ways.iter().any(|way| way.iter().all(|cone| cone.sees_box(low, high))) {
            return;
        }
        d.block(self.frame.to_world(low + size * 0.5), size, color)
            .turn(self.frame.heading)
            .shine(shine)
            .no_shadow()
            .tag("inside", self.tag);
    }

    /// The openings on from a room: the room behind each, the door it is or None for a
    /// ladder's well, and the way it goes up.
    fn openings(&self, room: usize) -> impl Iterator<Item = (usize, Opening<'_>)> {
        let beyond = move |(a, b): (usize, usize)| if a == room { Some(b) } else { (b == room).then_some(a) };
        let doors = (self.deck.doors.iter().enumerate())
            .filter(|(index, _)| self.ajar(*index) > 0.0)
            .filter_map(move |(_, door)| Some((beyond(door.rooms)?, Opening::Door(door))));
        let wells = (self.deck.ladders.iter()).filter_map(move |ladder| {
            let other = beyond(ladder.rooms)?;
            Some((other, Opening::Well(ladder, if other == ladder.rooms.1 { 1 } else { -1 })))
        });
        doors.chain(wells)
    }

    /// The rooms to draw from an eye in `room`.
    fn seen(&self, room: usize) -> Vec<usize> {
        let mut ways = vec![(room, 0, 0)];
        let mut at = 0;
        while at < ways.len() {
            let (here, doors, floors) = ways[at];
            at += 1;
            for (other, opening) in self.openings(here) {
                let next = opening.after(doors, floors).map(|(doors, floors)| (other, doors, floors));
                ways.extend(next.filter(|next| !ways.contains(next)));
            }
        }
        let mut rooms: Vec<usize> = ways.into_iter().map(|(room, ..)| room).collect();
        rooms.sort_unstable();
        rooms.dedup();
        rooms
    }

    /// The rooms an eye in `room` sees into, each with a way it does: through no
    /// opening, or through up to two doors and the wells of a shaft.
    fn looks(&self, eye: Vec3, room: usize) -> Vec<(usize, Ways)> {
        // How many doors a way has gone by, how many wells, and whether up or down.
        let mut looks = vec![(room, Ways::new(), 0, 0)];
        let mut at = 0;
        while at < looks.len() {
            let (here, _, doors, floors) = looks[at];
            for (other, opening) in self.openings(here).filter(|(other, _)| *other != room) {
                let Some((doors, floors)) = opening.after(doors, floors) else {
                    continue;
                };
                let (middle, half) = self.hole(&opening, here);
                if let Some(way) = on(&looks[at].1, eye, middle, half) {
                    looks.push((other, way, doors, floors));
                }
            }
            at += 1;
        }
        looks.into_iter().map(|(room, way, ..)| (room, way)).collect()
    }

    /// The middle of an opening in a room, and half of it along two ways.
    fn hole(&self, opening: &Opening, room: usize) -> (Vec3, (Vec3, Vec3)) {
        match opening {
            Opening::Door(door) => {
                let (across, up) = (DOOR_WIDE / 2.0, DOOR_HIGH / 2.0);
                let half = match door.through {
                    Through::X => vec3(0.0, across, 0.0),
                    Through::Y => vec3(across, 0.0, 0.0),
                };
                (door.at.at_height(self.deck.rooms[room].floor + up), (half, vec3(0.0, 0.0, up)))
            }
            Opening::Well(ladder, _) => {
                let ((low, high), (under, over)) = (well(ladder), self.slab(ladder));
                let half = (high - low) * 0.5;
                ((low + half).at_height((under + over) / 2.0), (vec3(half.x, 0.0, 0.0), vec3(0.0, half.y, 0.0)))
            }
        }
    }

    /// From where to where the well of a ladder goes: the ceiling of the room at its
    /// foot, and the floor of the one at its head.
    fn slab(&self, ladder: &Ladder) -> (f32, f32) {
        (self.deck.rooms[ladder.rooms.0].ceiling, self.deck.rooms[ladder.rooms.1].floor)
    }

    /// The wells in the floor of a room, or in its ceiling.
    fn wells(&self, room: usize, floor: bool) -> Vec<(Vec2, Vec2)> {
        (self.deck.ladders.iter())
            .filter(|ladder| room == if floor { ladder.rooms.1 } else { ladder.rooms.0 })
            .map(well)
            .collect()
    }

    /// A box that lies flat, with holes through it.
    fn laid(&self, d: &mut DrawList, (low, high): (Vec3, Vec3), holes: &[(Vec2, Vec2)], color: Color, shine: f32) {
        for (from, to) in round_holes((low.ground(), high.ground()), holes) {
            self.lit_box(d, from.at_height(low.z), to.at_height(high.z), color, shine);
        }
    }

    /// What an eye in the rooms, in their own frame, sees of the sea: what
    /// lies behind the windows and the pools it sees.
    pub fn sight(&self, eye: Vec3) -> Sight {
        let feet = eye - vec3(0.0, 0.0, DIVER_EYE);
        let Some(room) = self.deck.room_at(eye).or_else(|| self.deck.room_of(feet)) else {
            return Sight::default();
        };
        let mut ways = Vec::new();
        for (room, look) in self.looks(eye, room) {
            for window in self.windows.iter().filter(|window| window.room == room) {
                let (line, _, _) = self.wall(room, window.side);
                let (along, up) = ((window.along.0 + window.along.1) / 2.0, (window.z.0 + window.z.1) / 2.0);
                let (long, high) = ((window.along.1 - window.along.0) / 2.0, vec3(0.0, 0.0, (window.z.1 - window.z.0) / 2.0));
                let (middle, half) = match window.side {
                    Side::Fore | Side::Aft => (vec3(line, along, up), vec3(0.0, long, 0.0)),
                    Side::Left | Side::Right => (vec3(along, line, up), vec3(long, 0.0, 0.0)),
                };
                ways.extend(on(&look, eye, middle, (half, high)));
            }
            for (stand, _) in self.deck.stands.iter().zip(self.whats).filter(|(stand, what)| **what == What::Pool && stand.room == room) {
                let low = vec2(stand.x.0, stand.y.0);
                let half = (vec2(stand.x.1, stand.y.1) - low) * 0.5;
                let middle = (low + half).at_height(self.deck.rooms[room].floor);
                ways.extend(on(&look, eye, middle, (vec3(half.x, 0.0, 0.0), vec3(0.0, half.y, 0.0))));
            }
            // A passage between two rooms has glass along both its sides.
            for door in self.deck.doors.iter().filter(|door| is_passage(door) && (door.rooms.0 == room || door.rooms.1 == room)) {
                let long = door.thick - THICK;
                let up = (GLASS.1 - GLASS.0) / 2.0;
                for side in [-DOOR_WIDE / 2.0, DOOR_WIDE / 2.0] {
                    let (off, half) = match door.through {
                        Through::X => (vec2(0.0, side), vec3(long, 0.0, 0.0)),
                        Through::Y => (vec2(side, 0.0), vec3(0.0, long, 0.0)),
                    };
                    let middle = (door.at + off).at_height(self.deck.rooms[room].floor + GLASS.0 + up);
                    ways.extend(on(&look, eye, middle, (half, vec3(0.0, 0.0, up))));
                }
            }
        }
        Sight { ways: Some(ways) }
    }

    /// Whether an eye may see a diver whose feet are there, in these rooms.
    pub fn shows(&self, eye: Vec3, feet: Vec3) -> bool {
        let head = eye - vec3(0.0, 0.0, DIVER_EYE);
        let (from, to) = (self.deck.room_at(eye).or_else(|| self.deck.room_of(head)), self.deck.room_of(feet));
        let (Some(from), Some(to)) = (from, to) else {
            return true;
        };
        let middle = feet + vec3(0.0, 0.0, DIVER_EYE * 0.5);
        self.looks(eye, from).iter().any(|(room, way)| *room == to && way.iter().all(|cone| cone.sees(middle, 13.0)))
    }

    /// Whether an eye there sees a window or a pool: with none, nothing of the
    /// sea can show.
    pub fn sees_out(&self, eye: Vec3) -> bool {
        let feet = eye - vec3(0.0, 0.0, DIVER_EYE);
        let Some(room) = self.deck.room_at(eye).or_else(|| self.deck.room_of(feet)) else {
            return true;
        };
        let rooms = self.seen(room);
        let pool = (self.deck.stands.iter().zip(self.whats))
            .any(|(stand, what)| *what == What::Pool && rooms.contains(&stand.room));
        let passage = (self.deck.doors.iter())
            .any(|door| is_passage(door) && (rooms.contains(&door.rooms.0) || rooms.contains(&door.rooms.1)));
        pool || passage || self.windows.iter().any(|window| rooms.contains(&window.room))
    }

    /// The inside as it is seen by an eye at `eye`, in the craft's own frame.
    pub fn draw(&self, d: &mut DrawList, eye: Vec3) {
        let feet = eye - vec3(0.0, 0.0, DIVER_EYE);
        let mut looks: Vec<(usize, Ways)> = match self.deck.room_at(eye).or_else(|| self.deck.room_of(feet)) {
            Some(room) => self.looks(eye, room),
            // On a ladder between two floors.
            None => (0..self.deck.rooms.len())
                .filter(|room| {
                    let room = &self.deck.rooms[*room];
                    eye.x > room.x.0 - 5.0
                        && eye.x < room.x.1 + 5.0
                        && eye.y > room.y.0 - 5.0
                        && eye.y < room.y.1 + 5.0
                        && eye.z > room.floor - 5.0
                        && eye.z < room.ceiling + 5.0
                })
                .map(|room| (room, Ways::new()))
                .collect(),
        };
        looks.sort_by_key(|(room, _)| *room);
        let mut rooms: Vec<usize> = looks.iter().map(|(room, _)| *room).collect();
        rooms.dedup();
        let ways = |held: &dyn Fn(usize) -> bool| -> Vec<Ways> {
            looks.iter().filter(|(room, _)| held(*room)).map(|(_, way)| way.clone()).collect()
        };
        for &room in &rooms {
            Inside { ways: &ways(&|at| at == room), ..*self }.draw_room(d, room);
        }
        for (index, door) in self.deck.doors.iter().enumerate() {
            if rooms.contains(&door.rooms.0) || rooms.contains(&door.rooms.1) {
                let ways = ways(&|at| at == door.rooms.0 || at == door.rooms.1);
                Inside { ways: &ways, ..*self }.draw_door(d, door, self.ajar(index), is_shut(self.shut, index));
            }
        }
        for (index, ladder) in self.deck.ladders.iter().enumerate() {
            for (room, up) in [(ladder.rooms.0, true), (ladder.rooms.1, false)] {
                if rooms.contains(&room) {
                    Inside { ways: &ways(&|at| at == room), ..*self }.draw_ladder(d, ladder, room, up);
                }
            }
            let (foot, head) = ladder.rooms;
            if rooms.contains(&foot) || rooms.contains(&head) {
                Inside { ways: &ways(&|at| at == foot || at == head), ..*self }.draw_well(d, ladder, self.lids.get(index).copied().unwrap_or(0.0));
            }
        }
        for (index, stand) in self.deck.stands.iter().enumerate() {
            if rooms.contains(&stand.room)
                && let Some(what) = self.whats.get(index)
            {
                let floor = self.deck.rooms[stand.room].floor;
                let low = vec3(stand.x.0, stand.y.0, floor);
                let high = vec3(stand.x.1, stand.y.1, floor);
                Inside { ways: &ways(&|at| at == stand.room), ..*self }.draw_stand(d, *what, stand.room, low, high);
            }
        }
    }

    /// What stands in a room.
    fn whats_in(&self, index: usize) -> Vec<What> {
        (self.deck.stands.iter().zip(self.whats))
            .filter(|(stand, _)| stand.room == index)
            .map(|(_, what)| *what)
            .collect()
    }

    /// The tones of a room, by what it is for.
    fn room_skin(&self, index: usize) -> Skin {
        let theme = Theme::of(&self.deck.rooms[index], &self.whats_in(index));
        if self.lit { theme.skin(&self.skin) } else { self.skin }
    }

    /// What hangs on a room's walls.
    fn draw_hung(&self, d: &mut DrawList, index: usize) {
        let room = &self.deck.rooms[index];
        let taken = |side| {
            let holes = self.holes(index, side);
            let holes = holes.iter().map(|(along, _)| (along.0 - 1.0, along.1 + 1.0));
            // A hatch's frame is wider than the pane in its door.
            let hatches = (self.windows.iter())
                .filter(|window| window.hatch && window.room == index && window.side == side)
                .map(|window| (window.along.0 + window.along.1) / 2.0)
                .map(|middle| (middle - 8.2, middle + 8.2));
            holes.chain(hatches).collect()
        };
        for thing in dress::hang(room, &self.whats_in(index), self.deck, index, taken) {
            let (line, out, _) = self.wall(index, thing.side);
            let line = line - out * 0.16;
            let (at, quarter) = match thing.side {
                Side::Fore => (vec2(line, thing.along), 2.0),
                Side::Aft => (vec2(line, thing.along), 0.0),
                Side::Left => (vec2(thing.along, line), 1.0),
                Side::Right => (vec2(thing.along, line), 3.0),
            };
            self.solid(d, thing.solid, at.at_height(room.floor), quarter, 1.0);
        }
    }

    fn draw_room(&self, d: &mut DrawList, index: usize) {
        let room = &self.deck.rooms[index];
        let (low, high) = (
            vec3(room.x.0, room.y.0, room.floor),
            vec3(room.x.1, room.y.1, room.ceiling),
        );
        let skin = &self.room_skin(index);
        // The floor and the ceiling, round a pool and the wells of ladders.
        let pool = (self.deck.stands.iter().enumerate())
            .find(|(at, stand)| stand.room == index && self.whats.get(*at) == Some(&What::Pool))
            .map(|(_, stand)| (vec2(stand.x.0, stand.y.0), vec2(stand.x.1, stand.y.1)));
        let (mut under, over) = (self.wells(index, true), self.wells(index, false));
        under.extend(pool);
        self.laid(d, (low.ground().at_height(low.z - THICK), high.ground().at_height(low.z)), &under, skin.floor, 0.0);
        // Plates' seams across the floor, which give a walk its speed, or the
        // joints of its boards.
        let theme = Theme::of(room, &self.whats_in(index));
        let homely = theme.homely() && self.lit;
        let (apart, seam) = if homely { (5.0, mix(skin.floor, skin.dark, 0.35)) } else { (16.0, skin.dark) };
        let mut x = (low.x / apart).ceil() * apart;
        while x < high.x - 1.0 && pool.is_none() {
            let wide = if homely { 0.12 } else { 0.3 };
            self.laid(d, (vec3(x - wide, low.y, low.z), vec3(x + wide, high.y, low.z + 0.08)), &under, seam, 0.0);
            x += apart;
        }
        self.laid(d, (vec3(low.x, low.y, high.z), high + vec3(0.0, 0.0, THICK)), &over, skin.steel, 0.0);
        // Lamps along the ceiling: two long ones, red with no power.
        let mid = (low.y + high.y) / 2.0;
        let (long, wide) = (high.x - low.x, high.y - low.y);
        if homely {
            // A rug in the middle, in the craft's paint.
            let middle = room.middle();
            for (share, high, color) in [(0.27, 0.1, skin.trim), (0.24, 0.14, mix(skin.wall, skin.trim, 0.2)), (0.17, 0.18, mix(skin.trim, skin.dark, 0.25))] {
                let half = vec3(long * share, wide * share * 0.8, 0.0);
                self.laid(d, (middle - half, middle + half + vec3(0.0, 0.0, high)), &under, color, 0.0);
            }
        } else if theme != Theme::Way {
            // Beams across the ceiling, and pipes along two of its edges.
            let mut x = (low.x / 16.0).ceil() * 16.0 + 8.0;
            while x < high.x - 2.0 {
                self.laid(d, (vec3(x - 0.8, low.y, high.z - 0.9), vec3(x + 0.8, high.y, high.z)), &over, mix(skin.steel, skin.dark, 0.3), 0.0);
                x += 16.0;
            }
            if theme != Theme::Command {
                for (y, thick, color) in [(low.y + 3.0, 0.6, skin.trim), (low.y + 4.8, 0.45, skin.wall), (high.y - 3.0, 0.7, skin.steel)] {
                    let z = high.z - 1.7;
                    self.laid(d, (vec3(low.x, y - thick, z - thick), vec3(high.x, y + thick, z + thick)), &over, color, 0.0);
                }
            }
        }
        for side in [-0.27, 0.27] {
            let y = mid + wide * side;
            let lamp = (vec3(low.x + long * 0.15, y - 1.2, high.z - 1.0), vec3(high.x - long * 0.15, y + 1.2, high.z));
            self.laid(d, lamp, &over, skin.lamp, 1.0);
        }
        for side in [Side::Fore, Side::Aft, Side::Left, Side::Right] {
            self.draw_wall(d, index, side);
        }
        self.draw_hung(d, index);
        // The water that stands in it.
        let share = self.water.get(index).copied().unwrap_or(0.0);
        if share > 0.002 {
            let (bob, _) = trig::sin_cos(self.tick as f32 * 0.04 + index as f32);
            let top = room.floor + (room.ceiling - room.floor) * share + bob * 0.25;
            let top = top.clamp(room.floor + 0.3, room.ceiling - 0.1);
            self.cuboid(
                d,
                vec3(low.x, low.y, top - 0.2),
                vec3(high.x, high.y, top),
                WATER,
            );
        }
    }

    /// Where a wall of a room lies: on which x or y, which way is out, and
    /// from where to where it runs.
    fn wall(&self, room: usize, side: Side) -> (f32, f32, (f32, f32)) {
        let room = &self.deck.rooms[room];
        match side {
            Side::Fore => (room.x.1, 1.0, room.y),
            Side::Aft => (room.x.0, -1.0, room.y),
            Side::Left => (room.y.0, -1.0, room.x),
            Side::Right => (room.y.1, 1.0, room.x),
        }
    }

    /// The holes in a wall, by where they start.
    fn holes(&self, index: usize, side: Side) -> Vec<Hole> {
        let room = &self.deck.rooms[index];
        let (line, _, _) = self.wall(index, side);
        let mut holes: Vec<Hole> = (self.windows.iter())
            .filter(|window| window.room == index && window.side == side)
            .map(|window| (window.along, window.z))
            .collect();
        for door in self.deck.doors {
            if door.rooms.0 != index && door.rooms.1 != index {
                continue;
            }
            let (across, along, faces) = match door.through {
                Through::X => (door.at.x, door.at.y, matches!(side, Side::Fore | Side::Aft)),
                Through::Y => (door.at.y, door.at.x, matches!(side, Side::Left | Side::Right)),
            };
            if faces && (across - line).abs() <= door.thick + 0.1 {
                let half = DOOR_WIDE / 2.0;
                holes.push(((along - half, along + half), (room.floor, room.floor + DOOR_HIGH)));
            }
        }
        holes.sort_by(|a, b| a.0.0.total_cmp(&b.0.0));
        holes
    }

    fn draw_wall(&self, d: &mut DrawList, index: usize, side: Side) {
        let room = &self.deck.rooms[index];
        let (line, out, run) = self.wall(index, side);
        let across = matches!(side, Side::Fore | Side::Aft);
        // A part of the wall, from `near` to `far` out of the room.
        let mut part = |along: (f32, f32), z: (f32, f32), near: f32, far: f32, color: Color| {
            let (a, b) = (line + out * near, line + out * far);
            let (a, b) = (a.min(b), a.max(b));
            let (low, high) = if across {
                (vec3(a, along.0, z.0), vec3(b, along.1, z.1))
            } else {
                (vec3(along.0, a, z.0), vec3(along.1, b, z.1))
            };
            self.cuboid(d, low, high, color);
        };
        let holes = self.holes(index, side);
        let skin = &self.room_skin(index);
        let (floor, ceiling) = (room.floor, room.ceiling);
        let mut from = run.0;
        for (along, z) in &holes {
            part((from, along.0), (floor, ceiling), 0.0, THICK, skin.wall);
            part(*along, (floor, z.0), 0.0, THICK, skin.wall);
            part(*along, (z.1, ceiling), 0.0, THICK, skin.wall);
            // Its frame stands a little into the room, and a hair into the
            // hole, so it and the wall's cut edge are never in one plane.
            const LAP: f32 = 0.15;
            let rim = if z.0 > floor + 0.1 { skin.dark } else { skin.trim };
            // In a hatch it is behind the leaves that open.
            let pane = |window: &Window| window.hatch && window.room == index && window.side == side && window.along == *along;
            let out = if self.windows.iter().any(pane) { -0.1 } else { -0.5 };
            part((along.0 - 1.0, along.0 + LAP), (z.0, z.1 + 1.0), out, THICK, rim);
            part((along.1 - LAP, along.1 + 1.0), (z.0, z.1 + 1.0), out, THICK, rim);
            part(*along, (z.1 - LAP, z.1 + 1.0), out, THICK, rim);
            if z.0 > floor + 0.1 {
                part((along.0 - 1.0, along.1 + 1.0), (z.0 - 1.0, z.0 + LAP), out, THICK, rim);
                // Bars across a wide window.
                let bars = ((along.1 - along.0) / 12.0) as i32;
                for bar in 1..=bars {
                    let at = along.0 + (along.1 - along.0) * bar as f32 / (bars + 1) as f32;
                    part((at - 0.35, at + 0.35), *z, 0.4, 1.4, rim);
                }
            }
            from = along.1;
        }
        part((from, run.1), (floor, ceiling), 0.0, THICK, skin.wall);
        // A band of the craft's paint at the height of a hand, a skirting, a
        // panel between the two and a rail under the ceiling, between the
        // holes that cut them.
        let low = mix(skin.wall, skin.floor, 0.35);
        for (z, near, color) in [
            ((floor + 5.6, floor + 7.0), -0.15, skin.trim),
            ((floor + 1.2, floor + 5.6), -0.05, low),
            ((floor, floor + 1.2), -0.15, skin.dark),
            ((ceiling - 1.1, ceiling), -0.3, skin.steel),
        ] {
            let mut from = run.0;
            for (along, _) in holes.iter().filter(|(_, hole)| hole.0 < z.1 && hole.1 + 1.0 > z.0) {
                part((from, along.0 - 1.0), z, near, 0.0, color);
                from = along.1 + 1.0;
            }
            part((from, run.1), z, near, 0.0, color);
        }
        // The joints of the wall's plates.
        let joint = mix(skin.wall, skin.dark, 0.3);
        let mut at = (run.0 / 12.0).ceil() * 12.0;
        while at < run.1 - 1.0 {
            if at > run.0 + 1.0 && !holes.iter().any(|(along, _)| at > along.0 - 1.5 && at < along.1 + 1.5) {
                part((at - 0.12, at + 0.12), (floor + 7.0, ceiling - 1.1), -0.06, 0.0, joint);
            }
            at += 12.0;
        }
    }

    /// The lining of a door between two rooms, and what shows of its leaves:
    /// with red lamps on them where the damage console has shut it.
    fn draw_door(&self, d: &mut DrawList, door: &Door, open: f32, shut: bool) {
        let floor = self.deck.rooms[door.rooms.0].floor;
        let half = DOOR_WIDE / 2.0;
        let sized = |along: f32, aside: f32| match door.through {
            Through::X => vec2(along, aside),
            Through::Y => vec2(aside, along),
        };
        let low = door.at - sized(door.thick, half);
        let high = door.at + sized(door.thick, half);
        self.cuboid(
            d,
            low.at_height(floor - THICK),
            high.at_height(floor),
            if is_passage(door) { self.skin.floor } else { self.skin.trim },
        );
        // A long way through is a passage: walls with a rail and glass over
        // it, and a ceiling with a lamp.
        if is_passage(door) {
            let long = door.thick - THICK;
            for side in [-1.0, 1.0] {
                let mut plate = |from: f32, to: f32, z: (f32, f32), color: Color| {
                    let (a, b) = (side * half, side * (half + 1.4));
                    let low = door.at + sized(from, a.min(b));
                    let high = door.at + sized(to, a.max(b));
                    self.cuboid(d, low.at_height(floor + z.0), high.at_height(floor + z.1), color);
                };
                plate(-long, long, (-THICK, 6.0), self.skin.wall);
                plate(-long, long, (6.0, GLASS.0), self.skin.trim);
                plate(-long, long, (GLASS.1, DOOR_HIGH + THICK), self.skin.wall);
                let posts = (long / 8.0).ceil().max(1.0) as i32;
                for post in 0..=posts {
                    let at = -long + (long * 2.0 - 1.4) * post as f32 / posts as f32;
                    plate(at, at + 1.4, GLASS, self.skin.wall);
                }
            }
            let (low, high) = (door.at - sized(long, half), door.at + sized(long, half));
            let top = floor + DOOR_HIGH;
            self.cuboid(d, low.at_height(top), high.at_height(top + THICK), self.skin.steel);
            let (low, high) = (door.at - sized(long * 0.7, 0.9), door.at + sized(long * 0.7, 0.9));
            self.lamp(d, low.at_height(top - 0.4), high.at_height(top), self.skin.lamp);
        }
        if open >= 1.0 {
            return;
        }
        let skin = &self.skin;
        let top = DOOR_HIGH;
        let part = |aside, z, deep: f32, color, lit| Leaf { aside, z, deep: (-deep, deep), color, lit };
        // The one lamp a door has shows from both sides.
        let sign = if shut { Color::hex(0xff_4a_3a) } else { skin.trim };
        let parts = [
            part((0.15, half), (0.0, top), 0.7, skin.steel, false),
            part((0.0, 0.15), (0.0, top), 0.4, skin.dark, false),
            part((0.15, half), (0.0, 1.6), 0.85, skin.dark, false),
            part((1.0, half - 0.8), (2.6, 7.4), 0.9, mix(skin.steel, skin.dark, 0.3), false),
            part((1.0, half - 0.8), (8.6, 14.6), 0.9, mix(skin.steel, skin.wall, 0.5), false),
            part((0.15, 0.8), (7.4, 11.4), 1.0, sign, shut && self.lit),
        ];
        slid(half, open, &parts, |(from, to), leaf| {
            let low = (door.at + sized(leaf.deep.0, from)).at_height(floor + leaf.z.0);
            let high = (door.at + sized(leaf.deep.1, to)).at_height(floor + leaf.z.1);
            self.lit_box(d, low, high, leaf.color, f32::from(u8::from(leaf.lit)));
        });
        if is_passage(door) {
            // In a passage they come out of a frame of their own.
            for side in [-1.0, 1.0] {
                let (a, b) = (side * (half - 0.7), side * half);
                let (low, high) = (door.at + sized(-1.2, a.min(b)), door.at + sized(1.2, a.max(b)));
                self.cuboid(d, low.at_height(floor), high.at_height(floor + top), skin.trim);
            }
        }
    }

    /// What of a ladder is in the room at its foot, with the well over it, or in the one
    /// at its head.
    fn draw_ladder(&self, d: &mut DrawList, ladder: &Ladder, room: usize, up: bool) {
        let (at, steel) = (ladder.at, self.skin.steel);
        let floor = self.deck.rooms[room].floor;
        let top = if up { self.slab(ladder).1 } else { floor + 9.0 };
        for side in [-2.2, 2.2] {
            self.cuboid(
                d,
                vec3(at.x + side - 0.3, at.y - 3.6, floor),
                vec3(at.x + side + 0.3, at.y - 3.0, top),
                steel,
            );
        }
        // Where a climber's hands and feet take them.
        let ahead = at.y - gait::RUNGS_AHEAD;
        let mut z = floor + gait::FIRST;
        while z < top - 0.3 {
            self.cuboid(
                d,
                vec3(at.x - 2.2, ahead - 0.2, z - 0.2),
                vec3(at.x + 2.2, ahead + 0.2, z + 0.2),
                steel,
            );
            z += gait::RUNG;
        }
    }

    /// The well a ladder goes by: its lining, and the grating over it in two leaves,
    /// `open` so far, through which the other floor shows.
    fn draw_well(&self, d: &mut DrawList, ladder: &Ladder, open: f32) {
        const RIM: f32 = 0.5;
        let ((low, high), (under, over)) = (well(ladder), self.slab(ladder));
        let (skin, z) = (&self.skin, (under - 0.35, over + 0.12));
        // Round the hole, a hair into it, so no two cut edges are in one plane.
        let lap = vec2(RIM, RIM);
        for (from, to) in round_holes((low - lap, high + lap), &[(low + lap * 0.2, high - lap * 0.2)]) {
            self.cuboid(d, from.at_height(z.0 + 0.8), to.at_height(z.1 - 0.8), mix(skin.steel, skin.dark, 0.25));
            for low in [z.0, z.1 - 0.8] {
                self.cuboid(d, from.at_height(low), to.at_height(low + 0.8), skin.trim);
            }
        }
        let (half, middle) = ((high.x - low.x) / 2.0, (low.x + high.x) / 2.0);
        let bar = |aside: (f32, f32)| Leaf { aside, z: (over - 0.55, over - 0.05), deep: (ladder.at.y + LID, high.y), color: skin.steel, lit: false };
        let cross = |y: f32| Leaf { aside: (0.1, half), z: (over - 0.7, over - 0.2), deep: (y, y + 0.35), color: skin.dark, lit: false };
        let parts = [
            bar((0.1, 0.4)),
            bar((1.7, 2.0)),
            bar((3.3, 3.6)),
            cross(ladder.at.y + LID),
            cross((ladder.at.y + LID + high.y) / 2.0),
            cross(high.y - 0.4),
        ];
        slid(half, open, &parts, |(from, to), leaf| {
            self.cuboid(d, vec3(middle + from, leaf.deep.0, leaf.z.0), vec3(middle + to, leaf.deep.1, leaf.z.1), leaf.color);
        });
    }

    /// A solid of `rooms.mesh` on a floor, turned by quarters from its front
    /// at +x, or its twin for the emergency lamps.
    fn solid(&self, d: &mut DrawList, (lit, dark): (&'static str, &'static str), at: Vec3, quarter: f32, scale: f32) {
        if !self.ways.iter().any(|way| way.iter().all(|cone| cone.sees(at, STANDS))) {
            return;
        }
        d.solid(if self.lit { lit } else { dark }, self.frame.to_world(at))
            .turn(self.frame.heading + quarter * FRAC_PI_2)
            .scale(scale)
            .no_shadow()
            .tag("inside", self.tag);
    }

    /// [`Self::solid`] for what is two solids at one place, as its corners need.
    fn solids(&self, d: &mut DrawList, halves: [(&'static str, &'static str); 2], at: Vec3, quarter: f32, scale: f32) {
        for half in halves {
            self.solid(d, half, at, quarter, scale);
        }
    }

    /// What stands in a room, from the box of floor it takes: its back to the
    /// wall it is by, its front to the room's middle.
    fn draw_stand(&self, d: &mut DrawList, what: What, room: usize, low: Vec3, high: Vec3) {
        let skin = &self.skin;
        let (wide, deep) = (high.x - low.x, high.y - low.y);
        let middle = self.deck.rooms[room].middle().ground();
        let own = vec2((low.x + high.x) / 2.0, (low.y + high.y) / 2.0);
        // Its front's way: along y for a stand that runs along x.
        let along_x = wide >= deep;
        let (front, quarter) = match (along_x, own.x > middle.x, own.y > middle.y) {
            (true, _, true) => (vec2(0.0, -1.0), 3.0),
            (true, _, false) => (vec2(0.0, 1.0), 1.0),
            (false, true, _) => (vec2(-1.0, 0.0), 2.0),
            (false, false, _) => (vec2(1.0, 0.0), 0.0),
        };
        let (long, thick) = if along_x { (wide, deep) } else { (deep, wide) };
        let aside = vec2(-front.y, front.x);
        // The middle of a solid `deep` from front to back, its back where the
        // stand's is, `off` along it.
        let place = |deep: f32, off: f32| {
            (own - front * ((thick - deep) / 2.0) + aside * off).at_height(low.z)
        };
        match what {
            What::Console if long > 16.0 => {
                self.solid(d, ("in_helm", "in_helm_dark"), place(6.0, 0.0), quarter, 1.0);
                let (at, turn) = yoke(place(6.0, 0.0), quarter * FRAC_PI_2, self.wheel);
                if self.ways.iter().any(|way| way.iter().all(|cone| cone.sees(at, STANDS))) {
                    d.solid(if self.lit { "in_yoke" } else { "in_yoke_dark" }, self.frame.to_world(at))
                        .orient(Turn3::about_z(self.frame.heading) * turn)
                        .no_shadow()
                        .tag("inside", self.tag);
                }
            }
            What::Console => {
                self.solid(d, ("in_console", "in_console_dark"), place(6.0, 0.0), quarter, 1.0);
            }
            What::Uplink => self.solids(d, [("in_uplink", "in_uplink_dark"), ("in_uplink_2", "in_uplink_2_dark")], place(6.0, 0.0), quarter, 1.0),
            What::Chart => {
                self.solid(d, ("in_chart", "in_chart_dark"), own.at_height(low.z), 0.0, 1.0);
                if self.lit {
                    // A mark that goes round: the sub herself.
                    let (sin, cos) = trig::sin_cos(self.tick as f32 * 0.02);
                    let at = (own + vec2(cos, sin) * 4.5).at_height(low.z + 9.4);
                    let half = vec3(0.5, 0.5, 0.4);
                    self.cuboid(d, at - half, at + half, skin.trim);
                }
            }
            What::Bench if long > 16.0 => {
                self.solids(d, [("in_workbench", "in_workbench_dark"), ("in_workbench_2", "in_workbench_2_dark")], place(6.0, 0.0), quarter, 1.0);
            }
            What::Bench => self.solid(d, ("bench", "bench_dark"), place(7.0, 0.0), quarter, 0.95),
            What::Locker => {
                let count = (long / 6.4).max(1.0) as i32;
                for index in 0..count {
                    let off = (index as f32 - (count - 1) as f32 / 2.0) * (long / count as f32);
                    let scale = long / count as f32 / 8.5;
                    self.solid(d, ("locker", "locker_dark"), place(5.0 * scale, off), quarter, scale);
                }
            }
            What::Suits => {
                let scale = (long / 14.0).min(1.0);
                self.solids(d, [("in_suits", "in_suits_dark"), ("in_suits_2", "in_suits_2_dark")], place(6.0, 0.0), quarter, scale);
            }
            What::Rig => {
                // It stands in the corner and looks to the room's middle: from
                // where one stands who is fitted, back.
                let to = middle - own;
                let feet = middle - to * (RIG_FEET / to.x.abs().max(1.0));
                for solid in [("in_rig", "in_rig_dark"), ("in_rig_2", "in_rig_2_dark"), ("in_rig_ring", "in_rig_ring_dark")] {
                    self.solid(d, solid, feet.at_height(low.z), trig::atan2(to.y, to.x) / FRAC_PI_2, 1.0);
                }
            }
            What::Bunk => {
                // A corner of a base holds a small one.
                let scale = (long / 28.0).max(0.62);
                self.solids(d, [("in_bunk", "in_bunk_dark"), ("in_bunk_2", "in_bunk_2_dark")], place(10.0 * scale, 0.0), quarter, scale);
            }
            What::Medbay => {
                self.solids(d, [("in_medbay", "in_medbay_dark"), ("in_medbay_2", "in_medbay_2_dark")], place(10.0, 0.0), quarter, (long / 28.0).min(1.0));
            }
            What::Core => {
                let own = own.at_height(low.z);
                self.solids(d, [("in_core", "in_core_dark"), ("in_core_2", "in_core_2_dark")], own, 0.0, 1.0);
                let half = |r: f32, z: f32| vec3(r, r, z);
                let mid = own + vec3(0.0, 0.0, 11.0);
                let (low, high) = (mid - half(3.4, 8.0), mid + half(3.4, 8.0));
                if self.lit {
                    self.lamp(d, low, high, skin.lamp);
                } else {
                    self.cuboid(d, low, high, skin.dark);
                }
                if self.lit {
                    let rise = (self.tick / 3 % 48) as f32 / 48.0 * 13.0;
                    let ring = own + vec3(0.0, 0.0, 4.4 + rise);
                    self.cuboid(d, ring - half(4.0, 0.7), ring + half(4.0, 0.7), skin.trim);
                }
            }
            What::Engine => {
                self.solids(d, [("in_engine", "in_engine_dark"), ("in_engine_2", "in_engine_2_dark")], place(14.0, 0.0), quarter, 1.0);
                for index in 0..5 {
                    let beat = self.tick.wrapping_add(index * 9) / 6 % 4;
                    let lift = if self.lit { beat as f32 * 0.4 } else { 0.0 };
                    let at = place(14.8, index as f32 * 7.5 - 15.0) + vec3(0.0, 0.0, 13.4);
                    let half = vec3(1.6, 1.6, 0.0);
                    self.cuboid(d, at - half, at + half + vec3(0.0, 0.0, 1.0 + lift), skin.trim);
                }
            }
            What::Pump => {
                self.solid(d, ("in_pump", "in_pump_dark"), place(12.0, 0.0), quarter, 1.0);
            }
            What::Crates => {
                const KINDS: [(&str, &str); 3] = [
                    ("crate_a", "crate_a_dark"),
                    ("crate_b", "crate_b_dark"),
                    ("crate_c", "crate_c_dark"),
                ];
                // Two rows on the floor, and some on top of those by the wall.
                let across = (long / 9.0).max(1.0) as i32;
                for index in 0..across {
                    let off = (index as f32 - (across - 1) as f32 / 2.0) * 9.0;
                    for row in 0..3 {
                        let kind = KINDS[(index * 2 + row) as usize % 3];
                        let at = match row {
                            0 => place(7.4, off),
                            1 => place(7.4, off) + (front * 7.8).at_height(0.0),
                            _ if index % 2 == 0 => place(7.4, off + 0.6) + vec3(0.0, 0.0, 6.6),
                            _ => continue,
                        };
                        self.solid(d, kind, at, quarter - 1.0, 1.12);
                    }
                }
            }
            What::Nook(nook) => {
                let to = middle - own;
                self.solid(d, nook.solid(), own.at_height(low.z), trig::atan2(to.y, to.x) / FRAC_PI_2, 1.0);
            }
            What::Cradle => {
                // A round hatch in the floor it goes out by, two arms that hold it by the
                // shoulders, and the rail they hang from at its back.
                let skin = &self.skin;
                let at = own.at_height(low.z);
                for (half, high, color) in [(7.2, 0.5, skin.trim), (6.4, 0.7, skin.dark)] {
                    self.cuboid(d, at - vec3(half, half, 0.0), at + vec3(half, half, high), color);
                }
                let back = (own - front * (thick / 2.0 - 1.2)).at_height(low.z);
                for side in [-1.0, 1.0] {
                    let post = back + (aside * (side * 6.4)).at_height(0.0);
                    self.cuboid(d, post - vec3(0.8, 0.8, 0.0), post + vec3(0.8, 0.8, 20.0), skin.steel);
                    let hold = post + (front * 5.2).at_height(17.2);
                    let (from, to) = (post + vec3(0.0, 0.0, 16.6), hold);
                    let (low, high) = (vec3(from.x.min(to.x), from.y.min(to.y), 0.0), vec3(from.x.max(to.x), from.y.max(to.y), 0.0));
                    self.cuboid(d, vec3(low.x - 0.5, low.y - 0.5, from.z), vec3(high.x + 0.5, high.y + 0.5, to.z), skin.trim);
                }
                let (a, b) = (back - (aside * 7.2).at_height(0.0), back + (aside * 7.2).at_height(0.0));
                let (low, high) = (vec3(a.x.min(b.x), a.y.min(b.y), 0.0), vec3(a.x.max(b.x), a.y.max(b.y), 0.0));
                self.cuboid(d, vec3(low.x - 0.6, low.y - 0.6, at.z + 19.0), vec3(high.x + 0.6, high.y + 0.6, at.z + 20.6), skin.steel);
            }
            // Its ladder is what stands there, and one climbs it from the room's middle.
            What::TopHatch => self.solids(d, [("in_hatch", "in_hatch_dark"), ("in_hatch_2", "in_hatch_2_dark")], own.at_height(low.z), 0.0, 1.0),
            What::Pool => {
                // A lip round the water, and the water a little under it.
                let lip = 1.2;
                for (from, to) in [
                    (vec2(low.x - lip, low.y - lip), vec2(high.x + lip, low.y)),
                    (vec2(low.x - lip, high.y), vec2(high.x + lip, high.y + lip)),
                    (vec2(low.x - lip, low.y), vec2(low.x, high.y)),
                    (vec2(high.x, low.y), vec2(high.x + lip, high.y)),
                ] {
                    self.cuboid(d, from.at_height(low.z + 0.02), to.at_height(low.z + 1.2), skin.trim);
                }
            }
        }
    }
}
