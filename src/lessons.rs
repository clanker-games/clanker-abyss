//! What a new crew is asked to do next, one thing at a time.
//!
//! The list is the crew's, not a player's: whoever does a thing does it for
//! all, and a friend who comes in late sees what the crew is at. A step is
//! done when the world shows it done, so nobody who knows the way is held
//! back. The words are under the top of the screen, with a mark where to
//! go and how far.
//!
//! To add a step, give [`FIRST_DAY`] one where it belongs, or [`LESSONS`] a
//! lesson of its own, and say in [`place`] where it points, if it does.

use engine::prelude::*;

use crate::base::parts::Part;
use crate::base::plan::hatch_out;
use crate::base::Base;
use crate::craft::{Craft, CraftKind, Does, grampus};
use crate::crew::{At, Diver};
use crate::supply::contracts::ContractId;
use crate::supply::gear::Slot;
use crate::supply::goods::Good;
use crate::supply::stock::Stock;
use crate::ways::wrapped;
use crate::{CANVAS_SIZE, World, marlin, rig};

type Step = LessonStep<World>;

/// From the deck to a better tank on someone's back: the loop of the whole
/// game, once.
const FIRST_DAY: Lesson<World> = Lesson::new(
    "first_day",
    |w| w.mined == 0 && !w.crew.here().is_empty(),
    &[
        Step::new("first_dive", "Dive off the side of the boat", |w| {
            // Ashore, or on a jetski, they are off her too.
            w.crew.here().iter().any(|&member| w.body(member).z < 0.0 || is_off(w, member))
        }),
        Step::new("first_cut", "Hold {mine} on ore to cut it loose", |w| w.mined > 0),
        Step::new("first_fill", "Gather scrap and copper for the contract", |w| w.has_for(FIRST, true)),
        Step::new("first_stow", "Climb aboard: your pack goes in the stores", |w| w.has_for(FIRST, false)),
        Step::new("first_send", "Send the contract up from the console", |w| w.has_met(FIRST)),
        Step::new("first_order", "Order a better tank from orbit", |w| {
            has_gear(w) || has_spent(w)
        }),
        Step::new("first_fetch", "Fetch the pod: open it with {use}", |w| {
            has_gear(w) || (has_spent(w) && w.supply.drops.is_empty())
        }),
        Step::new("first_wear", "Put it on: {tablet} opens your pack", |w| {
            wears(w) || (has_spent(w) && w.supply.drops.is_empty() && !has_gear(w))
        }),
    ],
);

/// The first sub.
const FIRST_SUB: Lesson<World> = Lesson::new(
    "first_sub",
    |w| w.supply.contracts.opened(Good::Pike) && w.supply.sells(Good::Pike) && w.supply.credits >= w.supply.price(Good::Pike),
    &[
        Step::new("sub_order", "Order a PIKE, a sub of your own, from orbit", |w| {
            pike(w).is_some() || w.supply.drops.iter().any(|drop| drop.vessel == Some(Good::Pike))
        }),
        Step::new("sub_board", "Get to the PIKE and board it with {use}", |w| {
            pike(w).is_some_and(|craft| w.crew.pilot(craft.id).is_some())
        }),
    ],
);

/// The first base, once the crew has a kit to found it with.
const FIRST_BASE: Lesson<World> = Lesson::new(
    "first_base",
    // A kit for it has come, or what is next is made in one.
    |w| {
        w.supply.stores.count(Good::Foundation) > 0
            || (w.has_met(ContractId::SlopeSurvey) && !w.has_met(ContractId::HeavyKeel) && w.has_part(Part::Foundation) && w.has_part(Part::Room))
    },
    &[
        Step::new("base_found", "Dive, press {build} and set a foundation, on nearly any ground", |w| !w.crafts.bases.is_empty()),
        Step::new("base_room", "Set a room on it, and a hatch in its wall", |w| {
            let has = |base: &Base, part| base.pieces.iter().any(|piece| piece.part == part);
            w.crafts.bases.iter().any(|base| has(base, Part::Room) && has(base, Part::Hatch))
        }),
        Step::new("base_enter", "Go in by the hatch with {use}: there is air", |w| {
            w.crew.here().iter().any(|&member| {
                w.crew.get(member).aboard().is_some_and(|id| w.crafts.base(id).is_some())
            })
        }),
    ],
);

