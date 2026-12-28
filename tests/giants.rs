//! What is giant in the deep, `src/giants.rs`: that it is as tall as it should be, is
//! where it may be, stops what it seems to stop and no more, and bends.

use abyss::craft::deck::Frame;
use abyss::craft::fit::Fitting;
use abyss::craft::{CraftKind, drive, grampus};
use abyss::crew::At;
use abyss::dens::dens;
use abyss::giants::{Giant, Grows, all, in_giant, stalk};
use abyss::hulls::Hull;
use abyss::landmarks::in_landmark;
use abyss::seabed::{EAST, LANE, SOUTH, Zone, floor_height, solid, spots_near, standing, stands_there};
use abyss::sites::SITES;
use abyss::ways::facing;
use abyss::{Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;

fn each(is: impl Fn(Grows) -> bool) -> Vec<&'static Giant> {
    all().iter().filter(|giant| is(giant.grows)).collect()
}

fn trees() -> Vec<&'static Giant> {
    each(|grows| grows == Grows::Tree)
}

fn kelp() -> Vec<&'static Giant> {
    each(|grows| matches!(grows, Grows::Kelp { .. }))
}

fn joints(giant: &Giant, tick: u32, hulls: &[Hull]) -> Vec<Vec3> {
    stalk(giant, tick, None, hulls).collect()
}

/// A place of a giant's own, in the sea.
fn on(giant: &Giant, at: Vec3) -> Vec3 {
    giant.at + Turn3::about_z(giant.turn).apply(at) * giant.scale
}

#[test]
fn each_deep_zone_has_its_giants_and_they_are_giant() {
    let (kelp, trees) = (kelp(), trees());
    let corals = each(|grows| matches!(grows, Grows::Fan(_) | Grows::Shelf(_)));
    let skulls = each(|grows| grows == Grows::Skull);
    println!("{} stalks, {} corals, {} trees, {} skeletons", kelp.len(), corals.len(), trees.len(), skulls.len());
    assert!(kelp.len() > 700 && corals.len() > 50 && trees.len() > 35 && skulls.len() == 4);
    assert!(kelp.iter().all(|giant| Zone::at(giant.at.ground()) == Zone::Kelp));
    assert!(corals.iter().all(|giant| Zone::at(giant.at.ground()) == Zone::Wall));
    for tree in &trees {
        assert_eq!(Zone::at(tree.at.ground()), Zone::Trench);
        assert!(tree.high > grampus::LONG, "a tree is {:.0} tall, and the GRAMPUS {:.0} long", tree.high, grampus::LONG);
        assert!(tree.at.z + tree.high < -40.0);
    }
    // Twice what stood tallest on the wall before.
    assert!(corals.iter().filter(|giant| giant.high > 190.0).count() > 8);
}

#[test]
fn kelp_rises_nearly_to_the_surface_and_never_out_of_it() {
    for giant in kelp() {
        for tick in [0, 100, 230, 400] {
            let top = joints(giant, tick, &[]);
            // The last joint is where one length more would end; its top is 34 high.
            let tip = top[top.len() - 2].z + 34.0 * giant.scale;
            assert!((-34.0..-3.0).contains(&tip), "a stalk at {:?} ends at {tip:.1}", giant.at);
        }
        assert!(giant.at.z < -70.0);
    }
}

#[test]
fn a_stalk_is_of_one_length_and_bends_little_by_little() {
    for giant in kelp().into_iter().step_by(13) {
        let mut was = joints(giant, 0, &[]);
        for tick in 1..=512 {
            let now = joints(giant, tick, &[]);
            for (n, (a, b)) in was.iter().zip(&now).enumerate() {
                assert!((*a - *b).length() < 0.6, "joint {n} goes {:.2} in a step", (*a - *b).length());
            }
            for pair in now.windows(2) {
                assert!(((pair[1] - pair[0]).length() - 44.0 * giant.scale).abs() < 0.02);
            }
            was = now;
        }
    }
}

