//! The calm ones: the turtles and the whale shark, `src/calm.rs`, and the small
//! crabs of the sand, `src/crabs.rs`.

use std::collections::BTreeMap;

use abyss::calm::{self, BREATHES_AT, Bulk, SPINE, round_at, round_steps};
use abyss::craft::CraftKind;
use abyss::crew::At;
use abyss::crabs::{self, Which};
use abyss::dens::dens;
use abyss::life::{Around, Creature, Kind, Life, LifeTuning, Mood};
use abyss::marks::On;
use abyss::seabed::{START_BOAT, Zone, floor_height, solid};
use abyss::water;
use abyss::ways::{facing, heading_tilt, unit};
use abyss::{Tuning, World};
use engine::prelude::*;

/// A sea with only creatures in it, and what the crew has there.
struct Sea {
    life: Life,
    tuning: LifeTuning,
    ids: Ids,
    rng: Rng,
    tick: u32,
    bulks: Vec<Bulk>,
}

impl Sea {
    fn new(tick: u32) -> Sea {
        Sea { life: Life::default(), tuning: Tuning::default().life, ids: Ids::new(), rng: Rng::new(5), tick, bulks: Vec::new() }
    }

    fn step(&mut self, walls: &dyn Fn(Vec3, f32) -> bool) {
        self.tick += 1;
        let around = Around { prey: &[], walls, bulks: &self.bulks, held: None };
        self.life.step(around, &self.tuning, self.tick, &mut self.rng, &mut self.ids, &mut Vec::new());
    }

    fn the(&self, kind: Kind) -> &Creature {
        self.life.creatures.iter().find(|c| c.kind == kind).expect("one of the kind")
    }
}

fn open(_: Vec3, _: f32) -> bool {
    false
}

/// The giant alone, as it wakes on its round.
fn giant(tick: u32) -> Sea {
    let mut sea = Sea::new(tick);
    let (at, _) = round_at(tick);
    sea.life.tend_now(&[at], &sea.tuning, tick, &mut sea.ids);
    sea.life.creatures.retain(|c| c.kind == Kind::WhaleShark);
    assert_eq!(sea.life.creatures.len(), 1);
    sea
}

/// A turtle alone at its den.
fn turtle(nth: usize) -> Sea {
    let mut sea = Sea::new(0);
    let den = dens().iter().filter(|den| den.kind == Kind::Turtle).nth(nth).expect("a den of turtles");
    let tuning = sea.tuning.clone();
    sea.life.loose(&mut sea.ids, &tuning, Kind::Turtle, den.home);
    sea
}

#[test]
fn the_giants_round_is_whole_and_clear_of_all_that_stands() {
    let steps = round_steps();
    println!("a round of {} minutes", steps / 3600);
    assert!((5 * 3600..10 * 3600).contains(&steps));
    let (mut lowest, mut highest, mut slope) = (0.0_f32, f32::MIN, 0);
    for tick in (0..steps).step_by(30) {
        let (at, way) = round_at(tick);
        let (next, _) = round_at(tick + 1);
        assert!((next - at).length() < 0.6, "it jumps at {tick}: {at:?} to {next:?}");
        assert!((way.length() - calm::CRUISES).abs() < 3.0, "{} units a second at {tick}", way.length());
        assert!(way.z.abs() < 8.5, "steep at {tick}: {way:?}");
        let (heading, tilt) = heading_tilt(way);
        for (along, wide) in SPINE {
            let ball = at + facing(heading, tilt) * along;
            assert!(!solid(ball, wide + 8.0), "at {tick} its ball {along} along is by a rock: {ball:?}");
        }
        (lowest, highest) = (lowest.min(at.z), highest.max(at.z));
        slope += u32::from(at.z - floor_height(at.x, at.y) < 170.0);
    }
    assert!(lowest > -330.0 && highest < -60.0, "from {lowest} to {highest}");
    assert!(slope * 30 > steps / 3, "it is seldom near the slope");
    let ((last, _), (first, _)) = (round_at(steps - 1), round_at(steps));
    assert!((last - first).length() < 1.2, "its end is not its beginning: {last:?} and {first:?}");
}

