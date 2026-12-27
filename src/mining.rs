//! Mining: the ore that stands on the floor, the laser that cuts it, and the
//! noise the cutting makes.
//!
//! A node of ore is a stone with four shards. Whoever cuts, a sub's laser or a
//! diver's hand cutter, is a [`Cutter`]: it cuts one shard at a time from the
//! node it points at, within its reach. Two at one node cut it together. A torn
//! hull of the deep is cut so too, a plate at a time, each more than one piece.
//! What lies loose, a piece of ore or scrap, and the kelp, a diver takes by
//! hand and without a sound.
//!
//! What stands where is [`all_spots`], the same for everybody, so the state
//! holds only what somebody has touched. All of it grows again in time, where
//! nobody is near.
//!
//! Cutting is loud: while the laser cuts, the noise grows, and every creature
//! within the noise's reach starts to hunt. The noise falls when the laser
//! stops.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::Event;
use crate::seabed::{CASTS, Ore, Spot, Stands, all_spots, draw_spot, spots_near, spots_seen};
use crate::pieces;
use crate::water::{self, Hidden};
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
    /// The steps after which cut kelp has grown again, and after which ore
    /// has: where nobody is.
    pub kelp_back: u32,
    pub ore_back: u32,
}

/// One spot that gives something, and what is left of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Node {
    /// Which of the seabed's spots it stands at: its name everywhere.
    pub spot: u32,
    /// Its shards left, or 1 for a thing taken whole, and how far the next is
    /// cut, in tenths of a step of a sub's laser.
    pub left: u32,
    pub cut: u32,
    /// The step of play the last of it was taken at.
    pub gone: u32,
}

/// How much a spot has when nobody has touched it.
pub(crate) const fn most(stands: Stands) -> u32 {
    match stands {
        Stands::Node(_) | Stands::Hulk => SHARDS,
        Stands::Loose(_) | Stands::Kelp => 1,
        _ => 0,
    }
}

impl Node {
    /// What stands at a spot, untouched.
    pub fn whole(spot: u32) -> Node {
        Node {
            spot,
            left: most(all_spots()[spot as usize].stands),
            cut: 0,
            gone: 0,
        }
    }

    fn stands(&self) -> &'static Spot {
        &all_spots()[self.spot as usize]
    }

    /// Whether it is cut with a laser, and not taken by hand.
    pub fn is_cut(&self) -> bool {
        self.stands().stands.is_cut()
    }

    pub fn ore(&self) -> Ore {
        self.stands().stands.gives().unwrap_or(Ore::Scrap)
    }

    /// Where it stands, on the floor.
    pub fn pos(&self) -> Vec3 {
        self.stands().pos()
    }

    /// The middle of its shards, which the laser cuts at, or of the thing.
    pub fn heart(&self) -> Vec3 {
        self.pos() + vec3(0.0, 0.0, if self.is_cut() { 9.0 } else { 3.0 })
    }
}

/// The mining part of the state.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Mining {
    /// What has been touched, in the order of their spots.
    pub touched: Vec<Node>,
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
    /// The ore of a shard that came loose this step, and how many pieces it is.
    pub loose: Option<Ore>,
    pub pieces: u32,
}

impl Mining {
    /// What is left at a spot.
    pub fn at(&self, spot: u32) -> Node {
        match self.touched.binary_search_by_key(&spot, |node| node.spot) {
            Ok(at) => self.touched[at],
            Err(_) => Node::whole(spot),
        }
    }

    /// Put down what is left at a spot. One that is no spot of the sea, or
    /// gives nothing, is left out.
    pub fn put(&mut self, node: Node) {
        if all_spots().get(node.spot as usize).is_none_or(|spot| most(spot.stands) == 0) {
            return;
        }
        match self.touched.binary_search_by_key(&node.spot, |node| node.spot) {
            Ok(at) => self.touched[at] = node,
            Err(at) => self.touched.insert(at, node),
        }
    }

    /// Everything with something left no farther than `reach` from a place
    /// along x and along y.
    pub fn near(&self, at: Vec2, reach: f32) -> impl Iterator<Item = Node> {
        spots_near(at, reach)
            .filter(|(_, spot)| most(spot.stands) > 0)
            .map(|(id, _)| self.at(id))
            .filter(|node| node.left > 0)
    }

