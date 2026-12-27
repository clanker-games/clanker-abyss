//! The four places worth holding with a base, `src/sites.rs`.

use abyss::base::CELL;
use abyss::seabed::{Stands, all_spots, floor_height, roof, solid, spots_near};
use abyss::sites::{self, SITES};
use engine::prelude::*;

/// The nodes in a site's field.
fn nodes(site: &sites::Site) -> usize {
    spots_near(site.field, site.wide)
        .filter(|(_, spot)| matches!(spot.stands, Stands::Node(_)) && (spot.pos().ground() - site.field).length() <= site.wide)
        .count()
}

#[test]
fn each_field_is_many_times_as_thick_with_ore_as_its_zone() {
    for site in &SITES {
        let field = nodes(site);
        // What a circle as wide holds elsewhere in the zone, on the whole.
        let zone = all_spots().iter().filter(|spot| matches!(spot.stands, Stands::Node(_)) && abyss::seabed::Zone::at(spot.pos().ground()) == site.zone && !site.has(spot.pos().ground())).count();
        let mut area = 0;
        for j in 0..192 {
            for i in 0..288 {
                area += u32::from(abyss::seabed::Zone::at(vec2(i as f32 * 32.0, j as f32 * 32.0)) == site.zone);
            }
        }
        let usual = zone as f32 / (area as f32 * 32.0 * 32.0) * std::f32::consts::PI * site.wide * site.wide;
        println!("{}: {field} nodes, {usual:.1} elsewhere", site.title);
        assert!(field >= 12, "{} has {field} nodes", site.title);
        assert!(field as f32 > usual * 4.0, "{} has {field} nodes and its zone {usual:.1}", site.title);
    }
}

#[test]
fn a_base_has_level_open_ground_beside_each_field() {
    for site in &SITES {
        let (mut low, mut high) = (f32::MAX, f32::MIN);
        for k in 0..200 {
            let off = Vec2::from_angle(k as f32 * 2.399_963) * (site.level * (k as f32 / 200.0).sqrt());
            let at = site.ground + off;
            let floor = floor_height(at.x, at.y);
            (low, high) = (low.min(floor), high.max(floor));
            assert!(roof(at.x, at.y).is_none(), "{} is over a tunnel", site.title);
            // Over what is loose or low, as high as a platform's floor.
            assert!(!solid(at.at_height(floor + 24.0), 8.0), "something stands on {} at {at:?}", site.title);
        }
        println!("{}: {:.0} units of rise in {:.0}", site.title, high - low, site.level * 2.0);
        // A platform's legs are 90 long.
        assert!(high - low < 24.0, "{} rises {:.0}", site.title, high - low);
        assert!(site.level * 2.0 > CELL * 3.0);
        // The field begins where the ground ends, and is within a pipe's length of it.
        let apart = (site.field - site.ground).length();
        assert!(apart > site.level && apart < site.level + site.wide * 1.3, "{} is {apart:.0} off", site.title);
        assert_eq!(sites::at(site.ground).map(|it| it.title), Some(site.title));
    }
}
