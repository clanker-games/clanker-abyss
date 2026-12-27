//! What is giant in the deep, so that depth has a scale: kelp that rises to the
//! surface, in groves thick enough to lose a sub in; fans and shelves of coral on the
//! wall that a PIKE goes under; the lit trees of the trench, taller than the GRAMPUS
//! is long; and the bones of what swam there, which she goes through.
//!
//! They are a list of their own, [`all`], worked once from the shape of the sea and
//! the same on every machine. No save names one, so they may be laid anew. Each is
//! put together of the solids of `assets/giants.mesh`, `scripts/art_giants.py`, and
//! all but the kelp stop what would pass through, by the capsules and plates here,
//! which are the shapes of those solids: change the two together. The game asks for
//! them through [`crate::landmarks::in_landmark`].
//!
//! Kelp stops nothing. It leans with the water in one long wave, and parts round a
//! hull and round the eye ([`stalk`]).

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::OnceLock;

use engine::prelude::*;

use crate::calm;
use crate::dens::dens;
use crate::finds;
use crate::heights::{FIRST, noise};
use crate::hulls::Hull;
use crate::landmarks;
use crate::pieces;
use crate::seabed::{self, BASE_LEVEL, EAST, EAST_SITE, LANE_HALF, Pass, SOUTH, START_BOAT, WRECK, Zone, floor_height, from_lane, mixed, roof};
use crate::sites::{self, SITES};
use crate::water::{self, Hidden};
use crate::ways::{smooth, unit};

/// What a giant is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grows {
    /// A stalk of kelp, of so many lengths between its foot and its top.
    Kelp { lengths: u8 },
    /// A sea fan, one of three colors.
    Fan(u8),
    /// A shelf coral, one of two.
    Shelf(u8),
    /// A tree of the trench.
    Tree,
    /// One joint of a skeleton: a pair of ribs, or one with a rib broken off, a joint
    /// of the tail, and the skull.
    Rib { broken: bool },
    Joint,
    Skull,
}

/// One of them: where its foot is, which way it faces, and its size, of its solids'.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Giant {
    pub grows: Grows,
    pub at: Vec3,
    pub turn: f32,
    pub scale: f32,
    /// How far all of it reaches from its foot along the ground, and how high.
    pub wide: f32,
    pub high: f32,
}

/// The lengths kelp is made of: each so long, and its top.
const LENGTH: f32 = 44.0;
const TOP: f32 = 30.0;
/// How far under the surface its top stays: a boat goes over it.
const UNDER: f32 = 9.0;

/// Where a tree's trunk goes on, where its lower boughs leave it, and its upper, and
/// how far from its middle they do.
const MID: f32 = 150.0;
const LOWER: (f32, f32) = (232.0, 9.0);
const UPPER: (f32, f32) = (280.0, 16.0);
/// Its boughs: whether it is one of the upper, its heading, and its size.
const BOUGHS: [(bool, f32, f32); 10] = [
    (true, 0.5, 1.0),
    (true, 1.55, 0.9),
    (true, 2.6, 1.04),
    (true, 3.65, 0.92),
    (true, 4.7, 1.0),
    (true, 5.75, 0.88),
    (false, 1.0, 0.9),
    (false, 2.6, 1.0),
    (false, 4.1, 0.84),
    (false, 5.4, 0.96),
];

/// The plates of a shelf coral: the middle of each, and its size.
const SHELF: [(Vec3, f32); 3] = [(vec3(30.0, 0.0, 62.0), 1.0), (vec3(20.0, 16.0, 100.0), 0.74), (vec3(6.0, -8.0, 134.0), 0.52)];

/// What stops things: a line with so much round it, or a level plate.
#[derive(Clone, Copy, Debug)]
enum Solid {
    Line(Vec3, Vec3, f32),
    /// Its middle, how far it goes and half its thickness.
    Plate(Vec3, f32, f32),
}

impl Solid {
    /// How far a place is out of it, under 0 in it.
    fn off(&self, at: Vec3) -> f32 {
        match *self {
            Solid::Line(a, b, wide) => {
                let way = b - a;
                let t = ((at - a).dot(way) / way.dot(way).max(1e-6)).clamp(0.0, 1.0);
                (at - (a + way * t)).length() - wide
            }
            Solid::Plate(middle, wide, half) => {
                let off = at - middle;
                let out = (off.ground().length() - wide).max(0.0);
                let over = (off.z.abs() - half).max(0.0);
                (out * out + over * over).sqrt()
            }
        }
    }

    /// The least and the most of it along x and y.
    fn bounds(&self) -> (Vec2, Vec2) {
        match *self {
            Solid::Line(a, b, wide) => (
                vec2(a.x.min(b.x) - wide, a.y.min(b.y) - wide),
                vec2(a.x.max(b.x) + wide, a.y.max(b.y) + wide),
            ),
            Solid::Plate(at, wide, _) => (at.ground() - vec2(wide, wide), at.ground() + vec2(wide, wide)),
        }
    }
}

type Line = ((f32, f32, f32), (f32, f32, f32), f32);

