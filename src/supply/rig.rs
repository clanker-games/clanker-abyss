//! What a suit bay fits to a diver's suit: the attachments, where each sits,
//! how many a suit holds, and what each does in a step.
//!
//! Every attachment is made and fitted at a [`crate::craft::station::Post::Rig`],
//! a room of a base, and stays on till it is taken off there. A [`Mount`] is a
//! place on the suit that holds one of the two things made for it, and a suit
//! holds one to three at once, the better the suit the more: so a diver chooses.
//! None of them wins a fight alone, and each has a wait or a limit of its own.
//!
//! [`Rig`] is one diver's, in their [`Kit`]; `World::step_rig` is its step, and
//! what it does to the body is asked of the kit where the body is moved, breathes
//! and is heard: [`Kit::rushes`], [`Kit::draw_spare`], [`Kit::quiet`].

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::gear::Slot;
use super::goods::Good;
use super::hands::{Fight, WeaponTuning};
use super::stock::Stock;
use super::{Kit, SupplyEvent, SupplyTuning, craft};
use crate::base::parts::Part;
use crate::base::plan;
use crate::craft::deck::Frame;
use crate::craft::gear::Ping;
use crate::craft::{Aboard, station::Post};
use crate::crew::{At, Diver};
use crate::seabed::{self, Ore};
use crate::supply::screens::Page;
use crate::ways::{facing, mix, smooth, unit};
use crate::{BOOST, Event, PING, World};

/// A place on a suit that an attachment is fitted to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mount {
    Helmet,
    Shoulder,
    Back,
    Belt,
}

impl Mount {
    pub const ALL: [Mount; 4] = [Mount::Helmet, Mount::Shoulder, Mount::Back, Mount::Belt];

    pub const fn title(self) -> &'static str {
        match self {
            Mount::Helmet => "HELMET",
            Mount::Shoulder => "SHOULDER",
            Mount::Back => "BACK",
            Mount::Belt => "BELT",
        }
    }

    /// What is made for it: a figure shows one by its place here, from 1.
    pub const fn takes(self) -> [Good; 2] {
        match self {
            Mount::Helmet => [Good::Headlamp, Good::EchoMask],
            Mount::Shoulder => [Good::ShoulderGun, Good::JoltCoil],
            Mount::Back => [Good::Booster, Good::SpareLung],
            Mount::Belt => [Good::Magnet, Good::Muffler],
        }
    }

    pub fn of(good: Good) -> Option<Mount> {
        Mount::ALL.into_iter().find(|mount| mount.takes().contains(&good))
    }
}

/// Every attachment, in the order the page lists them.
pub fn attachments() -> impl Iterator<Item = Good> {
    Mount::ALL.into_iter().flat_map(Mount::takes)
}

/// The numbers of the attachments, `[supply.rig]`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RigTuning {
    /// How many attachments work at once on each suit, from none worn.
    pub holds: [u32; 5],
    /// How far a headlamp lights, and the share of the weaker of two lamps that
    /// one sees further by with both.
    pub head_reach: f32,
    pub head_adds: f32,
    /// How far an echo mask's ping goes, the steps between two, and the share of
    /// its reach it is heard within.
    pub echo_reach: f32,
    pub echo_wait: u32,
    pub echo_heard: f32,
    pub gun: WeaponTuning,
    /// What a jolt does to what bit its wearer: its hits, how near it must be, the
    /// steps it is stunned for, and those one with so many hits in it is.
    pub jolt: WeaponTuning,
    pub great: i32,
    pub great_stun: u32,
    /// A booster's speed in units a second, the share of it gained a step, the
    /// steps it pushes for, those it then fills for, and how far it is heard.
    pub boost: f32,
    pub boost_response: f32,
    pub boost_steps: u32,
    pub boost_wait: u32,
    pub boost_heard: f32,
    /// The seconds of air a spare lung holds, and how many times as fast as it is
    /// breathed it fills where there is air.
    pub lung: f32,
    pub lung_fills: u32,
    /// How near loose goods are that a magnet draws, how fast they come, and how
    /// near what lies on the floor is that it lifts.
    pub magnet: f32,
    pub magnet_speed: f32,
    pub magnet_lifts: f32,
    /// The share of how far they are heard that a muffler leaves of a diver's
    /// tools.
    pub muffled: f32,
}

