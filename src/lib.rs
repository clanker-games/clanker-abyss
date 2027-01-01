//! Abyss: a crew of up to four divers on a boat, seen in 3D. They dive
//! for ore, the noise of cutting it calls the creatures of its depth, and
//! they fight those off. The deeper the water, the richer the ore and the
//! harder what guards it. What is brought aboard is banked, and buys more.
//!
//! Each part is a module: [`crew`] the divers, [`craft`] whatever they board,
//! drive or walk in, [`boat`] and [`sub`] two kinds of it, [`seabed`] the
//! floor and what stands on it, [`life`] the creatures, [`mining`] the ore,
//! the cutters and their noise, [`arms`] torpedoes, [`water`] the water's
//! look, [`supply`] all that is bought, made, carried and worn, [`save`] what is kept between sessions, and [`hud`] what is
//! drawn over the scene. This file holds the state, the tuning, the events
//! and the order of a step.
//!
//! Its tuning is `tuning.toml`, its asset files are in `assets/`, and its
//! tests are in `tests/`. `cargo sim` runs it headless; `cargo play` opens
//! its window.

pub mod arms;
pub mod base;
pub mod beasts;
pub mod boat;
pub mod calm;
pub mod chart;
pub mod compass;
pub mod crabs;
pub mod craft;
pub mod crew;
pub mod dens;
pub mod figure;
pub mod finds;
pub mod gait;
pub mod gardens;
pub mod ground;
pub mod giants;
pub mod haul;
pub mod heights;
pub mod hud;
pub mod hulls;
pub mod hunt;
pub mod icons;
pub mod jetski;
pub mod lamps;
pub mod keys;
pub mod landmarks;
pub mod lessons;
pub mod letters;
pub mod leviathans;
pub mod life;
pub mod marlin;
pub mod marks;
pub mod menu;
pub mod mining;
pub mod motion;
pub mod night;
pub mod passage;
pub mod patches;
pub mod pieces;
pub mod pins;
pub mod puffs;
pub mod rig;
pub mod rim;
pub mod save;
pub mod seabed;
pub mod sharks;
pub mod shoals;
pub mod shore;
pub mod sites;
pub mod squid;
pub mod stirs;
pub mod sub;
pub mod supply;
pub mod surface;
pub mod thrown;
pub mod vessels;
pub mod voices;
pub mod walker;
pub mod water;
pub mod ways;
pub mod work;
pub mod works;
pub mod wreck;

use std::f32::consts::PI;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use arms::{Arms, ArmsTuning, Shot, Torpedo, TorpedoTuning};
use boat::BoatTuning;
use craft::dock;
use craft::fit::Fitting;
use craft::{Craft, CraftKind, Crafts, Part};
use crew::{At, Crew, DiverTuning, Prompt, SEATS, SWIM_TOP};
use calm::Bulk;
use crabs::Which;
use life::{Around, Bite, Kind, Life, LifeTuning, Prey, Quarry};
use mining::{Cutter, LaserTuning, Mining};
use motion::Motions;
use passage::{Close, Eyes};
use jetski::Wakes;
use shoals::Alarms;
use stirs::Stirs;
use leviathans::Does;
use shore::Went;
use vessels::doors::Slides;
use seabed::{DEEPEST, Ore, START_BOAT, Zone};
use sub::{CameraTuning, SubTuning};
use supply::goods::Good;
use supply::{Supply, SupplyEvent, SupplyTuning};
use thrown::Throw;
use water::{Bubble, Side, WaterTuning};
use ways::facing;

/// The canvas: a scene wants the room.
pub const CANVAS_SIZE: (u32, u32) = (640, 360);

/// Where a game begins: the crew comes aboard the rig as their seats are taken, and
/// has no boat yet. In every other start they have one.
pub const START: &str = "platform";
/// The same on the boat, some time later. Any start but these two is a scenario of
/// [`World::stage`].
pub const BOAT: &str = "boat";

/// The numbers a person tunes while watching, a table a system.
///
/// `tuning.toml` is the only place the values live. It is embedded here as the
/// default, `play` watches it on disk, and `sim` replaces or overrides it per run.
///
/// A shared world is opened with the tuning it was made with, which has nothing of
/// what came after it. So a field that is new since a release takes today's number
/// where it is missing, by `serde(default)`: without that the world never opens.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    /// Where the game starts: `platform`, `boat`, or a scenario of [`World::stage`].
    pub start: String,
    /// Which release's numbers these are, counted up by each that changes some. A
    /// shared world keeps the tuning it was made with, and one of an older edition
    /// is opened with today's instead: [`World::from_kept`].
    #[serde(default)]
    pub edition: u32,
    pub diver: DiverTuning,
    pub boat: BoatTuning,
    /// From v0.4 on, as `vessels.jetski` is.
    #[serde(default = "jetski::handling_since_v0_4")]
    pub jetski: jetski::JetskiTuning,
    /// From v0.9 on.
    #[serde(default = "marlin::tuning_since")]
    pub marlin: marlin::MarlinTuning,
    pub sub: SubTuning,
    /// The walking suit's: a world made before has today's.
    #[serde(default = "walker::since_v0_9")]
    pub walker: walker::WalkerTuning,
    pub camera: CameraTuning,
    pub water: WaterTuning,
    #[serde(default = "lamps::since_v0_4")]
    pub lamps: lamps::LampTuning,
    pub laser: LaserTuning,
    pub torpedo: TorpedoTuning,
    pub life: LifeTuning,
    pub supply: SupplyTuning,
    pub moves: figure::MoveTuning,
    pub vessels: craft::VesselTuning,
    pub base: base::BaseTuning,
    #[serde(default = "arms::since_v0_9")]
    pub arms: ArmsTuning,
    /// From v0.9 on.
    #[serde(default = "works::since_v0_9")]
    pub works: works::WorksTuning,
}

impl Default for Tuning {
    /// The embedded `tuning.toml`. Panics if that file is not a complete tuning,
    /// which any test that makes a world would catch.
    fn default() -> Self {
        match parse_tuning(include_str!("../tuning.toml")) {
            Ok(tuning) => tuning,
            Err(error) => panic!("tuning.toml: {error}"),
        }
    }
}

/// A place in an event, for its sound: x, y and z.
pub type Place3 = [f32; 3];

/// A fact the game emits during a step. One that concerns a diver names the
/// member; one that is heard where it happens has the place.
///
/// As JSON: `{"type":"mined","member":1,"node":4,"ore":"copper","left":3,"at":[..]}`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// A member took a seat and came aboard, or left theirs.
    Joined { member: u8, seat: u8 },
    Left { member: u8 },
    /// A diver went from a deck into the water, or came out of it.
    Dived { member: u8, at: Place3 },
    Boarded { member: u8, craft: u32, at: Place3 },
    /// One who walks ashore put a fin down: on the sand, or in the water.
    Stepped { member: u8, deep: bool, at: Place3 },
    /// A diver marked a thing for the crew.
    Marked { member: u8, at: Place3 },
    /// A pin of the crew's was set on the map, or taken off it, at its foot.
    Pinned { member: u8, kind: pins::PinKind, at: Place3 },
    Unpinned { member: u8, at: Place3 },
    /// A shot left.
    Fired { shot: Shot, member: u8, at: Place3 },
    /// A member tried to fire with none left.
    Dry { member: u8, at: Place3 },
    /// Something burst here, and hurt what was within this many units.
    Exploded { reach: f32, at: Place3 },
    /// A diver threw something.
    Threw { member: u8, what: Throw, at: Place3 },
    /// A noise maker called.
    Rattled { at: Place3 },
    /// A shot hurt a creature, which has this much left.
    Hit { creature: u32, hp: i32, at: Place3 },
    Killed { creature: u32, kind: Kind, at: Place3 },
    /// A cutter cut a shard from a node, which has this many left.
    /// A loose piece or a frond of kelp taken by hand.
    Took { member: u8, ore: Ore, at: Place3 },
    Mined { member: u8, node: u32, ore: Ore, left: u32, at: Place3 },
    /// A box of the earlier crew was opened: its place in `finds::FINDS`.
    Found { member: u8, find: u32, at: Place3 },
    /// A cutter was held on a node with no room for what it cuts.
    HoldFull { member: u8 },
    /// This many creatures heard the cutting, or a blast, and hunt.
    Alerted { count: u32, at: Place3 },
    /// A creature saw prey and hunts.
    Spotted { creature: u32, kind: Kind, at: Place3 },
    /// A shard cut in deep water called a creature from out of sight.
    Called { creature: u32, kind: Kind, at: Place3 },
    Bitten { creature: u32, kind: Kind, damage: i32, who: Quarry, at: Place3 },
    /// One that charged ran into rock, and lies dazed.
    Stunned { creature: u32, kind: Kind, at: Place3 },
    /// What a leviathan did, or a coiler that has hold of a diver, and to whom.
    Leviathan { kind: Kind, does: Does, who: Option<Quarry>, at: Place3 },
    /// A diver's tank is down to a quarter.
    AirLow { member: u8, at: Place3 },
    /// A diver went out cold, with this many pieces of ore lost.
    BlackedOut { member: u8, ore: u32, at: Place3 },
    /// They woke aboard, or a friend revived them.
    Woke { member: u8 },
    Revived { member: u8, by: u8, at: Place3 },
    /// A craft's hull was lost.
    CraftLost { craft: u32, kind: CraftKind, at: Place3 },
    /// A sub's hold was emptied into the crew's stores.
    Banked { pieces: u32, at: Place3 },
    /// What happened to a craft's hull, its gear or a base.
    Vessel(vessels::VesselEvent),
    /// What is done from the deck of a MARLIN, and what comes for it.
    Hunt(hunt::HuntEvent),
    /// What an extractor, a rig or a turret does, and what is done to it.
    Works(works::WorksEvent),
    /// Something of supply, and where it is heard from. As JSON its type is
    /// its own: `{"type":"ordered","by":1,"cost":40,"drops":1,"at":[..]}`.
    #[serde(untagged)]
    Supply {
        #[serde(flatten)]
        what: SupplyEvent,
        at: Place3,
    },
}

