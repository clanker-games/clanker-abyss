//! The contracts: what orbit asks the crew to send up, what it pays, and what
//! each one opens for the crew to buy or make.
//!
//! Contracts stand in tiers, named for how deep their goods lie. Every
//! contract of a tier may be worked at once and in any order, a part at a
//! time, and the next tier opens when all of a tier are met. So what to do
//! next is always on one page, and nothing given is ever lost.

use serde::{Deserialize, Serialize};

use super::goods::Good;
use super::stock::Stock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContractId {
    FirstClaim,
    WorkingKit,
    Footing,
    SeaLegs,
    DeeperLungs,
    PowerUp,
    SlopeSurvey,
    FleetRefit,
    HeavyKeel,
    VentWorks,
    LongEars,
    DeepBreath,
    Lightfall,
    QuietWater,
    AbyssCharter,
}

/// A contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contract {
    pub id: ContractId,
    /// Its tier, from 1.
    pub tier: u32,
    pub title: &'static str,
    /// Why, in a line.
    pub note: &'static str,
    pub wants: &'static [(Good, u32)],
    pub pays: u32,
    /// The goods it opens to buy, to make, or both.
    pub opens: &'static [Good],
}

/// The tiers' names, from the first.
pub const TIERS: [&str; 5] = ["REEF", "SHELF", "SLOPE", "VENTS", "TRENCH"];

/// What is open before any contract is met.
pub const OPEN: &[Good] = &[
    Good::Plate,
    Good::Wire,
    Good::Glass,
    Good::Weave,
    Good::Medgel,
    Good::Flare,
    Good::Patch,
    Good::AirFlask,
    Good::Fins,
    Good::NoiseMaker,
    Good::Bait,
];

