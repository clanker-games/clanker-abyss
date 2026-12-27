//! The creatures: where they live, which are awake, and how each kind comes at
//! a diver, a sub or a decoy, or leaves them alone.

use std::collections::BTreeMap;

use abyss::Event;
use abyss::calm::Bulk;
use abyss::craft::CraftKind;
use abyss::crew::At;
use abyss::{Tuning, World};
use abyss::dens::dens;
use abyss::life::{Around, Bite, Kind, Life, LifeTuning, Mood, Prey, Quarry};
use abyss::seabed::{
    BASE_SITE, LAND, START_BOAT, Zone, floor_height, in_cave, in_rock, roof, solid,
};
use abyss::surface::{DAY, SEEN_BELOW};
use abyss::wreck::in_wreck;
use engine::prelude::*;

/// A sea with only creatures in it.
struct Sea {
    life: Life,
    tuning: LifeTuning,
    ids: Ids,
    rng: Rng,
    tick: u32,
    events: Vec<Event>,
    bites: Vec<(u32, Bite)>,
    bulks: Vec<Bulk>,
}

impl Sea {
    fn new() -> Sea {
        Sea {
            life: Life::default(),
            tuning: Tuning::default().life,
            ids: Ids::new(),
            rng: Rng::new(5),
            tick: 0,
            events: Vec::new(),
            bites: Vec::new(),
            bulks: Vec::new(),
        }
    }

    fn step(&mut self, prey: &[Prey]) {
        self.tick += 1;
        let (tuning, tick) = (&self.tuning, self.tick);
        let bites = self.life.step(Around { prey, walls: &|_, _| false, bulks: &self.bulks, held: None }, tuning, tick, &mut self.rng, &mut self.ids, &mut self.events);
        self.bites.extend(bites.into_iter().map(|bite| (tick, bite)));
    }

    fn loose(&mut self, kind: Kind, at: Vec3) -> u32 {
        self.life.loose(&mut self.ids, &self.tuning, kind, at)
    }

    fn pos(&self, id: u32) -> Vec3 {
        (self.life.creatures.iter().find(|c| c.id == id)).expect("the creature").pos
    }
}

fn diver(at: Vec3) -> Prey {
    Prey {
        who: Quarry::Diver(1),
        pos: at,
        radius: 3.0,
    }
}

fn craft(at: Vec3, radius: f32) -> Prey {
    Prey {
        who: Quarry::Craft(9),
        pos: at,
        radius,
    }
}

/// Open water 90 over the floor of the flats, with nothing near.
fn open() -> Vec3 {
    let at = vec2(2100.0, 5000.0);
    at.at_height(floor_height(at.x, at.y) + 60.0)
}

#[test]
fn every_den_is_in_water_its_creatures_fit_in_and_each_zone_has_its_own() {
    let tuning = Tuning::default().life;
    let mut kinds: BTreeMap<&str, u32> = BTreeMap::new();
    let mut zones: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for den in dens() {
        let breed = tuning.breed(den.kind);
        assert!((1..=6).contains(&den.count), "{den:?}");
        assert!(!solid(den.home, 1.0), "{den:?} is in the ground");
        assert!(den.home.z < -20.0 && den.home.x > 100.0 && den.home.x < LAND - 100.0, "{den:?}");
        *kinds.entry(den.kind.tag()).or_default() += den.count;
        let zone = zones.entry(format!("{:?}", Zone::at(den.home.ground()))).or_default();
        if !zone.contains(&den.kind.tag()) {
            zone.push(den.kind.tag());
        }
        if den.kind.hunts() {
            // Nothing hunts where the boat lies, nor where the first base goes.
            for (place, room) in [(START_BOAT, 300.0), (BASE_SITE, 200.0)] {
                let far = (den.home.ground() - place.ground()).length();
                assert!(far > room + breed.sight || far > 340.0, "{den:?} is {far} from {place:?}");
            }
        }
    }
    println!("{kinds:?}\n{zones:?}");
    for kind in Kind::ALL {
        assert!(kinds.contains_key(kind.tag()), "no {kind:?} lives anywhere");
    }
    assert_eq!(kinds["warden"], 1);
    assert!(zones.values().all(|kinds| kinds.len() >= 2), "{zones:?}");
    // The deeper the harder.
    let (small, mid, deep) = (&tuning.snapper, &tuning.lancer, &tuning.maw);
    assert!(small.hp < mid.hp && mid.hp < deep.hp && small.damage < mid.damage && mid.damage < deep.damage);
}

