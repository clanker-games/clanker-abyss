//! Making goods: the recipes, and what a good comes to when the parts it is
//! made of have to be made first.
//!
//! What the crew could make with their hands and a small workshop has a
//! recipe; what needs a yard is bought and dropped. A few simple things are
//! made by hand, anywhere, from the pack.

use super::goods::Good;
use super::stock::Stock;

/// How a good is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub makes: Good,
    /// How many one making gives.
    pub count: u32,
    pub from: &'static [(Good, u32)],
    /// The steps it takes at a workshop.
    pub steps: u32,
    /// Whether it can be made by hand, away from a workshop.
    pub by_hand: bool,
    /// Whether it is made nowhere but at the fabricator of a base.
    pub at_base: bool,
}

const fn recipe(makes: Good, count: u32, steps: u32, from: &'static [(Good, u32)]) -> Recipe {
    Recipe {
        makes,
        count,
        from,
        steps,
        by_hand: false,
        at_base: false,
    }
}

const fn at_base(makes: Good, count: u32, steps: u32, from: &'static [(Good, u32)]) -> Recipe {
    Recipe {
        at_base: true,
        ..recipe(makes, count, steps, from)
    }
}

const fn by_hand(makes: Good, count: u32, steps: u32, from: &'static [(Good, u32)]) -> Recipe {
    Recipe {
        makes,
        count,
        from,
        steps,
        by_hand: true,
        at_base: false,
    }
}

pub const RECIPES: &[Recipe] = &[
    recipe(Good::Plate, 1, 60, &[(Good::Scrap, 2)]),
    recipe(Good::Wire, 1, 60, &[(Good::Copper, 2)]),
    recipe(Good::Glass, 1, 60, &[(Good::Silica, 2)]),
    recipe(Good::Weave, 1, 60, &[(Good::Kelp, 2)]),
    recipe(Good::Cell, 1, 90, &[(Good::Wire, 1), (Good::Biogel, 1)]),
    recipe(Good::Alloy, 1, 90, &[(Good::Cobalt, 2), (Good::Plate, 1)]),
    recipe(Good::Core, 1, 150, &[(Good::Lumen, 2), (Good::Glass, 1), (Good::Cell, 1)]),
    by_hand(Good::Medgel, 1, 60, &[(Good::Kelp, 3)]),
    by_hand(Good::Flare, 2, 60, &[(Good::Scrap, 1), (Good::Kelp, 1)]),
    by_hand(Good::Patch, 1, 60, &[(Good::Scrap, 2), (Good::Kelp, 1)]),
    recipe(Good::AirFlask, 1, 60, &[(Good::Plate, 1)]),
    recipe(Good::Torpedo, 4, 90, &[(Good::Plate, 1), (Good::Wire, 1)]),
    recipe(Good::RibbedSuit, 1, 240, &[(Good::Weave, 6), (Good::Plate, 2)]),
    recipe(Good::SteelTank, 1, 180, &[(Good::Plate, 4), (Good::Wire, 1)]),
    recipe(Good::Fins, 1, 120, &[(Good::Weave, 1), (Good::Plate, 1)]),
    recipe(Good::HandLamp, 1, 120, &[(Good::Glass, 1), (Good::Wire, 1)]),
    recipe(Good::Satchel, 1, 120, &[(Good::Weave, 3)]),
    recipe(Good::Cutter, 1, 180, &[(Good::Plate, 2), (Good::Wire, 2), (Good::Glass, 1)]),
    recipe(Good::BoltGun, 1, 180, &[(Good::Plate, 3), (Good::Wire, 2)]),
    // What the yard sells and the sea gives too: garnet grinds and jade holds.
    recipe(Good::PlatedSuit, 1, 300, &[(Good::Jade, 6), (Good::Plate, 4), (Good::Weave, 4)]),
    recipe(Good::ArcLamp, 1, 240, &[(Good::Garnet, 8), (Good::Glass, 4), (Good::Cell, 2)]),
    recipe(Good::CargoHarness, 1, 240, &[(Good::Jade, 4), (Good::Weave, 5), (Good::Plate, 2)]),
    recipe(Good::ShockLance, 1, 300, &[(Good::Jade, 4), (Good::Wire, 2), (Good::Cell, 3)]),
    recipe(Good::Hatch, 1, 120, &[(Good::Garnet, 1), (Good::Plate, 2)]),
    recipe(Good::Floodlights, 1, 240, &[(Good::Garnet, 6), (Good::Glass, 3), (Good::Wire, 3)]),
    // The simple parts of a base, which a builder makes as they set them.
    recipe(Good::Foundation, 1, 120, &[(Good::Plate, 3)]),
    recipe(Good::Room, 1, 180, &[(Good::Plate, 5), (Good::Glass, 1)]),
    recipe(Good::Tube, 1, 90, &[(Good::Plate, 2)]),
    recipe(Good::Shaft, 1, 90, &[(Good::Plate, 2), (Good::Wire, 1)]),
    recipe(Good::Window, 1, 90, &[(Good::Glass, 3)]),
    recipe(Good::Locker, 1, 90, &[(Good::Plate, 2), (Good::Wire, 1)]),
    recipe(Good::BaseLamp, 1, 60, &[(Good::Glass, 1), (Good::Wire, 1)]),
    recipe(Good::Fabricator, 1, 240, &[(Good::Plate, 4), (Good::Wire, 4), (Good::Glass, 2)]),
    recipe(Good::Turbine, 1, 240, &[(Good::Plate, 4), (Good::Wire, 4)]),
    recipe(Good::Extractor, 1, 180, &[(Good::Plate, 4), (Good::Wire, 3), (Good::Glass, 1)]),
    recipe(Good::Turret, 1, 180, &[(Good::Plate, 3), (Good::Wire, 3), (Good::Garnet, 2)]),
    // The main parts of a large sub: too big for any bench but a base's.
    at_base(Good::KeelSection, 1, 600, &[(Good::Alloy, 4), (Good::Plate, 6)]),
    at_base(Good::HullRing, 1, 420, &[(Good::Alloy, 2), (Good::Glass, 4), (Good::Garnet, 2)]),
    at_base(Good::GreatDrive, 1, 600, &[(Good::Cell, 6), (Good::Wire, 6)]),
    recipe(Good::RailSpear, 1, 360, &[(Good::Core, 1), (Good::Alloy, 4), (Good::Cell, 2)]),
    recipe(Good::SuitBay, 1, 300, &[(Good::Plate, 8), (Good::Wire, 4), (Good::Glass, 4)]),
    // Made where they are fitted, at a suit bay, and listed there alone.
    recipe(Good::Headlamp, 1, 120, &[(Good::Garnet, 2), (Good::Glass, 3), (Good::Wire, 2)]),
    recipe(Good::EchoMask, 1, 180, &[(Good::Sulfur, 2), (Good::Jade, 2), (Good::Glass, 4), (Good::Cell, 2)]),
    recipe(Good::ShoulderGun, 1, 180, &[(Good::Alloy, 1), (Good::Wire, 3), (Good::Cell, 2)]),
    recipe(Good::JoltCoil, 1, 180, &[(Good::Sulfur, 4), (Good::Wire, 4), (Good::Cell, 2)]),
    recipe(Good::Booster, 1, 180, &[(Good::Alloy, 2), (Good::Jade, 2), (Good::Cell, 2)]),
    recipe(Good::SpareLung, 1, 120, &[(Good::Plate, 3), (Good::Weave, 2), (Good::Biogel, 2)]),
    recipe(Good::Magnet, 1, 120, &[(Good::Garnet, 2), (Good::Wire, 4), (Good::Plate, 2)]),
    recipe(Good::Muffler, 1, 180, &[(Good::Sulfur, 3), (Good::Weave, 6), (Good::Alloy, 1)]),
    // What calls hunters, and what sulfur is for.
    by_hand(Good::NoiseMaker, 2, 60, &[(Good::Scrap, 1), (Good::Copper, 1)]),
    recipe(Good::Tnt, 2, 90, &[(Good::Sulfur, 1), (Good::Plate, 1)]),
    recipe(Good::RivetGun, 1, 240, &[(Good::Plate, 10), (Good::Wire, 6), (Good::Jade, 2)]),
    recipe(Good::BrimstoneGun, 1, 300, &[(Good::Sulfur, 6), (Good::Alloy, 1), (Good::Wire, 3)]),
    recipe(Good::Warheads, 1, 300, &[(Good::Sulfur, 10), (Good::Alloy, 2), (Good::Cell, 1)]),
];