#[test]
fn the_giant_comes_out_of_the_murk_and_is_never_put_in_sight() {
    // Divers who hang by its round, at places all along it.
    for part in 0..8 {
        let there = round_at(round_steps() / 8 * part + 300).0 + vec3(40.0, 50.0, -30.0);
        let mut sea = Sea::new(round_steps() / 8 * part + round_steps() - 60 * 60);
        let tuning = sea.tuning.clone();
        let (mut was, mut nearest) = (None::<Vec3>, f32::MAX);
        sea.life.tend_now(&[there], &tuning, sea.tick, &mut sea.ids);
        for step in 0..80 * 60 {
            sea.life.tend(&[there], &tuning, sea.tick, &mut sea.ids);
            sea.step(&open);
            let now = sea.life.creatures.iter().find(|c| c.kind == Kind::WhaleShark).map(|c| c.pos);
            match (was, now) {
                _ if step == 0 => {}
                (Some(a), Some(b)) => assert!((a - b).length() < 1.0, "it jumps"),
                (None, Some(at)) | (Some(at), None) => {
                    let far = (at - there).length();
                    let sight = tuning.wake * water::closes_in(-there.z);
                    assert!(far > sight + calm::LONG, "it comes or goes {far} off, {there:?}");
                }
                _ => {}
            }
            nearest = nearest.min(now.map_or(f32::MAX, |at| (at - there).length()));
            was = now;
        }
        assert!(nearest < 90.0, "it passes no nearer than {nearest}");
    }
}

#[test]
fn the_giant_rises_over_a_base_on_its_way_and_finds_its_round_again() {
    for start in [2000, 9000, 16000] {
        let mut sea = giant(start);
        // A base of a ball of 60, on the round itself, 12 seconds ahead.
        let base = round_at(start + 720).0 - vec3(0.0, 0.0, 20.0);
        let walls = move |at: Vec3, radius: f32| (at - base).length() < 60.0 + radius;
        let mut over = 0.0_f32;
        for step in 0..40 * 60 {
            sea.step(&walls);
            let whale = sea.the(Kind::WhaleShark);
            for (at, wide) in whale.balls(0.0) {
                assert!(!walls(at, wide * 0.8), "at {step} it is in the base: {at:?}, {base:?}");
                assert!(!solid(at, wide * 0.5), "at {step} it is in the rock");
            }
            over = over.max(whale.pos.z - round_at(sea.tick).0.z);
        }
        assert!(over > 40.0, "it rose {over}");
        let off = (sea.the(Kind::WhaleShark).pos - round_at(sea.tick).0).length();
        assert!(off < 12.0, "it is {off} off its round");
    }
}

#[test]
fn the_giant_slides_aside_from_a_diver_and_a_hull_in_its_way() {
    // Who comes, how fast across it, and how far it lets them into it at the most.
    for (what, craft, radius, speed, most) in [
        ("a diver who waits for it", false, 6.0, 0.0, 3.0),
        ("a diver who swims across", false, 6.0, 30.0, 5.0),
        ("a hull that waits for it", true, 8.0, 0.0, 0.0),
        ("a hull that goes across", true, 8.0, 40.0, 8.0),
    ] {
        let mut sea = giant(3000);
        // They would meet its middle 12 seconds from now, off its line by a little.
        let vel = vec3(0.0, -speed, 0.0);
        let mut at = round_at(3720).0 - vel * 12.0 + vec3(0.0, 4.0, -3.0);
        let (mut deepest, mut aside) = (0.0_f32, 0.0_f32);
        for _ in 0..60 * 24 {
            let was = sea.the(Kind::WhaleShark).pos;
            at = at + vel * DT;
            sea.bulks = vec![Bulk { pos: at, vel, radius, craft }];
            sea.step(&open);
            let whale = sea.the(Kind::WhaleShark);
            assert!((whale.pos - was).length() < 1.4, "it is thrown");
            aside = aside.max((whale.pos - round_at(sea.tick).0).length());
            for (ball, wide) in whale.balls(0.0) {
                deepest = deepest.max(wide + radius - (ball - at).length());
            }
        }
        println!("{what}: {deepest} into it, {aside} aside");
        assert!(deepest <= most && aside > 8.0, "{what}: {deepest} into it, {aside} aside");
    }
}