#[test]
fn dens_wake_near_somebody_and_sleep_when_all_are_gone() {
    let mut sea = Sea::new();
    let tuning = sea.tuning.clone();
    let here = vec3(1300.0, 4100.0, -80.0);
    sea.life.tend_now(&[here], &tuning, 0, &mut sea.ids);
    let count = sea.life.creatures.len();
    assert!((8..=tuning.most).contains(&count), "{count} awake");
    for creature in &sea.life.creatures {
        // The giant is so long that it wakes from farther, `Den::far`.
        let more = if creature.kind == Kind::WhaleShark { 240.0 } else { 60.0 };
        assert!((creature.pos - here).length() < tuning.wake + more, "{creature:?}");
    }
    // The same again changes nothing.
    let before = sea.life.clone();
    sea.life.tend_now(&[here], &tuning, 30, &mut sea.ids);
    assert_eq!(sea.life, before);

    // One killed is missing when the den wakes again, until it has filled.
    let dead = sea.life.creatures.remove(0);
    let den = dead.den.expect("a den");
    let of_den = |life: &Life| life.creatures.iter().filter(|c| c.den == Some(den)).count() as u32;
    sea.life.tend_now(&[here], &tuning, 60, &mut sea.ids);
    let left = of_den(&sea.life);
    let far = vec3(5200.0, 900.0, -500.0);
    sea.life.tend_now(&[far], &tuning, 90, &mut sea.ids);
    assert_eq!(of_den(&sea.life), 0);
    sea.life.tend_now(&[here], &tuning, 120, &mut sea.ids);
    assert_eq!(of_den(&sea.life), left);
    sea.life.tend_now(&[far], &tuning, 150, &mut sea.ids);
    sea.life.tend_now(&[here], &tuning, tuning.refill + 200, &mut sea.ids);
    assert_eq!(of_den(&sea.life), left + 1);
    assert!(sea.life.thinned.is_empty());
}

/// Nothing that lives in sight is asleep, by day and at night, however good the lamp:
/// it would come out of clear water all at once.
#[test]
fn every_den_in_sight_is_awake() {
    let mut nearest: f32 = f32::MAX;
    for (i, j) in (0..14).flat_map(|j| (0..14).map(move |i| (i, j))) {
        let ground = vec2(350.0 + i as f32 * 415.0, 350.0 + j as f32 * 415.0);
        let floor = floor_height(ground.x, ground.y);
        for (up, tick) in [(24.0, 0), (24.0, DAY * 8 / 10), (260.0, 0)] {
            let at = ground.at_height((floor + up).min(-14.0));
            if at.z < floor + 10.0 {
                continue;
            }
            let mut world = World::new(1, Tuning { start: "deep".into(), ..Tuning::default() });
            world.tick = tick;
            let diver = &mut world.crew.divers[0];
            (diver.at, diver.pos) = (At::Water, at);
            let mut list = DrawList::new();
            world.draw_seat(0, &mut list);
            let murk = list.commands().iter().rev().find_map(|command| match &command.op {
                Op::Scene { camera, mood, .. } => Some((camera.from, mood.haze.expect("murk").full)),
                _ => None,
            });
            let (eye, full) = murk.expect("a scene");
            let full = if eye.z > 0.0 { SEEN_BELOW } else { full };
            let mut sea = Sea::new();
            sea.life.tend_now(&[at], &world.tuning.life, 0, &mut sea.ids);
            assert!(sea.life.creatures.len() < world.tuning.life.most);
            for (id, den) in dens().iter().enumerate().filter(|(id, _)| !sea.life.awake.contains(&(*id as u32))) {
                let off = (den.home - eye).length();
                nearest = nearest.min(off / full);
                assert!(off > full, "den {id} of {:?} sleeps {off:.0} from {eye:?}, who sees {full:.0}", den.kind);
            }
        }
    }
    println!("the nearest asleep is at {nearest:.2} of the murk's end");
}