/// The large sub, once she floats.
const FIRST_LARGE: Lesson<World> = Lesson::new(
    "first_large",
    |w| large(w).is_some(),
    &[
        Step::new("large_board", "Swim to a hatch of the GRAMPUS and climb in", |w| {
            large(w).is_some_and(|craft| {
                w.crew.here().iter().any(|&member| w.crew.get(member).aboard() == Some(craft.id))
            })
        }),
        Step::new("large_helm", "Take her helm: up the ladder, all the way ahead", |w| {
            large(w).is_some_and(|craft| w.crew.pilot(craft.id).is_some())
        }),
    ],
);

/// The first extractor, once one stands.
const FIRST_EXTRACTOR: Lesson<World> = Lesson::new(
    "first_extractor",
    |w| w.crafts.works.drills.iter().any(|drill| !drill.is_rig()),
    &[
        Step::new("works_start", "Start the extractor with {use}: its hum calls hunters", |w| {
            w.crafts.works.drills.iter().any(|drill| drill.on || drill.pieces > 0) || w.crafts.works.drills.is_empty()
        }),
        Step::new("works_take", "Hold them off, then take the ore with {use}", |w| {
            w.crafts.works.drills.iter().any(|drill| drill.pieces > drill.load()) || w.crafts.works.drills.is_empty()
        }),
    ],
);

pub const LESSONS: &[Lesson<World>] = &[FIRST_DAY, FIRST_SUB, FIRST_BASE, FIRST_LARGE, FIRST_EXTRACTOR];

/// What one on the rig is told: the reef is to its west, and deep water to its east.
const OFF_THE_RIG: &str = "Dive off the rig, on the reef's side";

const FIRST: ContractId = ContractId::FirstClaim;

/// Whether somebody of the crew wears a thing they did not begin with.
fn wears(w: &World) -> bool {
    let bare = |diver: &Diver| Slot::ALL.iter().all(|slot| diver.kit.worn.at(*slot).is_none());
    w.crew.divers.iter().any(|diver| !bare(diver))
}

/// Whether the crew has gear to put on, or has put some on. A crew that orders
/// something else than a tank is not held up by it.
fn has_gear(w: &World) -> bool {
    let has = |stock: &Stock| stock.lines().any(|(good, _)| Slot::of(good).is_some());
    wears(w) || has(&w.supply.stores) || w.crew.divers.iter().any(|diver| has(&diver.kit.pack))
}

/// Whether the crew has bought anything.
fn has_spent(w: &World) -> bool {
    w.supply.credits < w.supply.earned
}

fn pike(w: &World) -> Option<&Craft> {
    w.crafts.list.iter().find(|craft| craft.kind == CraftKind::Pike && craft.whole())
}

fn large(w: &World) -> Option<&Craft> {
    w.crafts.list.iter().find(|craft| craft.kind == CraftKind::Grampus && craft.whole())
}

impl World {
    fn has_met(&self, contract: ContractId) -> bool {
        self.supply.contracts.is_met(contract)
    }

    /// Whether the stores hold what a contract still wants, or the stores and
    /// the packs do together. True once it is met.
    fn has_for(&self, contract: ContractId, packs: bool) -> bool {
        let carried = |good: Good| -> u32 {
            let here = self.crew.divers.iter().filter(|diver| packs && diver.here());
            here.map(|diver| diver.kit.pack.count(good)).sum()
        };
        self.has_met(contract)
            || (self.supply.contracts.owed(contract).into_iter())
                .all(|(good, count)| self.supply.stores.count(good) + carried(good) >= count)
    }
}