const TREE: &[Line] = &[
    ((0.0, 0.0, -10.0), (0.0, 0.0, 14.0), 23.0),
    ((0.0, 0.0, 14.0), (2.0, 2.0, 74.0), 16.0),
    ((2.0, 2.0, 74.0), (0.0, 0.0, 150.0), 13.5),
    ((0.0, 0.0, 150.0), (1.0, 0.0, 262.0), 11.0),
];
/// Of a bough, by its length.
const BOUGH: &[Line] = &[((0.0, 0.0, 0.0), (0.24, 0.0, 0.2), 5.0), ((0.24, 0.0, 0.2), (0.52, 0.0, 0.29), 4.0), ((0.52, 0.0, 0.29), (0.8, 0.0, 0.2), 3.0)];
const FAN: &[Line] = &[
    ((0.0, 0.0, -8.0), (0.0, 0.0, 16.0), 6.5),
    ((0.0, 0.0, 15.0), (-52.0, 3.0, 37.0), 3.0),
    ((0.0, 0.0, 15.0), (-32.0, 7.0, 70.0), 3.0),
    ((0.0, 0.0, 15.0), (2.0, 9.0, 82.0), 3.0),
    ((0.0, 0.0, 15.0), (36.0, 7.0, 69.0), 3.0),
    ((0.0, 0.0, 15.0), (52.0, 3.0, 36.0), 3.0),
];
const TRUNK: &[Line] = &[((-6.0, 0.0, -14.0), (2.0, 0.0, 34.0), 13.0), ((2.0, 0.0, 34.0), (8.0, 0.0, 62.0), 9.5), ((8.0, 0.0, 62.0), (2.0, 0.0, 134.0), 7.5)];
const RIB: &[Line] = &[
    ((-23.0, 0.0, 180.0), (23.0, 0.0, 180.0), 9.0),
    ((0.0, 5.0, 180.0), (-1.0, 46.0, 184.0), 6.0),
    ((-1.0, 46.0, 184.0), (-3.0, 88.0, 158.0), 6.0),
    ((-3.0, 88.0, 158.0), (-6.0, 112.0, 108.0), 6.0),
    ((-6.0, 112.0, 108.0), (-9.0, 112.0, 56.0), 5.5),
    ((-9.0, 112.0, 56.0), (-15.0, 88.0, -16.0), 4.0),
    ((0.0, -5.0, 180.0), (-1.0, -46.0, 184.0), 6.0),
    ((-1.0, -46.0, 184.0), (-3.0, -86.0, 160.0), 6.0),
    ((-3.0, -88.0, 158.0), (-6.0, -112.0, 108.0), 6.0),
    ((-6.0, -112.0, 108.0), (-9.0, -112.0, 56.0), 5.5),
    ((-9.0, -112.0, 56.0), (-15.0, -88.0, -16.0), 4.0),
];
/// How many of [`RIB`] are left of a broken one.
const RIB_LEFT: usize = 8;
const JOINT: &[Line] = &[((-23.0, 0.0, 0.0), (23.0, 0.0, 0.0), 9.0)];
const SKULL: &[Line] = &[
    ((-46.0, 6.0, 74.0), (26.0, 18.0, 77.0), 25.0),
    ((-46.0, -6.0, 74.0), (26.0, -18.0, 77.0), 25.0),
    ((26.0, 13.0, 79.0), (76.0, 8.0, 80.0), 15.0),
    ((26.0, -13.0, 79.0), (76.0, -8.0, 80.0), 15.0),
    ((70.0, 0.0, 80.0), (124.0, 0.0, 78.0), 13.0),
    ((-46.0, 38.0, 66.0), (-18.0, 50.0, 14.0), 9.0),
    ((-46.0, -38.0, 66.0), (-18.0, -50.0, 14.0), 9.0),
    ((-18.0, 50.0, 14.0), (120.0, 5.0, 14.0), 7.0),
    ((-18.0, -50.0, 14.0), (120.0, -5.0, 14.0), 7.0),
];

impl Giant {
    fn new(grows: Grows, at: Vec3, turn: f32, scale: f32) -> Giant {
        let (wide, high) = match grows {
            Grows::Kelp { lengths } => (34.0, LENGTH * f32::from(lengths + 1) + TOP + 4.0),
            Grows::Fan(_) => (98.0, 150.0),
            Grows::Shelf(_) => (94.0, 140.0),
            Grows::Tree => (128.0, 322.0),
            Grows::Rib { .. } => (120.0, 220.0),
            Grows::Joint => (34.0, 32.0),
            Grows::Skull => (134.0, 134.0),
        };
        // A stalk leans, and parts for a hull.
        let leans = if matches!(grows, Grows::Kelp { .. }) { 46.0 } else { 0.0 };
        Giant { grows, at, turn, scale, wide: wide * scale + leans, high: high * scale }
    }

    /// The ball round all of it.
    fn ball(&self) -> (Vec3, f32) {
        let half = self.high * 0.5;
        (self.at + vec3(0.0, 0.0, half), (half * half + self.wide * self.wide).sqrt() + 8.0)
    }

    fn place(&self, at: Vec3) -> Vec3 {
        self.at + Turn3::about_z(self.turn).apply(at) * self.scale
    }

    /// Each of a tree's boughs: its solid, its foot and its turn, and its size.
    fn boughs(&self) -> impl Iterator<Item = (&'static str, Vec3, f32, f32)> {
        let giant = *self;
        BOUGHS.into_iter().map(move |(upper, heading, size)| {
            let (high, out) = if upper { UPPER } else { LOWER };
            let foot = Vec2::from_angle(heading) * out;
            let name = if upper { "tree_bough" } else { "tree_bough_b" };
            (name, giant.place(foot.at_height(high)), giant.turn + heading, giant.scale * size)
        })
    }