pub const CONTRACTS: &[Contract] = &[
    Contract {
        id: ContractId::FirstClaim,
        tier: 1,
        title: "First claim",
        note: "Show orbit the reef is worth a drop.",
        wants: &[(Good::Scrap, 6), (Good::Copper, 6)],
        pays: 120,
        opens: &[Good::SteelTank, Good::Satchel, Good::HandLamp],
    },
    Contract {
        id: ContractId::WorkingKit,
        tier: 1,
        title: "Working kit",
        note: "Prove the workshop, and get tools.",
        wants: &[(Good::Plate, 3), (Good::Wire, 3), (Good::Glass, 2)],
        // What the first boat costs.
        pays: 250,
        opens: &[Good::Tender, Good::Jetski, Good::Cutter, Good::BoltGun, Good::RibbedSuit],
    },
    Contract {
        id: ContractId::Footing,
        tier: 1,
        title: "Footing",
        note: "Leave to build on the seabed.",
        wants: &[(Good::Kelp, 8), (Good::Silica, 8), (Good::Plate, 4)],
        pays: 240,
        opens: &[Good::Foundation, Good::Room, Good::Tube, Good::Hatch, Good::Shaft, Good::Extractor],
    },
    Contract {
        id: ContractId::SeaLegs,
        tier: 2,
        title: "Sea legs",
        note: "A sub of your own, if you can feed it.",
        wants: &[(Good::Plate, 8), (Good::Wire, 6), (Good::Glass, 4)],
        pays: 450,
        opens: &[
            Good::Pike,
            Good::Torpedo,
            Good::RivetGun,
            Good::Floodlights,
            Good::Sentry,
            Good::Turret,
        ],
    },
    Contract {
        id: ContractId::DeeperLungs,
        tier: 2,
        title: "Deeper lungs",
        note: "Suits for the graveyard floor.",
        wants: &[(Good::Weave, 8), (Good::Biogel, 4)],
        pays: 350,
        opens: &[
            Good::TwinTank,
            Good::PlatedSuit,
            Good::Marlin,
            Good::Cell,
            Good::Tnt,
            Good::SuitBay,
            Good::Headlamp,
            Good::SpareLung,
            Good::Brace,
            Good::Bunk,
        ],
    },
    Contract {
        id: ContractId::PowerUp,
        tier: 2,
        title: "Power up",
        note: "Light and a workshop for the base.",
        wants: &[(Good::Wire, 8), (Good::Glass, 8), (Good::Biogel, 2)],
        pays: 400,
        opens: &[
            Good::Window,
            Good::Locker,
            Good::Fabricator,
            Good::Turbine,
            Good::BaseLamp,
            Good::PowerCells,
            Good::Magnet,
            Good::Rig,
        ],
    },
    Contract {
        id: ContractId::SlopeSurvey,
        tier: 3,
        title: "Slope survey",
        note: "Cobalt lies where the light stops.",
        wants: &[(Good::Cobalt, 10), (Good::Biogel, 6)],
        pays: 700,
        opens: &[
            Good::Alloy,
            Good::ArcLamp,
            Good::ShockLance,
            Good::CargoHarness,
            Good::DockPool,
            Good::ShoulderGun,
            Good::Booster,
            Good::KeelSection,
            Good::HullRing,
            Good::GreatDrive,
            Good::Uplink,
        ],
    },
    Contract {
        id: ContractId::FleetRefit,
        tier: 3,
        title: "Fleet refit",
        note: "Fit the crew for cold, deep water.",
        wants: &[(Good::Alloy, 6), (Good::Cell, 4)],
        pays: 1100,
        opens: &[
            Good::ThermalSuit,
            Good::CompositeTank,
            Good::PikePlating,
            Good::PikeHold,
            Good::HeavyCutter,
            Good::TwinScrews,
            Good::CellBank,
            Good::Scrap,
        ],
    },
    Contract {
        id: ContractId::HeavyKeel,
        tier: 3,
        title: "Heavy keel",
        note: "Make her main parts at a base's fabricator.",
        wants: &[(Good::KeelSection, 1), (Good::HullRing, 2), (Good::GreatDrive, 1)],
        pays: 2500,
        opens: &[
            Good::Grampus,
            Good::PlatingOne,
            Good::Hold,
            Good::Tubes,
            Good::Workshop,
            Good::Dome,
            Good::Walker,
            Good::Launcher,
        ],
    },
    Contract {
        id: ContractId::VentWorks,
        tier: 4,
        title: "Vent works",
        note: "Tap the heat, and plate the hull for it.",
        wants: &[(Good::Sulfur, 12), (Good::Alloy, 8)],
        pays: 2000,
        opens: &[
            Good::BrimstoneGun,
            Good::Warheads,
            Good::HeatTap,
            Good::PlatingTwo,
            Good::Medbay,
            Good::Reactor,
            Good::JoltCoil,
            Good::Muffler,
        ],
    },
    Contract {
        id: ContractId::LongEars,
        tier: 4,
        title: "Long ears",
        note: "Hear the deep before it hears you.",
        wants: &[(Good::Sulfur, 8), (Good::Cell, 8), (Good::Glass, 10)],
        pays: 2000,
        opens: &[Good::Sonar, Good::DockingBay, Good::JetFins, Good::ArcRing, Good::EchoMask],
    },
    Contract {
        id: ContractId::DeepBreath,
        tier: 4,
        title: "Deep breath",
        note: "A suit for the trench floor.",
        wants: &[(Good::Alloy, 10), (Good::Weave, 12), (Good::Sulfur, 6), (Good::Biogel, 10)],
        pays: 2400,
        opens: &[Good::AbyssalSuit, Good::Rebreather, Good::WalkerPlating],
    },
    Contract {
        id: ContractId::Lightfall,
        tier: 5,
        title: "Lightfall",
        note: "Bring up the first light of the trench.",
        wants: &[(Good::Lumen, 10), (Good::Alloy, 10)],
        pays: 4000,
        opens: &[Good::Core, Good::RailSpear, Good::PlatingThree, Good::SelfRepair],
    },
    Contract {
        id: ContractId::QuietWater,
        tier: 5,
        title: "Quiet water",
        note: "Cross the trench without waking it.",
        wants: &[(Good::Core, 4), (Good::Cell, 10)],
        pays: 5000,
        opens: &[Good::SilentDrive, Good::Decoys, Good::PikeRibs],
    },
    Contract {
        id: ContractId::AbyssCharter,
        tier: 5,
        title: "Abyss charter",
        note: "The sea is yours, signed and sealed.",
        wants: &[(Good::Core, 10), (Good::Alloy, 24), (Good::Sulfur, 16)],
        pays: 12000,
        opens: &[],
    },
];

