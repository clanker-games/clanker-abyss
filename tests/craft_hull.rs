//! The large sub's plan, its hull and what is fitted to it.

use abyss::craft::deck::{DIVER_RADIUS, Deck};
use abyss::craft::fit::{Class, Effect, Effects, Fits, Fitting, NoFit, Stats, slots};
use abyss::craft::grampus::{self, STATIONS, WHATS};
use abyss::craft::hull::{Breach, Hull, HullTuning, Load, Of, Woe};
use abyss::craft::mender::{self, Mends};
use engine::prelude::*;

const STATS: Stats = Stats {
    speed: 60.0,
    lift: 30.0,
    hull: 600,
    rated: 380.0,
    power: 400.0,
    makes: 1.0,
    uses: 4.0,
    noise: 2.0,
    lamp: 200.0,
    sonar: 0.0,
    hold: 40,
    torpedoes: 0,
    tubes: 0,
};

fn tuning() -> HullTuning {
    HullTuning {
        thick: 4,
        breach_every: 40,
        breach_most: 6,
        leak: 1500.0,
        leak_depth: 300.0,
        pump: 2200.0,
        pump_uses: 2.0,
        level: 0.6,
        weld: 90,
        crush_every: 90,
        crush_depth: 40.0,
        swamped: 0.45,
        lamp_uses: 0.3,
        mend_every: 6,
        patch_every: 12,
        patch_uses: 0.5,
    }
}

fn run(hull: &mut Hull, deck: &Deck, load: Load, steps: u32) -> Vec<Woe> {
    let (mut ids, mut woes, tuning) = (Ids::new(), Vec::new(), tuning());
    let of = Of { deck, stats: &STATS, tuning: &tuning };
    for tick in 1..=steps {
        hull.step(load, of, &mut ids, tick, &mut woes);
        hull.check(deck, &STATS).expect("a sound hull");
    }
    woes
}

fn holed(at: Vec3) -> Hull {
    let deck = grampus::deck(true);
    let mut hull = Hull::whole(&STATS, deck.rooms.len());
    let (mut ids, mut woes) = (Ids::new(), Vec::new());
    let of = Of { deck: &deck, stats: &STATS, tuning: &tuning() };
    hull.hit(40, at, of, &mut ids, &mut woes);
    assert_eq!(woes.len(), 1, "{woes:?}");
    hull
}

#[test]
fn every_door_ladder_and_station_of_the_large_sub_can_be_stood_at() {
    for bay in [true, false] {
        let deck = grampus::deck(bay);
        assert_eq!(deck.check(), Ok(()));
        for station in &STATIONS {
            assert!(
                deck.stands(station.feet, DIVER_RADIUS, 0),
                "no one can stand at {:?} (bay {bay})",
                station.post
            );
        }
        assert!(deck.stands.len() <= WHATS.len());
    }
}

#[test]
fn one_can_walk_from_the_helm_to_every_station() {
    let deck = grampus::deck(true);
    // A flood of places a stride apart, over floors and up ladders.
    let key = |at: Vec3| ((at.x * 1.0).round() as i32, (at.y * 1.0).round() as i32, at.z.round() as i32);
    let mut seen = std::collections::BTreeSet::new();
    let mut open = vec![STATIONS[0].feet];
    while let Some(at) = open.pop() {
        if !seen.insert(key(at)) {
            continue;
        }
        for (x, y) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            open.push(deck.walk(at, vec2(x, y), DIVER_RADIUS, 0));
        }
        for by in [30.0, -30.0] {
            open.extend(deck.climb(at, by));
        }
    }
    for station in &STATIONS {
        assert!(seen.contains(&key(station.feet)), "no way to {:?}", station.post);
    }
}

#[test]
fn water_from_a_breach_spreads_through_open_doors_and_not_past_shut_ones() {
    let deck = grampus::deck(true);
    let load = Load { depth: 200.0, ..Load::default() };
    let mut open = holed(vec3(-110.0, 30.0, 10.0));
    open.pumps = false;
    let mut shut = open.clone();
    shut.shut = u64::MAX;
    run(&mut open, &deck, load, 1800);
    run(&mut shut, &deck, load, 1800);
    assert!(open.water[grampus::POWER] > 0.0, "{:?}", open.water);
    assert_eq!(shut.water[grampus::POWER], 0.0, "{:?}", shut.water);
    // A ladder is no door: it runs down to the pumps either way.
    assert!(shut.water[grampus::PUMPS] > shut.water[grampus::ENGINE]);
}