/// Today's attachments, for a shared world made before there were any.
pub(crate) fn since_v0_9() -> RigTuning {
    crate::Tuning::default().supply.rig
}

/// What a shoulder gun last shot at: which creature, where it was, when that was,
/// and when it began to look that way.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Aim {
    pub creature: u32,
    pub at: Vec3,
    pub born: u32,
    pub since: u32,
}

/// What is fitted to one diver's suit, and how it stands.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rig {
    /// In the order they were fitted. Where a lesser suit is put on, those past
    /// what it holds stay on and do nothing.
    pub on: Vec<Good>,
    /// The steps a booster still pushes for, and till it can again.
    pub boost: u32,
    pub boost_wait: u32,
    /// The steps of air in the spare lung.
    pub spare: u32,
    pub gun_wait: u32,
    pub aim: Option<Aim>,
    pub jolt_wait: u32,
    pub ping: Option<Ping>,
    pub ping_wait: u32,
    /// For who stands at a suit bay's rig: how far its arms are out, of [`ARMS`],
    /// and the steps they still work for, and at what.
    pub at_bay: u32,
    pub works: u32,
    pub fits: Option<Good>,
}

/// The steps a rig's arms take to come out, and those they work for at a fitting.
pub const ARMS: u32 = 24;
pub const WORKS: u32 = 54;

/// How long after a shot the gun still looks where it shot.
const LOOKS: u32 = 80;

/// The steps between two things that a magnet lifts.
const LIFTS_EVERY: u32 = 12;

impl Rig {
    /// Whether it is on the suit, at work or not.
    pub fn has(&self, good: Good) -> bool {
        self.on.contains(&good)
    }

    /// What is on a place of the suit.
    pub fn at(&self, mount: Mount) -> Option<Good> {
        self.on.iter().copied().find(|good| Mount::of(*good) == Some(mount))
    }

    /// It as a save keeps it.
    pub fn kept(&self) -> Rig {
        Rig { on: self.on.clone(), spare: self.spare, ..Rig::default() }
    }

    /// What must never be true of it.
    pub fn check(&self) -> Result<(), String> {
        for (index, good) in self.on.iter().enumerate() {
            let Some(mount) = Mount::of(*good) else {
                return Err(format!("{} is on a suit", good.title()));
            };
            if self.on[..index].iter().any(|other| Mount::of(*other) == Some(mount)) {
                return Err(format!("two things are on the {}", mount.title()));
            }
        }
        Ok(())
    }
}

/// An attachment as the gauges show it: how far it is ready, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ready {
    pub good: Good,
    pub share: f32,
    /// Whether it is at work this moment.
    pub busy: bool,
}

impl Kit {
    /// How many attachments the suit they wear holds.
    pub fn holds(&self, tuning: &SupplyTuning) -> usize {
        tuning.rig.holds[self.worn.level(Slot::Suit)] as usize
    }

    /// Those that work: the first fitted, as many as the suit holds.
    pub fn working(&self, tuning: &SupplyTuning) -> &[Good] {
        &self.rig.on[..self.rig.on.len().min(self.holds(tuning))]
    }

    pub fn works(&self, good: Good, tuning: &SupplyTuning) -> bool {
        self.working(tuning).contains(&good)
    }

    /// How a booster pushes now: its speed, and the share of it gained a step.
    pub fn rushes(&self, tuning: &SupplyTuning) -> Option<(f32, f32)> {
        (self.rig.boost > 0).then_some((tuning.rig.boost, tuning.rig.boost_response))
    }

