//! Where the creatures live: the dens of the sea, worked once from its shape
//! and the same on every machine, so none of them is in the state.
//!
//! A den is a kind, a home and a count. Each square of the sea may hold one,
//! of a kind of its zone; the caves have theirs along their tunnels; and a few
//! are put by hand: the crabs of the freighter and the old one of the trench.
//! A save names a den by its place in the list, so new ones go at its end.

use std::f32::consts::TAU;
use std::sync::OnceLock;

use engine::prelude::*;

use crate::heights::{east_tunnel_places, first_tunnel_places, lowered};
use crate::calm::round_at;
use crate::life::{Kind, nearest};
use crate::rig;
use crate::seabed::{ATOLL, BASE_SITE, BLUE_HOLE, EAST, Pass, SOUTH, START_BOAT, WRECK, Zone, floor_height, mixed, roof, solid, solid_but_giants};

/// Creatures that live together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Den {
    pub kind: Kind,
    pub home: Vec3,
    pub count: u32,
}

impl Den {
    /// How far the nearest of some is from it at a step: from its home, but the
    /// giant's is wherever its round has it, and so long a thing is seen from
    /// farther.
    pub fn far(&self, tick: u32, eyes: &[Vec3]) -> f32 {
        match self.kind {
            Kind::WhaleShark => nearest(round_at(tick).0, eyes) - 240.0,
            _ => nearest(self.home, eyes),
        }
    }

    /// Where the nth of them wakes, round the home, and the way it faces.
    pub fn place(&self, n: u32) -> (Vec3, f32) {
        let draw = mixed(self.home.x as i32, self.home.y as i32, 301 + n);
        let turn = (draw % 64) as f32 / 64.0 * TAU - TAU / 2.0;
        if self.count == 1 {
            return (self.home, turn);
        }
        let angle = n as f32 / self.count as f32 * TAU - TAU / 2.0;
        let off = 14.0 + (draw / 64 % 16) as f32;
        let up = (draw / 1024 % 17) as f32 - 4.0;
        // As far off as there is room: nearer where a rock stands or the
        // floor rises, and at home where there is none.
        let way = Vec2::from_angle(angle) * off;
        let at = (0..4)
            .map(|n| self.home + (way * (1.0 - n as f32 * 0.25)).at_height(up + n as f32 * 3.0))
            .find(|at| !solid(*at, 5.0))
            .unwrap_or(self.home);
        (at, turn)
    }
}

/// The squares of the sea, and how near its edge none is.
const SQUARE: i32 = 230;
const EDGE: i32 = 200;

/// The squares of the sharks, one den or none to each, and where the giant squid lives.
const SHARKS: i32 = 560;
pub const SQUID: Vec2 = vec2(3040.0, 2180.0);

/// The squares of the turtles, one or none to each.
const TURTLES: i32 = 400;

/// How far from the boat's first place, and from the base's level ground,
/// anything that hunts lives.
const QUIET: f32 = 480.0;
const QUIET_BASE: f32 = 340.0;

