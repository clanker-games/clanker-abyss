//! Trade from under the water. A base with an uplink has a cable up to a float on
//! the surface: its crew orders and sells there as from the boat, and pods come
//! down the cable into the stores. The large sub has a float of her own, which
//! takes goods up to sell from anywhere, and hums as it goes: that calls hunters.
//!
//! Where what is ordered goes is [`Place::lands`], and nowhere else.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::goods::{Class, Good};
use super::stock::Stock;
use super::{Kit, Place, Supply, SupplyEvent, SupplyTuning};
use crate::base::parts::Part;
use crate::base::{Base, LEVEL, build, cell_at, plan};
use crate::craft::fit::Fitting;
use crate::craft::{Aboard, Craft, CraftKind};
use crate::{World, rig, seabed, water};

/// The numbers of the large sub's float, `[supply.float]`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FloatTuning {
    /// The steps from one float let go to the next.
    pub every: u32,
    /// The hits what its hum calls can take, at the surface; the depth that brings as
    /// much again; and the share more for each of the crew aboard but the first.
    pub strength: f32,
    pub deep: f32,
    pub crowd: f32,
    /// How far off what is about already hears it.
    pub heard: f32,
}

/// What a world of before v0.10 has of it: today's.
pub(crate) fn since_v0_10() -> FloatTuning {
    FloatTuning { every: 3600, strength: 5.0, deep: 330.0, crowd: 0.5, heard: 520.0 }
}

/// The units a second a float, or a load on a cable, goes up; and what a pod goes
/// down one by.
const RISES: f32 = 90.0;
const LOWERS: f32 = 75.0;
/// The steps a pod lies on the water before its cable takes it down.
const TAKES_HOLD: u32 = 60;
/// How far under the surface a cable's float begins, and the least water over a base
/// for one.
const FLOATS: f32 = 6.0;

/// How high a pod is on a cable that has had hold of it for so many steps.
pub fn lowered(steps: u32) -> f32 {
    -(steps.saturating_sub(TAKES_HOLD) as f32) * LOWERS * DT
}

/// The cable of a base's uplink.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cable {
    /// Where its float lies on the water, and the height of its foot, on the roof.
    pub at: Vec2,
    pub foot: f32,
    /// Whether the base has a dock pool, where fittings are put on: with none they go
    /// to the rig, which has the drydock.
    pub pool: bool,
}

/// The large sub's float, for a diver aboard her.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Float {
    /// They are not in her.
    #[default]
    None,
    Ready,
    /// On its way up, or not back yet.
    Out,
}

/// Whether goods go up from a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sends {
    Never,
    Later,
    Now,
}

/// Goods on their way up through the water: on a base's cable, or on the large sub's
/// float. They are paid for already: it only shows, but that no other float is let go
/// before its time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Riser {
    /// The base or the craft it is from.
    pub hull: u32,
    pub from: Vec3,
    pub born: u32,
    /// Whether it is a float, which hums, and not a load on a cable.
    pub hums: bool,
}

impl Riser {
    /// The steps it takes to the surface.
    fn takes(&self) -> u32 {
        ((-self.from.z).max(0.0) / (RISES * DT)).ceil() as u32 + 1
    }

    /// Where it is, and None once it is up.
    pub fn pos(&self, tick: u32) -> Option<Vec3> {
        let age = tick.wrapping_sub(self.born);
        (age < self.takes()).then(|| self.from + vec3(0.0, 0.0, age as f32 * RISES * DT))
    }
}

impl Riser {
    /// The share of its lamp that shines: it comes on and goes out little by little.
    pub fn lit(&self, tick: u32) -> Option<f32> {
        let age = tick.wrapping_sub(self.born);
        let left = self.takes().checked_sub(age)?;
        Some((age.min(left) as f32 / 40.0).min(1.0))
    }
}

