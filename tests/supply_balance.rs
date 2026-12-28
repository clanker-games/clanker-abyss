//! The balance of supply: a made-up crew plays the economy from nothing to
//! the last contract, by the real rules and a rough clock for the diving, so
//! no step is a grind or a dead end. What a dive takes is a model, not the
//! game: how far the goods lie, how fast a diver swims and cuts.
//! `cargo test --test supply_balance -- --nocapture` prints the evening.

use abyss::Tuning;
use abyss::supply::contracts::ContractId;
use abyss::supply::craft::recipe_of;
use abyss::supply::goods::{Class, Good};
use abyss::supply::requests::{Sort, Wants};
use abyss::supply::stock::Stock;
use abyss::supply::{COPIES, Asked, Command, Kit, Place, Supply, SupplyEvent, SupplyTuning};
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

/// Where a good is gathered: how deep, the seconds the boat takes there, and
/// the seconds from one piece to the next, by hand and swimming.
struct Ground {
    depth: f32,
    sail: f32,
    pick: f32,
    swim: f32,
}

fn ground(good: Good) -> Ground {
    let of = |depth, sail, pick, swim| Ground {
        depth,
        sail,
        pick,
        swim,
    };
    match good {
        // Scrap comes two pieces to a grab.
        Good::Scrap => of(45.0, 0.0, 0.75, 3.5),
        Good::Silica => of(45.0, 0.0, 1.5, 5.0),
        Good::Copper => of(60.0, 0.0, 4.0, 5.0),
        Good::Kelp => of(110.0, 40.0, 1.5, 4.0),
        Good::Biogel => of(110.0, 40.0, 12.0, 14.0),
        Good::Garnet => of(100.0, 25.0, 5.0, 6.0),
        Good::Jade => of(195.0, 60.0, 6.0, 7.0),
        Good::Cobalt => of(290.0, 60.0, 6.0, 7.0),
        Good::Sulfur => of(560.0, 90.0, 6.0, 7.0),
        Good::Lumen => of(950.0, 120.0, 9.0, 9.0),
        other => panic!("{other:?} is not gathered"),
    }
}

/// How fast a diver swims, in units a second, and the seconds between two
/// dives: aboard, at the pages, back in the water.
const SWIM: f32 = 46.0;
const TURNAROUND: f32 = 35.0;

struct Evening {
    supply: Supply,
    kits: Vec<Kit>,
    tuning: SupplyTuning,
    rng: Rng,
    ids: Ids,
    seconds: f32,
    /// The seconds of diving since the last thing that opened, came or was
    /// put on, and the longest there was.
    dull: f32,
    dullest: (f32, String),
    subs: Vec<Good>,
    log: Vec<(u32, String)>,
}

impl Evening {
    fn new(divers: usize) -> Evening {
        let tuning = Tuning::default().supply;
        Evening {
            supply: Supply::new(&tuning),
            kits: vec![Kit::default(); divers],
            tuning,
            rng: Rng::new(3),
            ids: Ids::new(),
            seconds: 0.0,
            dull: 0.0,
            dullest: (0.0, String::new()),
            subs: Vec::new(),
            log: Vec::new(),
        }
    }

    fn mark(&mut self, what: String) {
        if self.dull > self.dullest.0 {
            self.dullest = (self.dull, what.clone());
        }
        self.dull = 0.0;
        self.log.push(((self.seconds / 60.0) as u32, what));
    }

    fn act(&mut self, by: usize, command: Command) -> bool {
        let mut events = Vec::new();
        let mut asked = Asked {
            tick: (self.seconds * 60.0) as u32,
            rng: &mut self.rng,
            ids: &mut self.ids,
            tuning: &self.tuning,
            events: &mut events,
        };
        // What only a base's fabricator makes is made there, with the crew's stores.
        let at_base = matches!(command, Command::Make(good) if recipe_of(good).is_some_and(|recipe| recipe.at_base));
        let place = if at_base { Place { uplink: false, base: true, ..ABOARD } } else { ABOARD };
        let done = self.supply.act(by as u32, &command, &mut self.kits[by], &place, &mut asked, &|_, _| true);
        for event in events {
            match event {
                SupplyEvent::ContractMet { contract, .. } => {
                    self.mark(format!("met {}", contract.contract().title));
                }
                SupplyEvent::Wore { good, .. } if by + 1 == self.kits.len() => self.mark(format!("wear {}", good.title())),
                _ => {}
            }
        }
        done.is_ok()
    }