/// The GRAMPUS goes slowly through a grove: it parts round her, no stalk is in her and
/// none is thrown aside.
#[test]
fn a_grove_parts_round_a_hull() {
    let near = kelp()[kelp().len() / 2].at.ground();
    let grove: Vec<_> = kelp().into_iter().filter(|giant| (giant.at.ground() - near).length() < 140.0).collect();
    assert!(grove.len() > 15, "a grove of {}", grove.len());
    let hull = |x: f32| Hull { ends: (vec3(near.x + x - 130.0, near.y, -110.0), vec3(near.x + x + 140.0, near.y, -110.0)), round: 40.0 };
    let mut was: Option<Vec<Vec<Vec3>>> = None;
    for step in 0..900 {
        let hull = hull(step as f32 - 450.0);
        let now: Vec<Vec<Vec3>> = grove.iter().map(|giant| joints(giant, 0, &[hull])).collect();
        for (giant, joints) in grove.iter().zip(&now) {
            for (n, joint) in joints.iter().enumerate().filter(|(_, joint)| joint.z > hull.ends.0.z + 30.0) {
                let along = (joint.x - hull.ends.0.x).clamp(0.0, 270.0);
                let off = (joint.ground() - vec2(hull.ends.0.x + along, near.y)).length();
                assert!(off > hull.round + 2.0 || n < 2, "joint {n} of a stalk at {:?} is {off:.0} from her middle line", giant.at);
            }
        }
        if let Some(was) = was {
            let most = was.iter().flatten().zip(now.iter().flatten()).map(|(a, b)| (*a - *b).length()).fold(0.0, f32::max);
            assert!(most < 6.0, "a joint goes {most:.1} as she goes 1");
        }
        was = Some(now);
    }
}

/// Every corner of what is drawn of a solid giant is by what stops things, but for the
/// thin ends that do not, and what stops things is nowhere without something to see.
#[test]
fn what_stops_a_hull_is_what_is_seen() {
    let assets = Assets::load(World::ASSETS).expect("the assets load");
    let corners = |name: &str| -> Vec<Vec3> {
        assets.mesh(name).expect("a solid").corners().iter().map(|corner| vec3(corner.x, corner.y, corner.height)).collect()
    };
    let shapes: [(Grows, &[(&str, f32)]); 6] = [
        (Grows::Rib { broken: false }, &[("bones_rib", 0.0)]),
        (Grows::Skull, &[("bones_skull", 0.0), ("bones_jaw", 0.0)]),
        (Grows::Tree, &[("tree_trunk", 0.0), ("tree_mid", 150.0)]),
        (Grows::Shelf(0), &[("shelf_trunk", 0.0), ("shelf_plate", 62.0)]),
        (Grows::Fan(0), &[("fan_giant", 0.0)]),
        (Grows::Joint, &[("bones_joint", 0.0)]),
    ];
    for (grows, names) in shapes {
        let giant = each(|own| own == grows)[0];
        let (mut met, mut count) = (0, 0);
        let mut seen = Vec::new();
        for &(name, up) in names {
            let aside = if name == "shelf_plate" { 30.0 } else { 0.0 };
            for corner in corners(name) {
                let at = on(giant, corner + vec3(aside, 0.0, up));
                seen.push(at);
                count += 1;
                met += u32::from(in_giant(at, 9.0 * giant.scale));
            }
        }
        let share = met as f32 / count as f32;
        println!("{grows:?}: {:.0}% of {count} corners by a solid part", share * 100.0);
        // A fan's twigs, a tree's roots and what a bone has for fins stop nothing.
        let least = match grows {
            Grows::Fan(_) => 0.18,
            Grows::Tree => 0.7,
            Grows::Joint => 0.55,
            Grows::Skull => 0.75,
            _ => 0.85,
        };
        assert!(share > least, "{grows:?}: {share:.2}");
        // And where a ball is stopped, something is drawn near by.
        let middle = giant.at + vec3(0.0, 0.0, giant.high * 0.5);
        for n in 0..4000_u32 {
            let part = |salt: u32| (abyss::seabed::mixed(n as i32, 7, 40 + salt) % 2000) as f32 / 1000.0 - 1.0;
            let at = middle + vec3(part(0) * giant.wide * 0.5, part(1) * giant.wide * 0.5, part(2) * giant.high * 0.5);
            let own = giant.at + (at - giant.at);
            if matches!(grows, Grows::Tree | Grows::Shelf(_)) && own.z - giant.at.z > 100.0 * giant.scale {
                continue;
            }
            if in_giant(own, 0.5) && !all().iter().any(|other| *other != *giant && (other.at.ground() - own.ground()).length() < other.wide) {
                let nearest = seen.iter().map(|corner| (*corner - own).length()).fold(f32::MAX, f32::min);
                assert!(nearest < 44.0 * giant.scale, "{grows:?} stops a ball {nearest:.0} from all that is drawn");
            }
        }
    }
}

