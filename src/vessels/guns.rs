//! The GRAMPUS's guns: the two eyes of whoever is at them, over the hull and under it,
//! and what they aim at.
//!
//! Her hull hides half the sea from either, so `view` goes from the one to the other,
//! [`Diver::outside`](crate::crew::Diver). All of it is worked from the state alone,
//! since shots go by it. A torpedo flies to what lies under the cross and not beside the
//! gunner's look, and it leaves the sail or the keel, by the eye that aims it.

use engine::prelude::*;

use super::VesselEvent;
use crate::arms::RUNS;
use crate::craft::{Craft, CraftKind, grampus};
use crate::crew::At;
use crate::seabed;
use crate::ways::{between, facing, unit};
use crate::{Event, World};

/// How much free water the eye under the keel needs round it.
const ROOM: f32 = 6.0;
/// How far off a gunner aims with nothing under the cross, in how many strides that is
/// looked along for the ground, and how much wider than itself a thing is aimed at.
const FAR: f32 = 480.0;
const STRIDES: u32 = 24;
const WIDER: f32 = 3.0;
/// How far out of a tube by the gunner's eye a torpedo begins, and how near her plates it
/// may go by on its way.
const OUT: f32 = 16.0;
const CLEARS: f32 = 5.0;
/// How far off a hunter is told of that the other eye would show, and how far over or
/// under the middle of the hull it is.
const TOLD: f32 = 300.0;
const BESIDE: f32 = 30.0;

/// Whether there is water for the eye under a craft's keel: not when she lies on the
/// floor or over a rock.
pub fn belly_clear(craft: &Craft) -> bool {
    !seabed::solid(craft.frame().to_world(grampus::BELLY_EYE), ROOM)
}

/// Whether nothing of a craft's own hull is on the way from one place to another.
fn clears(craft: &Craft, from: Vec3, to: Vec3) -> bool {
    let frame = craft.frame();
    let (from, to) = (frame.to_local(from), frame.to_local(to));
    (0..=STRIDES).all(|stride| grampus::out_of(between(from, to, stride as f32 / STRIDES as f32)) > CLEARS)
}

/// How far along a line of length 1 a ball is met, if it is.
fn meets(from: Vec3, way: Vec3, at: Vec3, wide: f32) -> Option<f32> {
    let along = (at - from).dot(way);
    (along > 0.0 && (at - from - way * along).length() <= wide).then_some(along)
}

impl World {
    /// The craft whose guns a member is at, and whether they look from under her.
    pub fn at_guns(&self, member: u8) -> Option<(&Craft, bool)> {
        let diver = self.crew.get(member);
        let At::Guns { craft } = diver.at else { return None };
        let craft = self.crafts.get(craft)?;
        Some((craft, diver.outside && belly_clear(craft)))
    }

    /// The eye of a member at the guns, and the way they look.
    pub fn gun_sight(&self, member: u8) -> Option<(Vec3, Vec3)> {
        let (craft, below) = self.at_guns(member)?;
        let (heading, tilt) = self.view_of(member);
        let eye = if below { grampus::BELLY_EYE } else { grampus::PERISCOPE };
        Some((craft.pose(self.tick).to_world(eye), facing(heading, tilt)))
    }

    /// `view` at the guns goes to the other eye; and off the one under her when the
    /// ground comes too near it, so that it is never in the floor.
    pub(crate) fn swap_eye(&mut self, member: u8, pressed: bool, events: &mut Vec<Event>) {
        let diver = self.crew.get(member);
        let At::Guns { craft } = diver.at else { return };
        let below = diver.outside;
        let Some(clear) = self.crafts.get(craft).map(belly_clear) else { return };
        let to = pressed != below;
        let diver = self.crew.get_mut(member);
        diver.outside = to && clear;
        if to && !clear {
            diver.kit.notes.retain(|note| !note.text.starts_with("Belly view"));
            diver.kit.note("Belly view shut: the bottom is too near");
            if pressed {
                let at = self.body(member).into();
                events.push(Event::Vessel(VesselEvent::Refused { member, at }));
            }
        }
    }

    /// Where a torpedo comes out that the one at a large sub's guns or helm fires now, and
    /// the way it goes. At the guns it goes to what is under the cross.
    pub fn torpedo_line(&self, member: u8) -> Option<(Vec3, Vec3)> {
        let diver = self.crew.get(member);
        let craft = self.crafts.get(diver.guns().or(diver.helm())?).filter(|craft| craft.kind == CraftKind::Grampus)?;
        let frame = craft.frame();
        let (heading, tilt) = self.view_of(member);
        let look = facing(heading, tilt);
        let at = self.gun_sight(member).map(|sight| self.under_the_guns_cross(sight));
        // From by the gunner's eye, or from the bow or the stern where she is in the way
        // herself, or where the tube over her is out of the water.
        let by_the_eye = self.at_guns(member).zip(at).and_then(|((_, below), at)| {
            let tube = if below { grampus::BELLY_TUBE } else { grampus::SAIL_TUBE };
            let from = frame.to_world(tube) + look * OUT;
            (from.z < RUNS && clears(craft, from, at)).then_some(from)
        });
        let ends = if frame.way_in(look).x < 0.0 { -150.0 } else { 152.0 };
        let from = by_the_eye.unwrap_or(frame.to_world(vec3(ends, 0.0, 0.0)) + look * 40.0);
        let way = at.map_or(look, |at| unit(at - from));
        // Of what is right by the hull it would turn back into her.
        Some((from, if way.dot(look) > 0.5 { way } else { look }))
    }

    /// What lies under the cross of one at the guns: a hunter, or else the ground, or the
    /// water far off.
    fn under_the_guns_cross(&self, (eye, look): (Vec3, Vec3)) -> Vec3 {
        let far = (1..=STRIDES)
            .map(|stride| FAR * stride as f32 / STRIDES as f32)
            .find(|far| seabed::solid(eye + look * *far, 1.0))
            .unwrap_or(FAR);
        let hunters = self.life.creatures.iter().filter(|creature| creature.kind.hunts());
        let balls = hunters.flat_map(|creature| creature.balls(self.tuning.life.breed(creature.kind).radius));
        let met = balls.filter_map(|(at, wide)| Some((meets(eye, look, at, wide + WIDER)?, at)));
        let near = met.filter(|(along, _)| *along < far).min_by(|(a, _), (b, _)| a.total_cmp(b));
        near.map_or(eye + look * far, |(_, at)| at)
    }

    /// The gunner's line in the panel: the eye they see by, with its button, and how many
    /// hunters the other one would show.
    pub(crate) fn eye_line_of_guns(&self, member: u8) -> Option<(String, bool)> {
        let (craft, below) = self.at_guns(member)?;
        let up = |creature: &crate::life::Creature| creature.pos.z - craft.pos.z;
        let hunters = self.life.creatures.iter().filter(|creature| creature.kind.hunts() && (creature.pos - craft.pos).length() < TOLD);
        let hidden = hunters.filter(|creature| if below { up(creature) > BESIDE } else { up(creature) < -BESIDE }).count();
        let (name, other) = if below { ("BELLY", "ABOVE") } else { ("TOP", "BELOW") };
        Some(match (hidden, below || belly_clear(craft)) {
            (_, false) => (format!("{{view}} {name} VIEW: NO ROOM BELOW"), false),
            (0, _) => (format!("{{view}} {name} VIEW"), true),
            (hidden, _) => (format!("{{view}} {name} VIEW: {hidden} {other}"), true),
        })
    }
}
