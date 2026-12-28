//! Where the game's world calls supply: a diver's turn with where they are,
//! the crew's step, and what an event of supply does to the rest.

use engine::prelude::*;

use super::contracts::{CONTRACTS, TIERS};
use super::goods::{Class, Good};
use super::hands::Fight;
use super::screens::Page;
use super::stock::Stock;
use super::turn::{Given, Station, Turn};
use super::uplink::Float;
use super::{Asked, Place, SupplyEvent};
use crate::base::Base;
use crate::arms::{Shot, Torpedo};
use crate::craft::station::Post;
use crate::craft::{Aboard, Craft, CraftKind};
use crate::crew::{At, Prompt};
use crate::ways::facing;
use crate::{Event, FIRE, TABLET, USE, World, rig, seabed, walker};

/// How deep the water must be where a drop lands: a vessel wants more.
const POD_WATER: f32 = 14.0;
const VESSEL_WATER: f32 = 46.0;
/// A boat is long and draws little.
const BOAT_WATER: f32 = 26.0;
/// The large sub draws more than any reef has.
const LARGE_WATER: f32 = 84.0;
/// The water a drop leaves between it and the rig's decks.
const BY_THE_RIG: f32 = 24.0;
/// How deep a vessel floats as its cradle lets go of it.
const FLOATS: f32 = 16.0;
/// How far from where the rig hauls pods in a drop comes down at the least: over
/// `haul_reach`, and what the waves carry it.
const OFF_ITS_LINES: f32 = 84.0;

/// Whether the water at `at` is deep and clear for `room` units round, and
/// no craft lies there.
pub(super) fn open_water(crafts: &[Craft], at: Vec2, room: f32) -> bool {
    let deep = match room {
        room if room > 100.0 => LARGE_WATER,
        room if room > 50.0 => BOAT_WATER,
        room if room > 20.0 => VESSEL_WATER,
        _ => POD_WATER,
    };
    let clear = |at: Vec2| {
        let edge = seabed::MARGIN;
        let inside = Rect::new(edge, edge, seabed::EAST - edge * 2.0, seabed::SOUTH - edge * 2.0).contains(at);
        inside && seabed::floor_height(at.x, at.y) < -deep && !seabed::solid(at.at_height(-deep / 2.0), deep / 3.0)
    };
    // Near enough to one another that no stack of rock stands between two.
    let rings = if room > 100.0 { 5 } else { 2 };
    clear(at)
        && (1..=rings).rev().all(|ring| {
            let ways = if room > 100.0 { ring * 8 } else { 8 };
            (0..ways).all(|way| {
                let out = Vec2::from_angle(way as f32 * std::f32::consts::TAU / ways as f32);
                clear(at + out * (room * ring as f32 / rings as f32))
            })
        })
        && (crafts.iter()).all(|craft| match craft.kind {
            // By its decks: what comes down off its side is by it all the same.
            // And out of reach of its lines, or it would haul in what nobody has seen land.
            CraftKind::Rig => rig::off(at) > room + BY_THE_RIG && rig::HAULS.iter().all(|hook| ((rig::AT + *hook).ground() - at).length() > OFF_ITS_LINES),
            kind => (craft.pos.ground() - at).length() > kind.bound() + room,
        })
}

impl World {
    /// Where a boat may come down in the rig's drydock, while nothing lies there.
    fn free_cradle(&self) -> Option<Vec2> {
        let at = (rig::AT + rig::CRADLE).ground();
        let clear = self.crafts.list.iter().all(|craft| craft.kind == CraftKind::Rig || (craft.pos.ground() - at).length() > craft.kind.bound() + 100.0);
        clear.then_some(at)
    }

    /// Whether a drop that wants `room` units round may land at a place.
    pub fn clear_water(&self, at: Vec2, room: f32) -> bool {
        open_water(&self.crafts.list, at, room)
    }

