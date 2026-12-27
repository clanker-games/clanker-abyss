//! Where a craft docks: the bay of a large sub and a base's pool, which a small sub
//! comes into from below, and the two cranes of the boat, one for a jetski over her
//! port side and one for a small sub over her starboard side.
//!
//! What is docked goes where its host goes, and is fed and mended there. In a bay
//! or a pool a sub is at once in its place, and is boarded from inside; let go, it
//! is put just under the opening, in open water. A [`Crane`] draws what it holds up
//! out of the water and lets it down again, step by step: [`Craft::swing`] is how
//! far it still is from its place, so nothing of it jumps, and nothing else is kept.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::deck::Frame;
use super::fit::{Fits, Fitting};
use super::grampus::{BAY_DROP, BAY_HANG, CRADLE_DROPS, CRADLE_HANG};
use super::{Craft, CraftKind};
use crate::base::parts::Part;
use crate::base::{Base, plan};
use crate::ways::{heading_tilt, pointing, wrapped};
use crate::{boat, pieces, seabed, sub, walker};

/// What a sub is docked in, by its id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "in", content = "id", rename_all = "snake_case")]
pub enum Host {
    /// A large sub, or the boat: of the boat's two berths it is in the one that takes
    /// its kind.
    Craft(u32),
    /// A base's pool, by the piece it is.
    Pool(u32),
}

/// A place to dock, in the sea.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Berth {
    pub host: Host,
    /// The kind of craft it holds.
    pub takes: CraftKind,
    /// Where the sub hangs, which way it faces, and where it is let go.
    pub hang: Vec3,
    pub heading: f32,
    pub drop: Vec3,
    /// Whether it hangs there from a [`Crane`], over the water.
    pub crane: bool,
}

/// How near where it is let go a sub takes hold of a berth.
pub const DOCK_REACH: f32 = 46.0;

/// The bay of a large sub, if she is fitted with one.
pub fn bay(id: u32, frame: &Frame, fits: &Fits) -> Option<Berth> {
    fits.has(Fitting::DockingBay).then(|| Berth {
        host: Host::Craft(id),
        takes: CraftKind::Pike,
        hang: frame.to_world(BAY_HANG),
        heading: frame.heading,
        drop: frame.to_world(BAY_DROP),
        crane: false,
    })
}

/// The cradle of a large sub, for a walking suit: every one of them has it. It is
/// let go at the first of its places that is open water.
pub fn cradle(id: u32, frame: &Frame) -> Berth {
    let drops = CRADLE_DROPS.map(|at| frame.to_world(at));
    let open = |at: &Vec3| at.z <= walker::TOP && !seabed::solid(*at, walker::ROUND + 1.0);
    Berth {
        host: Host::Craft(id),
        takes: CraftKind::Walker,
        hang: frame.to_world(CRADLE_HANG),
        heading: frame.heading_out(-std::f32::consts::FRAC_PI_2),
        drop: drops.into_iter().find(open).unwrap_or(drops[0]),
        crane: false,
    }
}

/// The pools of a base. One holds a small sub or a walking suit.
pub fn pools(base: &Base) -> impl Iterator<Item = Berth> {
    let frame = base.frame;
    (base.pieces.iter())
        .filter(|piece| piece.part == Part::DockPool)
        .flat_map(move |piece| {
            let middle = plan::middle(piece.part, piece.cell);
            [CraftKind::Pike, CraftKind::Walker].map(|takes| Berth {
                host: Host::Pool(piece.id),
                takes,
                hang: frame.to_world(middle + vec3(0.0, 0.0, plan::HANG)),
                heading: frame.heading,
                drop: frame.to_world(middle + vec3(0.0, 0.0, plan::DROP)),
                crane: false,
            })
        })
}

/// The nearest berth a craft of `kind` at `pos` can take hold of that is not `taken`.
pub fn berth_near(
    berths: impl Iterator<Item = Berth>,
    kind: CraftKind,
    pos: Vec3,
    taken: &[(Host, CraftKind)],
) -> Option<Berth> {
    berths
        .filter(|berth| berth.free_for(kind, taken))
        .filter_map(|berth| Some((berth.reached(pos)?, berth)))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, berth)| berth)
}

impl Berth {
    /// Whether it takes a craft of a kind, and nothing is in it: a pool has one place
    /// for either kind, the large sub and the boat one for each.
    pub fn free_for(&self, kind: CraftKind, taken: &[(Host, CraftKind)]) -> bool {
        let pool = matches!(self.host, Host::Pool(_));
        self.takes == kind && !taken.iter().any(|&(host, held)| host == self.host && (pool || held == kind))
    }