impl Place {
    /// Where a drop ordered here goes: round which place on the water, or onto the
    /// float of a cable, and how high that cable's foot is.
    pub fn lands(&self, goods: &Stock, vessel: Option<Good>) -> (Vec2, Option<f32>) {
        let Some(cable) = self.cable else {
            return (self.boat, None);
        };
        // A fitting is put on where a craft docks.
        let fitting = goods.lines().any(|(good, _)| good.class() == Class::Fitting);
        match vessel {
            Some(_) => (cable.at, None),
            None if fitting && !cable.pool => (self.boat, None),
            None => (cable.at, Some(cable.foot)),
        }
    }
}

impl Supply {
    /// How many of a fitting the crew has: in the stores, on their way, and on a craft.
    fn owns(&self, good: Good, place: &Place) -> u32 {
        let coming: u32 = self.drops.iter().map(|drop| drop.goods.count(good)).sum();
        let on = good.fitting().and_then(|own| Fitting::ALL.iter().position(|of| *of == own));
        self.stores.count(good) + coming + on.map_or(0, |at| u32::from(place.fitted[at]))
    }

    /// Whether an order has a plating that would have none under it.
    pub fn lies_bare(&self, good: Good, order: &Stock, place: &Place) -> bool {
        good.over().is_some_and(|under| {
            self.owns(good, place) + order.count(good) > self.owns(under, place) + order.count(under)
        })
    }

    /// Give a crew of an older release what lies under the platings they have: each was
    /// a whole hull then, and nobody pays for one twice.
    pub(super) fn lay_platings(&mut self) {
        if std::mem::replace(&mut self.layered, true) {
            return;
        }
        let stocks = std::iter::once(&mut self.stores).chain(self.drops.iter_mut().map(|drop| &mut drop.goods));
        for stock in stocks {
            for (good, count) in stock.lines().collect::<Vec<_>>() {
                for under in std::iter::successors(good.over(), |good| good.over()) {
                    stock.add(under, count);
                }
            }
        }
    }

    /// The cables that are there now: a pod whose cable is gone floats like any other.
    pub fn tie_cables(&mut self, cables: &[Cable]) {
        for drop in self.drops.iter_mut().filter(|drop| drop.cable.is_some()) {
            drop.cable = cables.iter().find(|cable| (cable.at - drop.at).length() < 1.0).map(|cable| cable.foot);
        }
    }

    /// Whether a craft's float may be let go.
    pub fn float_of(&self, hull: u32) -> Float {
        if self.risers.iter().any(|riser| riser.hums && riser.hull == hull) { Float::Out } else { Float::Ready }
    }

    /// One step of what goes up: a lifter takes it on from the surface.
    pub(super) fn step_risers(&mut self, tick: u32, tuning: &FloatTuning, events: &mut Vec<SupplyEvent>) {
        let up: Vec<Vec2> = (self.risers.iter())
            .filter(|riser| tick.wrapping_sub(riser.born) == riser.takes())
            .map(|riser| riser.from.ground())
            .collect();
        for at in up {
            self.lift_off(at.at_height(FLOATS), tick, events);
        }
        self.risers.retain(|riser| {
            let age = tick.wrapping_sub(riser.born);
            age < riser.takes() || (riser.hums && age < tuning.every)
        });
    }

    fn rise(&mut self, kit: &mut Kit, riser: Riser) {
        (kit.loaded, kit.loaded_in) = (false, None);
        self.risers.push(riser);
    }
}

/// Where the cable of a base's uplink goes up: from the roof over the console, in the
/// base's own frame.
pub fn mast(base: &Base) -> Option<Vec3> {
    let console = base.pieces.iter().find(|piece| piece.part == Part::Uplink)?;
    let [x, y, level] = console.cell;
    // Whatever stands on that room it goes up through too.
    let top = (level..).take_while(|level| base.at([x, y, *level]).is_some()).last().unwrap_or(level);
    let foot = plan::corner(cell_at([x, y, top]), console.side);
    Some(foot + vec3(0.0, 0.0, LEVEL))
}

impl Base {
    /// The cable of its uplink, if it has one.
    pub fn cable(&self) -> Option<Cable> {
        let foot = self.frame.to_world(mast(self)?);
        Some(Cable { at: foot.ground(), foot: foot.z, pool: self.has(Part::DockPool) })
    }
}

