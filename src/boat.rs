//! The TENDER: the boat the crew starts on, lives on and dives from.
//!
//! It rides on the surface with a swell under it. At its helm, up and down
//! are the throttle and left and right the wheel, which turns it at a stand too,
//! slower, while the mouse looks round. Its deck, wheelhouse and stern platform
//! are [`BLOCKS`]; its helm, chart, ladders, cranes, store and consoles are
//! [`STATIONS`]. Its solids are the `boat_*` of `assets/boat.mesh`, from
//! `scripts/art_boat.py`, to the same measures: change both together.

use std::f32::consts::{FRAC_PI_2, TAU};

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::craft::fit::Stats;
use crate::craft::{Block, Craft, Does, Part, Pose, Sight, Station, block};
use crate::pieces;
use crate::rig;
use crate::seabed;
use crate::surface::riding;
use crate::ways::{aside, facing, wrapped};

/// The boat's numbers. Its speed and its hull are `[vessels.tender]`'s, by
/// what is fitted.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoatTuning {
    /// The share of the speed asked for that it gains a step.
    pub response: f32,
    /// Radians a second it turns at full speed, and what its bow jet turns it
    /// at a stand.
    pub turn: f32,
    pub turn_still: f32,
    /// How near the boat nothing hunts, and how near a craft is mended,
    /// loaded and emptied.
    pub safe: f32,
    pub reach: f32,
    /// The steps a point of a craft's hull takes to mend beside the boat, and
    /// a torpedo to load.
    pub mend_every: u32,
    pub load_every: u32,
}

/// The height of its aft deck and of its stern platform over the water.
pub const DECK: f32 = 9.0;

/// The middle of her wheel.
pub const WHEEL: Vec3 = vec3(35.0, 0.0, 19.0);
pub const PLATFORM: f32 = 2.2;
/// The foredeck's height.
const FORE: f32 = 15.0;

pub const BLOCKS: &[Block] = &[
    // The hull, narrower toward the bow.
    block((-96.0, 42.0), (-24.2, 24.2), (-13.0, DECK)),
    block((42.0, 58.0), (-20.0, 20.0), (-13.0, FORE)),
    block((58.0, 70.0), (-12.5, 12.5), (-10.0, FORE)),
    block((70.0, 78.0), (-5.0, 5.0), (-2.0, FORE)),
    // The stern platform and the two steps up from it.
    block((-108.3, -96.0), (-16.5, 16.5), (-2.0, PLATFORM)),
    block((-99.7, -95.5), (-6.0, 6.0), (-2.0, 5.6)),
    block((-97.9, -95.5), (-6.0, 6.0), (-2.0, 8.4)),
    // The bulwarks, open at the stern for the steps.
    block((-96.0, 42.0), (-26.0, -24.2), (DECK, 14.5)),
    block((-96.0, 42.0), (24.2, 26.0), (DECK, 14.5)),
    block((-96.0, -94.2), (-24.2, -6.6), (DECK, 14.0)),
    block((-96.0, -94.2), (6.6, 24.2), (DECK, 14.0)),
    block((42.0, 50.0), (-24.0, -20.0), (FORE, 20.0)),
    block((42.0, 50.0), (20.0, 24.0), (FORE, 20.0)),
    block((50.0, 58.0), (-20.5, -17.0), (FORE, 20.0)),
    block((50.0, 58.0), (17.0, 20.5), (FORE, 20.0)),
    block((58.0, 64.0), (-16.5, -12.5), (FORE, 21.0)),
    block((58.0, 64.0), (12.5, 16.5), (FORE, 21.0)),
    block((64.0, 70.0), (-12.5, -8.5), (FORE, 22.0)),
    block((64.0, 70.0), (8.5, 12.5), (FORE, 22.0)),
    block((70.0, 78.0), (-8.5, -4.0), (FORE, 24.0)),
    block((70.0, 78.0), (4.0, 8.5), (FORE, 24.0)),
    block((76.0, 78.0), (-4.0, 4.0), (FORE, 24.0)),
    // The step up to the foredeck, each side.
    block((37.0, 42.0), (-24.2, -16.0), (DECK, 12.0)),
    block((37.0, 42.0), (16.0, 24.2), (DECK, 12.0)),
    // The wheelhouse: a door aft, windows all round, and a roof.
    block((40.8, 42.0), (-16.0, 16.0), (DECK, 31.0)),
    block((4.0, 42.0), (-16.0, -14.8), (DECK, 31.0)),
    block((4.0, 42.0), (14.8, 16.0), (DECK, 31.0)),
    block((4.0, 5.2), (-16.0, -5.0), (DECK, 31.0)),
    block((4.0, 5.2), (5.0, 16.0), (DECK, 31.0)),
    block((0.5, 45.5), (-19.0, 19.0), (31.0, 33.0)),
    // In it: the helm's desk, the chart table and a seat.
    block((36.0, 41.0), (-11.0, 11.0), (DECK, 19.0)),
    block((5.5, 13.5), (-14.8, -9.5), (DECK, 16.0)),
    block((5.0, 14.0), (10.6, 14.8), (DECK, 13.0)),
    // On the aft deck: the order terminal, the bench, the locker, the crane,
    // the air bottles, the crates and the PIKE's davit, which nobody gets behind.
    block((-6.0, 2.0), (-24.2, -16.5), (DECK, 24.0)),
    block((-22.0, -6.0), (15.5, 23.5), (DECK, 17.0)),
    block((-40.0, -28.0), (16.5, 24.0), (DECK, 20.0)),
    block((-55.0, -49.0), (-23.0, -17.0), (DECK, 36.0)),
    block((-42.0, -23.0), (-23.5, -18.5), (DECK, 20.0)),
    block((-63.0, -45.5), (14.0, 23.0), (DECK, 16.0)),
    block((-70.0, -64.0), (15.0, 21.0), (DECK, 40.0)),
];