/// The whole state of the game, a field or two a system.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    /// The steps taken this session, and in every session of this world.
    pub tick: u32,
    pub played: u32,
    pub ids: Ids,
    pub crew: Crew,
    pub crafts: Crafts,
    pub supply: Supply,
    pub life: Life,
    pub mining: Mining,
    pub arms: Arms,
    /// What is on its way from the deck of a MARLIN.
    pub hunt: hunt::Hunt,
    pub bubbles: Vec<Bubble>,
    pub marks: Vec<marks::Mark>,
    /// The places the crew has pinned, until somebody takes them off.
    pub pins: Vec<pins::Pin>,
    /// What of the sea the crew has been near, for the chart.
    pub explored: chart::Explored,
    /// How far the crew is through what a new one is shown.
    pub lessons: Lessons,
    pub kills: u32,
    /// Times a diver went out cold or a craft was lost.
    pub losses: u32,
    /// The pieces of ore ever cut, and the deepest a diver has been.
    pub mined: u32,
    pub deepest: f32,
    /// Which boxes of the earlier crew are open, a bit a box.
    pub finds: u32,
    /// How the divers' figures move from step to step: only drawn.
    #[serde(skip)]
    pub(crate) motions: Decor<Motions>,
    /// How the doors between rooms slide: only drawn.
    #[serde(skip)]
    pub(crate) slides: Decor<Slides>,
    /// The foam behind the jetskis, `src/jetski.rs`, the same.
    #[serde(skip)]
    pub(crate) wakes: Decor<Wakes>,
    /// How far back the eyes of those by a hatch are: only drawn.
    #[serde(skip)]
    pub(crate) eyes: Decor<Eyes>,
    /// Whose eye is too near them for their own figure to be drawn: only drawn.
    #[serde(skip)]
    pub(crate) close: Decor<Close>,
    /// Silt, blood, bodies and what else a step leaves behind it: only drawn.
    #[serde(skip)]
    pub(crate) stirs: Decor<Stirs>,
    /// What frightens the fish, and where it was: only drawn.
    #[serde(skip)]
    pub(crate) alarms: Decor<Alarms>,
}

/// The game's own actions, by name. New ones go at the end of
/// [`World::ACTIONS`].
pub const FIRE: Act = Act::of(World::ACTIONS, "fire");
pub const MINE: Act = Act::of(World::ACTIONS, "mine");
pub const USE: Act = Act::of(World::ACTIONS, "use");
pub const TABLET: Act = Act::of(World::ACTIONS, "tablet");
pub const BUILD: Act = Act::of(World::ACTIONS, "build");
pub const LAMP: Act = Act::of(World::ACTIONS, "lamp");
pub const PING: Act = Act::of(World::ACTIONS, "ping");
pub const DECOY: Act = Act::of(World::ACTIONS, "decoy");
pub const VIEW: Act = Act::of(World::ACTIONS, "view");
pub const MARK: Act = Act::of(World::ACTIONS, "mark");
pub const BOOST: Act = Act::of(World::ACTIONS, "boost");

impl World {
    /// What a seat reads over the scene, as plain text, sprites and boxes: a test reads the
    /// words here, and [`letters::set`] puts them on the frame in the game's letters.
    pub fn draw_lines(&self, seat: u32, d: &mut DrawList) {
        let Some(diver) = self.crew.seated(seat) else { return };
        let (eye, camera) = self.view(seat);
        let camera = self.shaken(camera);
        marks::draw(self, diver.member, &camera, d);
        pins::draw_signs(self, diver.member, &camera, d);
        hud::draw(self, diver.member, &camera, eye, d);
        lessons::draw(self, diver.member, &camera, d);
        self.draw_vessel_lines(diver.member, &camera, eye, d);
        self.draw_panel(diver.member, d);
        let view = supply::screens::View {
            supply: &self.supply,
            kit: &diver.kit,
            place: &self.supply_place(diver.member),
            tuning: &self.tuning.supply,
        };
        supply::pages::draw(&view, self.tick, d);
    }

    /// The cutter in a diver's hand, or the laser of the sub they pilot. None
    /// for one who has neither to hand: on a deck, or at the boat's wheel.
    pub fn cutter(&self, member: u8) -> Option<Cutter> {
        let diver = self.crew.get(member);
        if !diver.awake() || diver.build.is_some() {
            return None;
        }
        match diver.at {
            At::Water => {
                let gear = diver.gear(&self.tuning);
                let way = facing(diver.heading, diver.tilt);
                Some(Cutter {
                    by: member,
                    nose: diver.pos + way * 6.0,
                    from: diver.pos,
                    facing: way,
                    range: gear.cut_range,
                    power: gear.cut_power,
                })
            }
            At::Helm { craft } => {
                let craft = self.crafts.get(craft).filter(|c| c.kind.small() && c.whole() && c.docked.is_none())?;
                if craft.kind == CraftKind::Walker {
                    let tuning = &self.tuning.walker;
                    return Some(Cutter {
                        by: member,
                        nose: walker::nose(craft),
                        from: craft.pos,
                        facing: facing(craft.heading, craft.tilt),
                        range: tuning.drill_reach,
                        // It cuts once the bit is out and turns.
                        power: if craft.legs.drill > 0.6 { tuning.drill_power } else { 0 },
                    });
                }
                Some(Cutter {
                    by: member,
                    nose: sub::nose(craft, self.tick),
                    from: craft.pos,
                    facing: facing(craft.heading, craft.tilt),
                    range: self.tuning.laser.range,
                    power: 10,
                })
            }
            At::Deck { .. } | At::Guns { .. } | At::Mount { .. } | At::Ashore => None,
        }
    }

    /// Whether the boat's keel is in the ground where she lies, if there is a boat.
    pub fn boat_aground(&self) -> bool {
        self.crafts.tender().is_some_and(|boat| boat::aground(boat.pos, boat.heading))
    }

    /// The places a diver has room for: in the sub they pilot, or on
    /// them.
    pub fn room(&self, member: u8) -> u32 {
        let diver = self.crew.get(member);
        match diver.helm().and_then(|id| self.crafts.get(id)) {
            Some(craft) if craft.kind != CraftKind::Jetski => craft.stats(&self.tuning).hold.saturating_sub(craft.held()),
            _ => diver.kit.room(&self.tuning.supply),
        }
    }

    /// Whether a craft is near enough the boat or the rig to be mended, loaded and
    /// emptied.
    pub fn serviced(&self, craft: &Craft) -> bool {
        craft.whole()
            && !matches!(craft.kind, CraftKind::Tender | CraftKind::Rig)
            && (craft.docked.is_some()
                || self.crafts.moored(craft, &self.tuning).is_some()
                // The floor of the drydock is farther down than that.
                || self.crafts.dry_docked(craft)
                || self.crafts.homes().any(|home| home.off(craft.pos) <= self.tuning.boat.reach))
    }

    /// Whether nothing hunts at a place: it is by the boat or the rig.
    fn safe(&self, at: Vec3) -> bool {
        self.by_home(at, 0.0)
    }

    /// What the creatures may hunt now: divers who swim, and subs with
    /// someone in them, or astride. Nothing comes for one who wades.
    fn prey(&self) -> Vec<Prey> {
        let divers = (self.crew.divers.iter())
            .filter(|diver| diver.awake() && diver.at == At::Water)
            .map(|diver| Prey {
                who: Quarry::Diver(diver.member),
                pos: diver.pos,
                radius: crew::FIGURE.radius,
            });
        let crafts = (self.crafts.list.iter())
            .filter(|craft| !craft.kind.walked() && craft.whole())
            // One on the boat's crane is out of the water till it is let go of.
            .filter(|craft| self.crew.pilot(craft.id).is_some() && craft.docked.is_none())
            .map(|craft| Prey {
                who: Quarry::Craft(craft.id),
                // A jetski is bitten from under her, and so is a small sub afloat.
                pos: match craft.kind {
                    CraftKind::Pike => craft.pos.ground().at_height(craft.pos.z.min(-4.0)),
                    CraftKind::Walker => craft.pos,
                    _ => craft.pos - vec3(0.0, 0.0, 4.0),
                },
                radius: self.tuning.sub.radius,
            });
        let crew = divers.chain(crafts).chain(self.large_prey()).chain(self.boat_prey()).chain(self.rattlers()).chain(self.bait_prey());
        // What stands on the floor is no safer by the boat.
        crew.filter(|prey| !self.safe(prey.pos)).chain(self.crafts.works.prey()).collect()
    }

    /// The crew in the water and all their hulls, as balls: what the calm creatures
    /// give way to. None while no such creature is awake.
    fn bulks(&self) -> Vec<Bulk> {
        let mut bulks = Vec::new();
        if !self.life.creatures.iter().any(|creature| creature.kind.calm()) {
            return bulks;
        }
        for craft in self.crafts.list.iter().filter(|craft| craft.docked.is_none()) {
            let pose = craft.pose(self.tick);
            for &(a, b, radius) in craft.kind.bottoms() {
                let (a, b) = (pose.to_world(a), pose.to_world(b));
                let parts = ((b - a).length() / (radius * 1.4)).ceil().max(1.0) as u32;
                bulks.extend((0..=parts).map(|n| Bulk {
                    pos: ways::between(a, b, n as f32 / parts as f32),
                    vel: craft.vel,
                    radius,
                    craft: true,
                }));
            }
        }
        let swimmers = self.crew.divers.iter().filter(|diver| diver.here() && diver.at == At::Water);
        bulks.extend(swimmers.map(|diver| Bulk { pos: diver.pos, vel: diver.vel, radius: 6.0, craft: false }));
        bulks
    }