    /// What of it stops things.
    fn solids(&self, into: &mut Vec<Solid>) {
        let own = |&((ax, ay, az), (bx, by, bz), wide): &Line| Solid::Line(self.place(vec3(ax, ay, az)), self.place(vec3(bx, by, bz)), wide * self.scale);
        match self.grows {
            Grows::Kelp { .. } => {}
            Grows::Fan(_) => into.extend(FAN.iter().map(own)),
            Grows::Shelf(_) => {
                into.extend(TRUNK.iter().map(own));
                into.extend(SHELF.iter().map(|&(at, size)| Solid::Plate(self.place(at), 59.0 * size * self.scale, 2.6 * size * self.scale)));
            }
            Grows::Tree => {
                into.extend(TREE.iter().map(own));
                for (name, foot, turn, scale) in self.boughs() {
                    let long = if name == "tree_bough" { 105.0 } else { 78.0 };
                    let turn = Turn3::about_z(turn);
                    let on = |(x, y, z): (f32, f32, f32)| foot + turn.apply(vec3(x, y, z)) * (long * scale);
                    into.extend(BOUGH.iter().map(|&(a, b, wide)| Solid::Line(on(a), on(b), wide * scale)));
                }
            }
            Grows::Rib { broken } => into.extend(RIB[..if broken { RIB_LEFT } else { RIB.len() }].iter().map(own)),
            Grows::Joint => into.extend(JOINT.iter().map(own)),
            Grows::Skull => into.extend(SKULL.iter().map(own)),
        }
    }

    /// Whether nothing lives where it would stand.
    fn is_nobodys(&self) -> bool {
        let mut solids = Vec::new();
        self.solids(&mut solids);
        !dens().iter().any(|den| solids.iter().any(|solid| solid.off(den.home) < 16.0))
    }

    /// Where it gives light: for a tree at its crown and by its foot.
    pub fn lights(&self) -> impl Iterator<Item = Vec3> {
        let giant = *self;
        let high = if self.grows == Grows::Tree { &[(26.0, 58.0), (0.0, 236.0)][..] } else { &[] };
        high.iter().map(move |&(out, up)| giant.place(vec3(out, 0.0, up)))
    }
}

/// The squares they are found by, and how far round a solid it is known in a square
/// beside its own: no ball that is asked about is larger.
const NEST: f32 = 192.0;
/// How many of them from west to east, and from north to south.
const NESTS: (usize, usize) = ((EAST / NEST) as usize, (SOUTH / NEST) as usize);
const KNOWN: f32 = 60.0;

struct Giants {
    all: Vec<Giant>,
    nests: Vec<Vec<u32>>,
    /// The ball that holds all that stands in a square.
    balls: Vec<(Vec3, f32)>,
    solids: Vec<Vec<Solid>>,
}

fn nest_of(at: Vec2) -> usize {
    let nest = |v: f32, nests: usize| ((v / NEST) as usize).min(nests - 1);
    nest(at.y, NESTS.1) * NESTS.0 + nest(at.x, NESTS.0)
}

fn giants() -> &'static Giants {
    static GIANTS: OnceLock<Giants> = OnceLock::new();
    GIANTS.get_or_init(|| {
        let mut all = Vec::new();
        bones(&mut all);
        trees(&mut all);
        corals(&mut all);
        groves(&mut all);
        let mut nests = vec![Vec::new(); NESTS.0 * NESTS.1];
        let mut solids = vec![Vec::new(); NESTS.0 * NESTS.1];
        let mut own = Vec::new();
        for (id, giant) in all.iter().enumerate() {
            nests[nest_of(giant.at.ground())].push(id as u32);
            own.clear();
            giant.solids(&mut own);
            for solid in &own {
                let (low, high) = solid.bounds();
                let nest = |v: f32, nests: usize| ((v / NEST).floor().max(0.0) as usize).min(nests - 1);
                for j in nest(low.y - KNOWN, NESTS.1)..=nest(high.y + KNOWN, NESTS.1) {
                    for i in nest(low.x - KNOWN, NESTS.0)..=nest(high.x + KNOWN, NESTS.0) {
                        solids[j * NESTS.0 + i].push(*solid);
                    }
                }
            }
        }
        let balls = (nests.iter())
            .map(|nest: &Vec<u32>| {
                let balls = || nest.iter().map(|&id| all[id as usize].ball());
                let middle = balls().fold(Vec3::ZERO, |sum, (at, _)| sum + at) * (1.0 / nest.len().max(1) as f32);
                (middle, balls().map(|(at, round)| (at - middle).length() + round).fold(0.0, f32::max))
            })
            .collect();
        Giants { all, nests, balls, solids }
    })
}

/// Every giant of the sea.
pub fn all() -> &'static [Giant] {
    &giants().all
}

/// Whether a ball of `radius` at `at` is in one, no larger than [`KNOWN`].
pub fn in_giant(at: Vec3, radius: f32) -> bool {
    let inside = (0.0..EAST).contains(&at.x) && (0.0..SOUTH).contains(&at.y);
    inside && giants().solids[nest_of(at.ground())].iter().any(|solid| solid.off(at) < radius.min(KNOWN) * 0.85)
}

// Where they stand.

/// The squares of a grid over the whole sea, row by row.
fn squares(side: i32) -> impl Iterator<Item = (i32, i32)> {
    let (across, down) = (EAST as i32 / side, SOUTH as i32 / side);
    (0..across * down).map(move |n| (n % across, n / across))
}