#[test]
fn a_giant_that_is_chased_stays_out_of_the_rock_and_finds_its_round_again() {
    for (craft, radius, speed) in [(false, 6.0, 46.0), (true, 8.0, 70.0)] {
        let mut sea = giant(3000);
        let mut at = round_at(3400).0 + vec3(20.0, 260.0, 0.0);
        for step in 0..60 * 70 {
            let whale = sea.the(Kind::WhaleShark).clone();
            // At its middle, wherever it goes, for half a minute.
            let vel = unit(whale.pos - at) * speed;
            at = at + vel * DT;
            sea.bulks = if step < 60 * 30 { vec![Bulk { pos: at, vel, radius, craft }] } else { Vec::new() };
            sea.step(&open);
            let now = sea.the(Kind::WhaleShark);
            assert!((now.pos - whale.pos).length() < 1.6, "it is thrown");
            assert!((now.heading - whale.heading).abs() < 0.006, "it is spun");
            for (ball, wide) in now.balls(0.0) {
                assert!(!solid(ball, wide * 0.4), "it is pushed into the rock");
            }
        }
        let off = (sea.the(Kind::WhaleShark).pos - round_at(sea.tick).0).length();
        assert!(off < 12.0, "it is {off} off its round");
    }
}

/// A world with the giant on its round and a diver, or a PIKE they drive, who comes
/// at it from `off` where it will be: what is asked of each step.
fn met(sub: bool, off: Vec3, mut each: impl FnMut(&World, &Creature)) {
    let start = if sub { "ore" } else { "dusk" };
    let mut world = World::new(1, Tuning { start: start.into(), ..Tuning::default() });
    let own = world.tuning.life.clone();
    world.tick = 3000;
    let from = round_at(world.tick).0;
    let on = world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Pike).map(|craft| craft.id);
    if let Some(craft) = on.and_then(|id| world.crafts.get_mut(id)) {
        craft.pos = from + off;
    } else {
        world.crew.get_mut(1).pos = from + off;
    }
    world.life.loose(&mut world.ids, &own, Kind::WhaleShark, from);
    let ahead = Script::parse_for::<World>("up:1").expect("a script").input_at(0);
    for _ in 0..60 * 20 {
        world.life.creatures.retain(|c| c.kind == Kind::WhaleShark);
        let whale = world.life.creatures.first().expect("it").clone();
        // At its middle, wherever that is.
        let way = |from: Vec3| heading_tilt(whale.pos - from);
        if let Some(craft) = on.and_then(|id| world.crafts.get_mut(id)) {
            (craft.heading, craft.tilt) = way(craft.pos);
        } else {
            let from = world.crew.get(1).pos;
            let diver = world.crew.get_mut(1);
            (diver.heading, diver.tilt) = way(from);
        }
        world.step(&ahead, &mut Vec::new());
        world.check_invariants().expect("all is well");
        each(&world, world.life.creatures.first().expect("it"));
    }
}

