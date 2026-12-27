//! The pins the crew sets on places of the sea, for all of them and until
//! somebody takes them off: a flag on the floor, a rope up from it to a float
//! on the water, and a sign over the scene that is seen from any distance and
//! through rock. The compass, [`crate::compass`], has them too.
//!
//! A pin is a place on the map and has no depth. It is the crew's, and anyone may
//! take off anyone's: its member is only whose color it has. It stays when they
//! leave, and is kept in the save. There are never more than [`MOST`], and nothing
//! of one is solid.

use std::f32::consts::TAU;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::crew::{COLORS, MEMBERS};
use crate::heights::{EAST, SOUTH, on_the_rim};
use crate::marks::WORDS_ON;
use crate::seabed::floor_height;
use crate::surface::swell;
use crate::water::{Hidden, Side};
use crate::{CANVAS_SIZE, Event, World, pieces};

/// How many pins the whole crew has.
pub const MOST: usize = 24;

/// How near a pin a new one takes its place: 5 m.
const SAME: f32 = 40.0;

/// How far from the sea's edge a pin stands at the least.
const EDGE: f32 = 32.0;

/// How high the floor is where there is no water to speak of: a flag alone.
const SHALLOW: f32 = -6.0;

/// The sizes of the flag on the floor, of the one on the float, and of one with
/// no rope.
const FLAG: f32 = 2.0;
const FLOAT_FLAG: f32 = 2.4;
const LAND_FLAG: f32 = 3.0;

/// How near a pin one needs no sign for it, along the ground.
const BY_IT: f32 = 40.0;

/// How far over its place a sign stands, in pixels: off the cross of one who
/// looks level at it.
const OVER: f32 = 24.0;

/// Half of a sign's dark plate, which is 11 pixels a side.
pub const PLATE: f32 = 5.5;

/// A pin on the sea's map.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pin {
    /// From 1 to [`MOST`], the lowest that was free, so a number comes again: it is
    /// good for the step it was read in.
    pub id: u32,
    /// Who set it.
    pub member: u8,
    pub at: Vec2,
    pub kind: PinKind,
}

/// What a pin says is there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PinKind {
    #[default]
    Place,
    Ore,
    Danger,
    Salvage,
    Camp,
}

impl PinKind {
    pub const ALL: [PinKind; 5] = [PinKind::Place, PinKind::Ore, PinKind::Danger, PinKind::Salvage, PinKind::Camp];

    /// Its name, of 7 letters at the most: the compass has room for no more.
    pub const fn title(self) -> &'static str {
        match self {
            PinKind::Place => "PIN",
            PinKind::Ore => "ORE",
            PinKind::Danger => "DANGER",
            PinKind::Salvage => "SALVAGE",
            PinKind::Camp => "CAMP",
        }
    }
}

impl Pin {
    /// The color of who set it.
    pub fn color(&self) -> Color {
        COLORS[usize::from(self.member) - 1]
    }
}

/// Whether a place is on the land of the crater's rim, where nobody goes and no
/// pin stands.
pub(crate) fn dry_rim(at: Vec2) -> bool {
    floor_height(at.x, at.y) >= 0.0 && on_the_rim(at)
}

impl World {
    /// Sets a pin of the crew's on a place of the map, which is kept in the sea, and
    /// tells the others. One within 5 m of it moves there instead. Its number, or
    /// None where none can be: on the land of the crater's rim, where nobody goes,
    /// and past the most there are.
    pub fn set_pin(&mut self, member: u8, at: Vec2, kind: PinKind, events: &mut Vec<Event>) -> Option<u32> {
        if !(at.x.is_finite() && at.y.is_finite()) {
            return None;
        }
        let kept = |v: f32, far: f32| v.clamp(EDGE, far - EDGE).round();
        let at = vec2(kept(at.x, EAST), kept(at.y, SOUTH));
        let floor = floor_height(at.x, at.y);
        if dry_rim(at) {
            return None;
        }
        let near = self.pin_near(at, SAME).map(|pin| pin.id);
        let id = match near {
            Some(id) => id,
            None => (1..=MOST as u32).find(|id| self.pins.iter().all(|pin| pin.id != *id))?,
        };
        let pin = Pin { id, member, at, kind };
        match self.pins.iter_mut().find(|had| had.id == id) {
            Some(had) => *had = pin,
            None => self.pins.push(pin),
        }
        self.tell_of_a_pin(member, &format!("New pin: {}", kind.title()));
        events.push(Event::Pinned { member, kind, at: at.at_height(floor).into() });
        Some(id)
    }

    /// Tells the others what a member did with a pin.
    fn tell_of_a_pin(&mut self, member: u8, said: &str) {
        for mate in self.crew.here().into_iter().filter(|mate| *mate != member) {
            self.crew.get_mut(mate).kit.note(said);
        }
    }