/// Whether one has a place to itself, `wide` round its foot: the height of the ground
/// there. Not over a tunnel, by what was placed by hand, on what is gathered or in a
/// rock, in the large sub's lane or on the ground of a site, nor where the whale shark
/// goes by.
fn free(at: Vec2, wide: f32, high: f32) -> Option<f32> {
    if Pass::Since.edge(at) < 340.0 || roof(at.x, at.y).is_some() || from_lane(at) < LANE_HALF + wide {
        return None;
    }
    let taken = landmarks::taken(at, wide + 14.0)
        || finds::taken(at, wide + 10.0)
        || sites::open(at, wide + 8.0)
        || SITES.iter().any(|site| (at - site.field).length() < site.wide + wide)
        || (at - WRECK).length() < 460.0
        || (at - EAST_SITE.ground()).length() < BASE_LEVEL + wide
        || (at - START_BOAT.ground()).length() < 500.0;
    let z = floor_height(at.x, at.y);
    if taken || z > -60.0 {
        return None;
    }
    let stands = seabed::spots_near(at, wide + 30.0).any(|(_, spot)| {
        let off = (spot.pos().ground() - at).length();
        let own = match spot.stands.drum() {
            Some((round, _)) => round * spot.scale(),
            None if spot.stands.gives().is_some() && spot.stands != seabed::Stands::Kelp => 9.0,
            None => return false,
        };
        off < own + wide
    });
    (!stands).then_some(z).filter(|z| !calm::goes_by(at, z + high))
}

/// How far the ground rises or falls `off` units away, at most, and the way it falls.
fn slope(at: Vec2, off: f32) -> (f32, Vec2) {
    let height = |way: Vec2| floor_height(at.x + way.x, at.y + way.y);
    let z = height(Vec2::ZERO);
    let ways = [vec2(off, 0.0), vec2(-off, 0.0), vec2(0.0, off), vec2(0.0, -off)];
    let most = ways.iter().map(|way| (height(*way) - z).abs()).fold(0.0, f32::max);
    (most, vec2(height(ways[1]) - height(ways[0]), height(ways[3]) - height(ways[2])))
}

/// The draws of one square of a grid, each from 0 to 1.
fn draws(i: i32, j: i32, salt: u32) -> impl Fn(u32) -> f32 {
    move |n| (mixed(i, j, salt + n) % 1000) as f32 / 1000.0
}

/// The skeletons: the middle of the ribs, their heading, how it bends from joint to
/// joint, and its size. Each has [`RIBS`] joints with ribs, open at both ends.
const SKELETONS: [(Vec2, f32, f32, f32); 4] = [
    // By the trench's arch, a little off the end of the lane.
    (vec2(3380.0, 540.0), 0.0, 0.035, 1.0),
    (vec2(1840.0, 1140.0), 1.178, -0.03, 0.9),
    // At the foot of the wall, on the way to the vents, and in the far east.
    (vec2(1600.0, 2580.0), PI, 0.03, 0.9),
    (vec2(5260.0, 1860.0), FRAC_PI_2, 0.03, 1.05),
];
const RIBS: i32 = 8;
const JOINTS: i32 = 11;

/// The line of a skeleton, from the first of its ribs back to the end of its tail: the
/// place of each joint on the ground, and its heading.
fn line(&(middle, heading, bend, scale): &(Vec2, f32, f32, f32)) -> impl Iterator<Item = (Vec2, f32)> {
    let step = 46.0 * scale;
    let mut at = middle + Vec2::from_angle(heading - bend * RIBS as f32 * 0.5) * (step * RIBS as f32 * 0.5);
    (0..RIBS + JOINTS).map(move |k| {
        // The tail has come away from the ribs, and lies aside of them.
        let turned = heading + bend * (k as f32 - RIBS as f32 * 0.5) + if k >= RIBS { 0.62 - (k - RIBS) as f32 * 0.09 } else { 0.0 };
        let own = at;
        at -= Vec2::from_angle(turned) * if k + 1 == RIBS { step * 1.9 } else if k < RIBS { step } else { step * tail(k) };
        (own, turned)
    })
}

/// Whether a place on the ground is among the ribs of a skeleton or before their ends,
/// where a hull goes through: no rock stands there.
pub(crate) fn among_ribs(at: Vec2, room: f32) -> bool {
    SKELETONS.iter().any(|bones| {
        let (scale, near) = (bones.3, (at - bones.0).length() < 400.0 * bones.3 + room);
        near && line(bones).take(RIBS as usize).enumerate().any(|(k, (joint, turned))| {
            let way = Vec2::from_angle(turned);
            let off = at - joint;
            let (ahead, aside) = (off.dot(way), off.dot(vec2(-way.y, way.x)));
            let ends = |is: bool| if is { 150.0 } else { 30.0 } * scale + room;
            ahead < ends(k == 0) && ahead > -ends(k as i32 == RIBS - 1) && aside.abs() < 96.0 * scale + room
        })
    })
}

fn bones(all: &mut Vec<Giant>) {
    for (n, bones) in SKELETONS.iter().enumerate() {
        let scale = bones.3;
        let line: Vec<(Vec2, f32)> = line(bones).collect();
        let floor = |at: Vec2| floor_height(at.x, at.y);
        for (k, &(at, turned)) in line.iter().enumerate() {
            let k = k as i32;
            if k < RIBS {
                // As the ground lies under all of them, so the spine is one line.
                let near = line[(k - 2).max(0) as usize..=((k + 2).min(RIBS - 1)) as usize].iter();
                let count = near.len() as f32;
                let z = near.map(|&(at, turned)| {
                    let side = Vec2::from_angle(turned + TAU / 4.0) * (92.0 * scale);
                    floor(at + side).min(floor(at - side)).min(floor(at))
                });
                let broken = (k + n as i32) % 5 == 3;
                all.push(Giant::new(Grows::Rib { broken }, at.at_height(z.sum::<f32>() / count), turned, scale));
            } else {
                let size = scale * tail(k);
                all.push(Giant::new(Grows::Joint, at.at_height(floor(at) + 5.0 * size), turned, size));
            }
        }
        // The skull lies before them and to one side, on its jaw.
        let (first, turned) = line[0];
        let way = Vec2::from_angle(turned);
        let side = vec2(-way.y, way.x) * if n % 2 == 0 { 1.0 } else { -1.0 };
        let at = first + (way * 150.0 + side * 175.0) * scale;
        let turn = turned + if n % 2 == 0 { -0.5 } else { 0.5 };
        all.push(Giant::new(Grows::Skull, at.at_height(floor(at) - 4.0), turn, scale));
    }
}

