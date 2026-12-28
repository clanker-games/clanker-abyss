//! The GRAMPUS, the large sub: 360 units long and 72 across, two decks of
//! rooms, a helm in the bow, a pool to dive from and a bay in the belly for a
//! small sub. Its plan is here; how it is drawn is in [`super::draw`].
//!
//! ```text
//! upper   ENGINE | POWER | WORKSHOP | COMMAND | HELM >
//! lower   PUMPS  | HOLD  |   BAY    |  DIVE   |
//! ```

use std::f32::consts::FRAC_PI_2;

use engine::prelude::*;

use super::deck::{Deck, Door, Ladder, Room, Stand, Through};
use super::fit::{Fits, Fitting};
use super::interior::{Side, What, Window};
use super::station::{Post, Station};

pub const LONG: f32 = 360.0;
/// Half its breadth, and half its height.
pub const HALF: f32 = 36.0;

/// The floors of its two decks, and how high a deck is.
pub const UPPER: f32 = 2.0;
pub const LOWER: f32 = -24.0;
pub const HIGH: f32 = 22.0;

pub const HELM: usize = 0;
pub const COMMAND: usize = 1;
pub const WORKSHOP: usize = 2;
pub const POWER: usize = 3;
pub const ENGINE: usize = 4;
pub const DIVE: usize = 5;
pub const BAY: usize = 6;
pub const HOLD: usize = 7;
pub const PUMPS: usize = 8;

const fn room(title: &'static str, x: (f32, f32), half: f32, floor: f32) -> Room {
    Room {
        title,
        x,
        y: (-half, half),
        floor,
        ceiling: floor + HIGH,
    }
}

pub const ROOMS: [Room; 9] = [
    room("HELM", (116.0, 156.0), 18.0, UPPER),
    room("COMMAND", (52.0, 112.0), 26.0, UPPER),
    room("WORKSHOP", (-16.0, 48.0), 26.0, UPPER),
    room("POWER", (-76.0, -20.0), 26.0, UPPER),
    room("ENGINE", (-140.0, -80.0), 26.0, UPPER),
    room("DIVE ROOM", (64.0, 112.0), 26.0, LOWER),
    room("BAY", (-28.0, 60.0), 26.0, LOWER),
    room("HOLD", (-96.0, -32.0), 26.0, LOWER),
    room("PUMPS", (-140.0, -100.0), 26.0, LOWER),
];

const fn door(x: f32, rooms: (usize, usize)) -> Door {
    Door {
        at: vec2(x, 0.0),
        through: Through::X,
        thick: 2.0,
        rooms,
    }
}

pub const DOORS: [Door; 7] = [
    door(114.0, (HELM, COMMAND)),
    door(50.0, (COMMAND, WORKSHOP)),
    door(-18.0, (WORKSHOP, POWER)),
    door(-78.0, (POWER, ENGINE)),
    door(62.0, (DIVE, BAY)),
    door(-30.0, (BAY, HOLD)),
    door(-98.0, (HOLD, PUMPS)),
];

pub const LADDERS: [Ladder; 3] = [
    Ladder { at: vec2(104.0, -18.0), rooms: (DIVE, COMMAND) },
    Ladder { at: vec2(40.0, -20.0), rooms: (BAY, WORKSHOP) },
    Ladder { at: vec2(-120.0, 0.0), rooms: (PUMPS, ENGINE) },
];

const fn stand(room: usize, x: (f32, f32), y: (f32, f32)) -> Stand {
    Stand { room, x, y }
}