/// Her chart table, which is read from anywhere in the wheelhouse that is near it by
/// one who looks at it. One who looks to the bow, on their way in or at the wheel, does
/// not.
const CHART: Sight = Sight {
    x: (5.5, 13.5),
    y: (-14.8, -9.5),
    reach: 15.0,
    aside: 0.75,
    from: block((1.5, 41.0), (-14.8, 14.8), (DECK, 31.0)),
};

pub const STATIONS: &[Station] = &[
    Station {
        does: Does::Chart,
        at: vec3(9.5, -5.5, DECK),
        reach: 7.0,
        to: vec3(9.5, -5.5, DECK),
        sight: Some(CHART),
    },
    Station {
        does: Does::Helm,
        at: vec3(31.0, 0.0, DECK),
        reach: 11.0,
        to: vec3(31.0, 0.0, DECK),
        sight: None,
    },
    Station {
        does: Does::Orders,
        at: vec3(-5.0, -13.0, DECK),
        reach: 11.0,
        to: vec3(-5.0, -12.0, DECK),
        sight: None,
    },
    Station {
        does: Does::Bench,
        at: vec3(-14.0, 11.0, DECK),
        reach: 10.0,
        to: vec3(-14.0, 11.0, DECK),
        sight: None,
    },
    Station {
        does: Does::Store,
        at: vec3(-34.0, 12.0, DECK),
        reach: 10.0,
        to: vec3(-34.0, 12.0, DECK),
        sight: None,
    },
    // Between the crane and the air bottles, by the rail.
    Station {
        does: Does::Crane,
        at: vec3(-46.0, -17.0, DECK),
        reach: 8.0,
        to: vec3(-46.0, -17.0, DECK),
        sight: None,
    },
    // Aft of the davit, right by the PIKE that hangs from it.
    Station {
        does: Does::Davit,
        at: vec3(-80.0, 17.0, DECK),
        reach: 9.0,
        to: vec3(-80.0, 17.0, DECK),
        sight: None,
    },
    Station {
        does: Does::Ladder,
        at: vec3(-109.0, 0.0, -4.0),
        reach: 50.0,
        to: vec3(-103.0, 0.0, PLATFORM),
        sight: None,
    },
    // Amidships one may haul oneself over the side too, so nobody swims round
    // the boat.
    Station {
        does: Does::Ladder,
        at: vec3(-20.0, -29.0, -4.0),
        reach: 52.0,
        to: vec3(-20.0, -14.0, DECK),
        sight: None,
    },
    Station {
        does: Does::Ladder,
        at: vec3(-20.0, 29.0, -4.0),
        reach: 52.0,
        // Between the bench and the locker, and clear of both.
        to: vec3(-25.0, 12.0, DECK),
        sight: None,
    },
];

