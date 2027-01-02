//! The rig: where a new crew begins, and where every craft comes home to be fitted out.
//!
//! It stands on legs at the east edge of the reef, with the shallows under its west side
//! and deep water under its drydock. It looks like an oil rig and is none: what would be
//! the derrick is the mast that talks to orbit, and it runs on the wind. It is a
//! [`Craft`] that never moves, so one walks on it, climbs aboard it and is kept there as
//! on a boat: `At::Deck` with its id. [`Crafts::rig`] is it, and every world has one.
//!
//! Its frame has its middle at [`AT`] on the waterline, +x to the east and +y to the
//! south. [`BLOCKS`] is what one walks on and is stopped by, [`STATIONS`] what one does
//! there. The sea knows it by itself: [`in_rig`] is part of `seabed::solid`, so rock and
//! rig stop the same things, and [`meets`] keeps the boats off it, which are too long to
//! be told by a few places of their keels. The drydock is the water between its quay and
//! its outer pier, [`in_dock`]. Its solids are `assets/rig.mesh`, from
//! `scripts/art_rig.py`, to the same measures: change both together.

use std::f32::consts::{PI, TAU};

use engine::prelude::*;

use crate::craft::fit::Stats;
use crate::craft::{Block, Craft, CraftKind, Crafts, Does, Part, Sight, Station, block};
use crate::pieces;
use crate::surface::swell;

/// Its middle, on the surface: on the edge of the reef, 68 deep to the west of it and
/// 125 to 140 to the east.
pub const AT: Vec3 = vec3(3780.0, 4330.0, 0.0);

/// Its name for players.
pub const NAME: &str = "RIG";

/// The height of its work deck, which is a boat's, so one climbs aboard as on a boat; how
/// thick that is; and its top deck.
pub const DECK: f32 = 9.0;
const UNDER: f32 = 4.0;
pub const TOP: f32 = 64.0;
const TOP_UNDER: f32 = 60.0;

/// The work deck, seen from above: from and to.
const WORK: ((f32, f32), (f32, f32)) = ((-130.0, 8.0), (-92.0, 92.0));
/// How much of it the top deck is over.
const ROOFED: f32 = -46.0;
/// The quay along the drydock, the pier across from it, and how far both go to the north
/// and the south.
const QUAY: (f32, f32) = (-8.0, 8.0);
const PIER: (f32, f32) = (118.0, 134.0);
const LONG: f32 = 150.0;

/// The middle of the drydock, in the rig's frame.
pub const DOCK: Vec3 = vec3(63.0, 0.0, 0.0);
/// How deep under the surface one may lie in it, which is down to the floor, for the
/// walking suit stands there; and how fast one may still drift.
const DOCK_DEEP: f32 = 150.0;
const DOCK_STILL: f32 = 9.0;

/// Its legs, from the floor up to the top deck or to the work deck, and how thick they are.
pub const HIGH_LEGS: [(f32, f32); 4] = [(-118.0, -80.0), (-118.0, 80.0), (-56.0, -80.0), (-56.0, 80.0)];
pub const LOW_LEGS: [(f32, f32); 10] = [
    (-2.0, -140.0),
    (-2.0, -70.0),
    (-2.0, 0.0),
    (-2.0, 70.0),
    (-2.0, 140.0),
    (126.0, -140.0),
    (126.0, -70.0),
    (126.0, 0.0),
    (126.0, 70.0),
    (126.0, 140.0),
];
pub const LEG: f32 = 7.0;

/// The bars between the legs under the water: from, to and how thick.
type Bar = ((f32, f32, f32), (f32, f32, f32), f32);
const BARS: &[Bar] = &[
    ((-118.0, -80.0, -16.0), (-56.0, -80.0, -16.0), 2.6),
    ((-118.0, 80.0, -16.0), (-56.0, 80.0, -16.0), 2.6),
    ((-56.0, -80.0, -16.0), (-2.0, -70.0, -16.0), 2.6),
    ((-56.0, 80.0, -16.0), (-2.0, 70.0, -16.0), 2.6),
    ((-2.0, -140.0, -16.0), (-2.0, 140.0, -16.0), 2.6),
    ((126.0, -140.0, -16.0), (126.0, 140.0, -16.0), 2.6),
    ((-2.0, -140.0, -78.0), (-2.0, -70.0, -20.0), 2.2),
    ((-2.0, 0.0, -78.0), (-2.0, -70.0, -20.0), 2.2),
    ((-2.0, 0.0, -78.0), (-2.0, 70.0, -20.0), 2.2),
    ((-2.0, 140.0, -78.0), (-2.0, 70.0, -20.0), 2.2),
    ((126.0, -140.0, -78.0), (126.0, -70.0, -20.0), 2.2),
    ((126.0, 0.0, -78.0), (126.0, -70.0, -20.0), 2.2),
    ((126.0, 0.0, -78.0), (126.0, 70.0, -20.0), 2.2),
    ((126.0, 140.0, -78.0), (126.0, 70.0, -20.0), 2.2),
];

