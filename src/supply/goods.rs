//! The goods: everything the crew gathers, makes, buys or fits, one list of
//! plain data. A good's title, its kind, what it weighs in a pack, what orbit
//! pays for it and what it costs to have dropped are all here; what opens it
//! is in [`super::contracts`], and what it is made of in [`super::craft`].

use serde::{Deserialize, Serialize};

use crate::base::parts::Part as BasePart;
use crate::craft::fit::Fitting as CraftFitting;

/// A good, by name. The order is the order lists show them in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Good {
    // Gathered.
    Scrap,
    Kelp,
    Silica,
    Copper,
    Garnet,
    Jade,
    Cobalt,
    Sulfur,
    Lumen,
    Biogel,
    // Made at a workshop, and what contracts and recipes ask for.
    Plate,
    Wire,
    Glass,
    Weave,
    Cell,
    Alloy,
    Core,
    // Used up in the field.
    Medgel,
    AirFlask,
    Flare,
    Patch,
    Torpedo,
    /// What a maw leaves: it calls the giant squid.
    // Worn and carried by a diver.
    RibbedSuit,
    PlatedSuit,
    ThermalSuit,
    AbyssalSuit,
    SteelTank,
    TwinTank,
    CompositeTank,
    Rebreather,
    Fins,
    JetFins,
    HandLamp,
    ArcLamp,
    Satchel,
    CargoHarness,
    Cutter,
    HeavyCutter,
    BoltGun,
    ShockLance,
    RailSpear,
    // Vessels, and what they are fitted with.
    Jetski,
    Pike,
    Grampus,
    PikePlating,
    PikeRibs,
    PikeHold,
    PlatingOne,
    PlatingTwo,
    PlatingThree,
    Hold,
    Tubes,
    Workshop,
    Medbay,
    Sonar,
    DockingBay,
    SilentDrive,
    Decoys,
    TwinScrews,
    CellBank,
    Reactor,
    Floodlights,
    ArcRing,
    // Parts of a base.
    Foundation,
    Room,
    Tube,
    Shaft,
    Hatch,
    Window,
    Brace,
    Locker,
    Bunk,
    Fabricator,
    PowerCells,
    Turbine,
    BaseLamp,
    Dome,
    DockPool,
    HeatTap,
    Sentry,
    SuitBay,
    // Fitted to a suit, at a suit bay: `rig.rs`.
    Headlamp,
    EchoMask,
    ShoulderGun,
    JoltCoil,
    Booster,
    SpareLung,
    Magnet,
    Muffler,
    // From v0.9 on, at the end: a save names a good, but an icon goes by its place.
    NoiseMaker,
    Tnt,
    BrimstoneGun,
    RivetGun,
    Warheads,
    // The fishing boat's: herself, what the big bait is, and what her hunts bring.
    Marlin,
    Bait,
    Catch,
    // What works on the seabed by itself.
    Extractor,
    Turret,
    Rig,
    // The main parts of a large sub, made at a base.
    KeelSection,
    HullRing,
    GreatDrive,
    // What came later goes at the end.
    Walker,
    WalkerPlating,
    /// A base's uplink to orbit.
    Uplink,
    Launcher,
    SelfRepair,
    /// The first boat, which a crew buys once.
    Tender,
}

/// What a good is for, which says where it may go and which page lists it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Class {
    /// Gathered from the sea.
    Raw,
    /// Made at a workshop.
    Part,
    /// Carried in a pack and used up.
    Field,
    /// Worn by one diver.
    Gear,
    /// A boat or a sub: it comes down by itself, in a cradle.
    Vessel,
    /// Fitted to a vessel.
    Fitting,
    /// Placed on the seabed.
    Base,
    /// Fitted to a diver's suit, at a suit bay.
    Attachment,
}

impl Class {
    pub const fn title(self) -> &'static str {
        match self {
            Class::Raw => "RAW GOODS",
            Class::Part => "PARTS",
            Class::Field => "FIELD GEAR",
            Class::Gear => "DIVE GEAR",
            Class::Vessel => "VESSELS",
            Class::Fitting => "FITTINGS",
            Class::Base => "BASE PARTS",
            Class::Attachment => "ATTACHMENTS",
        }
    }
}

/// A line of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct About {
    pub good: Good,
    pub title: &'static str,
    /// What it does, in a line that fits a page.
    pub note: &'static str,
    pub class: Class,
    /// The places of a pack one takes. 0 for what no diver carries.
    pub bulk: u32,
    /// The credits orbit pays for one; 0 for what orbit does not take back.
    pub worth: u32,
    /// The credits one costs, dropped; 0 for what is not sold.
    pub price: u32,
}