#[test]
fn four_far_apart_wake_no_more_than_the_most() {
    let mut sea = Sea::new();
    let tuning = sea.tuning.clone();
    let eyes = [(1300.0, 4100.0), (4800.0, 3900.0), (1400.0, 1900.0), (4500.0, 2500.0), (3072.0, 4352.0)]
        .map(|(x, y)| vec3(x, y, floor_height(x, y) + 40.0));
    sea.life.tend_now(&eyes, &tuning, 0, &mut sea.ids);
    let count = sea.life.creatures.len();
    println!("{count} awake round five places");
    assert!(count <= tuning.most && count > 40);
}

#[test]
fn a_snapper_hunts_a_diver_and_a_small_sub_and_leaves_a_large_hull_alone() {
    for (prey, bitten) in [(diver(open()), true), (craft(open(), 8.0), true), (craft(open(), 40.0), false)] {
        let mut sea = Sea::new();
        sea.loose(Kind::Snapper, prey.pos + vec3(90.0, 0.0, 0.0));
        for _ in 0..300 {
            sea.step(&[prey]);
        }
        assert_eq!(!sea.bites.is_empty(), bitten, "{prey:?}");
        let breed = &sea.tuning.snapper;
        let least = match prey.who {
            Quarry::Diver(_) => breed.damage,
            _ => breed.hull,
        };
        assert!(sea.bites.iter().all(|(_, bite)| bite.damage == least && bite.who == prey.who));
        for pair in sea.bites.windows(2) {
            assert!(pair[1].0 - pair[0].0 >= sea.tuning.bite_wait);
        }
    }
}

/// The large sub is no prey for what is small: it neither comes at her, nor bites,
/// stings or burns her in passing, whatever else it hunts beside her.
#[test]
fn only_the_largest_touch_the_large_sub() {
    for kind in Kind::ALL {
        let mut sea = Sea::new();
        let at = vec3(3072.0, 900.0, -700.0);
        let hull = Prey { who: Quarry::Craft(4), pos: at, radius: 24.0 };
        for n in 0..3 {
            sea.loose(kind, at + (Vec2::from_angle(n as f32 * 2.0) * 70.0).at_height(0.0));
        }
        // One who swims close over her, so that what goes for them goes by her.
        let by_her = diver(at + vec3(0.0, 0.0, 34.0));
        for step in 0..1500 {
            let both = if step % 2 == 0 { [hull, by_her] } else { [by_her, hull] };
            sea.step(&both);
        }
        let hers = sea.bites.iter().filter(|(_, bite)| bite.who == hull.who).count();
        assert_eq!(hers > 0, kind.takes_on_large(), "{kind:?} bit her {hers} times");
    }
}

/// A wave wakes out of sight, comes to where it was sent, and goes for what the crew
/// built there, which nobody else in the sea minds.
#[test]
fn a_wave_comes_from_out_of_sight_and_goes_for_what_it_is_sent_at() {
    let vents = dens().iter().find(|den| den.kind == Kind::Cinder && roof(den.home.x, den.home.y).is_none()).expect("a den").home;
    let places = [("flats", open()), ("wall", vec3(2350.0, 2700.0, 0.0)), ("vents", vents), ("trench", vec3(3072.0, 900.0, 0.0))];
    for (name, at) in places {
        let floor = floor_height(at.x, at.y);
        let at = at.ground().at_height(floor + 14.0);
        for (strength, seed) in [(6, 1), (30, 2), (90, 3)] {
            let mut sea = Sea::new();
            sea.rng = Rng::new(seed);
            let works = Prey { who: Quarry::Works(5), pos: at, radius: 14.0 };
            // One that is no part of it lets the works be.
            let other = sea.loose(Kind::Lancer, at + vec3(60.0, 0.0, 60.0));
            let watcher = at + vec3(0.0, -40.0, 30.0);
            let tuning = sea.tuning.clone();
            let sent = sea.life.send_wave(at, strength, &[watcher], &tuning, &mut sea.rng, &mut sea.ids);
            let hits: i32 = sent.iter().map(|(_, kind)| tuning.breed(*kind).hp).sum();
            assert!(hits >= strength as i32 || sent.len() == 24, "{name}: {hits} hits of {strength}");
            assert_eq!(sea.life.raiders_at(at), sent.len());
            for &(id, kind) in &sent {
                let from = sea.pos(id);
                assert!(!solid(from, 1.0), "{name}: {kind:?} wakes in the ground");
                let far = (from - watcher).length() / abyss::water::closes_in(-watcher.z);
                assert!(far > 780.0 || (from - watcher).length() > 200.0 && abyss::seabed::rock_between(watcher, from), "{name}: {kind:?} wakes in sight, {far} off");
            }
            let mut first = None;
            for step in 0..60 * 60 {
                sea.step(&[works]);
                if first.is_none() && sea.bites.iter().any(|(_, bite)| bite.who == works.who) {
                    first = Some(step);
                }
            }
            let first = first.unwrap_or_else(|| panic!("{name}: nothing of {sent:?} came"));
            assert!((60..60 * 45).contains(&first), "{name}: the first bite after {first} steps");
            let biters: Vec<Kind> = sent.iter().map(|(_, kind)| *kind).collect();
            println!("{name} {strength}: {biters:?}, first bite at {} s, {} bites a minute", first / 60, sea.bites.len());
            assert!(sea.life.creatures.iter().any(|c| c.id == other && c.raids.is_none()));
            // With the works gone they lose heart.
            for _ in 0..60 * 20 {
                sea.step(&[]);
            }
            assert_eq!(sea.life.raiders_at(at), 0, "{name}");
        }
    }
}