/// Everything that stands aboard, each with what it is by the same place in
/// [`WHATS`]. The bay's pool is the last, there only with a docking bay.
pub const STANDS: [Stand; 20] = [
    stand(HELM, (150.0, 156.0), (-10.0, 10.0)),
    stand(COMMAND, (76.0, 92.0), (-8.0, 8.0)),
    stand(COMMAND, (60.0, 72.0), (20.0, 26.0)),
    stand(COMMAND, (60.0, 72.0), (-26.0, -20.0)),
    stand(WORKSHOP, (10.0, 34.0), (20.0, 26.0)),
    stand(WORKSHOP, (-12.0, 0.0), (20.0, 26.0)),
    stand(WORKSHOP, (-14.0, 14.0), (-26.0, -16.0)),
    stand(POWER, (-56.0, -40.0), (-8.0, 8.0)),
    stand(POWER, (-34.0, -24.0), (20.0, 26.0)),
    stand(ENGINE, (-134.0, -90.0), (-24.0, -10.0)),
    stand(ENGINE, (-134.0, -90.0), (10.0, 24.0)),
    stand(DIVE, (74.0, 94.0), (6.0, 22.0)),
    stand(DIVE, (70.0, 84.0), (-26.0, -20.0)),
    stand(HOLD, (-88.0, -70.0), (10.0, 26.0)),
    stand(HOLD, (-60.0, -40.0), (10.0, 26.0)),
    stand(PUMPS, (-136.0, -124.0), (-26.0, -10.0)),
    stand(PUMPS, (-136.0, -124.0), (10.0, 26.0)),
    stand(BAY, (45.0, 60.0), (11.0, 26.0)),
    stand(COMMAND, (TOP_HATCH.x - 2.6, TOP_HATCH.x + 2.6), (TOP_HATCH.y - 4.2, TOP_HATCH.y - 3.1)),
    stand(BAY, (-14.0, 42.0), (-14.0, 14.0)),
];

pub const WHATS: [What; 20] = [
    What::Console,
    What::Chart,
    What::Console,
    What::Console,
    What::Bench,
    What::Locker,
    What::Bunk,
    What::Core,
    What::Console,
    What::Engine,
    What::Engine,
    What::Pool,
    What::Suits,
    What::Crates,
    What::Crates,
    What::Pump,
    What::Pump,
    What::Cradle,
    What::TopHatch,
    What::Pool,
];

/// What stands aboard as she is fitted: the medbay is where the bunks were.
pub fn whats(fits: &Fits) -> &'static [What] {
    const FITTED: [What; 20] = {
        let mut whats = WHATS;
        whats[6] = What::Medbay;
        whats
    };
    if fits.has(Fitting::Medbay) { &FITTED } else { &WHATS }
}

/// The deck with a docking bay's pool in the belly, and with a floor there.
pub const WITH_BAY: Deck<'static> = Deck {
    rooms: &ROOMS,
    doors: &DOORS,
    ladders: &LADDERS,
    stands: &STANDS,
};
pub const NO_BAY: Deck<'static> = Deck {
    stands: STANDS.split_at(STANDS.len() - 1).0,
    ..WITH_BAY
};

pub const fn deck(bay: bool) -> Deck<'static> {
    if bay { WITH_BAY } else { NO_BAY }
}

const fn station(post: Post, x: f32, y: f32, floor: f32, facing: f32) -> Station {
    Station {
        post,
        feet: vec3(x, y, floor),
        facing,
    }
}

/// Every station. Those of a fitting, the medbay and the bay, are there only
/// with it: see `fit::Fitting`.
pub const STATIONS: [Station; 14] = [
    station(Post::Helm, 145.0, 0.0, UPPER, 0.0),
    station(Post::Guns, 66.0, 16.0, UPPER, FRAC_PI_2),
    station(Post::Refit, 66.0, -16.0, UPPER, -FRAC_PI_2),
    station(Post::Bench, 22.0, 16.0, UPPER, FRAC_PI_2),
    station(Post::Stores, -6.0, 16.0, UPPER, FRAC_PI_2),
    station(Post::Medbay, 0.0, -12.0, UPPER, -FRAC_PI_2),
    station(Post::Damage, -29.0, 16.0, UPPER, FRAC_PI_2),
    station(Post::Hatch, 84.0, 1.0, LOWER, FRAC_PI_2),
    station(Post::Suits, 77.0, -16.0, LOWER, -FRAC_PI_2),
    station(Post::Bay, 14.0, -20.0, LOWER, FRAC_PI_2),
    station(Post::Stores, -50.0, 6.0, LOWER, FRAC_PI_2),
    station(Post::Chart, 84.0, 12.0, UPPER, -FRAC_PI_2),
    station(Post::Cradle, 52.5, 7.0, LOWER, FRAC_PI_2),
    station(Post::Hatch, TOP_HATCH.x, TOP_HATCH.y, UPPER, -FRAC_PI_2),
];

