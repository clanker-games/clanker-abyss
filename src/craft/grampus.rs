//! The GRAMPUS, the large sub: 360 units long and 72 across, two decks of
//! rooms, a helm in the bow, a pool to dive from and a bay in the belly for a
//! small sub. Its plan is here; how it is drawn is in [`super::draw`].
//!
//! ```text
//! upper   ENGINE | POWER | WORKSHOP | COMMAND | HELM >
//! lower   PUMPS  | HOLD  |   BAY    |  DIVE   |
//! ```

use std::f32::consts::FRAC_PI_2;

use engine::prelude::*;

use super::deck::{Deck, Door, Ladder, Room, Stand, Through};
use super::station::{Post, Station};

pub const LONG: f32 = 360.0;
/// Half its breadth, and half its height.
pub const HALF: f32 = 36.0;

/// The floors of its two decks, and how high a deck is.
pub const UPPER: f32 = 2.0;
pub const LOWER: f32 = -24.0;
pub const HIGH: f32 = 22.0;

pub const HELM: usize = 0;
pub const COMMAND: usize = 1;
pub const WORKSHOP: usize = 2;
pub const POWER: usize = 3;
pub const ENGINE: usize = 4;
pub const DIVE: usize = 5;
pub const BAY: usize = 6;
pub const HOLD: usize = 7;
pub const PUMPS: usize = 8;

const fn room(title: &'static str, x: (f32, f32), half: f32, floor: f32) -> Room {
    Room {
        title,
        x,
        y: (-half, half),
        floor,
        ceiling: floor + HIGH,
    }
}

pub const ROOMS: [Room; 9] = [
    room("HELM", (116.0, 156.0), 18.0, UPPER),
    room("COMMAND", (52.0, 112.0), 26.0, UPPER),
    room("WORKSHOP", (-16.0, 48.0), 26.0, UPPER),
    room("POWER", (-76.0, -20.0), 26.0, UPPER),
    room("ENGINE", (-140.0, -80.0), 26.0, UPPER),
    room("DIVE ROOM", (64.0, 112.0), 26.0, LOWER),
    room("BAY", (-28.0, 60.0), 26.0, LOWER),
    room("HOLD", (-96.0, -32.0), 26.0, LOWER),
    room("PUMPS", (-140.0, -100.0), 26.0, LOWER),
];

const fn door(x: f32, rooms: (usize, usize)) -> Door {
    Door {
        at: vec2(x, 0.0),
        through: Through::X,
        thick: 2.0,
        rooms,
    }
}

pub const DOORS: [Door; 7] = [
    door(114.0, (HELM, COMMAND)),
    door(50.0, (COMMAND, WORKSHOP)),
    door(-18.0, (WORKSHOP, POWER)),
    door(-78.0, (POWER, ENGINE)),
    door(62.0, (DIVE, BAY)),
    door(-30.0, (BAY, HOLD)),
    door(-98.0, (HOLD, PUMPS)),
];

pub const LADDERS: [Ladder; 3] = [
    Ladder { at: vec2(104.0, -18.0), rooms: (DIVE, COMMAND) },
    Ladder { at: vec2(40.0, -20.0), rooms: (BAY, WORKSHOP) },
    Ladder { at: vec2(-120.0, 0.0), rooms: (PUMPS, ENGINE) },
];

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

const fn stand(room: usize, x: (f32, f32), y: (f32, f32)) -> Stand {
    Stand { room, x, y }
}

/// Everything that stands aboard, each with what it is by the same place in
/// [`WHATS`]. The bay's pool is the last, there only with a docking bay.
pub const STANDS: [Stand; 18] = [
    stand(HELM, (150.0, 156.0), (-10.0, 10.0)),
    stand(COMMAND, (76.0, 92.0), (-8.0, 8.0)),
    stand(COMMAND, (60.0, 72.0), (20.0, 26.0)),
    stand(COMMAND, (60.0, 72.0), (-26.0, -20.0)),
    stand(WORKSHOP, (10.0, 34.0), (20.0, 26.0)),
    stand(WORKSHOP, (-12.0, 0.0), (20.0, 26.0)),
    stand(WORKSHOP, (-14.0, 14.0), (-26.0, -16.0)),
    stand(POWER, (-56.0, -40.0), (-8.0, 8.0)),
    stand(POWER, (-34.0, -24.0), (20.0, 26.0)),
    stand(ENGINE, (-134.0, -90.0), (-24.0, -10.0)),
    stand(ENGINE, (-134.0, -90.0), (10.0, 24.0)),
    stand(DIVE, (74.0, 94.0), (6.0, 22.0)),
    stand(DIVE, (70.0, 84.0), (-26.0, -20.0)),
    stand(HOLD, (-88.0, -70.0), (10.0, 26.0)),
    stand(HOLD, (-60.0, -40.0), (10.0, 26.0)),
    stand(PUMPS, (-136.0, -124.0), (-26.0, -10.0)),
    stand(PUMPS, (-136.0, -124.0), (10.0, 26.0)),
    stand(BAY, (-14.0, 42.0), (-14.0, 14.0)),
];

