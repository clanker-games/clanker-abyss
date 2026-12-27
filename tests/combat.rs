//! What the crew fights with past a knife: blasts, torpedoes that turn after what
//! they near, the PIKE's rivet gun, sulfur's warheads and slugs, what a diver throws,
//! and what the arc ring says of itself.

use abyss::arms::{Burst, Shot, Torpedo};
use abyss::craft::fit::{Class, Fitting, Fits, slots};
use abyss::craft::{Craft, CraftKind, grampus};
use abyss::crew::At;
use abyss::life::{Kind, Mood, Quarry};
use abyss::save::Kept;
use abyss::seabed::floor_height;
use abyss::supply::goods::Good;
use abyss::supply::stock::Stock;
use abyss::thrown::Throw;
use abyss::vessels::VesselEvent;
use abyss::ways::{facing, unit};
use abyss::{Event, Tuning, World};
use engine::prelude::*;

/// A world at a scenario with nothing alive in it, and nothing that wakes.
fn quiet(start: &str) -> World {
    let mut world = World::new(1, Tuning { start: start.into(), ..Tuning::default() });
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    world
}

fn played(world: World, script: &str) -> (World, Vec<Event>) {
    let script = Script::parse_for::<World>(script).expect("a valid script");
    let run = Run::from_state(world, 0, script);
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
        if let Err(problem) = check_runner(&runner) {
            panic!("frame {}: {problem}", runner.frame());
        }
    }
    let events = runner.events().iter().map(|e| e.event.clone()).collect();
    (runner.into_state(), events)
}

fn sub_of(world: &World, kind: CraftKind) -> &Craft {
    world.crafts.list.iter().find(|craft| craft.kind == kind).expect("the sub")
}

fn sub_mut(world: &mut World, kind: CraftKind) -> &mut Craft {
    world.crafts.list.iter_mut().find(|craft| craft.kind == kind).expect("the sub")
}

fn loose(world: &mut World, kind: Kind, at: Vec3) -> u32 {
    world.life.loose(&mut world.ids, &world.tuning.life, kind, at)
}

fn hp(world: &World, id: u32) -> i32 {
    world.life.creatures.iter().find(|c| c.id == id).map_or(0, |c| c.hp)
}

fn notes(world: &World, member: u8) -> String {
    world.crew.get(member).kit.notes.iter().map(|note| note.text.as_str()).collect::<Vec<_>>().join("; ")
}

/// The PIKE in open water, level, looking along x.
fn piloted() -> World {
    let mut world = quiet("afloat");
    let open = world.open_water().expect("open water");
    let craft = sub_mut(&mut world, CraftKind::Pike);
    (craft.pos, craft.heading, craft.tilt) = (open - vec3(100.0, 0.0, 0.0), 0.0, 0.0);
    world
}

// Blasts.

#[test]
fn a_blast_is_whole_in_its_middle_and_falls_to_its_edge() {
    let burst = Burst { reach: 80.0, damage: 6, edge: 1, thrown: 100.0, heard: 200.0 };
    assert_eq!((burst.hits(0.0), burst.hits(19.0), burst.hits(80.0), burst.hits(81.0)), (6, 6, 1, 0));
    let falls: Vec<i32> = (0..=80).map(|far| burst.hits(far as f32)).collect();
    assert!(falls.windows(2).all(|pair| pair[1] <= pair[0]), "{falls:?}");
}

