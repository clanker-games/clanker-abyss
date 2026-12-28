//! What a craft is fitted with, and the numbers that gives it.
//!
//! Each kind of craft has [`slots`], each of one [`Sort`]. A [`Fitting`] goes
//! in a slot of its sort, on the kinds it is made for. What it does is an
//! [`Effect`], a table of `tuning.toml`, and [`Fits::stats`] is the one place
//! effects are applied.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The kinds of craft, as fittings know them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Class {
    /// The boat the crew starts on.
    Tender,
    /// The jetski, for one, on the water.
    Jetski,
    /// The first sub: small, for one or two.
    Pike,
    /// The large sub, with rooms to walk in.
    Grampus,
    /// The fishing boat.
    Marlin,
    /// The walking suit, for one on the sea floor.
    Walker,
    /// The rig, which takes none.
    Rig,
}

/// What a slot takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    Hull,
    Engine,
    Core,
    Lights,
    Sonar,
    Weapon,
    Store,
    Room,
    Bay,
}

impl Sort {
    pub const fn title(self) -> &'static str {
        match self {
            Sort::Hull => "HULL",
            Sort::Engine => "ENGINE",
            Sort::Core => "CORE",
            Sort::Lights => "LIGHTS",
            Sort::Sonar => "SONAR",
            Sort::Weapon => "WEAPON",
            Sort::Store => "STORE",
            Sort::Room => "ROOM",
            Sort::Bay => "BAY",
        }
    }
}

/// The slots of a kind, in the order the console lists them.
pub const fn slots(class: Class) -> &'static [Sort] {
    match class {
        Class::Tender => &[
            Sort::Hull,
            Sort::Engine,
            Sort::Lights,
            Sort::Sonar,
            Sort::Store,
            Sort::Room,
        ],
        Class::Jetski => &[Sort::Lights],
        // The two weapons came after v0.9, at the end.
        Class::Marlin => &[Sort::Hull, Sort::Engine, Sort::Lights, Sort::Weapon, Sort::Weapon],
        Class::Pike => &[
            Sort::Hull,
            Sort::Engine,
            Sort::Core,
            Sort::Lights,
            Sort::Sonar,
            Sort::Weapon,
            Sort::Store,
            // From v0.9 on, at the end: a save of before has one slot less, which
            // `Fits::grown` gives it.
            Sort::Weapon,
        ],
        Class::Grampus => &[
            Sort::Hull,
            Sort::Engine,
            Sort::Core,
            Sort::Lights,
            Sort::Sonar,
            Sort::Weapon,
            Sort::Weapon,
            Sort::Store,
            Sort::Store,
            Sort::Room,
            Sort::Room,
            Sort::Bay,
        ],
        Class::Rig => &[],
        Class::Walker => &[Sort::Hull, Sort::Core, Sort::Lights, Sort::Sonar, Sort::Weapon],
    }
}

/// A part bought or made and fitted in a slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fitting {
    #[serde(rename = "plating_1")]
    PlatingI,
    #[serde(rename = "plating_2")]
    PlatingII,
    #[serde(rename = "plating_3")]
    PlatingIII,
    PikePlating,
    PikeRibs,
    TwinScrews,
    SilentDrive,
    CellBank,
    Reactor,
    Floodlights,
    Sonar,
    Tubes,
    ArcRing,
    Decoys,
    Hold,
    PikeHold,
    Workshop,
    Medbay,
    DockingBay,
    RivetGun,
    Warheads,
    WalkerPlating,
    Launcher,
    /// The large sub mends herself, `craft/mender.rs`.
    SelfRepair,
}

impl Fitting {
    pub const ALL: [Fitting; 24] = [
        Fitting::PlatingI,
        Fitting::PlatingII,
        Fitting::PlatingIII,
        Fitting::PikePlating,
        Fitting::PikeRibs,
        Fitting::TwinScrews,
        Fitting::SilentDrive,
        Fitting::CellBank,
        Fitting::Reactor,
        Fitting::Floodlights,
        Fitting::Sonar,
        Fitting::Tubes,
        Fitting::ArcRing,
        Fitting::Decoys,
        Fitting::Hold,
        Fitting::PikeHold,
        Fitting::Workshop,
        Fitting::Medbay,
        Fitting::DockingBay,
        Fitting::RivetGun,
        Fitting::Warheads,
        Fitting::WalkerPlating,
        Fitting::Launcher,
        Fitting::SelfRepair,
    ];