/// The size of a joint of the tail, of the ribs'.
fn tail(k: i32) -> f32 {
    0.94 - (k - RIBS) as f32 * 0.062
}

/// The squares of the trench that may have trees, a few to each.
const STAND: i32 = 340;

fn trees(all: &mut Vec<Giant>) {
    for (i, j) in squares(STAND) {
        let draw = draws(i, j, 2400);
        if draw(0) > 0.86 {
            continue;
        }
        let middle = vec2(i as f32 + draw(1), j as f32 + draw(2)) * STAND as f32;
        for n in 0..2 + (draw(3) * 3.0) as u32 {
            let own = 10 + n * 40;
            let scale = 1.13 + 0.3 * draw(own);
            // The first of a few places near by that has room.
            let found = (0..12).find_map(|k| {
                let out = (n as f32 * 0.38 + draw(own + 2 + k * 2) * 0.3) * TAU;
                let far = n as f32 * 72.0 + draw(own + 3 + k * 2) * (16.0 + k as f32 * 7.0);
                let at = middle + Vec2::from_angle(out) * far;
                let at = vec2(at.x.round(), at.y.round());
                if Zone::at(at) != Zone::Trench || (at - LAIR).length() < CLEAR {
                    return None;
                }
                // As far from one another and from the bones as their crowns go, about.
                let near = all.iter().any(|other| {
                    let apart = if other.grows == Grows::Tree { 118.0 * (scale + other.scale) * 0.5 } else { other.wide + 70.0 * scale };
                    (other.at.ground() - at).length() < apart
                });
                if near {
                    return None;
                }
                let z = free(at, 27.0 * scale, 330.0 * scale).filter(|z| *z < -500.0)?;
                let (steep, _) = slope(at, 30.0);
                (steep < 23.0).then_some(at.at_height(z - steep * 0.4))
            });
            if let Some(tree) = found.map(|at| Giant::new(Grows::Tree, at, draw(own + 1) * TAU, scale)).filter(Giant::is_nobodys) {
                all.push(tree);
            }
        }
    }
}

/// Where the trench's old one lives, and how much open water it has.
const LAIR: Vec2 = vec2(2560.0, 860.0);
const CLEAR: f32 = 290.0;

/// The squares of the wall, a coral to each at the most.
const LEDGE: i32 = 156;

fn corals(all: &mut Vec<Giant>) {
    for (i, j) in squares(LEDGE) {
        let draw = draws(i, j, 2500);
        let place = |n: u32| {
            let at = vec2(i as f32 + 0.1 + 0.8 * draw(20 + n * 2), j as f32 + 0.1 + 0.8 * draw(21 + n * 2)) * LEDGE as f32;
            vec2(at.x.round(), at.y.round())
        };
        let Some(at) = (0..6).map(place).find(|&at| Zone::at(at) == Zone::Wall && free(at, 16.0, 190.0).is_some() && slope(at, 30.0).0 <= 34.0) else {
            continue;
        };
        // In bunches, with open slopes between them.
        let thick = noise(f64::from(at.x), f64::from(at.y), 520.0, 2510) as f32;
        if draw(0) > 0.84 + 0.5 * thick {
            continue;
        }
        let (steep, falls) = slope(at, 30.0);
        let shelf = draw(3) < if steep > 9.0 { 0.62 } else { 0.3 };
        let scale = 0.9 + 0.7 * draw(4) * draw(4) + 0.12 * draw(5);
        let foot = if shelf { 20.0 } else { 9.0 } * scale;
        let Some(z) = free(at, foot, 150.0 * scale).filter(|z| *z < -205.0) else {
            continue;
        };
        // Its plates and its twigs keep out of the lane too.
        if from_lane(at) < LANE_HALF + 84.0 * scale || steep > 34.0 || all.iter().any(|other| (other.at.ground() - at).length() < other.wide.max(60.0) + 40.0 * scale) {
            continue;
        }
        // Out over the way the ground falls: a shelf along its x, a fan along its y.
        let down = if falls.length() > 3.0 { trig::atan2(falls.y, falls.x) } else { draw(6) * TAU };
        let down = down + (draw(7) - 0.5) * 0.7;
        let hue = (mixed(i / 3, j / 3, 2520) % 6) as u8;
        let (grows, turn) = if shelf { (Grows::Shelf(hue % 2), down) } else { (Grows::Fan(hue % 3), down - TAU / 4.0) };
        // As far into the slope as it falls under the foot.
        let sunk = steep / 30.0 * foot * 0.8;
        let coral = Giant::new(grows, at.at_height(z - sunk), turn, scale);
        if coral.is_nobodys() {
            all.push(coral);
        }
    }
}

/// The squares of the forest, one grove to each at the most, and how far apart its
/// stalks stand.
const GROVE: i32 = 262;
const STALKS: f32 = 25.0;

