//! The rules of supply: the lists are whole, contracts open what they say,
//! orders are paid for, dropped and fetched, goods are made, and gear counts.

use std::collections::BTreeSet;

use abyss::Tuning;
use abyss::base::parts::Part;
use abyss::craft::fit::Fitting;
use abyss::supply::contracts::{CONTRACTS, ContractId, OPEN, TIERS, opened_by};
use abyss::supply::craft::{RECIPES, recipe_of};
use abyss::supply::drops::{Phase, load_of, packed};
use abyss::supply::gear::Slot;
use abyss::supply::goods::{Class, GOODS, Good};
use abyss::supply::stock::Stock;
use abyss::supply::{Asked, Command, Kit, Place, Refusal, Supply, SupplyEvent, SupplyTuning};
use engine::prelude::*;

const ABOARD: Place = Place {
    stores: true,
    uplink: true,
    workshop: true,
    suits: false,
    base: false,
    boat: vec2(500.0, 500.0),
    ..Place::NOWHERE
};

/// A crew of two and what a step needs, with no world round it.
struct Crew {
    supply: Supply,
    kits: [Kit; 2],
    tuning: SupplyTuning,
    rng: Rng,
    ids: Ids,
    tick: u32,
    events: Vec<SupplyEvent>,
}

impl Crew {
    fn new() -> Crew {
        let tuning = Tuning::default().supply;
        Crew {
            supply: Supply::new(&tuning),
            kits: [Kit::default(), Kit::default()],
            tuning,
            rng: Rng::new(1),
            ids: Ids::new(),
            tick: 0,
            events: Vec::new(),
        }
    }

    fn act_at(&mut self, by: usize, place: &Place, command: Command) -> Result<(), Refusal> {
        let mut asked = Asked {
            tick: self.tick,
            rng: &mut self.rng,
            ids: &mut self.ids,
            tuning: &self.tuning,
            events: &mut self.events,
        };
        let done = self.supply.act(by as u32, &command, &mut self.kits[by], place, &mut asked, &|_, _| true);
        self.check();
        done
    }

    fn act(&mut self, command: Command) -> Result<(), Refusal> {
        self.act_at(0, &ABOARD, command)
    }

    fn steps(&mut self, count: u32, boats: &[Vec2]) {
        for _ in 0..count {
            self.tick += 1;
            self.supply.step(self.tick, boats, &self.tuning, &mut self.events);
            self.check();
        }
    }

    fn check(&self) {
        let kits = [&self.kits[0], &self.kits[1]];
        if let Err(problem) = self.supply.check(&kits, self.tick, &self.tuning) {
            panic!("step {}: {problem}", self.tick);
        }
    }

    fn meet(&mut self, ids: &[ContractId]) {
        for id in ids {
            for &(good, count) in id.contract().wants {
                self.supply.stores.add(good, count);
            }
            assert_eq!(self.act(Command::Send(*id)), Ok(()), "{id:?}");
            assert!(self.supply.contracts.is_met(*id));
        }
    }
}

// The lists.

#[test]
fn every_list_is_in_the_order_of_its_names() {
    for (place, about) in GOODS.iter().enumerate() {
        assert_eq!(about.good as usize, place, "{:?}", about.good);
        assert!(about.title.len() <= 15, "{} is too long for a row", about.title);
        assert!(about.note.len() <= 44, "{}: the note is too long", about.title);
    }
    for (place, contract) in CONTRACTS.iter().enumerate() {
        assert_eq!(contract.id as usize, place, "{:?}", contract.id);
        assert!(contract.note.len() <= 44, "{}: the note is too long", contract.title);
    }
    assert_eq!(GOODS.len(), Good::WalkerPlating as usize + 1);
}

#[test]
fn every_good_can_be_had_and_is_opened_once() {
    for good in Good::all() {
        let opens = CONTRACTS.iter().filter(|c| c.opens.contains(&good)).count();
        let open = OPEN.contains(&good);
        if good.class() == Class::Raw {
            // Gathered from the start; a contract may open orders of it as well.
            assert_eq!(opens, usize::from(good.about().price > 0), "{good:?} is sold and never opened, or opened and never sold");
            assert!(!open && recipe_of(good).is_none());
            continue;
        }
        assert_eq!(opens + usize::from(open), 1, "{good:?} is opened {opens} times");
        // A maw leaves its heart: neither sold nor made.
        let left = good == Good::Bait;
        assert!(left || good.about().price > 0 || recipe_of(good).is_some(), "{good:?} cannot be had");
    }
}