#[test]
fn a_blast_kills_hunters_pays_for_them_and_hurts_none_of_the_crew() {
    let mut world = quiet("dive");
    let at = world.body(1) + vec3(0.0, 0.0, 22.0);
    for side in [-20.0, 20.0] {
        loose(&mut world, Kind::Snapper, at + vec3(side, 0.0, 4.0));
    }
    let turtle = loose(&mut world, Kind::Turtle, at + vec3(0.0, 30.0, 0.0));
    let (health, still) = (world.crew.get(1).health, world.crew.get(1).vel);
    let mut events = Vec::new();
    let burst = world.tuning.arms.tnt;
    assert_eq!(world.blast(at, &burst, None, &mut events), 2);
    assert_eq!((world.kills, world.supply.hands.loot.len()), (2, 2), "each leaves its biogel");
    assert!(hp(&world, turtle) > 0, "a turtle is never harmed");
    assert_eq!(world.crew.get(1).health, health);
    assert!((world.crew.get(1).vel - still).length() > 10.0, "it throws a diver");
    assert!(events.iter().any(|event| matches!(event, Event::Exploded { reach, .. } if *reach == burst.reach)));
    // Nor is a sub it goes off on.
    let mut world = quiet("ore");
    let (at, whole) = (sub_of(&world, CraftKind::Pike).pos, sub_of(&world, CraftKind::Pike).hull.points);
    world.blast(at, &burst, None, &mut events);
    assert_eq!(sub_of(&world, CraftKind::Pike).hull.points, whole);
}

// Torpedoes.

/// The PIKE in open water with a creature ahead of it, `off` radians from its line:
/// what is left of it after one torpedo.
fn shot_at(kind: Kind, off: f32, seek: f32) -> (i32, i32) {
    let mut world = piloted();
    world.tuning.torpedo.seek = seek;
    // Too weak a blast to reach what it goes past.
    (world.tuning.torpedo.splash, world.tuning.torpedo.splash_damage) = (12.0, 0);
    let craft = sub_of(&world, CraftKind::Pike);
    let (pos, heading) = (craft.pos, craft.heading);
    let id = loose(&mut world, kind, pos + facing(heading + off, 0.0) * 190.0);
    let whole = hp(&world, id);
    let creature = &mut world.life.creatures[0];
    // It stays where it is.
    (creature.goal, creature.home) = (creature.pos, creature.pos);
    let mut events = Vec::new();
    world.step(&Input::NONE.holding(abyss::FIRE), &mut events);
    for _ in 0..80 {
        if let Some(creature) = world.life.creatures.iter_mut().find(|c| c.id == id) {
            creature.vel = Vec3::ZERO;
            creature.mood = Mood::Recoil { steps: 3 };
        }
        world.step(&Input::NONE, &mut events);
    }
    (whole, hp(&world, id))
}

#[test]
fn a_torpedo_turns_after_a_hunter_near_its_line_and_after_nothing_else() {
    let seek = Tuning::default().torpedo.seek;
    let (whole, left) = shot_at(Kind::Maw, 0.35, seek);
    assert!(left < whole, "it went by a maw 20 degrees off its line");
    let (whole, left) = shot_at(Kind::Maw, 0.35, 0.0);
    assert_eq!(left, whole, "with no tracking it would have missed");
    let (whole, left) = shot_at(Kind::Maw, 1.2, seek);
    assert_eq!(left, whole, "soft tracking does not turn round");
    let (whole, left) = shot_at(Kind::Skate, 0.35, seek);
    assert_eq!(left, whole, "nor does it go for what harms nobody");
}

#[test]
fn the_mark_is_on_the_hunter_a_torpedo_would_turn_after() {
    let mut world = piloted();
    let craft = sub_of(&world, CraftKind::Pike);
    let (pos, heading) = (craft.pos, craft.heading);
    let near = loose(&mut world, Kind::Lancer, pos + facing(heading + 0.1, 0.0) * 200.0);
    loose(&mut world, Kind::Lancer, pos + facing(heading + 0.5, 0.0) * 120.0);
    assert_eq!(world.torpedo_would_track(1).map(|creature| creature.id), Some(near));
    sub_mut(&mut world, CraftKind::Pike).torpedoes = 0;
    assert!(world.torpedo_would_track(1).is_none(), "with no torpedo there is no mark");
}

