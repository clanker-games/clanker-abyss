//! What makes the rooms of a craft or a base lived in: what hangs on their
//! walls, what stands in a base room's empty corners, and the tones of their
//! floors, walls and lamps. A room has its [`Theme`] by what it is for, and
//! which things of the theme it has, and where, by its own place, so two
//! rooms of a kind are not the same. None of it is state.

use engine::prelude::*;

use super::deck::{Deck, Room};
use super::interior::{Side, Skin, What};
use crate::heights::mixed;
use crate::surface::mix;

/// What a room is for, as its looks have it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    /// A room with nothing set in it: a place to sit.
    Lounge,
    Sleep,
    Garden,
    Command,
    Work,
    Power,
    Store,
    Dive,
    /// A shaft, a tube: hardly a room.
    Way,
}

/// A thing that hangs on a wall: its solid, the solid's dark twin and how
/// much of the wall it takes.
type Hung = (&'static str, &'static str, f32);

macro_rules! hung {
    ($($name:literal $wide:literal),*) => { &[$(($name, concat!($name, "_dark"), $wide)),*] };
}

/// The lamp between any two things on a wall.
const LAMP: Hung = ("hang_lamp", "hang_lamp_dark", 4.0);

/// The fire bottle: a room has one at most.
const BOTTLE: &str = "hang_bottle";

impl Theme {
    pub fn of(room: &Room, whats: &[What]) -> Theme {
        match room.title {
            "DOME" => Theme::Garden,
            "DOCK POOL" | "DIVE ROOM" | "BAY" | "SUIT BAY" => Theme::Dive,
            "HELM" | "COMMAND" => Theme::Command,
            "POWER" | "ENGINE" | "PUMPS" => Theme::Power,
            "HOLD" => Theme::Store,
            "TUBE" | "SHAFT" => Theme::Way,
            _ if whats.contains(&What::Bench) => Theme::Work,
            _ if whats.contains(&What::Console) => Theme::Power,
            _ if whats.contains(&What::Bunk) => Theme::Sleep,
            _ if whats.contains(&What::Locker) => Theme::Store,
            _ => Theme::Lounge,
        }
    }

    /// Whether it is a room to live in: wood, cream walls and a rug.
    pub const fn homely(self) -> bool {
        matches!(self, Theme::Lounge | Theme::Sleep | Theme::Garden)
    }

    const fn hangs(self) -> &'static [Hung] {
        match self {
            Theme::Lounge => hung!("hang_books" 11.0, "hang_print" 8.0, "hang_fern" 8.0, "hang_map" 14.0, "hang_jars" 11.0, "hang_reef_print" 6.0, "hang_clock" 8.0),
            Theme::Sleep => hung!("hang_reef_print" 6.0, "hang_books" 11.0, "hang_fern" 8.0, "hang_print" 8.0, "hang_masks" 11.0, "hang_clock" 8.0),
            Theme::Garden => hung!("hang_fern" 8.0, "hang_jars" 11.0),
            Theme::Command => hung!("hang_map" 14.0, "hang_screen" 10.0, "hang_clock" 8.0, "hang_board" 11.0, "hang_bottle" 4.0),
            Theme::Work => hung!("hang_tools" 12.0, "hang_board" 11.0, "hang_panel" 7.0, "hang_screen" 10.0, "hang_bottle" 4.0, "hang_vent" 10.0),
            Theme::Power => hung!("hang_panel" 7.0, "hang_pipes" 9.0, "hang_vent" 10.0, "hang_screen" 10.0, "hang_bottle" 4.0, "hang_tools" 12.0),
            Theme::Store => hung!("hang_rack" 10.0, "hang_board" 11.0, "hang_vent" 10.0, "hang_masks" 11.0, "hang_bottle" 4.0, "hang_pipes" 9.0),
            Theme::Dive => hung!("hang_masks" 11.0, "hang_rack" 10.0, "hang_pipes" 9.0, "hang_map" 14.0, "hang_bottle" 4.0, "hang_board" 11.0, "hang_reef_print" 6.0, "hang_vent" 10.0, "hang_screen" 10.0),
            Theme::Way => hung!("hang_bottle" 4.0, "hang_reef_print" 6.0, "hang_panel" 7.0),
        }
    }

    /// What may stand in an empty corner of a base's room.
    const fn nooks(self) -> &'static [Nook] {
        match self {
            Theme::Lounge => &[Nook::Seat, Nook::Lamp, Nook::Palm, Nook::Tank, Nook::Seat, Nook::Plant],
            Theme::Sleep => &[Nook::Plant, Nook::Lamp, Nook::Seat],
            Theme::Garden => &[Nook::Palm, Nook::Seat, Nook::Tank, Nook::Plant],
            Theme::Work | Theme::Store => &[Nook::Crates, Nook::Barrels, Nook::Plant],
            Theme::Power => &[Nook::Barrels, Nook::Crates],
            Theme::Dive => &[Nook::Crates, Nook::Tank, Nook::Barrels],
            Theme::Command | Theme::Way => &[],
        }
    }

    /// The room's tones, from those of what it is part of.
    pub fn skin(self, skin: &Skin) -> Skin {
        const CREAM: Color = Color::hex(0xe8_d8_b4);
        const WOOD: Color = Color::hex(0x96_6c_42);
        const WARM: Color = Color::hex(0xff_ec_b8);
        const TILE: Color = Color::hex(0x2c_74_7c);
        let mut own = *skin;
        match self {
            Theme::Lounge | Theme::Sleep | Theme::Garden => {
                own.wall = mix(skin.wall, CREAM, 0.6);
                own.floor = WOOD;
                own.steel = mix(skin.steel, CREAM, 0.45);
                own.lamp = WARM;
            }
            Theme::Command => {
                own.wall = mix(skin.wall, CREAM, 0.3);
                own.lamp = WARM;
            }
            Theme::Dive => own.floor = mix(skin.floor, TILE, 0.5),
            Theme::Work | Theme::Store => own.lamp = mix(skin.lamp, WARM, 0.6),
            Theme::Power | Theme::Way => {}
        }
        own
    }
}