    /// Put a craft in the sea: the way every new one comes. Its id.
    pub fn add_craft(&mut self, kind: CraftKind, pos: Vec3, heading: f32) -> u32 {
        let id = self.ids.next_id();
        self.crafts.list.push(Craft::new(id, kind, pos, heading, &self.tuning));
        id
    }

    /// Set a scenario up, for a test, a screenshot or a try in the window,
    /// with member 1 in seat 0: `deck`, on the boat; `shop`, there with
    /// credits, full stores and three tiers met; `dive`, a diver at a node of
    /// copper, facing it; `dusk` and `deep`, one at cobalt and at lumen in the
    /// gear for it; `jetski`, astride one beside the boat; `sub`, on the boat
    /// with a sub beside it; `davit`, on the boat by a sub that hangs from its crane,
    /// with a jetski on the other; `lantern`, on the boat in the second reef's lagoon; `ore`,
    /// `slope` and `trench`, in a sub at copper, at cobalt and at lumen;
    /// `hunt`, in the sub at the copper with a snapper coming; `afloat`, in a
    /// sub on the water, away from the boat; `shore`, on the boat by the land at the
    /// edge of the map; `marlin`, on the boat's deck with a MARLIN
    /// beside her; `fishing`, on a MARLIN's deck where the water is deep, chum in the stores;
    /// `giant`, there with a maw's heart to hang; `ball`, in the ball under her with
    /// tubes on it and a hunt on its way; `launcher`, in a walking suit with a launcher
    /// on its shoulder and hunters coming; `grampus`, in
    /// the large sub under way with a small one in her bay and a walking suit in her
    /// cradle; `walker`, in a walking suit on the sea floor by a node of cobalt; `base`, in a
    /// base on the seabed, with kits to build more of it; `suits`, by the rig of a
    /// suit bay with the stores full; `fitted`, a diver at copper with a shoulder gun,
    /// a booster and a headlamp on, and a snapper coming; `fight`, in a sub armed with
    /// all there is and hunters coming; `ring`, in the large sub with lancers coming at
    /// her; `extract`, a diver by an extractor and a turret, the first wave a few seconds
    /// off; `rig`, one by a base whose rig cuts the copper field; `uplink`, by the uplink
    /// of a base with credits and full stores; `float`, by the lockers of the large sub,
    /// away from the boat, with goods for her float;
    /// `squid`, in the large sub by the giant squid's home; `sharks`, a diver by the wall
    /// with two about; `gunner`, at the large sub's guns with hunters over her and under
    /// her; `mender`, by the ladder to her top hatch, holed, with her self-repair at work.
    fn stage(&mut self, name: &str) {
        self.come_aboard(1, 0);
        let ore = match name {
            "deck" => return,
            "shop" => return self.stock_up(),
            "grampus" => return self.stage_grampus(),
            "base" => return self.stage_base(),
            "suits" => return self.stage_suits(),
            "jetski" => return self.stage_jetski(),
            "afloat" => return self.stage_afloat(),
            "shore" => return self.stage_shore(),
            "davit" => return self.stage_davit(),
            "marlin" | "fishing" | "giant" => return self.stage_marlin(name),
            "ball" => return self.stage_ball(),
            "launcher" => return self.stage_launcher(),
            "extract" => return self.stage_extract(),
            "rig" => return self.stage_rig(),
            "siege" => return self.stage_siege(),
            "squid" => return self.stage_squid(),
            "sharks" => return self.stage_sharks(),
            "walker" => return self.stage_walker(),
            "tower" => return self.stage_tower(),
            "uplink" => return self.stage_uplink(),
            "float" => return self.stage_float(),
            "shaft" => return self.stage_shaft(),
            "outpost" => return self.stage_outpost(),
            "gunner" => return self.stage_gunner(),
            "mender" => return self.stage_mender(),
            "lantern" => return self.stage_lantern(),
            "sub" => {
                let boat = self.crafts.home().pos;
                self.add_craft(CraftKind::Pike, boat + vec3(-60.0, -60.0, -20.0), 0.0);
                return;
            }
            "ore" | "hunt" | "dive" | "fitted" => Ore::Copper,
            "ring" => return self.stage_ring(),
            "fight" => return self.stage_fight(),
            "slope" | "dusk" => Ore::Cobalt,
            "trench" | "deep" => Ore::Lumen,
            _ => panic!(
                "tuning.toml: start = \"{name}\" is no scenario: \
                 platform, boat, deck, shop, dive, dusk, deep, jetski, sub, davit, lantern, ore, slope, trench, hunt, fight, afloat, shore, marlin, fishing, giant, ball, walker, launcher, grampus, ring, base, extract, rig, tower, uplink, float, shaft, outpost, suits, fitted, squid, sharks, gunner or mender, \
                 each at night with \" night\" after it"
            ),
        };
        let dive = matches!(name, "dive" | "dusk" | "deep" | "fitted");
        let (radius, off) = if dive { (3.0, 26.0) } else { (self.tuning.sub.radius, 56.0) };
        // The node nearest the boat, or the trench's end of the large sub's
        // lane, that is well away from the boat, where things hunt, and has
        // room beside it.
        let boat = self.crafts.home().pos;
        let away = self.tuning.boat.safe + 120.0;
        let mut nodes: Vec<mining::Node> = (0..seabed::all_spots().len() as u32)
            .map(mining::Node::whole)
            .filter(|node| node.is_cut() && node.ore() == ore && (node.pos() - boat).length() > away)
            .collect();
        nodes.sort_by(|a, b| {
            let from = if ore == Ore::Lumen {
                let (x, y, _) = seabed::LANE[seabed::LANE.len() - 1];
                vec2(x, y)
            } else {
                boat.ground()
            };
            let far = |node: &mining::Node| (node.pos().ground() - from).length();
            far(a).total_cmp(&far(b)).then(a.spot.cmp(&b.spot))
        });
        let found = nodes.into_iter().find_map(|node| {
            let heart = node.heart();
            (0..8).find_map(|way| {
                let out = Vec2::from_angle(PI / 2.0 + way as f32 * PI / 4.0) * off;
                let at = heart + out.at_height(off * 0.35);
                (!seabed::blocked(at, radius) && !seabed::floor_between(at, heart))
                    .then_some((at, heart))
            })
        });
        let Some((at, heart)) = found else {
            panic!("no node of {ore:?} has room beside it");
        };
        if dive {
            let (heading, tilt) = ways::heading_tilt(heart - at);
            let diver = self.crew.get_mut(1);
            diver.at = At::Water;
            diver.pos = at;
            diver.heading = heading;
            diver.tilt = tilt;
            self.outfit(1, name);
        } else {
            let id = self.add_craft(CraftKind::Pike, at, 0.0);
            // Plated for where it is, so that a try is not cut short.
            let plate = match name {
                "slope" => Some(Fitting::PikePlating),
                "trench" => Some(Fitting::PikeRibs),
                _ => None,
            };
            if let Some(plate) = plate {
                self.refit(id, |fits| fits.put(0, plate).ok());
            }
            let tuning = self.tuning.sub.clone();
            if let Some(craft) = self.crafts.get_mut(id) {
                sub::face(craft, heart, &tuning);
            }
            let diver = self.crew.get_mut(1);
            diver.at = At::Helm { craft: id };
            diver.pos = Vec3::ZERO;
        }
        // Nothing starts on top of them.
        self.tend(true);
        let keep = self.tuning.life.lose * 0.5;
        self.life.creatures.retain(|creature| (creature.pos - at).length() > keep);
        if matches!(name, "hunt" | "fitted") {
            // It comes from the side the first crater's middle is on, from behind.
            let middle = vec2(3072.0, 3072.0);
            let from = at + (middle - at.ground()).normalized().at_height(0.0) * 150.0;
            self.life.loose(&mut self.ids, &self.tuning.life, Kind::Snapper, from);
        }
    }

    /// What a diver's hands do this step: supply's pages and weapons, the
    /// torpedoes, and `use`. An open page has the input alone.
    fn act(&mut self, member: u8, events: &mut Vec<Event>) {
        if self.act_aboard(member, events) {
            return;
        }
        let diver = self.crew.get(member);
        if diver.out > 0 {
            return;
        }
        let (fires, uses) = (diver.holds(FIRE), diver.presses(USE));
        if diver.presses(LAMP) {
            let diver = self.crew.get_mut(member);
            diver.lamp = !diver.lamp;
        }
        if self.crew.get(member).presses(MARK)
            && let Some(at) = self.set_mark(member)
        {
            events.push(Event::Marked { member, at: at.into() });
        }
        let prompt = self.prompt(member);
        if self.supply_turn(member, events).busy {
            return;
        }
        if fires {
            self.fire(member, false, events);
        }
        let diver = self.crew.get(member);
        if diver.presses(BUILD) {
            self.fire(member, true, events);
        }
        let diver = self.crew.get(member);
        let (throws, picks) = (diver.presses(DECOY), diver.presses(PING));
        // One button for both: an echo mask that is ready has it first.
        if picks && !self.listens(member) {
            self.pick_throw(member);
        }
        if throws {
            self.throw(member, events);
        }
        self.work_deck(member, events);
        let Some(prompt) = prompt.filter(|_| uses) else {
            return;
        };
        self.use_prompt(member, prompt, events);
        let at = self.body(member).into();
        match prompt {
            Prompt::Climb { craft } | Prompt::Board { craft } | Prompt::Ride { craft } => {
                events.push(Event::Boarded { member, craft, at });
            }
            Prompt::Take { spot, .. } => {
                let Some(ore) = self.mining.take(spot, self.played) else {
                    return;
                };
                let kit = &mut self.crew.get_mut(member).kit;
                let took = kit.gather(Good::of_ore(ore), ore.a_handful(), &self.tuning.supply);
                kit.note_goods(Good::of_ore(ore), took);
                self.mined += took;
                events.push(Event::Took { member, ore, at });
            }
            Prompt::Find { find } => self.open_find(member, find, events),
            Prompt::Revive { member: mate } => {
                events.push(Event::Revived { member: mate, by: member, at });
            }
            Prompt::LeaveHelm { .. } | Prompt::Slip { .. } | Prompt::ClimbOut { .. } if self.crew.get(member).at == At::Water => {
                events.push(Event::Dived { member, at });
            }
            _ => {}
        }
    }