/// What lives in a zone: how many of 100 squares have a den, and the shares
/// of 100 of each kind, with the least and the most of one den.
type Folk = (u32, &'static [(u32, Kind, u32, u32)]);

const fn folk(zone: Zone) -> Folk {
    use Kind::*;
    match zone {
        Zone::Reef => (62, &[(26, Drifter, 1, 2), (24, Skate, 1, 2), (30, Jelly, 2, 4), (20, Snapper, 1, 2)]),
        // Fewer that bite than on the first reef, and more to look at.
        Zone::Lantern => (66, &[(30, Drifter, 1, 2), (28, Skate, 1, 3), (34, Jelly, 2, 5), (8, Snapper, 1, 1)]),
        Zone::Flats => (56, &[(44, Snapper, 2, 3), (28, Skate, 1, 3), (12, Drifter, 1, 1), (16, Clamper, 1, 1)]),
        Zone::Kelp => (74, &[(58, Snapper, 2, 3), (12, Drifter, 1, 2), (18, Coiler, 1, 1), (12, Jelly, 2, 4)]),
        Zone::Graveyard => (72, &[(42, Clamper, 1, 3), (30, Lancer, 1, 1), (18, Snapper, 2, 4), (10, Glow, 2, 4)]),
        Zone::BlueHole => (60, &[(60, Glow, 3, 5), (40, Coiler, 1, 1)]),
        Zone::Wall => (60, &[(46, Lancer, 1, 2), (24, Glow, 2, 5), (20, Snapper, 3, 4), (10, Skate, 1, 2)]),
        Zone::Hollows => (56, &[(44, Lancer, 1, 2), (30, Clamper, 1, 3), (26, Glow, 2, 5)]),
        Zone::Vents => (78, &[(42, Cinder, 1, 2), (50, Emberwing, 1, 2), (8, Clamper, 1, 2)]),
        Zone::Trench => (62, &[(48, Maw, 1, 1), (30, Glow, 3, 6), (22, Lancer, 2, 3)]),
    }
}

/// How far over the floor a kind lives, from and to.
const fn over(kind: Kind) -> (f32, f32) {
    match kind {
        Kind::Clamper | Kind::Cinder => (6.0, 6.0),
        Kind::Skate => (9.0, 20.0),
        Kind::Drifter => (16.0, 34.0),
        Kind::Emberwing => (60.0, 110.0),
        Kind::Jelly => (22.0, 44.0),
        Kind::Glow => (40.0, 130.0),
        Kind::Turtle => (18.0, 40.0),
        Kind::Maw => (50.0, 110.0),
        Kind::Shark => (40.0, 100.0),
        Kind::GreatShark => (70.0, 120.0),
        _ => (24.0, 70.0),
    }
}

fn add(dens: &mut Vec<Den>, pass: Pass, kind: Kind, at: Vec2, count: u32, draw: u32) {
    let floor = pass.floor(at.x, at.y);
    let (low, high) = over(kind);
    // In water too thin for it, a creature would lie in the sand.
    if floor > -(low + 26.0) {
        return;
    }
    let up = low + (high - low) * (draw % 101) as f32 / 100.0;
    let mut home = at.at_height((floor + up).min(-22.0));
    // Out of what stands there, which on the first reef went down with the ground: over
    // it, or nowhere.
    let down = if lowered(at) { floor_height(at.x, at.y) - floor } else { 0.0 };
    let sunk = vec3(0.0, 0.0, down);
    for _ in 0..4 {
        if solid_but_giants(home + sunk, 5.0) {
            home.z += 16.0;
        }
    }
    if home.z > -20.0 || solid_but_giants(home + sunk, 5.0) {
        return;
    }
    if kind.hunts() {
        let from = |place: Vec3| (place.ground() - at).length();
        if from(START_BOAT) < QUIET || from(BASE_SITE) < QUIET_BASE {
            return;
        }
    }
    dens.push(Den { kind, home: home + sunk, count });
}

/// The dens of a pass over the sea, one or none to a square.
fn by_squares(dens: &mut Vec<Den>, pass: Pass) {
    for (gx, gy) in pass.squares(SQUARE) {
        let draw = |n: u32| mixed(gx, gy, 260 + n);
        let x = gx * SQUARE + (draw(0) % SQUARE as u32) as i32;
        let y = gy * SQUARE + (draw(1) % SQUARE as u32) as i32;
        let at = vec2(x as f32, y as f32);
        // Over a tunnel it is the tunnel's to fill.
        if pass.edge(at) < EDGE as f32 || !pass.has(at) || roof(at.x, at.y).is_some() {
            continue;
        }
        let (kept, shares) = folk(pass.zone(at));
        if draw(2) % 100 >= kept {
            continue;
        }
        let mut pick = draw(3) % 100;
        for &(share, kind, least, most) in shares {
            if pick < share {
                let count = least + draw(4) % (most - least + 1);
                add(dens, pass, kind, at, count, draw(5));
                break;
            }
            pick -= share;
        }
    }
}

/// The dens of the caves: coilers in the narrows, lights in the halls.
fn in_caves(dens: &mut Vec<Den>, places: impl Iterator<Item = (Vec3, f32)>) {
    for (n, (at, wide)) in places.enumerate() {
        let draw = mixed(at.x as i32, at.y as i32, 270);
        let vents = Zone::at(at.ground()) == Zone::Vents;
        let (kind, count) = match (vents, n % 3) {
            (true, 0) => (Kind::Cinder, 1),
            (true, _) => (Kind::Glow, 2),
            (_, 0) => (Kind::Coiler, 1),
            (_, 1) if wide > 80.0 => (Kind::Glow, 5),
            (_, 1) => (Kind::Clamper, 2),
            _ => (Kind::Glow, 2 + draw % 2),
        };
        dens.push(Den { kind, home: at, count });
    }
}

/// The turtles, over the reefs and here and there on the flats.
fn turtles(dens: &mut Vec<Den>, pass: Pass) {
    for (gx, gy) in pass.squares(TURTLES) {
        let draw = |n: u32| mixed(gx, gy, 330 + n);
        let part = |n: u32| 0.15 + (draw(n) % 700) as f32 / 1000.0;
        let at = vec2(gx as f32 + part(0), gy as f32 + part(1)) * TURTLES as f32;
        let kept = match pass.zone(at) {
            Zone::Reef | Zone::Lantern => 85,
            Zone::Flats => 34,
            _ => 0,
        };
        let edge = pass.edge(at) < EDGE as f32 || !pass.has(at);
        if !edge && roof(at.x, at.y).is_none() && draw(2) % 100 < kept {
            add(dens, pass, Kind::Turtle, at, 1 + u32::from(draw(3) % 4 == 0), draw(4));
        }
    }
}

/// Every den of the sea.
pub fn dens() -> &'static [Den] {
    static DENS: OnceLock<Vec<Den>> = OnceLock::new();
    DENS.get_or_init(|| {
        let mut dens = Vec::new();
        by_squares(&mut dens, Pass::First);
        in_caves(&mut dens, first_tunnel_places());
        // The blue hole's lights, from its lip to its foot.
        for (n, z) in [(0.0, -120.0), (2.1, -190.0), (4.2, -260.0)] {
            let at = BLUE_HOLE + Vec2::from_angle(n - 3.0) * 40.0;
            dens.push(Den {
                kind: Kind::Glow,
                home: at.at_height(z),
                count: 4,
            });
        }
        // The freighter's crabs, by its breaks.
        for (x, y, count) in [(-190.0, 60.0, 2), (20.0, -90.0, 2), (170.0, 70.0, 3)] {
            add(&mut dens, Pass::First, Kind::Clamper, WRECK + vec2(x, y), count, 0);
        }
        // The old one, which has the trench's end to itself.
        let old = vec2(2560.0, 860.0);
        dens.push(Den {
            kind: Kind::Warden,
            home: old.at_height(floor_height(old.x, old.y) + 130.0),
            count: 1,
        });
        turtles(&mut dens, Pass::First);
        // The giant, whose home is a place of its round.
        dens.push(Den {
            kind: Kind::WhaleShark,
            home: round_at(0).0,
            count: 1,
        });
        // Here end the dens of v0.8.
        by_squares(&mut dens, Pass::Since);
        in_caves(&mut dens, east_tunnel_places().filter(|(at, _)| at.z < -200.0));
        turtles(&mut dens, Pass::Since);
        // The sharks, over the slopes and the kelp, and three great ones, each with a
        // stretch of its own: by the wreck, and at either end of the wall.
        for gy in 0..SOUTH as i32 / SHARKS {
            for gx in 0..EAST as i32 / SHARKS {
                let draw = |n: u32| mixed(gx, gy, 350 + n);
                let part = |n: u32| 0.15 + (draw(n) % 700) as f32 / 1000.0;
                let at = vec2(gx as f32 + part(0), gy as f32 + part(1)) * SHARKS as f32;
                let kept = match Zone::at(at) {
                    Zone::Flats => 24,
                    Zone::Kelp => 32,
                    Zone::Graveyard | Zone::Wall => 48,
                    _ => 0,
                };
                let edge = Pass::Since.edge(at) < EDGE as f32;
                // None near the reef where a crew starts, nor in sight of the second one.
                let near = (at - START_BOAT.ground()).length() < 1500.0 || (at - ATOLL).length() < 1000.0;
                if !edge && !near && roof(at.x, at.y).is_none() && draw(2) % 100 < kept {
                    add(&mut dens, Pass::Since, Kind::Shark, at, 1 + u32::from(draw(3) % 3 == 0), draw(4));
                }
            }
        }
        for (x, y) in [(5180.0, 3640.0), (1500.0, 3080.0), (3450.0, 2650.0)] {
            add(&mut dens, Pass::Since, Kind::GreatShark, vec2(x, y), 1, 60);
        }
        // The giant squid, in the open dark between the wall and the trench, beside the
        // way that a large sub takes.
        dens.push(Den {
            kind: Kind::Squid,
            home: SQUID.at_height(floor_height(SQUID.x, SQUID.y) + 170.0),
            count: 1,
        });
        // Nothing hunts by the rig, which came last. A den keeps its place in the list, so
        // what hunted there makes way for jellies.
        for den in dens.iter_mut().filter(|den| den.kind.hunts() && rig::off(den.home.ground()) < QUIET) {
            den.kind = Kind::Jelly;
        }
        dens
    })
}
