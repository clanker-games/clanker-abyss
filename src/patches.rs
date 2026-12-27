//! Where one kind of ground ends and the next begins.
//!
//! A land has one key a cell, so a patch of weed or rock would end in a stair
//! of squares. Here every kind is a field instead: a number at each corner of
//! the grid, over 0 where that kind lies, straight between the corners and
//! stirred by finer noise. The line where it is 0 wanders through the cells,
//! and [`Patches::parts`] cuts the land's triangles along it. A cell's own key
//! is that of the most of it, and `seabed::trim_mesh` lays the rest over it.

use std::collections::BTreeMap;

use engine::prelude::*;

use crate::heights::{CELL, COLUMNS, ROWS, Zone, noise};
use crate::seabed;
use crate::{landmarks, wreck};

/// What a place of the open floor is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Sand,
    /// Sand with a little growing on it, the middle tone round a bed of weed.
    Thin,
    Weed,
    Rock,
    /// Ground of its own color: burnt round a vent, grown over in the Hollows.
    Crust,
    /// Rock browned round a crust, and here and there on the hot floor.
    Stain,
}

/// A part of a triangle: what it is, how many bands into the dark by the wreck
/// or into an old flow, and its shape along the ground, with no dents.
pub struct Part {
    pub class: Class,
    pub shade: u8,
    pub shape: Vec<Vec2>,
}

/// The triangles beside one across its three edges, by the cell's column and
/// row and which half of it: the land cuts a cell from its first corner to its
/// last, and its first half has the edge along its top.
pub const fn beside((i, j, half): (i32, i32, usize)) -> [(i32, i32, usize); 3] {
    match half {
        0 => [(i, j - 1, 1), (i + 1, j, 1), (i, j, 1)],
        _ => [(i - 1, j, 0), (i, j + 1, 0), (i, j, 0)],
    }
}

/// The steps ground is lower by in each band of the dark.
pub const SHADES: [f32; 3] = [0.0, 0.4, 0.8];

/// The fields, by their place in a corner's five numbers.
const ROCK: usize = 0;
const WEED: usize = 1;
const CRUST: usize = 2;
const SHADE: usize = 3;
/// How steep the ground is, 1 for a cliff: nothing is cut along it.
const SLOPE: usize = 4;
/// Where weed is thin and where rock is brown: the fields of weed and of crust
/// again, a way out and stirred by noise of their own, so that neither is a
/// ring of one width round what it belongs to.
const THIN: usize = 5;
const STAIN: usize = 6;

/// How steep the ground of the reef has to be before any of it is rock, as
/// [`SLOPE`] has it.
const GENTLE: f32 = 0.75;

/// How much steeper than elsewhere a cliff of the reef is.
const CLIFF: f32 = 0.15;

/// The most the finer noise adds to each.
const STIR: [f32; 7] = [0.3, 0.56, 0.46, 0.42, 0.0, 0.63, 0.46];

/// What the finer noise adds to a field that has its own corners.
fn stir(which: usize, lumps: &dyn Fn(f64, u32) -> f32) -> f32 {
    match which {
        ROCK => 0.15 * lumps(27.0, 770) + 0.05 * lumps(11.0, 771),
        WEED => 0.3 * lumps(26.0, 772) + 0.26 * lumps(13.0, 773),
        CRUST => 0.24 * lumps(21.0, 774) + 0.22 * lumps(12.0, 775),
        _ => 0.3 * lumps(24.0, 776) + 0.12 * lumps(11.0, 777),
    }
}

pub struct Patches {
    /// The five fields at each corner of the grid.
    fields: Vec<[f32; 5]>,
    zones: Vec<Zone>,
    /// The hot vents by each cell: where, and how far its crust reaches.
    vents: BTreeMap<i32, Vec<(Vec2, f32)>>,
}

/// How much a kind has to be given before it lies in a zone: rock, then weed.
const fn asks(zone: Zone) -> [f32; 2] {
    match zone {
        Zone::Reef | Zone::BlueHole => [1.15, 1.6],
        Zone::Lantern => [1.2, 1.45],
        Zone::Flats => [1.0, 0.56],
        Zone::Graveyard => [1.3, 1.6],
        Zone::Kelp => [1.0, 0.02],
        Zone::Wall => [0.95, 1.6],
        Zone::Hollows => [-0.15, 1.6],
        Zone::Vents | Zone::Trench => [-1.5, 1.6],
    }
}

