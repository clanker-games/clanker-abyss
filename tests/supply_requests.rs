//! The requests: what orbit asks for beside the contracts and after them is
//! within the crew's reach, pays well and is no way to print credits, comes
//! again for ever, and is met and paid for once whoever does it.

use std::collections::BTreeSet;

use abyss::craft::fit::Fitting;
use abyss::craft::{CraftKind, Does, grampus};
use abyss::crew::At;
use abyss::dens::dens;
use abyss::life::Kind;
use abyss::save::Kept;
use abyss::seabed::all_spots;
use abyss::supply::contracts::{CONTRACTS, ContractId, OPEN, opened_by};
use abyss::supply::craft::recipe_of;
use abyss::supply::gauges::current;
use abyss::supply::gear::Slot;
use abyss::supply::goods::{Class, Good};
use abyss::supply::requests::{Open, RANKS, REQUESTS, Request, RequestId, Sort, Wants, haunt};
use abyss::supply::screens::Page;
use abyss::supply::stock::Stock;
use abyss::supply::{Asked, Command, Kit, Place, Refusal, Supply, SupplyEvent, SupplyTuning};
use abyss::{Event, Tuning, World};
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

/// A crew with no world round it.
struct Crew {
    supply: Supply,
    kits: [Kit; 4],
    tuning: SupplyTuning,
    rng: Rng,
    ids: Ids,
    tick: u32,
    events: Vec<SupplyEvent>,
}

impl Crew {
    /// One that has met every contract of the tiers under `tier`; 6 for all.
    fn at_tier(tier: u32) -> Crew {
        let tuning = Tuning::default().supply;
        let mut supply = Supply::new(&tuning);
        supply.contracts.met.extend(met_under(tier));
        Crew {
            supply,
            kits: std::array::from_fn(|_| Kit::default()),
            tuning,
            rng: Rng::new(1),
            ids: Ids::new(),
            tick: 0,
            events: Vec::new(),
        }
    }

    fn act(&mut self, by: usize, place: &Place, command: Command) -> Result<(), Refusal> {
        let mut asked = Asked {
            tick: self.tick,
            rng: &mut self.rng,
            ids: &mut self.ids,
            tuning: &self.tuning,
            events: &mut self.events,
        };
        let done = self.supply.act(by as u32 + 1, &command, &mut self.kits[by], place, &mut asked, &|_, _| true);
        self.check();
        done
    }

    fn steps(&mut self, count: u32) {
        for _ in 0..count {
            self.tick += 1;
            self.supply.step(self.tick, &[], &self.tuning, &mut self.events);
            self.check();
        }
    }

    fn check(&self) {
        let kits: Vec<&Kit> = self.kits.iter().collect();
        if let Err(problem) = self.supply.check(&kits, self.tick, &self.tuning) {
            panic!("step {}: {problem}", self.tick);
        }
    }

    fn open(&self) -> Vec<RequestId> {
        self.supply.requests.open.iter().map(|open| open.id).collect()
    }

    /// Do all that a request wants.
    fn fulfil(&mut self, id: RequestId) {
        match id.request().wants {
            Wants::Goods(goods) => {
                goods.iter().for_each(|&(good, count)| self.supply.stores.add(good, count));
                assert_eq!(self.act(0, &ABOARD, Command::Meet(id)), Ok(()), "{id:?}");
            }
            Wants::Kills(kind, count) => {
                (0..count).for_each(|_| self.supply.requests.slain(kind));
                self.steps(1);
            }
        }
        assert!(!self.supply.requests.is_open(id), "{id:?}");
    }
}

fn met_under(tier: u32) -> impl Iterator<Item = ContractId> {
    CONTRACTS.iter().filter(move |contract| contract.tier < tier).map(|contract| contract.id)
}

fn worth(goods: &[(Good, u32)]) -> f32 {
    goods.iter().map(|&(good, count)| (good.about().worth * count) as f32).sum()
}

// The list.