    /// The share of how far a diver's tools are heard.
    pub fn quiet(&self, tuning: &SupplyTuning) -> f32 {
        if self.works(Good::Muffler, tuning) { tuning.rig.muffled } else { 1.0 }
    }

    /// The steps of air a spare lung on them holds: 0 for none.
    pub fn lung(&self, tuning: &SupplyTuning) -> u32 {
        if self.works(Good::SpareLung, tuning) { (tuning.rig.lung / DT).round() as u32 } else { 0 }
    }

    /// What is in the spare lung, of those they wear.
    pub fn spare(&self, tuning: &SupplyTuning) -> u32 {
        self.rig.spare.min(self.lung(tuning))
    }

    /// Breathe `steps` of air out of the spare lung: whether there was any.
    pub fn draw_spare(&mut self, steps: u32, tuning: &SupplyTuning) -> bool {
        let spare = self.spare(tuning);
        self.rig.spare = spare.saturating_sub(steps);
        spare > 0
    }

    /// How far their lamps light, with the headlamp, while they are on.
    pub fn lit(&self, tuning: &SupplyTuning) -> f32 {
        let hand = self.stats(tuning).lamp;
        let head = if self.works(Good::Headlamp, tuning) { tuning.rig.head_reach } else { 0.0 };
        hand.max(head) + hand.min(head) * tuning.rig.head_adds
    }

    /// Each attachment that works, for the gauges.
    pub fn ready(&self, tuning: &SupplyTuning, tick: u32) -> Vec<Ready> {
        let (rig, numbers) = (&self.rig, &tuning.rig);
        let filled = |wait: u32, whole: u32| 1.0 - wait as f32 / whole.max(1) as f32;
        (self.working(tuning).iter())
            .map(|&good| {
                let (share, busy) = match good {
                    Good::Booster => (filled(rig.boost_wait, numbers.boost_wait), rig.boost > 0),
                    Good::JoltCoil => (filled(rig.jolt_wait, numbers.jolt.wait), rig.jolt_wait + 30 > numbers.jolt.wait),
                    Good::EchoMask => (filled(rig.ping_wait, numbers.echo_wait), rig.ping.is_some()),
                    Good::SpareLung => (self.spare(tuning) as f32 / self.lung(tuning).max(1) as f32, false),
                    Good::ShoulderGun => (1.0, rig.aim.is_some_and(|aim| tick.wrapping_sub(aim.born) < LOOKS)),
                    _ => (1.0, false),
                };
                Ready { good, share: share.clamp(0.0, 1.0), busy }
            })
            .collect()
    }

    /// What of it a figure shows, a number a [`Mount`]: 0 for nothing, and those
    /// that a suit is too small for as well, since they are still on it.
    pub(crate) fn shown(&self) -> [u8; 4] {
        Mount::ALL.map(|mount| {
            let on = self.rig.at(mount);
            on.and_then(|good| mount.takes().iter().position(|takes| *takes == good)).map_or(0, |place| place as u8 + 1)
        })
    }
}

impl super::Supply {
    /// Whether an attachment could be put on now: one lies in the stores, or the
    /// crew has the goods to make it.
    pub fn plan_fit(&self, good: Good) -> Result<Option<craft::Plan>, super::Refusal> {
        if self.stores.count(good) > 0 {
            return Ok(None);
        }
        if !self.contracts.opened(good) {
            return Err(super::Refusal::NotOpen);
        }
        let may = |part: Good| self.contracts.opened(part);
        craft::plan(good, &self.stores, &may).map(Some).ok_or(super::Refusal::Goods)
    }