#[test]
fn a_lancer_strikes_one_who_stays_and_misses_one_who_steps_aside() {
    // It lines up, then charges. A diver who swims off across its line as it
    // lines up is missed; one who hangs still is struck.
    let run = |dodges: bool| {
        let mut sea = Sea::new();
        let mut at = open();
        let id = sea.loose(Kind::Lancer, at + vec3(150.0, 0.0, 0.0));
        let mut charges = 0;
        let mut was = Mood::Hunt;
        for _ in 0..200 {
            let lancer = sea.life.creatures.iter().find(|c| c.id == id).expect("the lancer");
            let mood = lancer.mood;
            if dodges && matches!(mood, Mood::Charge { .. }) {
                let line = lancer.vel.ground().normalized();
                at = at + vec3(-line.y, line.x, 0.0) * (62.0 * DT);
            }
            charges += u32::from(matches!(mood, Mood::Charge { .. }) && !matches!(was, Mood::Charge { .. }));
            was = mood;
            sea.step(&[diver(at)]);
            if charges == 1 && matches!(was, Mood::Charge { .. }) && !matches!(sea.life.creatures[0].mood, Mood::Charge { .. }) {
                break;
            }
        }
        (charges, sea.bites.len())
    };
    assert_eq!(run(false), (1, 1));
    assert_eq!(run(true), (1, 0));
}

/// A place in the shallows and one in the deep, no farther apart than a lancer
/// sees, in open water with nothing between them; and the way from one to the other.
fn edges() -> Vec<(Vec3, Vec3)> {
    let up = |at: Vec2| matches!(Zone::at(at), Zone::Reef | Zone::Flats | Zone::Kelp);
    let open = |at: Vec2| {
        let at = at.at_height(floor_height(at.x, at.y) + 45.0);
        (at.z < -30.0 && roof(at.x, at.y).is_none() && !solid(at, 14.0)).then_some(at)
    };
    let mut found = Vec::new();
    for gy in 4..36 {
        for gx in 4..36 {
            let at = vec2(gx as f32, gy as f32) * 160.0;
            for way in 0..8 {
                let way = Vec2::from_angle(way as f32 * 0.785);
                let whole = |from: f32, to: f32, shallow: bool| {
                    (0..=8).all(|n| up(at + way * (from + (to - from) * n as f32 / 8.0)) == shallow)
                };
                if !whole(-280.0, -40.0, true) || !whole(60.0, 260.0, false) {
                    continue;
                }
                let line = (0..=20).map(|n| open(at + way * (n as f32 * 22.0 - 240.0)));
                if line.clone().all(|at| at.is_some()) && let (Some(high), Some(low)) = (open(at - way * 140.0), open(at + way * 200.0)) {
                    found.push((high, low));
                }
            }
        }
    }
    found
}

fn shallow(at: Vec3) -> bool {
    matches!(Zone::at(at.ground()), Zone::Reef | Zone::Flats | Zone::Kelp)
}