/// The stairs from the work deck to the top deck: where they are across, the end they
/// begin at, how long a step is and how high.
const STAIRS: (f32, f32) = (-46.0, -34.0);
const STAIR_FROM: f32 = 44.0;
const STAIR_LONG: f32 = 7.0;
const STAIR_STEPS: usize = 12;
const STAIR_HIGH: f32 = (TOP - DECK) / STAIR_STEPS as f32;

/// How high a rail and a bulwark are over their deck.
const RAIL: f32 = 5.5;

const fn leg(at: (f32, f32), top: f32) -> Block {
    block((at.0 - LEG, at.0 + LEG), (at.1 - LEG, at.1 + LEG), (-200.0, top))
}

/// A step of the stairs: solid under the first few, for nobody fits there.
const fn stair(n: usize) -> Block {
    let to = STAIR_FROM - n as f32 * STAIR_LONG;
    let top = DECK + (n + 1) as f32 * STAIR_HIGH;
    block(STAIRS, (to - STAIR_LONG, to), (if n < 4 { DECK } else { top - 3.0 }, top))
}

/// The rail to one side of a step.
const fn banister(n: usize, x: (f32, f32)) -> Block {
    let Block { min, max } = stair(n);
    block(x, (min.y, max.y), (max.z, max.z + 8.0))
}

