//! A diver's weapons and what a kill leaves.

use abyss::life::{Kind, Life, Mood};
use abyss::supply::goods::Good;
use abyss::supply::hands::{Fight, Hands, Stroke};
use abyss::supply::stock::Stock;
use abyss::supply::{Kit, SupplyEvent};
use abyss::{Tuning, World};
use engine::prelude::*;

/// Open water, off the floor.
fn open_water() -> Vec3 {
    World::dock_point() + vec3(0.0, -140.0, 25.0)
}

struct Sea {
    life: Life,
    hands: Hands,
    tuning: Tuning,
    ids: Ids,
    tick: u32,
    events: Vec<SupplyEvent>,
}

impl Sea {
    fn new() -> Sea {
        let tuning = Tuning::default();
        let (mut rng, mut ids) = (Rng::new(1), Ids::new());
        let mut life = Life::stocked(&mut rng, &mut ids, &tuning.life, open_water());
        life.creatures.clear();
        Sea {
            life,
            hands: Hands::default(),
            tuning,
            ids,
            tick: 0,
            events: Vec::new(),
        }
    }

    /// A creature of a kind so far north of the diver, and so far aside.
    fn put(&mut self, kind: Kind, north: f32, east: f32) -> u32 {
        let at = open_water() + vec3(east, -north, 0.0);
        self.life.loose(&mut self.ids, &self.tuning.life, kind, at)
    }

    fn with(&mut self, act: impl FnOnce(&mut Hands, &mut Fight)) {
        let mut fight = Fight {
            life: &mut self.life,
            breeds: &self.tuning.life,
            tuning: &self.tuning.supply.hands,
            ids: &mut self.ids,
            tick: self.tick,
            events: &mut self.events,
        };
        act(&mut self.hands, &mut fight);
        self.hands.check().unwrap();
    }

    fn strike(&mut self, weapon: Option<Good>) {
        let stroke = Stroke {
            by: 2,
            from: open_water(),
            way: vec3(0.0, -1.0, 0.0),
            weapon,
        };
        self.with(|hands, fight| hands.strike(&stroke, fight));
    }

    fn steps(&mut self, count: u32) {
        for _ in 0..count {
            self.tick += 1;
            self.with(|hands, fight| hands.step(fight));
        }
    }

    fn hp(&self, id: u32) -> Option<i32> {
        self.life.creatures.iter().find(|c| c.id == id).map(|c| c.hp)
    }
}

#[test]
fn the_knife_reaches_what_is_close_ahead_and_nothing_else() {
    let mut sea = Sea::new();
    let near = sea.put(Kind::Lancer, 18.0, 0.0);
    let far = sea.put(Kind::Lancer, 90.0, 0.0);
    let behind = sea.put(Kind::Lancer, -26.0, 0.0);
    let whole = sea.tuning.life.lancer.hp;
    sea.strike(None);
    assert_eq!(sea.hp(near), Some(whole - 1));
    assert_eq!((sea.hp(far), sea.hp(behind)), (Some(whole), Some(whole)));
    assert!(sea.events.contains(&SupplyEvent::Struck { by: 2, creature: near, hp: whole - 1 }));
}

#[test]
fn a_bolt_flies_to_the_first_thing_on_its_way() {
    let mut sea = Sea::new();
    let first = sea.put(Kind::Lancer, 80.0, 0.0);
    let second = sea.put(Kind::Lancer, 120.0, 0.0);
    let whole = sea.tuning.life.lancer.hp;
    sea.strike(Some(Good::BoltGun));
    assert_eq!(sea.hp(first), Some(whole));
    sea.steps(40);
    assert_eq!((sea.hp(first), sea.hp(second)), (Some(whole - 1), Some(whole)));
    assert!(sea.hands.bolts.is_empty());
}

#[test]
fn a_bolt_that_meets_nothing_ends_with_its_reach() {
    let mut sea = Sea::new();
    sea.strike(Some(Good::BoltGun));
    sea.steps(90);
    assert!(sea.hands.bolts.is_empty() && sea.hands.flashes.is_empty());
}

