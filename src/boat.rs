//! The TENDER: the boat the crew starts on, lives on and dives from.
//!
//! It rides on the surface with a swell under it. At its helm, up and down
//! are the throttle and left and right the rudder, which bites only under
//! way, while the mouse looks round. Its deck, wheelhouse and stern platform
//! are [`BLOCKS`]; its helm, ladder, store and order console are
//! [`STATIONS`]. Its solids are in `assets/boat.mesh`, written by
//! `python scripts/boat.py` to the same measures.

use std::f32::consts::TAU;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::craft::{Block, Craft, Does, Part, Pose, Station, block};
use crate::seabed;
use crate::ways::{aside, facing, wrapped};

/// The boat's numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoatTuning {
    /// Units per second ahead at full throttle; astern it makes a third.
    pub speed: f32,
    /// The share of the speed asked for that it gains a step.
    pub response: f32,
    /// Radians a second it turns at full speed.
    pub turn: f32,
    pub hull: i32,
    /// How near the boat nothing hunts, and how near a craft is mended,
    /// loaded and emptied.
    pub safe: f32,
    pub reach: f32,
    /// The steps a point of a craft's hull takes to mend beside the boat, and
    /// a torpedo to load.
    pub mend_every: u32,
    pub load_every: u32,
}

/// The height of its deck and of its stern platform over the water.
pub const DECK: f32 = 11.0;
pub const PLATFORM: f32 = 2.0;

pub const BLOCKS: &[Block] = &[
    // The hull, narrower toward the bow.
    block((-70.0, 40.0), (-24.0, 24.0), (-10.0, DECK)),
    block((40.0, 60.0), (-17.0, 17.0), (-9.0, DECK)),
    block((60.0, 76.0), (-8.0, 8.0), (-7.0, DECK)),
    // The stern platform and the step up from it.
    block((-84.0, -70.0), (-18.0, 18.0), (-4.0, PLATFORM)),
    block((-76.0, -70.0), (-8.0, 8.0), (-4.0, 6.5)),
    // The rails, open at the stern for the step.
    block((-70.0, 40.0), (-24.0, -22.5), (DECK, 18.0)),
    block((-70.0, 40.0), (22.5, 24.0), (DECK, 18.0)),
    block((-70.0, -68.5), (-24.0, -9.0), (DECK, 18.0)),
    block((-70.0, -68.5), (9.0, 24.0), (DECK, 18.0)),
    block((40.0, 60.0), (-17.0, -15.5), (DECK, 18.0)),
    block((40.0, 60.0), (15.5, 17.0), (DECK, 18.0)),
    block((60.0, 76.0), (-8.0, -6.5), (DECK, 18.0)),
    block((60.0, 76.0), (6.5, 8.0), (DECK, 18.0)),
    block((74.5, 76.0), (-8.0, 8.0), (DECK, 18.0)),
    // The wheelhouse: a door aft, windows all round, and a roof.
    block((32.5, 34.0), (-14.0, 14.0), (DECK, 35.0)),
    block((0.0, 34.0), (-14.0, -12.5), (DECK, 35.0)),
    block((0.0, 34.0), (12.5, 14.0), (DECK, 35.0)),
    block((0.0, 1.5), (-14.0, -6.5), (DECK, 35.0)),
    block((0.0, 1.5), (6.5, 14.0), (DECK, 35.0)),
    block((-2.0, 36.0), (-15.0, 15.0), (33.0, 35.0)),
    // The wheel's console, the store's locker, the order console, the winch.
    block((28.0, 32.5), (-9.0, 9.0), (DECK, 20.0)),
    block((-24.0, -10.0), (-21.5, -13.0), (DECK, 20.0)),
    block((-20.0, -11.0), (13.0, 21.5), (DECK, 23.0)),
    block((-58.0, -54.0), (17.0, 21.0), (DECK, 36.0)),
];

pub const STATIONS: &[Station] = &[
    Station {
        does: Does::Helm,
        at: vec3(24.0, 0.0, DECK),
        reach: 12.0,
        to: vec3(24.0, 0.0, DECK),
    },
    Station {
        does: Does::Store,
        at: vec3(-17.0, -10.0, DECK),
        reach: 13.0,
        to: vec3(-17.0, -9.0, DECK),
    },
    Station {
        does: Does::Orders,
        at: vec3(-15.5, 10.0, DECK),
        reach: 13.0,
        to: vec3(-15.5, 9.0, DECK),
    },
    Station {
        does: Does::Ladder,
        at: vec3(-84.0, 0.0, -4.0),
        reach: 34.0,
        to: vec3(-79.0, 0.0, PLATFORM),
    },
    // Amidships there is a ladder a side too, so nobody swims round the boat.
    Station {
        does: Does::Ladder,
        at: vec3(-40.0, -28.0, -4.0),
        reach: 46.0,
        to: vec3(-40.0, -18.0, DECK),
    },
    Station {
        does: Does::Ladder,
        at: vec3(-40.0, 28.0, -4.0),
        reach: 46.0,
        to: vec3(-40.0, 18.0, DECK),
    },
];