#[test]
fn torpedoes_are_cheap_and_a_plate_and_a_wire_make_four() {
    let recipe = abyss::supply::craft::recipe_of(Good::Torpedo).expect("a recipe");
    assert_eq!((recipe.count, recipe.from), (4, [(Good::Plate, 1), (Good::Wire, 1)].as_slice()));
    assert!(Good::Torpedo.about().price <= 24);
    // One bursts on a lancer and kills it, and on a pack of snappers and kills all.
    let tuning = Tuning::default();
    let burst = tuning.torpedo.burst(false);
    assert!(burst.damage >= tuning.life.lancer.hp);
    assert!(burst.hits(burst.reach * 0.75) >= tuning.life.snapper.hp);
}

// The PIKE's gun, and sulfur.

#[test]
fn the_rivet_gun_fires_on_power_and_torpedoes_have_their_own_button() {
    let mut world = piloted();
    let craft = sub_mut(&mut world, CraftKind::Pike);
    craft.fits.put(5, Fitting::RivetGun).expect("it fits");
    let (racks, power) = (craft.torpedoes, craft.hull.power);
    let (pos, heading, tilt) = (craft.pos, craft.heading, craft.tilt);
    let id = loose(&mut world, Kind::Maw, pos + facing(heading, tilt) * 120.0);
    let whole = hp(&world, id);
    let (after, events) = played(world.clone(), "fire:60");
    let rivets = events.iter().filter(|event| matches!(event, Event::Fired { shot: Shot::Rivet, .. })).count();
    assert!((6..=8).contains(&rivets), "{rivets} rivets in a second");
    assert!(hp(&after, id) <= whole - 3, "{} of {whole} left", hp(&after, id));
    assert_eq!(sub_of(&after, CraftKind::Pike).torpedoes, racks);
    assert!(sub_of(&after, CraftKind::Pike).hull.power < power);
    let (after, events) = played(world.clone(), "build:1 wait:5");
    assert_eq!(sub_of(&after, CraftKind::Pike).torpedoes, racks - 1);
    assert!(events.iter().any(|event| matches!(event, Event::Fired { shot: Shot::Torpedo, .. })));
    // It leaves her the power to get home on.
    let most = sub_of(&world, CraftKind::Pike).stats(&world.tuning).power;
    let low = most * world.tuning.arms.rivet_low;
    sub_mut(&mut world, CraftKind::Pike).hull.power = low + 0.4;
    let (after, _) = played(world, "fire:200");
    assert!(sub_of(&after, CraftKind::Pike).hull.power > low - 2.0);
    assert!(notes(&after, 1).contains("Too little power"), "{}", notes(&after, 1));
}

#[test]
fn sulfur_warheads_burst_wider_and_harder() {
    let mut world = piloted();
    let craft = sub_mut(&mut world, CraftKind::Pike);
    craft.fits.put(5, Fitting::Warheads).expect("they fit");
    let (_, events) = played(world, "fire:1 wait:140");
    assert!(events.iter().any(|event| matches!(event, Event::Fired { shot: Shot::Sulfur, .. })));
    let (plain, sulfur) = (Tuning::default().torpedo.burst(false), Tuning::default().torpedo.burst(true));
    assert!(events.iter().any(|event| matches!(event, Event::Exploded { reach, .. } if *reach == sulfur.reach)));
    assert!(sulfur.reach > plain.reach && sulfur.damage > plain.damage);
}

#[test]
fn a_slug_of_the_brimstone_gun_bursts_on_what_it_meets_and_by_it() {
    let mut world = quiet("dive");
    let boat = world.crafts.home().pos;
    let open = world.open_water().expect("open water");
    let diver = world.crew.get_mut(1);
    diver.kit.worn.wear(Good::BrimstoneGun);
    (diver.pos, diver.heading, diver.tilt) = (open, 0.0, 0.0);
    let from = open + vec3(100.0, 0.0, 0.0);
    let struck = loose(&mut world, Kind::Maw, from);
    let near = loose(&mut world, Kind::Maw, from + vec3(0.0, 38.0, 0.0));
    let whole = world.tuning.life.maw.hp;
    let (after, events) = played(world, "fire:1 wait:30");
    assert!(events.iter().any(|event| matches!(event, Event::Fired { shot: Shot::Slug, .. })), "{events:?}");
    let slug = after.tuning.arms.slug;
    assert_eq!(hp(&after, struck), whole - slug.damage, "{boat:?}");
    assert!((1..slug.damage).contains(&(whole - hp(&after, near))), "{} left of the one beside", hp(&after, near));
}