    /// Fit an attachment to a diver's suit: from the stores, or made for it there
    /// and then. What was on its place goes in the stores.
    pub(super) fn fit(&mut self, by: u32, good: Good, kit: &mut Kit, tuning: &SupplyTuning, events: &mut Vec<SupplyEvent>) -> Result<(), super::Refusal> {
        let mount = Mount::of(good).ok_or(super::Refusal::Nothing)?;
        if kit.rig.has(good) {
            return Err(super::Refusal::Nothing);
        }
        let off = kit.rig.at(mount);
        if kit.rig.on.len() - usize::from(off.is_some()) >= kit.holds(tuning) {
            return Err(super::Refusal::SuitFull);
        }
        match self.plan_fit(good)? {
            None => {
                self.stores.take(good, 1);
            }
            Some(plan) => {
                let takes: Vec<(Good, u32)> = plan.takes.lines().collect();
                self.stores.take_all(&takes);
                for (over, count) in plan.over.lines() {
                    self.stores.add(over, count);
                }
            }
        }
        if let Some(off) = off {
            kit.rig.on.retain(|on| *on != off);
            self.stores.add(off, 1);
        }
        kit.rig.on.push(good);
        kit.rig.set_going(good);
        events.push(SupplyEvent::Fitted { by, good });
        Ok(())
    }

    /// Take an attachment off a suit, into the stores.
    pub(super) fn unfit(&mut self, by: u32, good: Good, kit: &mut Kit, events: &mut Vec<SupplyEvent>) -> Result<(), super::Refusal> {
        if !kit.rig.has(good) {
            return Err(super::Refusal::Nothing);
        }
        kit.rig.on.retain(|on| *on != good);
        self.stores.add(good, 1);
        kit.rig.set_going(good);
        events.push(SupplyEvent::Unfitted { by, good });
        Ok(())
    }
}

impl Rig {
    /// The rig's arms go to the place of a good.
    fn set_going(&mut self, good: Good) {
        self.works = WORKS;
        self.fits = Some(good);
    }
}

impl World {
    /// Whether a diver stands at a suit bay's rig, being fitted.
    pub(crate) fn at_the_rig(&self, diver: &Diver) -> bool {
        diver.kit.screen.page == Some(Page::Rig) && self.supply_place(diver.member).suits
    }

    /// Whether someone but `member` stands at the rig of base `hull` whose footplate
    /// is at `feet`.
    pub(crate) fn rig_taken(&self, member: u8, hull: u32, feet: Vec3) -> bool {
        (self.crew.divers.iter().filter(|mate| mate.here() && mate.member != member))
            .any(|mate| mate.at == At::Deck { craft: hull } && mate.kit.screen.page == Some(Page::Rig) && (mate.pos - feet).length() < 3.0)
    }

    /// Stand a diver who has just opened the rig's page on its footplate, their back
    /// to it.
    pub(crate) fn step_on_the_rig(&mut self, member: u8) {
        let diver = self.crew.get(member);
        let station = (diver.aboard())
            .and_then(|id| self.crafts.aboard(id))
            .filter(Aboard::roomy)
            .and_then(|rooms| rooms.station(diver.pos, diver.heading))
            .filter(|station| station.post == Post::Rig);
        if let Some(station) = station {
            let diver = self.crew.get_mut(member);
            diver.pos = station.feet;
            diver.vel = Vec3::ZERO;
            diver.heading = crate::ways::wrapped(station.facing + std::f32::consts::PI);
            diver.tilt = 0.0;
        }
    }

    /// Whether `ping` is a diver's echo mask's now. While it gets ready again, the
    /// button goes on to the next thing they throw.
    pub fn listens(&self, member: u8) -> bool {
        let diver = self.crew.get(member);
        diver.at == At::Water && diver.kit.works(Good::EchoMask, &self.tuning.supply) && diver.kit.rig.ping_wait <= 1
    }