#[test]
fn no_contract_wants_what_its_own_tier_cannot_give_yet() {
    // A part it wants, and every part that part is made of, is open from the
    // start or by a contract of the same tier or one before, and no two
    // contracts wait on each other.
    fn depends(id: ContractId, seen: &mut Vec<ContractId>) {
        assert!(!seen.contains(&id), "{seen:?} wait on each other");
        seen.push(id);
        let mut goods: Vec<Good> = id.contract().wants.iter().map(|(good, _)| *good).collect();
        while let Some(good) = goods.pop() {
            if let Some(recipe) = recipe_of(good) {
                goods.extend(recipe.from.iter().map(|(good, _)| *good));
            }
            // What is gathered waits on no contract, whatever opens its orders.
            if let Some(by) = opened_by(good).filter(|_| good.class() != Class::Raw) {
                assert!(by.contract().tier <= id.contract().tier, "{id:?} wants {good:?}");
                depends(by, seen);
            }
        }
        seen.pop();
    }
    for id in ContractId::all() {
        depends(id, &mut Vec::new());
    }
    let last = CONTRACTS.last().map(|contract| contract.tier);
    assert_eq!(last, Some(TIERS.len() as u32));
}

#[test]
fn making_is_never_a_loss_and_never_a_way_to_print_credits() {
    for recipe in RECIPES {
        let from: u32 = recipe.from.iter().map(|(good, n)| good.about().worth * n).sum();
        let gives = recipe.makes.about().worth * recipe.count;
        let bought: u32 = (recipe.from.iter()).map(|(good, n)| good.about().price * n).sum();
        let price = recipe.makes.about().price * recipe.count;
        if recipe.makes.class() == Class::Part {
            assert!(gives >= from, "{:?} sells for {gives}, from {from}", recipe.makes);
        }
        let whole = recipe.from.iter().all(|(good, _)| good.about().price > 0);
        assert!(!whole || bought >= gives, "{:?}: bought for {bought}, sold for {gives}", recipe.makes);
        assert!(price == 0 || price > gives, "{:?} is sold back at a profit", recipe.makes);
        let places: u32 = recipe.from.iter().map(|(good, n)| good.bulk() * n).sum();
        if recipe.by_hand {
            assert!(places >= recipe.makes.bulk() * recipe.count, "{:?}", recipe.makes);
        }
        let names: BTreeSet<Good> = recipe.from.iter().map(|(good, _)| *good).collect();
        assert_eq!(names.len(), recipe.from.len(), "{:?} names a good twice", recipe.makes);
    }
}

/// The fewest credits a good can be had for from orbit, bought or made from
/// what is bought: None where something of it has to be gathered.
fn cost_from_orbit(good: Good) -> Option<f32> {
    let price = Some(good.about().price).filter(|price| *price > 0).map(|price| price as f32);
    let made = recipe_of(good).and_then(|recipe| {
        let parts = recipe.from.iter().map(|&(part, n)| Some(cost_from_orbit(part)? * n as f32));
        Some(parts.sum::<Option<f32>>()? / recipe.count as f32)
    });
    match (price, made) {
        (Some(price), Some(made)) => Some(price.min(made)),
        (price, made) => price.or(made),
    }
}

#[test]
fn nothing_made_from_scrap_out_of_orbit_sells_for_more_than_it_cost() {
    assert_eq!(cost_from_orbit(Good::Scrap), Some(5.0));
    assert_eq!(cost_from_orbit(Good::Garnet), None);
    for good in Good::all() {
        if let Some(cost) = cost_from_orbit(good) {
            assert!(good.about().worth as f32 <= cost, "{good:?} costs {cost} and sells for {}", good.about().worth);
        }
    }
}