/// Whether a place may be near the wreck or a landmark.
fn by_built(at: Vec2) -> bool {
    (at - seabed::WRECK).length() < 440.0 || landmarks::taken(at, 40.0)
}

/// How deep in the dark at the foot of the wreck or a landmark a place is, in
/// bands: 3 against it, and less than 1 out of the dark.
fn foot(at: Vec2, floor: f32) -> f32 {
    const BAND: f32 = 4.0;
    let at = at.at_height(floor + 4.0);
    let hull = wreck::from_hull(at);
    let met = |room: f32| landmarks::in_landmark(at, room);
    let (mut free, mut inside) = (0.0, BAND * 4.0);
    if met(inside) {
        for _ in 0..6 {
            let half = (free + inside) * 0.5;
            if met(half) { inside = half } else { free = half }
        }
    }
    let inside = inside.min(hull);
    3.0 - inside / BAND
}

impl Patches {
    /// From the height of the ground at each corner, and how far each cell
    /// stands over the ground round it.
    pub fn new(tops: &[f32], over_near: &[f32]) -> Patches {
        let across = COLUMNS + 1;
        let top = |i: i32, j: i32| tops[(j * across + i) as usize];
        let zones: Vec<Zone> = (0..COLUMNS * ROWS)
            .map(|n| {
                let (x, y) = seabed::middle(n % COLUMNS, n / COLUMNS);
                Zone::at(vec2(x, y))
            })
            .collect();
        // Eased from zone to zone, so a kind thins out where its zone ends.
        let asked: [Vec<f32>; 2] = std::array::from_fn(|which| {
            let values: Vec<f32> = zones.iter().map(|&zone| asks(zone)[which]).collect();
            crate::ground::blurred(&values, COLUMNS, 2)
        });
        // How steep a cell is: 1 is what counts as a cliff.
        let slopes: Vec<f32> = (0..COLUMNS * ROWS)
            .map(|n| {
                let (i, j) = (n % COLUMNS, n / COLUMNS);
                let four = [top(i, j), top(i + 1, j), top(i, j + 1), top(i + 1, j + 1)];
                let (low, high) = four.iter().fold((f32::MAX, f32::MIN), |(low, high), &z| (low.min(z), high.max(z)));
                (high - low) / 15.0
            })
            .collect();
        // Along the wreck's slope of sand single cells are as steep as a cliff,
        // which would be scraps of rock on it: there it is the slope of the
        // ground round a cell that says.
        let around = crate::ground::blurred(&slopes, COLUMNS, 1);
        let mut fields: Vec<[f32; 5]> = (0..across * (ROWS + 1))
            .map(|n| {
                let (i, j) = (n % across, n / across);
                let round = [(i - 1, j - 1), (i, j - 1), (i - 1, j), (i, j)]
                    .map(|(i, j)| (j.clamp(0, ROWS - 1) * COLUMNS + i.clamp(0, COLUMNS - 1)) as usize);
                let mean = |of: &[f32]| round.iter().map(|&cell| of[cell]).sum::<f32>() * 0.25;
                let share = |of: &dyn Fn(Zone) -> bool| round.iter().filter(|&&cell| of(zones[cell])).count() as f32 * 0.25;
                let (slope, near) = (mean(&slopes), mean(over_near));
                let steepest = round.iter().map(|&cell| slopes[cell]).fold(0.0, f32::max);
                let (x, y) = (f64::from(i * CELL), f64::from(j * CELL));
                let lumps = |wide: f64, salt: u32| noise(x, y, wide, salt) as f32;
                let (patch, fine) = (lumps(170.0, 97), lumps(60.0, 98));
                let bare = slope * 0.75 + near * 0.07 + patch * 0.5 + fine * 0.3 - mean(&asked[0]);
                // On the reef gentle ground stays sand, however far it stands
                // over what is round it: the level top of a mound was a sheet of
                // rock with ruled edges. The ground round about says how gentle.
                let reef = share(&Zone::is_reef);
                let bare = bare + (bare.min((mean(&around) - GENTLE) * 2.2) - bare) * reef;
                // All of a cliff is rock, whatever lies round it.
                let wreck = share(&|zone| zone == Zone::Graveyard);
                let steepest = steepest + (mean(&around) - steepest) * wreck;
                // A steeper one on the reef, whose mounds rise in steps of a
                // cell: each corner of such a step had all of the level ground
                // by it as rock.
                let cliff = 0.9 + CLIFF * reef;
                // Never far over or under what the finer noise adds, or the
                // line would run ruled from one side of a cell to the other.
                // By the ground all round too, so that it ends by the foot of a
                // cliff and not half a cell out on the sand.
                let rock = bare.max((steepest * 0.7 + slope * 0.3 - cliff) * 1.2).clamp(-0.8, 0.75);
                // The finest of them are holes in a bed.
                let weed = patch * 0.4 + lumps(62.0, 99) * 0.75 + lumps(33.0, 763) * 0.45 - slope * 0.45 - near * 0.03 - mean(&asked[1]);
                let grown = (fine - 0.5).min(patch).min(1.0 - slope);
                let hot = share(&|zone| zone == Zone::Vents);
                // Flecks out on the floor; by a vent see `Patches::warm`.
                let burnt = (lumps(58.0, 762) * 0.9 - 0.78).min(-0.2);
                let crust = if share(&|zone| zone == Zone::Hollows) == 1.0 {
                    // With hardly a brown edge.
                    if grown < 0.0 { grown * 6.0 } else { grown }
                } else if hot > 0.0 {
                    burnt
                } else {
                    -1.0
                };
                // Old flows on the hot floor.
                let flow = lumps(110.0, 760) * 0.55 + lumps(44.0, 761) * 0.9;
                let flow = (1.1 + flow * 1.9) * hot;
                let at = vec2(x as f32, y as f32);
                let foot = if by_built(at) { foot(at, top(i, j)) } else { -1.0 };
                [rock, weed, crust, flow.max(foot), slope]
            })
            .collect();
        // No scraps of rock on sand and no holes of sand in rock, but for a cliff.
        for (way, off) in [(1.0, -0.42), (-1.0, 0.42)] {
            for island in islands(&fields, |at| at[ROCK] * way > 0.0, 24) {
                let by_wreck = |n: usize| {
                    let (i, j) = ((n as i32 % across).min(COLUMNS - 1), (n as i32 / across).min(ROWS - 1));
                    zones[(j * COLUMNS + i) as usize] == Zone::Graveyard
                };
                let small = island.len() < 8 && (way < 0.0 || island.iter().all(|&n| fields[n][SLOPE] < 1.0));
                if small || way > 0.0 && by_wreck(island[0]) {
                    island.into_iter().for_each(|n| fields[n][ROCK] = off);
                }
            }
        }
        // Nor any the finer noise would make, away from where the two meet.
        let sides: Vec<bool> = fields.iter().map(|at| at[ROCK] > 0.0).collect();
        for n in 0..across * (ROWS + 1) {
            let (i, j) = (n % across, n / across);
            let round = (-1..=1).flat_map(|b| (-1..=1).map(move |a| (i + a, j + b)));
            let on = round.filter(|(i, j)| (0..across).contains(i) && (0..=ROWS).contains(j));
            let rock = on.filter(|(i, j)| sides[(j * across + i) as usize]).count();
            match rock {
                0 => fields[n as usize][ROCK] = -0.5,
                9 => fields[n as usize][ROCK] = 0.45,
                _ => {}
            }
        }
        // And no thin weed with no bed in it.
        for island in islands(&fields, |at| at[WEED] > -0.45, i32::MAX as usize) {
            if island.iter().all(|&n| fields[n][WEED] < 0.12) {
                island.into_iter().for_each(|n| fields[n][WEED] -= 0.6);
            }
        }
        Patches { fields, zones, vents: vents() }
    }

