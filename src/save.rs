//! What is kept between sessions, and the world made from it.
//!
//! A save is the whole of what the crew would miss: their stores, contracts
//! and drops, each diver's things by member, the craft and where they lie, and the ore that
//! is cut. A shared world begins each session from one, so what is kept here
//! must draw the same sea. A creature, a shot or a panel is not kept.
//!
//! To keep something new, give [`Kept`] a field with `#[serde(default)]`, so
//! older saves load, fill it in [`World::kept`] and put it back in
//! [`World::from_kept`]. The per-step check loads each save and saves it
//! again, and fails when the two differ.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::craft::deck::Frame;
use crate::craft::{Craft, CraftKind, drive, grampus};
use crate::crew::At;
use crate::mining::Node;
use crate::seabed::{self, all_spots};
use crate::supply::gear::Slot;
use crate::supply::goods::Good;
use crate::supply::stock::Stock;
use crate::supply::{Kit, Supply};
use crate::vessels::kept::{self, KeptBase, KeptHome, KeptPlace, KeptVessel};
use crate::works::KeptWorks;
use crate::{Tuning, World, boat, giants, marlin, rig};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    /// The steps the world has been played for.
    pub played: u32,
    #[serde(default)]
    pub supply: Supply,
    /// Those who have ever been here.
    pub crew: Vec<KeptDiver>,
    pub crafts: Vec<KeptCraft>,
    #[serde(default)]
    pub bases: Vec<KeptBase>,
    /// The extractors, the rigs and the turrets.
    #[serde(default)]
    pub works: KeptWorks,
    /// The spots with something gone: the spot, what is left, and the step of
    /// play the last went at.
    pub cut: Vec<(u32, u32, u32)>,
    #[serde(default)]
    pub kills: u32,
    #[serde(default)]
    pub losses: u32,
    #[serde(default)]
    pub mined: u32,
    #[serde(default)]
    pub deepest: f32,
    #[serde(default)]
    pub lessons: Lessons,
    /// Which of `finds::FINDS` are open, a bit a box.
    #[serde(default)]
    pub finds: u32,
    /// The places the crew has pinned.
    #[serde(default)]
    pub pins: Vec<crate::pins::Pin>,
    /// What of the sea is on the chart. A save from before there was one has
    /// none, and its chart is worked from the rest of it.
    #[serde(default)]
    pub explored: crate::chart::Explored,
    /// The leviathans, with their wounds, and how long the dead are gone for.
    #[serde(default)]
    pub elders: Vec<crate::leviathans::Elder>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KeptDiver {
    pub member: u8,
    #[serde(default)]
    pub kit: Kit,
    /// The bunk they wake in: the base's place in the list, and the piece's.
    #[serde(default)]
    pub bunk: Option<(usize, usize)>,
    /// Where they were aboard a sub or in a base, to come back to, and the
    /// rooms they were last in.
    #[serde(default)]
    pub place: Option<KeptPlace>,
    #[serde(default)]
    pub quarters: Option<KeptHome>,
    /// Where their feet were on land, and the way they looked.
    #[serde(default)]
    pub ashore: Option<(Vec3, f32)>,
    /// The buttons they know. A save from before has none, and they are told again.
    #[serde(default)]
    pub learned: crate::keys::Learned,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KeptCraft {
    pub kind: CraftKind,
    pub pos: Vec3,
    pub heading: f32,
    #[serde(default)]
    pub tilt: f32,
    #[serde(default)]
    pub torpedoes: u32,
    #[serde(default)]
    pub hold: Stock,
    pub vessel: KeptVessel,
}

impl World {
    pub fn kept(&self) -> Kept {
        let whole: Vec<&Craft> =
            self.crafts.list.iter().filter(|craft| craft.sinking == 0).collect();
        Kept {
            played: self.played,
            supply: self.supply.kept(self.tick),
            crew: (self.crew.divers.iter())
                .filter(|diver| diver.known)
                .map(|diver| KeptDiver {
                    member: diver.member,
                    kit: diver.kit.kept(),
                    bunk: diver.bunk.and_then(|bunk| kept::piece_at(&self.crafts.bases, bunk)),
                    place: (diver.aboard())
                        .filter(|id| *id != self.crafts.home().id)
                        .and_then(|id| KeptHome::of(id, &whole, &self.crafts.bases))
                        .map(|home| {
                            // One at a gun of a deck comes back beside it.
                            let off = match diver.at {
                                At::Mount { mount, .. } => marlin::off_the_mount(mount),
                                _ => None,
                            };
                            KeptPlace { home, pos: off.unwrap_or(diver.pos), heading: diver.heading }
                        }),
                    quarters: diver.quarters.and_then(|id| KeptHome::of(id, &whole, &self.crafts.bases)),
                    ashore: (diver.at == At::Ashore).then_some((diver.pos, diver.heading)),
                    learned: diver.learned.clone(),
                })
                .collect(),
            crafts: (whole.iter())
                .map(|craft| KeptCraft {
                    kind: craft.kind,
                    pos: craft.pos,
                    heading: craft.heading,
                    tilt: craft.tilt,
                    torpedoes: craft.torpedoes,
                    hold: craft.hold.clone(),
                    vessel: KeptVessel::of(craft, &whole, &self.crafts.bases),
                })
                .collect(),
            bases: self.crafts.bases.iter().map(KeptBase::of).collect(),
            works: KeptWorks::of(&self.crafts.works, &self.crafts.bases),
            cut: (self.mining.touched.iter())
                .filter(|node| node.left < Node::whole(node.spot).left)
                .map(|node| (node.spot, node.left, node.gone))
                .collect(),
            kills: self.kills,
            losses: self.losses,
            mined: self.mined,
            deepest: self.deepest,
            lessons: self.lessons.clone(),
            finds: self.finds,
            pins: self.pins.clone(),
            explored: self.explored.clone(),
            elders: self.life.elders.iter().cloned().map(crate::leviathans::Elder::asleep).collect(),
        }
    }

    pub fn from_kept(seed: u64, tuning: Tuning, kept: Kept) -> Result<World, String> {
        // A world of an older release plays by today's numbers. All in a match have
        // one build, so all have the same.
        let today = Tuning::default();
        let tuning = if tuning.edition < today.edition { today } else { tuning };
        // A session begins at sea whatever scenario the tuning names.
        let tuning = Tuning {
            start: crate::START.into(),
            ..tuning
        };
        let mut world = World::new(seed, tuning);
        world.played = kept.played;
        world.supply = kept.supply.from_kept(&mut world.ids);
        world.crafts.bases = kept.bases.into_iter().map(|base| base.base(&mut world.ids)).collect();
        world.crafts.works = kept.works.works(&world.crafts.bases, &mut world.ids, &world.tuning.works);
        let mut homes = Vec::new();
        for diver in kept.crew {
            if diver.member == 0 || usize::from(diver.member) > crate::crew::MEMBERS {
                return Err(format!("the save has a diver of member {}", diver.member));
            }
            let mine = world.crew.get_mut(diver.member);
            mine.known = true;
            homes.push((diver.member, diver.place, diver.quarters));
            if let Some((feet, heading)) = diver.ashore {
                (mine.at, mine.pos, mine.heading) = (At::Ashore, feet, heading);
            }
            mine.kit = diver.kit;
            mine.learned = diver.learned;
            mine.air = mine.gear(&world.tuning).air;
            mine.bunk = diver.bunk.and_then(|at| kept::piece_id(&world.crafts.bases, at));
        }
        let has = |kind: CraftKind| kept.crafts.iter().any(|craft| craft.kind == kind);
        // A world from before there was a rig began with a boat.
        let rigged = has(CraftKind::Rig);
        if !rigged && !has(CraftKind::Tender) {
            return Err("the save has no boat and no rig".into());
        }
        world.crafts.list.clear();
        let mut docked = Vec::new();
        for craft in kept.crafts {
            let id = world.ids.next_id();
            let (pos, heading) = match craft.kind {
                CraftKind::Rig => (rig::AT, 0.0),
                CraftKind::Tender => boat::floats_by(craft.pos, craft.heading),
                // What is giant in the deep came after the first releases.
                CraftKind::Grampus => {
                    let frame = |pos: Vec3| Frame::new(pos, craft.heading);
                    let ball = |pos: Vec3, along: f32| frame(pos).to_world(vec3(along, 0.0, 0.0));
                    let held = |pos: Vec3| grampus::BALLS.iter().any(|&(along, wide)| giants::in_giant(ball(pos, along), wide));
                    let stopped = |pos: Vec3| drive::touching(&frame(pos), &grampus::BALLS, &world.tuning.vessels.drive).is_some();
                    (giants::beside(craft.pos, &held, &stopped), craft.heading)
                }
                CraftKind::Pike if craft.vessel.docked.is_none() => {
                    let wide = world.tuning.sub.radius;
                    let stopped = |pos: Vec3| seabed::blocked(pos, wide);
                    // And the reef's arches went down with it after v0.12.
                    (giants::beside(craft.pos, &|pos| seabed::solid(pos, wide), &stopped), craft.heading)
                }
                _ => (craft.pos, craft.heading),
            };
            let mut made = Craft::new(id, craft.kind, pos, heading, &world.tuning);
            made.tilt = craft.tilt;
            made.torpedoes = craft.torpedoes;
            docked.push(craft.vessel.docked);
            craft.vessel.put_in(&mut made, &mut world.ids, &world.tuning)?;
            made.hold = craft.hold;
            world.crafts.list.push(made);
        }
        kept::redock(&mut world.crafts, &docked);
        world.supply.has_boat |= world.crafts.tender().is_some();
        // It stands there from now on, last in the list, by which a save names a craft.
        if !rigged {
            let id = world.ids.next_id();
            world.crafts.list.push(Craft::new(id, CraftKind::Rig, rig::AT, 0.0, &world.tuning));
            world.explored.reveal(rig::AT.ground(), crate::chart::AT_FIRST);
            for diver in &mut world.crew.divers {
                diver.kit.note_for("A rig stands by the reef: fit out in its dock", 1200);
            }
        }
        let kits = world.crew.divers.iter().map(|diver| &diver.kit);
        let worn = kits.clone().flat_map(|kit| Slot::ALL.iter().filter_map(|slot| kit.worn.at(*slot)));
        let packs = kits.flat_map(|kit| kit.pack.lines().map(|(good, _)| good));
        let stores: Vec<Good> = world.supply.stores.lines().map(|(good, _)| good).collect();
        let has: Vec<Good> = worn.chain(packs).chain(stores).collect();
        world.supply.know_patterns(has.into_iter());
        for (member, place, quarters) in homes {
            let diver = world.crew.get_mut(member);
            diver.quarters = quarters.and_then(|home| home.id(&world.crafts));
            if let Some((id, place)) = place.and_then(|p| p.home.id(&world.crafts).map(|id| (id, p))) {
                diver.at = At::Deck { craft: id };
                (diver.pos, diver.heading) = (place.pos, place.heading);
            }
        }
        for (spot, left, gone) in kept.cut {
            // The sea may have changed since: what is no spot now is left out.
            if spot as usize >= all_spots().len() {
                continue;
            }
            let left = left.min(Node::whole(spot).left);
            world.mining.put(Node { spot, left, cut: 0, gone });
        }
        world.kills = kept.kills;
        world.losses = kept.losses;
        world.mined = kept.mined;
        world.deepest = kept.deepest;
        world.lessons = kept.lessons;
        world.finds = kept.finds;
        world.life.elders = kept.elders;
        world.pins = crate::pins::mended(kept.pins);
        world.explored = kept.explored.grown().unwrap_or_else(|| world.charted_by_what_is_kept());
        Ok(world)
    }
}