impl ContractId {
    pub fn all() -> impl Iterator<Item = ContractId> {
        CONTRACTS.iter().map(|contract| contract.id)
    }

    pub fn contract(self) -> &'static Contract {
        &CONTRACTS[self as usize]
    }
}

/// The contract that opens a good, or None for one open from the start or
/// one that is only gathered. For what is gathered it opens the orders alone.
pub fn opened_by(good: Good) -> Option<ContractId> {
    CONTRACTS
        .iter()
        .find(|contract| contract.opens.contains(&good))
        .map(|contract| contract.id)
}

/// How the crew stands with the contracts: what has been sent up for each,
/// and those met.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contracts {
    pub given: std::collections::BTreeMap<ContractId, Stock>,
    pub met: std::collections::BTreeSet<ContractId>,
}

impl Contracts {
    /// The highest tier open, from 1.
    pub fn tier(&self) -> u32 {
        let mut tier = 1;
        while (tier as usize) < TIERS.len() && self.tier_met(tier) {
            tier += 1;
        }
        tier
    }

    fn tier_met(&self, tier: u32) -> bool {
        (CONTRACTS.iter())
            .filter(|contract| contract.tier == tier)
            .all(|contract| self.met.contains(&contract.id))
    }

    /// Whether there is nothing left to do of them.
    pub fn all_met(&self) -> bool {
        self.met.len() == CONTRACTS.len()
    }

    pub fn is_met(&self, id: ContractId) -> bool {
        self.met.contains(&id)
    }

    /// Whether goods may be sent up for it now.
    pub fn is_open(&self, id: ContractId) -> bool {
        !self.is_met(id) && id.contract().tier <= self.tier()
    }

    /// Whether the crew may buy or make a good.
    pub fn opened(&self, good: Good) -> bool {
        OPEN.contains(&good) || opened_by(good).is_some_and(|id| self.is_met(id))
    }

    pub fn given(&self, id: ContractId, good: Good) -> u32 {
        self.given.get(&id).map_or(0, |stock| stock.count(good))
    }

    /// What a contract still wants, a line a good.
    pub fn owed(&self, id: ContractId) -> Vec<(Good, u32)> {
        (id.contract().wants.iter())
            .map(|&(good, count)| (good, count.saturating_sub(self.given(id, good))))
            .filter(|(_, count)| *count > 0)
            .collect()
    }

    /// Take back what was sent up for a contract that no longer asks for it, as a save
    /// of an older release may have, and forget what it never had.
    pub fn refund(&mut self) -> Stock {
        let mut back = Stock::new();
        for (id, given) in &mut self.given {
            for (good, count) in given.lines().collect::<Vec<_>>() {
                let wants = id.contract().wants.iter().find(|(want, _)| *want == good).map_or(0, |(_, count)| *count);
                let over = count.saturating_sub(wants);
                if given.take(good, over) {
                    back.add(good, over);
                }
            }
        }
        self.given.retain(|_, given| !given.is_empty());
        back
    }

    /// Send up what `stores` has of what an open contract wants: how many
    /// pieces went, and whether that met it.
    pub fn give(&mut self, id: ContractId, stores: &mut Stock) -> (u32, bool) {
        if !self.is_open(id) {
            return (0, false);
        }
        let mut sent = 0;
        for (good, owed) in self.owed(id) {
            let count = owed.min(stores.count(good));
            if count > 0 && stores.take(good, count) {
                self.given.entry(id).or_default().add(good, count);
                sent += count;
            }
        }
        let met = self.owed(id).is_empty();
        if met {
            self.met.insert(id);
            self.given.remove(&id);
        }
        (sent, met)
    }
}