/// Her ladders of rope: how far along each hangs, which is where one climbs her side
/// by [`STATIONS`], and the turn that has it over that side.
pub const ROPES: [(f32, f32); 2] = [(-20.0, 0.5), (-25.0, 0.0)];

/// How high the eye of one in the wheelhouse is at the most: under its roof.
pub(crate) const EYE_IN_HOUSE: f32 = 29.5;

/// How far one with their feet at a place of her frame is in at the wheelhouse's door,
/// from its sill, 0, to a step inside, 1.
pub(crate) fn in_the_house(feet: Vec3) -> f32 {
    let within = feet.x < 42.0 && feet.y.abs() < 16.0 && feet.z < 31.0;
    if within { ((feet.x - 1.0) / 7.0).clamp(0.0, 1.0) } else { 0.0 }
}

/// Where each seat's diver stands who comes aboard, facing the bow.
pub const BERTHS: [Vec3; 4] = [
    vec3(-32.0, 0.0, DECK),
    vec3(-28.0, -10.0, DECK),
    vec3(-44.0, 10.0, DECK),
    vec3(-46.0, -6.0, DECK),
];

/// The places of the hull that the floor and the rocks stop.
const KEEL: [Vec3; 9] = [
    vec3(76.0, 0.0, -4.0),
    vec3(50.0, -16.0, -9.0),
    vec3(50.0, 16.0, -9.0),
    vec3(0.0, -22.0, -12.0),
    vec3(0.0, 22.0, -12.0),
    vec3(-52.0, -22.0, -12.0),
    vec3(-52.0, 22.0, -12.0),
    vec3(-104.0, -16.0, -9.0),
    vec3(-104.0, 16.0, -9.0),
];

/// Her bottom, to what grows under her, bow, platform and all.
pub const BOTTOMS: &[(Vec3, Vec3, f32)] = &[(vec3(-90.0, 0.0, -14.0), vec3(52.0, 0.0, -14.0), 26.5)];

/// The speed at which the bow jet no longer helps.
const BOW_JET: f32 = 60.0;

/// How far a step takes her that is dragged over the ground.
const SCRAPE: f32 = 0.25;

/// Its length, as the waves lift it.
const LONG: f32 = 174.0;

const PAINT: [&str; 8] = [
    "boat_paint_0",
    "boat_paint_1",
    "boat_paint_2",
    "boat_paint_3",
    "boat_paint_4",
    "boat_paint_5",
    "boat_paint_6",
    "boat_paint_7",
];

/// Where the boat is on the waves. A hull lifted by its speed noses up.
pub fn pose(craft: &Craft, tick: u32) -> Pose {
    let way = craft.vel.dot(facing(craft.heading, 0.0)) / 130.0;
    let (lift, waves) = riding(craft.pos.ground(), craft.heading, LONG, tick);
    let turn = waves
        * Turn3::about_z(craft.heading)
        * Turn3::about(vec3(0.0, 1.0, 0.0), way * -0.035)
        * Turn3::about(vec3(1.0, 0.0, 0.0), craft.lean.x);
    Pose {
        pos: craft.pos + vec3(0.0, 0.0, lift),
        turn,
    }
}

/// Whether she would be in one of the rig's decks.
fn decked(pos: Vec3, heading: f32) -> bool {
    rig::meets(pos, heading, (-108.0, 78.0), 26.5)
}

pub fn aground(pos: Vec3, heading: f32) -> bool {
    let turn = Turn3::about_z(heading);
    // The rig's decks are wider than what is between two places of her keel.
    if decked(pos, heading) {
        return true;
    }
    KEEL.iter().any(|at| seabed::solid(pos + turn.apply(*at), 1.0))
}

/// Where she lies whom a save has at a place: there, or at the nearest place round it
/// where her keel is clear of the ground, as she heads if there is one. The boat of an
/// older release was shorter, and [`steer`] lets none go that is deep in a rock.
pub(crate) fn floats_by(pos: Vec3, heading: f32) -> (Vec3, f32) {
    if !aground(pos, heading) {
        return (pos, heading);
    }
    let turns = [0, 1, -1, 2, -2, 3, -3, 4].map(|turn| wrapped(heading + turn as f32 * TAU / 8.0));
    let round = || (1..=60).flat_map(|far| (0..24).map(move |way| Vec2::from_angle(way as f32 * TAU / 24.0) * (far as f32 * 2.0)));
    let mut tries = turns.into_iter().flat_map(|heading| round().map(move |off| (pos + off.at_height(0.0), heading)));
    tries.find(|&(pos, heading)| !aground(pos, heading)).unwrap_or((pos, heading))
}

