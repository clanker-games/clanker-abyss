//! The places in the sea a diver swims through: the wreck's holds and the
//! arches, and what is there to gather, near the boat first.

use abyss::landmarks::in_landmark;
use abyss::seabed::{Ore, START_BOAT, Stands, WRECK, all_spots, floor_height, roof, solid};
use abyss::wreck::{HALF, PARTS, in_hold, in_wreck, salvage};
use engine::prelude::*;

/// A diver, as a ball.
const DIVER: f32 = 3.0;

#[test]
fn a_diver_swims_through_each_part_of_the_wreck_by_its_doors() {
    for part in &PARTS {
        let (pos, turn) = (part.pos(), part.turn());
        let mut inside = 0;
        // From one end to the other, up the middle, at a door's height.
        for step in -40..=40 {
            let x = step as f32 / 40.0 * (HALF - 14.0);
            let at = pos + turn.apply(vec3(x, 0.0, 14.0));
            assert!(!in_wreck(at, DIVER), "{} is shut at {x}", part.name());
            inside += i32::from(in_hold(at));
        }
        assert!(inside > 60, "{} of 81 places are inside {}", inside, part.name());
    }
}

#[test]
fn the_wreck_s_side_stops_a_diver_where_its_plates_are() {
    let mut stopped = 0;
    let mut open = 0;
    for part in &PARTS {
        let (pos, turn) = (part.pos(), part.turn());
        for along in 0..10 {
            for (side, z) in [(-1.0, 28.0), (1.0, 28.0), (-1.0, 50.0), (1.0, 50.0)] {
                let x = (along as f32 + 0.5) * 18.0 - HALF;
                let through = (0..60).any(|n| {
                    in_wreck(pos + turn.apply(vec3(x, side * n as f32, z)), DIVER)
                });
                stopped += i32::from(through);
                open += i32::from(!through);
            }
        }
    }
    assert!(stopped > 80, "{stopped} plates stop a diver");
    assert!(open >= 5, "{open} are torn open");
}

#[test]
fn the_holds_have_salvage_that_a_diver_can_come_near() {
    let places = salvage();
    assert!(places.len() > 15);
    let near = (places.iter())
        .filter(|&&at| (0..24).any(|n| {
            let way = Vec2::from_angle((n % 8) as f32 * 0.78 - 3.1);
            let at = at + (way * 6.0).at_height(7.0 + (n / 8) as f32 * 4.0);
            !solid(at, DIVER)
        }))
        .count();
    assert!(near * 10 >= places.len() * 9, "{near} of {} can be reached", places.len());
}

#[test]
fn an_arch_stops_a_diver_at_its_foot_and_not_under_it() {
    let middle = vec2(3428.0, 4240.0);
    let floor = floor_height(middle.x, middle.y);
    assert!(!in_landmark(middle.at_height(floor + 10.0), DIVER));
    let foot = middle + Vec2::from_angle(1.6 + std::f32::consts::FRAC_PI_2) * (26.0 * 1.05);
    assert!(in_landmark(foot.at_height(floor + 6.0), DIVER));
    // The trench's arch lets the large sub under.
    let deep = vec2(3072.0, 730.0);
    assert!(!in_landmark(deep.at_height(floor_height(deep.x, deep.y) + 70.0), 50.0));
}

#[test]
fn what_the_first_hour_needs_lies_near_the_boat() {
    let count = |ore: Ore, reach: f32, loose: bool| {
        (all_spots().iter())
            .filter(|spot| (spot.pos().ground() - START_BOAT.ground()).length() < reach)
            .filter(|spot| match spot.stands {
                Stands::Loose(own) => own == ore,
                Stands::Node(own) => !loose && own == ore,
                _ => false,
            })
            // What lies down the blue hole is not by the boat.
            .filter(|spot| spot.z > -110.0)
            .count()
    };
    for ore in [Ore::Scrap, Ore::Silica, Ore::Copper] {
        let (loose, all) = (count(ore, 300.0, true), count(ore, 300.0, false));
        println!("{ore:?}: {loose} loose, {all} in all within 300 units");
        assert!(loose >= 6, "{loose} loose pieces of {ore:?}");
    }
    // The rest is elsewhere, and deeper.
    for ore in [Ore::Cobalt, Ore::Sulfur, Ore::Lumen] {
        assert_eq!(count(ore, 600.0, false), 0, "{ore:?} by the boat");
    }
    let scrap = (all_spots().iter())
        .filter(|s| (s.pos().ground() - WRECK).length() < 500.0 && s.stands.gives() == Some(Ore::Scrap))
        .count();
    assert!(scrap > 40, "{scrap} pieces of scrap at the graveyard");
}

#[test]
fn the_great_hall_has_more_ore_than_the_rock_over_it() {
    let hall = vec2(4425.0, 2520.0);
    let (mut under, mut over) = (0, 0);
    for spot in all_spots() {
        let at = vec2(spot.x as f32, spot.y as f32);
        let ore = matches!(spot.stands, Stands::Node(_) | Stands::Loose(_));
        if !ore || (at - hall).length() > 250.0 {
            continue;
        }
        match roof(at.x, at.y) {
            Some((below, _)) if spot.z < below => under += 1,
            _ => over += 1,
        }
    }
    assert!(under >= 20 && under > over, "{under} in the hall and {over} over it");
}
