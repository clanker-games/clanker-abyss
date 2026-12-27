//! The small life that harms nobody and is in no state: shoals of fish, each
//! kind in its zones, and the smoke of the vents. All of it is worked from
//! where the eye is and the game's count of steps, and nothing reads it.

use std::f32::consts::TAU;
use std::sync::OnceLock;

use engine::prelude::*;

use crate::seabed::{EAST, SOUTH, Stands, Zone, floor_height, mixed, roof, spots_near};
use crate::surface::SMOKE;
use crate::pieces;
use crate::water::{self, Hides};
use crate::ways::{heading_tilt, pointing};

/// The squares shoals live in, one or none to each.
const SQUARE: f32 = 300.0;
/// How many of them from west to east, and from north to south.
const SQUARES: (i32, i32) = ((EAST / SQUARE) as i32, (SOUTH / SQUARE) as i32);

/// A shoal: its place and the rest of it, by its square.
struct Shoal {
    middle: Vec3,
    fish: &'static str,
    count: u32,
    /// How wide its round is, and how many steps it takes.
    wide: f32,
    slow: u32,
    size: f32,
    salt: u32,
}

/// The kinds of a zone, how many to a shoal, and the share of the squares
/// that have one, of 100.
const fn kinds(zone: Zone) -> (&'static [&'static str], u32, u32) {
    match zone {
        Zone::Reef => (&["fish_disc", "fish_dart", "fish_blush", "minnow", "fish_puff"], 13, 100),
        Zone::Lantern => (&["fish_blush", "minnow", "fish_blush", "fish_disc", "fish_dart"], 15, 100),
        Zone::Flats => (&["minnow", "fish_dart", "minnow"], 12, 62),
        Zone::Kelp => (&["fish_disc", "minnow", "fish_blush"], 11, 80),
        Zone::Graveyard => (&["minnow", "fish_puff"], 8, 55),
        Zone::BlueHole => (&["fish_dart"], 14, 100),
        Zone::Wall => (&["fish_dart", "minnow"], 12, 50),
        Zone::Hollows | Zone::Trench => (&["fish_lamp"], 6, 60),
        Zone::Vents => (&["fish_lamp"], 5, 34),
    }
}

fn shoals() -> &'static [Vec<Shoal>] {
    static SHOALS: OnceLock<Vec<Vec<Shoal>>> = OnceLock::new();
    SHOALS.get_or_init(|| {
        (0..SQUARES.0 * SQUARES.1)
            .map(|n| {
                let (i, j) = (n % SQUARES.0, n / SQUARES.0);
                let on_reef = Zone::at(vec2(i as f32 + 0.5, j as f32 + 0.5) * SQUARE).is_reef();
                // The reef is thick with fish: three shoals where others have one.
                (0..if on_reef { 3 } else { 1 })
                    .filter_map(|part| {
                        let draw = |salt: u32| mixed(i, j, 600 + salt + part * 20);
                        let share = |salt: u32| (draw(salt) % 1000) as f32 / 1000.0;
                        let at = vec2(i as f32 + share(1), j as f32 + share(2)) * SQUARE;
                        let (names, most, kept) = kinds(Zone::at(at));
                        let floor = floor_height(at.x, at.y);
                        let top = roof(at.x, at.y).map_or(-9.0, |(under, _)| under - 8.0);
                        if draw(3) % 100 >= kept || top - floor < 22.0 {
                            return None;
                        }
                        let over = (12.0 + share(4) * 46.0).min((top - floor) * 0.6);
                        let fish = names[draw(5) as usize % names.len()];
                        // A puffer goes about nearly alone.
                        let alone = fish == "fish_puff";
                        Some(Shoal {
                            middle: at.at_height(floor + over),
                            fish,
                            count: if alone { 2 } else { most / 2 + draw(6) % most },
                            wide: 16.0 + share(7) * 26.0,
                            slow: if alone { 2200 } else { 900 + draw(8) % 700 },
                            size: 0.75 + share(9) * 0.4,
                            salt: draw(10),
                        })
                    })
                    .collect()
            })
            .collect()
    })
}