    pub fn zone(&self, i: i32, j: i32) -> Zone {
        self.zones[(j * COLUMNS + i) as usize]
    }

    /// The five fields at a place, before the finer noise.
    fn even(&self, at: Vec2) -> [f32; 5] {
        let (x, y) = (at.x / CELL as f32, at.y / CELL as f32);
        let (last, lowest) = ((COLUMNS - 1) as f32, (ROWS - 1) as f32);
        let (i, j) = (x.floor().clamp(0.0, last), y.floor().clamp(0.0, lowest));
        let (u, v) = (x - i, y - j);
        let corner = |a: i32, b: i32| self.fields[((j as i32 + b) * (COLUMNS + 1) + i as i32 + a) as usize];
        // By the land's own two triangles.
        let (first, last) = (corner(0, 0), corner(1, 1));
        let (beside, one, two) = if u >= v { (corner(1, 0), u - v, v) } else { (corner(0, 1), v - u, u) };
        std::array::from_fn(|n| first[n] + (beside[n] - first[n]) * one + (last[n] - first[n]) * two)
    }

    /// The field of the crust by the vents near a place, over 0 as far as the
    /// crust of one reaches.
    fn warm(&self, at: Vec2) -> f32 {
        let vents = self.by_vent(at).into_iter().flatten();
        vents.map(|&(vent, reach)| (1.0 - (at - vent).length() / reach) * 1.1).fold(f32::MIN, f32::max)
    }