#[test]
fn the_large_sub_goes_through_the_ribs_from_end_to_end() {
    let tuning = Tuning::default();
    let ribs = each(|grows| matches!(grows, Grows::Rib { .. }));
    let mut gone = 0;
    for bones in ribs.chunks(8) {
        assert_eq!(bones.len(), 8);
        let (first, last) = (bones[0], bones[7]);
        let way = (first.at - last.at).ground();
        let heading = trig::atan2(way.y, way.x);
        // In from behind the last of them and out before the first, midway up, by the
        // middle of the ribs, which bend: her pilot has to steer no more than that.
        let goes = [96.0, 102.0, 108.0, 114.0].into_iter().any(|up: f32| {
            (-5..=13).all(|step| {
                let share = step as f32 / 8.0;
                let own = (share.clamp(0.0, 1.0) * 7.0) as usize;
                let near = bones[7 - own];
                let at = last.at.ground() + way * share;
                let side = vec2(-way.y, way.x) * (1.0 / way.length());
                let bow = (near.at.ground() - (last.at.ground() + way * (own as f32 / 7.0))).dot(side);
                let z = near.at.z + up * near.scale;
                drive::touching(&Frame::new((at + side * bow).at_height(z), heading), &grampus::BALLS, &tuning.vessels.drive).is_none()
            })
        });
        println!("{:?}: {goes}", first.at);
        gone += u32::from(goes);
        // A PIKE does through every one.
        for rib in bones {
            assert!(!solid(on(rib, vec3(0.0, 0.0, 90.0)), 24.0), "something is in the ribs at {:?}", rib.at);
        }
    }
    println!("the GRAMPUS goes through {gone} of {}", ribs.len() / 8);
    assert!(gone >= 3, "she goes through {gone}");
}

#[test]
fn a_small_sub_goes_under_a_shelf_and_a_diver_among_the_roots() {
    let tuning = Tuning::default();
    let (mut under, shelves) = (0, each(|grows| matches!(grows, Grows::Shelf(_))));
    for shelf in &shelves {
        let at = on(shelf, vec3(48.0, 0.0, 40.0));
        under += usize::from(!solid(at, tuning.sub.radius));
        assert!(in_giant(on(shelf, vec3(40.0, 0.0, 62.0)), 2.0), "a plate that stops nothing at {:?}", shelf.at);
    }
    println!("a PIKE goes under {under} of {}", shelves.len());
    assert!(under * 10 >= shelves.len() * 8);
    for tree in trees() {
        assert!(in_landmark(tree.at + vec3(0.0, 0.0, 60.0), 3.0), "a trunk stops a diver");
        let free = (0..16).filter(|n| !in_giant(tree.at + facing(*n as f32 * 0.39, 0.0) * (44.0 * tree.scale) + vec3(0.0, 0.0, 14.0), 3.0)).count();
        assert!(free >= 14);
    }
}

/// The large sub's lane, the sites and what is gathered are free of them.
#[test]
fn they_leave_the_lane_the_sites_and_the_ore_alone() {
    for pair in LANE.windows(2) {
        let [a, b] = [pair[0], pair[1]].map(|(x, y, _)| vec2(x, y));
        for step in 0..=40 {
            let at = a + (b - a) * (step as f32 / 40.0);
            for aside in [-70.0, 0.0, 70.0] {
                let at = at + vec2(aside, 0.0);
                for up in [70.0, 120.0, 180.0] {
                    let at = at.at_height(floor_height(at.x, at.y) + up);
                    assert!(!in_giant(at, 58.0), "one stands in the lane at {at:?}");
                }
            }
        }
    }
    for site in &SITES {
        for giant in all() {
            let off = (giant.at.ground() - site.ground).length();
            assert!(off > site.level + giant.foot(), "a {:?} on {}", giant.grows, site.title);
        }
    }
    for giant in all().iter().filter(|giant| !matches!(giant.grows, Grows::Rib { .. } | Grows::Skull | Grows::Joint | Grows::Kelp { .. })) {
        for (_, spot) in spots_near(giant.at.ground(), 40.0).filter(|(_, spot)| spot.stands.is_cut()) {
            let heart = spot.pos() + vec3(0.0, 0.0, 9.0);
            assert!(!in_giant(heart, 2.0), "ore in a {:?} at {heart:?}", giant.grows);
        }
    }
}