    /// How far a craft at a place is from it, if it is near enough to be taken. From a
    /// crane that is told on the water, and never from under the boat.
    pub fn reached(&self, pos: Vec3) -> Option<f32> {
        let off = pos - self.drop;
        if !self.crane {
            let far = off.length().min((self.hang - pos).length());
            return (far <= DOCK_REACH).then_some(far);
        }
        let out = Turn3::about_z(-self.heading).apply(off).y;
        // A jetski is on the water, whatever the waves do, and comes no nearer the boat
        // than her own hull lets her.
        let (far, clear) = match self.takes {
            CraftKind::Jetski => (off.ground().length(), true),
            _ => (off.length(), out >= PIKE.nearest - PIKE.tip.y),
        };
        (far <= HOOK_REACH && clear).then_some(far)
    }
}

// The boat's cranes.

/// A crane of the boat and the one craft it holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crane {
    pub takes: CraftKind,
    /// The tip of its arm, in the boat's frame, and how far under it the craft hangs:
    /// well over the waves, and clear of the boat's side.
    pub tip: Vec3,
    pub hangs: f32,
    /// How high over the craft the hook holds the slings, and the places on it, to one
    /// side of it, that they are fast to.
    hook: f32,
    slings: [Vec3; 2],
    /// The least to a side of the boat's middle that a craft lies which is taken.
    nearest: f32,
}

/// The one at the port side, by the air bottles, for a jetski.
pub const JETSKI: Crane = Crane {
    takes: CraftKind::Jetski,
    tip: vec3(-38.4, -46.2, 34.2),
    hangs: 26.0,
    hook: 15.0,
    slings: [vec3(8.5, 3.6, 3.0), vec3(-10.8, 4.4, 3.0)],
    nearest: 0.0,
};

/// The davit aft on the starboard side, for a small sub.
pub const PIKE: Crane = Crane {
    takes: CraftKind::Pike,
    tip: vec3(-67.0, 46.0, 42.0),
    hangs: 22.0,
    hook: 16.0,
    slings: [vec3(9.0, 6.5, 3.0), vec3(-9.0, 8.0, 3.0)],
    nearest: 30.0,
};

pub const CRANES: [&Crane; 2] = [&JETSKI, &PIKE];

/// How near the place under a crane a craft is taken.
pub const HOOK_REACH: f32 = 34.0;
/// How much of the way to its place is left after a step, along the water and up.
const DRAWN: f32 = 0.93;
const HOISTED: f32 = 0.965;
/// How far a small sub is let down in a step.
const LOWERED: f32 = 0.3;
/// How high over the water it is let go of: from here on it falls, and the swell
/// takes hold of it little by little.
const LETS_GO: f32 = 5.5;
/// How far from the boat's middle her side is, with a little to spare, and half a
/// small sub's width, lying along her and by how much more across.
const HER_SIDE: f32 = 27.5;
/// The same for one that turns: with a little less to spare, for under the davit there
/// is no more when it lies across.
const TURNS: f32 = 26.5;
const HALF_WIDE: f32 = 11.7;
const ACROSS: f32 = 7.4;

const ROPE: Color = Color::hex(0x2b_33_40);

/// The place under a crane of the boat, as she lies at a step.
pub fn crane_berth(boat: &Craft, crane: &Crane, tick: u32) -> Berth {
    let tip = boat::pose(boat, tick).to_world(crane.tip);
    Berth {
        host: Host::Craft(boat.id),
        takes: crane.takes,
        hang: tip - vec3(0.0, 0.0, crane.hangs),
        heading: boat.heading,
        // As the boat lies level: a wave does not say whether there is room.
        drop: boat.frame().to_world(crane.tip).ground().at_height(sub::AFLOAT),
        crane: true,
    }
}

/// Take a craft on a crane: it goes on from where it lies, and is drawn up to its
/// place.
pub fn take(craft: &mut Craft, berth: &Berth, tick: u32) {
    // As it lies on the waves now, which let go of what is docked.
    let pose = craft.pose(tick);
    let (heading, tilt) = match craft.kind {
        CraftKind::Pike => heading_tilt(pose.turn.apply(vec3(1.0, 0.0, 0.0))),
        _ => (craft.heading, 0.0),
    };
    let off = Turn3::about_z(-berth.heading).apply(pose.pos - berth.hang);
    craft.swing = (off, wrapped(heading - berth.heading));
    craft.docked = Some(berth.host);
    (craft.vel, craft.turn, craft.lean.y, craft.tilt) = (Vec3::ZERO, 0.0, 0.0, tilt);
    place(craft, berth);
}

/// Where a craft on a crane is: where the crane is, and what is left of the way.
fn place(craft: &mut Craft, berth: &Berth) {
    let (off, turned) = craft.swing;
    craft.pos = berth.hang + Turn3::about_z(berth.heading).apply(off);
    craft.heading = wrapped(berth.heading + turned);
}

/// How far from the boat's middle the near side of a small sub is, so far from its
/// place under the davit and turned so from her heading.
fn beside(off: Vec3, turned: f32) -> f32 {
    PIKE.tip.y + off.y - (HALF_WIDE + ACROSS * trig::sin(turned).abs())
}