    /// One step of what is fitted to a diver's suit.
    pub(crate) fn step_rig(&mut self, member: u8, events: &mut Vec<Event>) {
        let at_bay = self.at_the_rig(self.crew.get(member));
        let body = self.body(member);
        let (tick, gear) = (self.tick, &self.tuning.vessels.gear);
        let tuning = &self.tuning.supply;
        let numbers = &tuning.rig;
        let by = u32::from(member);
        let mut said = Vec::new();

        let diver = self.crew.get_mut(member);
        let swims = diver.awake() && diver.at == At::Water;
        let (boosts, pings) = (diver.presses(BOOST), diver.presses(PING));
        let builds = diver.build.is_some();
        let kit = &mut diver.kit;
        let quiet = kit.quiet(tuning);
        let on = |good: Good| swims && kit.works(good, tuning);
        let works = [Good::Booster, Good::EchoMask, Good::ShoulderGun, Good::Magnet].map(on);
        let [booster, mask, gun, magnet] = works;
        let room = kit.room(tuning);
        let lung = kit.lung(tuning);
        let rig = &mut kit.rig;
        for wait in [&mut rig.boost_wait, &mut rig.gun_wait, &mut rig.jolt_wait, &mut rig.ping_wait, &mut rig.works] {
            *wait = wait.saturating_sub(1);
        }
        rig.at_bay = if at_bay { (rig.at_bay + 1).min(ARMS) } else { rig.at_bay.saturating_sub(1) };
        if rig.works == 0 {
            rig.fits = None;
        }
        if rig.ping.is_some_and(|ping| ping.over(tick, gear)) {
            rig.ping = None;
        }
        if rig.aim.is_some_and(|aim| tick.wrapping_sub(aim.born) >= LOOKS) {
            rig.aim = None;
        }
        rig.spare = rig.spare.min(lung);
        rig.boost = if booster { rig.boost.saturating_sub(1) } else { 0 };
        if booster && boosts && rig.boost_wait == 0 && !builds {
            rig.boost = numbers.boost_steps;
            rig.boost_wait = numbers.boost_wait;
            said.push(SupplyEvent::Boosted { by });
            self.life.alert(body, numbers.boost_heard * quiet);
        }
        if mask && pings && rig.ping_wait == 0 {
            rig.ping_wait = numbers.echo_wait;
            rig.ping = Some(Ping { at: body, reach: numbers.echo_reach, born: tick });
            said.push(SupplyEvent::Echoed { by });
            self.life.alert(body, numbers.echo_reach * numbers.echo_heard * quiet);
        }
        if gun && rig.gun_wait == 0 {
            // The nearest that hunts and is in the clear.
            let (crafts, breeds) = (&self.crafts, &self.tuning.life);
            let far = |at: Vec3| (at - body).length();
            let target = (self.life.creatures.iter())
                .filter(|c| c.hunting() && !c.kind.calm() && breeds.breed(c.kind).damage > 0)
                .filter(|c| far(c.pos) - breeds.breed(c.kind).radius <= numbers.gun.reach)
                .filter(|c| !seabed::floor_between(body, c.pos) && !crafts.between(body, c.pos, tick))
                .min_by(|a, b| far(a.pos).total_cmp(&far(b.pos)).then(a.id.cmp(&b.id)))
                .map(|c| (c.id, c.pos));
            if let Some((creature, at)) = target {
                rig.gun_wait = numbers.gun.wait;
                let since = rig.aim.map_or(tick, |aim| aim.since);
                rig.aim = Some(Aim { creature, at, born: tick, since });
                said.push(SupplyEvent::Shot { by, creature });
                let from = body + vec3(0.0, 0.0, 3.0) + unit(at - body) * 3.0;
                let mut fight = Fight { life: &mut self.life, breeds, tuning: &tuning.hands, ids: &mut self.ids, tick, events: &mut said };
                self.supply.hands.shoot(by, from, creature, &numbers.gun, &mut fight);
                self.life.alert(body, numbers.gun.heard * quiet);
            }
        }
        if magnet && room > 0 {
            for loot in &mut self.supply.hands.loot {
                let to = body - loot.at;
                let far = to.length();
                if far > numbers.magnet || far < 4.0 {
                    continue;
                }
                let at = loot.at + to * ((numbers.magnet_speed * DT).min(far) / far);
                loot.at = vec3(at.x, at.y, at.z.max(seabed::floor_height(at.x, at.y) + 4.0));
            }
            if tick.wrapping_add(by * 3).is_multiple_of(LIFTS_EVERY) {
                self.lift_near(body, room);
            }
        }
        self.supplied(said, events);
    }