    /// The loose thing or the kelp a hand at `from` that faces `facing` would
    /// take: the nearest in reach.
    pub fn in_hand(&self, from: Vec3, facing: Vec3) -> Option<Node> {
        let far = |node: &Node| {
            // Kelp is taken anywhere along its stalk.
            let high = if node.ore() == Ore::Kelp { 40.0 } else { 0.0 };
            let foot = node.heart();
            let at = vec3(foot.x, foot.y, from.z.clamp(foot.z, foot.z + high));
            (at - from, (at - from).length())
        };
        self.near(from.ground(), HAND)
            .filter(|node| !node.is_cut())
            .filter(|node| {
                let (to, far) = far(node);
                far <= HAND && (far < 10.0 || unit(to).dot(facing) > 0.4)
            })
            .min_by(|a, b| far(a).1.total_cmp(&far(b).1).then(a.spot.cmp(&b.spot)))
    }

    /// Take what lies at a spot. `played` is the step of play. What it was,
    /// or None when it is gone.
    pub fn take(&mut self, spot: u32, played: u32) -> Option<Ore> {
        let node = self.at(spot);
        if node.left == 0 || node.is_cut() {
            return None;
        }
        self.put(Node { left: 0, gone: played, ..node });
        Some(node.ore())
    }

    /// What was taken long ago grows again, where none of `eyes` is near.
    pub fn regrow(&mut self, played: u32, eyes: &[Vec3], laser: &LaserTuning) {
        self.touched.retain(|node| {
            let wait = if node.ore() == Ore::Kelp { laser.kelp_back } else { laser.ore_back };
            node.left > 0
                || played.saturating_sub(node.gone) < wait
                || eyes.iter().any(|eye| (*eye - node.pos()).length() < UNSEEN * water::closes_in(-eye.z))
        });
    }