const fn about(
    good: Good,
    title: &'static str,
    class: Class,
    (bulk, worth, price): (u32, u32, u32),
    note: &'static str,
) -> About {
    About {
        good,
        title,
        note,
        class,
        bulk,
        worth,
        price,
    }
}

use Class::{Attachment, Base, Fitting, Gear, Part, Raw, Vessel};

/// Every good, in the order of [`Good`], which a test holds.
pub const GOODS: &[About] = &[
    about(Good::Scrap, "Scrap", Raw, (1, 3, 5), "Torn hull metal. Makes plate."),
    about(Good::Kelp, "Kelp", Raw, (1, 3, 0), "Tough fiber. Makes weave."),
    about(Good::Silica, "Silica", Raw, (1, 3, 0), "Clean sand crystal. Makes glass."),
    about(Good::Copper, "Copper", Raw, (1, 6, 0), "Reef ore. Makes wire."),
    about(Good::Garnet, "Garnet", Raw, (1, 9, 0), "Red stone. Grinds lenses and hard edges."),
    about(Good::Jade, "Jade", Raw, (1, 22, 0), "Tough green stone. Turns teeth and shocks."),
    about(Good::Cobalt, "Cobalt", Raw, (1, 30, 0), "Ore of the slope. Makes alloy."),
    about(Good::Sulfur, "Sulfur", Raw, (1, 24, 0), "Yellow crust from the vents. It burns."),
    about(Good::Lumen, "Lumen", Raw, (1, 70, 0), "Glowing ore of the trench. Makes cores."),
    about(Good::Biogel, "Biogel", Raw, (1, 14, 0), "What is left of a creature. Makes cells."),
    about(Good::Plate, "Plate", Part, (1, 9, 18), "Rolled scrap, for hulls and frames."),
    about(Good::Wire, "Wire", Part, (1, 14, 28), "Drawn copper, for anything with power."),
    about(Good::Glass, "Glass", Part, (1, 9, 18), "Pressed silica, for lamps and ports."),
    about(Good::Weave, "Weave", Part, (1, 9, 18), "Woven kelp, for suits and straps."),
    about(Good::Cell, "Cell", Part, (1, 34, 70), "A charge that keeps under water."),
    about(Good::Alloy, "Alloy", Part, (1, 76, 150), "Cobalt and plate. It holds at depth."),
    about(Good::Core, "Core", Part, (1, 200, 0), "Lumen in glass. It never runs down."),
    about(Good::Medgel, "Medgel", Class::Field, (1, 8, 30), "Mends half of a diver's health."),
    about(Good::AirFlask, "Air flask", Class::Field, (1, 6, 24), "40 more seconds of air."),
    about(Good::Flare, "Flare", Class::Field, (1, 3, 12), "Small hunters keep away while it burns."),
    about(Good::Patch, "Patch kit", Class::Field, (1, 8, 30), "Mends a hull or a wall."),
    about(Good::Torpedo, "Torpedo", Class::Field, (2, 6, 24), "For a sub's tubes. It turns after hunters."),
    about(Good::RibbedSuit, "Ribbed suit", Gear, (2, 60, 260), "Dive to 25 m. Turns a small bite."),
    about(Good::PlatedSuit, "Plated suit", Gear, (3, 180, 750), "Dive to 40 m. Hard to bite through."),
    about(Good::ThermalSuit, "Thermal suit", Gear, (3, 350, 1400), "Dive to 82 m. Warm in the cold."),
    about(Good::AbyssalSuit, "Abyssal suit", Gear, (4, 1100, 4800), "Dive to 137 m, the trench's floor."),
    about(Good::SteelTank, "Steel tank", Gear, (2, 20, 100), "75 seconds of air."),
    about(Good::TwinTank, "Twin tank", Gear, (2, 80, 390), "Two minutes of air."),
    about(Good::CompositeTank, "Composite tank", Gear, (2, 220, 1050), "Three and a half minutes of air."),
    about(Good::Rebreather, "Rebreather", Gear, (2, 700, 3400), "Six minutes of air, and no bubbles."),
    about(Good::Fins, "Fins", Gear, (1, 15, 60), "Swim a quarter faster."),
    about(Good::JetFins, "Jet fins", Gear, (1, 200, 850), "Swim more than half as fast again."),
    about(Good::HandLamp, "Hand lamp", Gear, (1, 15, 60), "Light for a dusk dive."),
    about(Good::ArcLamp, "Arc lamp", Gear, (1, 170, 700), "A lamp: a long white beam. No weapon."),
    about(Good::Satchel, "Satchel", Gear, (1, 20, 80), "Carry 8 more."),
    about(Good::CargoHarness, "Cargo harness", Gear, (1, 140, 600), "Carry 20 more."),
    about(Good::Cutter, "Cutter", Gear, (1, 40, 160), "Cuts ore fast, and loud."),
    about(Good::HeavyCutter, "Heavy cutter", Gear, (2, 260, 1100), "Cuts any ore, twice as fast."),
    about(Good::BoltGun, "Bolt gun", Gear, (1, 50, 220), "A quick, light shot."),
    about(Good::ShockLance, "Shock lance", Gear, (1, 180, 780), "Strikes at 8 m, and stuns for two seconds."),
    about(Good::RailSpear, "Rail spear", Gear, (2, 480, 2000), "One shot through anything."),
    about(Good::Jetski, "Jetski", Vessel, (0, 0, 400), "Fast over the water. Hooks to the boat."),
    about(Good::Pike, "Pike", Vessel, (0, 0, 1200), "A quick little sub with tubes."),
    about(Good::Grampus, "Grampus", Vessel, (0, 0, 4000), "A great sub to live in. Walk its decks."),
    about(Good::PikePlating, "Pike plating", Fitting, (0, 0, 700), "The Pike goes down the slope."),
    about(Good::PikeRibs, "Pike ribs", Fitting, (0, 0, 2900), "Over Pike plating: to the trench floor."),
    about(Good::PikeHold, "Pike hold", Fitting, (0, 0, 500), "A second ore basket for the Pike."),
    about(Good::PlatingOne, "Plating I", Fitting, (0, 0, 900), "A hull goes deeper and takes more hits."),
    about(Good::PlatingTwo, "Plating II", Fitting, (0, 0, 1300), "Over Plating I. The Grampus to the vents."),
    about(Good::PlatingThree, "Plating III", Fitting, (0, 0, 2300), "Over Plating II: to the trench floor."),
    about(Good::Hold, "Cargo hold", Fitting, (0, 0, 800), "Room aboard for more cargo."),
    about(Good::Tubes, "Torpedo tubes", Fitting, (0, 0, 1100), "Torpedoes for a sub or the Marlin's ball."),
    about(Good::Workshop, "Workshop", Fitting, (0, 0, 900), "A bench aboard: make goods at sea."),
    about(Good::Medbay, "Medbay", Fitting, (0, 0, 1400), "Divers heal aboard."),
    about(Good::Sonar, "Sonar", Fitting, (0, 0, 1500), "A ping marks ore and creatures."),
    about(Good::DockingBay, "Docking bay", Fitting, (0, 0, 2400), "Carries a Pike in its belly."),
    about(Good::SilentDrive, "Silent drive", Fitting, (0, 0, 3200), "Run past what hunts by ear."),
    about(Good::Decoys, "Decoys", Fitting, (0, 0, 1600), "A noise to chase that is not you."),
    about(Good::TwinScrews, "Twin screws", Fitting, (0, 0, 850), "Faster, louder, and it drinks power."),
    about(Good::CellBank, "Cell bank", Fitting, (0, 0, 650), "Keeps twice the power."),
    about(Good::Reactor, "Reactor", Fitting, (0, 0, 2800), "Makes power by itself."),
    about(Good::Floodlights, "Floodlights", Fitting, (0, 0, 300), "Lamps that reach further."),
    about(Good::ArcRing, "Arc ring", Fitting, (0, 0, 1900), "For the Grampus: shocks all within 13 m."),
    about(Good::Foundation, "Foundation", Base, (0, 0, 80), "Level footing for a base."),
    about(Good::Room, "Room", Base, (0, 0, 160), "Dry, with air to breathe."),
    about(Good::Tube, "Tube", Base, (0, 0, 60), "Joins whatever is beside it."),
    about(Good::Shaft, "Shaft", Base, (0, 0, 90), "A ladder to the shaft above or below."),
    about(Good::Hatch, "Hatch", Base, (0, 0, 50), "The way in and out."),
    about(Good::Window, "Window", Base, (0, 0, 70), "See who is outside."),
    about(Good::Brace, "Brace", Base, (0, 0, 110), "Strength against the depth."),
    about(Good::Locker, "Locker", Base, (0, 0, 90), "The crew's stores, at your base."),
    about(Good::Bunk, "Bunk", Base, (0, 0, 120), "Wake here after a loss."),
    about(Good::Fabricator, "Fabricator", Base, (0, 0, 260), "A workshop for a base."),
    about(Good::PowerCells, "Power cells", Base, (0, 0, 180), "Keeps more power."),
    about(Good::Turbine, "Turbine", Base, (0, 0, 240), "Power from the current."),
    about(Good::BaseLamp, "Lamp", Base, (0, 0, 60), "Lights the water round a base."),
    about(Good::Dome, "Dome", Base, (0, 0, 420), "Glass all round. Weak in the deep."),
    about(Good::DockPool, "Dock pool", Base, (0, 0, 1200), "Berth and mend a Pike under water."),
    about(Good::HeatTap, "Heat tap", Base, (0, 0, 1800), "Strong power, from a vent."),
    about(Good::Sentry, "Sentry", Base, (0, 0, 380), "Shoots what hunts near a base."),
    about(Good::SuitBay, "Suit bay", Base, (0, 0, 420), "A room that fits things to your suit."),
    about(Good::Headlamp, "Headlamp", Attachment, (0, 0, 0), "A wide light that leaves the lamp free."),
    about(Good::EchoMask, "Echo mask", Attachment, (0, 0, 0), "Marks ore and creatures round you."),
    about(Good::ShoulderGun, "Shoulder gun", Attachment, (0, 0, 0), "Shoots by itself at what hunts you."),
    about(Good::JoltCoil, "Jolt coil", Attachment, (0, 0, 0), "Stuns what bites you, now and then."),
    about(Good::Booster, "Booster", Attachment, (0, 0, 0), "A short, hard push, then it refills."),
    about(Good::SpareLung, "Spare lung", Attachment, (0, 0, 0), "30 seconds more when the tank is dry."),
    about(Good::Magnet, "Magnet", Attachment, (0, 0, 0), "Loose goods near you come to you."),
    about(Good::Muffler, "Muffler", Attachment, (0, 0, 0), "Your tools are heard half as far."),
    about(Good::NoiseMaker, "Noise maker", Class::Field, (1, 6, 18), "Throw it. Hunters go for it, not you."),
    about(Good::Tnt, "TNT", Class::Field, (1, 18, 60), "Throw it and swim. 12 m of blast."),
    about(Good::BrimstoneGun, "Brimstone gun", Gear, (2, 320, 1400), "Sulfur slugs that burst where they hit."),
    about(Good::RivetGun, "Rivet gun", Fitting, (0, 0, 600), "A fast gun for the Pike. Runs on power."),
    about(Good::Warheads, "Sulfur warheads", Fitting, (0, 0, 1500), "Torpedoes burst wider and harder."),
    about(Good::Marlin, "Marlin", Vessel, (0, 0, 1600), "A fishing boat with guns. Call them up."),
    about(Good::Bait, "Maw heart", Class::Field, (3, 60, 0), "Bait. The giant squid comes for it."),
    about(Good::Catch, "Prime catch", Raw, (1, 30, 0), "What a hunt from the Marlin brings in."),
    about(Good::Extractor, "Extractor", Base, (0, 0, 280), "Cuts ore by itself. Its hum calls hunters."),
    about(Good::Turret, "Turret", Base, (0, 0, 260), "A gun for the seabed. Plate loads it."),
    about(Good::Rig, "Drill rig", Base, (0, 0, 950), "Cuts all ore near a base, on its power."),
    about(Good::KeelSection, "Keel section", Part, (4, 360, 0), "The back of a Grampus. Made at a base."),
    about(Good::HullRing, "Hull ring", Part, (4, 210, 0), "A rib of a Grampus. Made at a base."),
    about(Good::GreatDrive, "Great drive", Part, (4, 290, 0), "What turns her screw. Made at a base."),
    about(Good::Walker, crate::walker::TITLE, Vessel, (0, 0, 2600), "Walks the sea floor. Fist, drill and jets."),
    about(Good::WalkerPlating, crate::walker::PLATING_TITLE, Fitting, (0, 0, 2200), "The suit walks the trench floor."),
    about(Good::Uplink, "Uplink", Base, (0, 0, 600), "Order and sell from a base, by a cable."),
    about(Good::Launcher, "Suit launcher", Fitting, (0, 0, 800), "Small torpedoes for the Gurnard."),
    about(Good::SelfRepair, "Self-repair", Fitting, (0, 0, 3600), "The Grampus welds and mends herself, slowly."),
    about(Good::Tender, "Tender", Vessel, (0, 0, 250), "A boat to live on. Dive and sail from her."),
];

