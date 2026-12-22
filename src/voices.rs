//! The sounds that last: engines, cutters, breath, and the water round the
//! ears of each seat. A function of the state, as the frame is.
//!
//! A voice is told from another of its name by its order, so each craft and
//! each diver names theirs on every frame, at a level of 0 while silent.

use engine::prelude::*;

use crate::World;
use crate::craft::{Aboard, CraftKind};
use crate::crew::At;

/// How far down the waves are heard, how far the reef's life is heard whole
/// and at all, and where the deep's drone is whole.
const SKIN: f32 = 10.0;
const SHALLOW: f32 = 60.0;
const GONE: f32 = 200.0;
const DEEP: f32 = 260.0;

/// Steps between the breaths of one diver and the next's, so a crew does not
/// breathe as one.
const APART: u64 = 70;

pub(crate) fn name(world: &World, seat: u32, voices: &mut Voices) {
    let (eye, _) = world.view(seat);
    let ears = world.crew.seated(seat).map_or(eye, |diver| world.head(diver.member));
    // 1 in the air, falling to 0 over the first of the water.
    let depth = -ears.z;
    let air = (1.0 - depth / SKIN).clamp(0.0, 1.0);
    let deep = ((depth - SHALLOW) / (DEEP - SHALLOW)).clamp(0.0, 1.0);
    let shallows = 1.0 - ((depth - SHALLOW) / (GONE - SHALLOW)).clamp(0.0, 1.0);
    voices.play("waves").level(air);
    voices.play("shallows").level((1.0 - air) * shallows);
    voices.play("deep").level(deep);

    for craft in &world.crafts.list {
        let tuning = &world.tuning;
        let driven = world.crew.pilot(craft.id).is_some();
        let sound = match craft.kind {
            CraftKind::Tender => "boat_engine",
            CraftKind::Pike => "sub_motor",
            CraftKind::Grampus => "great_motor",
        };
        let top = craft.stats(tuning).speed;
        let share = (craft.vel.length() / top.max(1.0)).clamp(0.0, 1.0);
        let turns = craft.whole() && (driven || share > 0.02);
        let level = if turns { 0.4 + 0.6 * share } else { 0.0 };
        voices
            .play(sound)
            .level(level)
            .pitch(0.7 + 0.8 * share)
            .place([craft.pos.x, craft.pos.y, craft.pos.z]);
    }

    // Aboard the large sub or in a base: its hum, the water that comes in,
    // and the alarm.
    let aboard = world.crew.seated(seat).and_then(|diver| diver.aboard());
    let aboard = aboard.and_then(|id| world.crafts.aboard(id)).filter(|aboard| aboard.roomy());
    let (mut hum, mut leaks, mut woe) = (0.0, 0.0, 0.0);
    if let Some(aboard) = aboard {
        let (deep, rated) = match aboard {
            Aboard::Craft(craft) => (-craft.pos.z, craft.stats(&world.tuning).rated),
            Aboard::Base(base) => (base.depth(), base.stats(&world.tuning.base).rated),
        };
        let _ = aboard.rooms(|_, _, hull| {
            hum = if hull.dark() { 0.0 } else { 1.0 };
            leaks = (hull.breaches.len() as f32 * 0.5).min(1.0);
            woe = if !hull.dark() && (leaks > 0.0 || deep > rated) { 0.8 } else { 0.0 };
        });
    }
    voices.play("base_hum").level(hum);
    voices.play("flooding").level(leaks);
    voices.play("alarm").level(woe);

    for member in world.crew.here() {
        let diver = world.crew.get(member);
        let at = world.head(member);
        let breathes = diver.at == At::Water && diver.awake() && at.z < -1.0;
        let short = diver.air * 4 < diver.gear(&world.tuning.diver).air;
        // Their own fills their ears; a friend's is only near.
        let level = match (breathes, diver.seat.map(u32::from) == Some(seat)) {
            (false, _) => 0.0,
            (true, true) => 1.0,
            (true, false) => 0.5,
        };
        voices
            .play("breath")
            .level(level)
            .pitch(if short { 1.2 } else { 1.0 })
            .since(u64::from(world.tick) + u64::from(member) * APART)
            .place([at.x, at.y, at.z]);
        let beam = world.mining.beams.iter().find(|beam| beam.by == member);
        let from = beam.map_or(at, |beam| beam.from);
        voices
            .play("cutter")
            .level(if beam.is_some() { 1.0 } else { 0.0 })
            .place([from.x, from.y, from.z]);
    }
}