#[test]
fn both_new_ores_go_into_more_than_one_thing() {
    for ore in [Good::Garnet, Good::Jade] {
        let uses = RECIPES.iter().filter(|recipe| recipe.from.iter().any(|(good, _)| *good == ore)).count();
        assert!(uses >= 2, "{ore:?} goes into {uses}");
        // Each is a way to what is sold already, so no crew needs it to go on.
        // What a suit bay fits is the one thing beside that they are for.
        let sold = |good: Good| good.about().price > 0 || good.class() == Class::Attachment;
        assert!(RECIPES.iter().filter(|r| r.from.iter().any(|(good, _)| *good == ore)).all(|r| sold(r.makes)));
        assert!(CONTRACTS.iter().all(|c| c.wants.iter().all(|(good, _)| *good != ore)));
    }
}

#[test]
fn every_fitting_and_every_part_of_a_base_is_a_good_of_its_own() {
    for good in Good::all() {
        assert_eq!(good.fitting().is_some(), good.class() == Class::Fitting, "{good:?}");
        assert_eq!(good.base_part().is_some(), good.class() == Class::Base, "{good:?}");
    }
    for fitting in Fitting::ALL {
        let good = Good::of_fitting(fitting).expect("it is sold");
        assert_eq!(good.fitting(), Some(fitting));
    }
    for part in Part::ALL {
        let good = Good::of_part(part).expect("it is sold");
        assert_eq!(good.base_part(), Some(part));
    }
}

// Contracts.

#[test]
fn a_contract_takes_goods_a_part_at_a_time_and_pays_and_opens_when_met() {
    let mut crew = Crew::new();
    assert_eq!(crew.act(Command::Send(ContractId::FirstClaim)), Err(Refusal::Goods));
    crew.supply.stores.add(Good::Copper, 9);
    assert_eq!(crew.act(Command::Send(ContractId::FirstClaim)), Ok(()));
    // Only what it wants goes.
    assert_eq!(crew.supply.stores.count(Good::Copper), 3);
    assert_eq!(crew.supply.contracts.owed(ContractId::FirstClaim), [(Good::Scrap, 6)]);
    assert!(!crew.supply.sells(Good::SteelTank));
    crew.supply.stores.add(Good::Scrap, 6);
    assert_eq!(crew.act(Command::Send(ContractId::FirstClaim)), Ok(()));
    assert_eq!(crew.supply.credits, ContractId::FirstClaim.contract().pays);
    assert!(crew.supply.sells(Good::SteelTank));
    assert_eq!(crew.act(Command::Send(ContractId::FirstClaim)), Err(Refusal::NotOpen));
}

#[test]
fn a_tier_opens_when_every_contract_of_the_last_is_met() {
    let mut crew = Crew::new();
    assert_eq!(crew.act(Command::Send(ContractId::SeaLegs)), Err(Refusal::NotOpen));
    crew.meet(&[ContractId::Footing, ContractId::FirstClaim]);
    assert_eq!(crew.supply.contracts.tier(), 1);
    crew.meet(&[ContractId::WorkingKit]);
    assert_eq!(crew.supply.contracts.tier(), 2);
    assert!(crew.events.contains(&SupplyEvent::TierOpened { tier: 2 }));
}

#[test]
fn every_contract_can_be_met_in_order() {
    let mut crew = Crew::new();
    crew.meet(&ContractId::all().collect::<Vec<_>>());
    assert!(Good::all().all(|good| good.class() == Class::Raw || crew.supply.contracts.opened(good)));
}

// Orders and drops.