/// Her stations as she is fitted: the medbay's and the bay's only with them.
pub fn stations(fits: &Fits) -> Vec<Station> {
    (STATIONS.into_iter())
        .filter(|station| match station.post {
            Post::Medbay => fits.has(Fitting::Medbay),
            Post::Bay => fits.has(Fitting::DockingBay),
            Post::Bench => fits.has(Fitting::Workshop),
            _ => true,
        })
        .collect()
}

/// Where a diver comes out under the hull by the dive room's pool, and takes
/// hold of it from the water; and by the side and the top, for when she lies
/// on the floor.
pub const HATCH_OUT: Vec3 = vec3(84.0, 14.0, -46.0);
pub const WAYS_OUT: [Vec3; 4] =
    [HATCH_OUT, vec3(84.0, 46.0, -6.0), vec3(84.0, -46.0, -6.0), vec3(84.0, 0.0, 46.0)];

/// The top hatch: in the ceiling of the command room, over its ladder, and in her back.
/// `in_hatch` of `rooms.mesh` and the hatch of `grampus` stand here, so change them
/// together.
pub const TOP_HATCH: Vec2 = vec2(96.0, 0.0);
/// Where its mouth is in her back.
pub const TOP_MOUTH: Vec3 = vec3(TOP_HATCH.x, TOP_HATCH.y, 36.0);
/// Where one is who comes out of it into the water over her back.
const OVER_HER: Vec3 = vec3(TOP_HATCH.x, TOP_HATCH.y, 50.0);
/// How far to a side and how high over her middle one is who comes out by it and drops
/// into the water beside her, because there is none over it.
const SHOULDER: Vec3 = vec3(90.0, 43.0, 17.0);

/// The way out nearest a place in the water, in her own frame.
pub fn way_by(at: Vec3) -> Vec3 {
    let far = |way: &Vec3| (*way - at).length();
    WAYS_OUT.into_iter().min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(HATCH_OUT)
}

/// Whether a way out is that of the top hatch, whose ladder is on the upper deck. All the
/// others are the dive room's.
pub fn is_top(way: Vec3) -> bool {
    way.z > 30.0
}

/// The hatch inside that a way out leads to.
pub fn hatch_of(way: Vec3) -> Option<&'static Station> {
    let floor = if is_top(way) { UPPER } else { LOWER };
    STATIONS.iter().find(|station| station.post == Post::Hatch && station.feet.z == floor)
}

/// The ways out for one who goes by the hatch at `feet`, best first, in her own frame.
/// `skin` is how high a swimmer may be there. By the top hatch it is over her back, or
/// beside her where that is out of the water; and by any other when those are shut.
pub fn ways_from(feet: Vec3, skin: f32) -> Vec<Vec3> {
    let mut ways = WAYS_OUT.to_vec();
    if feet.z > LOWER + 1.0 {
        let beside = |side: f32| vec3(SHOULDER.x, SHOULDER.y * side, SHOULDER.z.min(skin));
        ways.splice(0..0, [OVER_HER, beside(1.0), beside(-1.0)]);
    }
    ways
}

/// How far a place in her own frame is out of her hull, and under 0 in it.
/// The balls of [`BALLS`] with the hull between them.
pub fn out_of(at: Vec3) -> f32 {
    let (first, last) = (BALLS[0], BALLS[BALLS.len() - 1]);
    let along = at.x.clamp(first.0, last.0);
    let next = BALLS.iter().position(|ball| ball.0 >= along).unwrap_or(BALLS.len() - 1).max(1);
    let (a, b) = (BALLS[next - 1], BALLS[next]);
    let radius = a.1 + (b.1 - a.1) * (along - a.0) / (b.0 - a.0);
    (at - vec3(along, 0.0, 0.0)).length() - radius
}

/// The way out of her hull that is shortest from a place in it, in her own
/// frame.
pub fn outward(at: Vec3) -> Vec3 {
    let along = at.x.clamp(BALLS[0].0, BALLS[BALLS.len() - 1].0);
    let off = at - vec3(along, 0.0, 0.0);
    if off.length() < 0.01 { vec3(0.0, 1.0, 0.0) } else { off * (1.0 / off.length()) }
}

/// Whether a place in her own frame is inside: in a room, a doorway or on a
/// ladder between two decks.
pub fn within(at: Vec3) -> bool {
    at.x > -141.0 && at.x < 157.0 && at.y.abs() < 26.5 && at.z > LOWER - 1.0 && at.z < UPPER + HIGH + 1.0
}