#[test]
fn a_pike_of_an_older_save_has_the_new_slot() {
    let mut world = quiet("ore");
    let mut old = serde_json::to_value(world.kept()).expect("it is written");
    fn cut(value: &mut serde_json::Value) -> u32 {
        match value {
            serde_json::Value::Object(fields) => {
                let mut found = 0;
                if fields.get("class").is_some_and(|class| class == "pike")
                    && let Some(serde_json::Value::Array(slots)) = fields.get_mut("slots")
                {
                    slots.truncate(7);
                    found += 1;
                }
                found + fields.values_mut().map(cut).sum::<u32>()
            }
            serde_json::Value::Array(values) => values.iter_mut().map(cut).sum(),
            _ => 0,
        }
    }
    assert_eq!(cut(&mut old), 1, "the save has the PIKE's fittings");
    let old: Kept = serde_json::from_value(old).expect("it is read");
    let mut back = World::from_kept(1, world.tuning.clone(), old).expect("it opens");
    back.check_invariants().expect("it is sound");
    let craft = sub_mut(&mut back, CraftKind::Pike);
    assert_eq!(craft.fits.slots.len(), slots(Class::Pike).len());
    craft.fits.put(5, Fitting::Decoys).expect("the old slot");
    craft.fits.put(7, Fitting::RivetGun).expect("the new one");
    world.life.creatures.clear();
    // And one with fewer slots than its kind has is grown, never cut.
    let short = Fits { class: Class::Pike, slots: vec![None; 7] };
    assert_eq!(short.grown(), Fits::bare(Class::Pike));
}

// What is thrown.

/// A diver in open water, looking level along x, with `goods` in the pack.
fn thrower(goods: &[(Good, u32)]) -> World {
    let mut world = quiet("dive");
    let open = world.open_water().expect("open water");
    // Away from the boat, where things hunt.
    world.tuning.boat.safe = 10.0;
    let diver = world.crew.get_mut(1);
    (diver.pos, diver.heading, diver.tilt) = (open, 0.0, 0.0);
    diver.kit.pack = Stock::of(goods);
    world
}

#[test]
fn hunters_go_for_a_noise_maker_and_not_for_the_diver_who_threw_it() {
    let mut world = thrower(&[(Good::NoiseMaker, 2)]);
    // Past where they see a diver, and within where they hear it.
    let off = vec3(60.0, 330.0, 0.0);
    let at = world.body(1);
    let hunters: Vec<u32> = [0.0, 14.0, 28.0].iter().map(|side| loose(&mut world, Kind::Snapper, at + off + vec3(*side, 0.0, 0.0))).collect();
    world.life.creatures.iter_mut().for_each(|creature| creature.mood = Mood::Roam);
    let (after, events) = played(world, "decoy:1 wait:420");
    assert_eq!(after.crew.get(1).kit.pack.count(Good::NoiseMaker), 1);
    assert!(events.iter().any(|event| matches!(event, Event::Threw { member: 1, what: Throw::Noise, .. })));
    assert!(events.iter().filter(|event| matches!(event, Event::Rattled { .. })).count() >= 4);
    assert!(events.iter().any(|event| matches!(event, Event::Alerted { count: 3, .. })), "all three heard it");
    let bitten = |who: fn(&Quarry) -> bool| events.iter().filter(|event| matches!(event, Event::Bitten { who: prey, .. } if who(prey))).count();
    assert!(bitten(|who| matches!(who, Quarry::Lure(_))) > 0, "none came to it");
    assert_eq!(bitten(|who| matches!(who, Quarry::Diver(_))), 0, "they came for the diver");
    let noise = &after.arms.thrown[0];
    let near = hunters.iter().filter(|id| after.life.creatures.iter().any(|c| c.id == **id && (c.pos - noise.pos).length() < 120.0)).count();
    assert!(near >= 2, "{near} of 3 are by it");
    // It is over by itself.
    let (after, _) = played(after, "wait:600");
    assert!(after.arms.thrown.is_empty());
}