#[test]
fn an_order_is_paid_for_falls_splashes_and_a_diver_fetches_it() {
    let mut crew = Crew::new();
    crew.supply.credits = 200;
    let order = Stock::of(&[(Good::Medgel, 2), (Good::Fins, 1)]);
    assert_eq!(crew.act(Command::Order(order.clone())), Ok(()));
    let cost = 2 * Good::Medgel.about().price + Good::Fins.about().price + crew.tuning.drop.fee;
    assert_eq!(crew.supply.credits, 200 - cost);
    let drop = crew.supply.drops[0].clone();
    let far = (drop.at - ABOARD.boat).length();
    assert!(far >= crew.tuning.drop.near && far <= crew.tuning.drop.far + 60.0, "{far} off");
    // Never seen before its time, then always lower, then on the water.
    let mut last = f32::MAX;
    let mut phases = Vec::new();
    while crew.tick < drop.lands + 90 {
        crew.steps(1, &[]);
        let phase = drop.phase(crew.tick, &crew.tuning.drop);
        if phases.last() != Some(&phase) {
            phases.push(phase);
        }
        let pos = drop.pos(crew.tick, &crew.tuning.drop);
        assert_eq!(pos.is_none(), phase == Phase::Waiting);
        if let Some(pos) = pos.filter(|_| phase != Phase::Down) {
            assert!(pos.z <= last && pos.z >= -1.0, "at {} after {last}", pos.z);
            last = pos.z;
        }
    }
    assert_eq!(phases, [Phase::Waiting, Phase::Falling, Phase::Gliding, Phase::Down]);
    // A diver away from it gets nothing; beside it, all of it.
    let (at, tick) = (drop.at.at_height(-4.0), crew.tick);
    let away = at + vec3(80.0, 0.0, 0.0);
    let (supply, kit) = (&mut crew.supply, &mut crew.kits[1]);
    let open = supply.open_pod(1, away, kit, tick, &crew.tuning, &mut crew.events);
    assert_eq!(open, Err(Refusal::Nothing));
    let open = supply.open_pod(1, at, kit, tick, &crew.tuning, &mut crew.events);
    assert_eq!(open, Ok(()));
    assert_eq!(kit.pack, order);
    assert!(supply.drops.is_empty());
    crew.check();
}

#[test]
fn the_boat_hauls_in_a_pod_it_lies_beside_and_what_no_diver_can_carry_comes_so() {
    let mut crew = Crew::new();
    crew.meet(&[ContractId::Footing]);
    crew.supply.credits = 1000;
    assert_eq!(crew.act(Command::Order(Stock::of(&[(Good::Room, 1)]))), Ok(()));
    let drop = crew.supply.drops[0].clone();
    crew.steps(drop.lands + 1, &[ABOARD.boat]);
    let (tick, at) = (crew.tick, drop.at.at_height(0.0));
    // With no line on it, only from beside it.
    let mut near = crew.supply.clone();
    for step in 1..=crew.tuning.drop.haul {
        near.step(tick + step, &[drop.at + vec2(50.0, 0.0)], &crew.tuning, &mut Vec::new());
        crew.supply.step(tick + step, &[drop.at + vec2(200.0, 0.0)], &crew.tuning, &mut Vec::new());
    }
    assert_eq!((near.stores.count(Good::Room), near.drops.len()), (1, 0));
    assert_eq!((crew.supply.stores.count(Good::Room), crew.supply.drops.len()), (0, 1));
    // A diver puts a line on it, and it comes in from where the boat lies.
    let mut open = || crew.supply.open_pod(0, at, &mut crew.kits[0], tick, &crew.tuning, &mut crew.events);
    assert_eq!(open(), Ok(()));
    assert_eq!(open(), Err(Refusal::TooBig));
    crew.steps(crew.tuning.drop.haul + 1, &[drop.at + vec2(200.0, 0.0)]);
    assert_eq!(crew.supply.stores.count(Good::Room), 1);
    assert!(crew.supply.drops.is_empty());
}

#[test]
fn a_vessel_comes_in_a_cradle_and_floats_free() {
    let mut crew = Crew::new();
    crew.meet(&[ContractId::Footing, ContractId::FirstClaim, ContractId::WorkingKit, ContractId::SeaLegs]);
    crew.supply.credits = 5000;
    let order = Stock::of(&[(Good::Pike, 1), (Good::Torpedo, 4)]);
    assert_eq!(crew.act(Command::Order(order)), Ok(()));
    assert_eq!(crew.supply.drops.len(), 2);
    crew.steps(3000, &[]);
    let arrived: Vec<_> = (crew.events.iter())
        .filter(|event| matches!(event, SupplyEvent::Arrived { good: Good::Pike, .. }))
        .collect();
    assert_eq!(arrived.len(), 1);
    // The cradle is gone, and the pod waits.
    assert_eq!(crew.supply.drops.len(), 1);
}

