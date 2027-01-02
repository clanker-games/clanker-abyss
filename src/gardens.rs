//! What stands on the floor beside the even grids of [`crate::seabed`]: seams of
//! garnet in the shallows and of jade round the cobalt, torn pieces of hulls in
//! the deep, and the gardens of the slope, where the light stops: pens in the
//! sand, great fans across the current, glass sponges and black coral on the
//! ledges, feather stars on the rocks and soft coral under the roofs of the caves.
//!
//! Each comes in clumps: a square of the sea has one place, or none, and what
//! belongs to it stands round that. All of it is laid after the grids and in the
//! order below, since a save names a spot by its place in the list: what is new
//! goes at the end, and nothing here may change what is laid before it.

use std::f32::consts::TAU;

use engine::prelude::*;

use crate::finds;
use crate::heights::noise;
use crate::landmarks;
use crate::sites;
use crate::seabed::{BASE_LEVEL, BASE_SITE, BLUE_HOLE, EAST, EAST_SITE, LANE_HALF, Ore, Pass, SOUTH, START_BOAT, Spot, Stands, WRECK, Zone, floor_height, from_lane, mixed, roof};
use crate::wreck;

/// The squares that say what is near a place while it is laid.
const NEST: i32 = 128;
/// How many of them from west to east, and from north to south.
const NESTS: (i32, i32) = (EAST as i32 / NEST, SOUTH as i32 / NEST);

/// The spots so far, and which are in each square.
pub(crate) struct Laid<'a> {
    all: &'a mut Vec<Spot>,
    nests: Vec<Vec<u32>>,
    pass: Pass,
    /// How many spots there were before this pass.
    before: usize,
}

impl Laid<'_> {
    pub(crate) fn put(&mut self, spot: Spot) {
        self.nests[(spot.y / NEST * NESTS.0 + spot.x / NEST) as usize].push(self.all.len() as u32);
        self.all.push(spot);
    }

    fn near(&self, at: Vec2, reach: f32) -> impl Iterator<Item = &Spot> {
        let nest = |v: f32, nests: i32| ((v / NEST as f32).floor() as i32).clamp(0, nests - 1);
        let (left, right) = (nest(at.x - reach, NESTS.0), nest(at.x + reach, NESTS.0));
        (nest(at.y - reach, NESTS.1)..=nest(at.y + reach, NESTS.1))
            .flat_map(move |j| (left..=right).map(move |i| (j * NESTS.0 + i) as usize))
            .flat_map(|nest| self.nests[nest].iter())
            .map(|&id| &self.all[id as usize])
            .filter(move |spot| (spot.pos().ground() - at).length() <= reach)
    }

    /// Whether a thing so wide has a place to itself at a height: off every rock,
    /// and off what is gathered, which must be seen and be got at.
    fn is_free(&self, at: Vec3, wide: f32) -> bool {
        self.is_free_by(at, wide, 4.0)
    }

    /// The same, so far off what lies loose.
    pub(crate) fn is_free_by(&self, at: Vec3, wide: f32, loose: f32) -> bool {
        !self.near(at.ground(), 60.0).any(|spot| {
            let off = (spot.pos().ground() - at.ground()).length();
            let own = match spot.stands {
                stands if let Some((round, _)) = stands.drum() => round * spot.scale(),
                Stands::Hulk => 24.0,
                Stands::Node(_) => 11.0,
                Stands::Loose(_) => loose,
                _ => return false,
            };
            (spot.z - at.z).abs() < 60.0 && off < own + wide
        })
    }
}

/// What lies after the grids, in its order.
pub(crate) fn lay(all: &mut Vec<Spot>, pass: Pass, before: usize) {
    let mut laid = Laid { all, before, nests: vec![Vec::new(); (NESTS.0 * NESTS.1) as usize], pass };
    for (id, spot) in laid.all.iter().enumerate() {
        laid.nests[(spot.y / NEST * NESTS.0 + spot.x / NEST) as usize].push(id as u32);
    }
    seams(&mut laid);
    hulks(&mut laid);
    stars(&mut laid);
    gardens(&mut laid);
    droops(&mut laid);
    nets(&mut laid);
    // There is one blue hole, and the four sites are in the first crater.
    if pass == Pass::First {
        hole(&mut laid);
        sites::lay(&mut laid);
    }
}