/// The recipe of a good, if it has one.
pub fn recipe_of(good: Good) -> Option<&'static Recipe> {
    RECIPES.iter().find(|recipe| recipe.makes == good)
}

/// What one making takes from the stores, and the steps of all of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub takes: Stock,
    /// Parts made on the way and not used, which go back in the stores.
    pub over: Stock,
    pub steps: u32,
}

/// The plan of one making of `good` from `stores`: its parts from the shelf
/// first, and a part that is short made from what is there, when `may` says
/// that part is open. None when something is short all the way down.
pub fn plan(good: Good, stores: &Stock, may: &impl Fn(Good) -> bool) -> Option<Plan> {
    let mut left = stores.clone();
    let mut plan = Plan {
        takes: Stock::new(),
        over: Stock::new(),
        steps: 0,
    };
    let recipe = recipe_of(good)?;
    make(recipe, 1, &mut left, &mut plan, may).then_some(plan)
}

fn make(
    recipe: &Recipe,
    times: u32,
    left: &mut Stock,
    plan: &mut Plan,
    may: &impl Fn(Good) -> bool,
) -> bool {
    for &(good, count) in recipe.from {
        let mut wanted = count * times;
        // Parts already made on the way, then the shelf.
        let spare = plan.over.count(good).min(wanted);
        plan.over.take(good, spare);
        wanted -= spare;
        let shelf = left.count(good).min(wanted);
        left.take(good, shelf);
        plan.takes.add(good, shelf);
        wanted -= shelf;
        if wanted == 0 {
            continue;
        }
        let Some(part) = recipe_of(good).filter(|_| may(good)) else {
            return false;
        };
        let rounds = wanted.div_ceil(part.count);
        if !make(part, rounds, left, plan, may) {
            return false;
        }
        plan.over.add(good, rounds * part.count - wanted);
    }
    plan.steps += recipe.steps * times;
    true
}