    fn by_vent(&self, at: Vec2) -> Option<&Vec<(Vec2, f32)>> {
        let [i, j] = [at.x, at.y].map(|v| (v / CELL as f32).floor() as i32);
        self.vents.get(&(j * COLUMNS + i))
    }

    fn field(&self, which: usize, at: Vec2) -> f32 {
        let (x, y) = (f64::from(at.x), f64::from(at.y));
        let lumps = |wide: f64, salt: u32| noise(x, y, wide, salt) as f32;
        let (own, stir) = match which {
            THIN => (WEED, 0.13 + 0.3 * lumps(37.0, 778) + 0.2 * lumps(15.0, 780)),
            STAIN => (CRUST, 0.04 + 0.2 * lumps(33.0, 779) + 0.16 * lumps(14.0, 781)),
            _ => (which, self::stir(which, &lumps)),
        };
        let evens = self.even(at);
        let mut even = evens[own];
        // Rock ends in a line that wanders where the ground is near level. Where
        // it turns up into a cliff that is a line of the land's own.
        let stir = if which == ROCK { stir * (1.0 + 0.5 * (1.0 - evens[SLOPE] / 0.8).clamp(0.0, 1.0)) } else { stir };
        if own == CRUST {
            even = even.max(self.warm(at));
        }
        // A plate's side is no straight line between two corners of the grid.
        if which == SHADE && by_built(at) {
            even = foot(at, seabed::floor_height(at.x, at.y));
        }
        even + stir
    }

    /// What a place is.
    pub fn class(&self, at: Vec2) -> Class {
        if self.field(CRUST, at) >= 0.0 {
            Class::Crust
        } else if self.field(ROCK, at) >= 0.0 {
            if self.field(STAIN, at) >= 0.0 { Class::Stain } else { Class::Rock }
        } else {
            match (self.field(WEED, at) >= 0.0, self.field(THIN, at) >= 0.0) {
                (true, _) => Class::Weed,
                (_, true) => Class::Thin,
                _ => Class::Sand,
            }
        }
    }

    /// What the most of a cell is.
    pub fn most(&self, i: i32, j: i32) -> Class {
        let place = |u: f32, v: f32| vec2(i as f32 + u, j as f32 + v) * CELL as f32;
        let nine = [0.2, 0.5, 0.8].map(|v| [0.2, 0.5, 0.8].map(|u| self.class(place(u, v))));
        let count = |class: Class| nine.iter().flatten().filter(|&&one| one == class).count();
        [Class::Rock, Class::Sand, Class::Thin, Class::Weed, Class::Stain, Class::Crust]
            .into_iter()
            .rev()
            .max_by_key(|&class| count(class))
            .unwrap_or(Class::Sand)
    }

