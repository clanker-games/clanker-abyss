//! How a craft looks: its paint, its trim and its name.
//!
//! A hull's painted parts are solids of `vessels.mesh`, one for each
//! [`Paint`], since a solid's colors are the file's. A name is two words from
//! two lists, chosen with the arrows: the game has no letters to type.

use serde::{Deserialize, Serialize};

/// A coat of paint.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Paint {
    Yellow,
    White,
    Coral,
    Green,
    Violet,
    Teal,
    Slate,
}

impl Paint {
    pub const ALL: [Paint; 7] = [
        Paint::Yellow,
        Paint::White,
        Paint::Coral,
        Paint::Green,
        Paint::Violet,
        Paint::Teal,
        Paint::Slate,
    ];

    pub const fn title(self) -> &'static str {
        match self {
            Paint::Yellow => "YELLOW",
            Paint::White => "WHITE",
            Paint::Coral => "CORAL",
            Paint::Green => "GREEN",
            Paint::Violet => "VIOLET",
            Paint::Teal => "TEAL",
            Paint::Slate => "SLATE",
        }
    }

    /// The paint `by` places along the list, round its ends.
    pub fn along(self, by: i32) -> Paint {
        Paint::ALL[round(self as usize, by, Paint::ALL.len())]
    }
}

fn round(at: usize, by: i32, len: usize) -> usize {
    (at as i32 + by).rem_euclid(len as i32) as usize
}

/// The two words of a name.
pub const FIRST: [&str; 16] = [
    "OLD", "QUIET", "LUCKY", "IRON", "LITTLE", "SALT", "MIDNIGHT", "PATIENT", "STUBBORN", "GOLDEN",
    "SECOND", "HONEST", "NORTHERN", "RUSTY", "MERRY", "LAST",
];
pub const SECOND: [&str; 16] = [
    "HERON", "LANTERN", "PELICAN", "ANCHOR", "MAGPIE", "KETTLE", "OTTER", "HARVEST", "BARNACLE",
    "COMPASS", "WALRUS", "PROMISE", "THIMBLE", "PLOVER", "ORCHARD", "CHANCE",
];

/// How a craft looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Look {
    pub paint: Paint,
    pub trim: Paint,
    /// Its name's words, by their places in the two lists.
    pub first: u8,
    pub second: u8,
}

impl Look {
    /// The look a craft arrives with, its name by its id, so that two differ.
    pub fn fresh(paint: Paint, trim: Paint, id: u32) -> Look {
        Look {
            paint,
            trim,
            first: (id * 7 % FIRST.len() as u32) as u8,
            second: (id * 5 % SECOND.len() as u32) as u8,
        }
    }

    pub fn name(&self) -> String {
        format!(
            "{} {}",
            FIRST[self.first as usize % FIRST.len()],
            SECOND[self.second as usize % SECOND.len()]
        )
    }

    /// Change one part of the look: 0 its paint, 1 its trim, 2 and 3 its
    /// name's words.
    pub fn change(&mut self, part: usize, by: i32) {
        match part {
            0 => self.paint = self.paint.along(by),
            1 => self.trim = self.trim.along(by),
            2 => self.first = round(self.first as usize, by, FIRST.len()) as u8,
            _ => self.second = round(self.second as usize, by, SECOND.len()) as u8,
        }
    }
}
