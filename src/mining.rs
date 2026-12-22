//! Mining: the ore that stands on the floor, the laser that cuts it, and the
//! noise the cutting makes.
//!
//! A node of ore is a stone with four shards. Whoever cuts, a sub's laser or a
//! diver's hand cutter, is a [`Cutter`]: it cuts one shard at a time from the
//! node it points at, within its reach. Two at one node cut it together.
//! Cutting is loud: while the laser cuts, the noise grows, and every creature
//! within the noise's reach starts to hunt. The noise falls when the laser
//! stops.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::Event;
use crate::seabed::{Ore, Stands, all_spots};
use crate::ways::{heading_tilt, pointing, unit};

/// The shards a node starts with.
pub const SHARDS: u32 = 4;

/// The laser's numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaserTuning {
    /// How far the laser reaches.
    pub range: f32,
    /// How squarely the sub must face a node: the least cosine between its
    /// line and the way to the node.
    pub aim: f32,
    /// The steps a shard takes to cut.
    pub shard_steps: u32,
    /// What the noise gains each step of cutting and loses each step of
    /// none, of 1.
    pub noise_rise: f32,
    pub noise_fall: f32,
    /// How far the cutting is heard as it starts, and with the noise at 1.
    pub hear_near: f32,
    pub hear_far: f32,
    /// The chance that a shard cut at the floor of the trench calls one more
    /// creature from out of sight; less by the depth above it.
    pub calls: f32,
}

/// A node of ore.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub id: u32,
    /// Which of the seabed's spots it stands at.
    pub spot: u32,
    pub ore: Ore,
    /// Its shards left, and how far the next is cut, in tenths of a step of a
    /// sub's laser.
    pub left: u32,
    pub cut: u32,
}

impl Node {
    /// Where its stone stands, on the floor.
    pub fn pos(&self) -> Vec3 {
        all_spots()[self.spot as usize].pos()
    }

    /// The middle of its shards, which the laser cuts at.
    pub fn heart(&self) -> Vec3 {
        self.pos() + vec3(0.0, 0.0, 9.0)
    }
}

/// The mining part of the state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mining {
    pub nodes: Vec<Node>,
    /// How loud the cutting is, from 0 to 1.
    pub noise: f32,
    /// Every beam that cuts this step.
    pub beams: Vec<Beam>,
}

/// Whoever may cut at a step, and what with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cutter {
    /// The member whose hand it is.
    pub by: u8,
    /// Where the beam starts, the place it is aimed from, and the way it
    /// faces, of length 1.
    pub nose: Vec3,
    pub from: Vec3,
    pub facing: Vec3,
    /// How far it reaches, and how fast it cuts, in tenths of a sub's laser.
    pub range: f32,
    pub power: u32,
}

/// A beam on a node.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Beam {
    pub by: u8,
    pub node: u32,
    pub from: Vec3,
}

/// What one cutter's step of cutting did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    pub by: u8,
    /// Where it cut.
    pub at: Vec3,
    /// The ore of a shard that came loose this step.
    pub loose: Option<Ore>,
}

impl Mining {
    /// A node at every spot of the seabed that has ore, each whole.
    pub fn new(ids: &mut Ids) -> Mining {
        let nodes = (all_spots().iter().enumerate())
            .filter_map(|(spot, at)| match at.stands {
                Stands::Node(ore) => Some(Node {
                    id: ids.next_id(),
                    spot: spot as u32,
                    ore,
                    left: SHARDS,
                    cut: 0,
                }),
                _ => None,
            })
            .collect();
        Mining {
            nodes,
            noise: 0.0,
            beams: Vec::new(),
        }
    }

    /// The node a cutter would cut: the nearest with a shard left that is
    /// within its reach and that it faces.
    pub fn target(&self, cutter: &Cutter, laser: &LaserTuning) -> Option<&Node> {
        let mut best: Option<(&Node, f32)> = None;
        for node in &self.nodes {
            if node.left == 0 {
                continue;
            }
            let heart = node.heart();
            let far = (heart - cutter.nose).length();
            if far > cutter.range || unit(heart - cutter.from).dot(cutter.facing) < laser.aim {
                continue;
            }
            if best.is_none_or(|(_, least)| far < least) {
                best = Some((node, far));
            }
        }
        best.map(|(node, _)| node)
    }