#[test]
fn every_request_is_in_the_order_of_its_name_and_fits_its_places() {
    for (place, request) in REQUESTS.iter().enumerate() {
        assert_eq!(request.id as usize, place, "{:?}", request.id);
        assert!(request.title.len() <= 13, "{}: too long for the panel", request.title);
        assert!(request.note.len() <= 44, "{}: the note is too long", request.title);
        assert!((request.sort.from()..=5).contains(&request.tier), "{}", request.title);
        assert_eq!(request.prey().is_some(), request.goods().is_empty(), "{}", request.title);
        assert!(request.goods().len() <= 3 && request.gives.len() <= 1, "{}: more than its card holds", request.title);
        assert_eq!(request.gives.is_empty(), request.sort != Sort::Big, "{}", request.title);
        if let Some((kind, count)) = request.prey() {
            assert!(kind.hunts() && count > 0 && haunt(kind) != haunt(Kind::Skate), "{}", request.title);
        }
    }
    assert_eq!(REQUESTS.len(), RequestId::TallTale as usize + 1);
    let titles: BTreeSet<&str> = REQUESTS.iter().map(|request| request.title).collect();
    assert_eq!(titles.len(), REQUESTS.len());
    // Enough of each that the same does not come back at once.
    for tier in 2..=5 {
        for sort in Sort::ALL.into_iter().filter(|sort| sort.from() <= tier) {
            let count = REQUESTS.iter().filter(|request| request.sort == sort && request.tier == tier).count();
            assert!(count >= 2, "tier {tier} has {count} of {sort:?}");
        }
    }
    assert!(RANKS.is_sorted_by(|a, b| a.0 < b.0));
}