/// Where a step's mark points for a diver, if it points anywhere.
fn place(world: &World, member: u8, step: &str) -> Option<Vec3> {
    let (home, body) = (world.home_of(member), world.body(member));
    match step {
        // One of what the first contract wants, so the first cut is a step to it.
        "first_cut" => world
            .mining
            .near(body.ground(), 700.0)
            .filter(|node| node.is_cut() && FIRST.contract().wants.iter().any(|(good, _)| *good == Good::of_ore(node.ore())))
            .map(|node| node.heart())
            .min_by(|a, b| (*a - body).length().total_cmp(&(*b - body).length())),
        "first_fill" => lacking(world, body),
        "first_stow" => Some(home.pos + vec3(0.0, 0.0, 30.0)),
        "first_send" | "first_order" | "sub_order" => station(home, Does::Orders, world.tick),
        "first_fetch" => {
            let drops = world.supply.drops.iter().filter(|drop| drop.vessel.is_none());
            drops.map(|drop| drop.at.at_height(10.0)).next()
        }
        "sub_board" => pike(world).map(|craft| craft.pos),
        "base_found" => world.good_ground(),
        "base_room" => world.crafts.bases.first().map(|base| base.frame.pos),
        "base_enter" => (world.crafts.bases.iter())
            .flat_map(|base| base.pieces.iter().map(move |piece| (base, piece)))
            .find(|(_, piece)| piece.part == Part::Hatch)
            .map(|(base, hatch)| base.frame.to_world(hatch_out(hatch))),
        "works_start" | "works_take" => (world.crafts.works.drills.iter())
            .map(|drill| drill.middle())
            .min_by(|a, b| (*a - body).length().total_cmp(&(*b - body).length())),
        "large_board" => large(world).and_then(|craft| {
            let ways = grampus::WAYS_OUT.iter().map(|way| craft.frame().to_world(*way));
            ways.min_by(|a, b| (*a - body).length().total_cmp(&(*b - body).length()))
        }),
        "large_helm" => large(world).map(|craft| {
            craft.frame().to_world(grampus::STATIONS[0].feet + vec3(0.0, 0.0, 14.0))
        }),
        _ => None,
    }
}

/// The nearest of what the first contract lacks yet.
fn lacking(world: &World, body: Vec3) -> Option<Vec3> {
    let stores = &world.supply.stores;
    let carried = |good: Good| -> u32 { world.crew.divers.iter().map(|diver| diver.kit.pack.count(good)).sum() };
    let owed = world.supply.contracts.owed(FIRST);
    let lacks = |good: Good| owed.iter().any(|&(want, count)| want == good && stores.count(good) + carried(good) < count);
    (world.mining.near(body.ground(), 700.0))
        .filter(|node| lacks(Good::of_ore(node.ore())))
        .map(|node| node.heart())
        .min_by(|a, b| (*a - body).length().total_cmp(&(*b - body).length()))
}

/// Where a craft's station of a kind is in the world.
pub(crate) fn station(craft: &Craft, does: Does, tick: u32) -> Option<Vec3> {
    let station = craft.kind.stations().iter().find(|station| station.does == does)?;
    Some(craft.pose(tick).to_world(station.at + vec3(0.0, 0.0, 14.0)))
}

/// Whether a diver is off every deck: in the water, ashore, or in or on a craft
/// too small to walk in.
fn is_off(world: &World, member: u8) -> bool {
    let diver = world.crew.get(member);
    matches!(diver.at, At::Water | At::Ashore)
        || (diver.helm().and_then(|id| world.crafts.get(id))).is_some_and(|craft| !craft.kind.walked())
}

/// What a step says to one diver, who may be somewhere else than whoever does
/// it: its own words where they can do it or go to it, the dive before it from
/// the boat's deck or from a jetski, and nothing in the rooms of a sub or a base, where it is
/// not to be done, or with a kit in their hands.
fn said_to(world: &World, member: u8, step: &Step) -> Option<&'static str> {
    let diver = world.crew.get(member);
    let builds = step.name.starts_with("base_");
    if diver.build.is_some() && !builds {
        return None;
    }
    let aboard = diver.aboard();
    let base = aboard.is_some_and(|id| world.crafts.base(id).is_some());
    let large = aboard.is_some_and(|id| large(world).is_some_and(|craft| craft.id == id));
    let wet = is_off(world, member);
    match step.name {
        "first_wear" => Some(step.text),
        "large_helm" => large.then_some(step.text),
        _ if large || (base && !builds) => None,
        "first_dive" | "first_cut" | "first_fill" if !wet => Some(if world.home_of(member).kind == CraftKind::Rig { OFF_THE_RIG } else { "Dive off the side of the boat" }),
        "first_stow" if world.home_of(member).kind == CraftKind::Rig => Some("Climb up on the rig: your pack goes in the stores"),
        "first_cut" | "first_fill" if world.rides(member).is_some() => Some("Slip off with {use} and dive"),
        _ => Some(step.text),
    }
}