#[test]
fn nobody_swims_or_drives_into_the_giant_or_pushes_it_far() {
    for off in [vec3(0.0, 110.0, 0.0), vec3(130.0, 40.0, 30.0), vec3(20.0, 20.0, 70.0), vec3(-120.0, 60.0, 10.0)] {
        let (mut nearest, mut aside, mut was) = (f32::MAX, 0.0_f32, None::<Vec3>);
        met(false, off, |world, whale| {
            let diver = world.crew.get(1);
            assert_eq!(diver.at, At::Water);
            nearest = whale.balls(0.0).map(|(at, wide)| (at - diver.pos).length() - wide).fold(nearest, f32::min);
            aside = aside.max((whale.pos - round_at(world.tick).0).length());
            assert!(was.is_none_or(|was| (was - diver.pos).length() < 2.6), "they are thrown");
            was = Some(diver.pos);
            // Their eye is not in it either.
            let (eye, _) = world.view(0);
            let clear = whale.balls(0.0).map(|(at, wide)| (at - eye).length() - wide).fold(f32::MAX, f32::min);
            assert!(clear > -1.0, "the eye is {clear} from its hide");
        });
        assert!((5.0..14.0).contains(&nearest), "from {off:?}: they come to {nearest} of it");
        assert!(aside < 60.0, "from {off:?}: it is pushed {aside} off its line");
    }
    for off in [vec3(0.0, 150.0, 0.0), vec3(190.0, 30.0, 0.0)] {
        let mut nearest = f32::MAX;
        met(true, off, |world, whale| {
            let sub = world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Pike).expect("the sub");
            nearest = whale.balls(0.0).map(|(at, wide)| (at - sub.pos).length() - wide).fold(nearest, f32::min);
        });
        assert!((5.0..60.0).contains(&nearest), "from {off:?}: the sub comes to {nearest} of it");
    }
}

#[test]
fn nothing_harms_the_calm_ones_and_no_hunter_is_among_them() {
    let calm: Vec<Kind> = Kind::ALL.into_iter().filter(|kind| kind.calm()).collect();
    assert_eq!(calm, [Kind::Turtle, Kind::WhaleShark]);
    let tuning = Tuning::default();
    for &kind in &calm {
        assert!(!kind.hunts());
        let breed = tuning.life.breed(kind);
        assert_eq!((breed.damage, breed.hull, breed.biogel), (0, 0, 0));
        assert_ne!(kind.title(), "DANGER");
    }
    // A torpedo that bursts on one, by its shot and by its splash.
    for kind in calm {
        let mut world = World::new(3, Tuning { start: "ore".into(), ..Tuning::default() });
        world.life.creatures.clear();
        let from = world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Pike).expect("the sub").pos;
        let id = world.life.loose(&mut world.ids, &tuning.life, kind, from + vec3(0.0, 0.0, 60.0));
        let at = world.life.creatures.iter().find(|c| c.id == id).expect("it").pos;
        let mut events = Vec::new();
        for _ in 0..12 {
            let shot = abyss::arms::Torpedo { id: 0, by: 1, pos: at - vec3(0.0, 0.0, 30.0), way: vec3(0.0, 0.0, 1.0), left: 60, shot: abyss::arms::Shot::Torpedo };
            world.arms.torpedoes.push(shot);
            for _ in 0..60 {
                let guns = (&tuning.torpedo, &tuning.arms);
                for landed in world.arms.step(&world.life, world.tick, guns, &tuning.life) {
                    let burst = tuning.torpedo.burst(true);
                    assert_eq!(world.blast(landed.at, &burst, landed.struck, &mut events), 0);
                }
            }
        }
        assert!(world.life.creatures.iter().any(|c| c.id == id && c.hp > 0), "{kind:?} is dead");
    }
}