/// The ground at a place, in a tunnel or in the open: its height, or None where
/// nothing may stand. `room` is what must be clear over it in a tunnel, and `steep`
/// how far the ground may rise or fall in 9 units.
pub(crate) fn ground(pass: Pass, at: Vec2, cave: bool, room: f32, steep: f32) -> Option<f32> {
    if pass.edge(at) < 60.0 || !pass.has(at) {
        return None;
    }
    let floor = pass.floor(at.x, at.y);
    let z = match (pass.roof(at.x, at.y), cave) {
        (Some((under, _)), true) if under - floor >= room => floor,
        (Some((_, top)), false) => top,
        (None, false) => floor,
        _ => return None,
    };
    let taken = z > -11.0
        || (at - BASE_SITE.ground()).length() < BASE_LEVEL
        || (at - EAST_SITE.ground()).length() < BASE_LEVEL
        || (at - START_BOAT.ground()).length() < 40.0
        || from_lane(at) < LANE_HALF
        || landmarks::taken(at, 10.0)
        || finds::taken(at, 10.0)
        || (at - WRECK).length() < 440.0 && wreck::in_wreck(at.at_height(z + 9.0), 12.0);
    if taken || rises(pass, at, z, 9.0) > steep {
        return None;
    }
    Some(z)
}

/// How far the ground at a height rises or falls `off` units away, at most.
fn rises(pass: Pass, at: Vec2, z: f32, off: f32) -> f32 {
    [vec2(off, 0.0), vec2(-off, 0.0), vec2(0.0, off), vec2(0.0, -off)]
        .into_iter()
        .map(|way| (ground_by(pass, at + way, z) - z).abs())
        .fold(0.0, f32::max)
}

/// The height of the ground at a place that goes on from one at `z`: the floor, or
/// the top of the rock over a tunnel.
fn ground_by(pass: Pass, at: Vec2, z: f32) -> f32 {
    let floor = pass.floor(at.x, at.y);
    match pass.roof(at.x, at.y) {
        Some((_, top)) if (top - z).abs() < (floor - z).abs() => top,
        _ => floor,
    }
}

/// The draws of one square of a grid: a number below `of` for each `n`.
#[derive(Clone, Copy)]
struct Draws {
    square: (i32, i32),
    salt: u32,
}

impl Draws {
    fn draw(self, n: u32, of: u32) -> i32 {
        (mixed(self.square.0, self.square.1, self.salt + n) % of) as i32
    }

    /// From 0 to 1.
    fn share(self, n: u32) -> f32 {
        self.draw(n, 1000) as f32 / 1000.0
    }

    /// A place in its square, `side` wide.
    fn place(self, side: i32) -> Vec2 {
        vec2((self.square.0 * side + self.draw(0, side as u32)) as f32, (self.square.1 * side + self.draw(1, side as u32)) as f32)
    }
}

/// The squares of a grid of a pass over the sea, row by row.
fn squares(pass: Pass, side: i32, salt: u32) -> impl Iterator<Item = Draws> {
    pass.squares(side).map(move |square| Draws { square, salt })
}

/// As tall as the water over it lets it be, and no taller.
fn fits(size: i32, stands: Stands, z: f32) -> i32 {
    size.min(((-z - 6.0) / stands.high() * 100.0) as i32).max(12)
}

/// The seams: a few nodes and loose pieces of one ore, near one another.
const SEAM: i32 = 210;