    /// The node a cutter would cut: the nearest with a shard left that is
    /// within its reach and that it faces.
    pub fn target(&self, cutter: &Cutter, laser: &LaserTuning) -> Option<Node> {
        let mut best: Option<(Node, f32)> = None;
        for node in self.near(cutter.nose.ground(), cutter.range).filter(Node::is_cut) {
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
    pub fn step(
        &mut self,
        cutters: &[Cutter],
        laser: &LaserTuning,
        played: u32,
        events: &mut Vec<Event>,
    ) -> Vec<Cut> {
        self.beams.clear();
        let mut cuts = Vec::new();
        for cutter in cutters {
            let Some(mut node) = self.target(cutter, laser) else {
                continue;
            };
            self.beams.push(Beam {
                by: cutter.by,
                node: node.spot,
                from: cutter.nose,
            });
            node.cut += cutter.power;
            let mut loose = None;
            if node.cut >= laser.shard_steps.max(1) * 10 {
                node.cut = 0;
                node.left -= 1;
                node.gone = played;
                loose = Some(node.ore());
                let at = node.heart();
                events.push(Event::Mined {
                    member: cutter.by,
                    node: node.spot,
                    ore: node.ore(),
                    left: node.left,
                    at: at.into(),
                });
            }
            self.put(node);
            cuts.push(Cut {
                by: cutter.by,
                at: node.heart(),
                loose,
                pieces: node.stands().stands.pieces(),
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
    pub fn draw(&self, d: &mut DrawList, eye: Vec3, reach: f32, tick: u32, hidden: Hidden) {
        // Where each shard stands on its stone: off the middle, and leaning.
        const SHARD_AT: [(f32, f32, f32, f32); SHARDS as usize] = [
            (0.0, 0.0, 0.0, 1.25),
            (4.5, 1.0, 0.55, 0.95),
            (-3.5, 3.0, 0.6, 0.85),
            (-1.0, -4.5, 0.5, 0.9),
        ];
        // And each plate of a torn hull against its ribs: the place, the lean, the size.
        const PLATE_AT: [(Vec3, f32, f32); SHARDS as usize] = [
            (vec3(-4.6, 5.6, 7.0), -0.1, 1.1),
            (vec3(5.8, 5.4, 6.0), -0.16, 1.0),
            (vec3(-15.2, 5.4, 4.0), -0.2, 1.0),
            (vec3(16.0, 6.8, 1.0), -0.42, 0.92),
        ];
        for (id, spot) in spots_seen(eye, reach, hidden).filter(|(_, spot)| spot.stands.gives().is_some()) {
            let node = self.at(id);
            if node.left == 0 {
                continue;
            }
            let pos = node.pos();
            if !node.is_cut() {
                draw_spot(d, id, spot, (eye, reach), (false, hidden.hulls), tick);
                continue;
            }
            let stone = spot.name();
            let off = (pos - eye).length();
            let solid = d.solid(stone, pos + vec3(0.0, 0.0, -1.0)).turn(spot.angle());
            let solid = if off > CASTS { solid.no_shadow() } else { solid };
            solid.tag("node", node.spot);
            if spot.stands == Stands::Hulk {
                let turn = Turn3::about_z(spot.angle());
                for (place, lean, scale) in PLATE_AT.into_iter().take(node.left as usize) {
                    d.solid("shard_hull", pos + turn.apply(place) - vec3(0.0, 0.0, 1.0))
                        .scale(scale)
                        .orient(turn * Turn3::about(vec3(1.0, 0.0, 0.0), lean))
                        .no_shadow()
                        .tag("node", node.spot);
                }
                continue;
            }
            for (x, y, lean, scale) in SHARD_AT.into_iter().take(node.left as usize) {
                let axis = unit(vec3(-y, x, 0.0));
                let turn = if lean > 0.0 && axis.length() > 0.5 {
                    Turn3::about(axis, lean)
                } else {
                    Turn3::NONE
                };
                pieces::solid(d, node.ore().shard(), pos + vec3(x, y, 3.5), water::shine(pos, eye, reach))
                    .scale(scale)
                    .orient(turn)
                    .no_shadow()
                    .tag("node", node.spot);
            }
        }
    }

    /// The beams, each a thin block from its nose to the node it cuts, which
    /// flickers by the step. `tip` is where a member's cutter is seen to be, if
    /// it is one in the hand.
    pub fn draw_beams(&self, d: &mut DrawList, eye: Vec3, reach: f32, tick: u32, tip: &dyn Fn(u8) -> Option<Vec3>, drill: &dyn Fn(u8) -> Option<Vec3>) {
        for beam in &self.beams {
            if let Some(point) = drill(beam.by) {
                draw_chips(d, point, Node::whole(beam.node).heart(), water::shine(point, eye, reach), tick, u32::from(beam.by));
                continue;
            }
            let from = tip(beam.by).unwrap_or(beam.from);
            let along = Node::whole(beam.node).heart() - from;
            let (heading, tilt) = heading_tilt(along);
            let wide = if tick % 4 < 2 { 1.6 } else { 1.0 };
            d.block(
                from + along * 0.5,
                vec3(along.length().max(1.0), wide, wide),
                BEAM,
            )
            .orient(pointing(heading, tilt))
            .shine(water::shine(from, eye, reach))
            .no_shadow()
            .tag("beam", u32::from(beam.by));
        }
    }
}

/// What flies from under a drill whose point is there: chips of the node, and sparks.
fn draw_chips(d: &mut DrawList, point: Vec3, heart: Vec3, shine: f32, tick: u32, id: u32) {
    const LASTS: u32 = 16;
    let back = unit(point - heart);
    for n in 0..9u32 {
        let age = (tick + n * 7) % LASTS;
        let thrown = (tick + n * 7) / LASTS * 31 + n * 17;
        let (sin, cos) = trig::sin_cos(thrown as f32 * 2.4);
        let share = age as f32 / LASTS as f32;
        let out = vec3(cos, sin, 0.35 + 0.5 * trig::sin(thrown as f32)) * (share * 7.0) + back * (share * 4.0);
        let side = (1.0 - share) * if n % 3 == 0 { 0.5 } else { 0.9 };
        let color = if n % 3 == 0 { BEAM } else { CHIP };
        let chip = d.block(point + out, vec3(side, side, side), color).turn(thrown as f32 + share * 6.0).no_shadow();
        if n % 3 == 0 { chip.shine(shine).tag("chip", id) } else { chip.tag("chip", id) };
    }
}

const CHIP: Color = Color::hex(0x7d_74_6c);

/// How far a hand reaches, and how far off a thing grows again unseen: past the
/// clearest water, for one at the surface.
const HAND: f32 = 19.0;
const UNSEEN: f32 = 1000.0;

/// The beam's color, the palette's brightest glow.
pub const BEAM: Color = Color::hex(0xb8_ff_f2);