/// The middle of the helm's desk, on the floor.
pub const HELM_DESK: Vec3 = vec3(153.0, 0.0, UPPER);

/// The eyes of whoever is at the guns: over the sail, and under her keel between the bay
/// and the dive hatch, where `grampus` has its glass.
pub const PERISCOPE: Vec3 = vec3(48.0, 0.0, 66.0);
pub const BELLY_EYE: Vec3 = vec3(59.0, 0.0, -50.0);
/// Where a torpedo leaves her that is aimed from the one and from the other.
pub const SAIL_TUBE: Vec3 = vec3(48.0, 0.0, 60.0);
pub const BELLY_TUBE: Vec3 = vec3(59.0, 0.0, -46.0);

/// Where a sub in the bay hangs, and where it is let go under the hull.
pub const BAY_HANG: Vec3 = vec3(14.0, 0.0, -26.0);
pub const BAY_DROP: Vec3 = vec3(14.0, 0.0, -56.0);

/// Where the walking suit stands in its cradle, in the fore corner of the bay, its
/// face to the room, and where it is let go: through the floor there, or beside her
/// hull when she lies too low for that.
pub const CRADLE_HANG: Vec3 = vec3(52.5, 19.0, LOWER + 9.0);
pub const CRADLE_DROPS: [Vec3; 3] = [vec3(52.5, 18.0, -52.0), vec3(52.5, 50.0, -12.0), vec3(52.5, -50.0, -12.0)];

const fn window(room: usize, side: Side, along: (f32, f32), z: (f32, f32)) -> Window {
    Window { room, side, along, z, hatch: false }
}

pub const WINDOWS: [Window; 11] = [
    window(HELM, Side::Fore, (-15.0, 15.0), (UPPER + 7.0, UPPER + 20.0)),
    window(HELM, Side::Left, (124.0, 148.0), (UPPER + 8.0, UPPER + 19.0)),
    window(HELM, Side::Right, (124.0, 148.0), (UPPER + 8.0, UPPER + 19.0)),
    window(COMMAND, Side::Left, (80.0, 96.0), (UPPER + 9.0, UPPER + 17.0)),
    window(COMMAND, Side::Right, (80.0, 104.0), (UPPER + 9.0, UPPER + 17.0)),
    window(WORKSHOP, Side::Left, (20.0, 34.0), (UPPER + 9.0, UPPER + 17.0)),
    window(WORKSHOP, Side::Right, (12.0, 32.0), (UPPER + 11.0, UPPER + 18.0)),
    window(DIVE, Side::Right, (96.0, 108.0), (LOWER + 8.0, LOWER + 17.0)),
    window(BAY, Side::Left, (-6.0, 24.0), (LOWER + 9.0, LOWER + 17.0)),
    window(BAY, Side::Right, (-6.0, 24.0), (LOWER + 9.0, LOWER + 17.0)),
    window(HOLD, Side::Left, (-72.0, -56.0), (LOWER + 9.0, LOWER + 16.0)),
];

/// The balls the hull is to the floor and the rocks, from stern to bow: how
/// far along, and how wide.
pub const BALLS: [(f32, f32); 7] = [
    (-150.0, 24.0),
    (-108.0, 34.0),
    (-56.0, 36.0),
    (0.0, 36.0),
    (56.0, 36.0),
    (108.0, 34.0),
    (152.0, 26.0),
];

/// Her bottom, to what grows under her: the hull, the planes at her bow, the fin
/// under her stern, and a screw's pod to each side of it.
pub const BOTTOMS: &[(Vec3, Vec3, f32)] = &[
    (vec3(-130.0, 0.0, -39.0), vec3(140.0, 0.0, -39.0), 40.0),
    (vec3(95.0, -40.0, -39.0), vec3(95.0, 40.0, -39.0), 14.0),
    (vec3(-172.0, 0.0, -49.0), vec3(-150.0, 0.0, -49.0), 12.0),
    (vec3(-172.0, -46.0, -27.0), vec3(-107.0, -46.0, -27.0), 14.0),
    (vec3(-172.0, 46.0, -27.0), vec3(-107.0, 46.0, -27.0), 14.0),
];