fn seams(laid: &mut Laid) {
    let pass = laid.pass;
    for draws in squares(pass, SEAM, 1200) {
        let middle = draws.place(SEAM);
        let zone = pass.zone(middle);
        let Some((ore, kept)) = (match zone {
            Zone::Reef => Some((Ore::Garnet, 46)),
            // What a crew comes to it for.
            Zone::Lantern => Some((Ore::Garnet, 84)),
            Zone::Flats => Some((Ore::Garnet, 50)),
            Zone::Kelp => Some((Ore::Garnet, 34)),
            Zone::Graveyard | Zone::BlueHole => Some((Ore::Jade, 70)),
            Zone::Wall => Some((Ore::Jade, 48)),
            Zone::Hollows => Some((Ore::Jade, 60)),
            Zone::Vents | Zone::Trench => None,
        }) else {
            continue;
        };
        if draws.draw(2, 100) >= kept {
            continue;
        }
        // In a tunnel all of a seam is in it, where there is one.
        let cave = pass.roof(middle.x, middle.y).is_some();
        for n in 0..3 + draws.draw(4, 3) as u32 {
            let own = 10 + n * 5;
            let at = middle + Vec2::from_angle(draws.share(own) * TAU) * (10.0 + 48.0 * draws.share(own + 1));
            let at = vec2(at.x.round(), at.y.round());
            // The best of a seam is its first: a node, to cut.
            let node = n == 0 || draws.draw(own + 2, 100) < if ore == Ore::Jade { 60 } else { 34 };
            let stands = if node { Stands::Node(ore) } else { Stands::Loose(ore) };
            let Some(z) = ground(pass, at, cave, 30.0, 7.5) else {
                continue;
            };
            // The sand lanes of the reef are bare, and jade is not in the shallow end
            // of the blue hole nor garnet down its throat.
            let depth = -z;
            let fit = match ore {
                // What must be cut is not by a beach, where one stands and cannot;
                // a loose piece there is a wader's.
                Ore::Garnet => (if node { 26.0 } else { 0.0 }..if zone.is_reef() { 52.0 } else { 185.0 }).contains(&depth),
                _ => (165.0..640.0).contains(&depth),
            };
            // Two pieces a hand could reach at once would have it take the wrong one.
            if fit && laid.is_free_by(at.at_height(z), if node { 14.0 } else { 6.0 }, 24.0) {
                laid.put(Spot { x: at.x as i32, y: at.y as i32, z, stands, size: 85, turn: draws.draw(own + 3, 64) });
            }
        }
    }
}

/// The torn hulls of the deep, where there is no other scrap, each with some of
/// its own strewn round it.
const HULK: i32 = 270;

fn hulks(laid: &mut Laid) {
    let pass = laid.pass;
    for draws in squares(pass, HULK, 1300) {
        let at = draws.place(HULK);
        let kept = match pass.zone(at) {
            Zone::Trench => 62,
            Zone::Vents => 90,
            Zone::Hollows | Zone::Wall => 50,
            _ => continue,
        };
        // The first level ground of a few places near by.
        let found = (draws.draw(2, 100) < kept).then(|| {
            (0..8).find_map(|n| {
                let at = at + Vec2::from_angle(draws.share(20 + n) * TAU) * (n as f32 * 16.0);
                let at = vec2(at.x.round(), at.y.round());
                let z = ground(pass, at, false, 0.0, 8.0)?;
                // The vents have no level ground to speak of.
                let level = rises(pass, at, z, 20.0) < if pass.zone(at) == Zone::Vents { 15.0 } else { 9.0 };
                (level && z < -300.0 && laid.is_free(at.at_height(z), 26.0)).then_some(at.at_height(z))
            })
        });
        let Some(at) = found.flatten() else {
            continue;
        };
        laid.put(Spot { x: at.x as i32, y: at.y as i32, z: at.z, stands: Stands::Hulk, size: 100, turn: draws.draw(3, 64) });
        for n in 0..3 {
            let own = 30 + n * 4;
            let at = at.ground() + Vec2::from_angle(draws.share(own) * TAU) * (30.0 + 26.0 * draws.share(own + 1));
            let at = vec2(at.x.round(), at.y.round());
            let stands = [Stands::Loose(Ore::Scrap), Stands::Loose(Ore::Scrap), Stands::Plate, Stands::Pipe][draws.draw(own + 2, 4) as usize];
            let Some(z) = ground(pass, at, false, 0.0, 7.5) else {
                continue;
            };
            if laid.is_free(at.at_height(z), 8.0) {
                laid.put(Spot { x: at.x as i32, y: at.y as i32, z, stands, size: 85 + draws.draw(own + 3, 30), turn: draws.draw(own + 3, 64) });
            }
        }
    }
}

/// The zones where the light stops: round the cobalt.
const fn is_slope(zone: Zone) -> bool {
    matches!(zone, Zone::Wall | Zone::Hollows | Zone::BlueHole | Zone::Graveyard)
}