    /// What a diver may do of supply where they are.
    pub fn supply_place(&self, member: u8) -> Place {
        // What a diver orders comes down round the boat or the rig, whichever is nearer.
        let home = self.home_of(member);
        let diver = self.crew.get(member);
        let id = match diver.at {
            At::Deck { craft } => Some(craft),
            _ => None,
        };
        if id == Some(home.id) {
            return Place {
                stores: true,
                uplink: true,
                workshop: true,
                boat: home.pos.ground(),
                dock: self.free_cradle().filter(|_| home.kind == CraftKind::Rig),
                fitted: self.fitted(),
                ..Place::NOWHERE
            };
        }
        // The large sub and a base share the crew's stores, and have a
        // workshop where they have a bench. A base calls orbit by its uplink.
        let rooms = id.and_then(|id| self.crafts.aboard(id)).filter(Aboard::roomy);
        let post = rooms.as_ref().and_then(|rooms| rooms.station(diver.pos, diver.heading));
        let cable = id.and_then(|id| self.cable_at(id));
        Place {
            stores: rooms.is_some(),
            uplink: cable.is_some(),
            workshop: post.is_some_and(|post| post.post == Post::Bench),
            suits: post.is_some_and(|post| post.post == Post::Rig) && matches!(rooms, Some(Aboard::Base(base)) if !base.hull.dark()),
            base: matches!(rooms, Some(Aboard::Base(_))),
            cable,
            float: id.map_or(Float::None, |id| self.float_at(id)),
            // What an uplink can't have fitted there goes to the drydock, not to a boat
            // that has none.
            boat: rig::AT.ground(),
            fitted: self.fitted(),
            ..Place::NOWHERE
        }
    }

    /// A diver's turn at supply: their pages, their weapon, what is near.
    pub(crate) fn supply_turn(&mut self, member: u8, events: &mut Vec<Event>) -> Given {
        let prompt = self.prompt(member);
        let place = self.supply_place(member);
        let hand = self.body(member);
        let (heading, tilt) = self.view_of(member);
        let aim = facing(heading, tilt);
        let station = match prompt {
            Some(Prompt::Orders) => Station::Terminal,
            Some(Prompt::Bench) => Station::Bench,
            Some(Prompt::Store) => Station::Locker,
            Some(Prompt::Suit) => Station::Rig,
            _ => Station::None,
        };
        let most = self.crew.get(member).gear(&self.tuning);
        let diver = self.crew.get_mut(member);
        let swims = diver.at == At::Water;
        // What floats by a beach is taken from it too.
        let in_water = swims || diver.at == At::Ashore;
        // Their hands are full of a base's part while they build.
        let builds = diver.build.is_some();
        let turn = Turn {
            by: u32::from(member),
            place,
            station,
            at: hand,
            hand: hand + aim * 6.0,
            aim,
            in_water,
            free: swims && !builds,
            claimed: builds || prompt.is_some_and(|prompt| !prompt.supplies()),
            air: diver.air as f32,
            health: diver.health as f32,
            health_most: most.health as f32,
            input: &diver.input,
            prev: &diver.prev,
            fire: FIRE,
            using: USE,
            pack: TABLET,
        };
        let mut said = Vec::new();
        let mut asked = Asked {
            tick: self.tick,
            rng: &mut self.rng,
            ids: &mut self.ids,
            tuning: &self.tuning.supply,
            events: &mut said,
        };
        let crafts = &self.crafts.list;
        let open = |at: Vec2, room: f32| open_water(crafts, at, room);
        let given = self.supply.turn(&turn, &mut diver.kit, (&mut self.life, &self.tuning.life), &mut asked, &open);
        if diver.kit.loaded && diver.kit.loaded_in.is_none() {
            diver.kit.loaded_in = diver.aboard();
        }
        // The part they picked is in their hands, and with nothing to build there is
        // nothing to pick.
        if let Some(part) = diver.kit.screen.picked.take().and_then(Good::base_part) {
            diver.build = diver.build.map(|_| part);
        }
        if diver.build.is_none() && diver.kit.screen.page == Some(Page::Parts) {
            diver.kit.screen.close();
        }
        // What they wear may have changed, and what they used helps them.
        let most = diver.gear(&self.tuning);
        diver.health = (diver.health + given.health as i32).min(most.health);
        diver.air = (diver.air + (given.air * STEPS_A_SECOND) as u32).min(most.air);
        let rigs = station == Station::Rig && given.used && given.busy;
        self.supplied(said, events);
        if rigs {
            self.step_on_the_rig(member);
        }
        self.loose_slugs(events);
        given
    }