#[test]
fn two_players_order_in_one_step_from_one_purse() {
    let mut crew = Crew::new();
    // The first pair, or a copy of it and a flare's pod, but not all three.
    crew.supply.credits = 114;
    let order = Command::Order(Stock::of(&[(Good::Fins, 1)]));
    assert_eq!(crew.act_at(0, &ABOARD, order.clone()), Ok(()));
    assert_eq!(crew.act_at(1, &ABOARD, order), Err(Refusal::Credits));
    assert_eq!(crew.act_at(1, &ABOARD, Command::Order(Stock::of(&[(Good::Flare, 1)]))), Ok(()));
    let (a, b) = (&crew.supply.drops[0], &crew.supply.drops[1]);
    assert_eq!((a.by, b.by), (0, 1));
    assert!((a.at - b.at).length() >= 40.0, "they land on each other");
}

#[test]
fn nothing_lands_where_the_water_is_not_clear_and_the_order_is_not_paid_for() {
    let mut crew = Crew::new();
    crew.meet(&ContractId::all().take(9).collect::<Vec<_>>());
    crew.supply.credits = 9000;
    let mut order = |supply: &mut Supply, good: Good, open: &dyn Fn(Vec2, f32) -> bool| {
        let mut asked = Asked {
            tick: 1,
            rng: &mut crew.rng,
            ids: &mut crew.ids,
            tuning: &crew.tuning,
            events: &mut crew.events,
        };
        let command = Command::Order(Stock::of(&[(good, 1)]));
        supply.act(0, &command, &mut crew.kits[0], &ABOARD, &mut asked, &|at, round| open(at, round))
    };
    // Room for a pod and for a Pike, and none for a Grampus.
    let narrow = |_: Vec2, round: f32| round < 60.0;
    assert_eq!(order(&mut crew.supply, Good::Grampus, &narrow), Err(Refusal::NoRoom));
    assert_eq!(crew.supply.credits, 9000);
    assert_eq!(order(&mut crew.supply, Good::Pike, &narrow), Ok(()));
    // Only the water east of the boat is clear.
    let east = |at: Vec2, _: f32| at.x > ABOARD.boat.x + 30.0;
    for _ in 0..8 {
        assert_eq!(order(&mut crew.supply, Good::Fins, &east), Ok(()));
    }
    assert!(crew.supply.drops[1..].iter().all(|drop| drop.at.x > ABOARD.boat.x + 30.0));
}

#[test]
fn an_order_away_from_the_boat_or_unpaid_changes_nothing() {
    let mut crew = Crew::new();
    let before = crew.supply.clone();
    let fins = Stock::of(&[(Good::Fins, 1)]);
    assert_eq!(crew.act_at(0, &Place::default(), Command::Order(fins.clone())), Err(Refusal::NotHere));
    assert_eq!(crew.act(Command::Order(fins)), Err(Refusal::Credits));
    assert_eq!(crew.act(Command::Order(Stock::new())), Err(Refusal::Nothing));
    assert_eq!(crew.act(Command::Order(Stock::of(&[(Good::Pike, 1)]))), Err(Refusal::NotOpen));
    assert_eq!(crew.act(Command::Order(Stock::of(&[(Good::Copper, 1)]))), Err(Refusal::NotSold));
    assert_eq!(crew.act(Command::Order(Stock::of(&[(Good::Scrap, 1)]))), Err(Refusal::NotOpen));
    assert_eq!(crew.supply, before);
}

#[test]
fn a_refitted_fleet_orders_scrap_by_the_pod() {
    let mut crew = Crew::new();
    crew.supply.credits = 500;
    let scrap = Stock::of(&[(Good::Scrap, 16)]);
    assert_eq!(crew.act(Command::Order(scrap.clone())), Err(Refusal::NotOpen));
    crew.supply.contracts.met.insert(ContractId::FleetRefit);
    assert_eq!(crew.act(Command::Order(scrap)), Ok(()));
    assert_eq!(crew.supply.credits, 500 - 16 * 5 - 20, "one pod holds sixteen");
}

#[test]
fn a_pod_is_never_over_its_load_and_nothing_is_lost_in_packing() {
    let order = Stock::of(&[
        (Good::Medgel, 9),
        (Good::Torpedo, 11),
        (Good::Room, 3),
        (Good::Tube, 5),
        (Good::Pike, 2),
    ]);
    let (pods, vessels) = packed(&order, 16);
    let mut all = Stock::of(&vessels.iter().map(|good| (*good, 1)).collect::<Vec<_>>());
    for pod in &pods {
        let load: u32 = pod.lines().map(|(good, n)| load_of(good) * n).sum();
        assert!((1..=16).contains(&load), "a pod of {load}");
        for (good, count) in pod.lines() {
            all.add(good, count);
        }
    }
    assert_eq!(all, order);
}