    /// A triangle of the land, by its corners along the ground, cut where one
    /// kind of ground or one band of the dark meets another.
    pub fn parts(&self, tri: [Vec2; 3]) -> Vec<Part> {
        let middle = (tri[0] + tri[1] + tri[2]) * (1.0 / 3.0);
        // Which side of every edge a place is, or none when the noise says.
        let edges = [(CRUST, 0.0), (STAIN, 0.0), (ROCK, 0.0), (WEED, 0.0), (THIN, 0.0), (SHADE, 1.0), (SHADE, 2.0)];
        // Never quite at a corner, where which cell it is of is not plain.
        let evens = tri.map(|at| self.even(at + (middle - at) * 0.001));
        let settled = edges.iter().all(|&(which, edge)| {
            // The two of the others' corners are up to so much over them.
            let own = match which {
                THIN => WEED,
                STAIN => CRUST,
                _ => which,
            };
            let off = evens.map(|even| even[own] - edge);
            off.iter().all(|&off| off > STIR[which]) || off.iter().all(|&off| off < -STIR[which])
        });
        let by_vent = self.by_vent(middle).is_some();
        if settled && !by_vent && !(by_built(middle) && evens.iter().any(|even| even[SHADE] > -1.0)) {
            return vec![Part { class: self.class(middle), shade: self.shade(middle), shape: tri.to_vec() }];
        }
        let halfway = |a: usize, b: usize| (tri[a] + tri[b]) * 0.5;
        let (ab, bc, ca) = (halfway(0, 1), halfway(1, 2), halfway(2, 0));
        let mut parts: Vec<Part> = Vec::new();
        // In four where the edge is to wander within a cell: round a bed of
        // weed, a crust and rock, and at the foot of what was built.
        let crossed = |which: usize, edge: f32| {
            let off = [tri[0], tri[1], tri[2], ab, bc, ca].map(|at| self.off(which, edge, at) >= 0.0);
            off != [off[0]; 6]
        };
        let bare = evens.iter().all(|even| even[ROCK] > STIR[ROCK]);
        let steep = evens.iter().all(|even| even[SLOPE] > 0.8);
        let fine = (!steep && crossed(ROCK, 0.0)) || crossed(CRUST, 0.0) || crossed(STAIN, 0.0) || (!bare && (crossed(WEED, 0.0) || crossed(THIN, 0.0))) || by_built(middle);
        let fine = fine || by_vent;
        let four = |[a, b, c]: [Vec2; 3]| {
            let (ab, bc, ca) = ((a + b) * 0.5, (b + c) * 0.5, (c + a) * 0.5);
            [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]
        };
        let small: Vec<[Vec2; 3]> = match fine {
            true if by_vent => four(tri).into_iter().flat_map(four).collect(),
            true => four(tri).to_vec(),
            false => vec![tri],
        };
        for small in small {
            let (crust, rest) = self.split(small.to_vec(), CRUST, 0.0);
            let (rock, rest) = self.split(rest, ROCK, 0.0);
            let (stain, rock) = self.split(rock, STAIN, 0.0);
            let (weed, rest) = self.split(rest, WEED, 0.0);
            let (thin, sand) = self.split(rest, THIN, 0.0);
            let six = [(Class::Crust, crust), (Class::Stain, stain), (Class::Rock, rock), (Class::Weed, weed), (Class::Thin, thin), (Class::Sand, sand)];
            for (class, shape) in six {
                let (dark, none) = self.split(shape, SHADE, 1.0);
                let (darkest, dark) = self.split(dark, SHADE, 2.0);
                for (shade, shape) in (0..).zip([none, dark, darkest]) {
                    if shape.len() >= 3 {
                        parts.push(Part { class, shade, shape });
                    }
                }
            }
        }
        // All of one kind after all: the triangle whole.
        if let Some(first) = parts.first()
            && parts.iter().all(|part| (part.class, part.shade) == (first.class, first.shade))
        {
            return vec![Part { class: first.class, shade: first.shade, shape: tri.to_vec() }];
        }
        joined(parts)
    }

    /// How many bands into the dark a place is.
    pub fn shade(&self, at: Vec2) -> u8 {
        match self.field(SHADE, at) {
            2.0.. => 2,
            1.0.. => 1,
            _ => 0,
        }
    }