#[test]
fn the_lance_stuns_and_the_spear_goes_through_all_on_its_line() {
    let mut sea = Sea::new();
    let maw = sea.put(Kind::Maw, 40.0, 0.0);
    sea.strike(Some(Good::ShockLance));
    let stun = sea.tuning.supply.hands.lance.stun;
    assert_eq!(sea.life.creatures[0].mood, Mood::Recoil { steps: stun });
    let behind = sea.put(Kind::Snapper, 90.0, 2.0);
    let aside = sea.put(Kind::Snapper, 90.0, 40.0);
    let before = sea.hp(maw).unwrap();
    sea.strike(Some(Good::RailSpear));
    assert_eq!(sea.hp(maw), Some(before - sea.tuning.supply.hands.spear.damage));
    assert_eq!(sea.hp(behind), None);
    assert!(sea.hp(aside).is_some());
}

#[test]
fn a_kill_leaves_biogel_that_a_diver_takes_up_by_swimming_to_it() {
    let mut sea = Sea::new();
    sea.put(Kind::Snapper, 15.0, 0.0);
    sea.strike(None);
    sea.strike(None);
    assert!(sea.life.creatures.is_empty());
    assert!(sea.events.iter().any(|e| matches!(e, SupplyEvent::Slain { by: 2, .. })));
    let at = sea.hands.loot[0].at;
    let mut kit = Kit::default();
    let supply = sea.tuning.supply.clone();
    assert!(sea.hands.take_near(at + vec3(60.0, 0.0, 0.0), &mut kit, &supply).is_empty());
    let taken = sea.hands.take_near(at + vec3(6.0, 0.0, 0.0), &mut kit, &supply);
    assert_eq!(taken, [(Good::Biogel, supply.hands.snapper)]);
    assert!(sea.hands.loot.is_empty());
    assert_eq!(kit.notes[0].good, Some(Good::Biogel));
}

#[test]
fn a_lost_pack_waits_on_the_floor_and_a_kill_s_leavings_do_not() {
    let mut sea = Sea::new();
    let goods = Stock::of(&[(Good::Copper, 30)]);
    let at = open_water();
    sea.hands.leave(&mut sea.ids, at, goods, 0, true);
    sea.hands.leave(&mut sea.ids, at, Stock::of(&[(Good::Biogel, 1)]), 0, false);
    sea.hands.leave(&mut sea.ids, at, Stock::new(), 0, true);
    assert_eq!(sea.hands.loot.len(), 2);
    let lasts = sea.tuning.supply.hands.lasts;
    sea.steps(lasts + 1);
    assert_eq!(sea.hands.loot.len(), 1);
    let on = sea.hands.loot[0].at;
    assert!(on.z >= abyss::seabed::floor_height(on.x, on.y));
    // What does not fit stays there.
    let mut kit = Kit::default();
    let supply = sea.tuning.supply.clone();
    sea.hands.take_near(on, &mut kit, &supply);
    assert_eq!(kit.pack.count(Good::Copper), 12);
    assert_eq!(sea.hands.loot[0].goods.count(Good::Copper), 18);
}

#[test]
fn every_weapon_kills_faster_than_the_last() {
    let tuning = Tuning::default().supply.hands;
    let rate = |weapon| {
        let numbers = tuning.of(weapon);
        numbers.damage as f32 / numbers.wait as f32
    };
    let all = [None, Some(Good::BoltGun), Some(Good::RailSpear)].map(rate);
    assert!(all.windows(2).all(|pair| pair[0] < pair[1]), "{all:?}");
}

#[test]
fn a_flare_turns_the_small_hunters_back_and_burns_out() {
    let mut sea = Sea::new();
    let small = sea.put(Kind::Snapper, 40.0, 0.0);
    let great = sea.put(Kind::Maw, 50.0, 0.0);
    sea.life.alert(open_water(), 200.0);
    sea.hands.light(&mut sea.ids, open_water(), 0);
    sea.steps(1);
    let mood = |sea: &Sea, id| sea.life.creatures.iter().find(|c| c.id == id).unwrap().mood;
    assert!(matches!(mood(&sea, small), Mood::Recoil { .. }));
    assert_eq!(mood(&sea, great), Mood::Hunt);
    sea.steps(sea.tuning.supply.hands.flare);
    assert!(sea.hands.flares.is_empty());
}