#[test]
fn a_noise_maker_by_the_boat_calls_nothing() {
    let mut world = thrower(&[(Good::NoiseMaker, 1)]);
    world.tuning.boat.safe = 5000.0;
    let at = world.body(1);
    loose(&mut world, Kind::Snapper, at + vec3(0.0, 250.0, 0.0));
    let (after, _) = played(world, "decoy:1 wait:200");
    assert_eq!(after.life.hunters(), 0);
}

#[test]
fn tnt_goes_off_on_its_fuse_and_sets_off_the_next() {
    let mut world = thrower(&[(Good::Tnt, 2)]);
    let fuse = world.tuning.arms.tnt_fuse;
    let at = world.body(1);
    // A jelly, which hardly moves.
    let id = loose(&mut world, Kind::Glow, at + vec3(75.0, 0.0, -30.0));
    let (before, events) = played(world, &format!("decoy:1 wait:40 decoy:1 wait:{}", fuse - 45));
    assert!(!events.iter().any(|event| matches!(event, Event::Exploded { .. })), "too soon");
    assert_eq!((before.arms.thrown.len(), before.crew.get(1).kit.pack.count(Good::Tnt)), (2, 0));
    let (after, events) = played(before, "wait:14");
    let blasts = events.iter().filter(|event| matches!(event, Event::Exploded { .. })).count();
    assert_eq!(blasts, 2, "the second goes with the first");
    assert_eq!((hp(&after, id), after.kills), (0, 1));
    assert_eq!(after.crew.get(1).health, after.tuning.diver.health);
}

#[test]
fn what_is_thrown_lies_on_the_floor_and_never_in_it() {
    let mut world = thrower(&[(Good::NoiseMaker, 1)]);
    world.crew.get_mut(1).tilt = 1.2;
    let floor = |at: Vec3| floor_height(at.x, at.y);
    let (after, _) = played(world, "decoy:1 wait:860");
    let one = &after.arms.thrown[0];
    let over = one.pos.z - floor(one.pos);
    assert!((0.0..8.0).contains(&over), "{over} over the floor");
}

#[test]
fn the_next_to_throw_is_one_the_diver_has_and_a_flare_burns_where_it_is_thrown() {
    let world = thrower(&[(Good::Tnt, 1), (Good::Flare, 1)]);
    // They begin with noise, and have none.
    assert_eq!(world.in_throwing_hand(1), Some((Throw::Tnt, 1)));
    let (world, _) = played(world, "ping:1 wait:1");
    assert_eq!(world.in_throwing_hand(1), Some((Throw::Flare, 1)));
    let from = world.body(1);
    let (world, _) = played(world, "decoy:1 wait:60");
    let flare = world.supply.hands.flares.first().expect("it burns");
    assert!((flare.at - from).length() > 30.0, "it lit in the hand");
    assert_eq!(world.in_throwing_hand(1), Some((Throw::Tnt, 1)));
    let (world, _) = played(world, "decoy:1 wait:2 decoy:1 wait:30 decoy:1 wait:2");
    assert_eq!(world.in_throwing_hand(1), None);
    assert!(notes(&world, 1).contains("Nothing to throw"), "{}", notes(&world, 1));
}