    /// Let the clock run: drops are hauled in, makings end.
    fn pass(&mut self, seconds: f32) {
        self.seconds += seconds;
        self.dull += seconds;
        let boats: Vec<Vec2> = self.supply.drops.iter().map(|drop| drop.at).collect();
        let from = ((self.seconds - seconds) * 60.0) as u32;
        let mut events = Vec::new();
        for tick in from + 1..=(self.seconds * 60.0) as u32 {
            self.supply.step(tick, &boats, &self.tuning, &mut events);
        }
        for event in events {
            if let SupplyEvent::Arrived { good, .. } = event {
                self.subs.push(good);
                self.mark(format!("the {} is here", good.title()));
            }
        }
    }

    /// The pieces one diver brings from a dive for `good` and the seconds it
    /// takes, or None where the gear does not let them live there.
    fn dive(&self, kit: &Kit, good: Good) -> Option<(u32, f32)> {
        let (at, stats) = (ground(good), kit.stats(&self.tuning));
        let armed = stats.weapon.is_some();
        let pick = match good {
            Good::Biogel => at.pick / if armed { 2.0 } else { 1.0 },
            _ => at.pick / stats.cut,
        };
        let each = pick + at.swim / stats.speed;
        let strain = stats.strain(at.depth, &self.tuning.gear);
        if strain.crush > 0.0 {
            return None;
        }
        let down = 2.0 * at.depth / (SWIM * stats.speed);
        let air = stats.air as f32 / 60.0 * 0.85 / strain.air;
        // A sub is taken down as far as it is rated, and air waits aboard.
        let rated = match (self.subs.contains(&Good::Grampus), self.subs.contains(&Good::Pike)) {
            (true, _) => 1200.0,
            (false, true) => 350.0,
            _ => 0.0,
        };
        let (down, hold) = if rated >= at.depth { (15.0, 10) } else { (down, 0) };
        let work = air - down;
        let most = (stats.pack - kit.pack.bulk()) + hold;
        let pieces = ((work / each) as i32).clamp(0, most as i32) as u32;
        (pieces > 0).then_some((pieces, down + pieces as f32 * each + TURNAROUND))
    }

    /// Everyone dives for a good once.
    fn gather(&mut self, good: Good) -> bool {
        let trips: Vec<_> = self.kits.iter().map(|kit| self.dive(kit, good)).collect();
        let Some(longest) = trips.iter().flatten().map(|trip| trip.1).reduce(f32::max) else {
            return false;
        };
        // The sail there is shared by the dives made there, about three.
        self.pass(longest + ground(good).sail * 2.0 / 3.0);
        for (pieces, _) in trips.into_iter().flatten() {
            self.supply.stores.add(good, pieces);
        }
        true
    }

    /// Get `count` of a good into the stores, by making and by diving.
    fn obtain(&mut self, good: Good, count: u32) {
        let mut tries = 0;
        while self.supply.stores.count(good) < count {
            tries += 1;
            assert!(tries < 400, "{good:?} never comes: {:?}", self.log);
            if good.class() == Class::Raw {
                assert!(self.gather(good), "nobody lives where {good:?} lies: {:?}", self.log);
                continue;
            }
            let recipe = recipe_of(good).expect("it is made");
            assert!(self.supply.contracts.opened(good), "{good:?} is not open");
            let short = (count - self.supply.stores.count(good)).div_ceil(recipe.count);
            for &(part, each) in recipe.from {
                self.obtain(part, each * short);
            }
            for _ in 0..short {
                if !self.act(0, Command::Make(good)) {
                    break;
                }
            }
            while !self.supply.jobs.is_empty() {
                self.pass(1.0);
            }
        }
    }

    /// The best good to sell: what earns most in a second of diving now.
    fn earner(&self) -> Good {
        let rate = |good: Good| {
            let all: f32 = (self.kits.iter())
                .filter_map(|kit| self.dive(kit, good))
                .map(|(pieces, seconds)| pieces as f32 * good.about().worth as f32 / seconds)
                .sum();
            all
        };
        (Good::all().filter(|good| good.class() == Class::Raw && !good.hunted()))
            .max_by(|a, b| rate(*a).total_cmp(&rate(*b)))
            .expect("there are goods")
    }

    fn earn(&mut self, credits: u32) {
        while self.supply.credits < credits {
            let good = self.earner();
            assert!(self.gather(good));
            let count = self.supply.stores.count(good);
            assert!(self.act(0, Command::Sell(good, count)));
        }
    }

    /// Buy or make a piece of gear for each diver, and put it on.
    fn equip(&mut self, good: Good) {
        for by in 0..self.kits.len() {
            let price = good.about().price;
            if recipe_of(good).is_some() && self.supply.credits < price + 400 {
                self.obtain(good, 1);
            } else {
                self.buy(good);
            }
            assert!(self.act(by, Command::Wear(good)), "{good:?} does not go on");
        }
    }