    /// The PIKE that a diver pilots, when it could fire.
    fn armed_pike(&self, member: u8) -> Option<&Craft> {
        let craft = self.crafts.get(self.crew.get(member).helm()?)?;
        (craft.kind == CraftKind::Pike && craft.whole() && craft.docked.is_none()).then_some(craft)
    }

    /// Fire what the PIKE that a diver pilots has: its rivet gun when it is fitted and
    /// it is not a torpedo that is asked for. What is in their own hand is supply's.
    fn fire(&mut self, member: u8, torpedo: bool, events: &mut Vec<Event>) {
        let walker = self.crew.get(member).helm().and_then(|id| self.crafts.get_mut(id));
        if let Some(craft) = walker.filter(|craft| craft.kind == CraftKind::Walker) {
            if !craft.whole() || craft.docked.is_some() {
                return;
            }
            if torpedo {
                self.launch(member, events);
            } else if walker::strike(craft, &self.tuning.walker) {
                events.push(Event::Vessel(vessels::VesselEvent::Punched { craft: craft.id, at: craft.pos.into() }));
            }
            return;
        }
        let Some(craft) = self.armed_pike(member) else {
            return;
        };
        let (id, rivets) = (craft.id, craft.fits.has(Fitting::RivetGun) && !torpedo);
        let most = craft.stats(&self.tuning).power;
        let from = sub::nose(craft, self.tick);
        let from = from.ground().at_height(from.z.min(arms::RUNS));
        let way = facing(craft.heading, craft.tilt);
        let sulfur = craft.fits.has(Fitting::Warheads);
        let (tuning, guns) = (&self.tuning.torpedo, &self.tuning.arms);
        let Some(craft) = self.crafts.get_mut(id) else {
            return;
        };
        let wait = if rivets { &mut craft.gear.rivet_wait } else { &mut craft.fire_wait };
        if *wait > 0 {
            return;
        }
        *wait = if rivets { guns.rivet_wait } else { tuning.wait };
        let has = if rivets { craft.hull.power > most * guns.rivet_low } else { craft.torpedoes > 0 };
        if !has {
            if rivets {
                craft.gear.rivet_wait = 60;
                self.crew.get_mut(member).kit.note("Too little power for the gun");
            }
            events.push(Event::Dry { member, at: from.into() });
            return;
        }
        let (shot, left) = if rivets {
            craft.hull.power -= guns.rivet_uses;
            (Shot::Rivet, guns.rivet_life)
        } else {
            craft.torpedoes -= 1;
            (if sulfur { Shot::Sulfur } else { Shot::Torpedo }, tuning.life)
        };
        let heard = guns.rivet_heard;
        self.arms.fire(&mut self.ids, Torpedo { id: 0, shot, by: member, pos: from, way, left }, events);
        if rivets {
            self.life.alert(from, heard);
        }
    }

    /// The cutters' part of a step, and what hears them.
    fn cut(&mut self, here: &[u8], events: &mut Vec<Event>) {
        let mut cutters = Vec::new();
        // How much more each can carry: a torn hull gives more than one piece a cut.
        let rooms: Vec<(u8, u32)> = here.iter().map(|&member| (member, self.room(member))).collect();
        for &member in here {
            let mines = self.crew.get(member).holds(MINE);
            let cutter = self.cutter(member).filter(|_| mines);
            let room = self.room(member) > 0;
            let full = !room && cutter.is_some_and(|c| self.mining.target(&c, &self.tuning.laser).is_some());
            let diver = self.crew.get_mut(member);
            if full && !diver.full {
                events.push(Event::HoldFull { member });
            }
            diver.full = full;
            cutters.extend(cutter.filter(|_| room));
        }
        for cut in self.mining.step(&cutters, &self.tuning.laser, self.played, events) {
            let safe = self.safe(cut.at);
            // A sub's laser is as loud whoever is in it.
            let cutter = self.crew.get(cut.by);
            let quiet = if cutter.helm().is_some() { 1.0 } else { cutter.kit.quiet(&self.tuning.supply) };
            if !safe {
                let count = self.life.alert(cut.at, self.mining.heard(&self.tuning.laser) * quiet);
                if count > 0 {
                    events.push(Event::Alerted { count, at: cut.at.into() });
                }
            }
            if self.tick.is_multiple_of(6) {
                water::bubble(&mut self.bubbles, cut.at, self.tick);
            }
            let Some(ore) = cut.loose else {
                continue;
            };
            let good = Good::of_ore(ore);
            let diver = self.crew.get_mut(cut.by);
            let took = match diver.helm().and_then(|id| self.crafts.get_mut(id)) {
                Some(craft) => {
                    let took = cut.pieces.min(rooms.iter().find(|(member, _)| *member == cut.by).map_or(1, |(_, room)| *room));
                    craft.hold.add(good, took);
                    took
                }
                None => diver.kit.gather(good, cut.pieces, &self.tuning.supply),
            };
            diver.kit.note_goods(good, took);
            self.mined += 1;
            // The deeper the cut, the likelier it calls one more from the dark.
            let body = self.body(cut.by);
            let chance = self.tuning.laser.calls * (-body.z / DEEPEST).clamp(0.0, 1.0) * quiet;
            let angle = self.rng.range_f32(-PI, PI);
            let called = self.rng.chance(chance);
            let from = body + Vec2::from_angle(angle).at_height(0.2) * 330.0;
            // Nothing comes from where there is no water to speak of.
            let deep = seabed::floor_height(from.x, from.y) < seabed::CEILING - 30.0;
            if called && !safe && deep && self.life.creatures.len() + 1 < self.tuning.life.most {
                let kind = Kind::of(Zone::at(body.ground()));
                let creature = self.life.loose(&mut self.ids, &self.tuning.life, kind, from);
                events.push(Event::Called { creature, kind, at: from.into() });
            }
        }
    }

    /// Take the bites of a step from what they bit.
    fn bitten(&mut self, bites: &[Bite], events: &mut Vec<Event>) {
        for &Bite { who, damage, at, kind, .. } in bites {
            match who {
                // One who is hurt past the last goes out cold as they breathe.
                Quarry::Diver(member) => {
                    let diver = self.crew.get_mut(member);
                    let stops = diver.kit.stats(&self.tuning.supply).armor;
                    diver.health -= ((damage as f32 * (1.0 - stops)).round() as i32).max(1);
                    self.jolt(member, kind, at, events);
                }
                Quarry::Craft(id) => {
                    let at = self.crafts.get(id).map(|craft| craft.frame().to_local(at));
                    self.hurt(id, damage, at.unwrap_or(Vec3::ZERO), events);
                }
                Quarry::Lure(id) => {
                    if let Some(decoy) = self.crafts.decoys.iter_mut().find(|decoy| decoy.id == id) {
                        decoy.hp -= damage;
                    }
                    if let Some(thrown) = self.arms.thrown.iter_mut().find(|thrown| thrown.id == id) {
                        thrown.hp -= damage;
                    }
                    if let Some(bait) = self.life.baits.iter_mut().find(|bait| bait.id == id) {
                        bait.hp -= damage;
                    }
                }
                Quarry::Works(id) => self.hurt_works(id, damage, events),
            }
        }
    }

    /// Each craft by the boat emptied, mended and loaded.
    fn service(&mut self, events: &mut Vec<Event>) {
        let near: Vec<u32> = (self.crafts.list.iter())
            .filter(|craft| self.serviced(craft))
            .map(|craft| craft.id)
            .collect();
        for id in near {
            let tick = self.tick;
            let boat = self.tuning.boat.clone();
            let Some(stats) = self.crafts.get(id).map(|craft| craft.stats(&self.tuning)) else {
                continue;
            };
            let Some(craft) = self.crafts.get_mut(id) else {
                continue;
            };
            if tick.is_multiple_of(boat.mend_every.max(1)) && craft.hull.points < stats.hull {
                craft.hull.points += 1;
            }
            if tick.is_multiple_of(boat.load_every.max(1))
                && craft.torpedoes < stats.torpedoes
                && self.supply.stores.take(Good::Torpedo, 1)
            {
                // One of a sub's is two of the small ones a walking suit carries.
                let made = if craft.kind == CraftKind::Walker { walker::SMALL_A_TORPEDO } else { 1 };
                craft.torpedoes = (craft.torpedoes + made).min(stats.torpedoes);
            } else if let Some(rig) = &mut craft.rig
                && tick.is_multiple_of(boat.load_every.max(1))
                && rig.tubes < stats.tubes
                && self.supply.stores.take(Good::Torpedo, 1)
            {
                rig.tubes += 1;
            }
            let at = craft.pos.into();
            let hold = std::mem::take(&mut craft.hold);
            let mut pieces = 0;
            for (good, count) in hold.lines() {
                self.supply.stores.add(good, count);
                pieces += count;
            }
            if pieces > 0 {
                events.push(Event::Banked { pieces, at });
            }
        }
    }