#[test]
fn nobody_throws_in_rooms_and_from_the_deck_it_flies_into_the_sea() {
    let mut world = quiet("grampus");
    world.crew.get_mut(1).kit.pack = Stock::of(&[(Good::Tnt, 1)]);
    let (after, _) = played(world, "use:1 wait:2 decoy:1 wait:5");
    assert!(matches!(after.crew.get(1).at, At::Deck { .. }));
    assert!(after.arms.thrown.is_empty() && after.crew.get(1).kit.pack.count(Good::Tnt) == 1);
    let mut world = quiet("deck");
    let diver = world.crew.get_mut(1);
    diver.kit.pack = Stock::of(&[(Good::NoiseMaker, 1)]);
    (diver.heading, diver.tilt) = (std::f32::consts::FRAC_PI_2, -0.4);
    let (after, events) = played(world, "decoy:1 wait:240");
    assert!(events.iter().any(|event| matches!(event, Event::Threw { .. })));
    assert!(after.arms.thrown[0].wet(), "it is at {:?}", after.arms.thrown[0].pos);
}

// The arc ring.

#[test]
fn the_ring_says_what_it_did_and_why_it_did_not() {
    let mut world = quiet("grampus");
    let whole = sub_of(&world, CraftKind::Grampus).hull.power;
    // With nothing near it says so, and takes no power.
    let (after, events) = played(world.clone(), "mine:1 wait:2");
    assert!(notes(&after, 1).contains("nothing within 13 m"), "{}", notes(&after, 1));
    assert!(sub_of(&after, CraftKind::Grampus).hull.power > whole - 1.0);
    assert!(events.iter().any(|event| matches!(event, Event::Vessel(VesselEvent::Fizzled { .. }))));
    // With hunters by the hull it strikes them all, and says how many.
    let craft = sub_of(&world, CraftKind::Grampus);
    let (frame, (along, _)) = (craft.frame(), grampus::BALLS[2]);
    for side in [-110.0, 110.0, 130.0] {
        loose(&mut world, Kind::Lancer, frame.to_world(vec3(along, side, 0.0)));
    }
    let (after, events) = played(world.clone(), "mine:1 wait:2");
    assert!(notes(&after, 1).contains("3 shocked, 3 killed"), "{}", notes(&after, 1));
    assert!(events.iter().any(|event| matches!(event, Event::Vessel(VesselEvent::Shocked { struck: 3, killed: 3, .. }))));
    assert_eq!((after.kills, after.supply.hands.loot.len()), (3, 3));
    let (after, _) = played(after, "wait:5 mine:1 wait:2");
    assert!(notes(&after, 1).contains("charging"), "{}", notes(&after, 1));
    // With none fitted it says where to get one.
    sub_mut(&mut world, CraftKind::Grampus).fits.take(6);
    let (after, _) = played(world, "mine:1 wait:2");
    assert!(notes(&after, 1).contains("No arc ring"), "{}", notes(&after, 1));
}

#[test]
fn a_shot_in_flight_and_a_thrown_thing_are_in_no_save_but_the_pack_and_the_fittings_are() {
    let mut world = thrower(&[(Good::Tnt, 3)]);
    world.supply.stores.add(Good::RivetGun, 1);
    let (mut world, _) = played(world, "decoy:1 wait:3");
    let way = unit(vec3(1.0, 0.0, 0.0));
    let shot = Torpedo { id: 0, shot: Shot::Sulfur, by: 1, pos: world.body(1), way, left: 60 };
    world.arms.fire(&mut world.ids, shot, &mut Vec::new());
    let save = world.save().expect("a save");
    let back = World::load(1, world.tuning.clone(), &save).expect("it opens");
    assert!(back.arms.thrown.is_empty() && back.arms.torpedoes.is_empty());
    assert_eq!(back.supply.stores.count(Good::RivetGun), 1);
    assert_eq!(back.crew.get(1).kit.pack.count(Good::Tnt), 2);
}