    /// A magnet lifts what lies loose on the floor nearest `body`, if there is room
    /// for it: it floats, and comes.
    fn lift_near(&mut self, body: Vec3, room: u32) {
        let reach = self.tuning.supply.rig.magnet_lifts;
        let far = |at: Vec3| (at - body).length();
        let found = (self.mining.near(body.ground(), reach))
            .filter(|node| !node.is_cut() && node.ore() != Ore::Kelp && node.ore().a_handful() <= room)
            .filter(|node| far(node.heart()) <= reach && !seabed::floor_between(body, node.heart()))
            .min_by(|a, b| far(a.heart()).total_cmp(&far(b.heart())).then(a.spot.cmp(&b.spot)));
        let Some(node) = found else { return };
        let Some(ore) = self.mining.take(node.spot, self.played) else { return };
        let goods = Stock::of(&[(Good::of_ore(ore), ore.a_handful())]);
        self.mined += ore.a_handful();
        self.supply.hands.leave(&mut self.ids, node.heart() + vec3(0.0, 0.0, 2.0), goods, self.tick, false);
    }

    /// The jolt coil of a diver who was bitten strikes back at what did it, if it is
    /// full: the nearest of its kind to the bite.
    pub(crate) fn jolt(&mut self, member: u8, kind: crate::life::Kind, bite: Vec3, events: &mut Vec<Event>) {
        let body = self.body(member);
        let tuning = &self.tuning.supply;
        let numbers = &tuning.rig;
        let kit = &mut self.crew.get_mut(member).kit;
        if kit.rig.jolt_wait > 0 || !kit.works(Good::JoltCoil, tuning) {
            return;
        }
        let far = |at: Vec3| (at - bite).length();
        let reach = numbers.jolt.reach + self.tuning.life.breed(kind).radius;
        let biter = (self.life.creatures.iter())
            .filter(|c| c.kind == kind && far(c.pos) <= reach)
            .min_by(|a, b| far(a.pos).total_cmp(&far(b.pos)).then(a.id.cmp(&b.id)))
            .map(|c| c.id);
        let Some(creature) = biter else { return };
        kit.rig.jolt_wait = numbers.jolt.wait;
        let by = u32::from(member);
        let mut said = vec![SupplyEvent::Jolted { by, creature }];
        let great = self.tuning.life.breed(kind).hp >= numbers.great;
        let mut jolt = numbers.jolt.clone();
        if great {
            jolt.stun = numbers.great_stun;
        }
        let mut fight = Fight { life: &mut self.life, breeds: &self.tuning.life, tuning: &tuning.hands, ids: &mut self.ids, tick: self.tick, events: &mut said };
        self.supply.hands.jolt(by, body, creature, &jolt, &mut fight);
        self.supplied(said, events);
    }

    /// Where the eye of a diver at the rig is, and where it looks: before them, a
    /// little aside of the room's middle, where a ladder may be.
    pub(crate) fn rig_view(&self, member: u8) -> Option<(Vec3, Vec3)> {
        let diver = self.crew.get(member);
        if !self.at_the_rig(diver) {
            return None;
        }
        let pose = self.crafts.aboard(diver.aboard()?)?.pose(self.tick);
        let (ahead, side) = (facing(diver.heading, 0.0), crate::ways::aside(diver.heading));
        // It comes a little nearer as it opens, and sways as one who looks on does.
        let near = smooth(diver.kit.rig.at_bay as f32 / ARMS as f32);
        let (sway, _) = trig::sin_cos(self.tick as f32 * 0.012);
        let eye = diver.pos + ahead * mix(25.0, 23.5, near) + side * (2.6 + sway * 0.8) + vec3(0.0, 0.0, 10.8);
        Some((pose.to_world(eye), pose.to_world(diver.pos + vec3(0.0, 0.0, 6.9))))
    }