#[test]
fn a_turtle_goes_about_its_home_and_comes_up_to_breathe() {
    let count = dens().iter().filter(|den| den.kind == Kind::Turtle).count();
    assert!((8..=30).contains(&count), "{count} dens of turtles");
    for nth in 0..count {
        let mut sea = turtle(nth);
        let home = sea.the(Kind::Turtle).home;
        let (mut breaths, mut top, mut deep, mut turned) = (0, false, 0, 0.0_f32);
        let (mut fastest, mut far) = (0.0_f32, 0.0_f32);
        for step in 0..60 * 240 {
            let was = sea.the(Kind::Turtle).clone();
            sea.step(&open);
            let it = sea.the(Kind::Turtle);
            fastest = fastest.max((it.pos - was.pos).length());
            assert!(it.pos.z <= BREATHES_AT && !solid(it.pos, 2.0), "den {nth}, step {step}: {:?}", it.pos);
            far = far.max((it.pos - home).ground().length());
            turned = turned.max(abyss::ways::wrapped(it.heading - was.heading).abs());
            let up = it.pos.z > BREATHES_AT - 0.6;
            breaths += u32::from(up && !top);
            top = if top { it.pos.z > BREATHES_AT - 4.0 } else { up };
            deep += u32::from(it.pos.z < -16.0);
        }
        println!("den {nth}: {far} from home, {breaths} breaths, at the most {fastest} a step");
        assert!(far < 600.0, "den {nth}: {far} from home");
        // The most is where the floor goes up steeply under it and lifts it.
        assert!(fastest < 0.9, "den {nth}: it jumps, {fastest} in a step");
        assert!((2..=6).contains(&breaths), "den {nth}: {breaths} breaths in four minutes");
        assert!(deep > 60 * 120, "den {nth}: {deep} steps down there");
        assert!(turned < 0.06, "den {nth}: it spins, {turned} in a step");
    }
}

#[test]
fn a_turtle_far_from_its_home_does_not_go_out_of_sight_at_once() {
    let den = dens().iter().find(|den| den.kind == Kind::Turtle).expect("a den of turtles");
    let mut sea = Sea::new(0);
    let tuning = sea.tuning.clone();
    sea.life.tend_now(&[den.home], &tuning, 0, &mut sea.ids);
    let it = sea.life.creatures.iter_mut().find(|c| c.kind == Kind::Turtle).expect("a turtle");
    let id = it.id;
    it.pos = den.home + vec3(450.0, 0.0, 0.0);
    let lives = |life: &Life| life.creatures.iter().any(|c| c.id == id);
    let eye = |off: f32| den.home + vec3(off, 0.0, 0.0);
    // Its den is far off, and it is not.
    sea.life.tend_now(&[eye(tuning.sleep + 60.0)], &tuning, 30, &mut sea.ids);
    assert!(lives(&sea.life));
    sea.life.tend_now(&[eye(450.0 + tuning.wake + 10.0)], &tuning, 60, &mut sea.ids);
    assert!(!lives(&sea.life));
}

#[test]
fn a_turtle_minds_neither_a_diver_nor_a_slow_hull_and_flees_a_fast_one_and_a_blow() {
    let run = |craft: bool, speed: f32| {
        let mut sea = turtle(0);
        for _ in 0..120 {
            sea.step(&open);
        }
        let mut at = sea.the(Kind::Turtle).pos + vec3(130.0, 20.0, 0.0);
        let mut nearest = f32::MAX;
        for _ in 0..60 * 5 {
            let to = sea.the(Kind::Turtle).pos - at;
            let vel = unit(to) * speed;
            at = at + vel * DT;
            sea.bulks = vec![Bulk { pos: at, vel, radius: 6.0, craft }];
            sea.step(&open);
            nearest = nearest.min((sea.the(Kind::Turtle).pos - at).length());
            if matches!(sea.the(Kind::Turtle).mood, Mood::Flee { .. }) {
                return (true, nearest);
            }
        }
        (false, nearest)
    };
    let (fled, near) = run(false, 50.0);
    assert!(!fled && near > 6.0 && near < 34.0, "a diver swims up to it: {fled}, {near} off");
    assert!(!run(true, 24.0).0, "a hull that comes slowly");
    let (fled, near) = run(true, 90.0);
    assert!(fled && near > 40.0, "a hull that rushes it: {fled}, {near} off");

    let mut sea = turtle(1);
    sea.step(&open);
    let it = sea.life.creatures.first_mut().expect("the turtle");
    let (from, hp) = (it.pos, it.hp);
    it.struck(5, vec3(50.0, 0.0, 0.0), 20);
    for _ in 0..90 {
        sea.step(&open);
    }
    let it = sea.the(Kind::Turtle);
    assert!(it.hp == hp && (it.pos - from).length() > 40.0, "{} off", (it.pos - from).length());
    // Then it is calm again.
    for _ in 0..200 {
        sea.step(&open);
    }
    assert_eq!(sea.the(Kind::Turtle).mood, Mood::Roam);
}

