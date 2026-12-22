//! How the inside of a craft or a base is drawn: walls with their doors and
//! windows cut out, floors and ceilings, worked from its [`Deck`], and what
//! stands in the rooms.
//!
//! Only the rooms that can be seen are drawn: the one the eye is in and those
//! up to two open doors away. The hull's outside is not drawn from inside, so
//! the sea shows through the windows, which are holes in the walls.

use engine::prelude::*;

use super::deck::{DIVER_EYE, DOOR_HIGH, DOOR_WIDE, Deck, Door, Frame, Shut, Through, is_shut};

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
    /// The power room's column.
    Core,
    Engine,
    Pump,
    Crates,
    Suits,
    /// Water, open to the sea below.
    Pool,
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
    /// Whether there is power for the lamps.
    pub lit: bool,
    pub skin: Skin,
    pub tag: u32,
    pub tick: u32,
}

/// A hole in a wall: from where to where along it, and in height.
type Hole = ((f32, f32), (f32, f32));

impl Inside<'_> {
    /// A box by its least and most corner in the craft's own frame.
    fn cuboid(&self, d: &mut DrawList, low: Vec3, high: Vec3, color: Color) {
        let size = high - low;
        if size.x <= 0.01 || size.y <= 0.01 || size.z <= 0.01 {
            return;
        }
        d.block(self.frame.to_world(low + size * 0.5), size, color)
            .turn(self.frame.heading)
            .no_shadow()
            .tag("inside", self.tag);
    }

    /// The rooms to draw from an eye in `room`.
    fn seen(&self, room: usize) -> Vec<usize> {
        let mut rooms = vec![room];
        let mut from = 0;
        for _ in 0..2 {
            let to = rooms.len();
            for at in from..to {
                for (index, door) in self.deck.doors.iter().enumerate() {
                    let (a, b) = door.rooms;
                    let other = if a == rooms[at] {
                        b
                    } else if b == rooms[at] {
                        a
                    } else {
                        continue;
                    };
                    if !is_shut(self.shut, index) && !rooms.contains(&other) {
                        rooms.push(other);
                    }
                }
            }
            from = to;
        }
        rooms
    }

    /// The inside as it is seen by an eye at `eye`, in the craft's own frame.
    pub fn draw(&self, d: &mut DrawList, eye: Vec3) {
        let feet = eye - vec3(0.0, 0.0, DIVER_EYE);
        let mut rooms = match self.deck.room_at(eye).or_else(|| self.deck.room_of(feet)) {
            Some(room) => self.seen(room),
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
                .collect(),
        };
        rooms.sort_unstable();
        for &room in &rooms {
            self.draw_room(d, room);
        }
        for (index, door) in self.deck.doors.iter().enumerate() {
            if rooms.contains(&door.rooms.0) || rooms.contains(&door.rooms.1) {
                self.draw_door(d, door, is_shut(self.shut, index));
            }
        }
        for ladder in self.deck.ladders {
            for (room, up) in [(ladder.rooms.0, true), (ladder.rooms.1, false)] {
                if rooms.contains(&room) {
                    self.draw_ladder(d, ladder.at, room, up);
                }
            }
        }
        for (index, stand) in self.deck.stands.iter().enumerate() {
            if rooms.contains(&stand.room)
                && let Some(what) = self.whats.get(index)
            {
                let floor = self.deck.rooms[stand.room].floor;
                let low = vec3(stand.x.0, stand.y.0, floor);
                let high = vec3(stand.x.1, stand.y.1, floor);
                self.draw_stand(d, *what, stand.room, low, high);
            }
        }
    }

    fn draw_room(&self, d: &mut DrawList, index: usize) {
        let room = &self.deck.rooms[index];
        let (low, high) = (
            vec3(room.x.0, room.y.0, room.floor),
            vec3(room.x.1, room.y.1, room.ceiling),
        );
        let skin = &self.skin;
        // The floor in strips round a pool, or whole.
        let pool = (self.deck.stands.iter().enumerate())
            .find(|(at, stand)| stand.room == index && self.whats.get(*at) == Some(&What::Pool))
            .map(|(_, stand)| (stand.x, stand.y));
        let under = low.z - THICK;
        match pool {
            Some((x, y)) => {
                for (from, to) in [
                    (vec2(low.x, low.y), vec2(x.0, high.y)),
                    (vec2(x.1, low.y), vec2(high.x, high.y)),
                    (vec2(x.0, low.y), vec2(x.1, y.0)),
                    (vec2(x.0, y.1), vec2(x.1, high.y)),
                ] {
                    self.cuboid(d, from.at_height(under), to.at_height(low.z), skin.floor);
                }
            }
            None => self.cuboid(
                d,
                vec3(low.x, low.y, under),
                vec3(high.x, high.y, low.z),
                skin.floor,
            ),
        }
        // Plates' seams across the floor, which give a walk its speed.
        let mut x = (low.x / 16.0).ceil() * 16.0;
        while x < high.x - 1.0 && pool.is_none() {
            self.cuboid(
                d,
                vec3(x - 0.3, low.y, low.z),
                vec3(x + 0.3, high.y, low.z + 0.08),
                skin.dark,
            );
            x += 16.0;
        }
        self.cuboid(
            d,
            vec3(low.x, low.y, high.z),
            vec3(high.x, high.y, high.z + THICK),
            skin.steel,
        );
        // Lamps along the ceiling: two long ones, red with no power.
        let mid = (low.y + high.y) / 2.0;
        let (long, wide) = (high.x - low.x, high.y - low.y);
        for side in [-0.27, 0.27] {
            let y = mid + wide * side;
            self.cuboid(
                d,
                vec3(low.x + long * 0.15, y - 1.2, high.z - 0.6),
                vec3(high.x - long * 0.15, y + 1.2, high.z),
                skin.lamp,
            );
        }
        for side in [Side::Fore, Side::Aft, Side::Left, Side::Right] {
            self.draw_wall(d, index, side);
        }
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
        let skin = &self.skin;
        let (floor, ceiling) = (room.floor, room.ceiling);
        let mut from = run.0;
        for (along, z) in &holes {
            part((from, along.0), (floor, ceiling), 0.0, THICK, skin.wall);
            part(*along, (floor, z.0), 0.0, THICK, skin.wall);
            part(*along, (z.1, ceiling), 0.0, THICK, skin.wall);
            // Its frame stands a little into the room.
            let rim = if z.0 > floor + 0.1 { skin.dark } else { skin.trim };
            part((along.0 - 1.0, along.0), (z.0, z.1 + 1.0), -0.5, THICK, rim);
            part((along.1, along.1 + 1.0), (z.0, z.1 + 1.0), -0.5, THICK, rim);
            part(*along, (z.1, z.1 + 1.0), -0.5, THICK, rim);
            if z.0 > floor + 0.1 {
                part((along.0 - 1.0, along.1 + 1.0), (z.0 - 1.0, z.0), -0.5, THICK, rim);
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
        // A band of the craft's paint at the height of a hand, and a skirting,
        // between the holes that cut them.
        for (z, color) in [((floor + 5.6, floor + 7.0), skin.trim), ((floor, floor + 1.2), skin.dark)] {
            let mut from = run.0;
            for (along, hole) in holes.iter().filter(|(_, hole)| hole.0 < z.1) {
                let _ = hole;
                part((from, along.0 - 1.0), z, -0.15, 0.0, color);
                from = along.1 + 1.0;
            }
            part((from, run.1), z, -0.15, 0.0, color);
        }
    }

    /// The lining of a door between two rooms, and its leaf when it is shut.
    fn draw_door(&self, d: &mut DrawList, door: &Door, shut: bool) {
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
            high.at_height(floor + 0.1),
            if door.thick > 3.0 { self.skin.floor } else { self.skin.trim },
        );
        // A long way through is a passage: walls with a rail and glass over
        // it, and a ceiling with a lamp.
        if door.thick > 3.0 {
            let long = door.thick - THICK;
            for side in [-1.0, 1.0] {
                let mut plate = |from: f32, to: f32, z: (f32, f32), color: Color| {
                    let (a, b) = (side * half, side * (half + 1.4));
                    let low = door.at + sized(from, a.min(b));
                    let high = door.at + sized(to, a.max(b));
                    self.cuboid(d, low.at_height(floor + z.0), high.at_height(floor + z.1), color);
                };
                plate(-long, long, (-THICK, 6.0), self.skin.wall);
                plate(-long, long, (6.0, 7.0), self.skin.trim);
                plate(-long, long, (15.0, DOOR_HIGH + THICK), self.skin.wall);
                let posts = (long / 8.0).ceil().max(1.0) as i32;
                for post in 0..=posts {
                    let at = -long + (long * 2.0 - 1.4) * post as f32 / posts as f32;
                    plate(at, at + 1.4, (7.0, 15.0), self.skin.wall);
                }
            }
            let (low, high) = (door.at - sized(long, half), door.at + sized(long, half));
            let top = floor + DOOR_HIGH;
            self.cuboid(d, low.at_height(top), high.at_height(top + THICK), self.skin.steel);
            let (low, high) = (door.at - sized(long * 0.7, 0.9), door.at + sized(long * 0.7, 0.9));
            self.cuboid(d, low.at_height(top - 0.4), high.at_height(top), self.skin.lamp);
        }
        if shut {
            let (low, high) = (door.at - sized(0.8, half), door.at + sized(0.8, half));
            self.cuboid(d, low.at_height(floor), high.at_height(floor + DOOR_HIGH), self.skin.steel);
            let (low, high) = (door.at - sized(1.0, 1.6), door.at + sized(1.0, 1.6));
            self.cuboid(d, low.at_height(floor + 7.0), high.at_height(floor + 10.0), self.skin.trim);
        }
    }

    fn draw_ladder(&self, d: &mut DrawList, at: Vec2, room: usize, up: bool) {
        let room = &self.deck.rooms[room];
        let (floor, steel) = (room.floor, self.skin.steel);
        // A plate on the floor or the ceiling where the way goes on.
        let plate = if up { room.ceiling - 0.4 } else { floor };
        self.cuboid(
            d,
            vec3(at.x - 4.5, at.y - 4.5, plate),
            vec3(at.x + 4.5, at.y + 4.5, plate + 0.4),
            self.skin.trim,
        );
        self.cuboid(
            d,
            vec3(at.x - 3.6, at.y - 3.6, plate - 0.05),
            vec3(at.x + 3.6, at.y + 3.6, plate + 0.45),
            self.skin.dark,
        );
        let top = if up { room.ceiling } else { floor + 9.0 };
        for side in [-2.2, 2.2] {
            self.cuboid(
                d,
                vec3(at.x + side - 0.3, at.y - 3.6, floor),
                vec3(at.x + side + 0.3, at.y - 3.0, top),
                steel,
            );
        }
        let mut z = floor + 2.0;
        while z < top - 0.5 {
            self.cuboid(
                d,
                vec3(at.x - 2.2, at.y - 3.5, z),
                vec3(at.x + 2.2, at.y - 3.1, z + 0.4),
                steel,
            );
            z += 3.0;
        }
    }

    /// What stands in a room, from the box of floor it takes.
    fn draw_stand(&self, d: &mut DrawList, what: What, room: usize, low: Vec3, high: Vec3) {
        let skin = &self.skin;
        let up = |z: f32| vec3(0.0, 0.0, z);
        let screen = if self.lit { skin.screen } else { skin.dark };
        let blink = |every: u32| self.lit && (self.tick / every).is_multiple_of(2);
        let (wide, deep) = (high.x - low.x, high.y - low.y);
        // Which way the room's middle is, for what has a front.
        let middle = self.deck.rooms[room].middle().ground();
        let own = vec2((low.x + high.x) / 2.0, (low.y + high.y) / 2.0);
        match what {
            What::Console => {
                self.cuboid(d, low, high + up(7.0), skin.steel);
                self.cuboid(d, low - vec3(0.4, 0.4, -7.0), high + vec3(0.4, 0.4, 7.8), skin.dark);
                // Its screens stand at the back: by the wall it is against.
                let along_x = wide > deep;
                let screens = 3;
                for index in 0..screens {
                    let (a, b) = (
                        (index as f32 + 0.12) / screens as f32,
                        (index as f32 + 0.88) / screens as f32,
                    );
                    let lamp = if index == 1 { screen } else { skin.trim };
                    let (from, to) = if along_x {
                        let y = if own.y > middle.y { high.y - 1.4 } else { low.y + 0.4 };
                        (vec2(low.x + wide * a, y), vec2(low.x + wide * b, y + 1.0))
                    } else {
                        let x = if own.x > middle.x { high.x - 2.4 } else { low.x + 1.4 };
                        (vec2(x, low.y + deep * a), vec2(x + 1.0, low.y + deep * b))
                    };
                    // At the helm they lie low, under the window.
                    let tall = if along_x { 13.0 } else { 9.2 };
                    self.cuboid(d, from.at_height(low.z + 7.8), to.at_height(low.z + tall), lamp);
                }
            }
            What::Chart => {
                self.cuboid(d, low + vec3(3.0, 3.0, 0.0), high + vec3(-3.0, -3.0, 5.0), skin.dark);
                self.cuboid(d, low + up(5.0), high + up(7.0), skin.steel);
                self.cuboid(d, low + vec3(1.2, 1.2, 7.0), high + vec3(-1.2, -1.2, 7.3), screen);
                // Contour lines, and a mark that goes round.
                for ring in 1..4 {
                    let r = ring as f32 * 1.8;
                    let at = own.at_height(low.z + 7.3);
                    self.cuboid(d, at - vec3(r, 0.2, 0.0), at + vec3(r, 0.2, 0.12), skin.dark);
                    self.cuboid(d, at - vec3(0.2, r, 0.0), at + vec3(0.2, r, 0.12), skin.dark);
                }
                if self.lit {
                    let (sin, cos) = trig::sin_cos(self.tick as f32 * 0.05);
                    let at = (own + vec2(cos, sin) * 4.5).at_height(low.z + 7.3);
                    self.cuboid(d, at - vec3(0.6, 0.6, 0.0), at + vec3(0.6, 0.6, 1.2), skin.trim);
                }
            }
            What::Bench => {
                self.cuboid(d, low + up(6.0), high + up(7.6), skin.trim);
                for x in [low.x, high.x - 2.0] {
                    self.cuboid(d, vec3(x, low.y, low.z), vec3(x + 2.0, high.y, low.z + 6.0), skin.dark);
                }
                let arm = low.x + wide * 0.65;
                self.cuboid(d, vec3(arm, low.y + 3.0, low.z + 7.6), vec3(arm + 1.2, low.y + 4.2, low.z + 13.0), skin.steel);
                self.cuboid(d, vec3(arm - 5.0, low.y + 3.0, low.z + 12.0), vec3(arm + 1.2, low.y + 4.2, low.z + 13.0), skin.steel);
                self.cuboid(d, vec3(low.x + 4.0, low.y + 1.5, low.z + 7.6), vec3(low.x + 9.0, low.y + 4.5, low.z + 9.6), skin.steel);
                if blink(20) {
                    self.cuboid(d, vec3(arm - 5.0, low.y + 3.2, low.z + 11.2), vec3(arm - 4.2, low.y + 4.0, low.z + 12.0), skin.lamp);
                }
            }
            What::Locker | What::Suits => {
                let doors = (wide / 4.0).max(1.0) as i32;
                for index in 0..doors {
                    let x = low.x + wide * index as f32 / doors as f32;
                    let to = low.x + wide * (index + 1) as f32 / doors as f32 - 0.4;
                    let color = if what == What::Suits && index % 2 == 1 { skin.trim } else { skin.steel };
                    self.cuboid(d, vec3(x, low.y, low.z), vec3(to, high.y, low.z + 16.0), color);
                    let front = if own.y > middle.y { low.y } else { high.y };
                    self.cuboid(d, vec3(to - 1.0, front - 0.3, low.z + 7.0), vec3(to - 0.5, front + 0.3, low.z + 9.5), skin.dark);
                }
            }
            What::Bunk => {
                for z in [3.0, 12.0] {
                    self.cuboid(d, low + up(z), high + up(z + 1.0), skin.dark);
                    self.cuboid(d, low + vec3(0.6, 0.8, z + 1.0), high + vec3(-0.6, -0.8, z + 2.6), skin.trim);
                    self.cuboid(d, low + vec3(1.0, 1.4, z + 2.6), vec3(low.x + 5.0, high.y - 1.4, low.z + z + 3.6), skin.wall);
                }
                for x in [low.x, high.x - 0.8] {
                    self.cuboid(d, vec3(x, high.y - 0.8, low.z), vec3(x + 0.8, high.y, low.z + 18.0), skin.steel);
                }
            }
            What::Core => {
                self.cuboid(d, low, high + up(3.0), skin.dark);
                self.cuboid(d, low + vec3(0.0, 0.0, 19.0), high + up(22.0), skin.dark);
                let glow = if self.lit { skin.lamp } else { skin.dark };
                self.cuboid(d, low + vec3(4.0, 4.0, 3.0), high + vec3(-4.0, -4.0, 19.0), glow);
                let ring = (self.tick / 3 % 48) as f32 / 48.0 * 14.0;
                self.cuboid(d, low + vec3(3.0, 3.0, 3.5 + ring), high + vec3(-3.0, -3.0, 5.0 + ring), skin.trim);
                for (x, y) in [(low.x, low.y), (high.x - 2.0, low.y), (low.x, high.y - 2.0), (high.x - 2.0, high.y - 2.0)] {
                    self.cuboid(d, vec3(x, y, low.z + 3.0), vec3(x + 2.0, y + 2.0, low.z + 19.0), skin.steel);
                }
            }
            What::Engine => {
                self.cuboid(d, low, high + up(4.0), skin.dark);
                self.cuboid(d, low + vec3(2.0, 1.5, 4.0), high + vec3(-2.0, -1.5, 14.0), skin.steel);
                for index in 0..5 {
                    let x = low.x + 5.0 + index as f32 * (wide - 14.0) / 4.0;
                    let beat = self.tick.wrapping_add(index * 9) / 6 % 4;
                    let lift = if self.lit { beat as f32 * 0.4 } else { 0.0 };
                    self.cuboid(d, vec3(x, low.y + 3.5, low.z + 14.0), vec3(x + 4.0, high.y - 3.5, low.z + 16.0 + lift), skin.trim);
                }
            }
            What::Pump => {
                self.cuboid(d, low, high + up(6.0), skin.dark);
                self.cuboid(d, low + vec3(2.0, 3.0, 6.0), high + vec3(-2.0, -3.0, 11.0), skin.trim);
                self.cuboid(d, vec3(own.x - 1.2, own.y - 1.2, low.z + 11.0), vec3(own.x + 1.2, own.y + 1.2, low.z + 22.0), skin.steel);
            }
            What::Crates => {
                let across = (wide / 9.0).max(1.0) as i32;
                for index in 0..across {
                    let x = low.x + wide * index as f32 / across as f32;
                    let to = low.x + wide * (index + 1) as f32 / across as f32 - 0.8;
                    let tall = 7.0 + (index * 5 % 7) as f32;
                    let color = if index % 2 == 0 { skin.steel } else { skin.trim };
                    self.cuboid(d, vec3(x, low.y + 1.0, low.z), vec3(to, high.y - 1.0, low.z + tall), color);
                    self.cuboid(d, vec3(x - 0.1, own.y - 0.8, low.z), vec3(to + 0.1, own.y + 0.8, low.z + tall + 0.1), skin.dark);
                }
            }
            What::Pool => {
                // A lip round the water, and the water a little under it.
                let lip = 1.2;
                for (from, to) in [
                    (vec2(low.x - lip, low.y - lip), vec2(high.x + lip, low.y)),
                    (vec2(low.x - lip, high.y), vec2(high.x + lip, high.y + lip)),
                    (vec2(low.x - lip, low.y), vec2(low.x, high.y)),
                    (vec2(high.x, low.y), vec2(high.x + lip, high.y)),
                ] {
                    self.cuboid(d, from.at_height(low.z - 3.0), to.at_height(low.z + 1.2), skin.trim);
                }
            }
        }
    }
}
