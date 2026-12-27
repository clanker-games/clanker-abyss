//! The four places worth holding with a base: open ground that is level already,
//! where nothing stands that would stop a platform, and beside it a field of ore
//! many times as thick as the sea has elsewhere, for extractors to stand on.
//!
//! The ground is as [`crate::heights`] has it: none of it was changed for a site.
//! A field's nodes are plain ones, [`Stands::Node`], laid after all other spots.

use std::f32::consts::TAU;

use engine::prelude::*;

use crate::gardens::Laid;
use crate::seabed::{Ore, Pass, Spot, Stands, Zone, mixed};

/// One of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub zone: Zone,
    pub title: &'static str,
    /// The middle of the open ground, and how far round it nothing stands.
    pub ground: Vec2,
    pub level: f32,
    /// The middle of the field of ore, and how far it goes.
    pub field: Vec2,
    pub wide: f32,
    /// What the field gives, of 100.
    pub gives: &'static [(u32, Ore)],
}

/// From the shallowest to the deepest.
pub const SITES: [Site; 4] = [
    Site {
        zone: Zone::Flats,
        title: "THE COPPER FIELD",
        ground: vec2(3712.0, 5008.0),
        level: 170.0,
        field: vec2(3452.0, 5080.0),
        wide: 86.0,
        gives: &[(56, Ore::Copper), (30, Ore::Silica), (14, Ore::Garnet)],
    },
    Site {
        zone: Zone::Wall,
        title: "THE COBALT LEDGE",
        ground: vec2(3252.0, 3012.0),
        level: 84.0,
        field: vec2(3090.0, 3010.0),
        wide: 80.0,
        gives: &[(70, Ore::Cobalt), (30, Ore::Jade)],
    },
    Site {
        zone: Zone::Vents,
        title: "THE SULFUR PAN",
        ground: vec2(1092.0, 1668.0),
        level: 110.0,
        field: vec2(1092.0, 1484.0),
        wide: 80.0,
        gives: &[(84, Ore::Sulfur), (16, Ore::Lumen)],
    },
    Site {
        zone: Zone::Trench,
        title: "THE LUMEN BEDS",
        ground: vec2(3276.0, 876.0),
        level: 110.0,
        field: vec2(3462.0, 830.0),
        wide: 86.0,
        gives: &[(80, Ore::Lumen), (20, Ore::Cobalt)],
    },
];

/// The site whose open ground or field a place is in.
pub fn at(place: Vec2) -> Option<&'static Site> {
    SITES.iter().find(|site| site.has(place))
}

/// Whether a place is so near a site's open ground that nothing new may stand there
/// that would stop a hull or a platform.
pub fn open(place: Vec2, room: f32) -> bool {
    SITES.iter().any(|site| (place - site.ground).length() < site.level + room)
}

impl Site {
    pub fn has(&self, place: Vec2) -> bool {
        (place - self.ground).length() < self.level || (place - self.field).length() < self.wide
    }
}

/// The nodes a field has at the most, and how far apart two are at the least: an
/// extractor on one leaves the next free.
const MOST: usize = 18;
const APART: f32 = 27.0;

/// Lays the fields, each after the one before.
pub(crate) fn lay(laid: &mut Laid) {
    for (n, site) in SITES.iter().enumerate() {
        let draw = |k: i32, salt: u32| (mixed(n as i32, k, 2300 + salt) % 1000) as f32 / 1000.0;
        let mut kept = 0;
        for k in 0..160 {
            if kept == MOST {
                break;
            }
            // Thicker toward its middle.
            let at = site.field + Vec2::from_angle(draw(k, 0) * TAU) * (site.wide * draw(k, 1).sqrt());
            let at = vec2(at.x.round(), at.y.round());
            let mut pick = (draw(k, 2) * 100.0) as u32;
            let ore = site.gives.iter().find_map(|&(share, ore)| {
                let is = pick < share;
                pick = pick.wrapping_sub(share);
                is.then_some(ore)
            });
            let (Some(ore), Some(z)) = (ore, crate::gardens::ground(Pass::First, at, false, 0.0, 9.5)) else {
                continue;
            };
            if !open(at, 4.0) && laid.is_free_by(at.at_height(z), APART - 11.0, 18.0) {
                let size = 112 + (draw(k, 3) * 40.0) as i32;
                laid.put(Spot { x: at.x as i32, y: at.y as i32, z, stands: Stands::Node(ore), size, turn: (draw(k, 4) * 64.0) as i32 });
                kept += 1;
            }
        }
    }
}