/// Where each seat's diver stands who comes aboard, facing aft.
pub const BERTHS: [Vec3; 4] = [
    vec3(-36.0, 0.0, DECK),
    vec3(-36.0, 12.0, DECK),
    vec3(-36.0, -12.0, DECK),
    vec3(-50.0, 0.0, DECK),
];

/// The places of the hull that the floor and the rocks stop.
const KEEL: [Vec3; 7] = [
    vec3(76.0, 0.0, -6.0),
    vec3(50.0, -16.0, -8.0),
    vec3(50.0, 16.0, -8.0),
    vec3(-10.0, -23.0, -9.0),
    vec3(-10.0, 23.0, -9.0),
    vec3(-80.0, -18.0, -8.0),
    vec3(-80.0, 18.0, -8.0),
];

/// A slow wave, from -1 to 1, that comes round every `every` steps.
fn wave(tick: u32, every: u32, late: u32) -> f32 {
    let phase = (tick.wrapping_add(late) % every) as f32 / every as f32;
    trig::sin_cos(phase * TAU).0
}

/// Where the boat is on the swell. A hull lifted by its speed noses up.
pub fn pose(craft: &Craft, tick: u32) -> Pose {
    let (rise, pitch, roll) = (wave(tick, 260, 0), wave(tick, 340, 70), wave(tick, 420, 200));
    let way = craft.vel.dot(facing(craft.heading, 0.0)) / 130.0;
    let turn = Turn3::about_z(craft.heading)
        * Turn3::about(vec3(0.0, 1.0, 0.0), pitch * 0.012 - way * 0.035)
        * Turn3::about(vec3(1.0, 0.0, 0.0), roll * 0.02 + craft.lean.x);
    Pose {
        pos: craft.pos + vec3(0.0, 0.0, rise * 0.9),
        turn,
    }
}

fn aground(pos: Vec3, heading: f32) -> bool {
    let turn = Turn3::about_z(heading);
    KEEL.iter().any(|at| seabed::solid(pos + turn.apply(*at), 1.0))
}

/// One step of the boat, under a hand at its helm or none.
pub fn steer(craft: &mut Craft, input: &Input, tuning: &BoatTuning) {
    let ahead = facing(craft.heading, 0.0);
    let way = craft.vel.dot(ahead);
    let throttle = -input.axis_y();
    let wanted = tuning.speed * if throttle < 0.0 { throttle / 3.0 } else { throttle };
    let way = way + (wanted - way) * tuning.response;
    // The rudder bites with the water past it, and the screw gives a little.
    let bite = (way / tuning.speed).clamp(-0.4, 1.0);
    let bite = if input.axis_y() != 0.0 && bite.abs() < 0.25 {
        0.25 * throttle.signum()
    } else {
        bite
    };
    let turn = input.axis_x() * bite * tuning.turn * DT;
    craft.lean.x += (-input.axis_x() * bite * 0.05 - craft.lean.x) * 0.05;
    let heading = wrapped(craft.heading + turn);
    if !aground(craft.pos, heading) || aground(craft.pos, craft.heading) {
        craft.heading = heading;
    }
    // Drift to the side dies out fast.
    let side = aside(craft.heading);
    let slip = craft.vel.dot(side) * 0.94;
    craft.vel = facing(craft.heading, 0.0) * way + side * slip;
    craft.vel.z = 0.0;
    if craft.vel.length() < 0.05 {
        craft.vel = Vec3::ZERO;
    }
    let next = craft.pos + craft.vel * DT;
    if aground(next, craft.heading) && !aground(craft.pos, craft.heading) {
        craft.vel = craft.vel * -0.2;
    } else {
        craft.pos = next;
    }
    craft.prop = (craft.prop + (way.abs() * 0.4) as u32) % 256;
}

/// The boat's part of a scene.
pub fn draw(craft: &Craft, d: &mut DrawList, part: Part, tick: u32) {
    let pose = pose(craft, tick);
    if part != Part::Over {
        d.solid("tender_under", pose.pos).orient(pose.turn).tag("tender", craft.id);
        for side in [-10.0, 10.0] {
            let spin = Turn3::about(vec3(1.0, 0.0, 0.0), craft.prop as f32 / 256.0 * TAU);
            d.solid("tender_screw", pose.to_world(vec3(-71.0, side, -9.0)))
                .orient(pose.turn * spin)
                .no_shadow()
                .tag("tender", craft.id);
        }
    }
    if part != Part::Under {
        for name in ["tender_hull", "tender_deck", "tender_house"] {
            d.solid(name, pose.pos).orient(pose.turn).tag("tender", craft.id);
        }
        // The dish turns, always listening to the sky.
        let dish = Turn3::about_z((tick % 720) as f32 / 720.0 * TAU);
        d.solid("tender_dish", pose.to_world(vec3(-15.5, 17.0, 23.0)))
            .orient(pose.turn * dish)
            .tag("tender", craft.id);
        if (tick / 40).is_multiple_of(2) {
            d.solid("tender_lamp", pose.to_world(vec3(12.0, 0.0, 55.0)))
                .orient(pose.turn)
                .no_shadow()
                .tag("tender", craft.id);
        }
    }
}