// Making.

#[test]
fn a_making_takes_its_parts_makes_the_short_ones_and_ends_in_the_stores() {
    let mut crew = Crew::new();
    crew.supply.stores = Stock::of(&[(Good::Scrap, 2), (Good::Kelp, 1), (Good::Weave, 1)]);
    // Fins are a weave and a plate: the weave is there, the plate is made.
    assert_eq!(crew.act(Command::Make(Good::Fins)), Ok(()));
    assert_eq!(crew.supply.stores, Stock::of(&[(Good::Kelp, 1)]));
    assert_eq!(crew.act(Command::Make(Good::Fins)), Err(Refusal::Goods));
    let steps = crew.supply.jobs[0].steps;
    let plate = recipe_of(Good::Plate).unwrap().steps;
    assert_eq!(steps, plate + recipe_of(Good::Fins).unwrap().steps);
    crew.steps(steps, &[]);
    assert_eq!(crew.supply.stores.count(Good::Fins), 1);
    assert!(crew.supply.jobs.is_empty());
}

#[test]
fn one_diver_s_makings_go_in_turn_and_two_divers_work_at_once() {
    let mut crew = Crew::new();
    crew.supply.stores.add(Good::Scrap, 8);
    let plate = recipe_of(Good::Plate).unwrap().steps;
    for by in [0, 0, 1] {
        assert_eq!(crew.act_at(by, &ABOARD, Command::Make(Good::Plate)), Ok(()));
    }
    crew.steps(plate, &[]);
    assert_eq!(crew.supply.stores.count(Good::Plate), 2);
    crew.steps(plate, &[]);
    assert_eq!(crew.supply.stores.count(Good::Plate), 3);
}

#[test]
fn a_few_things_are_made_by_hand_from_the_pack() {
    let mut crew = Crew::new();
    let away = Place::default();
    crew.kits[0].pack.add(Good::Kelp, 4);
    assert_eq!(crew.act_at(0, &away, Command::Make(Good::Medgel)), Ok(()));
    assert_eq!(crew.kits[0].pack, Stock::of(&[(Good::Kelp, 1), (Good::Medgel, 1)]));
    assert_eq!(crew.act_at(0, &away, Command::Make(Good::Plate)), Err(Refusal::NotHere));
}

// Gear and packs.

#[test]
fn each_level_of_gear_is_better_than_the_last() {
    let tuning = Tuning::default().supply;
    let mut kit = Kit::default();
    let mut last = kit.stats(&tuning);
    for level in 0..4 {
        for slot in Slot::ALL {
            if let Some(good) = slot.gear().get(level) {
                assert_eq!(Slot::of(*good), Some(slot));
                kit.worn.wear(*good);
                assert_eq!(kit.worn.level(slot), level + 1);
            }
        }
        let now = kit.stats(&tuning);
        assert!(now.air > last.air && now.depth > last.depth && now.armor > last.armor);
        assert!(now.speed >= last.speed && now.pack >= last.pack && now.cut >= last.cut);
        last = now;
    }
}

#[test]
fn the_cold_and_the_deep_wear_on_a_diver_and_a_better_suit_stops_both() {
    let tuning = Tuning::default().supply;
    let mut kit = Kit::default();
    let shallow = kit.stats(&tuning).strain(60.0, &tuning.gear);
    assert_eq!((shallow.air, shallow.crush), (1.0, 0.0));
    let deep = kit.stats(&tuning).strain(560.0, &tuning.gear);
    assert!(deep.air > 2.0 && deep.crush > 1.0);
    kit.worn.wear(Good::ThermalSuit);
    let warm = kit.stats(&tuning).strain(560.0, &tuning.gear);
    assert!(warm.air < 1.1 && warm.crush == 0.0);
}