    /// The slugs of the brimstone gun go on as shots, for they burst.
    fn loose_slugs(&mut self, events: &mut Vec<Event>) {
        let reach = self.tuning.supply.hands.brimstone.reach;
        let left = (reach / (self.tuning.arms.slug_speed * DT).max(0.1)).ceil() as u32;
        for slug in std::mem::take(&mut self.supply.hands.slugs) {
            let shot = Torpedo { id: 0, shot: Shot::Slug, by: slug.by as u8, pos: slug.from, way: slug.way, left };
            self.arms.fire(&mut self.ids, shot, events);
        }
    }

    /// The crew's part of a step: makings, drops, bolts and what floats.
    pub(crate) fn supply_step(&mut self, events: &mut Vec<Event>) {
        let mut said = Vec::new();
        let boat = self.crafts.tender().map(|boat| boat.pos.ground());
        let hooks: Vec<Vec2> = boat.into_iter().chain(rig::HAULS.map(|at| (rig::AT + at).ground())).collect();
        let cables: Vec<_> = self.crafts.bases.iter().filter_map(Base::cable).collect();
        self.supply.tie_cables(&cables);
        self.supply.step(self.tick, &hooks, &self.tuning.supply, &mut said);
        self.send_goods_off(&mut said);
        self.supply.hands.step(&mut Fight {
            life: &mut self.life,
            breeds: &self.tuning.life,
            tuning: &self.tuning.supply.hands,
            ids: &mut self.ids,
            tick: self.tick,
            events: &mut said,
        });
        self.supplied(said, events);
    }

