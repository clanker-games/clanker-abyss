//! The sounds that last: engines, cutters, breath, and the water round the
//! ears of each seat. A function of the state, as the frame is.
//!
//! A voice is told from another of its name by its order, so each craft and
//! each diver names theirs on every frame, at a level of 0 while silent.

use engine::prelude::*;

use crate::World;
use crate::craft::CraftKind;
use crate::crew::At;
use crate::seabed::{SHALLOWS_END, SLOPE_END};

/// How far over and under the surface one sea fades into the other.
const SKIN: f32 = 10.0;

/// Steps between the breaths of one diver and the next's, so a crew does not
/// breathe as one.
const APART: u64 = 70;

pub(crate) fn name(world: &World, seat: u32, voices: &mut Voices) {
    let (eye, _) = world.view(seat);
    let ears = world.crew.seated(seat).map_or(eye, |diver| world.head(diver.member));
    // 1 in the air, 0 under water, and the swell heard from both sides of it.
    let air = ((ears.z + SKIN) / (2.0 * SKIN)).clamp(0.0, 1.0);
    let depth = -ears.z;
    let near = (1.0 - depth.abs() / 160.0).clamp(0.0, 1.0);
    voices.play("swell").level(0.1 * near * near + 0.35 * air).pitch(0.7 + 0.3 * air);
    voices.play("under").level(0.55 * (1.0 - air));
    let deep = ((depth - SHALLOWS_END * 0.6) / (SLOPE_END - SHALLOWS_END * 0.6)).clamp(0.0, 1.0);
    voices.play("deep").level(0.6 * deep);

    for craft in &world.crafts.list {
        let tuning = &world.tuning;
        let driven = craft.whole() && world.crew.pilot(craft.id).is_some();
        let (sound, top) = match craft.kind {
            CraftKind::Tender => ("boat_engine", tuning.boat.speed),
            CraftKind::Pike => ("sub_motor", tuning.sub.speed),
        };
        let share = (craft.vel.length() / top.max(1.0)).clamp(0.0, 1.0);
        let level = if craft.whole() { 0.35 * f32::from(u8::from(driven)) + 0.5 * share } else { 0.0 };
        voices
            .play(sound)
            .level(level)
            .pitch(0.8 + 0.6 * share)
            .place([craft.pos.x, craft.pos.y, craft.pos.z]);
    }

    for member in world.crew.here() {
        let diver = world.crew.get(member);
        let at = world.head(member);
        let breathes = diver.at == At::Water && diver.awake() && at.z < -1.0;
        let short = diver.air * 4 < diver.gear(&world.tuning.diver).air;
        // Their own fills their ears; a friend's is only near.
        let level = match (breathes, diver.seat.map(u32::from) == Some(seat)) {
            (false, _) => 0.0,
            (true, true) => 0.7,
            (true, false) => 0.5,
        };
        voices
            .play("breath")
            .level(level)
            .pitch(if short { 1.45 } else { 1.0 })
            .since(u64::from(world.tick) + u64::from(member) * APART)
            .place([at.x, at.y, at.z]);
        let beam = world.mining.beams.iter().find(|beam| beam.by == member);
        let from = beam.map_or(at, |beam| beam.from);
        voices
            .play("beam")
            .level(if beam.is_some() { 0.6 } else { 0.0 })
            .place([from.x, from.y, from.z]);
    }
}