pub const BLOCKS: &[Block] = &[
    // The decks: the work deck, the quay's two ends and the pier.
    block(WORK.0, WORK.1, (UNDER, DECK)),
    block(QUAY, (-LONG, WORK.1.0), (UNDER, DECK)),
    block(QUAY, (WORK.1.1, LONG), (UNDER, DECK)),
    block(PIER, (-LONG, LONG), (UNDER, DECK)),
    // The top deck, and the landing of its stairs.
    block((WORK.0.0, ROOFED), WORK.1, (TOP_UNDER, TOP)),
    block(STAIRS, (-54.0, -40.0), (TOP_UNDER, TOP)),
    // The legs.
    leg(HIGH_LEGS[0], TOP_UNDER),
    leg(HIGH_LEGS[1], TOP_UNDER),
    leg(HIGH_LEGS[2], TOP_UNDER),
    leg(HIGH_LEGS[3], TOP_UNDER),
    leg(LOW_LEGS[0], UNDER),
    leg(LOW_LEGS[1], UNDER),
    leg(LOW_LEGS[2], UNDER),
    leg(LOW_LEGS[3], UNDER),
    leg(LOW_LEGS[4], UNDER),
    leg(LOW_LEGS[5], UNDER),
    leg(LOW_LEGS[6], UNDER),
    leg(LOW_LEGS[7], UNDER),
    leg(LOW_LEGS[8], UNDER),
    leg(LOW_LEGS[9], UNDER),
    // The rails of the work deck, with a wide gate in the west, over the reef, and one in
    // the south to dive from. The drydock's side has a kerb and no rail.
    block((-130.0, -128.2), (-92.0, -36.0), (DECK, DECK + RAIL)),
    block((-130.0, -128.2), (22.0, 92.0), (DECK, DECK + RAIL)),
    block((-130.0, -8.0), (-92.0, -90.2), (DECK, DECK + RAIL)),
    block((-130.0, -26.0), (90.2, 92.0), (DECK, DECK + RAIL)),
    // The rails of the top deck, and of the landing.
    block((-130.0, -128.8), (-92.0, 92.0), (TOP, TOP + 8.0)),
    block((-130.0, -46.0), (-92.0, -90.8), (TOP, TOP + 8.0)),
    block((-130.0, -46.0), (90.8, 92.0), (TOP, TOP + 8.0)),
    block((-47.2, -46.0), (-92.0, -54.0), (TOP, TOP + 8.0)),
    block((-47.2, -46.0), (-40.0, 92.0), (TOP, TOP + 8.0)),
    block((-35.2, -34.0), (-54.0, -40.0), (TOP, TOP + 8.0)),
    block((-46.0, -34.0), (-54.0, -52.8), (TOP, TOP + 8.0)),
    // The stairs, and the rail on their open side.
    stair(0),
    stair(1),
    stair(2),
    stair(3),
    stair(4),
    stair(5),
    stair(6),
    stair(7),
    stair(8),
    stair(9),
    stair(10),
    stair(11),
    banister(2, (-35.2, -34.0)),
    banister(3, (-35.2, -34.0)),
    banister(4, (-35.2, -34.0)),
    banister(5, (-35.2, -34.0)),
    banister(6, (-35.2, -34.0)),
    banister(7, (-35.2, -34.0)),
    banister(8, (-35.2, -34.0)),
    banister(9, (-35.2, -34.0)),
    banister(10, (-35.2, -34.0)),
    banister(11, (-35.2, -34.0)),
    // On the work deck: the order terminal, the bench, the lockers, the chart table, the
    // drydock's console, and what is stacked under the top deck.
    block((-24.0, -16.0), (-90.0, -82.0), (DECK, 24.0)),
    block((-88.0, -72.0), (-90.0, -82.0), (DECK, 17.0)),
    block((-108.0, -92.0), (-90.0, -82.5), (DECK, 20.0)),
    block((-91.0, -77.0), (-16.0, -6.0), (DECK, 16.0)),
    block((-1.0, 5.0), (-38.0, -26.0), (DECK, 18.0)),
    block((-126.0, -100.0), (22.0, 66.0), (DECK, 27.0)),
    block((-92.0, -76.0), (24.0, 52.0), (DECK, 22.0)),
    block((-94.0, -70.0), (68.0, 88.0), (DECK, 23.0)),
    // The feet of the gantry over the drydock.
    block((-6.0, 2.0), (66.0, 74.0), (DECK, 100.0)),
    block((-6.0, 2.0), (136.0, 144.0), (DECK, 100.0)),
    block((122.0, 130.0), (66.0, 74.0), (DECK, 100.0)),
    block((122.0, 130.0), (136.0, 144.0), (DECK, 100.0)),
    // On the top deck: the cabins, the mast's four feet, the crane and the mill's tower.
    block((-128.0, -104.0), (-60.0, 26.0), (TOP, 98.0)),
    block((-96.0, -90.0), (-48.0, -42.0), (TOP, 110.0)),
    block((-68.0, -62.0), (-48.0, -42.0), (TOP, 110.0)),
    block((-96.0, -90.0), (-20.0, -14.0), (TOP, 110.0)),
    block((-68.0, -62.0), (-20.0, -14.0), (TOP, 110.0)),
    block((-60.0, -50.0), (74.0, 84.0), (TOP, 96.0)),
    block((-122.0, -114.0), (74.0, 82.0), (TOP, 150.0)),
];

/// The chart table, which is read from any side of it.
const CHART: Sight = Sight {
    x: (-91.0, -77.0),
    y: (-16.0, -6.0),
    reach: 16.0,
    aside: 0.75,
    from: block((-110.0, -58.0), (-36.0, 14.0), (DECK, TOP_UNDER)),
};

const fn station(does: Does, at: Vec3, reach: f32) -> Station {
    Station { does, at, reach, to: at, sight: None }
}

/// A ladder: where a swimmer takes hold of it, and where one comes to stand, by
/// [`crate::haul::LADDER`] from its rungs.
const fn ladder(at: Vec3, to: Vec3) -> Station {
    Station { does: Does::Ladder, at, reach: 50.0, to, sight: None }
}

pub const STATIONS: &[Station] = &[
    Station { does: Does::Chart, at: vec3(-84.0, -1.0, DECK), reach: 8.0, to: vec3(-84.0, -1.0, DECK), sight: Some(CHART) },
    station(Does::Orders, vec3(-20.0, -77.0, DECK), 11.0),
    station(Does::Bench, vec3(-80.0, -76.0, DECK), 11.0),
    station(Does::Store, vec3(-100.0, -76.0, DECK), 9.0),
    station(Does::Refit, vec3(-6.0, -32.0, DECK), 11.0),
    // To the reef, by the stations; to the south; out of the drydock, on both its sides;
    // and off the pier.
    ladder(vec3(-133.0, -24.0, -4.0), vec3(-125.6, -24.0, DECK)),
    ladder(vec3(-133.0, 10.0, -4.0), vec3(-125.6, 10.0, DECK)),
    ladder(vec3(-34.0, -95.0, -4.0), vec3(-34.0, -80.0, DECK)),
    ladder(vec3(-17.0, 95.0, -4.0), vec3(-17.0, 87.6, DECK)),
    ladder(vec3(11.0, -16.0, -4.0), vec3(3.6, -16.0, DECK)),
    ladder(vec3(11.0, -112.0, -4.0), vec3(3.6, -112.0, DECK)),
    ladder(vec3(11.0, 112.0, -4.0), vec3(3.6, 112.0, DECK)),
    ladder(vec3(115.0, -16.0, -4.0), vec3(122.4, -16.0, DECK)),
    ladder(vec3(137.0, -36.0, -4.0), vec3(129.6, -36.0, DECK)),
];