#[test]
fn a_request_pays_half_as_much_again_to_twice_what_its_goods_sell_for() {
    for request in REQUESTS.iter().filter(|request| !request.goods().is_empty()) {
        let share = (request.pays as f32 + worth(request.gives)) / worth(request.goods());
        assert!((1.5..=2.0).contains(&share), "{}: {share:.2} times", request.title);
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

/// What orbit sells of a request costs more than it pays, once what must be
/// gathered for it is counted at the most any request gives for that: so
/// buying is always a loss, and never a way round the diving.
#[test]
fn no_request_can_be_met_with_bought_goods_at_a_gain() {
    for request in REQUESTS.iter().filter(|request| !request.goods().is_empty()) {
        let cost: f32 = (request.goods().iter())
            .map(|&(good, count)| cost_from_orbit(good).unwrap_or(good.about().worth as f32 * 2.0) * count as f32)
            .sum();
        let pays = request.pays as f32 + worth(request.gives);
        assert!(pays < cost, "{}: bought for {cost}, paid {pays}", request.title);
    }
}

/// How deep the best suit goes that a crew can buy at a tier, before it has
/// met any contract of it.
fn depth_at(tier: u32) -> f32 {
    let depths = Tuning::default().supply.gear.depth;
    let suits = Slot::Suit.gear().iter().zip(&depths[1..]);
    let open = |good: Good| OPEN.contains(&good) || opened_by(good).is_some_and(|id| id.contract().tier < tier);
    suits.filter(|(suit, _)| open(**suit)).map(|(_, depth)| *depth).fold(depths[0], f32::max)
}

/// The raw goods in all that a request wants.
fn raw_of(request: &Request) -> Vec<(Good, u32)> {
    let mut goods = request.goods().to_vec();
    let mut raw = Vec::new();
    while let Some((good, count)) = goods.pop() {
        match recipe_of(good) {
            Some(recipe) => goods.extend(recipe.from.iter().map(|&(part, each)| (part, each * count.div_ceil(recipe.count)))),
            None => raw.push((good, count)),
        }
    }
    raw
}

/// By a suit alone, with no sub: the goods lie there, several times over, and
/// the hunters live there.
#[test]
fn nothing_is_asked_for_that_the_crew_cannot_reach_at_its_tier() {
    for request in REQUESTS {
        let deep = depth_at(request.tier);
        for (good, count) in raw_of(request) {
            if good == Good::Biogel {
                continue;
            }
            assert_eq!(good.class(), Class::Raw);
            let there = (all_spots().iter())
                .filter(|spot| spot.stands.gives().is_some_and(|ore| Good::of_ore(ore) == good) && spot.z > 8.0 - deep)
                .count();
            assert!(there as u32 >= count * 3, "{}: {there} of {good:?} above {deep}", request.title);
        }
        if let Some((kind, count)) = request.prey() {
            let there: u32 = dens().iter().filter(|den| den.kind == kind && den.home.z > -deep).map(|den| den.count).sum();
            let most = if kind.leviathan() { 1 } else { count * 2 };
            assert!(there >= most, "{}: {there} {kind:?}s above {deep}", request.title);
        }
    }
}

// How they come.

#[test]
fn they_come_with_the_second_tier_and_the_big_ones_with_the_last() {
    let mut crew = Crew::at_tier(1);
    crew.steps(20_000);
    assert_eq!((crew.open(), crew.events.len()), (Vec::new(), 0), "before the first tier is met");
    // The contract that opens the tier leaves a moment to read what it opened.
    for id in met_under(2) {
        id.contract().wants.iter().for_each(|&(good, count)| crew.supply.stores.add(good, count));
        assert_eq!(crew.act(0, &ABOARD, Command::Send(id)), Ok(()));
    }
    let first = crew.tuning.request.first;
    crew.steps(first);
    assert_eq!(crew.open().len(), 0);
    crew.steps(1);
    assert_eq!(crew.open().len(), 1);
    crew.steps(first * 4);
    assert_eq!(crew.open().len(), 2);
    for tier in 2..=6 {
        let mut crew = Crew::at_tier(tier);
        crew.steps(1);
        let sorts: Vec<Sort> = crew.open().iter().map(|id| id.request().sort).collect();
        assert_eq!(sorts, if tier < 5 { vec![Sort::Goods, Sort::Hunt] } else { Sort::ALL.to_vec() });
        // With no wait they stand till they are met.
        let open = crew.open();
        crew.steps(50_000);
        assert_eq!(crew.open(), open);
    }
}

#[test]
fn they_never_end_never_repeat_at_once_and_suit_the_tier() {
    for tier in 2..=6 {
        let mut crew = Crew::at_tier(tier);
        crew.tuning.request.wait = 3;
        let mut came: Vec<RequestId> = Vec::new();
        for _ in 0..600 {
            crew.steps(5);
            let id = crew.open()[crew.tick as usize / 5 % crew.open().len()];
            let request = id.request();
            let last = came.iter().rev().find(|other| other.request().sort == request.sort);
            assert_ne!(last, Some(&id), "twice in a row");
            let least = if tier == 6 { 3 } else { tier - 1 };
            assert!((least..=tier.min(5)).contains(&request.tier), "tier {tier}: {}", request.title);
            for &(good, _) in request.goods() {
                assert!(good.class() == Class::Raw || crew.supply.contracts.opened(good), "tier {tier}: {}", request.title);
            }
            came.push(id);
            crew.fulfil(id);
        }
        assert_eq!(crew.supply.requests.met, 600);
        assert_eq!(crew.supply.requests.rank(), Some(RANKS[4].1));
        let seen: BTreeSet<RequestId> = came.into_iter().collect();
        if tier == 6 {
            let all = REQUESTS.iter().filter(|request| request.tier >= 3).count();
            assert_eq!(seen.len(), all, "some never come");
        }
    }
}

#[test]
fn a_part_no_contract_has_opened_is_not_asked_for() {
    // The third tier is open and the contract that opens alloy is not met.
    let mut crew = Crew::at_tier(3);
    crew.tuning.request.wait_let_go = 0;
    for _ in 0..200 {
        crew.steps(2);
        let id = crew.supply.requests.of(Sort::Goods).expect("one is open").id;
        assert_ne!(id, RequestId::SmallHole);
        assert_eq!(crew.act(0, &ABOARD, Command::LetGo(id)), Ok(()));
    }
}

// Meeting them.

#[test]
fn four_send_one_up_at_the_same_step_and_it_pays_once() {
    let mut crew = Crew::at_tier(6);
    crew.supply.requests.open = vec![Open { id: RequestId::NewArm, slain: 0 }];
    let wants = RequestId::NewArm.request().goods();
    // Goods for two of it, and one good short of any.
    crew.supply.stores = Stock::of(&[wants, wants].concat());
    crew.supply.stores.take(Good::Core, 5);
    assert_eq!(crew.act(0, &ABOARD, Command::Meet(RequestId::NewArm)), Err(Refusal::Goods));
    assert_eq!(crew.supply.stores.count(Good::Alloy), 20, "all go up or none");
    crew.supply.stores.add(Good::Core, 5);
    let done: Vec<_> = (0..4).map(|by| crew.act(by, &ABOARD, Command::Meet(RequestId::NewArm))).collect();
    assert_eq!(done, [Ok(()), Err(Refusal::Gone), Err(Refusal::Gone), Err(Refusal::Gone)]);
    assert_eq!((crew.supply.credits, crew.supply.earned), (3300, 3300));
    assert_eq!(crew.supply.stores.count(Good::Core), 4);
    assert_eq!(crew.supply.stores.count(Good::Torpedo), 6);
    let met = crew.events.iter().filter(|event| matches!(event, SupplyEvent::RequestMet { .. }));
    assert_eq!((met.count(), crew.supply.requests.met), (1, 1));
}

#[test]
fn a_hunt_counts_its_own_kind_and_is_paid_for_by_itself() {
    let mut crew = Crew::at_tier(6);
    crew.supply.requests.open = vec![Open { id: RequestId::FeedingTime, slain: 0 }];
    assert_eq!(crew.act(0, &ABOARD, Command::Meet(RequestId::FeedingTime)), Err(Refusal::Nothing));
    for kind in [Kind::Lancer, Kind::Maw, Kind::Warden, Kind::Maw] {
        crew.supply.requests.slain(kind);
    }
    crew.steps(1);
    assert_eq!(crew.supply.requests.get(RequestId::FeedingTime).map(|open| open.slain), Some(2));
    crew.supply.requests.slain(Kind::Maw);
    crew.supply.requests.slain(Kind::Maw);
    crew.steps(1);
    assert!(!crew.supply.requests.is_open(RequestId::FeedingTime));
    assert_eq!(crew.supply.credits, RequestId::FeedingTime.request().pays);
}

#[test]
fn one_let_go_is_gone_and_the_next_takes_longer_than_after_one_that_was_met() {
    let mut crew = Crew::at_tier(3);
    crew.steps(1);
    let (goods, hunt) = (crew.open()[0], crew.open()[1]);
    assert_eq!(crew.act(0, &Place::default(), Command::LetGo(goods)), Err(Refusal::NotHere));
    assert_eq!(crew.act(0, &Place::default(), Command::Meet(goods)), Err(Refusal::NotHere));
    assert_eq!(crew.act(0, &ABOARD, Command::LetGo(goods)), Ok(()));
    assert_eq!(crew.act(1, &ABOARD, Command::LetGo(goods)), Err(Refusal::Gone));
    crew.fulfil(hunt);
    let tuning = crew.tuning.request.clone();
    assert!(tuning.wait_let_go >= tuning.wait * 2);
    crew.steps(tuning.wait + 2);
    assert!(crew.supply.requests.of(Sort::Hunt).is_some() && crew.supply.requests.of(Sort::Goods).is_none());
    crew.steps(tuning.wait_let_go);
    assert!(crew.supply.requests.of(Sort::Goods).is_some());
    assert_eq!(crew.supply.requests.met, 1);
}

#[test]
fn one_press_makes_the_parts_of_a_request() {
    let mut crew = Crew::at_tier(6);
    crew.supply.requests.open = vec![Open { id: RequestId::SmallHole, slain: 0 }];
    crew.supply.stores = Stock::of(&[(Good::Cobalt, 8), (Good::Scrap, 8), (Good::Silica, 8)]);
    assert_eq!(crew.act(0, &ABOARD, Command::MakeForRequest(RequestId::SmallHole)), Ok(()));
    crew.steps(3000);
    assert_eq!(crew.act(0, &ABOARD, Command::Meet(RequestId::SmallHole)), Ok(()));
    assert!(crew.supply.stores.is_empty());
}

#[test]
fn ranks_come_with_the_count_and_are_told_once() {
    let mut crew = Crew::at_tier(6);
    crew.tuning.request.wait = 0;
    let mut told = Vec::new();
    for count in 1..=61 {
        crew.steps(1);
        crew.events.clear();
        crew.fulfil(crew.open()[0]);
        for event in &crew.events {
            if let SupplyEvent::RequestMet { rank: Some(rank), .. } = event {
                told.push((count, *rank));
            }
        }
    }
    assert_eq!(told, RANKS);
}

// In the world.

fn started(start: &str) -> World {
    let mut world = World::new(1, Tuning { start: start.into(), ..Tuning::default() });
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    world.mined = 1;
    world
}

/// A world with every contract met, whose crew asks nothing more of the shop.
fn done(start: &str) -> World {
    let mut world = started(start);
    world.supply.contracts.met = ContractId::all().collect();
    world.supply.credits = 0;
    world
}

fn asked(world: &mut World, id: RequestId) {
    world.supply.requests.open = vec![Open { id, slain: 0 }];
    world.supply.requests.waits = [9000; 3];
}

fn run_of(world: World, script: &str) -> Run<World> {
    Run::from_state(world, 0, Script::parse_for::<World>(script).expect("a valid script"))
}

fn played(world: World, script: &str) -> (World, Vec<Event>) {
    let run = run_of(world, script);
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
        if let Err(problem) = check_runner(&runner) {
            panic!("frame {}: {problem}", runner.frame());
        }
    }
    let events = runner.events().iter().map(|event| event.event.clone()).collect();
    (runner.into_state(), events)
}

/// Four at the console with the page open press in one step: the goods go up
/// once, whichever way the run is made again.
#[test]
fn four_players_press_in_one_step_and_every_machine_agrees() {
    let (mut world, _) = played(done("deck"), "#1 wait:2 | #2 wait:2 | #3 wait:2 | #4 wait:2");
    asked(&mut world, RequestId::GreenTable);
    world.supply.stores = Stock::of(&[(Good::Jade, 24)]);
    let desk = abyss::boat::STATIONS.iter().find(|station| station.does == Does::Orders).expect("a console");
    let home = world.crafts.home().id;
    for member in 1..=4 {
        let diver = world.crew.get_mut(member);
        (diver.at, diver.pos) = (At::Deck { craft: home }, desk.to);
    }
    let tracks: Vec<String> = (1..=4).map(|member| format!("#{member} use:1 wait:5 a:1 wait:30")).collect();
    let run = run_of(world.clone(), &tracks.join(" | "));
    if let Err(problem) = check_determinism(&run) {
        panic!("{problem}");
    }
    if let Err(problem) = check_restore(&run) {
        panic!("{problem}");
    }
    let (after, events) = played(world, &tracks.join(" | "));
    assert_eq!(after.supply.stores.count(Good::Jade), 16);
    assert_eq!(after.supply.credits, RequestId::GreenTable.request().pays);
    let met = events.iter().filter(|event| matches!(event, Event::Supply { what: SupplyEvent::RequestMet { .. }, .. }));
    assert_eq!(met.count(), 1);
    for member in 1..=4 {
        let kit = &after.crew.get(member).kit;
        assert_eq!(kit.screen.page, Some(Page::Contracts));
        assert!(kit.screen.requests && kit.notes.iter().any(|note| note.text.contains("Green table")));
    }
}

/// A knife, a torpedo, a base's gun and the large sub's ring: whoever and
/// whatever of the crew's kills it, it counts.
#[test]
fn every_way_to_kill_a_hunter_counts_for_the_crew() {
    let slain = |world: &World, id| world.supply.requests.get(id).map(|open| open.slain);
    // By hand, from member 2's.
    let mut world = done("dive");
    asked(&mut world, RequestId::CrabSeason);
    let (body, (heading, tilt)) = (world.body(1), world.view_of(1));
    let World { life, ids, tuning, .. } = &mut world;
    life.loose(ids, &tuning.life, Kind::Clamper, body + abyss::ways::facing(heading, tilt) * 14.0);
    life.creatures[0].hp = 1;
    let (after, _) = played(world, "fire:20");
    assert_eq!((after.kills, slain(&after, RequestId::CrabSeason)), (1, Some(1)));

    // By a sentry, with nobody near.
    let mut world = done("base");
    asked(&mut world, RequestId::FewerTeeth);
    let near = world.crafts.bases[0].frame.to_world(vec3(60.0, -140.0, 60.0));
    let World { life, ids, tuning, .. } = &mut world;
    life.loose(ids, &tuning.life, Kind::Snapper, near);
    let (after, _) = played(world, "wait:600");
    assert_eq!((after.kills, slain(&after, RequestId::FewerTeeth)), (1, Some(1)));

    // By a torpedo, and it is the last of them: paid in the next step.
    let mut world = done("ore");
    asked(&mut world, RequestId::FewerTeeth);
    world.supply.requests.open[0].slain = 4;
    let id = world.crew.get(1).helm().expect("at the helm");
    let craft = world.crafts.get(id).expect("the sub");
    let ahead = craft.pos + abyss::ways::facing(craft.heading, craft.tilt) * 60.0;
    let World { life, ids, tuning, .. } = &mut world;
    life.loose(ids, &tuning.life, Kind::Snapper, ahead);
    life.creatures[0].hp = 1;
    let (after, events) = played(world, "fire:2 wait:60");
    assert_eq!((after.kills, slain(&after, RequestId::FewerTeeth)), (1, None), "{events:?}");
    assert_eq!(after.supply.credits, RequestId::FewerTeeth.request().pays);

    // By the ring.
    let mut world = done("grampus");
    asked(&mut world, RequestId::OpenLane);
    let sub = world.crafts.list.iter_mut().find(|craft| craft.kind == CraftKind::Grampus).expect("she is there");
    let slot = (0..12).find(|slot| sub.fits.put(*slot, Fitting::ArcRing).is_ok());
    assert!(slot.is_some(), "no slot takes a ring");
    let (frame, (along, _)) = (sub.frame(), grampus::BALLS[0]);
    let World { life, ids, tuning, .. } = &mut world;
    for side in [-60.0, 60.0] {
        life.loose(ids, &tuning.life, Kind::Lancer, frame.to_world(vec3(along, side, 0.0)));
    }
    life.creatures.iter_mut().for_each(|creature| creature.hp = 1);
    let (after, events) = played(world, "mine:1 wait:3");
    assert_eq!((after.kills, slain(&after, RequestId::OpenLane)), (2, Some(2)), "{events:?}");
}

#[test]
fn a_save_keeps_them_and_a_world_of_an_older_release_gets_them() {
    let mut world = done("deck");
    asked(&mut world, RequestId::OpenLane);
    world.supply.requests.open[0].slain = 5;
    world.supply.requests.met = 14;
    let save = world.save().expect("a save");
    let back = World::load(1, world.tuning.clone(), &save).expect("it opens");
    assert_eq!(back.supply.requests, world.supply.requests);

    // As v0.4 wrote one: there was no word of requests in it.
    let mut old = serde_json::to_value(world.kept()).expect("it is written");
    fn forget(value: &mut serde_json::Value) {
        match value {
            serde_json::Value::Object(fields) => {
                fields.remove("requests");
                fields.remove("letting_go");
                fields.values_mut().for_each(forget);
            }
            serde_json::Value::Array(values) => values.iter_mut().for_each(forget),
            _ => {}
        }
    }
    forget(&mut old);
    assert!(!old.to_string().contains("request"));
    let old: Kept = serde_json::from_value(old).expect("it is read");
    let text = std::fs::read_to_string("tests/tunings/v0.4.toml").expect("v0.4's tuning");
    let tuning = parse_tuning::<Tuning>(&text).expect("it is read");
    let old = World::from_kept(1, tuning, old).expect("it opens");
    assert!(old.supply.contracts.all_met() && old.supply.requests.open.is_empty());
    let (after, _) = played(old, "wait:2");
    assert_eq!(after.supply.requests.open.len(), 3);
}

// What the crew is told.

#[test]
fn no_request_pushes_a_contract_aside() {
    let mut world = started("deck");
    world.supply.contracts.met = met_under(3).collect();
    let before = (world.next_for(1).expect("a line"), current(&world.supply));
    asked(&mut world, RequestId::HotFurnace);
    world.supply.stores.add(Good::Copper, 12);
    let copper = world.next_for(1).expect("a line");
    assert_eq!((copper.text.contains("furnace"), current(&world.supply)), (false, before.1));
}

#[test]
fn with_no_contract_left_the_line_tells_of_the_request_in_hand() {
    let long = |world: &World, member: u8| {
        let next = world.next_for(member).unwrap_or_else(|| panic!("nothing is said of {:?}", world.supply.requests.open));
        let far = if next.at.is_some() { "  768m".len() } else { 0 };
        let long = abyss::hud::shown_len(&next.text) + far;
        assert!(long <= 78, "{long} glyphs: {}", next.text);
        next
    };
    for start in ["deck", "dive", "ore", "jetski"] {
        let mut world = done(start);
        for request in REQUESTS {
            asked(&mut world, request.id);
            world.supply.stores = Stock::new();
            long(&world, 1);
            if let Some((_, count)) = request.prey() {
                assert!(long(&world, 1).at.is_some(), "{}: nowhere to go", request.title);
                world.supply.requests.open[0].slain = count - 1;
                long(&world, 1);
            }
            // With all but one of each, and with all.
            for &(good, count) in request.goods() {
                world.supply.stores.add(good, count - 1);
            }
            long(&world, 1);
            for &(good, _) in request.goods() {
                world.supply.stores.add(good, 1);
            }
            if start == "deck" && !request.goods().is_empty() {
                assert_eq!(long(&world, 1).text, format!("{} is ready: send it from the console", request.title));
            }
            long(&world, 1);
        }
        world.supply.requests.open.clear();
        long(&world, 1);
    }
    // At the helm of the large sub there is nothing to gather, but hunters.
    let mut world = done("grampus");
    asked(&mut world, RequestId::QuietDark);
    assert!(long(&world, 1).at.is_some());
    asked(&mut world, RequestId::NewArm);
    assert!(world.next_for(1).is_none());
    // One who can pay for the large sub is still told so.
    let mut world = done("sub");
    asked(&mut world, RequestId::HotFurnace);
    world.supply.credits = 9000;
    assert!(long(&world, 1).text.contains("GRAMPUS"));
}