#[test]
fn a_lancer_soon_turns_home_from_the_shallows_and_stays_there() {
    let edges = edges();
    assert!(edges.len() > 12, "{} places to try", edges.len());
    let mut came = 0;
    for (n, &(high, low)) in edges.iter().step_by(edges.len() / 12).enumerate() {
        let mut sea = Sea::new();
        let id = sea.loose(Kind::Lancer, low);
        let (mut up, mut last, mut bites) = (0, 0, 0);
        for step in 0..60 * 60 {
            // One who stands in the shallows, and goes on shooting, cutting loudly
            // and calling it with a decoy there.
            let mut prey = vec![diver(high)];
            if n % 3 == 1 {
                prey.push(Prey { who: Quarry::Lure(7), pos: high + vec3(10.0, 0.0, 10.0), radius: 4.0 });
            }
            if n % 3 == 2 && step % 30 == 0 {
                sea.life.alert(high, 900.0);
                let lancer = &mut sea.life.creatures[0];
                if step % 90 == 0 && (lancer.pos - high).length() < 260.0 {
                    lancer.mood = Mood::Recoil { steps: 8 };
                }
            }
            sea.step(&prey);
            // Where it roams about its home, some of that may be over the edge.
            if shallow(sea.pos(id)) && sea.life.creatures[0].mood != Mood::Roam {
                up += 1;
                last = step;
            }
            bites = sea.bites.len();
        }
        came += usize::from(up > 0);
        assert!(up < 9 * 60, "from {low:?}: {up} steps in the shallows, the last at {last}");
        assert!(n % 3 == 2 || last < 14 * 60, "from {low:?}: still in the shallows at step {last}, {up} in all");
        assert!(bites < 6, "{bites} bites");
        let home = (sea.pos(id) - low).length();
        assert!(home < 260.0, "it ends {home} from its home");
    }
    assert!(came > 5, "only {came} of them came up");
}

#[test]
fn a_lancer_lets_be_what_is_in_the_shallows_and_hunts_on_in_the_deep() {
    let edges = edges();
    let (high, low) = edges[edges.len() / 2];
    // Roaming, it does not start after one who is up there, or for a noise there.
    let mut sea = Sea::new();
    sea.loose(Kind::Lancer, low);
    sea.life.calm();
    let near = low + (high - low) * 0.55;
    let near = if shallow(near) { near } else { high };
    sea.tuning.lancer.sight = 600.0;
    for _ in 0..900 {
        assert_eq!(sea.life.alert(high, 900.0), 0, "it hears nothing of the shallows");
        sea.step(&[diver(near)]);
        assert!(!sea.life.creatures[0].hunting());
    }
    // One in the deep it hunts for as long as they are there.
    let mut sea = Sea::new();
    let den = dens().iter().find(|den| den.kind == Kind::Lancer && Zone::at(den.home.ground()) == Zone::Trench).expect("a den of the trench");
    sea.loose(Kind::Lancer, den.home + vec3(120.0, 0.0, 0.0));
    for _ in 0..40 * 60 {
        sea.step(&[diver(den.home)]);
        assert!(sea.life.creatures[0].hunting(), "it lets one in the deep be: {:?}", sea.life.creatures[0]);
    }
    assert!(sea.bites.len() > 4, "{} bites", sea.bites.len());
}

#[test]
fn a_lancer_on_its_way_home_still_fights_one_who_comes_down_after_it() {
    let edges = edges();
    let (high, low) = edges[edges.len() / 2];
    let mut sea = Sea::new();
    let id = sea.loose(Kind::Lancer, low);
    // It has had enough of one in the shallows, and is back home.
    let mut steps = 0;
    while !(matches!(sea.life.creatures[0].mood, Mood::Flee { .. }) && (sea.pos(id) - low).length() < 60.0) {
        sea.step(&[diver(high)]);
        steps += 1;
        assert!(steps < 40 * 60, "it goes home: {:?}", sea.life.creatures[0]);
    }
    // One who only comes near it is let be; one who strikes it is not.
    let near = diver(low + abyss::ways::unit(low - high) * 60.0);
    for _ in 0..60 {
        sea.step(&[near]);
        assert!(!sea.life.creatures[0].hunting());
    }
    sea.life.creatures[0].mood = Mood::Recoil { steps: 8 };
    for _ in 0..20 {
        sea.step(&[near]);
    }
    assert!(sea.life.creatures[0].hunting(), "{:?}", sea.life.creatures[0]);
}