/// The feather stars, each on the top of a rock that stands there already.
fn stars(laid: &mut Laid) {
    let pass = laid.pass;
    for id in laid.before..laid.all.len() {
        let rock = laid.all[id];
        // Where its top is, in its solid's own frame.
        let top = match rock.stands {
            Stands::RockA => vec3(2.0, 1.0, 13.0),
            Stands::RockB => vec3(-2.0, 0.0, 7.6),
            Stands::RockC => vec3(4.0, 0.0, 17.4),
            Stands::Boulder => vec3(-0.2, 2.8, 32.0),
            Stands::Stack => vec3(2.0, 0.0, 38.6),
            _ => continue,
        };
        let draws = Draws { square: (rock.x, rock.y), salt: 1400 };
        if !is_slope(pass.zone(rock.pos().ground())) || rock.z > -165.0 || draws.draw(0, 100) >= 46 {
            continue;
        }
        let (sin, cos) = trig::sin_cos(rock.angle());
        let off = vec2(top.x * cos - top.y * sin, top.x * sin + top.y * cos) * rock.scale();
        let at = rock.pos() + off.at_height(top.z * rock.scale() - 1.0);
        laid.put(Spot {
            x: at.x.round() as i32,
            y: at.y.round() as i32,
            z: at.z,
            stands: Stands::FeatherStar,
            size: 70 + draws.draw(1, 60),
            turn: draws.draw(2, 64),
        });
    }
}

/// The gardens: how far apart they are, how fine what grows in them stands, and
/// the most of its squares that hold something, in the middle of one.
const GARDEN: i32 = 172;
const BED: i32 = 21;
const THICK: f32 = 0.62;

/// A garden: its middle, how far it goes, and what grows there, mostly the first.
struct Garden {
    middle: Vec2,
    wide: f32,
    grows: [Stands; 2],
}

/// The garden of a square of [`GARDEN`], in a cave or in the open.
fn garden(pass: Pass, square: (i32, i32), cave: bool) -> Option<Garden> {
    use Stands::{BlackCoral, GlassSponge, Gorgon, SeaPen, TubeAnemone};
    let draws = Draws { square, salt: if cave { 1560 } else { 1500 } };
    let middle = draws.place(GARDEN);
    let zone = pass.zone(middle);
    let shares: &[(i32, [Stands; 2])] = match (zone, cave) {
        (_, true) => &[(46, [GlassSponge, TubeAnemone]), (34, [TubeAnemone, GlassSponge]), (20, [SeaPen, TubeAnemone])],
        (Zone::Wall, _) => &[
            (30, [Gorgon, BlackCoral]),
            (20, [BlackCoral, GlassSponge]),
            (14, [GlassSponge, Gorgon]),
            (24, [SeaPen, TubeAnemone]),
            (12, [TubeAnemone, SeaPen]),
        ],
        (Zone::Hollows, _) => &[
            (30, [GlassSponge, BlackCoral]),
            (26, [BlackCoral, GlassSponge]),
            (22, [SeaPen, GlassSponge]),
            (22, [Gorgon, GlassSponge]),
        ],
        (Zone::BlueHole, _) => &[(50, [Gorgon, GlassSponge]), (50, [TubeAnemone, Gorgon])],
        (Zone::Graveyard, _) => &[(38, [SeaPen, TubeAnemone]), (34, [TubeAnemone, SeaPen]), (28, [Gorgon, BlackCoral])],
        _ => return None,
    };
    let mut draw = draws.draw(2, 100);
    let grows = shares.iter().find_map(|&(share, grows)| {
        draw -= share;
        (draw < 0).then_some(grows)
    })?;
    (cave || draws.draw(3, 100) < 90).then(|| Garden { middle, wide: 50.0 + 58.0 * draws.share(4), grows })
}