impl Good {
    /// Every good, in order.
    pub fn all() -> impl Iterator<Item = Good> {
        GOODS.iter().map(|about| about.good)
    }

    pub fn about(self) -> &'static About {
        &GOODS[self as usize]
    }

    pub fn title(self) -> &'static str {
        self.about().title
    }

    pub fn class(self) -> Class {
        self.about().class
    }

    /// The places of a pack one takes.
    pub fn bulk(self) -> u32 {
        self.about().bulk
    }

    /// Whether a diver can carry it.
    pub fn carried(self) -> bool {
        self.bulk() > 0
    }

    /// Whether only the MARLIN's hunts bring it: it lies nowhere in the sea, and nothing
    /// is made of it.
    pub const fn hunted(self) -> bool {
        matches!(self, Good::Bait | Good::Catch)
    }

    /// What it is to a craft, for a fitting.
    pub const fn fitting(self) -> Option<CraftFitting> {
        Some(match self {
            Good::PikePlating => CraftFitting::PikePlating,
            Good::PikeRibs => CraftFitting::PikeRibs,
            Good::PikeHold => CraftFitting::PikeHold,
            Good::PlatingOne => CraftFitting::PlatingI,
            Good::PlatingTwo => CraftFitting::PlatingII,
            Good::PlatingThree => CraftFitting::PlatingIII,
            Good::Hold => CraftFitting::Hold,
            Good::Tubes => CraftFitting::Tubes,
            Good::Workshop => CraftFitting::Workshop,
            Good::Medbay => CraftFitting::Medbay,
            Good::Sonar => CraftFitting::Sonar,
            Good::DockingBay => CraftFitting::DockingBay,
            Good::SilentDrive => CraftFitting::SilentDrive,
            Good::Decoys => CraftFitting::Decoys,
            Good::TwinScrews => CraftFitting::TwinScrews,
            Good::CellBank => CraftFitting::CellBank,
            Good::Reactor => CraftFitting::Reactor,
            Good::Floodlights => CraftFitting::Floodlights,
            Good::ArcRing => CraftFitting::ArcRing,
            Good::RivetGun => CraftFitting::RivetGun,
            Good::Warheads => CraftFitting::Warheads,
            Good::WalkerPlating => CraftFitting::WalkerPlating,
            Good::Launcher => CraftFitting::Launcher,
            Good::SelfRepair => CraftFitting::SelfRepair,
            _ => return None,
        })
    }

    /// The good it is laid over, for a plating, and is of no use without.
    pub fn over(self) -> Option<Good> {
        self.fitting().and_then(CraftFitting::over).and_then(Good::of_fitting)
    }

    /// What it is to a base, for a part of one.
    pub const fn base_part(self) -> Option<BasePart> {
        Some(match self {
            Good::Foundation => BasePart::Foundation,
            Good::Room => BasePart::Room,
            Good::Tube => BasePart::Tube,
            Good::Shaft => BasePart::Shaft,
            Good::Hatch => BasePart::Hatch,
            Good::Window => BasePart::Window,
            Good::Brace => BasePart::Brace,
            Good::Locker => BasePart::Locker,
            Good::Bunk => BasePart::Bunk,
            Good::Fabricator => BasePart::Fabricator,
            Good::PowerCells => BasePart::Cells,
            Good::Turbine => BasePart::Turbine,
            Good::BaseLamp => BasePart::Lamp,
            Good::Dome => BasePart::Dome,
            Good::DockPool => BasePart::DockPool,
            Good::HeatTap => BasePart::HeatTap,
            Good::Sentry => BasePart::Sentry,
            Good::SuitBay => BasePart::SuitBay,
            Good::Extractor => BasePart::Extractor,
            Good::Turret => BasePart::Turret,
            Good::Rig => BasePart::Rig,
            Good::Uplink => BasePart::Uplink,
            _ => return None,
        })
    }

    /// The good a piece of ore is.
    pub const fn of_ore(ore: crate::seabed::Ore) -> Good {
        use crate::seabed::Ore;
        match ore {
            Ore::Scrap => Good::Scrap,
            Ore::Kelp => Good::Kelp,
            Ore::Silica => Good::Silica,
            Ore::Copper => Good::Copper,
            Ore::Garnet => Good::Garnet,
            Ore::Jade => Good::Jade,
            Ore::Cobalt => Good::Cobalt,
            Ore::Sulfur => Good::Sulfur,
            Ore::Lumen => Good::Lumen,
        }
    }

    /// The good a fitting, or a part of a base, is bought as.
    pub fn of_fitting(fitting: CraftFitting) -> Option<Good> {
        Good::all().find(|good| good.fitting() == Some(fitting))
    }

    pub fn of_part(part: BasePart) -> Option<Good> {
        Good::all().find(|good| good.base_part() == Some(part))
    }
}