/// What one diver is told to do next, where it is if it is anywhere, and for
/// how many steps they have been told: gear to put on, then the lesson of the
/// crew, then what the contract in hand wants.
pub fn line(world: &World, member: u8) -> Option<(String, Option<Vec3>, u32)> {
    let diver = world.crew.get(member);
    if !diver.free() {
        return None;
    }
    let now = world.lessons.now(LESSONS);
    if diver.build.is_none()
        && let Some(good) = world.better_gear(member)
    {
        return Some((format!("Put on the {}: {{tablet}} opens your pack", good.title().to_lowercase()), None, world.tick));
    }
    let Some(now) = now else {
        let next = world.next_for(member).filter(|_| diver.build.is_none())?;
        return Some((next.text, next.at, world.tick));
    };
    // A base is a matter for those by it: the others go on.
    let body = world.body(member);
    let away = |at: Vec3| (at - body).ground().length() > BY_IT;
    let away = place(world, member, now.step.name).is_some_and(away);
    if (now.step.name.starts_with("works_") || (now.step.name.starts_with("base_") && now.step.name != "base_found")) && away {
        let next = world.next_for(member).filter(|_| diver.build.is_none())?;
        return Some((next.text, next.at, world.tick));
    }
    // One who can do nothing about the step goes on with the crew's work.
    let Some(text) = said_to(world, member, now.step) else {
        let next = world.next_for(member).filter(|_| diver.build.is_none())?;
        return Some((next.text, next.at, world.tick));
    };
    let to = if text == OFF_THE_RIG {
        Some(rig::AT + rig::TO_THE_REEF)
    } else {
        place(world, member, now.step.name).filter(|_| text == now.step.text || now.step.name == "first_stow")
    };
    Some((text.to_string(), to, now.age))
}

/// The line of what is next and its mark, for one diver.
pub fn draw(world: &World, member: u8, camera: &Camera3, d: &mut DrawList) {
    // One who is held reads only how they get loose.
    if world.held_by(member).is_some() {
        return;
    }
    // The ball turret is for looking out of: the line would lie across its glass.
    if matches!(world.crew.get(member).at, At::Mount { mount: marlin::BALL, .. }) {
        return;
    }
    let Some((mut said, to, age)) = line(world, member) else {
        return;
    };
    let (wide, high) = (CANVAS_SIZE.0 as f32, CANVAS_SIZE.1 as f32);
    let body = world.body(member);
    if let Some(to) = to {
        said = format!("{said}  {}m", ((to - body).length() / 8.0) as i32);
    }
    let long = crate::hud::shown_len(&said) as f32 * 8.0;
    let x = (wide / 2.0 - long / 2.0).floor();
    d.rect(Rect::new(x - 5.0, 84.0, long + 10.0, 13.0), BACK).tag("lesson", 0);
    d.text(vec2(x, 87.0), said, LINE).tag("lesson", 0);

    let Some(to) = to else { return };
    let lift = bob(age);
    let shows = |at: &Vec2| at.x > 12.0 && at.x < wide - 12.0 && at.y > 84.0 && at.y < high - 74.0;
    if let Some(at) = camera.project(to, CANVAS_SIZE).filter(shows) {
        let tip = vec2(at.x.floor(), at.y.floor() - 6.0 - lift);
        d.triangle(tip + vec2(-5.0, -8.0), tip + vec2(5.0, -8.0), tip, LINE)
            .tag("lesson", 1);
    } else {
        // At the side it is on, for a place out of view.
        let (heading, _) = world.view_of(member);
        let way = to - body;
        let bearing = wrapped(trig::atan2(way.y, way.x) - heading);
        let side = if bearing < 0.0 { -1.0 } else { 1.0 };
        let tip = vec2(wide / 2.0 + side * (wide / 2.0 - 14.0 + lift), high / 2.0);
        d.triangle(tip + vec2(-8.0 * side, -5.0), tip + vec2(-8.0 * side, 5.0), tip, LINE)
            .tag("lesson", 1);
    }
}

/// How near a base what to do there is said.
const BY_IT: f32 = 220.0;

const LINE: Color = Color::hex(0xff_e0_8a);
const BACK: Color = Color::rgba(4, 16, 30, 190);

/// How far the mark is lifted at this age of its step.
fn bob(age: u32) -> f32 {
    [0.0, 1.0, 2.0, 1.0][(age / 8 % 4) as usize]
}