    /// The way the shoulder gun of a diver's figure points in the scene: ahead of
    /// them, and round to what it shoots at while it does. For the frame alone.
    pub(crate) fn gun_way(&self, diver: &Diver, wet: bool) -> Option<Vec3> {
        let aim = diver.kit.rig.aim.filter(|_| wet)?;
        let (since, left) = (self.tick.wrapping_sub(aim.since), LOOKS.saturating_sub(self.tick.wrapping_sub(aim.born)));
        let share = smooth((since as f32 / 6.0).min(left as f32 / 24.0));
        let at = self.life.creatures.iter().find(|c| c.id == aim.creature).map_or(aim.at, |c| c.pos);
        let ahead = facing(diver.heading, diver.tilt);
        Some(unit(crate::ways::between(ahead, unit(at - diver.pos), share) + vec3(0.0, 0.0, 0.001)))
    }

    /// How hard a diver's booster burns, 0 to 1: it catches in a few steps, and goes
    /// out in a few. For the frame alone.
    pub(crate) fn burns(&self, diver: &Diver) -> f32 {
        let (left, whole) = (diver.kit.rig.boost, self.tuning.supply.rig.boost_steps);
        if left == 0 {
            return 0.0;
        }
        let run = whole.saturating_sub(left) + 1;
        let burns = (run as f32 / 4.0).min(left as f32 / 8.0).min(1.0);
        burns * (0.86 + 0.14 * trig::sin(self.tick as f32 * 1.7))
    }

    /// The arms of the rigs in the suit bays of a base the eye is in: folded by the
    /// mast, over the shoulders of who stands there, or at the place on them where a
    /// thing goes on or comes off.
    pub(crate) fn draw_rigs(&self, d: &mut DrawList, id: u32, aboard: &Aboard, eye: Vec3) {
        let Aboard::Base(base) = aboard else { return };
        for piece in base.pieces.iter().filter(|piece| piece.part == Part::SuitBay) {
            let feet = plan::middle(piece.part, piece.cell) + vec3(plan::RIG_FEET, plan::RIG_FEET, 0.0);
            if !self.rooms_show(aboard, eye, feet) {
                continue;
            }
            let user = (self.crew.divers.iter())
                .filter(|diver| diver.here() && diver.at == At::Deck { craft: id } && (diver.pos - feet).length() < 3.0)
                .max_by_key(|diver| (diver.kit.rig.at_bay, diver.member));
            let rig = user.map(|diver| &diver.kit.rig);
            let out = rig.map_or(0.0, |rig| smooth(rig.at_bay as f32 / ARMS as f32));
            let works = rig.map_or(0, |rig| rig.works);
            let share = smooth(((WORKS - works.min(WORKS)) as f32 / 12.0).min(works as f32 / 12.0));
            let mount = rig.and_then(|rig| rig.fits).and_then(Mount::of);
            let frame = Frame::new(base.frame.to_world(feet), base.frame.heading + std::f32::consts::PI * 1.25);
            for side in [1.0, -1.0] {
                draw_arm(d, &frame, side, (out, share, mount), !base.hull.dark(), self.tick, id);
            }
        }
    }
}

/// Where each arm of a rig rides on its mast, where its hand is while it is folded,
/// and where it waits over one who stands there: for the arm at their right.
const RIDES: Vec3 = vec3(-8.0, 4.6, 15.0);
const FOLDED: Vec3 = vec3(-7.4, 6.4, 8.4);
const WAITS: Vec3 = vec3(-1.6, 6.6, 13.6);
/// How long each half of an arm is.
const HALF: f32 = 6.6;

const YELLOW: Color = Color::hex(0xe8_a8_30);
const STEEL: Color = Color::hex(0x9a_a3_b4);
const DARK: Color = Color::hex(0x2c_31_40);
const DIMMED: Color = Color::hex(0x43_4a_5c);
const SPARK: Color = Color::hex(0xff_d2_7a);
const FLAME: Color = Color::hex(0xb8_ff_f2);