    /// The sort of slot it goes in.
    pub const fn sort(self) -> Sort {
        match self {
            Fitting::PlatingI
            | Fitting::PlatingII
            | Fitting::PlatingIII
            | Fitting::PikePlating
            | Fitting::PikeRibs
            | Fitting::WalkerPlating => Sort::Hull,
            Fitting::TwinScrews | Fitting::SilentDrive => Sort::Engine,
            Fitting::CellBank | Fitting::Reactor => Sort::Core,
            Fitting::Floodlights => Sort::Lights,
            Fitting::Sonar => Sort::Sonar,
            Fitting::Tubes | Fitting::ArcRing | Fitting::Decoys | Fitting::RivetGun | Fitting::Warheads | Fitting::Launcher => Sort::Weapon,
            Fitting::Hold | Fitting::PikeHold => Sort::Store,
            Fitting::Workshop | Fitting::Medbay | Fitting::SelfRepair => Sort::Room,
            Fitting::DockingBay => Sort::Bay,
        }
    }

    /// Whether it is made for a kind of craft.
    pub const fn fits(self, class: Class) -> bool {
        match self {
            Fitting::PikePlating | Fitting::PikeRibs | Fitting::PikeHold | Fitting::RivetGun => {
                matches!(class, Class::Pike)
            }
            Fitting::WalkerPlating | Fitting::Launcher => matches!(class, Class::Walker),
            Fitting::PlatingII
            | Fitting::PlatingIII
            | Fitting::ArcRing
            | Fitting::Medbay
            | Fitting::DockingBay
            | Fitting::SelfRepair => matches!(class, Class::Grampus),
            Fitting::PlatingI => matches!(class, Class::Tender | Class::Grampus | Class::Marlin),
            Fitting::Hold | Fitting::Workshop => {
                matches!(class, Class::Tender | Class::Grampus)
            }
            Fitting::Reactor | Fitting::CellBank | Fitting::Decoys => {
                matches!(class, Class::Pike | Class::Grampus | Class::Walker)
            }
            Fitting::Tubes | Fitting::Warheads => matches!(class, Class::Pike | Class::Grampus | Class::Marlin),
            Fitting::TwinScrews => !matches!(class, Class::Jetski | Class::Walker | Class::Rig),
            Fitting::SilentDrive => !matches!(class, Class::Jetski | Class::Marlin | Class::Walker | Class::Rig),
            Fitting::Sonar => !matches!(class, Class::Jetski | Class::Marlin | Class::Rig),
            Fitting::Floodlights => !matches!(class, Class::Rig),
        }
    }

    /// The fitting it is laid over: a plating goes on the one before it and costs only
    /// what it adds, so one bought early is never wasted. What is fitted is the
    /// outermost, whose effect is that of all of them.
    pub const fn over(self) -> Option<Fitting> {
        match self {
            Fitting::PlatingII => Some(Fitting::PlatingI),
            Fitting::PlatingIII => Some(Fitting::PlatingII),
            Fitting::PikeRibs => Some(Fitting::PikePlating),
            _ => None,
        }
    }

    /// It, and all that lies under it.
    pub fn layers(self) -> impl Iterator<Item = Fitting> {
        std::iter::successors(Some(self), |layer| layer.over())
    }