    fn buy(&mut self, good: Good) {
        let order = Stock::of(&[(good, 1)]);
        let (cost, _) = self.supply.cost(&order, &self.tuning);
        self.earn(cost);
        assert!(self.act(0, Command::Order(order)), "{good:?} is not sold");
        while !self.supply.drops.is_empty() {
            self.pass(1.0);
        }
    }

    fn meet(&mut self, id: ContractId) {
        for &(good, count) in id.contract().wants {
            self.obtain(good, count);
            self.act(0, Command::Send(id));
        }
        assert!(self.supply.contracts.is_met(id), "{id:?}");
    }

    /// Meet the requests that are open, as often as another has come by then.
    fn oblige(&mut self) {
        for sort in Sort::ALL {
            let Some(id) = self.supply.requests.of(sort).map(|open| open.id) else {
                continue;
            };
            match id.request().wants {
                Wants::Goods(goods) => {
                    for &(good, count) in goods {
                        self.obtain(good, count);
                    }
                    assert!(self.act(0, Command::Meet(id)), "{id:?}");
                }
                Wants::Kills(kind, count) => {
                    // The way there and back, and each found and fought, by all.
                    self.pass(150.0 + 35.0 * count as f32 / self.kits.len() as f32);
                    (0..count).for_each(|_| self.supply.requests.slain(kind));
                    self.pass(1.0);
                }
            }
            self.mark(format!("asked: {}", id.request().title));
        }
    }

    fn last_minute_at(&self, what: &str) -> u32 {
        self.log.iter().rev().find(|(_, line)| line.contains(what)).unwrap_or_else(|| panic!("never: {what}")).0
    }

    fn minutes_at(&self, what: &str) -> u32 {
        (self.log.iter())
            .find(|(_, line)| line.contains(what))
            .unwrap_or_else(|| panic!("never: {what}"))
            .0
    }
}

/// A crew that plays sensibly, contract by contract, geared as it opens.
fn evening(divers: usize) -> Evening {
    evening_of(divers, false)
}

/// The same, which meets every request too as it goes, or none.
fn evening_of(divers: usize, obliges: bool) -> Evening {
    evening_with(divers, obliges, None)
}

/// The same, which may lay each plating on the large sub as it opens. `more` is what
/// each costs over its price now.
fn evening_with(divers: usize, obliges: bool, more: Option<[u32; 3]>) -> Evening {
    let mut crew = Evening::new(divers);
    use ContractId as Id;
    let plan: [(Id, &[Good]); 15] = [
        (Id::FirstClaim, &[Good::Fins, Good::SteelTank]),
        (Id::WorkingKit, &[Good::Satchel, Good::Cutter]),
        (Id::Footing, &[]),
        (Id::SeaLegs, &[Good::BoltGun, Good::RibbedSuit]),
        (Id::DeeperLungs, &[Good::PlatedSuit, Good::TwinTank]),
        (Id::PowerUp, &[]),
        (Id::SlopeSurvey, &[Good::CargoHarness]),
        (Id::FleetRefit, &[Good::CompositeTank, Good::ThermalSuit]),
        (Id::HeavyKeel, &[Good::HeavyCutter]),
        (Id::VentWorks, &[]),
        (Id::LongEars, &[Good::JetFins]),
        (Id::DeepBreath, &[Good::Rebreather, Good::AbyssalSuit]),
        (Id::Lightfall, &[]),
        (Id::QuietWater, &[]),
        (Id::AbyssCharter, &[]),
    ];
    for (id, gear) in plan {
        crew.meet(id);
        for good in gear {
            crew.equip(*good);
        }
        match id {
            Id::Footing => {
                for good in [Good::Foundation, Good::Room, Good::Hatch] {
                    crew.buy(good);
                }
                crew.mark("the first base room".into());
            }
            Id::PowerUp => crew.buy(Good::Pike),
            // The base wants a fabricator for what is next, and somebody goes there.
            Id::FleetRefit => {
                crew.buy(Good::Fabricator);
                crew.pass(240.0);
            }
            Id::HeavyKeel => crew.buy(Good::Grampus),
            _ => {}
        }
        let plating = match id {
            Id::HeavyKeel => Some((Good::PlatingOne, 0)),
            Id::VentWorks => Some((Good::PlatingTwo, 1)),
            Id::Lightfall => Some((Good::PlatingThree, 2)),
            _ => None,
        };
        if let (Some(more), Some((good, step))) = (more, plating) {
            crew.earn(more[step]);
            crew.supply.credits -= more[step];
            crew.buy(good);
            crew.mark(format!("lay {}", good.title()));
        }
        if obliges {
            crew.oblige();
        }
    }
    crew
}

fn told(crew: &Evening) -> String {
    let lines: Vec<String> = crew.log.iter().map(|(m, line)| format!("{m:>4} min  {line}")).collect();
    let (dull, before) = &crew.dullest;
    format!("{}\nlongest wait {:.0} min, before: {before}", lines.join("\n"), dull / 60.0)
}