#[test]
fn a_friend_in_the_shallows_does_not_keep_a_lancer_off_those_in_the_deep() {
    let edges = edges();
    let (high, low) = edges[edges.len() / 2];
    let mut sea = Sea::new();
    sea.loose(Kind::Lancer, low);
    sea.life.calm();
    sea.tuning.lancer.sight = 400.0;
    // The one up there is the nearer.
    let near = diver((0..20).map(|n| low + (high - low) * (n as f32 / 20.0)).find(|at| shallow(*at)).expect("a place over the edge"));
    let far = (near.pos - low).length() + 30.0;
    let deep = (0..16).map(|n| (low.ground() + Vec2::from_angle(n as f32 * 0.4) * far).at_height(low.z))
        .find(|at| !shallow(*at) && !solid(*at, 14.0) && !abyss::seabed::rock_between(low, *at));
    let mut deep = diver(deep.expect("open water in the deep"));
    deep.who = Quarry::Diver(2);
    for _ in 0..30 {
        sea.step(&[near, deep]);
    }
    assert!(sea.life.creatures[0].hunting(), "{:?}", sea.life.creatures[0]);
    for _ in 0..30 * 60 {
        sea.step(&[near, deep]);
    }
    assert!(sea.bites.iter().any(|(_, bite)| bite.who == deep.who), "it goes for the one in the deep");
}

#[test]
fn a_clamper_walks_the_floor_and_springs_at_what_is_over_it() {
    let mut sea = Sea::new();
    let floor = floor_height(2100.0, 5000.0);
    let at = vec3(2100.0, 5000.0, floor + 30.0);
    let id = sea.loose(Kind::Clamper, at + vec3(120.0, 0.0, -20.0));
    let mut sprang = 0;
    for step in 0..500 {
        sea.step(&[diver(at)]);
        let clamper = &sea.life.creatures[0];
        let over = clamper.pos.z - floor_height(clamper.pos.x, clamper.pos.y);
        assert!(over > 4.0, "{over} over the floor");
        if clamper.mood == Mood::Hunt && sprang == 0 && step > 30 {
            assert!(over < 9.0, "it swims {over} over the floor");
        }
        sprang += u32::from(matches!(clamper.mood, Mood::Charge { .. }));
    }
    assert!(sprang > 0 && !sea.bites.is_empty(), "{sprang} steps in the air, {:?}", sea.bites);
    assert!((sea.pos(id) - at).length() < 200.0);
}

#[test]
fn a_cinder_and_an_emberwing_burn_from_afar_and_an_ember_stops_in_the_ground() {
    for kind in [Kind::Cinder, Kind::Emberwing] {
        let mut sea = Sea::new();
        let floor = floor_height(2100.0, 5000.0);
        let at = vec3(2100.0, 5000.0, floor + 24.0);
        let id = sea.loose(kind, at + vec3(140.0, 20.0, 40.0));
        let mut nearest = f32::MAX;
        let mut embers = 0;
        for _ in 0..900 {
            sea.step(&[diver(at)]);
            embers = embers.max(sea.life.embers.len());
            nearest = nearest.min((sea.pos(id) - at).length());
            for ember in &sea.life.embers {
                assert!(!solid(ember.pos, 0.0), "{ember:?}");
            }
        }
        assert!(embers > 0 && embers < 8, "{kind:?}: {embers} embers");
        assert!(!sea.bites.is_empty(), "{kind:?} burned nobody");
        assert!(sea.bites.iter().all(|(_, bite)| bite.kind == kind));
    }
}

#[test]
fn a_jelly_stings_only_what_touches_it_and_the_calm_flee() {
    let mut sea = Sea::new();
    let at = open();
    sea.loose(Kind::Jelly, at + vec3(40.0, 0.0, 0.0));
    for _ in 0..60 {
        sea.step(&[diver(at)]);
    }
    assert!(sea.bites.is_empty());
    let jelly = sea.life.creatures[0].pos;
    sea.step(&[diver(jelly)]);
    assert_eq!(sea.bites.len(), 1);
    assert_eq!(sea.life.hunters(), 0);

    for kind in [Kind::Skate, Kind::Drifter] {
        let mut sea = Sea::new();
        let id = sea.loose(kind, at + vec3(34.0, 0.0, 0.0));
        for _ in 0..150 {
            sea.step(&[diver(at)]);
        }
        let far = (sea.pos(id) - at).length();
        assert!(far > 80.0, "{kind:?} is {far} off");
        assert!(sea.bites.is_empty());
        assert_eq!(sea.life.alert(at, 900.0), 0, "a calm one hunts nothing it hears");
    }
}