/// What grows in the gardens. They are thicker on a ledge, where the ground falls
/// off beside them, and by the cobalt, and a little stands between them.
fn gardens(laid: &mut Laid) {
    let pass = laid.pass;
    for (draws, cave) in squares(pass, BED, 1600).map(|draws| (draws, false)).chain(squares(pass, BED, 1700).map(|draws| (draws, true))) {
        let at = draws.place(BED);
        if cave && pass.roof(at.x, at.y).is_none() || !is_slope(pass.zone(at)) {
            continue;
        }
        let own = (at.x as i32 / GARDEN, at.y as i32 / GARDEN);
        let nearest = (-1..=1)
            .flat_map(|j| (-1..=1).map(move |i| (own.0 + i, own.1 + j)))
            .filter_map(|square| garden(pass, square, cave))
            .map(|garden| ((at - garden.middle).length() / garden.wide, garden))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((out, garden)) = nearest else {
            continue;
        };
        // The caves are small and their floors poor in all else.
        let (bare, thick) = if cave { (0.14, 0.9) } else { (0.045, THICK) };
        let mut share = bare + (thick - bare) * (1.0 - out * out).max(0.0);
        // Cheap to say no to first: no more than this is ever kept.
        let luck = draws.share(2);
        if luck > share + 0.3 {
            continue;
        }
        // The rock of the blue hole is all but upright, and fans hold to it.
        let hole = pass.zone(at) == Zone::BlueHole;
        let Some(z) = ground(pass, at, cave, 40.0, if hole { 24.0 } else { 13.0 }) else {
            continue;
        };
        if z > -150.0 {
            continue;
        }
        let ledge = !cave && rises(pass, at, z, 34.0) > 22.0;
        let rich = laid.near(at, 46.0).any(|spot| matches!(spot.stands, Stands::Node(Ore::Cobalt | Ore::Jade)) && (spot.z - z).abs() < 30.0);
        if out < 1.35 {
            share += if ledge { 0.1 } else { 0.0 } + if rich { 0.14 } else { 0.0 };
        }
        if luck > share {
            continue;
        }
        let mut stands = garden.grows[usize::from(draws.draw(3, 100) >= 72)];
        // Pens and anemones want sand they can sink a foot in.
        let steep = rises(pass, at, z, 9.0);
        if steep > 6.0 && matches!(stands, Stands::SeaPen | Stands::TubeAnemone) {
            stands = if cave { Stands::GlassSponge } else { Stands::Gorgon };
        }
        let (wide, least, more) = match stands {
            // So wide that one near an ore would hide it.
            Stands::Gorgon => (17.0, 65, 65),
            Stands::BlackCoral => (6.0, 75, 60),
            _ => (6.0, 70, 65),
        };
        // The fans stand across the current, which is the same for all near them.
        let turn = match stands {
            Stands::Gorgon | Stands::SeaPen => (32.0 * noise(f64::from(at.x), f64::from(at.y), 420.0, 1610) as f32) as i32 + draws.draw(5, 9) + 64,
            _ => draws.draw(5, 64),
        };
        if laid.is_free(at.at_height(z), wide) && laid.near(at, 12.0).all(|spot| (spot.z - z).abs() > 40.0 || !is_slope_growth(spot.stands)) {
            laid.put(Spot { x: at.x as i32, y: at.y as i32, z, stands, size: fits(least + draws.draw(4, more), stands, z), turn: turn % 64 });
        }
    }
}

const fn is_slope_growth(stands: Stands) -> bool {
    matches!(stands, Stands::Gorgon | Stands::SeaPen | Stands::BlackCoral | Stands::GlassSponge | Stands::TubeAnemone)
}

/// The soft coral under the roofs of the caves, in bunches, where a diver has
/// room under it.
const DROOP: i32 = 24;

fn droops(laid: &mut Laid) {
    let pass = laid.pass;
    for draws in squares(pass, DROOP, 1800) {
        let at = draws.place(DROOP);
        let Some((under, _)) = roof(at.x, at.y) else {
            continue;
        };
        let room = under - floor_height(at.x, at.y);
        let thick = noise(f64::from(at.x), f64::from(at.y), 95.0, 1810) as f32;
        if room < 46.0 || draws.share(2) > (thick * 1.5 - 0.12).min(0.6) || pass.zone(at) == Zone::Vents {
            continue;
        }
        let roofed = [vec2(12.0, 0.0), vec2(-12.0, 0.0), vec2(0.0, 12.0), vec2(0.0, -12.0)]
            .into_iter()
            .all(|way| roof(at.x + way.x, at.y + way.y).is_some_and(|(there, _)| (there - under).abs() < 12.0));
        if !roofed || landmarks::taken(at, 10.0) || from_lane(at) < LANE_HALF {
            continue;
        }
        let stands = Stands::Droop;
        let most = (room - 26.0) / stands.high() * 100.0;
        let size = (80 + draws.draw(3, 90)).min(most as i32);
        laid.put(Spot { x: at.x as i32, y: at.y as i32, z: under, stands, size, turn: draws.draw(4, 64) });
    }
}

