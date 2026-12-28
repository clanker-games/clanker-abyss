//! What comes down from orbit and what goes up: pods of goods, cradles that
//! carry a vessel, and the lifters that take the crew's goods to orbit.
//!
//! A drop is called, waits while orbit loads it, falls, and lands on the
//! water near the boat, with a beacon on it. Where it is comes from its age
//! alone, so it is a few numbers in the state however long it falls. A pod
//! floats until it is emptied: by a diver, into their pack, or by the boat,
//! which hauls in what it lies beside. A cradle lets its vessel go by itself.

use std::f32::consts::PI;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::goods::{Class, Good};
use super::stock::Stock;

/// The numbers of a drop.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DropTuning {
    /// The credits a pod costs to send, whatever is in it, and the load one
    /// takes.
    pub fee: u32,
    pub load: u32,
    /// The steps from the order to the first sight of it, for a pod and for
    /// a cradle, and the steps between two pods of one order.
    pub wait: u32,
    pub wait_vessel: u32,
    pub apart: u32,
    /// The steps it falls for, and how high over the water it is first seen.
    pub fall: u32,
    pub height: f32,
    /// The share of the fall after which its chute opens, and the height it
    /// opens at.
    pub chute_at: f32,
    pub chute_height: f32,
    /// How near and how far from the boat a drop lands.
    pub near: f32,
    pub far: f32,
    /// How near a diver must be to open a pod, and how near the boat to haul
    /// one in, and the steps that takes.
    pub reach: f32,
    pub haul_reach: f32,
    /// The same of one a diver has put a line on.
    pub line_reach: f32,
    pub haul: u32,
    /// The most pods on their way or on the water.
    pub most: usize,
}

/// The steps a cradle stays after it lets its vessel go, and the steps a
/// lifter shows for.
pub const CRADLE_STEPS: u32 = 240;
pub const LIFT_STEPS: u32 = 300;

/// A drop: a pod of goods, or a cradle with a vessel.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Drop {
    pub id: u32,
    /// The member whose order it is.
    pub by: u32,
    /// Where on the water it lands.
    pub at: Vec2,
    /// The step it is first seen on, high up, and the step it lands on.
    pub seen: u32,
    pub lands: u32,
    pub goods: Stock,
    /// The vessel it carries, for a cradle.
    pub vessel: Option<Good>,
    /// The steps the boat has hauled at it.
    pub hauled: u32,
    /// Whether a diver has made it fast to the boat, which then hauls it in
    /// from as far as its line goes.
    #[serde(default)]
    pub line: bool,
    /// How high the foot of the cable is that a base's uplink takes it down by, into
    /// the stores.
    #[serde(default)]
    pub cable: Option<f32>,
}

impl Drop {
    /// Whether some of it is too big for a diver.
    pub fn heavy(&self) -> bool {
        self.goods.lines().any(|(good, _)| !good.carried())
    }
}

/// What a drop is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Orbit loads it.
    Waiting,
    Falling,
    /// Under its chute.
    Gliding,
    /// On the water.
    Down,
}

impl Drop {
    pub fn phase(&self, tick: u32, tuning: &DropTuning) -> Phase {
        if tick < self.seen {
            Phase::Waiting
        } else if tick >= self.lands {
            Phase::Down
        } else if self.fallen(tick) < tuning.chute_at {
            Phase::Falling
        } else {
            Phase::Gliding
        }
    }

    /// The share of its fall that is over.
    fn fallen(&self, tick: u32) -> f32 {
        let whole = self.lands.saturating_sub(self.seen).max(1);
        (tick.saturating_sub(self.seen) as f32 / whole as f32).min(1.0)
    }