    /// How far a field is over `edge` at a corner of a shape. Where that is next
    /// to nothing the places round it say, or one corner alone would be a dot of
    /// its own kind of ground.
    fn off(&self, which: usize, edge: f32, at: Vec2) -> f32 {
        let off = self.field(which, at) - edge;
        if off.abs() > 0.14 {
            return off;
        }
        let round = (0..6).map(|n| self.field(which, at + Vec2::from_angle(n as f32 * std::f32::consts::TAU / 6.0) * 3.0) - edge);
        let mean = round.sum::<f32>() / 6.0;
        if mean < 0.0 { mean.min(-0.02) } else { mean.max(0.02) }
    }

    /// A shape in two where a field is `edge`: what lies over it, and the rest.
    fn split(&self, shape: Vec<Vec2>, which: usize, edge: f32) -> (Vec<Vec2>, Vec<Vec2>) {
        let off: Vec<f32> = shape.iter().map(|&at| self.off(which, edge, at)).collect();
        if off.iter().all(|&off| off >= 0.0) {
            return (shape, Vec::new());
        }
        if off.iter().all(|&off| off < 0.0) {
            return (Vec::new(), shape);
        }
        let (mut over, mut under) = (Vec::new(), Vec::new());
        for n in 0..shape.len() {
            let next = (n + 1) % shape.len();
            if off[n] >= 0.0 { over.push(shape[n]) } else { under.push(shape[n]) }
            if (off[n] >= 0.0) != (off[next] >= 0.0) {
                let cross = self.cross((shape[n], off[n]), (shape[next], off[next]), which, edge);
                over.push(cross);
                under.push(cross);
            }
        }
        (over, under)
    }

    /// Where between two places a field is `edge`: the same place whichever of
    /// them comes first, so that two shapes that share the line meet.
    fn cross(&self, one: (Vec2, f32), two: (Vec2, f32), which: usize, edge: f32) -> Vec2 {
        let ((mut a, mut at_a), (mut b, mut at_b)) = if (one.0.x, one.0.y) < (two.0.x, two.0.y) { (one, two) } else { (two, one) };
        let mut at = a;
        for _ in 0..3 {
            at = a + (b - a) * (at_a / (at_a - at_b)).clamp(0.05, 0.95);
            let there = self.field(which, at) - edge;
            if (there >= 0.0) == (at_a >= 0.0) { (a, at_a) = (at, there) } else { (b, at_b) = (at, there) }
        }
        at
    }
}

/// The corners of the grid that `lies` says something of, in groups of those that
/// are side by side, each group of fewer than `under`.
fn islands(fields: &[[f32; 5]], lies: impl Fn(&[f32; 5]) -> bool, under: usize) -> Vec<Vec<usize>> {
    let across = (COLUMNS + 1) as usize;
    let mut seen = vec![false; fields.len()];
    let mut found = Vec::new();
    for first in 0..fields.len() {
        if seen[first] || !lies(&fields[first]) {
            continue;
        }
        seen[first] = true;
        let mut island = vec![first];
        let mut next = 0;
        while let Some(&n) = island.get(next) {
            next += 1;
            let (i, j) = (n % across, n / across);
            let beside = [(i > 0, -1), (i + 1 < across, 1), (j > 0, -(across as isize)), (j + 1 < fields.len() / across, across as isize)];
            for (_, off) in beside.into_iter().filter(|(on, _)| *on) {
                let there = n.wrapping_add_signed(off);
                if !seen[there] && lies(&fields[there]) {
                    seen[there] = true;
                    island.push(there);
                }
            }
        }
        if island.len() < under {
            found.push(island);
        }
    }
    found
}

/// How far a corner may be out of line and be left out, in units.
const IN_LINE: f32 = 0.03;

/// How far `at` lies to the side of the way from `a` to `b`: over 0 to its right
/// as y goes down, which is inward for a shape that goes round as the land's
/// triangles do, or the other way for `way` under 0.
fn inward(a: Vec2, b: Vec2, at: Vec2, way: f32) -> f32 {
    let (along, off) = (b - a, at - a);
    (along.x * off.y - along.y * off.x) * way / along.length().max(0.001)
}