    /// Its name, the same as the good Supply sells.
    pub const fn title(self) -> &'static str {
        match self {
            Fitting::PlatingI => "PLATING I",
            Fitting::PlatingII => "PLATING II",
            Fitting::PlatingIII => "PLATING III",
            Fitting::PikePlating => "PIKE PLATING",
            Fitting::PikeRibs => "PIKE RIBS",
            Fitting::TwinScrews => "TWIN SCREWS",
            Fitting::SilentDrive => "SILENT DRIVE",
            Fitting::CellBank => "CELL BANK",
            Fitting::Reactor => "REACTOR",
            Fitting::Floodlights => "FLOODLIGHTS",
            Fitting::Sonar => "SONAR",
            Fitting::Tubes => "TUBES",
            Fitting::ArcRing => "ARC RING",
            Fitting::Decoys => "DECOYS",
            Fitting::Hold => "HOLD",
            Fitting::PikeHold => "PIKE HOLD",
            Fitting::Workshop => "WORKSHOP",
            Fitting::Medbay => "MEDBAY",
            Fitting::DockingBay => "DOCKING BAY",
            Fitting::RivetGun => "RIVET GUN",
            Fitting::Warheads => "WARHEADS",
            Fitting::WalkerPlating => crate::walker::PLATING,
            Fitting::Launcher => "LAUNCHER",
            Fitting::SelfRepair => "SELF-REPAIR",
        }
    }

    /// What it does, in a line for the console.
    pub const fn note(self) -> &'static str {
        match self {
            Fitting::PlatingI => "rated deeper, takes more hits",
            Fitting::PlatingII => "over Plating I: to the vents",
            Fitting::PlatingIII => "over Plating II: to the trench floor",
            Fitting::PikePlating => "rated for the slope",
            Fitting::PikeRibs => "over Pike plating: to the trench floor",
            Fitting::TwinScrews => "faster, louder, drinks power",
            Fitting::SilentDrive => "far quieter, a touch slower",
            Fitting::CellBank => "twice the power kept",
            Fitting::Reactor => "makes power by itself",
            Fitting::Floodlights => "lamps that reach further",
            Fitting::Sonar => "a ping marks ore and creatures",
            Fitting::Tubes => "torpedoes, more in the racks",
            Fitting::ArcRing => "shocks all within 13 m of the hull",
            Fitting::Decoys => "a noise to chase, not you",
            Fitting::Hold => "room for more cargo",
            Fitting::PikeHold => "a second ore basket",
            Fitting::Workshop => "a bench to craft at sea",
            Fitting::Medbay => "mends divers aboard",
            Fitting::DockingBay => "carries a Pike in the belly",
            Fitting::RivetGun => "a fast gun, runs on power",
            Fitting::Warheads => "torpedoes burst wider and harder",
            Fitting::WalkerPlating => "rated for the trench floor",
            Fitting::Launcher => "small torpedoes, off its shoulder",
            Fitting::SelfRepair => "welds and mends slowly, on power",
        }
    }
}

/// A craft's numbers: a kind's own in `tuning.toml`, or those with everything
/// fitted, from [`Fits::stats`].
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stats {
    /// Units per second ahead at full power, and up or down.
    pub speed: f32,
    pub lift: f32,
    /// Its hull whole, and the depth it is rated for, in units.
    pub hull: i32,
    pub rated: f32,
    /// The power it keeps, what it makes a second, and what it uses a second
    /// at full speed.
    pub power: f32,
    pub makes: f32,
    pub uses: f32,
    /// How loud it runs, 1 being the small sub plain.
    pub noise: f32,
    /// How far its lamps reach, and its sonar's ping; 0 for none.
    pub lamp: f32,
    pub sonar: f32,
    /// The pieces of cargo its hold takes, and the torpedoes its racks do.
    pub hold: u32,
    pub torpedoes: u32,
    /// The torpedoes on the ball of a MARLIN, whose racks hold depth charges.
    #[serde(default)]
    pub tubes: u32,
}

/// What a fitting changes: a share of a number, or so much more of it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Effect {
    pub speed_by: f32,
    pub uses_by: f32,
    pub noise_by: f32,
    pub power_by: f32,
    pub lamp_by: f32,
    pub hull: i32,
    pub rated: f32,
    pub makes: f32,
    pub sonar: f32,
    pub hold: u32,
    pub torpedoes: u32,
}

impl Default for Effect {
    fn default() -> Self {
        Effect {
            speed_by: 1.0,
            uses_by: 1.0,
            noise_by: 1.0,
            power_by: 1.0,
            lamp_by: 1.0,
            hull: 0,
            rated: 0.0,
            makes: 0.0,
            sonar: 0.0,
            hold: 0,
            torpedoes: 0,
        }
    }
}

/// Every fitting's effect, by its name.
pub type Effects = BTreeMap<Fitting, Effect>;

/// Why a fitting does not go in a slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoFit {
    NoSlot,
    WrongSort,
    WrongClass,
    /// One is enough: a second of it does nothing.
    Already,
}