/// Where each seat's diver stands who comes aboard, and the way they look: over the open
/// deck to its west gate, with the reef and the cay beyond it, and the desks to the right.
pub const BERTHS: [Vec3; 4] = [
    vec3(-22.0, -46.0, DECK),
    vec3(-28.0, -32.0, DECK),
    vec3(-24.0, -60.0, DECK),
    vec3(-14.0, -36.0, DECK),
];
pub(crate) const BERTHS_LOOK: f32 = 2.9;

/// Its numbers: it goes nowhere, and has all the power it needs.
pub const STATS: Stats = Stats {
    speed: 1.0,
    lift: 0.0,
    hull: 1000,
    rated: 2000.0,
    power: 1000.0,
    makes: 100.0,
    uses: 0.0,
    noise: 0.0,
    lamp: 200.0,
    sonar: 0.0,
    hold: 0,
    torpedoes: 0,
    tubes: 0,
};

/// The ball that holds all of it one may stand on.
pub const BOUND: f32 = 250.0;

/// What of it is at the waterline, seen from above: the work deck, the quay and the pier.
const DECKS: [((f32, f32), (f32, f32)); 3] = [WORK, (QUAY, (-LONG, LONG)), (PIER, (-LONG, LONG))];

/// How far a place is from its decks, seen from above; 0 under or over one.
pub fn off(at: Vec2) -> f32 {
    let at = at - AT.ground();
    let far = |((x0, x1), (y0, y1)): ((f32, f32), (f32, f32))| (at - vec2(at.x.clamp(x0, x1), at.y.clamp(y0, y1))).length();
    DECKS.into_iter().map(far).fold(f32::MAX, f32::min)
}

/// Whether a ball is in what of it is in the water or right over it: its legs, the bars
/// between them and its decks.
pub(crate) fn in_rig(at: Vec3, radius: f32) -> bool {
    let at = at - AT;
    if at.x < -140.0 - radius || at.x > 142.0 + radius || at.y.abs() > LONG + 8.0 + radius || at.z > DECK + radius {
        return false;
    }
    let in_leg = |&(x, y): &(f32, f32)| (at.ground() - vec2(x, y)).length() < LEG + radius;
    if HIGH_LEGS.iter().chain(&LOW_LEGS).any(in_leg) {
        return true;
    }
    if at.z > UNDER - radius && off(at.ground() + AT.ground()) < radius.max(0.01) {
        return true;
    }
    BARS.iter().any(|&(a, b, wide)| {
        let (a, b) = (vec3(a.0, a.1, a.2), vec3(b.0, b.1, b.2));
        let way = b - a;
        let t = ((at - a).dot(way) / way.dot(way)).clamp(0.0, 1.0);
        (at - (a + way * t)).length() < wide + radius
    })
}

/// Whether nothing that is laid on the floor may stand at a place, `room` wide: a leg
/// stands there.
pub(crate) fn takes(at: Vec2, room: f32) -> bool {
    let at = at - AT.ground();
    HIGH_LEGS.iter().chain(&LOW_LEGS).any(|&(x, y)| (at - vec2(x, y)).length() < LEG + 3.0 + room)
}