/// The parts with those of one kind that make a shape with no dents made one,
/// two at a time: a triangle cut in four to be cut finely needs few of the lines.
fn joined(mut parts: Vec<Part>) -> Vec<Part> {
    let area = |shape: &[Vec2]| {
        shape[1..].windows(2).map(|two| (two[0] - shape[0]).x * (two[1] - shape[0]).y - (two[0] - shape[0]).y * (two[1] - shape[0]).x).sum::<f32>()
    };
    let mut one = 0;
    while one < parts.len() {
        let way = area(&parts[one].shape).signum();
        let found = (one + 1..parts.len()).find_map(|two| {
            let (a, b) = (&parts[one], &parts[two]);
            let whole = ((a.class, a.shade) == (b.class, b.shade)).then(|| union(&a.shape, &b.shape, way))??;
            Some((two, whole))
        });
        match found {
            Some((two, whole)) => {
                parts.remove(two);
                parts[one].shape = whole;
                // What did not fit it before may now.
                one = 0;
            }
            None => one += 1,
        }
    }
    parts
}

/// Two shapes that share a side as one, if that has no dents.
fn union(a: &[Vec2], b: &[Vec2], way: f32) -> Option<Vec<Vec2>> {
    let (n, m) = (a.len(), b.len());
    let (i, j) = (0..n)
        .flat_map(|i| (0..m).map(move |j| (i, j)))
        .find(|&(i, j)| a[i] == b[(j + 1) % m] && a[(i + 1) % n] == b[j])?;
    // Round the first from the end of the side to its start, then the second.
    let mut ring: Vec<Vec2> = (0..n).map(|k| a[(i + 1 + k) % n]).collect();
    ring.extend((2..m).map(|k| b[(j + k) % m]));
    // Without what lies in line.
    let mut k = 0;
    while k < ring.len() && ring.len() > 3 {
        let last = ring.len();
        let (before, after) = (ring[(k + last - 1) % last], ring[(k + 1) % last]);
        if inward(before, after, ring[k], way).abs() < IN_LINE { ring.remove(k); } else { k += 1; }
    }
    let count = ring.len();
    let round = (0..count).all(|k| inward(ring[k], ring[(k + 1) % count], ring[(k + 2) % count], way) > 0.0);
    round.then_some(ring)
}

/// A place along the ground as it is written, in tenths of a unit.
pub type Tenths = [i32; 2];

pub fn tenths(at: Vec2) -> Tenths {
    [at.x, at.y].map(|v| (v * 10.0).round() as i32)
}

/// A corner of a shape of the triangle `half` of the cell `i`, `j`, put back on
/// the cell's diagonal where the rounding has it over that.
pub fn kept(at: Tenths, (i, j, half): (i32, i32, usize)) -> Tenths {
    let [x, y] = [at[0] - i * CELL * 10, at[1] - j * CELL * 10];
    let over = if half == 0 { y > x } else { x > y };
    if over { [at[0], j * CELL * 10 + x] } else { at }
}

/// How far `at` lies off the way from `a` to `b`, in tenths, if it is beside
/// that way and at neither end of it, and how far along it is, 0 to 1.
fn off_way(a: Tenths, b: Tenths, at: Tenths) -> Option<(f32, f32)> {
    let to = |p: Tenths| ((p[0] - a[0]) as f32, (p[1] - a[1]) as f32);
    let ((bx, by), (x, y)) = (to(b), to(at));
    let long = (bx * bx + by * by).sqrt();
    let along = (x * bx + y * by) / long;
    (at != a && at != b && along > 0.0 && along < long).then(|| ((bx * y - by * x).abs() / long, along / long))
}

/// How far a corner may be off a side within a triangle and still be one of the
/// side's, in tenths: both ends of the side and it are rounded.
const WELDED: f32 = 1.2;