pub const WHATS: [What; 18] = [
    What::Console,
    What::Chart,
    What::Console,
    What::Console,
    What::Bench,
    What::Locker,
    What::Bunk,
    What::Core,
    What::Console,
    What::Engine,
    What::Engine,
    What::Pool,
    What::Suits,
    What::Crates,
    What::Crates,
    What::Pump,
    What::Pump,
    What::Pool,
];

/// The deck with a docking bay's pool in the belly, and with a floor there.
pub const WITH_BAY: Deck<'static> = Deck {
    rooms: &ROOMS,
    doors: &DOORS,
    ladders: &LADDERS,
    stands: &STANDS,
};
pub const NO_BAY: Deck<'static> = Deck {
    stands: STANDS.split_at(STANDS.len() - 1).0,
    ..WITH_BAY
};

pub const fn deck(bay: bool) -> Deck<'static> {
    if bay { WITH_BAY } else { NO_BAY }
}

const fn station(post: Post, x: f32, y: f32, floor: f32, facing: f32) -> Station {
    Station {
        post,
        feet: vec3(x, y, floor),
        facing,
    }
}

/// Every station. Those of a fitting, the medbay and the bay, are there only
/// with it: see `fit::Fitting`.
pub const STATIONS: [Station; 11] = [
    station(Post::Helm, 145.0, 0.0, UPPER, 0.0),
    station(Post::Guns, 66.0, 16.0, UPPER, FRAC_PI_2),
    station(Post::Refit, 66.0, -16.0, UPPER, -FRAC_PI_2),
    station(Post::Bench, 22.0, 16.0, UPPER, FRAC_PI_2),
    station(Post::Stores, -6.0, 16.0, UPPER, FRAC_PI_2),
    station(Post::Medbay, 0.0, -12.0, UPPER, -FRAC_PI_2),
    station(Post::Damage, -29.0, 16.0, UPPER, FRAC_PI_2),
    station(Post::Hatch, 84.0, 1.0, LOWER, FRAC_PI_2),
    station(Post::Suits, 77.0, -16.0, LOWER, -FRAC_PI_2),
    station(Post::Bay, 14.0, -20.0, LOWER, FRAC_PI_2),
    station(Post::Stores, -50.0, 6.0, LOWER, FRAC_PI_2),
];

/// Where a diver comes out under the hull by the dive room's pool, and takes
/// hold of it from the water.
pub const HATCH_OUT: Vec3 = vec3(84.0, 14.0, -46.0);

/// Where a sub in the bay hangs, and where it is let go under the hull.
pub const BAY_HANG: Vec3 = vec3(14.0, 0.0, -26.0);
pub const BAY_DROP: Vec3 = vec3(14.0, 0.0, -56.0);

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

/// A wall of a room, by the way out through it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Fore,
    Aft,
    Left,
    Right,
}

const fn window(room: usize, side: Side, along: (f32, f32), z: (f32, f32)) -> Window {
    Window { room, side, along, z }
}

pub const WINDOWS: [Window; 11] = [
    window(HELM, Side::Fore, (-15.0, 15.0), (UPPER + 7.0, UPPER + 20.0)),
    window(HELM, Side::Left, (124.0, 148.0), (UPPER + 8.0, UPPER + 19.0)),
    window(HELM, Side::Right, (124.0, 148.0), (UPPER + 8.0, UPPER + 19.0)),
    window(COMMAND, Side::Left, (80.0, 96.0), (UPPER + 9.0, UPPER + 17.0)),
    window(COMMAND, Side::Right, (80.0, 104.0), (UPPER + 9.0, UPPER + 17.0)),
    window(WORKSHOP, Side::Left, (20.0, 34.0), (UPPER + 9.0, UPPER + 17.0)),
    window(WORKSHOP, Side::Right, (12.0, 32.0), (UPPER + 11.0, UPPER + 18.0)),
    window(DIVE, Side::Right, (96.0, 108.0), (LOWER + 8.0, LOWER + 17.0)),
    window(BAY, Side::Left, (-6.0, 24.0), (LOWER + 9.0, LOWER + 17.0)),
    window(BAY, Side::Right, (-6.0, 24.0), (LOWER + 9.0, LOWER + 17.0)),
    window(HOLD, Side::Left, (-72.0, -56.0), (LOWER + 9.0, LOWER + 16.0)),
];

/// The balls the hull is to the floor and the rocks, from stern to bow: how
/// far along, and how wide.
pub const BALLS: [(f32, f32); 7] = [
    (-150.0, 24.0),
    (-108.0, 34.0),
    (-56.0, 36.0),
    (0.0, 36.0),
    (56.0, 36.0),
    (108.0, 34.0),
    (152.0, 26.0),
];
