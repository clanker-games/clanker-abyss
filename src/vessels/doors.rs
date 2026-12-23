//! The doors between the rooms of the large sub and of a base, as they are
//! seen: they slide open before whoever comes near and shut behind them.
//!
//! For the game a door is a hole in a wall until the damage console shuts it,
//! and water, eyes and creatures go by that. So this is only drawn, a `Decor`
//! as `motion.rs` is, and it never shows a door shut where that would tell a
//! lie: a door by a room with water in it stands open, and so does every door
//! of a hull with no power.

use engine::prelude::*;

use crate::World;
use crate::craft::Aboard;
use crate::craft::deck::{Deck, Door, is_shut};
use crate::craft::hull::Hull;
use crate::craft::interior::is_passage;

/// How near the middle of a door one is for whom it opens, and how far off
/// one is behind whom it shuts.
const OPENS: f32 = 18.0;
const SHUTS: f32 = 22.0;
/// The shares of its way a door goes in a step.
const OPENING: f32 = 0.09;
const SHUTTING: f32 = 0.05;
/// The share of a room that is water over which its doors stand open.
const WET: f32 = 0.004;

/// Which door of which hull: a base's doors change their numbers as it grows,
/// and never their places.
type Key = (u32, [i32; 3]);

fn key(hull: u32, deck: &Deck, door: &Door) -> Key {
    let place = |at: f32| (at * 4.0).round() as i32;
    (hull, [place(door.at.x), place(door.at.y), place(deck.rooms[door.rooms.0].floor)])
}

/// How far open every door is, 0 to 1.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Slides(Vec<(Key, f32)>);

impl Slides {
    fn open(&self, key: &Key) -> Option<f32> {
        self.0.iter().find(|(at, _)| at == key).map(|(_, open)| *open)
    }

    /// One step on, to what each door is to be.
    pub(crate) fn follow(&mut self, wants: &[Want]) {
        let was = std::mem::take(self);
        self.0 = (wants.iter())
            .map(|want| {
                let open = match was.open(&want.key) {
                    Some(open) => open + (want.open(open) - open).clamp(-SHUTTING, OPENING),
                    None => want.open(0.0),
                };
                (want.key, open)
            })
            .collect();
    }
}

/// What a door is to be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Want {
    key: Key,
    /// Always open or shut, or by how far off the nearest one aboard is.
    fixed: Option<bool>,
    near: f32,
}

impl Want {
    fn open(&self, now: f32) -> f32 {
        let reach = if now > 0.0 { SHUTS } else { OPENS };
        f32::from(u8::from(self.fixed.unwrap_or(self.near < reach)))
    }
}

/// Whether a door is always open or always shut, whoever comes.
fn fixed(hull: &Hull, dead: bool, door: &Door, index: usize) -> Option<bool> {
    let wet = |room: usize| hull.water.get(room).is_some_and(|share| *share > WET);
    if is_shut(hull.shut, index) {
        return Some(false);
    }
    (is_passage(door) || dead || hull.dark() || wet(door.rooms.0) || wet(door.rooms.1)).then_some(true)
}

impl World {
    /// What every door of a hull is to be, in the order of its deck's list.
    fn door_wants(&self, aboard: &Aboard, id: u32) -> Vec<Want> {
        // By where they are and by where they are seen, which may be behind.
        let feet: Vec<Vec3> = (self.crew.divers.iter().filter(|diver| diver.here()))
            .flat_map(|diver| {
                let is = (diver.aboard() == Some(id)).then_some(diver.pos);
                let seen = (self.figure_aboard(diver.member) == Some(id)).then(|| self.figure_feet(diver.member));
                [is, seen]
            })
            .flatten()
            .collect();
        let dead = matches!(aboard, Aboard::Craft(craft) if craft.dead);
        let wants = aboard.rooms(|deck, _, hull| {
            let want = |(index, door): (usize, &Door)| {
                let floor = deck.rooms[door.rooms.0].floor;
                let near = (feet.iter())
                    .filter(|feet| (feet.z - floor).abs() < 12.0)
                    .map(|feet| (feet.ground() - door.at).length())
                    .fold(f32::MAX, f32::min);
                Want { key: key(id, deck, door), fixed: fixed(hull, dead, door, index), near }
            };
            deck.doors.iter().enumerate().map(want).collect()
        });
        wants.unwrap_or_default()
    }

    /// What every door there is is to be.
    pub(crate) fn all_door_wants(&self) -> Vec<Want> {
        let ids = self.crafts.list.iter().map(|craft| craft.id).chain(self.crafts.bases.iter().map(|base| base.id));
        ids.filter_map(|id| Some((id, self.crafts.aboard(id)?)))
            .filter(|(_, aboard)| aboard.roomy())
            .flat_map(|(id, aboard)| self.door_wants(&aboard, id))
            .collect()
    }

    /// How far open the doors between a hull's rooms are seen to be, 0 to 1,
    /// in the order of its deck's list. For the frame, and for a test that
    /// looks at one: nothing in a step may read it.
    pub fn room_doors(&self, id: u32) -> Vec<f32> {
        let Some(aboard) = self.crafts.aboard(id).filter(Aboard::roomy) else {
            return Vec::new();
        };
        let wants = self.door_wants(&aboard, id);
        let mut open: Vec<f32> = wants.iter().map(|want| want.open(0.0)).collect();
        self.slides.show(open.as_mut_slice(), |slides, open| {
            for (open, want) in open.iter_mut().zip(&wants) {
                *open = slides.open(&want.key).unwrap_or(*open);
            }
        });
        open
    }
}
