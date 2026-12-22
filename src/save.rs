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

use crate::craft::{Craft, CraftKind};
use crate::mining::Node;
use crate::seabed::all_spots;
use crate::supply::stock::Stock;
use crate::supply::{Kit, Supply};
use crate::{Tuning, World};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    /// The steps the world has been played for.
    pub played: u32,
    #[serde(default)]
    pub supply: Supply,
    /// Those who have ever been here.
    pub crew: Vec<KeptDiver>,
    pub crafts: Vec<KeptCraft>,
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
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KeptDiver {
    pub member: u8,
    #[serde(default)]
    pub kit: Kit,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KeptCraft {
    pub kind: CraftKind,
    pub pos: Vec3,
    pub heading: f32,
    #[serde(default)]
    pub tilt: f32,
    pub hull: i32,
    #[serde(default)]
    pub torpedoes: u32,
    #[serde(default)]
    pub hold: Stock,
}

impl World {
    pub fn kept(&self) -> Kept {
        Kept {
            played: self.played,
            supply: self.supply.kept(self.tick),
            crew: (self.crew.divers.iter())
                .filter(|diver| diver.known)
                .map(|diver| KeptDiver {
                    member: diver.member,
                    kit: diver.kit.kept(),
                })
                .collect(),
            crafts: (self.crafts.list.iter())
                .filter(|craft| craft.whole())
                .map(|craft| KeptCraft {
                    kind: craft.kind,
                    pos: craft.pos,
                    heading: craft.heading,
                    tilt: craft.tilt,
                    hull: craft.hull,
                    torpedoes: craft.torpedoes,
                    hold: craft.hold.clone(),
                })
                .collect(),
            cut: (self.mining.touched.iter())
                .filter(|node| node.left < Node::whole(node.spot).left)
                .map(|node| (node.spot, node.left, node.gone))
                .collect(),
            kills: self.kills,
            losses: self.losses,
            mined: self.mined,
            deepest: self.deepest,
            lessons: self.lessons.clone(),
        }
    }

    pub fn from_kept(seed: u64, tuning: Tuning, kept: Kept) -> Result<World, String> {
        // A session begins at sea whatever scenario the tuning names.
        let tuning = Tuning {
            start: crate::START.into(),
            ..tuning
        };
        let mut world = World::new(seed, tuning);
        world.played = kept.played;
        world.supply = kept.supply.from_kept(&mut world.ids);
        for diver in kept.crew {
            if diver.member == 0 || usize::from(diver.member) > crate::crew::MEMBERS {
                return Err(format!("the save has a diver of member {}", diver.member));
            }
            let mine = world.crew.get_mut(diver.member);
            mine.known = true;
            mine.kit = diver.kit;
            mine.air = mine.gear(&world.tuning).air;
        }
        if !kept.crafts.iter().any(|craft| craft.kind == CraftKind::Tender) {
            return Err("the save has no boat".into());
        }
        world.crafts.list.clear();
        for craft in kept.crafts {
            let id = world.ids.next_id();
            let mut made = Craft::new(id, craft.kind, craft.pos, craft.heading, &world.tuning);
            made.tilt = craft.tilt;
            made.hull = craft.hull.max(1);
            made.torpedoes = craft.torpedoes;
            made.hold = craft.hold;
            world.crafts.list.push(made);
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
        Ok(world)
    }
}