/// The place on a body that an arm of a side goes to for a mount, over its feet, and
/// whether that arm is the one that goes.
fn worked(mount: Mount, side: f32) -> Option<Vec3> {
    match mount {
        Mount::Helmet => Some(vec3(0.6, 2.2, 14.6)),
        Mount::Shoulder => (side > 0.0).then_some(vec3(-0.2, 3.0, 13.4)),
        Mount::Back => Some(vec3(-3.2, 2.2, 7.2)),
        Mount::Belt => Some(vec3(0.2, 3.2, 7.0)),
    }
}

/// One arm of a rig in the frame of its footplate, `side` 1 for the one at the right
/// of who stands there: two halves, the joints between them and a hand of two fingers.
fn draw_arm(d: &mut DrawList, frame: &Frame, side: f32, (out, share, mount): (f32, f32, Option<Mount>), lit: bool, tick: u32, id: u32) {
    let (paint, steel) = if lit { (YELLOW, STEEL) } else { (DIMMED, DARK) };
    let own = |at: Vec3| vec3(at.x, at.y * side, at.z);
    let work = mount.and_then(|mount| worked(mount, side)).filter(|_| share > 0.0);
    // It hunts a little about its place, as a machine does that is set to it.
    let (sin, cos) = trig::sin_cos(tick as f32 * 0.35 + side);
    let mut hand = crate::ways::between(FOLDED, WAITS, out);
    if let Some(at) = work {
        hand = crate::ways::between(hand, at + vec3(sin * 0.25, 0.0, cos * 0.3), share);
    }
    let way = hand - RIDES;
    let far = way.length().clamp(0.5, HALF * 2.0 - 0.1);
    let hand = RIDES + unit(way) * far;
    let lift = (HALF * HALF - far * far / 4.0).max(0.0).sqrt();
    // The elbow goes out to the side and up.
    let along = unit(way);
    let wide = vec3(-0.2, 1.0, 0.7);
    let elbow = RIDES + along * (far / 2.0) + unit(wide - along * wide.dot(along)) * lift;
    let mut bar = |from: Vec3, to: Vec3, thick: f32, color: Color| {
        let (from, to) = (frame.to_world(own(from)), frame.to_world(own(to)));
        let (heading, tilt) = crate::ways::heading_tilt(to - from);
        d.block((from + to) * 0.5, vec3((to - from).length(), thick, thick), color)
            .orient(crate::ways::pointing(heading, tilt))
            .no_shadow()
            .tag("inside", id);
    };
    bar(RIDES, elbow, 1.3, paint);
    bar(elbow, hand, 0.95, steel);
    let knob = vec3(0.0, 0.9, 0.0);
    bar(elbow - knob, elbow + knob, 1.8, DARK);
    // Its fingers close on what it fits.
    let ahead = unit(hand - elbow);
    let open = 0.75 - 0.4 * share;
    for off in [-open, open] {
        let root = hand + vec3(0.0, 0.0, off);
        bar(root, root + ahead * 1.3, 0.4, DARK);
    }
    if work.is_none() || share < 0.6 || !lit {
        return;
    }
    let tip = frame.to_world(own(hand + ahead * 1.4));
    let beat = tick % 5;
    let size = 0.5 + beat as f32 * 0.16;
    d.block(tip, vec3(size, size, size), FLAME).turn(tick as f32).shine(1.0).no_shadow().tag("spark", id);
    for spark in 0..7_u32 {
        let age = ((tick + spark * 7) % 22) as f32 / 60.0;
        let (sin, cos) = trig::sin_cos(spark as f32 * 2.4 + side + ((tick + spark * 7) / 22) as f32);
        let at = tip + vec3(cos * 9.0 * age, sin * 9.0 * age, 6.0 * age - 60.0 * age * age);
        let size = (0.34 - age * 0.6).max(0.08);
        d.block(at, vec3(size, size, size), SPARK).shine(1.0).no_shadow().tag("spark", id);
    }
}