/// What the file says and what a world of before v0.9 is given are the same.
#[test]
fn an_older_world_has_today_s_arms() {
    let today = Tuning::default();
    assert_eq!(today.arms, abyss::arms::since_v0_9());
    let text = std::fs::read_to_string("tests/tunings/v0.8.toml").expect("v0.8's tuning");
    let old = parse_tuning::<Tuning>(&text).expect("it is read");
    assert_eq!(old.arms, today.arms);
    let new = &today.torpedo;
    let old = &old.torpedo;
    assert_eq!((old.throws, old.fuse, old.seek, old.seek_reach, old.seek_aim), (new.throws, new.fuse, new.seek, new.seek_reach, new.seek_aim));
    assert_eq!((old.sulfur_damage, old.sulfur_splash), (new.sulfur_damage, new.sulfur_splash));
}

// Whole fights, by hands made of code: they aim at the nearest hunter and shoot, and
// never dodge, so a player does better. `-- --nocapture` prints how each went.

/// How a fight went: the hunters killed of those that came, the seconds it took, and
/// what is left of the fighter in hundredths.
#[derive(Clone, Copy, Debug)]
struct Went {
    killed: u32,
    seconds: f32,
    left: i32,
}

/// `start`, changed, then fought for a minute at the most.
fn fought(start: &str, change: impl Fn(&mut World), torpedoes: bool) -> Went {
    let mut world = World::new(1, Tuning { start: start.into(), ..Tuning::default() });
    change(&mut world);
    world.tuning.life.upkeep_every = u32::MAX;
    let (stage, body) = (world.life.creatures.len(), world.body(1));
    world.life.creatures.retain(|creature| creature.kind.hunts() && (creature.pos - body).length() < 600.0);
    let came = world.life.creatures.len() as u32;
    assert!(came > 0 && stage > 0);
    let mut events = Vec::new();
    let mut prev_build = false;
    let mut step = 0;
    while step < 3600 && world.kills < came && world.crew.get(1).out == 0 && world.losses == 0 {
        let from = world.body(1);
        let nearest = (world.life.creatures.iter()).min_by(|a, b| (a.pos - from).length().total_cmp(&(b.pos - from).length())).map(|c| (c.pos, c.vel));
        if let Some((at, vel)) = nearest {
            // It leads a little, as a player does.
            let at = at + vel * ((at - from).length() / 450.0);
            let (heading, tilt) = abyss::ways::heading_tilt(at - from);
            if let Some(id) = world.crew.get(1).helm() {
                let sub = world.tuning.sub.clone();
                abyss::sub::face(world.crafts.get_mut(id).expect("the sub"), at, &sub);
            } else {
                let diver = world.crew.get_mut(1);
                (diver.heading, diver.tilt) = (heading, tilt);
            }
        }
        let near = nearest.is_some_and(|(at, _)| (at - from).length() < 260.0);
        let mut input = if near { Input::NONE.holding(abyss::FIRE) } else { Input::NONE };
        prev_build = torpedoes && near && !prev_build;
        if prev_build {
            input = input.holding(abyss::BUILD);
        }
        world.step(&input, &mut events);
        events.clear();
        step += 1;
    }
    let left = match world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Pike && world.crew.get(1).helm() == Some(craft.id)) {
        Some(craft) => craft.hull.points * 100 / craft.stats(&world.tuning).hull,
        None => world.crew.get(1).health.max(0),
    };
    Went { killed: world.kills, seconds: step as f32 / 60.0, left }
}

/// The PIKE's weapon slots emptied, and one filled.
fn armed(world: &mut World, with: Option<Fitting>) {
    let craft = sub_mut(world, CraftKind::Pike);
    for slot in [5, 7] {
        craft.fits.take(slot);
    }
    if let Some(fitting) = with {
        craft.fits.put(5, fitting).expect("it fits");
    }
}