#[test]
fn the_warden_goes_for_a_hull_before_a_diver_and_every_hunter_for_a_decoy() {
    let at = vec3(3072.0, 900.0, -800.0);
    let mut sea = Sea::new();
    sea.loose(Kind::Warden, at);
    let near = diver(at + vec3(120.0, 90.0, 0.0));
    let hull = craft(at + vec3(-200.0, 0.0, 0.0), 40.0);
    for _ in 0..500 {
        sea.step(&[near, hull]);
    }
    let first = sea.bites.first().expect("it strikes").1;
    assert_eq!((first.who, first.prey, first.damage), (hull.who, 1, sea.tuning.warden.hull));

    let mut sea = Sea::new();
    let at = open();
    sea.loose(Kind::Snapper, at);
    let lure = Prey {
        who: Quarry::Lure(3),
        pos: at + vec3(-110.0, 0.0, 0.0),
        radius: 5.0,
    };
    for _ in 0..200 {
        sea.step(&[diver(at + vec3(60.0, 0.0, 0.0)), lure]);
    }
    assert!(!sea.bites.is_empty());
    assert!(sea.bites.iter().all(|(_, bite)| bite.who == lure.who));
}

/// The dens of some places woken, and all their creatures hunting one who
/// swims about there: none is ever in the floor, a roof, a rock, the wreck or
/// the dock for long.
#[test]
fn rock_and_wrecks_and_roofs_stop_a_creature() {
    let mut inside = 0;
    let mut all = 0;
    for (x, y, up) in [
        (4850.0, 4000.0, 60.0),
        (4430.0, 2530.0, 50.0),
        (1400.0, 1900.0, 40.0),
        (2600.0, 3000.0, 40.0),
        (1300.0, 4100.0, 30.0),
    ] {
        let mut sea = Sea::new();
        let tuning = sea.tuning.clone();
        let middle = vec3(x, y, floor_height(x, y) + up);
        sea.life.tend_now(&[middle], &tuning, 0, &mut sea.ids);
        for step in 0..600 {
            let round = Vec2::from_angle((step % 400) as f32 / 400.0 * 6.0 - 3.0) * 60.0;
            sea.step(&[diver(middle + round.at_height(0.0))]);
            if step == 100 {
                sea.life.alert(middle, 700.0);
            }
            for creature in &sea.life.creatures {
                let at = creature.pos;
                let least = tuning.breed(creature.kind).radius * 0.3;
                all += 1;
                assert!(at.z > floor_height(at.x, at.y), "{creature:?} is in the floor");
                if let Some((under, top)) = roof(at.x, at.y) {
                    assert!(at.z < under + 1.0 || at.z > top - 1.0, "{creature:?} is in a roof, {under} to {top}");
                }
                inside += u32::from(in_rock(at, least) || in_wreck(at, least));
            }
        }
    }
    println!("{inside} of {all} are in a rock");
    assert!(inside * 200 < all, "{inside} of {all} are in a rock");
}

/// What the crew has built stops a creature and an ember, and the large sub's
/// hull is bitten all the same.
#[test]
fn a_base_keeps_a_hunter_out_and_the_warden_reaches_the_large_sub() {
    let at = open();
    let mut sea = Sea::new();
    let id = sea.loose(Kind::Snapper, at + vec3(120.0, 0.0, 0.0));
    let room = |p: Vec3, r: f32| (p - at).length() < 40.0 + r;
    for _ in 0..500 {
        sea.tick += 1;
        let (tuning, tick) = (&sea.tuning, sea.tick);
        let bites = sea.life.step(Around { prey: &[diver(at)], walls: &room, bulks: &[], held: None }, tuning, tick, &mut sea.rng, &mut sea.ids, &mut sea.events);
        assert!(bites.is_empty(), "{bites:?}");
        assert!((sea.pos(id) - at).length() > 40.0);
    }

    let mut world = World::new(1, Tuning { start: "grampus".into(), ..Tuning::default() });
    let craft = world.crafts.list.iter().find(|c| c.kind == CraftKind::Grampus).expect("the large sub").clone();
    let from = craft.pos + vec3(0.0, 260.0, 0.0);
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    let tuning = world.tuning.life.clone();
    world.life.loose(&mut world.ids, &tuning, Kind::Warden, from);
    let mut events = Vec::new();
    for _ in 0..900 {
        world.step(&Input::NONE, &mut events);
        world.life.alert(craft.pos, 600.0);
    }
    let struck = events.iter().any(|e| matches!(e, Event::Bitten { kind: Kind::Warden, who: Quarry::Craft(id), .. } if *id == craft.id));
    assert!(struck, "{:?}", world.life.creatures);
}