    /// The creatures near the crew awake, or near the boat with nobody here,
    /// and the rest asleep: now,
    /// or when it is time to look.
    fn tend(&mut self, now: bool) {
        let mut eyes: Vec<Vec3> = self.crew.here().iter().map(|&member| self.body(member)).collect();
        if eyes.is_empty() {
            eyes.push(self.crafts.home().pos);
        }
        if self.tick.is_multiple_of(600) {
            self.mining.regrow(self.played, &eyes, &self.tuning.laser);
        }
        let life = &self.tuning.life;
        if now {
            self.life.tend_now(&eyes, life, self.tick, &mut self.ids);
        } else {
            self.life.tend(&eyes, life, self.tick, &mut self.ids);
        }
    }

    /// Bubbles behind what goes through the water.
    fn bubble(&mut self) {
        let tick = self.tick;
        for craft in &self.crafts.list {
            if craft.kind == CraftKind::Pike && craft.vel.length() > 25.0 && tick.is_multiple_of(5) {
                // On the water it leaves foam in place of them, `Wakes`.
                let tail = craft.pose(tick).to_world(vec3(-19.0, 0.0, 0.0));
                if tail.z <= -6.0 {
                    water::bubble(&mut self.bubbles, tail, tick);
                }
            }
        }
        for craft in self.crafts.list.iter().filter(|craft| craft.kind == CraftKind::Walker && craft.docked.is_none()) {
            if craft.legs.jets && tick.is_multiple_of(3) {
                let [left, right] = walker::jets(craft);
                water::bubble(&mut self.bubbles, if tick.is_multiple_of(2) { left } else { right }, tick);
            }
            if craft.legs.landed > walker::STOMPS {
                for way in 0..8 {
                    let out = Vec2::from_angle(way as f32 * PI / 4.0) * 9.0;
                    water::bubble(&mut self.bubbles, craft.pos + out.at_height(-walker::STANDS + 2.0), tick);
                }
            }
        }
        for diver in self.crew.divers.iter().filter(|diver| diver.awake() && diver.at == At::Water) {
            // A booster leaves a thick trail of them.
            if diver.kit.rig.boost > 0 && tick.is_multiple_of(2) {
                let back = diver.pos - facing(diver.heading, diver.tilt) * 7.0;
                if back.z <= -4.0 {
                    water::bubble(&mut self.bubbles, back, tick);
                }
            }
            // A breath now and then, from the mouth.
            let breath = tick.wrapping_add(u32::from(diver.member) * 37) % 150;
            if breath < 24 && breath.is_multiple_of(6) && diver.pos.z < SWIM_TOP - 2.0 {
                let mouth = diver.pos + facing(diver.heading, diver.tilt) * 5.0;
                water::bubble(&mut self.bubbles, mouth, tick);
            }
        }
        if tick.is_multiple_of(3) {
            for torpedo in self.arms.torpedoes.iter().filter(|t| t.shot.tracks()) {
                water::bubble(&mut self.bubbles, torpedo.pos, tick);
            }
        }
        water::step_bubbles(&mut self.bubbles, tick);
    }

    /// What is under the water but the sea itself, for a camera at `eye` that
    /// sees `reach`.
    fn draw_deep(&self, d: &mut DrawList, eye: Vec3, reach: f32, own: Option<u8>, hidden: water::Hidden) {
        let hides = hidden.unseen;
        self.mining.draw(d, eye, reach, self.tick, hidden);
        self.draw_finds(d, eye, reach, hides);
        self.life.draw(d, eye, reach, self.tick, hides, &self.hurts());
        self.stirs.show(d, |stirs, d| {
            for body in stirs.bodies(self.tick).filter(|body| self.crafts.within(body.creature.pos).is_none()) {
                body.draw(d, eye, reach, self.tick, hides);
            }
            stirs.draw(d, eye, reach, self.tick, &|at, wide| hides(at, wide) || self.crafts.within(at).is_some());
        });
        let which = if water::over_water(eye, self.tick) { Which::Wet } else { Which::All };
        self.draw_crabs(d, eye, which, hides);
        self.arms.draw(d, eye, reach, self.tick);
        self.draw_sparks(d, eye, reach, hides);
        self.draw_thrown(d, eye, reach, true);
        self.supply.hands.draw(d, eye, reach, self.tick);
        water::draw_bubbles(d, &self.bubbles, self.tick);
        self.mining.draw_beams(d, eye, reach, self.tick, &|by| self.cutter_tip(by), &|by| self.drill_point(by));
        self.draw_vessels(d, eye, reach);
        self.draw_hunt(d, if which == Which::Wet { Part::Under } else { Part::All }, eye, reach);
        self.draw_works(d, eye, reach, hides);
        self.draw_welds(d, eye, reach, own);
        self.draw_pins(d, Side::Under, water::over_water(eye, self.tick), eye, reach, hidden);
    }

    /// The sparks of small life about what goes through dark water: divers, small
    /// crafts and torpedoes.
    fn draw_sparks(&self, d: &mut DrawList, eye: Vec3, reach: f32, hides: water::Hides) {
        let mut stirs: Vec<night::Stir> = Vec::new();
        for diver in self.crew.divers.iter().filter(|diver| diver.at == At::Water) {
            stirs.push(night::Stir { at: diver.pos, vel: diver.vel, round: 9.0 });
        }
        for craft in self.crafts.list.iter().filter(|craft| !craft.kind.walked()) {
            stirs.push(night::Stir { at: craft.pos, vel: craft.vel, round: craft.kind.bound() + 2.0 });
        }
        for torpedo in self.arms.torpedoes.iter().filter(|torpedo| torpedo.shot == Shot::Torpedo) {
            stirs.push(night::Stir { at: torpedo.pos, vel: torpedo.way * 40.0, round: 7.0 });
        }
        stirs.retain(|stir| (stir.at - eye).length() < reach && !hides(stir.at, stir.round * 2.0));
        night::draw_sparks(d, eye, self.tick, &stirs, self.tuning.water.moon.sparks, &|at| {
            let (night, deep) = water::gloom(at, self.tick);
            night.max(deep)
        });
    }

    fn draw_crabs(&self, d: &mut DrawList, eye: Vec3, which: Which, hides: water::Hides) {
        let who: Vec<Vec3> = self.crew.here().iter().map(|&member| self.body(member)).collect();
        crabs::draw(d, eye, self.tick, &who, which, hides);
    }

    fn draw_crafts(&self, d: &mut DrawList, part: Part, eye: Vec3, reach: f32, own: Option<u8>, hides: water::Hides) {
        let within = self.crafts.within(eye);
        // Nor one's own sub, whose eye is as good as in it.
        let own = own.filter(|&member| self.too_near(member, eye)).and_then(|member| self.crew.get(member).helm());
        for craft in self.crafts.list.iter().filter(|craft| Some(craft.id) != within) {
            if craft.kind.closed() && own == Some(craft.id) {
                continue;
            }
            // A sub is under the water, or lies in it.
            let round = match craft.kind {
                CraftKind::Rig => 280.0,
                kind if kind.walked() => 240.0,
                _ => 60.0,
            };
            // The rig stands where it stands, whoever looks: from under the water it is
            // left out once the murk hides all of it.
            if craft.kind == CraftKind::Rig && !water::over_water(eye, self.tick) && craft.off(eye) > reach + 30.0 {
                continue;
            }
            // Nothing of one that hangs well over the water is seen through it.
            if part == Part::Under && craft.pos.z > sub::CLEARS && self.crafts.hangs(craft) && water::over_water(eye, self.tick) {
                continue;
            }
            if (part != Part::Over || matches!(craft.kind, CraftKind::Tender | CraftKind::Marlin | CraftKind::Rig) || craft.pos.z > -14.0) && !hides(craft.pos, round) {
                craft.draw(d, part, self.tick, eye, reach, self.wheel_of(craft.id));
            }
        }
        if part != Part::Under {
            for (boat, (crane, held)) in self.crafts.tender().into_iter().flat_map(|boat| {
                [(&dock::JETSKI, self.crafts.hooked(boat.id)), (&dock::PIKE, self.crafts.docked_in(boat.id))].map(|crane| (boat, crane))
            }) {
                dock::draw_hook(boat, crane, held, d, self.tick);
            }
            self.wakes.show(d, |wakes, d| wakes.draw(d, self.tick));
        }
    }

    /// The sea and all in it as an eye at a place that looks at another sees it, with no
    /// lines over it: for a picture of the game.
    pub fn draw_from(&self, d: &mut DrawList, (eye, at): (Vec3, Vec3)) {
        self.draw_sea(d, eye, Camera3::look(eye, at).angle(self.tuning.camera.view_angle), 0.0, None);
        water::finish(d, eye, self.tick, water::Round::Open);
    }

    /// What orbit sent, and what goes up to it.
    fn draw_drops(&self, d: &mut DrawList, eye: Vec3, reach: f32) {
        let boat = self.crafts.tender().map(|boat| boat.pos + vec3(0.0, 0.0, boat::DECK));
        let hooks: Vec<Vec3> = boat.into_iter().chain(rig::HAULS.map(|at| rig::AT + at)).collect();
        supply::uplink::draw(d, &self.supply, &self.crafts.bases, eye, reach, self.tick, water::over_water(eye, self.tick));
        supply::show::draw(d, &self.supply, &hooks, eye, reach, self.tick, &self.tuning.supply.drop);
    }

    /// How far the light of a diver reaches, or of what they are in: 0 for
    /// none lit. It pushes the murk back; what it lights is in [`lamps`].
    fn lamp(&self, member: u8) -> f32 {
        let diver = self.crew.get(member);
        let aboard = diver.aboard().and_then(|id| self.crafts.get(id));
        let own = match aboard {
            Some(craft) if craft.lit() => craft.stats(&self.tuning).lamp,
            Some(_) => 0.0,
            None if diver.lamp => diver.kit.lit(&self.tuning.supply),
            None => 0.0,
        };
        // A flare burning near is a lamp too.
        let body = self.body(member);
        let flare = (self.supply.hands.flares.iter())
            .map(|flare| 230.0 - (flare.at - body).length())
            .fold(0.0, f32::max);
        own.max(flare)
    }