/// The torn nets of the graveyard, thicker by the freighter.
const NET: i32 = 190;

fn nets(laid: &mut Laid) {
    let pass = laid.pass;
    for draws in squares(pass, NET, 1900) {
        let at = draws.place(NET);
        if pass.zone(at) != Zone::Graveyard {
            continue;
        }
        let near = (at - WRECK).length() < 620.0;
        if draws.draw(2, 100) >= if near { 85 } else { 40 } {
            continue;
        }
        let Some(z) = ground(pass, at, false, 0.0, 6.0) else {
            continue;
        };
        let alone = !laid.near(at, 20.0).any(|spot| spot.stands == Stands::Net);
        if alone && rises(pass, at, z, 20.0) < 8.0 && laid.is_free(at.at_height(z), 16.0) {
            laid.put(Spot { x: at.x as i32, y: at.y as i32, z, stands: Stands::Net, size: 85 + draws.draw(3, 40), turn: draws.draw(4, 64) });
        }
    }
}

/// The blue hole, the first of the deep that a crew sees, whose rock is too steep
/// and whose floor too small for the gardens: some jade on its floor, a bed of its
/// own there and on its ledge, and fans up its walls, flat against the rock.
const HOLE: i32 = 17;

fn hole(laid: &mut Laid) {
    let pass = laid.pass;
    use Stands::{BlackCoral, GlassSponge, Gorgon, TubeAnemone};
    let of_hole = |draws: Draws, side: i32| {
        let at = draws.place(side);
        ((at - BLUE_HOLE).length() < 170.0 && pass.zone(at) == Zone::BlueHole && roof(at.x, at.y).is_none()).then_some(at)
    };
    for draws in squares(pass, 48, 2000) {
        let Some(at) = of_hole(draws, 48) else {
            continue;
        };
        let Some(z) = ground(pass, at, false, 0.0, 7.5).filter(|z| *z < -200.0) else {
            continue;
        };
        if draws.draw(2, 100) < 60 && laid.is_free_by(at.at_height(z), 14.0, 24.0) {
            laid.put(Spot { x: at.x as i32, y: at.y as i32, z, stands: Stands::Node(Ore::Jade), size: 85, turn: draws.draw(3, 64) });
        }
    }
    for draws in squares(pass, HOLE, 2100) {
        let Some(at) = of_hole(draws, HOLE) else {
            continue;
        };
        let Some(z) = ground(pass, at, false, 0.0, 80.0).filter(|z| *z < -70.0) else {
            continue;
        };
        let steep = rises(pass, at, z, 9.0);
        let (share, stands) = match steep {
            // Bunches of fans up the wall, and bare rock between them.
            24.0.. => ((noise(f64::from(at.x), f64::from(at.y), 60.0, 2110) * 1.6) as f32, Gorgon),
            13.0.. => (0.75, Gorgon),
            _ => (0.9, [GlassSponge, TubeAnemone, BlackCoral, Gorgon, GlassSponge][draws.draw(3, 5) as usize]),
        };
        let wide = if stands == Gorgon { 14.0 } else { 6.0 };
        if draws.share(2) >= share || !laid.is_free(at.at_height(z), wide) || laid.near(at, 12.0).any(|spot| (spot.z - z).abs() < 30.0 && is_slope_growth(spot.stands)) {
            continue;
        }
        // A fan is flat along its x: against the wall that goes round the middle.
        let out = at - BLUE_HOLE;
        let turn = if steep >= 13.0 { ((trig::atan2(out.y, out.x) / TAU + 0.25) * 64.0).round() as i32 + 64 } else { draws.draw(5, 64) };
        let size = if steep >= 13.0 { 45 + draws.draw(4, 45) } else { 70 + draws.draw(4, 60) };
        laid.put(Spot { x: at.x as i32, y: at.y as i32, z, stands, size: fits(size, stands, z), turn: turn % 64 });
    }
}