#[test]
fn the_pumps_keep_up_with_one_breach_near_the_surface_and_not_with_four_deep_down() {
    let deck = grampus::deck(true);
    let mut one = holed(vec3(0.0, 30.0, 10.0));
    run(&mut one, &deck, Load { depth: 60.0, ..Load::default() }, 7200);
    assert!(one.flooded(&deck) < 0.05, "one: {}", one.flooded(&deck));
    let mut four = Hull::whole(&STATS, deck.rooms.len());
    let (mut ids, mut woes) = (Ids::new(), Vec::new());
    let of = Of { deck: &deck, stats: &STATS, tuning: &tuning() };
    four.hit(160, vec3(0.0, 30.0, 10.0), of, &mut ids, &mut woes);
    assert_eq!(four.breaches.len(), 4);
    run(&mut four, &deck, Load { depth: 370.0, ..Load::default() }, 7200);
    assert!(four.flooded(&deck) > 0.2, "four: {}", four.flooded(&deck));
}

#[test]
fn a_welded_breach_lets_no_more_in_and_the_pumps_dry_her() {
    let deck = grampus::deck(true);
    let mut hull = holed(vec3(-60.0, -30.0, 10.0));
    run(&mut hull, &deck, Load { depth: 300.0, ..Load::default() }, 600);
    let breach = hull.breaches[0].clone();
    let feet = vec3(breach.at.x, breach.at.y * 0.8, deck.rooms[breach.room as usize].floor);
    assert_eq!(hull.breach_near(feet, 9.0), Some(breach.id));
    let welds = (0..200).position(|_| hull.weld(breach.id, &tuning()));
    assert_eq!(welds, Some(89));
    run(&mut hull, &deck, Load { depth: 300.0, ..Load::default() }, 7200);
    assert!(hull.water.iter().all(|share| *share == 0.0), "{:?}", hull.water);
}

#[test]
fn under_her_rating_she_is_crushed_and_faster_the_deeper() {
    let deck = grampus::deck(true);
    let lost = |depth: f32| {
        let mut hull = Hull::whole(&STATS, deck.rooms.len());
        run(&mut hull, &deck, Load { depth, ..Load::default() }, 900);
        STATS.hull - hull.points
    };
    assert_eq!(lost(380.0), 0);
    assert!(lost(400.0) > 0 && lost(600.0) > lost(400.0));
}

#[test]
fn power_runs_out_under_way_and_a_dock_gives_it_back() {
    let deck = grampus::deck(true);
    let mut hull = Hull::whole(&STATS, deck.rooms.len());
    let woes = run(&mut hull, &deck, Load { drive: 1.0, ..Load::default() }, 60 * 140);
    assert!(woes.contains(&Woe::Dark) && hull.power < STATS.power * 0.1, "{}", hull.power);
    run(&mut hull, &deck, Load { docked: true, ..Load::default() }, 60 * 31);
    assert_eq!(hull.power, STATS.power);
}

#[test]
fn a_fitting_goes_only_where_it_is_made_to() {
    let mut fits = Fits::bare(Class::Grampus);
    let at = |sort| slots(Class::Grampus).iter().position(|s| *s == sort).unwrap();
    assert_eq!(fits.put(at(Fitting::Sonar.sort()), Fitting::Sonar), Ok(None));
    assert_eq!(fits.put(0, Fitting::Sonar), Err(NoFit::WrongSort));
    assert_eq!(fits.put(0, Fitting::PikePlating), Err(NoFit::WrongClass));
    assert_eq!(fits.put(0, Fitting::PlatingI), Ok(None));
    assert_eq!(fits.put(0, Fitting::PlatingII), Ok(Some(Fitting::PlatingI)));
    let guns = at(Fitting::Tubes.sort());
    assert_eq!(fits.put(guns, Fitting::Tubes), Ok(None));
    assert_eq!(fits.put(guns + 1, Fitting::Tubes), Err(NoFit::Already));
    assert_eq!(fits.check(), Ok(()));
    // Every fitting has a slot on some craft, and every slot something to go in it.
    for class in [Class::Tender, Class::Jetski, Class::Pike, Class::Grampus, Class::Marlin] {
        for (slot, sort) in slots(class).iter().enumerate() {
            let bare = Fits::bare(class);
            let any = Fitting::ALL.iter().any(|fitting| bare.may(slot, *fitting).is_ok());
            assert!(any, "nothing fits the {} slot of a {class:?}", sort.title());
        }
    }
}