fn groves(all: &mut Vec<Giant>) {
    for (i, j) in squares(GROVE) {
        let draw = draws(i, j, 2600);
        let middle = vec2(i as f32 + 0.2 + 0.6 * draw(1), j as f32 + 0.2 + 0.6 * draw(2)) * GROVE as f32;
        if draw(0) > 0.8 || Zone::at(middle) != Zone::Kelp {
            continue;
        }
        // Longer one way than the other.
        let (long, slim) = (92.0 + 52.0 * draw(3), 58.0 + 34.0 * draw(4));
        let lies = Vec2::from_angle(draw(5) * TAU);
        let rows = (long / STALKS) as i32 + 1;
        for (a, b) in (-rows..=rows).flat_map(|b| (-rows..=rows).map(move |a| (a, b))) {
            let own = draws(a + i * 64, b + j * 64, 2620);
            // Set in threes, and none in a row.
            let off = vec2(a as f32 + b as f32 * 0.5 + 0.5 * (own(1) - 0.5), b as f32 * 0.87 + 0.5 * (own(2) - 0.5)) * STALKS;
            let along = vec2(off.x * lies.x + off.y * lies.y, off.y * lies.x - off.x * lies.y);
            let out = vec2(along.x / long, along.y / slim).length() + 0.25 * noise(f64::from(middle.x + off.x), f64::from(middle.y + off.y), 60.0, 2640) as f32;
            // Whole in its middle, thin at its edge.
            if out > 1.0 || own(0) < (out - 0.7) * 2.0 {
                continue;
            }
            let at = vec2((middle.x + off.x).round(), (middle.y + off.y).round());
            if Zone::at(at) != Zone::Kelp {
                continue;
            }
            let Some(z) = free(at, 5.0, 0.0).filter(|z| *z < -78.0) else {
                continue;
            };
            // As many lengths as bring it to the surface at about its own size.
            let room = -z - UNDER - 9.0 * own(3) * own(3);
            let lengths = ((room - TOP) / LENGTH - 1.0).round().max(0.0);
            let scale = room / (LENGTH * (lengths + 1.0) + TOP);
            all.push(Giant::new(Grows::Kelp { lengths: lengths as u8 }, at.at_height(z - 1.0), own(4) * TAU, scale));
        }
    }
}

// How they are drawn.

/// How far off a thing of many faces has its plainer twin in its place, and how far a
/// coral still casts its shadow.
const PLAINER: f32 = 230.0;
const CASTS: f32 = 300.0;

/// The steps of one wave of the water through the kelp, and how far the top of a stalk
/// leans by it, of its height.
const WAVE: u32 = 512;
const LEANS: f32 = 0.085;

/// How far from what parts it a stalk begins to give way.
const GIVES: f32 = 40.0;

/// The joints of a stalk, from its foot up: where the water has them, and out of the
/// way of the hulls and of the eye, if it `folds` for that. Each is as far from the
/// last as a length is long.
pub fn stalk(giant: &Giant, tick: u32, eye: Option<Vec3>, hulls: &[Hull]) -> impl Iterator<Item = Vec3> {
    let Grows::Kelp { lengths } = giant.grows else {
        panic!("only kelp has a stalk");
    };
    let (at, long, high) = (giant.at, LENGTH * giant.scale, giant.high);
    // One wave for the whole forest, which goes over it from the west.
    let place = (at.x * 0.7 + at.y * 0.35) / 420.0 * TAU;
    let beat = (tick % WAVE) as f32 / WAVE as f32 * TAU - place;
    let (across, along) = trig::sin_cos(0.46 + 0.5 * trig::sin(giant.turn));
    let near: Vec<Hull> = (hulls.iter().copied())
        .filter(|hull| {
            let middle = (hull.ends.0 + hull.ends.1) * 0.5;
            (middle - at).ground().length() < (hull.ends.1 - hull.ends.0).length() * 0.5 + hull.round + GIVES + 90.0
        })
        .collect();
    // The eye, and the way from it to the hull that it looks over, if one is near.
    let eye = eye.filter(|eye| (*eye - at).ground().length() < 190.0).map(|eye| {
        let hull = near.iter().map(|hull| (hull.ends.0 + hull.ends.1) * 0.5).find(|middle| (*middle - eye).length() < 110.0);
        (eye.ground(), hull.unwrap_or(eye).ground())
    });
    let mut last = at;
    (0..=lengths + 2).map(move |n| {
        if n == 0 {
            return at;
        }
        let rise = f32::from(n) * long;
        let share = (rise / high).min(1.1);
        let lean = LEANS * high * share * share.sqrt() * (0.35 + 0.65 * trig::sin(beat - share * 1.7));
        let mut goal = at + vec3(along * lean, across * lean, rise);
        for hull in &near {
            let (a, b) = hull.ends;
            let way = (b - a).ground();
            let t = ((goal - a).ground().dot(way) / way.dot(way).max(1.0)).clamp(0.0, 1.0);
            let middle = a + (b - a) * t;
            // From a little under her bottom, and all the way up.
            let share = smooth((goal.z - middle.z + 44.0) / 40.0);
            // Before the bow of a long one it goes aside, and not ahead of her till she is
            // by, when it would be thrown to her side at once.
            let long = way.length();
            let mut off = goal.ground() - middle.ground();
            if long > 100.0 {
                let ahead = way * (1.0 / long);
                let side = vec2(-ahead.y, ahead.x);
                let own = (at.ground() - a.ground()).dot(side);
                let own = if own.abs() < 6.0 { if own < 0.0 { -6.0 } else { 6.0 } } else { own };
                off = side * own + ahead * (off.dot(ahead) * 0.4);
            }
            goal = parted(goal, middle.ground(), off, hull.round + (8.0 + hull.round * 0.5).min(27.0), share, giant.turn);
        }
        if let Some((eye, to)) = eye {
            let way = to - eye;
            let t = ((goal.ground() - eye).dot(way) / way.dot(way).max(1.0)).clamp(0.0, 1.0);
            let middle = eye + way * t;
            goal = parted(goal, middle, goal.ground() - middle, 36.0, 1.0, giant.turn);
        }
        let way = goal - last;
        let way = if way.z > 0.0 { unit(way) } else { unit(vec3(way.x, way.y, long * 0.2)) };
        last = last + way * long;
        last
    })
}