#[test]
fn the_calm_ones_leave_room_for_those_that_hunt() {
    // With room for few, the turtles do not wake and the hunters do.
    let mut sea = Sea::new(0);
    let eye = START_BOAT + vec3(-500.0, 500.0, -60.0);
    sea.life.tend_now(&[eye], &sea.tuning, 0, &mut sea.ids);
    let kinds = |life: &Life, calm: bool| life.creatures.iter().filter(|c| c.kind.calm() == calm).count();
    let (others, calm) = (kinds(&sea.life, false), kinds(&sea.life, true));
    assert!(calm > 0 && others > 10, "{others} and {calm}");
    let mut tight = Sea::new(0);
    tight.tuning.most = others + 1;
    tight.life.tend_now(&[eye], &tight.tuning, 0, &mut tight.ids);
    assert_eq!((kinds(&tight.life, false), kinds(&tight.life, true)), (others, 0));
}

#[test]
fn a_mark_names_the_giant_and_follows_it() {
    let mut world = World::new(1, Tuning { start: "dive".into(), ..Tuning::default() });
    let (at, _) = round_at(world.tick);
    let diver = world.crew.get_mut(1);
    diver.at = At::Water;
    diver.pos = at + vec3(0.0, 130.0, 10.0);
    diver.vel = Vec3::ZERO;
    let own = world.tuning.life.clone();
    let id = world.life.loose(&mut world.ids, &own, Kind::WhaleShark, at);
    // At its head and at its tail, far from its middle.
    let whale = world.life.creatures.iter().find(|c| c.id == id).expect("it").clone();
    for (along, _) in [SPINE[0], SPINE[5]] {
        let from = world.head(1);
        (world.crew.get_mut(1).heading, world.crew.get_mut(1).tilt) = heading_tilt(whale.pos + facing(whale.heading, whale.tilt) * along - from);
        assert_eq!(world.looked_at(1).map(|(on, _)| on), Some(On::Creature(id)), "{along} along");
    }
}

/// Where each crab's body is, by its tag, for a diver at a place.
fn crabs_seen(eye: Vec3, tick: u32, who: &[Vec3]) -> BTreeMap<u32, (Vec3, f32)> {
    let mut d = DrawList::new();
    d.scene(Camera3::look(eye, eye + vec3(1.0, 0.0, -0.2)));
    crabs::draw(&mut d, eye, tick, who, Which::All, &|_, _| false);
    d.end_scene();
    (d.tagged("crab"))
        .filter_map(|command| match &command.op {
            Op::Solid { name, pos, scale, .. } if *name == "crab" || *name == "crab_shore" => Some((command.tag.as_ref()?.id, (*pos, *scale))),
            _ => None,
        })
        .collect()
}