/// Whether nothing stands over a place on a base from there to the surface.
pub fn open_above(foot: Vec3) -> bool {
    let steps = (-foot.z / 6.0).max(0.0) as u32;
    (1..steps).all(|step| !seabed::solid(foot + vec3(0.0, 0.0, step as f32 * 6.0), 1.5))
}

impl World {
    /// Where the lifter of what a diver sold aboard the boat or the rig leaves from.
    fn lifts_from(&self, member: u8) -> Vec2 {
        match self.home_of(member) {
            home if home.kind == CraftKind::Rig => (rig::AT + rig::LIFTS).ground(),
            home => home.pos.ground(),
        }
    }

    /// The cable of the base a diver is in, while there is power for it.
    pub(super) fn cable_at(&self, id: u32) -> Option<Cable> {
        self.crafts.base(id).filter(|base| !base.hull.dark()).and_then(Base::cable)
    }

    /// The float of the large sub a diver is in.
    pub(super) fn float_at(&self, id: u32) -> Float {
        let large = |craft: &&Craft| craft.kind == CraftKind::Grampus && craft.whole() && !craft.dead;
        self.crafts.get(id).filter(large).map_or(Float::None, |craft| self.supply.float_of(craft.id))
    }

    /// How many of each fitting the crew's craft have on them, layers and all.
    pub(super) fn fitted(&self) -> [u8; Fitting::ALL.len()] {
        let mut all = [0_u8; Fitting::ALL.len()];
        let layers = (self.crafts.list.iter()).flat_map(|craft| craft.fits.slots.iter().flatten().flat_map(|own| own.layers()));
        for layer in layers {
            if let Some(at) = Fitting::ALL.iter().position(|of| *of == layer) {
                all[at] = all[at].saturating_add(1);
            }
        }
        all
    }

    /// Send off what each diver has sold and sent up, from where they did.
    pub(super) fn send_goods_off(&mut self, said: &mut Vec<SupplyEvent>) {
        let tick = self.tick;
        for member in 1..=self.crew.divers.len() as u8 {
            if !self.supply.leaves(&self.crew.get(member).kit, tick) {
                continue;
            }
            let hull = self.crew.get(member).kit.loaded_in;
            match hull.and_then(|id| self.crafts.aboard(id)) {
                Some(Aboard::Base(base)) if base.cable().is_some() => {
                    let from = base.cable().map_or(Vec3::ZERO, |cable| cable.at.at_height(cable.foot));
                    let riser = Riser { hull: base.id, from, born: tick, hums: false };
                    self.supply.rise(&mut self.crew.get_mut(member).kit, riser);
                }
                Some(Aboard::Craft(craft)) if craft.kind == CraftKind::Grampus => {
                    // What a mate sold while the last one was out waits for the next.
                    if self.supply.float_of(craft.id) == Float::Ready {
                        let from = craft.frame().to_world(vec3(-40.0, 0.0, 46.0));
                        let riser = Riser { hull: craft.id, from, born: tick, hums: true };
                        self.supply.rise(&mut self.crew.get_mut(member).kit, riser);
                        self.hum(hull.unwrap_or(0), from, said);
                    }
                }
                _ => {
                    let home = self.lifts_from(member);
                    let kit = &mut self.crew.get_mut(member).kit;
                    kit.loaded_in = None;
                    self.supply.send_off(kit, home, tick, said);
                }
            }
        }
    }