#[test]
fn gear_goes_on_from_the_stores_and_what_it_replaces_goes_back() {
    let mut crew = Crew::new();
    crew.supply.stores.add(Good::SteelTank, 1);
    crew.supply.stores.add(Good::TwinTank, 1);
    assert_eq!(crew.act(Command::Wear(Good::SteelTank)), Ok(()));
    assert_eq!(crew.act(Command::Wear(Good::TwinTank)), Ok(()));
    assert_eq!(crew.supply.stores, Stock::of(&[(Good::SteelTank, 1)]));
    assert_eq!(crew.kits[0].worn.at(Slot::Tank), Some(Good::TwinTank));
    assert_eq!(crew.act(Command::Wear(Good::TwinTank)), Err(Refusal::Nothing));
    assert_eq!(crew.act(Command::Wear(Good::Plate)), Err(Refusal::Nothing));
}

#[test]
fn straps_do_not_come_off_a_pack_that_is_too_full_for_it() {
    let mut crew = Crew::new();
    crew.supply.stores.add(Good::Satchel, 1);
    crew.supply.stores.add(Good::Flare, 30);
    assert_eq!(crew.act(Command::Wear(Good::Satchel)), Ok(()));
    assert_eq!(crew.act(Command::Take(Good::Flare, 30)), Ok(()));
    assert_eq!(crew.kits[0].pack.count(Good::Flare), 24);
    assert_eq!(crew.act(Command::Take(Good::Flare, 1)), Err(Refusal::PackFull));
    assert_eq!(crew.act(Command::TakeOff(Slot::Straps)), Err(Refusal::PackFull));
    assert_eq!(crew.act(Command::Stow(Good::Flare, 9)), Ok(()));
    assert_eq!(crew.act(Command::TakeOff(Slot::Straps)), Ok(()));
}

#[test]
fn coming_aboard_stows_ore_and_parts_and_leaves_what_a_diver_uses() {
    let mut crew = Crew::new();
    crew.kits[0].pack = Stock::of(&[(Good::Copper, 3), (Good::Plate, 1), (Good::Medgel, 2)]);
    let (supply, kit) = (&mut crew.supply, &mut crew.kits[0]);
    supply.stow(0, kit, &mut crew.events);
    assert_eq!(kit.pack, Stock::of(&[(Good::Medgel, 2)]));
    assert_eq!(supply.stores, Stock::of(&[(Good::Copper, 3), (Good::Plate, 1)]));
    assert_eq!(crew.events, [SupplyEvent::Stowed { by: 0, pieces: 4 }]);
}

#[test]
fn the_state_reads_back_as_it_was_written() {
    let mut crew = Crew::new();
    crew.meet(&[ContractId::FirstClaim]);
    crew.supply.stores.add(Good::Scrap, 5);
    crew.act(Command::Send(ContractId::WorkingKit)).unwrap_err();
    crew.act(Command::Make(Good::Plate)).unwrap();
    crew.act(Command::Order(Stock::of(&[(Good::SteelTank, 1)]))).unwrap();
    crew.kits[0].worn.wear(Good::Fins);
    let text = serde_json::to_string(&(&crew.supply, &crew.kits)).unwrap();
    let back: (Supply, [Kit; 2]) = serde_json::from_str(&text).unwrap();
    assert_eq!(back, (crew.supply, crew.kits));
}

#[test]
fn a_drop_shows_from_the_sky_to_the_water_and_not_before() {
    let mut crew = Crew::new();
    crew.meet(&ContractId::all().take(9).collect::<Vec<_>>());
    crew.supply.credits = 90_000;
    let order = Stock::of(&[(Good::Fins, 1), (Good::Pike, 1), (Good::Grampus, 1)]);
    assert_eq!(crew.act(Command::Order(order)), Ok(()));
    let drops = crew.supply.drops.clone();
    let last = drops.iter().map(|drop| drop.lands).max().unwrap();
    while crew.tick < last + 10 {
        crew.steps(10, &[]);
        let mut list = DrawList::new();
        let eye = ABOARD.boat.at_height(20.0);
        abyss::supply::show::draw(&mut list, &crew.supply, &[eye], eye, 900.0, crew.tick, &crew.tuning.drop);
        for drop in &drops {
            let shown = list.tagged("drop").any(|command| command.tag.is_some_and(|tag| tag.id == drop.id));
            assert_eq!(shown, crew.tick >= drop.seen, "drop {} at step {}", drop.id, crew.tick);
        }
    }
}