#[test]
fn a_creature_of_the_caves_stays_in_them_and_sees_nobody_through_the_rock() {
    let den = (dens().iter())
        .find(|den| den.kind == Kind::Coiler && in_cave(den.home) && roof(den.home.x, den.home.y).is_some())
        .expect("a coiler in a cave");
    let mut sea = Sea::new();
    let id = sea.loose(Kind::Coiler, den.home);
    sea.life.calm();
    let (_, top) = roof(den.home.x, den.home.y).expect("a roof");
    let over = vec3(den.home.x, den.home.y, top + 12.0);
    for _ in 0..600 {
        sea.step(&[diver(over)]);
        assert!(in_cave(sea.pos(id)) || roof(sea.pos(id).x, sea.pos(id).y).is_none());
    }
    assert!(sea.bites.is_empty(), "{:?}", sea.bites);
    assert_eq!(sea.life.hunters(), 0);
}

#[test]
fn none_of_a_den_wakes_in_rock() {
    for den in dens() {
        for n in 0..den.count {
            let (at, _) = den.place(n);
            assert!(!solid(at, 2.0), "the {n}th {:?} of {:?} wakes in rock", den.kind, den.home);
        }
    }
}

#[test]
fn the_deep_does_not_come_up_for_a_noise_in_the_shallows() {
    let mut sea = Sea::new();
    let at = open();
    sea.loose(Kind::Coiler, at + vec3(60.0, 0.0, -80.0));
    sea.life.calm();
    assert_eq!(sea.life.alert(at, 400.0), 0);
    sea.loose(Kind::Snapper, at + vec3(60.0, 0.0, 0.0));
    sea.life.calm();
    assert_eq!(sea.life.alert(at, 400.0), 1);
    // One above a noise in the deep comes down to it.
    sea.life.calm();
    assert_eq!(sea.life.alert(at + vec3(0.0, 0.0, -80.0), 400.0), 2);
}

#[test]
fn a_pack_leaves_a_moment_between_its_bites() {
    let mut sea = Sea::new();
    let at = open();
    for n in 0..10 {
        sea.loose(Kind::Snapper, at + (Vec2::from_angle(n as f32 * 0.6) * 50.0).at_height(0.0));
    }
    for _ in 0..600 {
        sea.step(&[diver(at)]);
    }
    assert!(sea.bites.len() > 4, "{} bites", sea.bites.len());
    let spare = sea.tuning.spare;
    for two in sea.bites.windows(2) {
        assert!(two[1].0 - two[0].0 >= spare, "bites at {} and {}", two[0].0, two[1].0);
    }
}

#[test]
fn a_large_hull_has_minutes_under_a_pack_and_a_small_one_has_most_of_one() {
    let bitten = |kind: Kind, radius: f32, seconds: u32| {
        let mut sea = Sea::new();
        let at = open() + vec3(0.0, 0.0, 10.0);
        for n in 0..4 {
            sea.loose(kind, at + (Vec2::from_angle(n as f32 * 1.5) * 150.0).at_height(0.0));
        }
        for _ in 0..seconds * 60 {
            sea.step(&[craft(at, radius)]);
        }
        sea.bites.iter().map(|(_, bite)| bite.damage).sum::<i32>()
    };
    let (large, small) = (bitten(Kind::Maw, 36.0, 120), bitten(Kind::Lancer, 8.0, 20));
    assert!((60..800).contains(&large), "{large} from a bare GRAMPUS's 800 in two minutes");
    assert!((20..180).contains(&small), "{small} from a PIKE in 20 seconds");
}

#[test]
fn an_ember_reaches_one_who_floats_as_far_off_as_a_cinder_spits() {
    let mut sea = Sea::new();
    let floor = open() - vec3(0.0, 0.0, 54.0);
    sea.loose(Kind::Cinder, floor);
    let at = floor + vec3(150.0, 0.0, 30.0);
    for _ in 0..900 {
        sea.step(&[diver(at)]);
    }
    assert!(sea.bites.len() > 1, "{} embers struck", sea.bites.len());
}