#[test]
fn a_diver_alone_goes_from_nothing_to_the_grampus_and_the_charter() {
    let crew = evening(1);
    println!("ALONE\n{}", told(&crew));
    assert!(crew.minutes_at("First claim") <= 6);
    assert!(crew.minutes_at("Steel tank") <= 12);
    assert!((15..=40).contains(&crew.minutes_at("first base room")));
    assert!((35..=80).contains(&crew.minutes_at("Pike")));
    assert!((90..=200).contains(&crew.minutes_at("Grampus")));
    assert!(crew.minutes_at("charter") <= 480);
    assert!(crew.dullest.0 <= 40.0 * 60.0, "a long wait before {}", crew.dullest.1);
}

#[test]
fn four_divers_get_there_sooner_but_not_at_once() {
    let (one, four) = (evening(1), evening(4));
    println!("FOUR\n{}", told(&four));
    let (alone, together) = (one.minutes_at("Grampus"), four.minutes_at("Grampus"));
    assert!(together < alone, "four take {together} minutes, one {alone}");
    assert!(together * 4 > alone, "four take {together} minutes, one {alone}");
}

/// Requests are something on the side: a crew that meets each it can comes to
/// the subs no sooner for it, or by a tenth at the most.
#[test]
fn requests_are_no_short_cut_to_the_subs() {
    for divers in [1, 4] {
        let (without, with) = (evening_of(divers, false), evening_of(divers, true));
        println!("{divers} WITH REQUESTS\n{}", told(&with));
        for sub in ["Pike is here", "Grampus is here"] {
            let (without, with) = (without.minutes_at(sub), with.minutes_at(sub));
            println!("{divers}: {sub} after {without} min, {with} with requests");
            assert!(with * 10 >= without * 9, "{sub}: {with} minutes with requests, {without} without");
        }
        assert!(with.supply.requests.met >= 20, "{} met", with.supply.requests.met);
    }
}

/// A crew that lays each plating as it opens pays 4,500 for all three, and has the last
/// one sooner than when each was paid for whole, 900, 2,200 and 4,500, as in v0.9.
#[test]
fn platings_laid_one_by_one_come_sooner_than_when_each_was_whole() {
    for divers in [1, 4] {
        let (whole, steps) = (evening_with(divers, false, Some([0, 900, 2200])), evening_with(divers, false, Some([0; 3])));
        for name in ["lay Plating I", "lay Plating II", "lay Plating III", "met Abyss charter"] {
            let at = |crew: &Evening| crew.log.iter().find(|(_, line)| line == name).map(|(minute, _)| *minute).expect("it is laid");
            println!("{divers}: {name} after {} min, {} when each was whole", at(&steps), at(&whole));
            assert!(at(&steps) <= at(&whole));
        }
    }
}

/// How long a crew is about it: the minute each has an abyssal suit on, by how many
/// they are.
#[test]
fn suits_for_two_or_four_take_no_longer_than_for_one() {
    let minutes = [1, 2, 4].map(|divers| evening(divers).last_minute_at("wear Abyssal suit"));
    println!("ABYSSAL SUITS FOR ALL: alone {}, two {}, four {} min", minutes[0], minutes[1], minutes[2]);
    assert!(minutes[1] <= minutes[0] && minutes[2] <= minutes[0], "{minutes:?}");
    assert!(minutes[2] * 2 > minutes[0], "four are not dressed at once: {minutes:?}");
}

/// The first of a piece of gear makes its pattern, and the rest cost a quarter,
/// whoever is here: nothing is won by coming, going, or selling them again.
#[test]
fn orbit_keeps_the_pattern_of_gear_it_has_sold() {
    let mut crew = Evening::new(2);
    crew.supply.credits = 10_000;
    crew.supply.contracts.met.extend(ContractId::all());
    let suit = Good::ThermalSuit;
    let fee = crew.tuning.drop.fee;
    let price = suit.about().price;
    let cost = |crew: &Evening, count: u32| crew.supply.cost(&Stock::of(&[(suit, count)]), &crew.tuning).0;
    assert_eq!(cost(&crew, 1), price + fee);
    assert_eq!(cost(&crew, 2), price + price / COPIES + fee);
    crew.buy(suit);
    assert_eq!(crew.supply.price(suit), price / COPIES);
    assert_eq!(cost(&crew, 1), price / COPIES + fee);
    assert_eq!(crew.supply.price(Good::AbyssalSuit), Good::AbyssalSuit.about().price);
    for about in Good::all().map(Good::about).filter(|about| about.class == Class::Gear) {
        assert!(about.worth <= about.price / COPIES, "{} sells for more than its copy costs", about.title);
    }
}