    /// The scene, from over the water or under it, for the eye of member `own`.
    fn draw_sea(&self, d: &mut DrawList, eye: Vec3, camera: Camera3, lamp: f32, own: Option<u8>) {
        // In a room with no way to see out, only the room.
        if self.blind(eye) {
            water::draw_dry(d, camera, &self.tuning.water, &|d| {
                self.draw_vessels(d, eye, 0.0);
                self.draw_welds(d, eye, INDOORS, own);
                self.draw_crafts(d, Part::Under, eye, INDOORS, own, &|_, _| false);
                self.draw_crew(d, eye, INDOORS, own, false, &|_, _| true);
            });
            return;
        }
        let over = water::over_water(eye, self.tick);
        // From a room, all that no window of it shows is left out.
        let sight = self.sight_out(eye);
        let unseen = |at: Vec3, round: f32| -> bool {
            (sight.as_ref()).is_some_and(|(frame, sight)| !sight.sees(frame.to_local(at), round))
        };
        let hides = |at: Vec3, round: f32| unseen(at, round) || self.crafts.hides(at);
        let hidden = water::Hidden { unseen: &unseen, stands: &hides, folds: sight.is_none(), hulls: &self.crafts.hulls(self.tick), bases: &self.crafts.bases, rooms: self.crafts.within(eye).is_some(), scares: &self.scares() };
        // The rest of the sea is before the eye only, but crafts and divers are few and
        // some are long.
        let cone = water::Cone::of(&camera);
        let past = |at: Vec3, round: f32| cone.is_some_and(|cone| cone.past(at, round));
        let ahead = water::Hidden {
            unseen: &|at, round| past(at, round) || unseen(at, round),
            stands: &|at, round| past(at, round) || hides(at, round),
            ..hidden
        };
        water::draw_scene(d, camera, eye, self.tick, &self.tuning.water, hidden, lamp, &|d, side, reach| {
            match (side, over) {
                (Side::Under, _) => {
                    self.draw_deep(d, eye, reach, own, ahead);
                    self.draw_crafts(d, Part::Under, eye, reach, own, &unseen);
                    if !over {
                        self.draw_drops(d, eye, reach);
                    }
                    self.draw_crew(d, eye, reach, own, false, &unseen);
                    self.light(d, &camera, over.then_some(side), if over { reach.min(lamps::FROM_ABOVE) } else { reach }, own);
                }
                (Side::Over, true) => {
                    self.draw_crafts(d, Part::Over, eye, reach, own, &unseen);
                    self.draw_hunt(d, Part::Over, eye, reach);
                    self.draw_crabs(d, eye, Which::Dry, &unseen);
                    self.life.draw_dry(d, eye, reach, self.tick, &unseen);
                    self.draw_pins(d, Side::Over, true, eye, reach, ahead);
                    self.draw_drops(d, eye, reach);
                    self.draw_thrown(d, eye, reach, false);
                    self.draw_crew(d, eye, reach, own, true, &unseen);
                    self.light(d, &camera, Some(side), reach, own);
                }
                (Side::Over, false) => {}
            }
        });
    }
}

/// How deep a fin that is put down splashes.
const WADES: f32 = 1.5;

/// How far lights are seen in a room with no window, where there is no murk.
const INDOORS: f32 = 1200.0;

impl Game for World {
    const NAME: &'static str = "abyss";
    const TITLE: &'static str = "Abyss";
    const ICON: Option<&'static [u8]> = Some(include_bytes!("../icon.png"));

    const CANVAS_SIZE: (u32, u32) = CANVAS_SIZE;

    /// The window draws the scenes on the GPU, at its own size (the engine's A192).
    const GPU_SCENE: bool = true;
    /// What is over the scene is drawn at the window's own size, so its letters are sharp.
    /// All of it comes through [`letters::set`], which puts nothing there that cannot be.
    const WINDOW_DRAW_MAX: (u32, u32) = (1920, 1080);
    /// Soft shadows, dark corners and thrown light, `[water.soft]` (its A227).
    const SOFT_LIGHT: bool = true;

    /// Four divers at once, by rollback over iroh. A friend may join a match
    /// that runs, and a world may be shared by twice as many.
    const PLAYERS: u32 = SEATS as u32;
    const NETCODE: Netcode = Netcode::Rollback;
    /// Two frames, a thirtieth of a second, for the others' inputs to arrive:
    /// co-op does not turn on a frame.
    const ROLLBACK_DELAY: u32 = 2;
    const JOIN_RUNNING: Joining = Joining::Friends;
    const SHARED_WORLDS: u32 = 3;

    /// The shipped game opens on a title screen with three saves, and its menu
    /// saves at any moment.
    const SLOTS: u32 = 3;
    const SAVE_ANYWHERE: bool = true;

    /// The menu is a depth line, with the tablet as its page: `menu.rs`.
    const MENU: MenuLook = menu::LOOK;
    const PAGES: &'static [MenuPage] = menu::PAGES;

    /// Mouse look: the window holds the mouse, and each step's input has how
    /// far it moved.
    const LOOK: bool = true;

    /// It is for computers: its page does not start on a phone or a tablet (the
    /// engine's A200).
    const TOUCH: Touch = Touch::NoPhones;

    /// How far a sound carries.
    const HEARING: f32 = 520.0;

