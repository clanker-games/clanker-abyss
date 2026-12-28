//! Fights by a hand made of code, to weigh one weapon against another: a PIKE and a
//! diver, each with what they may carry, against what hunts, and what is left of them:
//! `cargo run -q --release --example duels`. The hand turns no faster than a person,
//! aims a little off and backs away as it shoots, and never flees or mends. A line is
//! the middle of nine such fights. `-- poor` has a poor hand in them.

use abyss::craft::CraftKind;
use abyss::craft::fit::Fitting;
use abyss::crew::At;
use abyss::life::{Kind, Mood};
use abyss::seabed::floor_height;
use abyss::supply::goods::Good;
use abyss::ways::{facing, heading_tilt, wrapped};
use abyss::{BUILD, FIRE, Tuning, World};
use engine::prelude::*;

/// Open water off the wall, with room for the largest.
const AT: Vec2 = vec2(3350.0, 2190.0);
const MOST: u32 = 60 * 240;

/// How far off a hand aims, in radians: `-- poor` is somebody new to it.
fn sways() -> f32 {
    if std::env::args().any(|word| word == "poor") { 0.11 } else { 0.035 }
}

struct End {
    won: bool,
    seconds: f32,
    left: f32,
    shots: u32,
}

/// The hand: where it looks goes to where it should at the pace of a wrist, with a sway.
fn aimed(world: &World, seed: u32, from: Vec3, now: (f32, f32), speed: f32) -> (Input, f32, f32) {
    let foe = (world.life.creatures.iter())
        .filter(|foe| foe.hp > 0 && foe.kind.hunts())
        .min_by(|a, b| (a.pos - from).length().total_cmp(&(b.pos - from).length()));
    let Some(foe) = foe else { return (Input::NONE, f32::MAX, 0.0) };
    // At the eye of what has one, else at its middle, a little ahead of where it goes.
    let far = (foe.pos - from).length();
    let to = foe.eyes().next().unwrap_or(foe.pos) + foe.vel * (far / speed) - from;
    let (heading, tilt) = heading_tilt(to);
    let sway = |every: f32, off: f32| trig::sin((world.tick + seed * 977) as f32 / every + off) * sways();
    let (turn, lift) = (wrapped(heading + sway(37.0, 0.0) - now.0), tilt + sway(29.0, 1.0) - now.1);
    let most = if sways() > 0.05 { 1.8 } else { 3.2 } / 60.0;
    let counts = |by: f32| ((by * 0.3).clamp(-most, most) / world.tuning.diver.sensitivity) as i16;
    let way = facing(now.0, now.1);
    (Input { look: (counts(turn), counts(lift)), ..Input::NONE }, far, way.dot(to * (1.0 / to.length().max(1e-3))))
}

fn placed(seed: u32, foes: &[(Kind, u32)]) -> World {
    let mut world = World::new(u64::from(seed) + 1, Tuning { start: "fight".into(), ..Tuning::default() });
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    let at = AT.at_height(floor_height(AT.x, AT.y) + 190.0);
    let mut turn = seed as f32 * 0.7;
    for &(kind, count) in foes {
        for _ in 0..count {
            let off = Vec2::from_angle(turn) * if kind.leviathan() { 300.0 } else { 230.0 };
            let World { life, ids, tuning, .. } = &mut world;
            life.loose(ids, &tuning.life, kind, at + off.at_height(20.0));
            turn += 0.55;
        }
    }
    world
}

fn sub(seed: u32, foes: &[(Kind, u32)], rivets: bool, tubes: bool, warheads: bool) -> End {
    let mut world = placed(seed, foes);
    let craft = world.crafts.list.iter_mut().find(|craft| craft.kind == CraftKind::Pike).expect("a PIKE");
    craft.pos = AT.at_height(floor_height(AT.x, AT.y) + 190.0);
    craft.fits = abyss::craft::fit::Fits::bare(craft.kind.class());
    craft.fits.put(0, Fitting::PikePlating).expect("plating");
    if rivets {
        craft.fits.put(5, Fitting::RivetGun).expect("a gun");
    }
    if warheads {
        craft.fits.put(7, Fitting::Warheads).expect("warheads");
    }
    let id = craft.id;
    let most = world.crafts.get(id).expect("her").stats(&world.tuning).hull;
    world.crafts.get_mut(id).expect("her").hull.points = most;
    let tubes_full = world.crafts.get(id).map_or(0, |craft| craft.torpedoes);
    let mut shots = 0;
    for step in 0..MOST {
        let Some(craft) = world.crafts.get(id).filter(|craft| craft.whole()) else {
            return End { won: false, seconds: step as f32 / 60.0, left: 0.0, shots };
        };
        if !world.life.creatures.iter().any(|foe| foe.kind.hunts()) {
            return End { won: true, seconds: step as f32 / 60.0, left: craft.hull.points as f32 / most as f32, shots };
        }
        let speed = if rivets { world.tuning.arms.rivet_speed } else { world.tuning.torpedo.speed };
        let (mut input, far, faced) = aimed(&world, seed, craft.pos, (craft.heading, craft.tilt), speed);
        input.down = far < 150.0;
        let held = craft.torpedoes;
        if rivets && far < 330.0 && faced > 0.985 {
            input = input.holding(FIRE);
        }
        // Not on top of itself, and as fast as they load.
        if tubes && far > 30.0 && far < 300.0 && faced > 0.95 && step % 4 < 2 {
            input = input.holding(if rivets { BUILD } else { FIRE });
        }
        world.step(&input, &mut Vec::new());
        if let Some(craft) = world.crafts.get_mut(id) {
            shots += held.saturating_sub(craft.torpedoes);
            // Her stores do not run out here: what is asked is how many it takes.
            craft.torpedoes = tubes_full.max(12);
        }
    }
    let left = world.crafts.get(id).map_or(0.0, |craft| craft.hull.points as f32 / most as f32);
    End { won: false, seconds: MOST as f32 / 60.0, left, shots }
}