/// Dens keep their numbers, which saves name, whatever has come to stand by them; and
/// no creature wakes in a trunk.
#[test]
fn the_dens_of_older_worlds_are_what_and_where_they_were() {
    let mut sum = 0xcbf2_9ce4_8422_2325_u64;
    for den in &dens()[..396] {
        for byte in format!("{:?} {:.0} {:.0} {}", den.kind, den.home.x, den.home.y, den.count).bytes() {
            sum = (sum ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
        }
    }
    // Since the rig came the four dens of snappers near it hold jellies: the
    // places and the numbers are held by `tests/platform.rs` too.
    assert_eq!(sum, 0x56c9_5518_384c_e187, "{sum:#x}");
    let stuck: Vec<_> = dens().iter().filter(|den| in_giant(den.home, 5.0)).map(|den| (den.kind, den.home)).collect();
    println!("{} homes by a giant: {stuck:?}", stuck.len());
    assert!(stuck.is_empty());
}

#[test]
fn small_growth_is_thinner_where_giants_are_and_nothing_gathered_is_gone() {
    let mut share = [(0, 0); 10];
    for (id, spot) in (0..).zip(abyss::seabed::all_spots()) {
        if spot.stands.gives().is_some() {
            assert!(stands_there(id));
        } else if spot.stands.drum().is_none() {
            let own = &mut share[Zone::at(spot.pos().ground()).index()];
            own.0 += 1;
            own.1 += u32::from(stands_there(id));
        }
    }
    println!("{share:?}, {} stand", standing().count());
    let left = |zone: Zone| share[zone.index()].1 as f32 / share[zone.index()].0 as f32;
    assert!(left(Zone::Wall) < 0.65 && left(Zone::Trench) < 0.7);
    assert!(left(Zone::Reef) == 1.0 && left(Zone::Graveyard) == 1.0);
}

/// A crew saved before there were giants comes back to its subs, none in a trunk.
#[test]
fn a_sub_that_a_save_has_in_a_trunk_is_put_beside_it() {
    let mut world = World::new(1, Tuning { start: "deep".into(), ..Tuning::default() });
    let (one, two) = (trees()[2], trees()[9]);
    let pike = world.add_craft(CraftKind::Pike, one.at + vec3(0.0, 0.0, 60.0), 0.0);
    let large = world.add_craft(CraftKind::Grampus, two.at + vec3(0.0, 0.0, 120.0), 1.0);
    let (was_pike, was_large) = (world.crafts.get(pike).expect("it").pos, world.crafts.get(large).expect("her").pos);
    let save = world.save().expect("a save");
    let back = World::load(1, Tuning::default(), &save).expect("it opens");
    let of = |kind: CraftKind| back.crafts.list.iter().find(|craft| craft.kind == kind).expect("a craft");
    let (pike, large) = (of(CraftKind::Pike), of(CraftKind::Grampus));
    println!("the PIKE {:.0} off, the GRAMPUS {:.0}", (pike.pos - was_pike).length(), (large.pos - was_large).length());
    assert!(!solid(pike.pos, back.tuning.sub.radius) && (pike.pos - was_pike).length() < 120.0);
    assert!(drive::touching(&large.frame(), &grampus::BALLS, &back.tuning.vessels.drive).is_none());
    assert!((large.pos - was_large).length() < 260.0, "she is put {:.0} off", (large.pos - was_large).length());
}

/// A PIKE at full speed at a trunk is stopped by it, and gets off again.
#[test]
fn a_small_sub_is_stopped_by_a_trunk_and_goes_round_it() {
    let mut world = World::new(1, Tuning { start: "deep".into(), ..Tuning::default() });
    world.life.creatures.clear();
    let tree = trees()[5];
    let way = (0..16).map(|n| facing(n as f32 * 0.39, 0.0)).find(|way| (0..20).all(|n| !solid(tree.at + *way * (60.0 + n as f32 * 6.0) + vec3(0.0, 0.0, 70.0), 9.0))).expect("open water by it");
    let from = tree.at + way * 150.0 + vec3(0.0, 0.0, 70.0);
    let heading = trig::atan2(-way.y, -way.x);
    let craft = world.add_craft(CraftKind::Pike, from, heading);
    // Ribbed for the depth.
    world.crafts.get_mut(craft).expect("the sub").fits.put(0, Fitting::PikeRibs).expect("it is a PIKE's");
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.heading, diver.tilt) = (At::Helm { craft }, Vec3::ZERO, heading, 0.0);
    let mut nearest = f32::MAX;
    for _ in 0..600 {
        world.step(&Input { up: true, ..Input::NONE }, &mut Vec::new());
        let at = world.crafts.get(craft).expect("the sub").pos;
        assert!(!in_giant(at, 4.0), "it is in the trunk at {at:?}");
        nearest = nearest.min((at - tree.at).ground().length());
    }
    assert!(nearest < 45.0 * tree.scale, "it never came near: {nearest:.0}");
    let was = world.crafts.get(craft).expect("the sub").pos;
    for _ in 0..240 {
        world.step(&Input { down: true, ..Input::NONE }, &mut Vec::new());
    }
    assert!((world.crafts.get(craft).expect("the sub").pos - was).length() > 40.0, "it is stuck by the trunk");
}

#[test]
fn they_are_found_on_the_whole_sea_and_off_it_without_a_fault() {
    for at in [vec2(-5.0, 10.0), vec2(EAST + 5.0, 10.0), vec2(0.0, 0.0), vec2(EAST - 0.1, SOUTH - 0.1)] {
        assert!(!in_giant(at.at_height(-100.0), 5.0));
    }
}
