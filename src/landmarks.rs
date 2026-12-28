//! The large single things of the sea, each put where it stands by hand:
//! arches to swim through, the columns of the great hall, older wrecks. Each
//! is a solid of the assets and a few capsules that stop what would pass
//! through it.

use std::f32::consts::FRAC_PI_2;
use std::sync::OnceLock;

use engine::prelude::*;

use crate::{giants, rig};
use crate::seabed::floor_height;

/// A line from one place to another and how far round it is solid, in the
/// solid's own frame.
type Capsule = ((f32, f32, f32), (f32, f32, f32), f32);

/// A thing where it stands: its solid, its place, its heading, its size, how
/// far it is sunk in the floor, and its capsules.
struct Landmark {
    name: &'static str,
    at: (f32, f32),
    heading: f32,
    scale: f32,
    sunk: f32,
    shape: &'static [Capsule],
}

const ARCH: &[Capsule] = &[
    ((-54.0, 0.0, -4.0), (-50.0, 0.0, 28.0), 13.0),
    ((-50.0, 0.0, 28.0), (-34.0, 0.0, 53.0), 12.0),
    ((-34.0, 0.0, 53.0), (0.0, 0.0, 66.0), 11.0),
    ((0.0, 0.0, 66.0), (34.0, 0.0, 53.0), 11.0),
    ((34.0, 0.0, 53.0), (50.0, 0.0, 28.0), 12.0),
    ((50.0, 0.0, 28.0), (56.0, 0.0, -4.0), 13.0),
];
const COLUMN: &[Capsule] = &[
    ((0.0, 0.0, 0.0), (0.0, 0.0, 10.0), 12.0),
    ((0.0, 0.0, 10.0), (0.0, 0.0, 80.0), 7.0),
    ((0.0, 0.0, 80.0), (0.0, 0.0, 90.0), 12.0),
];
const BOW: &[Capsule] = &[
    ((-34.0, 0.0, 26.0), (24.0, 0.0, 26.0), 33.0),
    ((24.0, 0.0, 30.0), (56.0, 0.0, 34.0), 20.0),
];
const STERN: &[Capsule] = &[
    ((-22.0, 0.0, 28.0), (24.0, 0.0, 28.0), 32.0),
    ((-22.0, 0.0, 60.0), (4.0, 0.0, 84.0), 20.0),
];
const MAST: &[Capsule] = &[((0.0, 0.0, 4.0), (86.0, 0.0, 4.0), 5.0)];

const REEF_ARCH: &[Capsule] = &[
    ((0.0, -26.0, -4.0), (0.0, -24.0, 22.0), 8.0),
    ((0.0, -24.0, 22.0), (0.0, 0.0, 34.0), 7.0),
    ((0.0, 0.0, 34.0), (0.0, 24.0, 22.0), 7.0),
    ((0.0, 24.0, 22.0), (0.0, 26.0, -4.0), 8.0),
];

/// The spine and the pairs of ribs that are whole, near enough.
const RIBS: &[Capsule] = &[
    ((-75.0, 0.0, 14.0), (-45.0, 0.0, 40.0), 4.0),
    ((-45.0, 0.0, 40.0), (-10.0, 0.0, 54.0), 5.0),
    ((-10.0, 0.0, 54.0), (28.0, 0.0, 50.0), 5.0),
    ((28.0, 0.0, 50.0), (76.0, 0.0, 16.0), 4.0),
    ((-20.0, 32.0, 24.0), (-22.0, 26.0, -2.0), 3.0),
    ((-20.0, -32.0, 24.0), (-22.0, -26.0, -2.0), 3.0),
    ((14.0, -32.0, 24.0), (12.0, -26.0, -2.0), 3.0),
    ((48.0, 24.0, 20.0), (46.0, 19.0, -2.0), 3.0),
    ((48.0, -24.0, 20.0), (46.0, -19.0, -2.0), 3.0),
];
const ANCHOR: &[Capsule] = &[((0.0, 0.0, 0.0), (4.0, 0.0, 16.0), 5.0)];

