//! The sounds that last: engines, cutters, breath, and the water round the
//! ears of each seat. A function of the state, as the frame is.
//!
//! A voice is told from another of its name by its order, so each craft and
//! each diver names theirs on every frame, at a level of 0 while silent.

use engine::prelude::*;

use crate::World;
use crate::craft::{Aboard, CraftKind};
use crate::crew::At;
use crate::seabed::{Stands, spots_near};

/// How far down the waves are heard, how far the reef's life is heard whole
/// and at all, and where the deep's drone is whole.
const SKIN: f32 = 10.0;
const SHALLOW: f32 = 60.0;
const GONE: f32 = 200.0;
const DEEP: f32 = 260.0;
/// Where the trench's own sound begins, and where it is all there is.
const DARK: f32 = 420.0;
const BLACK: f32 = 640.0;

/// The most seconds of air left that a diver gasps for, whatever the tank.
const GASPS: f32 = 30.0;

/// How far off the water on the boat's side is heard, and a vent.
const LAPS: f32 = 120.0;
const BOILS: f32 = 160.0;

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
    let dark = ((depth - DARK) / (BLACK - DARK)).clamp(0.0, 1.0);
    // Two recordings that have nothing to do with each other are as loud
    // together as one when their squares make 1.
    voices.play("deep").level(deep * (1.0 - dark).sqrt());
    voices.play("trench").level(dark.sqrt());

    // The water on the boat's side, which her own wash covers as she goes.
    let boat = world.crafts.home_by(ears);
    let share = (boat.vel.length() / boat.stats(&world.tuning).speed.max(1.0)).clamp(0.0, 1.0);
    let near = (1.0 - (boat.pos - ears).length() / LAPS).clamp(0.0, 1.0);
    voices
        .play("laps")
        .level(air * near.sqrt() * (1.0 - 0.8 * share))
        .place([boat.pos.x, boat.pos.y, boat.pos.z]);

    // All the vents near are one voice, from the middle of them, the nearest
    // weighed most: one each would trade places as a diver swims.
    let (mut boil, mut middle) = (0.0, vec3(0.0, 0.0, 0.0));
    for (_, spot) in spots_near(ears.ground(), BOILS) {
        let size = match spot.stands {
            Stands::Vent => 1.0,
            Stands::SmallVent => 0.5,
            _ => continue,
        };
        let near = (1.0 - (spot.pos() - ears).length() / BOILS).max(0.0);
        let weight = size * near * near;
        boil += weight;
        middle = middle + spot.pos() * weight;
    }
    let from = if boil > 0.0 { middle * (1.0 / boil) } else { ears };
    voices.play("vents").level(boil.sqrt().min(1.0)).place([from.x, from.y, from.z]);

    // The nearest flare that burns.
    let flares = world.supply.hands.flares.iter().map(|flare| flare.at);
    let flare = flares.min_by(|a, b| (*a - ears).length().total_cmp(&(*b - ears).length()));
    let at = flare.unwrap_or(ears);
    let burns = if flare.is_some() { 1.0 } else { 0.0 };
    voices.play("flare").level(burns).place([at.x, at.y, at.z]);

    for craft in &world.crafts.list {
        let tuning = &world.tuning;
        let driven = world.crew.pilot(craft.id).is_some();
        let sound = match craft.kind {
            CraftKind::Tender | CraftKind::Marlin => "boat_engine",
            CraftKind::Jetski => "jet_engine",
            CraftKind::Pike => "sub_motor",
            CraftKind::Grampus => "great_motor",
            CraftKind::Walker => "walker_motor",
            CraftKind::Rig => continue,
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
        if craft.kind == CraftKind::Walker {
            let level = if craft.legs.jets { 1.0 } else { 0.0 };
            voices.play("walker_jets").level(level).place([craft.pos.x, craft.pos.y, craft.pos.z]);
            let cuts = world.crew.pilot(craft.id).is_some_and(|driver| world.mining.beams.iter().any(|beam| beam.by == driver.member));
            let level = craft.legs.drill * if cuts { 1.0 } else { 0.5 };
            voices.play("walker_drill").level(level).place([craft.pos.x, craft.pos.y, craft.pos.z]);
        }
    }
    // The nearest call that beats under a MARLIN.
    let calls = world.crafts.list.iter().filter(|craft| craft.rig.as_ref().is_some_and(|rig| rig.calls > 0));
    let calls = calls.map(|craft| crate::marlin::call_at(craft, world.tick).1);
    let call = calls.min_by(|a, b| (*a - ears).length().total_cmp(&(*b - ears).length()));
    let at = call.unwrap_or(ears);
    voices.play("drum").level(if call.is_some() { 1.0 } else { 0.0 }).place([at.x, at.y, at.z]);

    for drill in &world.crafts.works.drills {
        let tuning = &world.tuning.works;
        let nears = 1.0 - drill.next_wave(tuning) as f32 / tuning.every.max(1) as f32;
        let at = drill.middle();
        voices
            .play("drill")
            .level(if world.drills_now(drill) { 1.0 } else { 0.0 })
            .pitch(0.85 + 0.3 * nears.clamp(0.0, 1.0))
            .place([at.x, at.y, at.z]);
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
        // From the warning at a quarter of a tank, or later with a big one, the
        // breath turns to gasps.
        let brink = (diver.gear(&world.tuning).air as f32 / 4.0).min(GASPS * 60.0);
        let gasps = ((1.0 - diver.air as f32 / brink.max(1.0)) * 5.0).clamp(0.0, 1.0);
        // Their own fills their ears; a friend's is only near.
        let level = match (breathes, diver.seat.map(u32::from) == Some(seat)) {
            (false, _) => 0.0,
            (true, true) => 1.0,
            (true, false) => 0.5,
        };
        let since = u64::from(world.tick) + u64::from(member) * APART;
        for (name, share) in [("breath", 1.0 - gasps), ("breath_short", gasps)] {
            voices.play(name).level(level * share.sqrt()).since(since).place([at.x, at.y, at.z]);
        }
        let beam = world.mining.beams.iter().find(|beam| beam.by == member);
        let from = beam.map_or(at, |beam| beam.from);
        let drills = diver.helm().and_then(|id| world.crafts.get(id)).is_some_and(|craft| craft.kind == CraftKind::Walker);
        voices
            .play("cutter")
            .level(if beam.is_some() && !drills { 1.0 } else { 0.0 })
            .place([from.x, from.y, from.z]);
    }
}