impl NoFit {
    pub const fn why(self) -> &'static str {
        match self {
            NoFit::NoSlot => "no such slot",
            NoFit::WrongSort => "wrong slot for it",
            NoFit::WrongClass => "not made for this craft",
            NoFit::Already => "one is fitted already",
        }
    }
}

/// What is in each of a craft's slots.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fits {
    pub class: Class,
    pub slots: Vec<Option<Fitting>>,
}

impl Fits {
    /// Every slot empty.
    pub fn bare(class: Class) -> Fits {
        Fits {
            class,
            slots: vec![None; slots(class).len()],
        }
    }

    /// It with the slots its kind has now: one of an older save may have fewer, and
    /// new ones come at the end.
    pub fn grown(mut self) -> Fits {
        let most = slots(self.class).len();
        self.slots.resize(self.slots.len().max(most), None);
        self
    }

    pub fn has(&self, fitting: Fitting) -> bool {
        self.slots.contains(&Some(fitting))
    }

    /// Whether a fitting may go in a slot, whatever is in it now.
    pub fn may(&self, slot: usize, fitting: Fitting) -> Result<(), NoFit> {
        let sort = slots(self.class).get(slot).ok_or(NoFit::NoSlot)?;
        if !fitting.fits(self.class) {
            return Err(NoFit::WrongClass);
        }
        if fitting.sort() != *sort {
            return Err(NoFit::WrongSort);
        }
        // A second hold holds more; a second of anything else is wasted.
        let twice = (self.slots.iter().enumerate())
            .any(|(at, held)| at != slot && *held == Some(fitting));
        if twice && fitting != Fitting::Hold {
            return Err(NoFit::Already);
        }
        Ok(())
    }

    /// The parts that go in to have `fitting` in a slot, those that lie under it with
    /// it, and the parts that come out. What stays where it is is in neither.
    pub fn change(&self, slot: usize, fitting: Fitting) -> (Vec<Fitting>, Vec<Fitting>) {
        let held: Vec<Fitting> = self.slots.get(slot).copied().flatten().into_iter().flat_map(Fitting::layers).collect();
        let takes = fitting.layers().filter(|layer| !held.contains(layer)).collect();
        let gives = held.iter().copied().filter(|layer| !fitting.layers().any(|own| own == *layer)).collect();
        (takes, gives)
    }

    /// Fit it, and give back what was in the slot.
    pub fn put(&mut self, slot: usize, fitting: Fitting) -> Result<Option<Fitting>, NoFit> {
        self.may(slot, fitting)?;
        Ok(self.slots[slot].replace(fitting))
    }

    /// Take out what is in a slot.
    pub fn take(&mut self, slot: usize) -> Option<Fitting> {
        self.slots.get_mut(slot).and_then(Option::take)
    }

    /// The craft's numbers with everything fitted, from its kind's own.
    pub fn stats(&self, own: &Stats, effects: &Effects) -> Stats {
        let mut stats = *own;
        for effect in (self.slots.iter().flatten()).filter_map(|fitting| effects.get(fitting)) {
            stats.speed *= effect.speed_by;
            stats.lift *= effect.speed_by;
            stats.uses *= effect.uses_by;
            stats.noise *= effect.noise_by;
            stats.power *= effect.power_by;
            stats.lamp *= effect.lamp_by;
            stats.hull += effect.hull;
            stats.rated += effect.rated;
            stats.makes += effect.makes;
            stats.sonar += effect.sonar;
            stats.hold += effect.hold;
            // On a fishing boat they go on the ball, half as many as in a sub.
            if self.class == Class::Marlin {
                stats.tubes += effect.torpedoes / 2;
            } else {
                stats.torpedoes += effect.torpedoes;
            }
        }
        stats
    }

    /// The first thing wrong with what is fitted.
    pub fn check(&self) -> Result<(), String> {
        let sorts = slots(self.class);
        if sorts.len() != self.slots.len() {
            return Err(format!(
                "{} slots on a {:?}, which has {}",
                self.slots.len(),
                self.class,
                sorts.len()
            ));
        }
        for (slot, fitting) in self.slots.iter().enumerate() {
            if let Some(fitting) = fitting
                && let Err(problem) = self.may(slot, *fitting)
            {
                return Err(format!(
                    "{} in slot {slot} of a {:?}: {}",
                    fitting.title(),
                    self.class,
                    problem.why()
                ));
            }
        }
        Ok(())
    }
}