const fn landmark(
    name: &'static str,
    at: (f32, f32),
    heading: f32,
    scale: f32,
    sunk: f32,
    shape: &'static [Capsule],
) -> Landmark {
    Landmark {
        name,
        at,
        heading,
        scale,
        sunk,
        shape,
    }
}

const LANDMARKS: [Landmark; 32] = [
    // The reef: arches of coral a diver swims through, in sight of the boat.
    landmark("reef_arch", (3080.0, 4584.0), 1.5, 1.0, 1.0, REEF_ARCH),
    landmark("reef_arch", (2776.0, 4344.0), 0.1, 1.0, 1.0, REEF_ARCH),
    landmark("reef_arch", (3428.0, 4240.0), 1.6, 1.05, 1.0, REEF_ARCH),
    landmark("anchor", (3010.0, 4490.0), 0.9, 0.8, 0.0, ANCHOR),
    // What died in the deep: one by the trench's great arch, one on its way.
    landmark("ribs", (2860.0, 560.0), 0.5, 1.4, 4.0, RIBS),
    landmark("ribs", (3560.0, 900.0), 2.3, 1.0, 3.0, RIBS),
    // Off its north edge, over the way to the wall.
    landmark("rock_arch", (2960.0, 3520.0), 0.2, 0.95, 8.0, ARCH),
    // On the wall, and one in the trench that the large sub goes under.
    landmark("rock_arch", (2560.0, 2880.0), 0.5, 1.5, 14.0, ARCH),
    landmark("rock_arch", (3072.0, 730.0), 0.0, 2.9, 30.0, ARCH),
    landmark("rock_arch", (1420.0, 4560.0), 1.2, 0.9, 6.0, ARCH),
    // The great hall's columns, from floor to roof.
    landmark("cave_column", (4350.0, 2470.0), 0.4, 1.62, 6.0, COLUMN),
    landmark("cave_column", (4500.0, 2600.0), 2.0, 1.62, 6.0, COLUMN),
    landmark("cave_column", (4490.0, 2440.0), 4.0, 1.62, 6.0, COLUMN),
    landmark("cave_column", (4375.0, 2610.0), 5.2, 1.62, 6.0, COLUMN),
    landmark("cave_column", (4735.0, 2330.0), 1.0, 1.4, 6.0, COLUMN),
    // Older wrecks than the freighter, and its mast.
    landmark("wreck_bow", (1010.0, 4640.0), 0.6, 0.9, 10.0, BOW),
    landmark("wreck_stern", (2330.0, 760.0), 2.6, 1.1, 10.0, STERN),
    landmark("wreck_bow", (4330.0, 1130.0), 4.0, 1.1, 16.0, BOW),
    landmark("wreck_mast", (4640.0, 4120.0), 0.9, 1.0, 1.0, MAST),
    landmark("rock_arch", (5150.0, 4420.0), 1.9, 1.1, 8.0, ARCH),
    // The atoll: arches in its lagoon and at the mouth that faces the Gate, and an
    // anchor by the isle.
    landmark("reef_arch", (7225.0, 4540.0), 1.6, 1.0, 1.0, REEF_ARCH),
    landmark("reef_arch", (7640.0, 4330.0), 0.5, 1.05, 1.0, REEF_ARCH),
    landmark("reef_arch", (7830.0, 4600.0), 2.4, 1.0, 1.0, REEF_ARCH),
    landmark("anchor", (7420.0, 4390.0), 2.1, 0.8, 0.0, ANCHOR),
    // What died in the east's shallows, over the way round the atoll.
    landmark("ribs", (8060.0, 5420.0), 0.7, 1.5, 4.0, RIBS),
    // The barges, one in two and one down by the bow.
    landmark("wreck_bow", (7190.0, 3262.0), 2.7, 0.9, 10.0, BOW),
    landmark("wreck_stern", (6952.0, 3398.0), 0.4, 0.9, 10.0, STERN),
    landmark("wreck_mast", (7070.0, 3452.0), 5.4, 0.9, 1.0, MAST),
    // Over the drop, and by the way in at the deep gate.
    landmark("rock_arch", (7420.0, 2820.0), 0.4, 1.6, 14.0, ARCH),
    landmark("rock_arch", (6660.0, 2280.0), 1.5, 1.5, 14.0, ARCH),
    // The galleries' columns.
    landmark("cave_column", (7885.0, 2215.0), 0.7, 1.4, 6.0, COLUMN),
    landmark("cave_column", (8010.0, 2312.0), 3.1, 1.4, 6.0, COLUMN),
];