/// Whether the land is in one of the balls of what hangs from her cranes.
fn strikes(pos: Vec3, heading: f32, hung: &[(Vec3, f32)]) -> bool {
    let turn = Turn3::about_z(heading);
    hung.iter().any(|(at, round)| seabed::solid(pos + turn.apply(*at), *round))
}

/// Whether a boat may not be at a place with a heading.
type Held<'a> = &'a dyn Fn(Vec3, f32) -> bool;

/// The way off the ground for her at a heading, and with a `step` she would
/// make one that does not take her back: at once where it is a hand's breadth,
/// and a scrape of a step toward it where it is farther. None when it is
/// farther than she can be dragged, or is into the rig, by `decked`.
fn slide(pos: Vec3, heading: f32, step: Vec3, held: Held, decked: Held) -> Option<Vec3> {
    if step == Vec3::ZERO && !held(pos, heading) {
        return Some(Vec3::ZERO);
    }
    [0.15, 0.4, 0.8, 2.0, 4.0, 8.0, 14.0, 20.0, 28.0].into_iter().find_map(|far| {
        (0..16)
            .map(|way| Vec2::from_angle(way as f32 * TAU / 16.0).at_height(0.0))
            .filter(|way| way.dot(step) >= 0.0 && !held(pos + *way * far, heading))
            .find_map(|way| {
                let off = way * if far > 1.0 { SCRAPE } else { far };
                // The ground gives a little under her, and the rig's decks never do.
                if !decked(pos + off, heading) || decked(pos, heading) && step != Vec3::ZERO {
                    return Some(off);
                }
                (step == Vec3::ZERO && far < 5.0).then_some(way * far)
            })
    })
}

/// One step of the boat, under a hand at its helm or none. What is `hung` from her
/// cranes, as balls in her frame, the land stops as it does her keel, unless some of
/// it is in the land already: that never holds her.
pub fn steer(craft: &mut Craft, input: &Input, stats: &Stats, tuning: &BoatTuning, hung: &[(Vec3, f32)]) {
    let hung = if strikes(craft.pos, craft.heading, hung) { &[] } else { hung };
    let held = |pos: Vec3, heading: f32| aground(pos, heading) || strikes(pos, heading, hung);
    go(craft, input, stats.speed, (tuning.response, tuning.turn, tuning.turn_still), &held, &decked);
}

/// One step of a boat under a hand, whichever she is: at `top` speed at the most, with
/// how she answers, the share of the speed asked for that she gains a step and the
/// radians a second she turns at full speed and at a stand. `held` says where she may
/// not be.
pub(crate) fn go(craft: &mut Craft, input: &Input, top: f32, (response, turns, turns_still): (f32, f32, f32), held: Held, decked: Held) {
    let ahead = facing(craft.heading, 0.0);
    let way = craft.vel.dot(ahead);
    let throttle = -input.axis_y();
    let wanted = top * if throttle < 0.0 { throttle / 3.0 } else { throttle };
    let way = way + (wanted - way) * response;
    // The rudder bites with the water past it, and slower than that a jet at
    // her bow brings her round, so she turns on the spot among the corals.
    // Astern both go the other way, as a wheel does.
    let bite = (way / top).clamp(-0.4, 1.0);
    let still = turns_still * (1.0 - way.abs() / BOW_JET).max(0.0);
    let still = if way < -4.0 { -still } else { still };
    let turn = input.axis_x() * (bite * turns + still) * DT;
    craft.lean.x += (-input.axis_x() * bite * 0.05 - craft.lean.x) * 0.05;
    let heading = wrapped(craft.heading + turn);
    if turn != 0.0 {
        // Where the ground is in the way of her bow or her stern, she slides
        // off it as she comes round, so no shore holds her for good.
        if let Some(off) = slide(craft.pos, heading, Vec3::ZERO, held, decked) {
            craft.heading = heading;
            craft.pos = craft.pos + off;
        }
    }
    // Drift to the side dies out fast.
    let side = aside(craft.heading);
    let slip = craft.vel.dot(side) * 0.94;
    craft.vel = facing(craft.heading, 0.0) * way + side * slip;
    craft.vel.z = 0.0;
    if craft.vel.length() < 0.05 {
        craft.vel = Vec3::ZERO;
    }
    let step = craft.vel * DT;
    if step == Vec3::ZERO || !held(craft.pos + step, craft.heading) {
        craft.pos = craft.pos + step;
    } else if let Some(along) = slide(craft.pos, craft.heading, step, held, decked) {
        // Along the shore, scraping.
        craft.pos = craft.pos + along;
        craft.vel = craft.vel * 0.97;
    } else {
        craft.vel = craft.vel * -0.2;
    }
    craft.prop = (craft.prop + (way.abs() * 0.4) as u32) % 256;
}