    /// What events of supply do to the rest of the world, and to the feeds of
    /// those they concern.
    pub fn supplied(&mut self, said: Vec<SupplyEvent>, events: &mut Vec<Event>) {
        for event in said {
            match event {
                SupplyEvent::Slain { kind, .. } => {
                    self.kills += 1;
                    self.supply.requests.slain(kind);
                }
                SupplyEvent::Used { by, good: Good::Patch } => self.patch_near(by as u8),
                SupplyEvent::Arrived { good: Good::Pike, x, y, heading } => {
                    self.add_craft(CraftKind::Pike, vec3(x, y, -FLOATS), heading);
                    self.tell("A PIKE floats free: swim to it");
                }
                SupplyEvent::Arrived { good: Good::Tender, x, y, heading } => {
                    // In the drydock she lies along it, with her bow to the way out.
                    let docked = rig::in_dock(vec3(x, y, 0.0));
                    self.add_craft(CraftKind::Tender, vec3(x, y, 0.0), if docked { -std::f32::consts::FRAC_PI_2 } else { heading });
                    self.tell("Your boat, a TENDER, floats free: climb aboard");
                }
                SupplyEvent::Arrived { good: Good::Walker, x, y, heading } => {
                    // It sinks from there to its feet.
                    self.add_craft(CraftKind::Walker, vec3(x, y, walker::TOP), heading);
                    self.tell(&format!("A {} sinks to the sea floor: swim down to it", walker::NAME));
                }
                SupplyEvent::Arrived { good: Good::Jetski, x, y, heading } => {
                    self.add_craft(CraftKind::Jetski, vec3(x, y, 0.0), heading);
                    self.tell("A JETSKI floats free: swim to it");
                }
                SupplyEvent::Arrived { good: Good::Marlin, x, y, heading } => {
                    self.add_craft(CraftKind::Marlin, vec3(x, y, 0.0), heading);
                    self.tell("The MARLIN floats free: swim to her ladder");
                }
                SupplyEvent::Arrived { good: Good::Grampus, x, y, heading } => {
                    let draught = self.tuning.vessels.drive.draught;
                    self.add_craft(CraftKind::Grampus, vec3(x, y, -draught), heading);
                    self.tell("The GRAMPUS floats free");
                }
                SupplyEvent::Arrived { good, .. } => self.tell(&format!("The {} floats free", good.title())),
                SupplyEvent::DropSeen { .. } => self.tell("A drop is coming down"),
                SupplyEvent::PodHauled { .. } => self.tell("Pod hauled in to the stores"),
                SupplyEvent::PodCabled { .. } => self.tell("A pod is down the cable: it is in the stores"),
                SupplyEvent::ContractMet { contract, credits } => {
                    self.tell(&format!("{}: {credits} credits", contract.contract().title));
                    let opens = contract.contract().opens;
                    if !opens.is_empty() {
                        let mut names: Vec<&str> = opens.iter().take(3).map(|good| good.title()).collect();
                        let more = format!("{} more", opens.len().saturating_sub(3));
                        if opens.len() > 3 {
                            names.push(&more);
                        }
                        self.tell_for(&format!("Now open: {}", names.join(", ")), LONG);
                    }
                }
                SupplyEvent::TierOpened { tier } => {
                    let name = TIERS[(tier as usize).clamp(1, TIERS.len()) - 1].to_lowercase();
                    self.tell_for(&format!("New contracts: the {name}"), LONG);
                }
                SupplyEvent::RequestCame { request } => {
                    self.tell_for(&format!("Orbit asks: {}", request.request().title), LONG);
                }
                SupplyEvent::RequestMet { request, credits, rank } => {
                    let request = request.request();
                    self.tell(&format!("{}: {credits} credits", request.title));
                    for (good, count) in request.gives {
                        self.tell(&format!("Into the stores: {count} {}", good.title().to_lowercase()));
                    }
                    if let Some(rank) = rank {
                        self.tell_for(&format!("To orbit you are now: {rank}"), LONG);
                    }
                }
                SupplyEvent::LetGo { request, .. } => self.tell(&format!("Let go: {}", request.request().title)),
                SupplyEvent::Made { by, good, count } => {
                    if let Some(diver) = self.crew.divers.get_mut(by as usize - 1) {
                        diver.kit.note(&format!("Made {} {}", count, good.title()));
                    }
                }
                SupplyEvent::Stowed { by, pieces } => {
                    if let Some(diver) = self.crew.divers.get_mut(by as usize - 1) {
                        diver.kit.note(&format!("{pieces} stowed"));
                    }
                }
                _ => {}
            }
            let at = self.heard_at(&event).into();
            events.push(Event::Supply { what: event, at });
        }
    }

    /// Dress a diver for a scenario: `dusk` for the slope, `deep` for the trench,
    /// `suits` by a suit bay and `fitted` with things from one on them.
    pub(crate) fn outfit(&mut self, member: u8, name: &str) {
        let gear: &[Good] = match name {
            "dusk" => &[Good::PlatedSuit, Good::TwinTank, Good::Fins, Good::HandLamp, Good::Satchel, Good::Cutter, Good::BoltGun],
            "suits" | "fitted" => &[Good::ThermalSuit, Good::TwinTank, Good::Fins, Good::HandLamp, Good::Satchel, Good::Cutter, Good::BoltGun],
            "deep" => &[
                Good::AbyssalSuit,
                Good::Rebreather,
                Good::JetFins,
                Good::ArcLamp,
                Good::CargoHarness,
                Good::HeavyCutter,
                Good::RailSpear,
            ],
            _ => return,
        };
        let fits: &[Good] = if name == "fitted" { &[Good::ShoulderGun, Good::Booster, Good::Headlamp] } else { &[] };
        let diver = self.crew.get_mut(member);
        for good in gear {
            diver.kit.worn.wear(*good);
        }
        diver.kit.rig.on.extend(fits);
        diver.kit.pack = Stock::of(&[(Good::Medgel, 3), (Good::Flare, 4), (Good::AirFlask, 1), (Good::NoiseMaker, 3), (Good::Tnt, 3)]);
        diver.air = diver.gear(&self.tuning).air;
    }