    /// Takes a pin off, whoever set it, and tells the others. Whether there was one of
    /// that number.
    pub fn drop_pin(&mut self, member: u8, id: u32, events: &mut Vec<Event>) -> bool {
        let Some(index) = self.pins.iter().position(|pin| pin.id == id) else {
            return false;
        };
        let Pin { at, kind, .. } = self.pins.remove(index);
        self.tell_of_a_pin(member, &format!("Pin taken off: {}", kind.title()));
        events.push(Event::Unpinned { member, at: at.at_height(floor_height(at.x, at.y)).into() });
        true
    }

    /// The pin nearest a place on the map, within `reach` of it.
    pub fn pin_near(&self, at: Vec2, reach: f32) -> Option<&Pin> {
        let far = |pin: &Pin| (pin.at - at).length();
        (self.pins.iter())
            .filter(|pin| far(pin) <= reach)
            .min_by(|a, b| far(a).total_cmp(&far(b)).then(a.id.cmp(&b.id)))
    }

    /// The crew's pins in the scene, for an eye that sees `reach`: the flag on the
    /// floor and the rope with what is under the water, the float with what is over
    /// it, or with the rest for an eye under it. Land has the flag alone.
    pub(crate) fn draw_pins(&self, d: &mut DrawList, side: Side, over: bool, eye: Vec3, reach: f32, hidden: Hidden) {
        if self.pins.is_empty() {
            return;
        }
        let hulls = self.crafts.hulls(self.tick);
        for pin in &self.pins {
            let floor = floor_height(pin.at.x, pin.at.y);
            let sea = swell(pin.at, self.tick);
            let nearest = pin.at.at_height(eye.z.clamp(floor, sea.max(floor)));
            if (nearest - eye).length() > reach {
                continue;
            }
            let bare = floor > SHALLOW;
            // What stands in the shallows is drawn on both sides of the water, as a
            // wader is.
            let (wet, dry) = (side == Side::Under, side == Side::Over || !over);
            let foot = pin.at.at_height(floor);
            let scale = if bare { LAND_FLAG } else { FLAG };
            let shows = if bare { dry || floor < 0.0 } else { wet };
            if shows && (foot - eye).length() <= reach && !(hidden.stands)(foot, 12.0 * scale) {
                flag(d, foot, scale, self.tick, pin.id);
            }
            // None in a room that lies over a pin.
            if bare || hidden.rooms {
                continue;
            }
            // The keel over it, if a hull lies there, and does not hang from a crane.
            let keel = (hulls.iter())
                .filter_map(|hull| {
                    let (a, b) = hull.ends;
                    let along = (b - a).ground();
                    let share = ((pin.at - a.ground()).dot(along) / along.dot(along).max(1.0)).clamp(0.0, 1.0);
                    let on = a + (b - a) * share;
                    // As high as it is wide, she reaches the water's top.
                    let there = (pin.at - on.ground()).length() < hull.round + 6.0 && on.z > -2.0 * hull.round - 4.0 && on.z < sea;
                    there.then_some(on.z)
                })
                .min_by(f32::total_cmp);
            if wet {
                let top = keel.map_or(sea, |keel| (keel - 6.0).min(sea)).min(eye.z + reach);
                let low = floor.max(eye.z - reach);
                if top > low {
                    // No thinner than a pixel or so, far off: it would flicker.
                    let wide = ((nearest - eye).length() / 330.0).clamp(0.8, 3.0);
                    d.block(pin.at.at_height((low + top) / 2.0), vec3(wide, wide, top - low), pin.color())
                        .no_shadow()
                        .tag("pin_buoy", pin.id);
                }
            }
            let float = pin.at.at_height(sea);
            if dry && keel.is_none() && (float - eye).length() <= reach && !(hidden.unseen)(float, 30.0) {
                d.block(float, vec3(7.0, 7.0, 3.0), pin.color()).no_shadow().tag("pin_buoy", pin.id);
                flag(d, float, FLOAT_FLAG, self.tick, pin.id);
            }
        }
    }
}

/// The flag of a pin, its lamp out: nothing but the rope and the sign is seen far
/// off. It swings a little, so that an eye in line with its cloth sees it too.
fn flag(d: &mut DrawList, foot: Vec3, scale: f32, tick: u32, id: u32) {
    let (swing, _) = trig::sin_cos((tick % 7200) as f32 * (TAU / 240.0) + id as f32);
    pieces::solid(d, "marker", foot, 0.0).scale(scale).turn(0.8 + swing * 0.35).no_shadow().tag("pin_buoy", id);
}