#[test]
fn a_contract_says_what_is_to_be_found_and_one_press_makes_its_parts() {
    let mut crew = Crew::new();
    let id = ContractId::WorkingKit;
    let none = Stock::new();
    let needs = crew.supply.needs(id, &none);
    assert_eq!(needs.gather, [(Good::Scrap, 6), (Good::Copper, 6), (Good::Silica, 4)]);
    assert_eq!(needs.make, [(Good::Plate, 3), (Good::Wire, 3), (Good::Glass, 2)]);
    assert_eq!(crew.supply.share(id), 0.0);
    assert_eq!(crew.act(Command::MakeFor(id)), Err(Refusal::Goods));
    // What a diver carries counts, and a part that is there wants no ore.
    crew.supply.stores.add(Good::Plate, 1);
    crew.supply.stores.add(Good::Scrap, 4);
    crew.supply.stores.add(Good::Copper, 6);
    let pack = Stock::of(&[(Good::Silica, 3)]);
    assert_eq!(crew.supply.needs(id, &pack).gather, [(Good::Silica, 1)]);
    // As far as the goods go, and nothing twice.
    assert_eq!(crew.act(Command::MakeFor(id)), Ok(()));
    assert_eq!(crew.supply.needs(id, &none).making, 5);
    assert_eq!(crew.supply.needs(id, &none).make, [(Good::Glass, 2)]);
    assert_eq!(crew.act(Command::MakeFor(id)), Err(Refusal::Goods));
    crew.supply.stores.add(Good::Silica, 4);
    assert_eq!(crew.act(Command::MakeFor(id)), Ok(()));
    crew.steps(600, &[]);
    assert!(crew.supply.needs(id, &none).gather.is_empty() && crew.supply.jobs.is_empty());
    assert_eq!(crew.supply.share(id), 1.0);
    // Alloy is made of plate and cobalt, and plate of scrap: down to the ore.
    let deep = crew.supply.needs(ContractId::VentWorks, &none).gather;
    assert!(deep.contains(&(Good::Cobalt, 16)) && deep.iter().any(|(good, _)| *good == Good::Scrap), "{deep:?}");
}

#[test]
fn one_press_makes_what_can_be_made_though_another_part_is_not_open_yet() {
    let mut crew = Crew::new();
    let ids: Vec<ContractId> = ContractId::all().take(6).collect();
    crew.meet(&ids);
    // Alloy is what the survey opens; the cells of a refit wait for nothing.
    let id = ContractId::FleetRefit;
    assert!(!crew.supply.contracts.opened(Good::Alloy) && crew.supply.contracts.is_open(id));
    crew.supply.stores.add(Good::Biogel, 30);
    crew.supply.stores.add(Good::Copper, 60);
    crew.supply.stores.add(Good::Scrap, 60);
    crew.supply.stores.add(Good::Silica, 60);
    assert_eq!(crew.act(Command::MakeFor(id)), Ok(()));
    assert!(crew.supply.jobs.iter().any(|job| job.good == Good::Cell), "{:?}", crew.supply.jobs);
}

#[test]
fn gear_for_a_mate_goes_to_the_stores_as_a_diver_comes_aboard() {
    let mut crew = Crew::new();
    let kit = &mut crew.kits[0];
    kit.pack = Stock::of(&[(Good::SteelTank, 3), (Good::Medgel, 2), (Good::Copper, 1)]);
    crew.supply.stow(0, kit, &mut crew.events);
    // One tank to put on stays, and what they carry to use.
    assert_eq!(kit.pack, Stock::of(&[(Good::SteelTank, 1), (Good::Medgel, 2)]));
    assert_eq!(crew.supply.stores.count(Good::SteelTank), 2);
    assert_eq!(crew.act(Command::Wear(Good::SteelTank)), Ok(()));
    let kit = &mut crew.kits[0];
    kit.pack.add(Good::SteelTank, 1);
    crew.supply.stow(0, kit, &mut crew.events);
    assert_eq!(kit.pack, Stock::of(&[(Good::Medgel, 2)]), "no better than what they wear");
    assert_eq!(crew.act_at(1, &ABOARD, Command::Wear(Good::SteelTank)), Ok(()));
}