/// What of the boat has a lit screen, or a ring under a press, and no lamp.
const SCREENS: [&str; 3] = ["boat_desks", "terminal", "bench"];

/// The boat's part of a scene. `inside` is whether the eye is in the
/// wheelhouse, whose panes would hide the view, and `shine` how strongly its
/// lamps shine, and its screens, which the lamp key leaves on. `wheel` is how
/// her wheel is turned.
pub fn draw(craft: &Craft, d: &mut DrawList, part: Part, tick: u32, inside: bool, wheel: Turn3, shine: (f32, f32)) {
    let pose = pose(craft, tick);
    let mut solid = |name: &'static str, at: Vec3, own: Turn3| {
        let shine = if SCREENS.contains(&name) { shine.1 } else { shine.0 };
        pieces::draw(d, name, pose.to_world(at), pose.turn * own, 1.0, shine, ("boat", craft.id));
    };
    let whole = Turn3::NONE;
    let turned = |axis: Vec3, share: f32| Turn3::about(axis, share * TAU);
    if part != Part::Over {
        solid("boat_keel", Vec3::ZERO, whole);
        let spin = turned(vec3(1.0, 0.0, 0.0), craft.prop as f32 / 256.0);
        solid("boat_screw", vec3(-90.0, 0.0, -8.0), spin);
    }
    // In the water and out of it, for an eye under it sees where to climb: over it only
    // what is out of the water, or the rest would lie on a sub that floats before it.
    solid("boat_ladder_top", Vec3::ZERO, whole);
    if part != Part::Over {
        solid("boat_ladder", Vec3::ZERO, whole);
    }
    for (x, half) in ROPES {
        let (at, turn) = (vec3(x, 0.0, 0.0), turned(vec3(0.0, 0.0, 1.0), half));
        solid("boat_rope_top", at, turn);
        if part != Part::Over {
            solid("boat_rope", at, turn);
        }
    }
    if part != Part::Under {
        for name in [
            "boat_hull", "boat_hull_2", PAINT[craft.look.paint as usize], "boat_house", "boat_house_2", "boat_desks", "boat_rails",
            "boat_gear", "boat_gear_2", "boat_stores", "boat_stores_2",
        ] {
            solid(name, Vec3::ZERO, whole);
        }
        if !inside {
            solid("boat_glass", Vec3::ZERO, whole);
        }
        // Each with its back to the bulwark and its front to the deck.
        solid("terminal", vec3(-2.0, -20.5, DECK), Turn3::about_z(FRAC_PI_2));
        for (name, x) in [("bench", -14.0), ("locker", -30.0), ("locker", -38.5)] {
            solid(name, vec3(x, 20.0, DECK), Turn3::about_z(-FRAC_PI_2));
        }
        for side in [-16.8, 16.8] {
            solid("life_ring", vec3(7.5, side, 22.5), whole);
        }
        solid("boat_wheel", WHEEL, wheel);
        let radar = Turn3::about_z((tick % 180) as f32 / 180.0 * TAU);
        solid("boat_radar", vec3(13.4, 0.0, 53.5), radar);
        solid("boat_crane", vec3(-52.0, -20.0, DECK), Turn3::about_z(-1.1));
        solid("boat_davit", vec3(-67.0, 18.0, DECK), Turn3::about_z(FRAC_PI_2));
    }
}