    /// How far the cutting is heard now.
    pub fn heard(&self, laser: &LaserTuning) -> f32 {
        laser.hear_near + (laser.hear_far - laser.hear_near) * self.noise
    }

    /// One step of every cutter at work, each with room for what it cuts.
    pub fn step(&mut self, cutters: &[Cutter], laser: &LaserTuning, events: &mut Vec<Event>) -> Vec<Cut> {
        self.beams.clear();
        let mut cuts = Vec::new();
        for cutter in cutters {
            let Some(target) = self.target(cutter, laser).map(|node| node.id) else {
                continue;
            };
            self.beams.push(Beam {
                by: cutter.by,
                node: target,
                from: cutter.nose,
            });
            let Some(node) = self.nodes.iter_mut().find(|node| node.id == target) else {
                continue;
            };
            node.cut += cutter.power;
            let mut loose = None;
            if node.cut >= laser.shard_steps.max(1) * 10 {
                node.cut = 0;
                node.left -= 1;
                loose = Some(node.ore);
                let at = node.heart();
                events.push(Event::Mined {
                    member: cutter.by,
                    node: node.id,
                    ore: node.ore,
                    left: node.left,
                    at: at.into(),
                });
            }
            cuts.push(Cut {
                by: cutter.by,
                at: node.heart(),
                loose,
            });
        }
        // As loud as the hardest cutter at work.
        let loud = (cutters.iter())
            .filter(|cutter| self.beams.iter().any(|beam| beam.by == cutter.by))
            .map(|cutter| cutter.power)
            .max();
        self.noise = match loud {
            Some(power) => (self.noise + laser.noise_rise * power as f32 / 10.0).min(1.0),
            None => (self.noise - laser.noise_fall).max(0.0),
        };
        cuts
    }

    /// The nodes' part of the scene: each stone and the shards it has left,
    /// none farther than `reach` from `eye` along the ground.
    pub fn draw(&self, d: &mut DrawList, eye: Vec3, reach: f32) {
        // Where each shard stands on its stone: off the middle, and leaning.
        const SHARD_AT: [(f32, f32, f32, f32); SHARDS as usize] = [
            (0.0, 0.0, 0.0, 1.25),
            (4.5, 1.0, 0.55, 0.95),
            (-3.5, 3.0, 0.6, 0.85),
            (-1.0, -4.5, 0.5, 0.9),
        ];
        for node in &self.nodes {
            let pos = node.pos();
            if (pos.x - eye.x).abs() > reach || (pos.y - eye.y).abs() > reach {
                continue;
            }
            let spot = &all_spots()[node.spot as usize];
            d.solid("ore_base", pos + vec3(0.0, 0.0, -1.0))
                .turn(spot.angle())
                .tag("node", node.id);
            for (x, y, lean, scale) in SHARD_AT.into_iter().take(node.left as usize) {
                let axis = unit(vec3(-y, x, 0.0));
                let turn = if lean > 0.0 && axis.length() > 0.5 {
                    Turn3::about(axis, lean)
                } else {
                    Turn3::NONE
                };
                d.solid(node.ore.shard(), pos + vec3(x, y, 3.5))
                    .scale(scale)
                    .orient(turn)
                    .no_shadow()
                    .tag("node", node.id);
            }
        }
    }

    /// The beams, each a thin block from its nose to the node it cuts, which
    /// flickers by the step.
    pub fn draw_beams(&self, d: &mut DrawList, tick: u32) {
        for beam in &self.beams {
            let Some(node) = self.nodes.iter().find(|node| node.id == beam.node) else {
                continue;
            };
            let along = node.heart() - beam.from;
            let (heading, tilt) = heading_tilt(along);
            let wide = if tick % 4 < 2 { 1.6 } else { 1.0 };
            d.block(
                beam.from + along * 0.5,
                vec3(along.length().max(1.0), wide, wide),
                BEAM,
            )
            .orient(pointing(heading, tilt))
            .no_shadow()
            .tag("beam", u32::from(beam.by));
        }
    }
}

/// The beam's color, the palette's brightest glow.
pub const BEAM: Color = Color::hex(0xb8_ff_f2);