/// A place put out of a round thing `wide` about `middle`, `share` of the way, along
/// `goes`: what is in it to its edge, and what is near a little less, so none is thrown
/// aside at once.
fn parted(at: Vec3, middle: Vec2, goes: Vec2, wide: f32, share: f32, turn: f32) -> Vec3 {
    let far = (at.ground() - middle).length();
    if share <= 0.0 || far >= wide + GIVES {
        return at;
    }
    let long = goes.length();
    let way = if long > 0.5 { goes * (1.0 / long) } else { Vec2::from_angle(turn) };
    let out = wide + far * GIVES / (wide + GIVES);
    at + (way * ((out - far) * share)).at_height(0.0)
}

/// The turn that brings what stands upright, turned by `turn`, to point along `way`.
fn along(way: Vec3, turn: f32) -> Turn3 {
    let way = unit(way);
    let level = way.ground().length();
    let spin = Turn3::about_z(turn);
    if level < 1e-4 {
        return spin;
    }
    Turn3::about(vec3(-way.y / level, way.x / level, 0.0), trig::atan2(level, way.z)) * spin
}

/// How strongly a light of a giant at a place shines, as [`water::shine`], but that its
/// height counts for less than how far off its tree is: from its foot a crown is seen to
/// shine, and it is by the way along the ground that one comes.
pub fn shine(at: Vec3, eye: Vec3, reach: f32) -> f32 {
    let off = at - eye;
    let far = off.ground().length().max(off.length() * 0.7);
    water::shine(eye + vec3(far, 0.0, 0.0), eye, reach)
}

/// Draws those no farther than `reach` from the eye along the ground.
pub fn draw(d: &mut DrawList, eye: Vec3, reach: f32, tick: u32, hidden: Hidden) {
    let giants = giants();
    let nest = |v: f32, nests: usize| ((v / NEST).floor().max(0.0) as usize).min(nests - 1);
    // One is drawn as long as any of it is within the reach.
    let most = reach + 130.0;
    for j in nest(eye.y - most, NESTS.1)..=nest(eye.y + most, NESTS.1) {
        for i in nest(eye.x - most, NESTS.0)..=nest(eye.x + most, NESTS.0) {
            let nest = j * NESTS.0 + i;
            if giants.nests[nest].is_empty() || (hidden.unseen)(giants.balls[nest].0, giants.balls[nest].1) {
                continue;
            }
            for &id in &giants.nests[nest] {
                draw_one(d, id, &giants.all[id as usize], (eye, reach), tick, &hidden);
            }
        }
    }
}