    /// The crew as they are some hours in, for a scenario: three tiers of
    /// contracts met, credits, and stores of what those took and gave.
    pub(crate) fn stock_up(&mut self) {
        self.supply.credits = 6000;
        for contract in CONTRACTS.iter().filter(|contract| contract.tier <= 3) {
            self.supply.contracts.met.insert(contract.id);
        }
        for good in Good::all() {
            let count = match good.class() {
                Class::Raw if good.hunted() => 2,
                Class::Raw => 24,
                Class::Part => 12,
                Class::Field => 6,
                _ => continue,
            };
            self.supply.stores.add(good, count);
        }
    }

    /// A patch kit used: the hull a diver is in, or the nearest beside them,
    /// is mended a good part. With none that needs it the kit is kept.
    fn patch_near(&mut self, member: u8) {
        let (at, aboard) = (self.body(member), self.crew.get(member).aboard());
        let tuning = &self.tuning;
        let far = |craft: &Craft| match aboard {
            Some(id) if id == craft.id => 0.0,
            _ => (craft.pos - at).length() - craft.kind.bound(),
        };
        let hurt = (self.crafts.list.iter_mut())
            .filter(|craft| craft.whole() && !craft.dead && far(craft) < PATCH_REACH)
            .filter(|craft| craft.hull.points < craft.stats(tuning).hull)
            .min_by(|a, b| far(a).total_cmp(&far(b)));
        let said = match hurt {
            Some(craft) => {
                let most = craft.stats(tuning).hull;
                craft.hull.points = (craft.hull.points + PATCHES).min(most);
                format!("{} patched", craft.kind.title())
            }
            None => {
                self.crew.get_mut(member).kit.pack.add(Good::Patch, 1);
                "Nothing here needs a patch".to_string()
            }
        };
        self.crew.get_mut(member).kit.note(&said);
    }

    /// A line in the feed of everyone here.
    pub(crate) fn tell(&mut self, text: &str) {
        for diver in self.crew.divers.iter_mut().filter(|diver| diver.here()) {
            diver.kit.note(text);
        }
    }

    /// The same, for one that takes longer to read.
    pub(crate) fn tell_for(&mut self, text: &str, steps: u32) {
        for diver in self.crew.divers.iter_mut().filter(|diver| diver.here()) {
            diver.kit.note_for(text, steps);
        }
    }

    /// Where an event of supply is heard: from the diver whose doing it is,
    /// from the drop, or else from the boat.
    fn heard_at(&self, event: &SupplyEvent) -> Vec3 {
        match event {
            SupplyEvent::DropLanded { x, y, .. } | SupplyEvent::Arrived { x, y, .. } | SupplyEvent::LiftedOff { x, y } => vec3(*x, *y, 0.0),
            SupplyEvent::PodCabled { at, .. } | SupplyEvent::FloatAway { at, .. } => vec3(at[0], at[1], at[2]),
            _ => match event.by().or_else(|| event.from()) {
                Some(by) => self.body(by as u8),
                None => self.crafts.home().pos,
            },
        }
    }

    /// Let go of all a diver carries where they are. The pieces of it.
    pub(crate) fn lost_pack(&mut self, member: u8) -> u32 {
        let (at, tick) = (self.body(member), self.tick);
        let diver = self.crew.get_mut(member);
        let pieces = diver.carried();
        self.supply.lose(&mut diver.kit, at, tick, &mut self.ids);
        pieces
    }
}

const STEPS_A_SECOND: f32 = 60.0;

/// The steps a line of what is open now shows for.
const LONG: u32 = 480;

/// How near a hull a patch kit is used, and the points it mends.
const PATCH_REACH: f32 = 30.0;
const PATCHES: i32 = 60;