/// Puts in each shape every corner of the others that lies on a side of it, so
/// that two that meet share the whole of their line, and nothing of the ground
/// under them shows between. `corners` are of the triangle's own shapes, `round`
/// of what is laid on the triangles beside it, and `on` its three corners: a side
/// on its own edge takes only what is quite on it, and is never bent.
pub fn welded(shape: &[Tenths], corners: &[Tenths], round: &[Tenths], on: [Tenths; 3]) -> Vec<Tenths> {
    let quite = |a: Tenths, b: Tenths, at: Tenths| at == a || at == b || off_way(a, b, at).is_some_and(|(off, _)| off < 0.01);
    let mut whole: Vec<Tenths> = Vec::new();
    for n in 0..shape.len() {
        let (a, b) = (shape[n], shape[(n + 1) % shape.len()]);
        if a == b {
            continue;
        }
        let edge = (0..3).any(|n| quite(on[n], on[(n + 1) % 3], a) && quite(on[n], on[(n + 1) % 3], b));
        let most = if edge { 0.01 } else { WELDED };
        let others = corners.iter().chain(if edge { round } else { &[] });
        let mut between: Vec<(f32, Tenths)> = others
            .filter_map(|&at| off_way(a, b, at).filter(|&(off, _)| off < most).map(|(_, along)| (along, at)))
            .collect();
        between.sort_by(|a, b| a.0.total_cmp(&b.0));
        whole.push(a);
        whole.extend(between.into_iter().map(|(_, at)| at));
    }
    whole.dedup();
    whole
}

/// A shape as triangles, cut so that they are as wide as they can be, a thin one
/// counting for much and one of no width for most: a shape has corners in line,
/// and a fan from one of its own would be slivers.
pub fn triangles(shape: &[Tenths]) -> Vec<[Tenths; 3]> {
    let count = shape.len();
    if count < 3 {
        return Vec::new();
    }
    let cost = |a: usize, b: usize, c: usize| {
        let of = |n: usize| (shape[n][0] as f32, shape[n][1] as f32);
        let ((ax, ay), (bx, by), (cx, cy)) = (of(a), of(b), of(c));
        let area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
        let long = [(bx - ax, by - ay), (cx - bx, cy - by), (ax - cx, ay - cy)].map(|(x, y)| x * x + y * y);
        let wide = area / long.into_iter().fold(1.0, f32::max).sqrt();
        if wide > 0.01 { 1.0 / wide } else { 1000.0 - 1000.0 * wide }
    };
    // The best cut of every run of corners, from the short ones to the whole.
    let mut best = vec![(0.0, 0); count * count];
    for run in 2..count {
        for a in 0..count - run {
            let c = a + run;
            best[a * count + c] = (a + 1..c)
                .map(|b| (cost(a, b, c) + best[a * count + b].0 + best[b * count + c].0, b))
                .fold((f32::MAX, a + 1), |least, one| if one.0 < least.0 { one } else { least });
        }
    }
    let (mut out, mut runs) = (Vec::new(), vec![(0, count - 1)]);
    while let Some((a, c)) = runs.pop() {
        if c - a >= 2 {
            let b = best[a * count + c].1;
            out.push([shape[a], shape[b], shape[c]]);
            runs.extend([(b, c), (a, b)]);
        }
    }
    out
}

/// How far past the foot of a vent its crust reaches, about.
const CRUSTED: f32 = 9.0;

/// The hot vents by each cell they may be of: [`Patches::vents`].
fn vents() -> BTreeMap<i32, Vec<(Vec2, f32)>> {
    let mut by_cell: BTreeMap<i32, Vec<(Vec2, f32)>> = BTreeMap::new();
    for (_, spot) in seabed::standing().filter(|(_, spot)| spot.stands.warms()) {
        let at = vec2(spot.x as f32, spot.y as f32);
        if Zone::at(at) != Zone::Vents {
            continue;
        }
        let reach = seabed::foot_of(spot.name()) * spot.scale() + CRUSTED;
        // As far as the finer noise can carry it.
        let cells = (reach * 1.7 / CELL as f32).ceil() as i32;
        let (ci, cj) = (spot.x / CELL, spot.y / CELL);
        for (i, j) in (cj - cells..=cj + cells).flat_map(|j| (ci - cells..=ci + cells).map(move |i| (i, j))) {
            if (0..COLUMNS).contains(&i) && (0..ROWS).contains(&j) {
                by_cell.entry(j * COLUMNS + i).or_default().push((at, reach));
            }
        }
    }
    by_cell
}