/// What stands in a corner no part is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nook {
    Plant,
    Palm,
    Tank,
    Barrels,
    Crates,
    Seat,
    Lamp,
}

impl Nook {
    /// Its solid, lit and dark.
    pub const fn solid(self) -> (&'static str, &'static str) {
        match self {
            Nook::Plant => ("nook_plant", "nook_plant_dark"),
            Nook::Palm => ("nook_palm", "nook_palm_dark"),
            Nook::Tank => ("nook_tank", "nook_tank_dark"),
            Nook::Barrels => ("nook_barrels", "nook_barrels_dark"),
            Nook::Crates => ("nook_crates", "nook_crates_dark"),
            Nook::Seat => ("nook_seat", "nook_seat_dark"),
            Nook::Lamp => ("nook_lamp", "nook_lamp_dark"),
        }
    }
}

/// How much of a corner a nook takes, each way.
pub const NOOK: f32 = 6.0;

/// A number of a room's own, the same as long as it stands.
fn own_number(room: &Room, salt: u32) -> u32 {
    let at = room.middle();
    mixed(at.x as i32, at.y as i32 + at.z as i32 * 7, 900 + salt)
}

/// What stands in the corner `spot`, from 0 to 3, of a room with this in it.
/// One in five is left empty.
pub fn nook(room: &Room, whats: &[What], spot: u8) -> Option<Nook> {
    let nooks = Theme::of(room, whats).nooks();
    if nooks.is_empty() || own_number(room, 20 + u32::from(spot)).is_multiple_of(5) {
        return None;
    }
    Some(nooks[(own_number(room, 1) as usize + spot as usize) % nooks.len()])
}

/// A thing on a wall: its solids and where its middle is along the wall.
pub struct Placed {
    pub side: Side,
    pub along: f32,
    pub solid: (&'static str, &'static str),
}

/// What hangs on a room's walls. `taken` gives, for a wall, the spans of it
/// that something else has.
pub fn hang(room: &Room, whats: &[What], deck: &Deck, index: usize, taken: impl Fn(Side) -> Vec<(f32, f32)>) -> Vec<Placed> {
    const GAP: f32 = 2.0;
    let theme = Theme::of(room, whats);
    let hangs = theme.hangs();
    let mut next = own_number(room, 2) as usize;
    let mut placed = Vec::new();
    let mut bottle = false;
    for side in [Side::Right, Side::Fore, Side::Left, Side::Aft] {
        let (run, line) = match side {
            Side::Fore => (room.y, room.x.1),
            Side::Aft => (room.y, room.x.0),
            Side::Left => (room.x, room.y.0),
            Side::Right => (room.x, room.y.1),
        };
        let across = matches!(side, Side::Fore | Side::Aft);
        let mut full = taken(side);
        // What stands against the wall, and a ladder by it.
        for stand in deck.stands.iter().filter(|stand| stand.room == index) {
            let (deep, along) = if across { (stand.x, stand.y) } else { (stand.y, stand.x) };
            if deep.0 < line + 5.0 && deep.1 > line - 5.0 {
                full.push(along);
            }
        }
        for ladder in deck.ladders.iter().filter(|ladder| ladder.rooms.0 == index || ladder.rooms.1 == index) {
            let (deep, along) = if across { (ladder.at.x, ladder.at.y) } else { (ladder.at.y, ladder.at.x) };
            if (deep - line).abs() < 12.0 {
                full.push((along - 5.0, along + 5.0));
            }
        }
        full.push((run.1 - 1.0, run.1));
        full.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut from = run.0 + 1.0;
        for (start, end) in full {
            let room = start - from - GAP;
            // A thing, a lamp, a thing, as many as go in, spread out evenly.
            let mut row: Vec<Hung> = Vec::new();
            let mut wide = 0.0;
            while row.len() < 9 {
                let left = room - wide - GAP;
                let lamp = row.len() % 2 == 1;
                // The next of the theme's things that still goes in.
                let step = (0..hangs.len()).find(|step| {
                    let thing = hangs[(next + step) % hangs.len()];
                    thing.2 <= left && !(bottle && thing.0 == BOTTLE)
                });
                let thing = match step {
                    _ if lamp && LAMP.2 <= left => LAMP,
                    Some(step) if !lamp => {
                        next += step + 1;
                        let thing = hangs[(next - 1) % hangs.len()];
                        bottle |= thing.0 == BOTTLE;
                        thing
                    }
                    _ => break,
                };
                wide += thing.2 + GAP;
                row.push(thing);
            }
            // A lamp alone where nothing else goes.
            if row.is_empty() && room > LAMP.2 {
                row.push(LAMP);
                wide = LAMP.2 + GAP;
            }
            let slack = (room + GAP - wide).max(0.0) / (row.len() + 1) as f32;
            let mut at = from + slack;
            for (lit, dark, wide) in row {
                at += wide / 2.0;
                placed.push(Placed { side, along: at, solid: (lit, dark) });
                at += wide / 2.0 + GAP + slack;
            }
            from = from.max(end);
        }
    }
    placed
}
