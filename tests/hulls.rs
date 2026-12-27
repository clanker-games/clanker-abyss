//! What grows gives way to a hull: nothing soft is drawn in the boat, a sub or
//! the large sub's rooms, and none of it jumps as one goes by.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use abyss::base::parts::Part;
use abyss::base::{Base, cell_at};
use abyss::craft::{Craft, CraftKind, grampus};
use abyss::hulls::{Growing, Hull, given};
use abyss::seabed::{self, Spot, Stands};
use abyss::water::Hidden;
use abyss::{Tuning, World, boat, marlin};
use engine::assets::Assets;
use engine::prelude::*;

fn assets() -> &'static Assets {
    static ASSETS: OnceLock<Assets> = OnceLock::new();
    ASSETS.get_or_init(|| Assets::load(World::ASSETS).expect("the assets load"))
}

/// A world with one more craft of a kind in it, or only the boat, and its id.
fn with(kind: CraftKind) -> (World, u32) {
    let mut world = World::new(1, Tuning { start: "deck".into(), ..Tuning::default() });
    let far = vec3(3072.0, 5600.0, -40.0);
    let id = match kind {
        CraftKind::Tender => world.crafts.home().id,
        _ => world.add_craft(kind, far, 0.0),
    };
    (world, id)
}

fn put(world: &mut World, id: u32, at: Vec3, heading: f32) {
    let craft = world.crafts.list.iter_mut().find(|craft| craft.id == id).expect("the craft");
    (craft.pos, craft.heading) = (at, heading);
}