/// The farthest any reaches from its place, at a size of 1.
const REACH: f32 = 95.0;

impl Landmark {
    /// For an arch, the way from its middle to one of its feet.
    fn foot(&self) -> Option<Vec2> {
        let (half, turn) = match self.name {
            "rock_arch" => (54.0, 0.0),
            "reef_arch" => (26.0, FRAC_PI_2),
            _ => return None,
        };
        Some(Vec2::from_angle(self.heading + turn) * (half * self.scale))
    }
}

/// The place of each on the floor, worked once.
fn places() -> &'static [Vec3] {
    static PLACES: OnceLock<Vec<Vec3>> = OnceLock::new();
    PLACES.get_or_init(|| {
        (LANDMARKS.iter())
            .map(|mark| {
                let (x, y) = mark.at;
                // An arch stands on the lower of its two feet.
                let floor = match mark.foot() {
                    Some(foot) => floor_height(x + foot.x, y + foot.y)
                        .min(floor_height(x - foot.x, y - foot.y))
                        .min(floor_height(x, y)),
                    None => floor_height(x, y),
                };
                vec3(x, y, floor - mark.sunk)
            })
            .collect()
    })
}

/// How far a place is from the line between two.
fn from_line(at: Vec3, a: Vec3, b: Vec3) -> f32 {
    let way = b - a;
    let t = ((at - a).dot(way) / way.dot(way).max(1e-6)).clamp(0.0, 1.0);
    (at - (a + way * t)).length()
}

/// Whether a ball of `radius` at `at` is in one of them, or in one of the giants
/// ([`crate::giants`]), which stand as they do, or in the legs and the decks of the rig.
pub fn in_landmark(at: Vec3, radius: f32) -> bool {
    in_placed(at, radius) || rig::in_rig(at, radius) || giants::in_giant(at, radius)
}

/// Whether it is in one of those of this module: what the shape of the sea and what
/// stands on it are worked from, which come before the giants.
pub(crate) fn in_placed(at: Vec3, radius: f32) -> bool {
    LANDMARKS.iter().zip(places()).any(|(mark, &pos)| {
        let off = at - pos;
        let reach = REACH * mark.scale + radius;
        if off.x.abs() > reach || off.y.abs() > reach {
            return false;
        }
        let (sin, cos) = trig::sin_cos(mark.heading);
        let own = vec3(off.x * cos + off.y * sin, off.y * cos - off.x * sin, off.z);
        mark.shape.iter().any(|&(a, b, wide)| {
            let place = |(x, y, z): (f32, f32, f32)| vec3(x, y, z) * mark.scale;
            from_line(own, place(a), place(b)) < wide * mark.scale + radius * 0.8
        })
    })
}

/// Whether a place on the ground is where one stands: nothing else does.
pub fn taken(at: Vec2, room: f32) -> bool {
    LANDMARKS.iter().any(|mark| {
        let off = at - vec2(mark.at.0, mark.at.1);
        if let Some(foot) = mark.foot() {
            let near = |foot: Vec2| (off - foot).length() < 18.0 * mark.scale + room;
            return near(foot) || near(foot * -1.0);
        }
        let wide = match mark.name {
            "cave_column" => 16.0,
            "anchor" => 14.0,
            _ => 60.0,
        };
        off.length() < wide * mark.scale + room
    })
}

pub fn draw(d: &mut DrawList, eye: Vec3, reach: f32) {
    for (index, (mark, &pos)) in LANDMARKS.iter().zip(places()).enumerate() {
        if (pos - eye).ground().length() < reach + REACH * mark.scale {
            d.solid(mark.name, pos)
                .scale(mark.scale)
                .turn(trig::atan2(trig::sin(mark.heading), trig::cos(mark.heading)))
                .no_shadow()
                .tag("landmark", index as u32);
        }
    }
}