fn draw_one(d: &mut DrawList, id: u32, giant: &Giant, (eye, reach): (Vec3, f32), tick: u32, hidden: &Hidden) {
    let off = (giant.at.ground() - eye.ground()).length();
    if off - giant.wide > reach || (hidden.stands)(giant.ball().0, giant.ball().1) {
        return;
    }
    // One of an older world may have a base where a giant has come to stand since.
    if hidden.bases.iter().any(|base| base.reached(giant.at, giant.foot(), giant.high)) {
        return;
    }
    let tag = ("giant", id);
    // A tall thing would come at once against lighter water over the murk that hides
    // its foot: it comes low, and is whole a little nearer in.
    let far = (off - giant.wide * 0.5) / reach;
    let whole = 1.0 - 0.7 * ((far - 0.84) / 0.16).clamp(0.0, 1.0);
    // Kelp that is rooted right under the eye goes down before it, as all soft growth does:
    // put aside alone, its stem would still come up across the picture.
    let whole = match giant.grows {
        Grows::Kelp { .. } if hidden.folds => whole * smooth((off - 14.0) / 62.0),
        _ => whole,
    };
    if whole < 0.02 {
        return;
    }
    let giant = &Giant { scale: giant.scale * whole, high: giant.high * whole, ..*giant };
    let turn = Turn3::about_z(giant.turn);
    let shine = |at: Vec3| shine(at, eye, reach);
    let near = (giant.at - eye).length() < CASTS;
    match giant.grows {
        Grows::Kelp { lengths } => {
            let plain = off > PLAINER;
            let joints: Vec<Vec3> = stalk(giant, tick, hidden.folds.then_some(eye), hidden.hulls).collect();
            // The kelp of the east is amber.
            let [foot, length, far, head] = if giant.at.x > FIRST as f32 {
                ["kelp_giant_amber_foot", "kelp_giant_amber", "kelp_giant_amber_far", "kelp_giant_amber_top"]
            } else {
                ["kelp_giant_foot", "kelp_giant", "kelp_giant_far", "kelp_giant_top"]
            };
            for (n, pair) in joints.windows(2).enumerate() {
                let top = n > usize::from(lengths);
                let (name, size) = match (top, plain) {
                    (true, true) => (far, 0.7),
                    (true, false) => (head, 1.0),
                    (false, false) if n == 0 => (foot, 1.0),
                    (false, true) => (far, 1.0),
                    (false, false) => (length, 1.0),
                };
                let on = along(pair[1] - pair[0], giant.turn + n as f32 * 1.1);
                d.solid(name, pair[0]).scale(giant.scale * size).orient(on).no_shadow().tag(tag.0, tag.1);
            }
        }
        Grows::Fan(hue) => {
            let name = ["fan_giant", "fan_giant_v", "fan_giant_g"][usize::from(hue) % 3];
            // The water moves it a little, all of it.
            let beat = (tick % WAVE) as f32 / WAVE as f32 * TAU + giant.at.x * 0.01;
            let turn = turn * Turn3::about(vec3(1.0, 0.0, 0.0), 0.022 * trig::sin(beat));
            coral(d, name, giant.at, turn, giant.scale, near, tag);
        }
        Grows::Shelf(hue) => {
            let (trunk, plate) = [("shelf_trunk", "shelf_plate"), ("shelf_trunk_r", "shelf_plate_r")][usize::from(hue) % 2];
            coral(d, trunk, giant.at, turn, giant.scale, near, tag);
            for (at, size) in SHELF {
                coral(d, plate, giant.place(at), turn, giant.scale * size, near, tag);
            }
        }
        Grows::Tree => {
            for (name, up) in [("tree_trunk", 0.0), ("tree_mid", MID)] {
                let at = giant.place(vec3(0.0, 0.0, up));
                let light = pieces::light(name).unwrap_or(Vec3::ZERO);
                let shines = shine(at + turn.apply(light) * giant.scale);
                pieces::solid(d, name, at, shines).scale(giant.scale).orient(turn).no_shadow().tag(tag.0, tag.1);
            }
            for (n, (name, at, heading, scale)) in giant.boughs().enumerate() {
                // They rise and sink by turns, slowly.
                let beat = (tick.wrapping_add(n as u32 * 97) % WAVE) as f32 / WAVE as f32 * TAU;
                let turn = Turn3::about_z(heading) * Turn3::about(vec3(0.0, 1.0, 0.0), 0.02 * trig::sin(beat));
                let light = pieces::light(name).unwrap_or(Vec3::ZERO);
                let shines = shine(at + turn.apply(light) * scale);
                let reach = 60.0 * scale;
                if (hidden.unseen)(at + turn.apply(vec3(52.0, 0.0, -8.0)) * scale, reach + 8.0) {
                    continue;
                }
                pieces::solid(d, name, at, shines).scale(scale).orient(turn).no_shadow().tag(tag.0, tag.1);
            }
        }
        Grows::Rib { broken } => {
            let name = if broken { "bones_rib_broken" } else { "bones_rib" };
            d.solid(name, giant.at).scale(giant.scale).orient(turn).no_shadow().tag(tag.0, tag.1);
        }
        Grows::Joint => {
            d.solid("bones_joint", giant.at).scale(giant.scale).orient(turn).no_shadow().tag(tag.0, tag.1);
        }
        Grows::Skull => {
            for name in ["bones_skull", "bones_jaw"] {
                d.solid(name, giant.at).scale(giant.scale).orient(turn).no_shadow().tag(tag.0, tag.1);
            }
        }
    }
}

/// A coral of the wall, with its shadow near by.
fn coral(d: &mut DrawList, name: &'static str, at: Vec3, turn: Turn3, scale: f32, near: bool, tag: (&'static str, u32)) {
    if near {
        pieces::draw(d, name, at, turn, scale, 0.0, tag);
    } else {
        d.solid(name, at).scale(scale).orient(turn).no_shadow().tag(tag.0, tag.1);
    }
}

impl Giant {
    /// How far round its foot it stands on the ground.
    pub fn foot(&self) -> f32 {
        let wide = match self.grows {
            Grows::Kelp { .. } => 6.0,
            Grows::Fan(_) => 8.0,
            Grows::Shelf(_) => 18.0,
            Grows::Tree => 34.0,
            Grows::Rib { .. } => 100.0,
            Grows::Joint => 22.0,
            Grows::Skull => 70.0,
        };
        wide * self.scale
    }
}

/// Those near a place that give light, for [`crate::lamps`]: each place and its number.
pub(crate) fn lights_near(at: Vec2, reach: f32) -> impl Iterator<Item = (u32, Vec3)> {
    let trees = giants().all.iter().enumerate().filter(|(_, giant)| giant.grows == Grows::Tree);
    (trees.filter(move |(_, giant)| (giant.at.ground() - at).length() < reach))
        .flat_map(|(id, giant)| giant.lights().enumerate().map(move |(n, light)| (id as u32 * 2 + n as u32, light)))
}

/// Where a craft is put that a save has at a place where a giant has come to stand
/// since: at the nearest place round it, and a little higher, where nothing stops it.
/// `held` says whether a giant does there, and `stopped` whether anything does.
pub(crate) fn beside(pos: Vec3, held: &dyn Fn(Vec3) -> bool, stopped: &dyn Fn(Vec3) -> bool) -> Vec3 {
    if !held(pos) {
        return pos;
    }
    let mut tries = (1..=60).flat_map(|n| {
        let far = n as f32 * 8.0;
        let ways = (0..16).map(move |way| Vec2::from_angle(way as f32 * TAU / 16.0) * far);
        ways.flat_map(move |off| [0.0, 40.0, 90.0].map(|up| pos + off.at_height(up)))
    });
    tries.find(|at| !stopped(*at)).unwrap_or(pos)
}