#[test]
fn what_is_fitted_changes_the_numbers_and_taking_it_off_changes_them_back() {
    let effects = Effects::from([
        (Fitting::TwinScrews, Effect { speed_by: 1.5, uses_by: 2.0, ..Effect::default() }),
        (Fitting::Hold, Effect { hold: 20, ..Effect::default() }),
    ]);
    let mut fits = Fits::bare(Class::Grampus);
    assert_eq!(fits.stats(&STATS, &effects), STATS);
    let at = |sort| slots(Class::Grampus).iter().position(|s| *s == sort).unwrap();
    let (engine, store) = (at(Fitting::TwinScrews.sort()), at(Fitting::Hold.sort()));
    fits.put(engine, Fitting::TwinScrews).unwrap();
    fits.put(store, Fitting::Hold).unwrap();
    fits.put(store + 1, Fitting::Hold).unwrap();
    let stats = fits.stats(&STATS, &effects);
    assert_eq!((stats.speed, stats.uses, stats.hold), (90.0, 8.0, 80));
    fits.take(engine);
    assert_eq!(fits.stats(&STATS, &effects).speed, 60.0);
}

/// A hull with holes and its self-repair for so many steps, at a depth: where it closed
/// them, by the step.
fn mended(hull: &mut Hull, stats: &Stats, depth: f32, steps: u32) -> Vec<u32> {
    let tuning = &abyss::Tuning::default().vessels;
    (0..steps).filter(|&step| mender::step(hull, depth, (stats, tuning), step).is_some()).collect()
}

#[test]
fn self_repair_closes_one_breach_after_another_and_a_hand_is_far_faster() {
    let tuning = abyss::Tuning::default().vessels;
    let stats = tuning.grampus;
    let mut hull = Hull::whole(&stats, 9);
    hull.breaches = [3, 4, 5].map(|id| Breach { id, room: 1, at: vec3(60.0 + id as f32, 26.0, 8.0), welded: 0 }).to_vec();
    hull.points = 300;
    let closed = mended(&mut hull, &stats, 100.0, 60 * 40);
    assert_eq!(closed.len(), 3);
    let first = closed[0] + 1;
    assert!(first >= tuning.hull.weld * 6, "a hand is six times as fast: {first} steps");
    assert!(first <= 60 * 12, "and it is no wait of minutes: {first} steps");
    assert!(closed[1] - closed[0] >= first - 8, "one at a time: {closed:?}");
    // The points come back when the last is closed, slower than at the console or a dock.
    let left = 60 * 40 - closed[2];
    let gained = (hull.points - 300) as u32;
    assert!(gained > 0 && gained * tuning.hull.patch_every * 2 <= left, "{gained} in {left} steps");
}

#[test]
fn self_repair_leaves_her_power_and_does_nothing_too_deep() {
    let tuning = abyss::Tuning::default().vessels;
    let stats = tuning.grampus;
    let mut hull = Hull::whole(&stats, 9);
    hull.points = 10;
    mended(&mut hull, &stats, 100.0, 60 * 60 * 20);
    let keeps = stats.power * tuning.mender.keeps;
    assert!(hull.points < stats.hull && (hull.power - keeps).abs() < 1.0, "{} power, {} points", hull.power, hull.points);
    assert_eq!(mender::now(&hull, 100.0, &stats, &tuning.mender), Mends::NoPower);
    hull.power = stats.power;
    let was = hull.points;
    mended(&mut hull, &stats, stats.rated + 1.0, 600);
    assert_eq!(hull.points, was, "no plate is mended that is being crushed");
    assert_eq!(mender::now(&hull, stats.rated + 1.0, &stats, &tuning.mender), Mends::TooDeep);
    mended(&mut hull, &stats, 100.0, 600);
    assert_eq!(hull.points, was + 20, "two a second");
    let mut wreck = Hull { points: 0, ..Hull::whole(&stats, 9) };
    mended(&mut wreck, &stats, 100.0, 600);
    assert_eq!(wreck.points, 0, "a wreck is for hands");
    let whole = Hull::whole(&stats, 9);
    assert_eq!(mender::now(&whole, 100.0, &stats, &tuning.mender), Mends::Rests);
}