/// The shoals within sight, each fish on its round; a shoal gives way to an
/// eye that comes at it.
pub fn draw(d: &mut DrawList, eye: Vec3, reach: f32, tick: u32, hides: Hides) {
    let square = |v: f32, most: i32| ((v / SQUARE).floor() as i32).clamp(0, most - 1);
    for j in square(eye.y - reach, SQUARES.1)..=square(eye.y + reach, SQUARES.1) {
        for i in square(eye.x - reach, SQUARES.0)..=square(eye.x + reach, SQUARES.0) {
            for shoal in &shoals()[(j * SQUARES.0 + i) as usize] {
                let away = shoal.middle - eye;
                let far = away.length();
                if far > reach + shoal.wide || hides(shoal.middle, shoal.wide * 1.25 + 80.0) {
                    continue;
                }
                let give = (70.0 - far).max(0.0) * 0.8 / far.max(1.0);
                let middle = shoal.middle + vec3(away.x * give, away.y * give, 0.0);
                for fish in 0..shoal.count {
                    let own = mixed(fish as i32, shoal.salt as i32, 640);
                    let start = fish * shoal.slow / shoal.count / 2 + own % 60;
                    let angle = ((tick + start + shoal.salt % 5000) % shoal.slow) as f32 / shoal.slow as f32 * TAU;
                    let (sin, cos) = trig::sin_cos(angle);
                    let (bob, _) = trig::sin_cos(angle * 3.0 + (own % 7) as f32);
                    let out = shoal.wide * (0.75 + (own % 50) as f32 / 100.0);
                    let at = middle
                        + vec3(cos * out, sin * out * 0.7, bob * 2.5 + (own % 13) as f32 - 6.0);
                    let floor = floor_height(at.x, at.y) + 4.0;
                    let at = vec3(at.x, at.y, at.z.max(floor).min(-6.0));
                    if hides(at, 12.0) {
                        continue;
                    }
                    let (wag, _) = trig::sin_cos(((tick + own % 64) % 24) as f32 / 24.0 * TAU);
                    let solid = pieces::solid(d, shoal.fish, at, water::shine(at, eye, reach))
                        .scale(shoal.size)
                        .turn(trig::atan2(cos * 0.7, -sin) + wag * 0.16);
                    // One far off is a speck, and so is its shadow.
                    let solid = if (at - eye).length() > CASTS { solid.no_shadow() } else { solid };
                    solid.tag("fish", shoal.salt);
                }
            }
        }
    }
}

/// How far off a fish still casts its shadow.
const CASTS: f32 = 160.0;

const SPARK: Color = Color::hex(0xff_9a_3c);

/// The smoke over each vent within sight, rising and spreading, and sparks in
/// it by the mouth.
pub fn draw_smoke(d: &mut DrawList, eye: Vec3, reach: f32, tick: u32, hides: Hides) {
    for (id, spot) in spots_near(eye.ground(), reach) {
        let (high, puffs) = match spot.stands {
            Stands::Vent => (45.0, 18),
            Stands::SmallVent => (19.0, 10),
            _ => continue,
        };
        if hides(spot.pos() + vec3(0.0, 0.0, high * 1.7), high * 2.6) {
            continue;
        }
        let mouth = spot.pos() + vec3(1.0, 1.0, high) * spot.scale();
        for puff in 0..puffs {
            let life = 36 * puffs;
            let age = (tick + puff * 36 + id * 13) % life;
            let t = age as f32 / life as f32;
            let own = mixed(id as i32, puff as i32, 650);
            let (sin, cos) = trig::sin_cos((own % 628) as f32 / 100.0);
            // The whole plume sways as one, more the higher it is, and each
            // lump lies half in the next, so it is a column and not a stack.
            let (wave, _) = trig::sin_cos(t * 5.0 - (tick % 754) as f32 / 120.0 + id as f32);
            let lean = t * t * high * 0.9;
            let side = wave * t * high * 0.22;
            let at = mouth + vec3(cos * (0.6 + t * 4.0) + lean - side * 0.4, sin * (0.6 + t * 4.0) + lean * 0.4 + side, t * high * 2.5);
            let wide = high / 45.0;
            let size = (4.0 + t * 22.0) * wide.max(0.6) * (1.0 - (t - 0.72).max(0.0) * 3.4);
            if size < 0.6 || at.z > -6.0 {
                continue;
            }
            // Flat to the eye, and turning slowly in its own plane.
            let (heading, tilt) = heading_tilt(eye - at);
            let roll = Turn3::about(vec3(1.0, 0.0, 0.0), t * 2.0 + (own % 6) as f32);
            d.solid(SMOKE[own as usize % SMOKE.len()], at)
                .orient(pointing(heading, tilt) * roll)
                .scale(size * 1.3)
                .no_shadow()
                .tag("smoke", id);
            if t < 0.35 {
                let at = mouth + vec3(sin * t * 26.0, cos * t * 26.0, t * high * 3.4);
                let size = 1.6 * (1.0 - t * 2.6);
                d.block(at, vec3(size, size, size), SPARK).shine(water::shine(at, eye, reach)).no_shadow().tag("smoke", id);
            }
        }
    }
}