#[test]
fn the_crabs_run_from_who_comes_dig_in_and_never_jump() {
    let homes: Vec<Vec3> = crabs::homes().collect();
    let dry = homes.iter().filter(|home| home.z > 0.0).count();
    println!("{} crabs, {dry} of them on the two isles", homes.len());
    assert!(homes.len() > 60 && (12..=40).contains(&dry));
    for home in &homes {
        assert!(matches!(Zone::at(home.ground()), Zone::Reef | Zone::Lantern | Zone::Flats), "{home:?}");
    }
    for &home in homes.iter().step_by(6) {
        // One who swims over it from one side to the other, a unit a step.
        let mut was = crabs_seen(home + vec3(-90.0, 6.0, 9.0), 1000, &[home + vec3(-90.0, 6.0, 9.0)]);
        let own = |seen: &BTreeMap<u32, (Vec3, f32)>| seen.iter().min_by(|a, b| (a.1.0 - home).length().total_cmp(&(b.1.0 - home).length())).map(|(id, _)| *id);
        let id = own(&was).expect("the crab");
        let (first, mut ran, mut hidden) = (was[&id].0, 0.0_f32, false);
        for step in 1..=180_u32 {
            let at = home + vec3(step as f32 - 90.0, 6.0, 9.0);
            let seen = crabs_seen(at, 1000 + step, &[at]);
            for (id, (pos, size)) in &seen {
                let Some((before, _)) = was.get(id) else {
                    // It comes out of the sand, or grows from nothing far off.
                    let deep = floor_height(pos.x, pos.y) - pos.z;
                    assert!(deep > 2.0 || *size < 0.1, "a crab appears at {pos:?}, {size} large");
                    continue;
                };
                assert!((*pos - *before).length() < 5.0, "a crab jumps from {before:?} to {pos:?}");
            }
            for (id, (pos, size)) in &was {
                let deep = floor_height(pos.x, pos.y) - pos.z;
                assert!(seen.contains_key(id) || deep > 2.0 || *size < 0.1, "a crab goes at {pos:?}, {size} large, {deep} deep, {} off, step {step}", (*pos - at).length());
            }
            ran = ran.max(seen.get(&id).map_or(0.0, |(pos, _)| (*pos - first).ground().length()));
            hidden |= seen.get(&id).is_none_or(|(pos, _)| floor_height(pos.x, pos.y) - pos.z > 1.0);
            was = seen;
        }
        assert!(ran > 5.0 || hidden, "it lets one swim over it");
    }
}

#[test]
fn four_who_crowd_the_giant_play_the_same_twice_and_from_any_frame() {
    let world = World::new(1, Tuning { start: "dusk".into(), ..Tuning::default() });
    let all = Script::parse_for::<World>("#1 wait:2 | #2 wait:2 | #3 wait:2 | #4 wait:2").expect("a script");
    let run = Run::from_state(world, 0, all);
    let mut runner = run.runner();
    runner.run_to(run.end());
    let mut world = runner.into_state();
    world.tick = 3000;
    let giant = round_at(world.tick).0;
    let own = world.tuning.life.clone();
    world.life.creatures.clear();
    world.life.loose(&mut world.ids, &own, Kind::WhaleShark, giant);
    for (member, off) in (1..).zip([vec3(20.0, 60.0, 0.0), vec3(60.0, -50.0, 10.0), vec3(-30.0, 45.0, 30.0), vec3(100.0, 10.0, -10.0)]) {
        let diver = world.crew.get_mut(member);
        (diver.at, diver.pos) = (At::Water, giant + off);
        (diver.heading, diver.tilt) = heading_tilt(Vec3::ZERO - off);
    }
    let script = "#1 up:80 up+fire:80 | #2 up+a:90 up:70 | #3 up+fire:60 up+b:100 | #4 up:60 left+up:100";
    let run = Run::from_state(world, 0, Script::parse_for::<World>(script).expect("a script"));
    let mut runner = run.runner();
    let mut touched = 0;
    while runner.frame() < run.end() {
        runner.step();
        let world = runner.state();
        let whale = world.life.creatures.iter().find(|c| c.kind == Kind::WhaleShark).expect("it");
        for member in 1..=4 {
            let at = world.crew.get(member).pos;
            let off = whale.balls(0.0).map(|(ball, wide)| (ball - at).length() - wide).fold(f32::MAX, f32::min);
            touched += u32::from(off < 10.0);
        }
    }
    assert!(touched > 60, "they hardly meet it: {touched}");
    if let Err(divergence) = check_determinism(&run) {
        panic!("{divergence}");
    }
    if let Err(failure) = check_restore(&run) {
        panic!("{failure}");
    }
    if let Err(failure) = check_per_step(&run) {
        panic!("{failure}");
    }
}