/// The signs of the crew's pins over the scene as one diver sees them, at any
/// distance and through rock: each on its rope, at the height of the eye.
pub fn draw_signs(world: &World, member: u8, camera: &Camera3, d: &mut DrawList) {
    let diver = world.crew.get(member);
    let eye = camera.from;
    if diver.kit.screen.is_open() || diver.panel.is_some() || world.crafts.within(eye).is_some() {
        return;
    }
    let body = world.body(member).ground();
    let room = Rect::new(12.0, 47.0, CANVAS_SIZE.0 as f32 - 24.0, 233.0);
    for pin in world.pins.iter().filter(|pin| (pin.at - body).length() >= BY_IT) {
        let low = floor_height(pin.at.x, pin.at.y) + 8.0;
        // On land the floor is over the water: a clamp the wrong way round panics.
        let high = (swell(pin.at, world.tick) + 14.0).max(low);
        let Some(at) = camera.project(pin.at.at_height(eye.z.clamp(low, high)), CANVAS_SIZE) else {
            continue;
        };
        let at = vec2(at.x, at.y - OVER);
        if room.contains_rect(Rect::centered(at, PLATE * 2.0, PLATE * 2.0)) {
            icon(d, at, pin.kind, pin.color(), "pin", pin.id);
        }
    }
}

/// The sign of a kind of pin, 9 pixels a side on a dark plate of 11, its middle at
/// `at`: over the scene, on the compass and on the chart. The kind is told by its
/// shape and whose it is by its color.
pub fn icon(d: &mut DrawList, at: Vec2, kind: PinKind, color: Color, tag: &'static str, id: u32) {
    let dark = Color::rgb(WORDS_ON.r, WORDS_ON.g, WORDS_ON.b);
    d.round_rect(Rect::centered(at, PLATE * 2.0, PLATE * 2.0), 2.0, WORDS_ON).tag(tag, id);
    let shape = |d: &mut DrawList, points: &[(f32, f32)], color: Color| {
        let points: Vec<Vec2> = points.iter().map(|&(x, y)| at + vec2(x, y)).collect();
        d.polygon(&points, color).tag(tag, id);
    };
    match kind {
        PinKind::Place => {
            d.ellipse(at + vec2(0.0, -1.2), 3.3, 3.3, color).tag(tag, id);
            shape(d, &[(-3.1, -0.2), (3.1, -0.2), (0.0, 4.5)], color);
            d.ellipse(at + vec2(0.0, -1.2), 1.2, 1.2, dark).tag(tag, id);
        }
        PinKind::Ore => {
            shape(d, &[(0.0, -4.5), (4.5, 0.0), (0.0, 4.5), (-4.5, 0.0)], color);
            shape(d, &[(0.0, -1.9), (1.9, 0.0), (0.0, 1.9), (-1.9, 0.0)], dark);
        }
        PinKind::Danger => {
            shape(d, &[(0.0, -4.5), (4.5, 4.0), (-4.5, 4.0)], color);
            d.rect(Rect::new(at.x - 0.5, at.y - 1.5, 1.0, 4.0), dark).tag(tag, id);
        }
        PinKind::Salvage => {
            shape(d, &[(-4.0, -4.0), (4.0, -4.0), (4.0, 4.0), (-4.0, 4.0)], color);
            for way in [1.0, -1.0] {
                d.stroke(&[at + vec2(-3.0, -3.0 * way), at + vec2(3.0, 3.0 * way)], 1.0, dark).tag(tag, id);
            }
        }
        PinKind::Camp => {
            shape(d, &[(0.0, -4.5), (4.5, 0.0), (-4.5, 0.0)], color);
            shape(d, &[(-3.0, 0.8), (3.0, 0.8), (3.0, 4.5), (-3.0, 4.5)], color);
        }
    }
}

/// Whether a pin may stand after those before it. The rim's land is not asked:
/// the sea may change its shape under what an older save holds.
fn good(pin: &Pin, before: &[Pin]) -> bool {
    let within = |v: f32, far: f32| (EDGE..=far - EDGE).contains(&v);
    (1..=MEMBERS).contains(&usize::from(pin.member))
        && (1..=MOST as u32).contains(&pin.id)
        && within(pin.at.x, EAST)
        && within(pin.at.y, SOUTH)
        && before.iter().all(|had| had.id != pin.id)
}

/// The pins of a save as they may stand: a good list as it is.
pub(crate) fn mended(kept: Vec<Pin>) -> Vec<Pin> {
    let mut pins: Vec<Pin> = Vec::new();
    for pin in kept {
        if pins.len() < MOST && good(&pin, &pins) {
            pins.push(pin);
        }
    }
    pins
}

/// What must hold of the crew's pins after every step.
pub(crate) fn check(pins: &[Pin]) -> Result<(), String> {
    if pins.len() > MOST {
        return Err(format!("{} pins, more than {MOST}", pins.len()));
    }
    match (pins.iter().enumerate()).find(|&(at, pin)| !good(pin, &pins[..at])) {
        Some((_, pin)) => Err(format!("{pin:?} is no pin, or has another's number")),
        None => Ok(()),
    }
}