#[test]
fn a_pike_clears_a_pack_with_what_it_has_and_the_better_armed_the_better() {
    let old = |world: &mut World| {
        armed(world, None);
        let torpedo = &mut world.tuning.torpedo;
        (torpedo.damage, torpedo.splash, torpedo.splash_damage, torpedo.seek, torpedo.fuse) = (3, 12.0, 1, 0.0, 2.5);
        torpedo.wait = 26;
    };
    let fights = [
        ("torpedoes about as in v0.8", fought("fight", old, false)),
        ("torpedoes", fought("fight", |world| armed(world, None), false)),
        ("rivet gun", fought("fight", |world| armed(world, Some(Fitting::RivetGun)), false)),
        ("rivet gun and torpedoes", fought("fight", |world| armed(world, Some(Fitting::RivetGun)), true)),
        ("sulfur warheads", fought("fight", |world| armed(world, Some(Fitting::Warheads)), false)),
    ];
    for (name, went) in fights {
        println!("PIKE, {name}: {went:?}");
    }
    for (name, went) in &fights[1..] {
        assert_eq!(went.killed, 6, "{name}: {went:?}");
        assert!(went.left > 40 && went.seconds < fights[0].1.seconds, "{name}: {went:?}");
    }
    // Three maws of the trench, which take far more.
    let maws = |world: &mut World| {
        let at = sub_of(world, CraftKind::Pike).pos;
        world.life.creatures.clear();
        for off in [vec3(260.0, 30.0, -10.0), vec3(280.0, -60.0, -10.0), vec3(-300.0, 40.0, -10.0)] {
            loose(world, Kind::Maw, at + off);
        }
        world.life.alert(at, 500.0);
    };
    let deep = [
        ("about as in v0.8", fought("fight", |world| { old(world); maws(world) }, false)),
        ("torpedoes", fought("fight", |world| { armed(world, None); maws(world) }, false)),
        ("rivet gun", fought("fight", |world| { armed(world, Some(Fitting::RivetGun)); maws(world) }, false)),
        ("rivet gun and torpedoes", fought("fight", |world| { armed(world, Some(Fitting::RivetGun)); maws(world) }, true)),
        ("sulfur warheads", fought("fight", |world| { armed(world, Some(Fitting::Warheads)); maws(world) }, false)),
    ];
    for (name, went) in deep {
        println!("PIKE at three maws, {name}: {went:?}");
    }
    for (name, went) in &deep[1..] {
        assert_eq!(went.killed, 3, "{name}: {went:?}");
    }
}

#[test]
fn each_of_a_diver_s_weapons_fights_better_than_the_knife() {
    let arm = |weapon: Option<Good>| {
        move |world: &mut World| {
            let open = sub_of(world, CraftKind::Pike).pos;
            world.crafts.list.retain(|craft| craft.kind != CraftKind::Pike);
            world.life.creatures.clear();
            let diver = world.crew.get_mut(1);
            (diver.at, diver.pos) = (At::Water, open);
            diver.kit.worn.take_off(abyss::supply::gear::Slot::Weapon);
            if let Some(weapon) = weapon {
                diver.kit.worn.wear(weapon);
            }
            for (kind, off) in [(Kind::Snapper, vec3(200.0, 10.0, 0.0)), (Kind::Snapper, vec3(210.0, -30.0, 6.0)), (Kind::Snapper, vec3(230.0, 30.0, 0.0)), (Kind::Lancer, vec3(-260.0, 60.0, 10.0))] {
                loose(world, kind, open + off);
            }
            world.life.alert(open, 400.0);
        }
    };
    let of = |weapon| fought("fight", arm(weapon), false);
    let knife = of(None);
    println!("diver, knife: {knife:?}");
    for weapon in [Good::BoltGun, Good::ShockLance, Good::BrimstoneGun, Good::RailSpear] {
        let went = of(Some(weapon));
        println!("diver, {}: {went:?}", weapon.title());
        assert!(went.killed >= knife.killed, "{weapon:?}: {went:?} and the knife {knife:?}");
        assert!(went.killed == 4 || weapon == Good::BoltGun, "{weapon:?}: {went:?}");
    }
}