/// Whether a boat would be in one of its decks who lies at a place with this heading:
/// `long` is how far her stern and her bow are from there, and `wide` half her beam.
pub(crate) fn meets(pos: Vec3, heading: f32, long: (f32, f32), wide: f32) -> bool {
    let at = pos.ground() - AT.ground();
    if at.length() > 400.0 {
        return false;
    }
    let (sin, cos) = trig::sin_cos(heading);
    let (ahead, aside) = (vec2(cos, sin), vec2(-sin, cos));
    let middle = at + ahead * ((long.0 + long.1) / 2.0);
    let half = (long.1 - long.0) / 2.0;
    DECKS.iter().any(|&((x0, x1), (y0, y1))| {
        let to = middle - vec2((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let (hx, hy) = ((x1 - x0) / 2.0, (y1 - y0) / 2.0);
        // Two boxes are apart if they are so along a side of either.
        let apart = |axis: Vec2| {
            let hers = half * axis.dot(ahead).abs() + wide * axis.dot(aside).abs();
            to.dot(axis).abs() > hx * axis.x.abs() + hy * axis.y.abs() + hers
        };
        ![vec2(1.0, 0.0), vec2(0.0, 1.0), ahead, aside].into_iter().any(apart)
    })
}

/// Whether a place is in the drydock.
pub fn in_dock(at: Vec3) -> bool {
    let at = at - AT;
    at.x > QUAY.1 && at.x < PIER.0 && at.y.abs() < LONG && at.z > -DOCK_DEEP && at.z < 30.0
}

impl Crafts {
    /// The rig: every world has it.
    pub fn rig(&self) -> &Craft {
        (self.list.iter().find(|craft| craft.kind == CraftKind::Rig)).expect("every world has the rig")
    }

    /// The boat, the TENDER, once the crew has bought her.
    pub fn tender(&self) -> Option<&Craft> {
        self.list.iter().find(|craft| craft.kind == CraftKind::Tender)
    }

    /// What the crew lives on: its boat, if it has one, and the rig.
    pub fn homes(&self) -> impl Iterator<Item = &Craft> {
        // As a scenario is set up the rig is not there yet.
        self.tender().into_iter().chain(self.list.iter().find(|craft| craft.kind == CraftKind::Rig))
    }

    /// The one of [`Crafts::homes`] nearest a place.
    pub fn home_by(&self, at: Vec3) -> &Craft {
        let rig = self.rig();
        self.tender().filter(|boat| boat.off(at) <= rig.off(at)).unwrap_or(rig)
    }

    /// Whether an id is the boat's or the rig's.
    pub fn is_home(&self, id: u32) -> bool {
        self.homes().any(|home| home.id == id)
    }

    /// Whether a craft lies still in the rig's drydock.
    pub fn dry_docked(&self, craft: &Craft) -> bool {
        craft.kind != CraftKind::Rig && craft.docked.is_none() && craft.whole() && craft.vel.length() < DOCK_STILL && in_dock(craft.pos)
    }
}

impl Craft {
    /// How far a place is from it: from its middle, and from the decks of the rig, which
    /// is as wide as a harbor.
    pub fn off(&self, at: Vec3) -> f32 {
        match self.kind {
            CraftKind::Rig => vec2(off(at.ground()), at.z).length(),
            _ => (at - self.pos).length(),
        }
    }
}

/// Where it hauls a pod in, in its frame: the ends of its quay and its pier, the crane,
/// and the west side.
pub(crate) const HAULS: [Vec3; 7] = [
    vec3(0.0, -146.0, DECK),
    vec3(0.0, 146.0, DECK),
    vec3(126.0, -146.0, DECK),
    vec3(126.0, 146.0, DECK),
    vec3(126.0, 0.0, DECK),
    vec3(-118.0, 88.0, DECK),
    vec3(-118.0, -88.0, DECK),
];

/// Where a lifter leaves for orbit from: the open deck, in its frame.
pub(crate) const LIFTS: Vec3 = vec3(-22.0, 58.0, DECK);

/// Where one dives off it to the reef, in its frame: by the gate in its west rail.
pub(crate) const TO_THE_REEF: Vec3 = vec3(-138.0, -8.0, 6.0);

/// Where a boat comes down in the drydock, in the rig's frame: clear of the gantry.
pub(crate) const CRADLE: Vec3 = vec3(63.0, -56.0, 0.0);

/// How the title screen sees it, with nobody there: from over the reef, so that the
/// legs stand in the shallows and the mast is whole.
pub(crate) fn title_view(angle: f32) -> (Vec3, Camera3) {
    let eye = AT + vec3(-250.0, 330.0, 34.0);
    (eye, Camera3::look(eye, AT + vec3(-10.0, 0.0, 66.0)).angle(angle))
}

/// What is drawn of it: the solids that are in the water, and those out of it.
const WET: [&str; 7] = [
    "rig_legs_wet", "rig_legs_wet_2", "rig_legs_wet_3", "rig_bars_wet", "rig_bars_wet_2", "rig_ladders_wet", "rig_ladders_wet_2",
];
/// What an eye under the water sees of it over the waves, and the rest.
const LOW: [&str; 10] = [
    "rig_legs", "rig_legs_2", "rig_legs_3", "rig_deck", "rig_deck_2", "rig_ladders", "rig_ladders_2", "rig_ladders_3",
    "rig_fenders", "rig_fenders_3",
];
const DRY: [&str; 20] = [
    "rig_rails", "rig_rails_2", "rig_stairs", "rig_stairs_2", "rig_top", "rig_top_2", "rig_cabins", "rig_cabins_2", "rig_cabins_3",
    "rig_crane", "rig_crane_2", "rig_gantry", "rig_post", "rig_gear", "rig_gear_2", "rig_gear_3", "rig_gear_4",
    "rig_desks", "rig_desks_2", "rig_fenders_2",
];

/// Its part of a scene. `shine` is how strongly a lamp at a place shines, and `lies` what
/// is in the drydock, which the gantry's bridge stands over.
pub fn draw(craft: &Craft, d: &mut DrawList, part: Part, tick: u32, shine: &dyn Fn(Vec3) -> f32, eye: Vec3) {
    let tag = ("rig", craft.id);
    let mut solid = |name: &'static str, at: Vec3, turn: Turn3| pieces::draw_long(d, name, AT + at, turn, shine, tag);
    if part != Part::Over {
        for name in WET {
            solid(name, Vec3::ZERO, Turn3::NONE);
        }
    }
    if part == Part::Under {
        return;
    }
    // From under the water only what is low is seen, and through the waves hardly that.
    let deep = eye.z < swell(eye.ground(), tick);
    for name in LOW {
        solid(name, Vec3::ZERO, Turn3::NONE);
    }
    if deep {
        return;
    }
    for name in DRY {
        solid(name, Vec3::ZERO, Turn3::NONE);
    }
    // Bars so thin would let flecks of sun through the deck they stand on, if they cast a
    // shadow: the engine asks of the few faces nearest the sun alone, its rule 48.
    for name in ["rig_rails_top", "rig_rails_top_2", "rig_mast", "rig_mast_2", "rig_mast_3"] {
        pieces::solid(d, name, AT, pieces::light(name).map_or(0.0, |light| shine(AT + light))).no_shadow().tag(tag.0, tag.1);
    }
    let mut solid = |name: &'static str, at: Vec3, turn: Turn3| pieces::draw_long(d, name, AT + at, turn, shine, tag);
    solid("terminal", vec3(-20.0, -86.0, DECK), Turn3::about_z(PI / 2.0));
    solid("bench", vec3(-80.0, -86.0, DECK), Turn3::about_z(PI / 2.0));
    for x in [-104.0, -96.0] {
        solid("locker", vec3(x, -86.2, DECK), Turn3::about_z(PI / 2.0));
    }
    // The mill turns with the wind, which goes round slowly, and the dish looks about for
    // orbit.
    let turns = (tick % 420) as f32 / 420.0 * TAU;
    solid("rig_mill", MILL, Turn3::about(vec3(0.0, 1.0, 0.0), turns));
    let (looks, _) = trig::sin_cos((tick % 3600) as f32 / 3600.0 * TAU);
    solid("rig_dish", DISH, Turn3::about_z(looks * 1.2));
    // The bridge of the gantry goes to and fro over the drydock, and its hook with it.
    let (along, _) = trig::sin_cos((tick % 5400) as f32 / 5400.0 * TAU);
    let (across, _) = trig::sin_cos((tick % 4200) as f32 / 4200.0 * TAU);
    let bridge = vec3(0.0, 105.0 + along * 26.0, 0.0);
    solid("rig_bridge", bridge, Turn3::NONE);
    solid("rig_hook", bridge + vec3(DOCK.x + across * 30.0, 0.0, 92.0), Turn3::NONE);
}

/// The hub of the mill, and the foot of the dish on the mast's head.
const MILL: Vec3 = vec3(-118.0, 70.0, 152.0);
const DISH: Vec3 = vec3(-79.0, -31.0, 214.0);

/// Where its lamps are: how high over a deck, and what they light.
pub(crate) const LAMPS: [Vec3; 6] = [
    vec3(-20.0, -78.0, 30.0),
    vec3(-86.0, -40.0, 50.0),
    vec3(-86.0, 40.0, 50.0),
    vec3(-14.0, 30.0, 34.0),
    vec3(63.0, 0.0, 84.0),
    vec3(-80.0, 40.0, 90.0),
];
