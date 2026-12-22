//! The seabed: its zones, its walls, what stands on it, and what it stops.

use abyss::seabed::{
    CEILING, CELL, CELLS, DOCK, LAND, MARGIN, Ore, START_BOAT, Stands, Zone,
    all_spots, blocked, corner_height, floor_height, in_dock,
};
use engine::prelude::*;

#[test]
fn the_floor_falls_from_a_shelf_in_the_south_to_a_trench_in_the_north() {
    let mid = LAND / 2.0;
    let shelf = -floor_height(mid, LAND - 6.0 * CELL as f32);
    let trench = -floor_height(mid, 6.0 * CELL as f32);
    assert_eq!(Zone::of(shelf), Zone::Shallows, "the shelf is {shelf} under");
    assert_eq!(Zone::of(trench), Zone::Trench, "the trench is {trench} under");
    // Each zone has a fair part of the basin's floor.
    let mut cells = [0; 3];
    for j in 5..CELLS - 4 {
        for i in 5..CELLS - 4 {
            cells[Zone::of(-corner_height(i, j) as f32) as usize] += 1;
        }
    }
    assert!(cells.iter().all(|&count| count > 150), "cells a zone: {cells:?}");
}

#[test]
fn the_floor_under_a_place_is_the_corners_heights_at_the_corners() {
    for (i, j) in [(5, 5), (12, 19), (20, 33), (33, 8)] {
        let height = floor_height((i * CELL) as f32, (j * CELL) as f32);
        assert_eq!(height, corner_height(i, j) as f32, "corner {i},{j}");
    }
}

#[test]
fn walls_rise_past_the_surface_all_round_so_nothing_swims_out() {
    for k in 0..=CELLS {
        for (i, j) in [(0, k), (CELLS, k), (k, 0), (k, CELLS)] {
            assert!(corner_height(i, j) > 0, "the edge at {i},{j}");
        }
    }
    // Past the margin nothing is let, at any height.
    for k in 1..CELLS {
        let along = (k * CELL) as f32;
        for at in [
            vec3(MARGIN - 1.0, along, CEILING - 1.0),
            vec3(LAND - MARGIN + 1.0, along, CEILING - 1.0),
            vec3(along, MARGIN - 1.0, CEILING - 1.0),
            vec3(along, LAND - MARGIN + 1.0, CEILING - 1.0),
        ] {
            assert!(blocked(at, 8.0), "open water at ({}, {}) past the margin", at.x, at.y);
        }
    }
}

#[test]
fn the_boat_lies_in_open_water_and_the_dock_stops_a_ball() {
    for (x, y) in [(0.0, 0.0), (90.0, 0.0), (-90.0, 0.0), (0.0, 90.0), (0.0, -90.0)] {
        let at = (START_BOAT + vec2(x, y)).at_height(-12.0);
        assert!(!blocked(at, 8.0), "the water at ({}, {}) is not open", at.x, at.y);
    }
    assert!(in_dock(DOCK + vec3(0.0, 0.0, 10.0), 8.0));
    assert!(blocked(DOCK + vec3(0.0, 0.0, 10.0), 8.0));
    assert_eq!(floor_height(DOCK.x, DOCK.y), DOCK.z);
}

#[test]
fn every_zone_has_its_ore_and_no_spot_stands_on_a_wall() {
    let mut nodes = [0; 3];
    for spot in all_spots() {
        let pos = spot.pos();
        assert!(pos.z < -20.0, "a {:?} at ({}, {}) stands at {}", spot.stands, spot.x, spot.y, pos.z);
        if let Stands::Ore(ore) = spot.stands {
            assert_eq!(ore, Ore::of(Zone::of(-pos.z)), "ore at ({}, {})", spot.x, spot.y);
            nodes[ore.index()] += 1;
        }
    }
    assert!(nodes.iter().all(|&count| count >= 3), "nodes of each ore: {nodes:?}");
    assert!(all_spots().len() > 100, "{} spots", all_spots().len());
    println!("{} spots, nodes {nodes:?}", all_spots().len());
}

#[test]
fn a_rock_stops_a_ball_and_kelp_does_not() {
    let rock = (all_spots().iter())
        .find(|spot| spot.stands == Stands::RockA)
        .expect("a rock");
    assert!(blocked(rock.pos() + vec3(0.0, 0.0, 9.0), 8.0));
    let kelp = (all_spots().iter())
        .find(|spot| spot.stands == Stands::Kelp)
        .expect("kelp");
    assert!(!blocked(kelp.pos() + vec3(0.0, 0.0, 12.0), 8.0));
}