    /// Where it is, its middle: high up and aside, then over its place, then
    /// on the water, bobbing. None while it waits.
    pub fn pos(&self, tick: u32, tuning: &DropTuning) -> Option<Vec3> {
        let share = self.fallen(tick);
        match self.phase(tick, tuning) {
            Phase::Waiting => None,
            Phase::Falling => {
                let left = 1.0 - share / tuning.chute_at.max(0.01);
                let height = tuning.chute_height + (tuning.height - tuning.chute_height) * left;
                let (sin, cos) = trig::sin_cos((self.id % 16) as f32 * PI / 8.0);
                let aside = left * tuning.height * 0.35;
                Some(vec3(self.at.x + cos * aside, self.at.y + sin * aside, height))
            }
            Phase::Gliding => {
                let left = (1.0 - share) / (1.0 - tuning.chute_at).max(0.01);
                let (sway, _) = trig::sin_cos(tick as f32 * 0.04);
                // It slows as it comes down, and lands softly.
                let height = tuning.chute_height * left * (0.4 + 0.6 * left);
                Some(vec3(self.at.x + sway * 6.0 * left, self.at.y, height))
            }
            Phase::Down => {
                let age = tick - self.lands;
                let (bob, _) = trig::sin_cos(age as f32 * 0.05);
                // A plunge as it lands, gone in a second.
                let plunge = (1.0 - age as f32 / 60.0).max(0.0);
                let (dive, _) = trig::sin_cos(age as f32 / 60.0 * PI);
                let wave = crate::surface::swell(self.at, tick);
                if self.cable.is_some() && self.hauled > 0 {
                    let low = super::uplink::lowered(self.hauled);
                    // The waves let go of it on its way under.
                    let left = (1.0 + low / 20.0).max(0.0);
                    return Some(self.at.at_height((wave + bob - dive * plunge.min(1.0) * 14.0) * left + low));
                }
                Some(self.at.at_height(wave + bob - dive * plunge.min(1.0) * 14.0))
            }
        }
    }

    /// The way it is turned: a vessel floats free with this heading.
    pub fn heading(&self) -> f32 {
        (self.id % 32) as f32 * PI / 16.0 - PI
    }

    /// The seconds until it lands, rounded up.
    pub fn seconds(&self, tick: u32) -> u32 {
        self.lands.saturating_sub(tick).div_ceil(60)
    }
}

/// A lifter on its way up with the crew's goods. It only shows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lift {
    pub at: Vec3,
    pub born: u32,
}

impl Lift {
    /// Where it is: slow off the deck, then gone.
    pub fn pos(&self, tick: u32) -> Vec3 {
        let age = tick.wrapping_sub(self.born) as f32 * DT;
        self.at + vec3(0.0, 0.0, 14.0 * age + 60.0 * age * age)
    }
}

/// What a good takes of a pod's load.
pub fn load_of(good: Good) -> u32 {
    match good.class() {
        Class::Fitting | Class::Base => 4,
        _ => good.bulk().max(1),
    }
}

/// How an order is packed: the goods of each pod, and the vessels, which
/// come each in a cradle of its own. Every pod but the last is as full as
/// the next good lets it be.
pub fn packed(lines: &Stock, load: u32) -> (Vec<Stock>, Vec<Good>) {
    let (mut pods, mut vessels) = (Vec::new(), Vec::new());
    let (mut pod, mut free) = (Stock::new(), load);
    for (good, count) in lines.lines() {
        if good.class() == Class::Vessel {
            vessels.extend((0..count).map(|_| good));
            continue;
        }
        for _ in 0..count {
            let takes = load_of(good);
            if takes > free && !pod.is_empty() {
                pods.push(std::mem::take(&mut pod));
                free = load;
            }
            pod.add(good, 1);
            free = free.saturating_sub(takes);
        }
    }
    if !pod.is_empty() {
        pods.push(pod);
    }
    (pods, vessels)
}

/// The clear water a drop wants round where it lands, and how much farther
/// from the boat than a pod it comes down.
fn berth(vessel: Option<Good>) -> (f32, f32) {
    match vessel {
        None => (14.0, 0.0),
        Some(Good::Grampus) => (200.0, 260.0),
        Some(Good::Jetski) => (20.0, 45.0),
        Some(Good::Marlin | Good::Tender) => (68.0, 90.0),
        Some(Good::Walker) => (24.0, 60.0),
        Some(_) => (40.0, 90.0),
    }
}

/// A place on the water round the boat for a drop to land on: at a distance
/// the tuning allows, with `open` water for as far round as it wants, and off
/// every place in `taken`. None when no try finds one.
pub fn landing(
    rng: &mut Rng,
    boat: Vec2,
    vessel: Option<Good>,
    taken: &[Vec2],
    tuning: &DropTuning,
    open: &impl Fn(Vec2, f32) -> bool,
) -> Option<Vec2> {
    let (round, more) = berth(vessel);
    let near = tuning.near + more;
    // The tries go farther out as they fail.
    (0..96).find_map(|tried| {
        let far = tuning.far.max(tuning.near) + more + 1.0 + tried as f32 * 2.0;
        let angle = rng.range_f32(-PI, PI);
        let at = boat + Vec2::from_angle(angle) * rng.range_f32(near, far);
        let apart = taken.iter().all(|other| (*other - at).length() >= round + 26.0);
        (apart && open(at, round)).then_some(at)
    })
}