    const ACTIONS: &'static [Action] = &[
        Action::new("fire", "Fire").key(Bind::MouseLeft).key(Bind::F).pad(Bind::PadRT),
        Action::new("mine", "Cut ore").key(Bind::MouseRight).key(Bind::R).pad(Bind::PadLT),
        Action::new("use", "Use").key(Bind::E).pad(Bind::PadWest),
        Action::new("tablet", "Tablet").key(Bind::Tab).pad(Bind::PadNorth),
        Action::new("build", "Build").key(Bind::B).pad(Bind::PadLB),
        Action::new("lamp", "Lamp").key(Bind::L).pad(Bind::PadRB),
        Action::new("ping", "Sonar, next to throw").key(Bind::Q).pad(Bind::PadLeftStick),
        Action::new("decoy", "Throw, decoy").key(Bind::C).pad(Bind::PadRightStick),
        Action::new("view", "Outside view").key(Bind::V),
        Action::new("mark", "Mark for the crew").key(Bind::MouseMiddle).key(Bind::G).pad(Bind::PadUp),
        Action::new("boost", "Booster").key(Bind::Shift).pad(Bind::PadDown),
    ];

    /// Every file in `assets/`, by its path from that folder,
    /// embedded with `include_bytes!`. A test fails on a file there that this list
    /// leaves out.
    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile {
            name: "breath.wav",
            bytes: include_bytes!("../assets/breath.wav"),
        },
        AssetFile {
            name: "breath_short.wav",
            bytes: include_bytes!("../assets/breath_short.wav"),
        },
        AssetFile {
            name: "deep.wav",
            bytes: include_bytes!("../assets/deep.wav"),
        },
        AssetFile {
            name: "trench.wav",
            bytes: include_bytes!("../assets/trench.wav"),
        },
        AssetFile {
            name: "dress.mesh",
            bytes: include_bytes!("../assets/dress.mesh"),
        },
        AssetFile {
            name: "giants.mesh",
            bytes: include_bytes!("../assets/giants.mesh"),
        },
        AssetFile {
            name: "far.mesh",
            bytes: include_bytes!("../assets/far.mesh"),
        },
        AssetFile {
            name: "pieces.mesh",
            bytes: include_bytes!("../assets/pieces.mesh"),
        },
        AssetFile {
            name: "palette.txt",
            bytes: include_bytes!("../assets/palette.txt"),
        },
        AssetFile {
            name: "baked.txt",
            bytes: include_bytes!("../assets/baked.txt"),
        },
        AssetFile {
            name: "floor.mesh",
            bytes: include_bytes!("../assets/floor.mesh"),
        },
        AssetFile {
            name: "sea.land",
            bytes: include_bytes!("../assets/sea.land"),
        },
        AssetFile {
            name: "caves.mesh",
            bytes: include_bytes!("../assets/caves.mesh"),
        },
        AssetFile {
            name: "trim.mesh",
            bytes: include_bytes!("../assets/trim.mesh"),
        },
        AssetFile {
            name: "rim.mesh",
            bytes: include_bytes!("../assets/rim.mesh"),
        },
        AssetFile {
            name: "surface.mesh",
            bytes: include_bytes!("../assets/surface.mesh"),
        },
        AssetFile {
            name: "ship.mesh",
            bytes: include_bytes!("../assets/ship.mesh"),
        },
        AssetFile {
            name: "models.mesh",
            bytes: include_bytes!("../assets/models.mesh"),
        },
        AssetFile {
            name: "vessels.mesh",
            bytes: include_bytes!("../assets/vessels.mesh"),
        },
        AssetFile {
            name: "base.mesh",
            bytes: include_bytes!("../assets/base.mesh"),
        },
        AssetFile {
            name: "boat.mesh",
            bytes: include_bytes!("../assets/boat.mesh"),
        },
        AssetFile {
            name: "rig.mesh",
            bytes: include_bytes!("../assets/rig.mesh"),
        },
        AssetFile {
            name: "jetski.mesh",
            bytes: include_bytes!("../assets/jetski.mesh"),
        },
        AssetFile {
            name: "marlin.mesh",
            bytes: include_bytes!("../assets/marlin.mesh"),
        },
        AssetFile {
            name: "walker.mesh",
            bytes: include_bytes!("../assets/walker.mesh"),
        },
        AssetFile {
            name: "diver.mesh",
            bytes: include_bytes!("../assets/diver.mesh"),
        },
        AssetFile {
            name: "life.mesh",
            bytes: include_bytes!("../assets/life.mesh"),
        },
        AssetFile {
            name: "rooms.mesh",
            bytes: include_bytes!("../assets/rooms.mesh"),
        },
        AssetFile {
            name: "reef.mesh",
            bytes: include_bytes!("../assets/reef.mesh"),
        },
        AssetFile {
            name: "atoll.mesh",
            bytes: include_bytes!("../assets/atoll.mesh"),
        },
        AssetFile {
            name: "sounds.toml",
            bytes: include_bytes!("../assets/sounds.toml"),
        },
        AssetFile {
            name: "chart.sprites",
            bytes: include_bytes!("../assets/chart.sprites"),
        },
        AssetFile {
            name: "chart.png",
            bytes: include_bytes!("../assets/chart.png"),
        },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        let rng = Rng::new(seed);
        let mut ids = Ids::new();
        // A new crew has the rig and no boat. In every other scenario it has bought one.
        let bare = tuning.start.strip_suffix(" night").unwrap_or(&tuning.start) == START;
        let boat = (!bare).then(|| Craft::new(ids.next_id(), CraftKind::Tender, START_BOAT, -PI / 2.0, &tuning));
        let crafts = Crafts {
            list: boat.into_iter().collect(),
            bases: Vec::new(),
            decoys: Vec::new(),
            bolts: Vec::new(),
            works: works::Works::default(),
        };
        let start = tuning.start.clone();
        let mut world = World {
            rng,
            crew: Crew::new(&tuning),
            supply: Supply { has_boat: !bare, ..Supply::new(&tuning.supply) },
            tuning,
            tick: 0,
            played: 0,
            ids,
            crafts,
            life: Life::default(),
            mining: Mining::default(),
            arms: Arms::new(),
            hunt: hunt::Hunt::default(),
            bubbles: Vec::new(),
            marks: Vec::new(),
            pins: Vec::new(),
            explored: chart::Explored::blank(),
            lessons: Lessons::default(),
            kills: 0,
            losses: 0,
            mined: 0,
            deepest: 0.0,
            finds: 0,
            motions: Decor::new(),
            slides: Decor::new(),
            wakes: Decor::new(),
            eyes: Decor::new(),
            close: Decor::new(),
            stirs: Decor::new(),
            alarms: Decor::new(),
        };
        // Any start with ` night` after it is that one at night.
        let start = start.strip_suffix(" night").map_or(start.as_str(), |start| {
            world.tick = surface::DAY * 8 / 10;
            start
        });
        if start != START && start != BOAT {
            world.stage(start);
            world.deepest = (-world.body(1).z).max(0.0);
        }
        // Last, after what was staged, as in a save of an older release.
        world.add_craft(CraftKind::Rig, rig::AT, 0.0);
        // The reef between the rig and where a boat lay at the start of older worlds.
        world.explored.reveal(START_BOAT.ground(), chart::AT_FIRST);
        world.explored.reveal(rig::AT.ground(), chart::AT_FIRST);
        world.explore();
        world.tend(true);
        world
    }

    /// Seat 0 alone.
    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.step_players(&[*input], events);
    }

    /// Every player moves, then every one acts, in the order of their seats.
    fn step_players(&mut self, inputs: &[Input], events: &mut Vec<Event>) {
        self.tick = self.tick.wrapping_add(1);
        self.played = self.played.wrapping_add(1);

        // Who is here, each with their input of this step.
        let seats: [Input; SEATS] = std::array::from_fn(|seat| inputs.get(seat).copied().unwrap_or(Input::AWAY));
        let (came, went) = self.seat(&seats);
        events.extend(went.into_iter().map(|member| Event::Left { member }));
        for member in came {
            let seat = self.crew.get(member).seat.unwrap_or(0);
            events.push(Event::Joined { member, seat });
        }
        let here = self.crew.here();

        // The craft, each under the hand at its helm, then the divers.
        let crew = &self.crew;
        let helm = |craft: u32| crew.pilot(craft).map_or(Input::NONE, |diver| diver.moves());
        let were_up = self.subs_up();
        let were: Vec<(u32, Vec3)> = self.crafts.list.iter().map(|craft| (craft.id, craft.pos)).collect();
        self.crafts.step(helm, &self.tuning);
        self.step_vessels(&were, events);
        self.tell_surfaced(&were_up, events);
        for &member in &here {
            let went = self.move_diver(member);
            let (at, deep) = (self.body(member).into(), self.crew.get(member).pos.z < -WADES);
            match went {
                Went::Dived => events.push(Event::Dived { member, at }),
                Went::Stepped => events.push(Event::Stepped { member, deep, at }),
                Went::On | Went::Swam => {}
            }
        }

        // What orbit sends and the boat makes, then what each of them does.
        self.supply_step(events);
        for &member in &here {
            self.learn(member);
            if self.crew.get(member).panel.is_some() {
                self.crew.get_mut(member).kit.step_notes();
                self.work_panel(member, events);
            } else {
                self.act(member, events);
            }
        }
        self.cut(&here, events);
        for &member in &here {
            self.step_rig(member, events);
        }
        self.step_hunt(events);
        self.step_baits(events);

        // The creatures, and their bites.
        let prey = self.prey();
        let (crafts, tick) = (&self.crafts, self.tick);
        let walls = |at: Vec3, radius: f32| crafts.walls(at, radius, tick);
        let life = &self.tuning.life;
        let bulks = self.bulks();
        let held: Vec<Quarry> = self.life.creatures.iter().filter_map(|creature| creature.grips()).collect();
        let around = Around { prey: &prey, walls: &walls, bulks: &bulks, held: Some(&held) };
        let bites = self.life.step(around, life, tick, &mut self.rng, &mut self.ids, events);
        self.bitten(&bites, events);
        self.out_of_the_giant();
        self.hold_fast();

        // What was thrown, the shots, and their blasts.
        self.step_thrown(events);
        self.step_arms(events);
        self.walker_blows(events);
        self.step_works(events);

        let told = events.len();
        self.step_leviathans(events);
        // Those that the creatures' own step told of are before that.
        let before = events.iter().position(|event| matches!(event, Event::Leviathan { .. })).unwrap_or(told);
        self.tell_of_leviathans(&events[before..]);

        for &member in &here {
            let (out, woke, low) = self.breathe(member);
            let at = self.body(member).into();
            if out {
                let ore = self.lost_pack(member);
                self.losses += 1;
                events.push(Event::BlackedOut { member, ore, at });
            }
            if woke {
                events.push(Event::Woke { member });
            }
            if low {
                events.push(Event::AirLow { member, at });
            }
            self.deepest = self.deepest.max(-self.body(member).z);
            // Whose rooms they are in, to wake or come back there.
            if let Some(id) = self.crew.get(member).aboard()
                && let Some(aboard) = self.crafts.aboard(id)
            {
                let rooms = aboard.roomy().then_some(id);
                if rooms.is_some() || self.crafts.is_home(id) {
                    self.crew.get_mut(member).quarters = rooms;
                }
            }
        }
        if self.tick.is_multiple_of(chart::EVERY) {
            self.explore();
        }
        self.told_of_the_light();
        self.service(events);

        self.tend(false);
        self.bubble();
        self.step_marks();
        Lessons::step_in(self, lessons::LESSONS, |world| &mut world.lessons);
        self.motions.step(self.tick, Motions::default, |motions| motions.follow(&self.cues()));
        self.slides.step(self.tick, Slides::default, |slides| slides.follow(&self.all_door_wants()));
        self.wakes.step(self.tick, Wakes::default, |wakes| wakes.follow(&self.crafts.list, self.tick));
        self.eyes.step(self.tick, Eyes::default, |eyes| {
            eyes.follow(|member| self.lifts(member), |member| self.in_its_arms(member), |member, was, lift| self.free_eye(member, was, lift));
        });
        self.close.step(self.tick, Close::default, |close| {
            close.follow(|member| self.off_themself(member, self.view(self.crew.get(member).seat?.into()).0));
        });
        self.stirs.step(self.tick, Stirs::default, |stirs| stirs.follow(self));
        self.alarms.step(self.tick, Alarms::default, |alarms| alarms.follow(self));
    }

    /// Seat 0's view.
    fn draw(&self, d: &mut DrawList) {
        self.draw_seat(0, d);
    }

    fn draw_menu(&self, seat: u32, menu: &MenuView, d: &mut DrawList) {
        menu::draw(self, seat, menu, d);
    }

    fn open_page(&mut self, seat: u32, _page: &str) {
        menu::open(self, seat);
    }

    fn step_page(&mut self, seat: u32, _page: &str, input: &Input, prev: &Input) -> PageStep {
        menu::step(self, seat, input, prev)
    }

    fn draw_seat(&self, seat: u32, d: &mut DrawList) {
        let (eye, camera) = self.view(seat);
        let camera = self.shaken(camera);
        let lamp = self.crew.seated(seat).map_or(0.0, |diver| self.lamp(diver.member));
        let own = self.crew.seated(seat).map(|diver| diver.member);
        self.draw_sea(d, eye, camera, lamp, own);
        let round = match self.crafts.within(eye) {
            None => water::Round::Open,
            Some(_) if self.blind(eye) => water::Round::Walls,
            Some(_) => water::Round::Windows,
        };
        water::finish(d, eye, self.tick, round);
        if let Some(diver) = self.crew.seated(seat) {
            passage::draw_dark(d, self.dark(diver.member));
        }
        let mut lines = DrawList::new();
        self.draw_lines(seat, &mut lines);
        letters::set(&lines, d);
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }

    fn check_invariants(&self) -> Result<(), String> {
        self.crafts.check(&self.tuning)?;
        self.crafts.works.check(&self.tuning.works)?;
        self.crew.check(self)?;
        self.lessons.check(lessons::LESSONS)?;
        pins::check(&self.pins)?;
        chart::check(self)?;
        self.check_hunt()?;
        let coming = self.supply.drops.iter().any(|drop| drop.vessel == Some(Good::Tender));
        if self.supply.has_boat != (self.crafts.tender().is_some() || coming) {
            return Err(format!("the crew has a boat, orbit thinks: {}", self.supply.has_boat));
        }
        let kits: Vec<_> = self.crew.divers.iter().map(|diver| &diver.kit).collect();
        self.supply.check(&kits, self.tick, &self.tuning.supply)?;
        let tuning = &self.tuning;
        if self.life.creatures.len() > tuning.life.most {
            return Err(format!(
                "{} creatures, more than {}",
                self.life.creatures.len(),
                tuning.life.most
            ));
        }
        for creature in &self.life.creatures {
            let at = creature.pos;
            if !(at.is_finite() && creature.vel.is_finite()) || creature.hp <= 0 {
                return Err(format!(
                    "creature {} at ({}, {}, {}) has {} hp",
                    creature.id, at.x, at.y, at.z, creature.hp
                ));
            }
            if at.z > creature.kind.top() || at.z < seabed::floor_height(at.x, at.y) {
                return Err(format!(
                    "creature {} at ({}, {}, {}) is above the surface or under the floor",
                    creature.id, at.x, at.y, at.z
                ));
            }
        }
        for node in &self.mining.touched {
            if node.left > mining::SHARDS || node.cut >= tuning.laser.shard_steps.max(1) * 10 {
                return Err(format!(
                    "node {} has {} shards and {} tenths of cutting",
                    node.spot, node.left, node.cut
                ));
            }
        }
        if !(0.0..=1.0).contains(&self.mining.noise) {
            return Err(format!("the noise is {}, outside 0 to 1", self.mining.noise));
        }
        self.check_thrown()?;
        if let Some(torpedo) = (self.arms.torpedoes.iter()).find(|t| !t.pos.is_finite()) {
            return Err(format!("torpedo {} is nowhere", torpedo.id));
        }
        if (self.arms.blasts.iter()).any(|b| self.tick.wrapping_sub(b.born) >= arms::BLAST_STEPS) {
            return Err("a blast that is over is still in the state".to_string());
        }
        let stale = |b: &Bubble| self.tick.wrapping_sub(b.born) >= water::BUBBLE_STEPS;
        if self.bubbles.len() > water::MAX_BUBBLES || self.bubbles.iter().any(stale) {
            return Err(format!(
                "{} bubbles, more than {} or one that has burst",
                self.bubbles.len(),
                water::MAX_BUBBLES
            ));
        }
        Ok(())
    }

    fn sound(event: &Event) -> Option<&'static str> {
        match event {
            Event::Fired { shot: Shot::Rivet, .. } => Some("rivet"),
            Event::Fired { shot: Shot::Slug, .. } => Some("slug"),
            Event::Fired { .. } => Some("fire"),
            Event::Threw { .. } => Some("throw"),
            Event::Rattled { .. } => Some("rattle"),
            Event::Dry { .. } => Some("dry"),
            Event::Exploded { reach, .. } if *reach < arms::SMALL => Some("burst"),
            Event::Exploded { .. } => Some("blast"),
            Event::Killed { .. } => Some("killed"),
            Event::Mined { .. } => Some("mined"),
            Event::Took { .. } => Some("gather"),
            Event::Found { .. } => Some("find"),
            Event::Alerted { .. } | Event::Spotted { .. } | Event::Called { .. } => Some("alerted"),
            Event::Bitten { who: Quarry::Diver(_), .. } => Some("hurt"),
            Event::Bitten { .. } => Some("bitten"),
            Event::CraftLost { .. } | Event::BlackedOut { .. } => Some("lost"),
            Event::Banked { .. } => Some("banked"),
            Event::Supply { what, .. } => what.sound(),
            Event::Marked { .. } | Event::Pinned { .. } => Some("scanned"),
            Event::Joined { .. } => Some("horn"),
            Event::Dived { .. } => Some("splash_in"),
            Event::Boarded { .. } => Some("board"),
            Event::Stepped { deep: false, .. } => Some("slap"),
            Event::Stepped { deep: true, .. } => Some("wade"),
            Event::Hit { .. } => Some("struck"),
            Event::Stunned { .. } => Some("stunned"),
            Event::Leviathan { does, .. } => Some(match does {
                Does::Stirs => "stirs",
                Does::Seizes => "seized",
                Does::LetsGo => "let_go",
                Does::Inks => "ink",
                Does::Dies => "leviathan_dead",
                Does::Returns => "stirs",
            }),
                        Event::AirLow { .. } => Some("air_low"),
            Event::Woke { .. } | Event::Revived { .. } => Some("wake"),
            Event::Left { .. } | Event::HoldFull { .. } | Event::Unpinned { .. } => None,
            Event::Vessel(event) => Some(event.sound()),
            Event::Hunt(event) => event.sound(),
            Event::Works(event) => Some(event.sound()),
        }
    }

    fn sound_place(event: &Event) -> Option<[f32; 3]> {
        match *event {
            Event::Dived { at, .. }
            | Event::Boarded { at, .. }
            | Event::Stepped { at, .. }
            | Event::Fired { at, .. }
            | Event::Dry { at, .. }
            | Event::Exploded { at, .. }
            | Event::Threw { at, .. }
            | Event::Rattled { at }
            | Event::Hit { at, .. }
            | Event::Killed { at, .. }
            | Event::Mined { at, .. }
            | Event::Took { at, .. }
            | Event::Found { at, .. }
            | Event::Alerted { at, .. }
            | Event::Spotted { at, .. }
            | Event::Called { at, .. }
            | Event::Bitten { at, .. }
            | Event::Stunned { at, .. }
            | Event::Leviathan { does: Does::Seizes | Does::LetsGo | Does::Inks, at, .. }
            | Event::AirLow { at, .. }
            | Event::BlackedOut { at, .. }
            | Event::Revived { at, .. }
            | Event::CraftLost { at, .. }
            | Event::Banked { at, .. } => Some(at),
            // What concerns the whole crew is heard by all of it.
            Event::Supply { ref what, at } => what.placed().then_some(at),
            Event::Vessel(ref event) => Some(event.at()),
            Event::Hunt(ref event) => Some(event.at()),
            Event::Works(ref event) => Some(event.at()),
            Event::Marked { .. } | Event::Pinned { .. } | Event::Unpinned { .. } | Event::Joined { .. } | Event::Left { .. } | Event::HoldFull { .. } | Event::Woke { .. } | Event::Leviathan { .. } => None,
        }
    }

    /// Each seat hears from its diver's head, or from the sub they are in.
    fn listener(&self, seat: u32) -> Option<Listener> {
        let (eye, camera) = self.view(seat);
        let head = self.crew.seated(seat).map_or(eye, |diver| self.head(diver.member));
        Some(camera.listener(head))
    }

    /// The sounds that last: the engines, the cutters and the breath, each at
    /// its place, and the water round this seat's ears.
    fn voices(&self, seat: u32, voices: &mut Voices) {
        voices::name(self, seat, voices);
    }

    fn saves(event: &Event) -> bool {
        match event {
            Event::Banked { .. } | Event::Pinned { .. } | Event::Unpinned { .. } => true,
            Event::Supply { what, .. } => matches!(
                what,
                SupplyEvent::Ordered { .. }
                    | SupplyEvent::Stowed { .. }
                    | SupplyEvent::Sent { .. }
                    | SupplyEvent::RequestMet { .. }
                    | SupplyEvent::Arrived { .. }
            ),
            _ => false,
        }
    }

    fn save(&self) -> Option<Save> {
        Some(Save::of(&self.kept()))
    }

    fn load(seed: u64, tuning: Tuning, save: &Save) -> Result<Self, String> {
        World::from_kept(seed, tuning, save.read()?)
    }

    fn summary(&self) -> Option<String> {
        let minutes = self.played / 3600;
        let tier = self.supply.contracts.tier() + 1;
        Some(format!("{}h{:02} tier {tier}, {} cr", minutes / 60, minutes % 60, self.supply.credits))
    }

    fn goals(&self, goals: &mut Goals) {
        self.lessons.goals(lessons::LESSONS, goals);
        goals.reach("mined", self.mined > 0);
        goals.reach("banked", !self.supply.stores.is_empty());
        goals.reach("contract", !self.supply.contracts.met.is_empty());
        goals.reach("request", self.supply.requests.met > 0);
        goals.reach("ordered", !self.supply.drops.is_empty());
        goals.reach("kill", self.kills > 0);
        goals.reach("slope", self.deepest >= 185.0);
        goals.reach("trench", self.deepest >= 700.0);
        goals.reach("lost", self.losses > 0);
        goals.reach("dived", self.crew.divers.iter().any(|d| d.here() && d.at == At::Water));
        goals.reach("helm", self.crew.divers.iter().any(|d| d.here() && d.helm().is_some()));
    }

    /// The cube of water seat 0's diver is in, and which of eight ways they
    /// face.
    fn place(&self, place: &mut Place) {
        let member = self.crew.seated(0).map_or(1, |diver| diver.member);
        let (at, (heading, _)) = (self.body(member), self.view_of(member));
        place.key("x", (at.x / 64.0) as i32);
        place.key("y", (at.y / 64.0) as i32);
        place.key("z", (at.z / 64.0) as i32);
        place.key("way", ((heading + PI) / (2.0 * PI) * 8.0) as i32 % 8);
        place.at(at.x as i32, at.y as i32);
    }
}