fn diver(seed: u32, foes: &[(Kind, u32)], weapon: Good, gun: bool) -> End {
    let mut world = placed(seed, foes);
    let at = AT.at_height(floor_height(AT.x, AT.y) + 190.0);
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.vel) = (At::Water, at, Vec3::ZERO);
    diver.kit.worn.wear(Good::ThermalSuit);
    diver.kit.worn.wear(weapon);
    if gun {
        diver.kit.rig.on.push(Good::ShoulderGun);
    }
    world.crafts.list.retain(|craft| matches!(craft.kind, CraftKind::Tender | CraftKind::Rig));
    let most = world.crew.get(1).gear(&world.tuning).health;
    world.crew.get_mut(1).health = most;
    let speed = if weapon == Good::BrimstoneGun { world.tuning.arms.slug_speed } else { 400.0 };
    let reach = match weapon {
        Good::ShockLance => 55.0,
        Good::BoltGun => 240.0,
        Good::RailSpear => 380.0,
        _ => 270.0,
    };
    for step in 0..MOST {
        world.crew.get_mut(1).air = 60 * 60;
        let me = world.crew.get(1);
        if !me.awake() {
            return End { won: false, seconds: step as f32 / 60.0, left: 0.0, shots: 0 };
        }
        if !world.life.creatures.iter().any(|foe| foe.kind.hunts() && !matches!(foe.mood, Mood::Roam)) && step > 60 {
            let won = !world.life.creatures.iter().any(|foe| foe.kind.hunts());
            return End { won, seconds: step as f32 / 60.0, left: me.health as f32 / most as f32, shots: 0 };
        }
        let (mut input, far, faced) = aimed(&world, seed, me.pos, (me.heading, me.tilt), speed);
        input.down = far < reach * 0.7;
        if far < reach && faced > 0.98 {
            input = input.holding(FIRE);
        }
        if world.held_by(1).is_some() && step % 8 < 4 {
            input.a = true;
        }
        world.step(&input, &mut Vec::new());
    }
    End { won: false, seconds: MOST as f32 / 60.0, left: 0.0, shots: 0 }
}

fn told(name: &str, ends: Vec<End>) {
    let count = ends.len();
    let won = ends.iter().filter(|end| end.won).count();
    let mid = |of: fn(&End) -> f32| {
        let mut all: Vec<f32> = ends.iter().map(of).collect();
        all.sort_by(f32::total_cmp);
        all[count / 2]
    };
    println!(
        "  {name:24} won {won} of {count}  {:5.1} s  {:3.0}% left  {:3.0} torpedoes",
        mid(|end| end.seconds),
        mid(|end| end.left) * 100.0,
        mid(|end| end.shots as f32)
    );
}

fn main() {
    let packs: [(&str, &[(Kind, u32)]); 8] = [
        ("3 snappers", &[(Kind::Snapper, 3)]),
        ("2 lancers", &[(Kind::Lancer, 2)]),
        ("5 lancers", &[(Kind::Lancer, 5)]),
        ("2 sharks", &[(Kind::Shark, 2)]),
        ("a great shark", &[(Kind::GreatShark, 1)]),
        ("2 maws", &[(Kind::Maw, 2)]),
        ("the warden", &[(Kind::Warden, 1)]),
        ("the giant squid", &[(Kind::Squid, 1)]),
    ];
    let subs = [("torpedoes", false, true, false), ("rivet gun", true, false, false), ("both", true, true, false), ("both, sulfur", true, true, true)];
    let arms = [
        ("bolt gun", Good::BoltGun, false),
        ("bolt, shoulder gun", Good::BoltGun, true),
        ("shock lance", Good::ShockLance, false),
        ("brimstone gun", Good::BrimstoneGun, false),
        ("rail spear", Good::RailSpear, false),
    ];
    for (title, foes) in packs {
        println!("{title}");
        std::thread::scope(|all| {
            let subs: Vec<_> = (subs.iter())
                .map(|&(name, rivets, tubes, sulfur)| (name, all.spawn(move || (0..9).map(|seed| sub(seed, foes, rivets, tubes, sulfur)).collect())))
                .collect();
            for (name, ends) in subs {
                told(&format!("PIKE, {name}"), ends.join().expect("a fight"));
            }
            let arms: Vec<_> = (arms.iter())
                .map(|&(name, weapon, gun)| (name, all.spawn(move || (0..9).map(|seed| diver(seed, foes, weapon, gun)).collect())))
                .collect();
            for (name, ends) in arms {
                told(&format!("diver, {name}"), ends.join().expect("a fight"));
            }
        });
    }
}