/// Each stalk by its spot and which of the spot's it is: its solid, where, how it is
/// turned and how large.
type Drawn = BTreeMap<(u32, usize), (&'static str, Vec3, Turn3, f32)>;

/// Every soft growth as it is drawn round a place.
fn growth(world: &World, eye: Vec3, hulls: &[Hull]) -> Drawn {
    let mut list = DrawList::new();
    let hidden = abyss::water::Hidden { hulls, ..abyss::water::Hidden::NOTHING };
    seabed::draw(&mut list, eye, 260.0, world.tick, hidden);
    world.mining.draw(&mut list, eye, 260.0, world.tick, hidden);
    let mut drawn = BTreeMap::new();
    for command in list.commands() {
        let (Some(tag), &Op::Solid { name, pos, angle, orient, scale, .. }) = (command.tag, &command.op) else { continue };
        let soft = |spot: &&Spot| spot.name() == tag.kind && (spot.stands.folds() || spot.stands == Stands::Kelp);
        if seabed::all_spots().get(tag.id as usize).filter(soft).is_none() {
            continue;
        }
        let nth = (0..).find(|nth| !drawn.contains_key(&(tag.id, *nth))).expect("a free one");
        drawn.insert((tag.id, nth), (name, pos, orient.unwrap_or(Turn3::about_z(angle)), scale));
    }
    drawn
}

/// How many corners of what is drawn are in a craft.
fn in_hull(world: &World, craft: &Craft, hulls: &[Hull]) -> usize {
    let pose = craft.pose(world.tick);
    let inside = |at: Vec3| match craft.kind {
        CraftKind::Grampus => grampus::out_of(pose.to_local(at)) < 0.0,
        _ => craft.holds(at, 0.0, world.tick),
    };
    let drawn = growth(world, craft.pos, hulls);
    let corners = drawn.values().flat_map(|&(name, pos, turn, scale)| {
        let solid = assets().mesh(name).expect("a known solid");
        solid.corners().iter().map(move |corner| pos + turn.apply(vec3(corner.x, corner.y, corner.height) * scale))
    });
    corners.filter(|at| inside(*at)).count()
}

/// Ways for each kind to go through what grows: from where, at what heading.
fn ways(kind: CraftKind) -> Vec<(Vec3, f32)> {
    let top = |spot: &Spot| spot.z + spot.stands.high() * spot.scale();
    let soft = |spot: &&Spot| spot.stands.folds() || spot.stands == Stands::Kelp;
    let mut spots: Vec<&Spot> = seabed::all_spots().iter().filter(soft).collect();
    spots.sort_by(|a, b| top(b).total_cmp(&top(a)));
    let headings = [0.4, 2.0, -2.4];
    match kind {
        CraftKind::Tender | CraftKind::Marlin => (spots.iter().take(1500).enumerate())
            .map(|(n, spot)| (spot.pos().ground().at_height(0.0), headings[n % 3]))
            .filter(|&(at, heading)| if kind == CraftKind::Tender { !boat::aground(at, heading) } else { !marlin::aground(at, heading) })
            .take(40)
            .collect(),
        _ => {
            let kelp = spots.iter().filter(|spot| spot.stands == Stands::Kelp && spot.scale() > 1.3 && spot.z < -110.0);
            let over = if kind == CraftKind::Pike { 34.0 } else { 62.0 };
            kelp.step_by(12).take(20).enumerate().map(|(n, spot)| (spot.pos() + vec3(6.0, 4.0, over), headings[n % 3])).collect()
        }
    }
}

const KINDS: [CraftKind; 4] = [CraftKind::Tender, CraftKind::Pike, CraftKind::Grampus, CraftKind::Marlin];

#[test]
fn nothing_soft_grows_through_a_hull() {
    for kind in KINDS {
        let (mut world, id) = with(kind);
        let (mut through, mut before) = (0, 0);
        for (n, (at, heading)) in ways(kind).into_iter().enumerate() {
            // At its ease and as far over as the water sways it.
            world.tick = 64 * n as u32;
            put(&mut world, id, at, heading);
            let craft = world.crafts.get(id).expect("the craft");
            through += in_hull(&world, craft, &world.crafts.hulls(world.tick));
            before += in_hull(&world, craft, &[]);
        }
        println!("{kind:?}: {through} corners in the hull, {before} with nothing giving way");
        assert!(before > 100, "{kind:?}: only {before} corners would be in the hull");
        assert_eq!(through, 0, "{kind:?}: corners in the hull, of {before}");
    }
}

/// The great fans of the gardens are as wide as a room: none beside a base comes in
/// through its walls.
#[test]
fn no_garden_grows_into_the_rooms_of_a_base() {
    let world = World::new(1, Tuning { start: "base".into(), ..Tuning::default() });
    let base = &world.crafts.bases[0];
    let room = base.pieces.iter().find(|piece| piece.part == Part::Room).expect("a room");
    let middle = cell_at(room.cell);
    let inside = |base: &Base, eye: Vec3, bases: &[Base]| {
        let mut list = DrawList::new();
        seabed::draw(&mut list, eye, 90.0, 0, Hidden { bases, ..Hidden::NOTHING });
        let solids = list.commands().iter().filter_map(|command| match (&command.tag, &command.op) {
            (Some(tag), &Op::Solid { name, pos, angle, orient, scale, .. }) => {
                let spot = seabed::all_spots().get(tag.id as usize).filter(|spot| spot.name() == tag.kind)?;
                let garden = matches!(spot.stands, Stands::Gorgon | Stands::BlackCoral | Stands::GlassSponge);
                garden.then_some((name, pos, orient.unwrap_or(Turn3::about_z(angle)), scale))
            }
            _ => None,
        });
        let corners = solids.flat_map(|(name, pos, turn, scale)| {
            let solid = assets().mesh(name).expect("a known solid");
            solid.corners().iter().map(move |corner| pos + turn.apply(vec3(corner.x, corner.y, corner.height) * scale))
        });
        corners.filter(|at| (base.frame.to_local(*at) - middle).ground().length() < 20.0 && base.within(*at)).count()
    };
    let (mut before, mut after) = (0, 0);
    let fans = seabed::all_spots().iter().filter(|spot| spot.stands == Stands::Gorgon).step_by(7).take(60);
    for (n, fan) in fans.enumerate() {
        // The room beside it, its floor by its foot.
        let mut base = base.clone();
        let beside = Vec2::from_angle(n as f32) * 38.0;
        base.frame.pos = base.frame.pos + (fan.pos() + beside.at_height(4.0) - base.frame.to_world(middle));
        let eye = fan.pos() + vec3(0.0, 0.0, 30.0);
        before += inside(&base, eye, &[]);
        after += inside(&base, eye, std::slice::from_ref(&base));
    }
    assert!(before > 50, "only {before} corners would be in the rooms");
    assert_eq!(after, 0, "corners in the rooms, of {before}");
}

/// Where the top of a stalk is drawn.
fn head(&(name, pos, turn, scale): &(&str, Vec3, Turn3, f32)) -> Vec3 {
    let solid = assets().mesh(name).expect("a known solid");
    let high = solid.corners().iter().map(|corner| corner.height).fold(0.0, f32::max);
    pos + turn.apply(vec3(0.0, 0.0, high * scale))
}

#[test]
fn what_gives_way_does_so_little_by_little() {
    for (kind, fast) in [(CraftKind::Tender, 130.0), (CraftKind::Pike, 85.0), (CraftKind::Grampus, 62.0)] {
        let (mut world, id) = with(kind);
        let mut most = (0.0f32, 0.0f32);
        let mut who = String::new();
        let mut lay = 0;
        for (at, heading) in ways(kind).into_iter().step_by(9) {
            let ahead = abyss::ways::facing(heading, 0.0) * (fast * DT);
            let mut last: Option<Drawn> = None;
            for step in -90..90 {
                world.tick += 1;
                put(&mut world, id, at + ahead * step as f32, heading);
                let mut drawn = growth(&world, at, &world.crafts.hulls(world.tick));
                // On ground she nearly touches a weed goes flat at once, and none is seen there.
                drawn.retain(|&(id, _), _| {
                    let foot = seabed::all_spots()[id as usize].pos();
                    (foot - at).ground().length() < 200.0 && foot.z < -19.0
                });
                if let Some(last) = &last {
                    for (key, now) in &drawn {
                        let Some(was) = last.get(key) else {
                            assert!(now.3 < 0.1, "{} {key:?} comes at {} of its size", now.0, now.3);
                            continue;
                        };
                        let whole = seabed::all_spots()[key.0 as usize].scale();
                        lay += usize::from(now.3 < whole * 0.6);
                        if (now.3 - was.3).abs() / whole > most.0 {
                            who = format!("{} at {at:?}, {:?}", now.0, seabed::all_spots()[key.0 as usize]);
                        }
                        most.0 = most.0.max((now.3 - was.3).abs() / whole);
                        most.1 = most.1.max((head(now) - head(was)).length());
                    }
                }
                last = Some(drawn);
            }
        }
        println!("{kind:?}: at most {:.2} of its size and {:.1} units in a step", most.0, most.1);
        assert!(lay > 0, "{kind:?} presses something down on the way");
        assert!(most.0 < 0.15 && most.1 < 9.0, "{kind:?}: {most:?} in a step, {who}");
    }
}

#[test]
fn a_growth_leans_out_from_under_a_hull_and_stands_whole_away_from_it() {
    let hull = Hull { ends: (vec3(-60.0, 0.0, -14.0), vec3(60.0, 0.0, -14.0)), round: 26.0 };
    let at = |y: f32, leans: bool| given(&Growing { foot: vec3(0.0, y, -70.0), high: 60.0, wide: 10.0, leans }, &[hull]);
    for side in [-1.0, 1.0] {
        let kelp = at(20.0 * side, true);
        assert!(kelp.turn.apply(vec3(0.0, 0.0, 1.0)).y * side > 0.2, "it leans to its own side");
        assert!(kelp.size > 0.6, "and is little smaller for it: {}", kelp.size);
        let coral = at(20.0 * side, false);
        assert_eq!(coral.turn, Turn3::NONE);
        assert!(coral.size < 1.0);
        assert_eq!(at(80.0 * side, true), abyss::hulls::Given::WHOLE);
    }
    // One lower than the hull is let be.
    let low = given(&Growing { foot: vec3(0.0, 5.0, -70.0), high: 40.0, wide: 10.0, leans: true }, &[hull]);
    assert_eq!(low, abyss::hulls::Given::WHOLE);
}