/// A step of the way to a side and round. A small sub turns only as far as that does
/// not bring its nose or its tail into the boat.
fn eased(craft: &mut Craft) {
    let (off, turned) = &mut craft.swing;
    (off.x, off.y) = (off.x * DRAWN, off.y * DRAWN);
    let round = *turned * DRAWN;
    let now = beside(*off, *turned);
    if craft.kind != CraftKind::Pike || beside(*off, round) >= now.min(TURNS) {
        *turned = round;
    }
    craft.lean *= 0.95;
    craft.tilt *= DRAWN;
}

/// One step of a craft that hangs from a crane, or is drawn up to it. A small sub
/// comes out from the boat's side first and up then, or it would be hoisted into her.
pub fn hang(craft: &mut Craft, berth: &Berth) {
    place(craft, berth);
    let up = craft.kind != CraftKind::Pike || beside(craft.swing.0, craft.swing.1) >= HER_SIDE;
    eased(craft);
    if up {
        craft.swing.0.z *= HOISTED;
    }
    if craft.swing.0.length() < 0.05 && craft.swing.1.abs() < 0.005 && craft.tilt.abs() < 0.005 {
        (craft.swing, craft.tilt) = ((Vec3::ZERO, 0.0), 0.0);
    }
}

/// One step of a small sub on its crane that is let down with its pilot. Whether it
/// is let go of, where it is `free` to be and so is the water right under it, which
/// need not be the place that [`is_clear`] asks for: she rolls and goes on. Then it
/// falls the last of the way to the water, on with the boat at her speed, `way`.
pub fn lower(craft: &mut Craft, berth: &Berth, way: Vec3, free: impl Fn(Vec3) -> bool) -> bool {
    place(craft, berth);
    if craft.pos.z <= LETS_GO {
        if !free(craft.pos) || !free(craft.pos.ground().at_height(sub::AFLOAT)) {
            hang(craft, berth);
            return false;
        }
        craft.docked = None;
        craft.swing = (Vec3::ZERO, 0.0);
        craft.vel = way + vec3(0.0, 0.0, -LOWERED / DT);
        return true;
    }
    eased(craft);
    craft.swing.0.z -= LOWERED;
    false
}

/// Whether a small sub may hang from its crane, and be let down on the water under it:
/// no floor, rock or hull is there.
pub fn is_clear(berth: &Berth, radius: f32, walls: impl Fn(Vec3, f32) -> bool) -> bool {
    let hang = berth.drop.ground().at_height(PIKE.tip.z - PIKE.hangs);
    !sub::stopped(berth.drop, radius) && !seabed::solid(hang, radius) && !walls(berth.drop, radius)
}

/// What of a craft that hangs from the boat the land stops, in her frame, as balls.
pub fn hung(kind: CraftKind) -> [(Vec3, f32); 2] {
    let (crane, off, round) = if kind == CraftKind::Pike { (PIKE, 8.0, 11.0) } else { (JETSKI, 8.0, 5.0) };
    [off, -off].map(|x| (crane.tip + vec3(x, 0.0, -crane.hangs), round))
}

/// A crane's hook and its line, and the slings of what hangs from it: for the scene
/// of what is over the water.
pub fn draw_hook(boat: &Craft, crane: &Crane, held: Option<&Craft>, d: &mut DrawList, tick: u32) {
    let pose = boat::pose(boat, tick);
    let tip = pose.to_world(crane.tip);
    let hook = match held {
        Some(craft) => craft.pose(tick).to_world(vec3(0.0, 0.0, crane.hook)),
        // With nothing on it, it swings a little.
        None => {
            let (sin, cos) = trig::sin_cos(tick as f32 * 0.03 + crane.tip.x);
            tip + vec3(sin * 0.5, cos * 0.4, -8.0)
        }
    };
    let mut line = |a: Vec3, b: Vec3, wide: f32| {
        let way = b - a;
        if way.length() > 0.1 {
            let (heading, tilt) = heading_tilt(way);
            d.block(a + way * 0.5, vec3(way.length(), wide, wide), ROPE)
                .orient(pointing(heading, tilt))
                .no_shadow()
                .tag("hook", boat.id);
        }
    };
    line(tip, hook + vec3(0.0, 0.0, 3.0), 0.5);
    if let Some(craft) = held {
        let pose = craft.pose(tick);
        for at in crane.slings.into_iter().flat_map(|at| [at, vec3(at.x, -at.y, at.z)]) {
            line(pose.to_world(at), hook - vec3(0.0, 0.0, 4.6), 0.4);
        }
    }
    pieces::draw(d, "boat_hook", hook, Turn3::about_z(boat.heading), 1.0, 0.0, ("hook", boat.id));
}