    /// The hunters that a float let go at a place calls. By the boat and the rig none come.
    fn hum(&mut self, hull: u32, at: Vec3, said: &mut Vec<SupplyEvent>) {
        let tuning = self.tuning.supply.float.clone();
        let place = at.into();
        if self.safe(at) {
            said.push(SupplyEvent::FloatAway { hull, came: 0, at: place });
            return;
        }
        let eyes: Vec<Vec3> = self.crew.here().iter().map(|&member| self.body(member)).collect();
        let aboard = self.crew.divers.iter().filter(|diver| diver.here() && diver.aboard() == Some(hull)).count() as f32;
        let crowd = 1.0 + tuning.crowd * (aboard - 1.0).max(0.0);
        let strength = tuning.strength * (1.0 + (-at.z).max(0.0) / tuning.deep.max(1.0)) * crowd;
        let near = self.life.alert(at, tuning.heard);
        let came = self.life.send_wave(at, strength.round() as u32, &eyes, &self.tuning.life, &mut self.rng, &mut self.ids);
        let first = came.first().and_then(|(first, _)| self.life.creatures.iter().find(|creature| creature.id == *first));
        let text = match first {
            Some(first) => format!("The float is away, and its hum calls {} from the {}", came.len(), crate::works::wind((first.pos - at).ground())),
            None => "The float is away with the goods".to_string(),
        };
        self.tell(&text);
        said.push(SupplyEvent::FloatAway { hull, came: near + came.len() as u32, at: place });
    }
}

const ROPE: Color = Color::hex(0x2b_33_40);
const LAMP: Color = Color::hex(0xff_c8_5a);

/// The cables of the bases and what goes up through the water, for an eye under it or
/// over it. `reach` is how far off anything is worth drawing.
pub fn draw(d: &mut DrawList, supply: &Supply, bases: &[Base], eye: Vec3, reach: f32, tick: u32, over: bool) {
    for base in bases {
        let Some(cable) = base.cable() else {
            continue;
        };
        let wave = crate::surface::swell(cable.at, tick);
        let float = cable.at.at_height(wave);
        let shine = if base.hull.dark() { 0.0 } else { water::shine(float, eye, reach) };
        if (float - eye).length() < reach + 60.0 {
            crate::pieces::solid(d, "uplink_float", float, shine).turn(base.frame.heading).tag("uplink", base.id);
            if tick % 120 < 20 {
                d.block(float + vec3(0.0, 0.0, 25.0), vec3(2.4, 2.4, 2.4), LAMP).shine(shine).no_shadow().tag("uplink", base.id);
            }
        }
        if over {
            continue;
        }
        // In lengths, for only those in sight are drawn, and none pales the rest.
        let lengths = ((wave - cable.foot) / 60.0).ceil().max(1.0);
        let long = (wave - cable.foot) / lengths;
        for length in 0..lengths as u32 {
            let middle = cable.at.at_height(cable.foot + (length as f32 + 0.5) * long);
            if (middle - eye).length() < reach + 40.0 {
                d.block(middle, vec3(1.0, 1.0, long), ROPE).no_shadow().tag("uplink", base.id);
            }
        }
    }
    for riser in &supply.risers {
        let Some(at) = riser.pos(tick).filter(|at| (*at - eye).length() < reach + 40.0) else {
            continue;
        };
        let shine = water::shine(at, eye, reach);
        let name = if riser.hums { "trade_float" } else { "pod" };
        crate::pieces::solid(d, name, at, shine).turn(tick as f32 * 0.03).tag("riser", riser.hull);
    }
}

/// Why `build` refuses an uplink in a corner, or Ok: one is enough for a base, and
/// its cable needs open water over it.
pub fn may_stand(base: Option<&Base>, frame: &crate::craft::deck::Frame, cell: [i8; 3], side: u8) -> Result<(), build::Why> {
    if base.is_some_and(|base| base.has(Part::Uplink)) {
        return Err(build::Why::HasUplink);
    }
    let foot = plan::corner(cell_at(cell), side) + vec3(0.0, 0.0, LEVEL);
    if open_above(frame.to_world(foot)) { Ok(()) } else { Err(build::Why::Roofed) }
}

/// What the page of orders says of where an order goes, beside its fee.
pub fn goes_to(order: &Stock, place: &Place, tuning: &SupplyTuning) -> &'static str {
    let (pods, vessels) = super::drops::packed(order, tuning.drop.load);
    let loads = pods.iter().map(|goods| (goods, None)).chain(vessels.iter().map(|good| (order, Some(*good))));
    let rig = loads.filter(|(goods, vessel)| place.lands(goods, *vessel).0 == place.boat).count();
    match rig {
        0 => "Down the cable",
        count if count == pods.len() + vessels.len() => "To the rig",
        _ => "Part to the rig",
    }
}
