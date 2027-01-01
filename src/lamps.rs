//! The lights of a frame that light what is near them (the engine's A196): the
//! divers' and the crafts' lamps, and all that shines in the deep. Each is worked
//! from the state as it is drawn and in no state itself.
//!
//! A lamp shows by how dark it is where it burns ([`water::gloom`]): by day near
//! the surface it adds nothing, so the reef is drawn as with none. A scene shows
//! at most 32, the nearest: `Lamps::thinned` keeps fewer and fades the last of
//! them, so none goes out at once. An eye in rooms gets none, since light goes
//! through walls: the rooms keep the lift of [`water::DarkTuning`].

use std::f32::consts::TAU;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::base::parts::Part;
use crate::craft::{CraftKind, grampus};
use crate::giants;
use crate::hulls::Hull;
use crate::life::{Kind, Life};
use crate::mining::Mining;
use crate::seabed::{self, Ore, Stands};
use crate::sites;
use crate::supply::drops::Phase;
use crate::supply::gear::Slot;
use crate::supply::goods::Good;
use crate::water::{self, Cone, Side};
use crate::ways::{aside, facing, heading_tilt, pointing, smooth};
use crate::{World, arms, marlin, mining, rig, supply};

/// How far a light reaches, in units, and how strong it is, of 1.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Glow {
    pub reach: f32,
    pub strength: f32,
}

/// How a carried lamp stands and shines. It is held over its bearer and behind them,
/// not in the hand: from there its light meets the floor and a wall squarely enough
/// to show, and one with their face to a rock still has a pool on it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Beam {
    /// Of 1, and how far it lights, of the reach that what is worn has.
    pub strength: f32,
    pub reach: f32,
    /// The angles in degrees to which its cone is whole and at which it is gone.
    pub whole: f32,
    pub gone: f32,
    /// Units over the head or the hull and behind it, and the degrees it is tipped
    /// under the look.
    pub over: f32,
    pub back: f32,
    pub tip: f32,
}

/// The lamps' numbers. What a diver wears and a craft carries says how far its
/// own reaches.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LampTuning {
    /// The most a frame keeps, over how many units the last of them fade, and how
    /// much nearer than it is one that is carried counts, so that what grows goes
    /// first. What is soon over has [`PASSING`] places of its own.
    pub most: usize,
    pub fades: f32,
    pub first: f32,
    /// How strong lamps are at night near the surface, of what they are in the deep:
    /// the sand there is pale, and night is not as dark.
    pub night: f32,
    /// How strong flares and blasts are by day, of what they are in the dark.
    pub least: f32,
    /// The color of what is carried.
    pub warm: [u8; 3],
    /// A diver's hand lamp and arc lamp, the TENDER's floods, the PIKE's lamp and the
    /// GRAMPUS's bow lamps.
    pub hand: Beam,
    /// A headlamp, which a suit bay fits: from v0.9 on.
    #[serde(default = "head_since_v0_9")]
    pub head: Beam,
    pub arc_lamp: Beam,
    pub tender: Beam,
    pub pike: Beam,
    pub grampus: Beam,
    /// How near one another the places are that share their light, and how much
    /// strength one place takes whole.
    pub shared: f32,
    pub whole_at: f32,
    /// The large sub's lights along her sides and under her keel, the boat's over
    /// her deck, and a base's.
    pub sides: Glow,
    pub keel: Glow,
    pub deck: Glow,
    pub post: Glow,
    pub pool: Glow,
    pub window: Glow,
    /// What grows, stands and lives.
    pub lumen: Glow,
    pub nugget: Glow,
    pub crystal: Glow,
    pub stalk: Glow,
    pub weed: Glow,
    /// Each of the two lights of a tree of the trench ([`crate::giants`]).
    #[serde(default = "since_giants")]
    pub tree: Glow,
    #[serde(default = "glim")]
    pub glim: Glow,
    /// The flash on what is hit.
    #[serde(default = "hit")]
    pub hit: Glow,
    pub vent: Glow,
    pub small_vent: Glow,
    pub ember_rock: Glow,
    pub jelly: Glow,
    pub maw: Glow,
    pub cinder: Glow,
    pub warden: Glow,
    /// What burns, and is soon over.
    pub flare: Glow,
    pub blast: Glow,
    pub arc: Glow,
    pub spark: Glow,
    pub beam: Glow,
    pub weld: Glow,
    pub ember: Glow,
    pub beacon: Glow,
    pub rocket: Glow,
}

/// Today's lamps, for a shared world made before v0.4, whose tuning has none.
pub(crate) fn since_v0_4() -> LampTuning {
    crate::Tuning::default().lamps
}

fn head_since_v0_9() -> Beam {
    crate::Tuning::default().lamps.head
}

/// Today's light of a tree, for a world made before there were any.
fn since_giants() -> Glow {
    crate::Tuning::default().lamps.tree
}

/// What the tunings of older worlds do not have: the lantern coral.
fn hit() -> Glow {
    crate::Tuning::default().lamps.hit
}

fn glim() -> Glow {
    Glow { reach: 40.0, strength: 0.55 }
}

/// The colors of what shines, each as its solid has it with its nudge.
const PALE: Color = Color::hex(0xb8_ff_f2);
const WARM: Color = Color::hex(0xff_e0_a0);
const TEAL: Color = Color::hex(0x49_e0_d0);
const BLUE: Color = Color::hex(0x49_7c_e0);
const ROSE: Color = Color::hex(0xd8_86_ca);
const HOT: Color = Color::hex(0xf5_8f_55);
const FIRE: Color = Color::hex(0xff_c0_4d);
const FLARE: Color = Color::hex(0xff_7a_50);
const BLAST: Color = Color::hex(0xff_d2_7a);
const BUOY: Color = Color::hex(0xff_5a_3c);
const ROOMS: Color = Color::hex(0xea_ff_fa);

/// The places in a frame for what is soon over, so that a blast puts out no light
/// that stands. With the tuning's `most` they are at most the engine's 32.
pub const PASSING: usize = 4;

/// How many of the last places say where lamps fade out.
const LAST: usize = 8;

/// The steps a flare takes to burn up, and to burn out.
const FLARES: f32 = 20.0;
/// How high over the water the lamp of a small sub lights nothing in it any more.
const DRIES: f32 = 15.0;

/// The tilt in radians, up or down, at which a carried lamp points along the look
/// and no longer under it: on the level it is tipped to the floor.
const LEVEL: f32 = 0.8;

/// What a light is. Where lights share a place each is weakened by its own sort and
/// by those before it, and never by a later one: what comes in one step is late in
/// the list, so that nothing which stands jumps as it comes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sort {
    /// A lamp that shows someone the way, or a flare.
    Carried,
    /// What stands, grows and lives.
    Stands,
    /// A cutter's beam, a weld or a decoy: it comes at once, and then it lasts.
    Works,
    /// A blast, a spark or an ember: it comes at once and is soon over.
    Passing,
}

/// One light, before a frame's are thinned.
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub at: Vec3,
    pub reach: f32,
    pub color: Color,
    pub strength: f32,
    /// The way it points, for one that does not light all round, and its angles.
    pub cone: Option<(Vec3, f32, f32)>,
    pub sort: Sort,
    pub tag: (&'static str, u32),
}

/// What a frame gathers its lamps in.
struct Lamps {
    all: Vec<Lamp>,
    eye: Vec3,
    /// Where nothing more is drawn.
    full: f32,
    tick: u32,
    side: Option<Side>,
    night: f32,
    warm: Color,
    /// What the lights are that are being gathered.
    sort: Sort,
}

/// How far from an eye over the water a lamp under it still lights what is by it: less
/// than what is seen, or the blue hole's jellies would tell by day.
pub(crate) const FROM_ABOVE: f32 = 400.0;

impl Lamps {
    fn new(tuning: &LampTuning, eye: Vec3, full: f32, tick: u32, side: Option<Side>) -> Lamps {
        let [r, g, b] = tuning.warm;
        Lamps { all: Vec::new(), eye, full, tick, side, night: tuning.night, warm: Color::rgb(r, g, b), sort: Sort::Stands }
    }

    /// Those that show, each as strong as it is beside the others.
    fn done(mut self, camera: &Camera3, tuning: &LampTuning) -> Vec<Lamp> {
        self.share(tuning.shared, tuning.whole_at);
        self.thinned(camera, tuning)
    }

    fn dark(&self, at: Vec3) -> f32 {
        let (night, deep) = water::gloom(at, self.tick);
        deep.max(night * self.night)
    }

    /// A light all round, `share` of its glow, which goes out toward the murk's
    /// end with the thing that gives it.
    fn glow(&mut self, at: Vec3, color: Color, glow: Glow, share: f32, tag: (&'static str, u32)) {
        let share = share * self.dark(at);
        self.burn(at, color, glow, share, tag);
    }

    /// The same whatever the hour.
    fn burn(&mut self, at: Vec3, color: Color, glow: Glow, share: f32, tag: (&'static str, u32)) {
        let strength = glow.strength * share * water::shine(at, self.eye, self.full);
        self.all.push(Lamp { at, reach: glow.reach, color, strength, cone: None, sort: self.sort, tag });
    }

    /// A lamp that points `way`, `share` of its glow. The murk hides its pool and not
    /// its place, which may be far from the eye when the pool is near.
    fn cone(&mut self, at: Vec3, way: Vec3, glow: Glow, (whole, gone): (f32, f32), share: f32, tag: (&'static str, u32)) {
        let strength = glow.strength * share * self.dark(at);
        let cone = Some((way, whole.to_radians(), gone.to_radians()));
        self.all.push(Lamp { at, reach: glow.reach, color: self.warm, strength, cone, sort: Sort::Carried, tag });
    }

    /// A lamp carried at `at` by one who looks by a heading and a tilt, `share` of it.
    fn beam(&mut self, at: Vec3, (heading, tilt): (f32, f32), beam: &Beam, reach: f32, share: f32, tag: (&'static str, u32)) {
        let tip = beam.tip.to_radians() * (1.0 - smooth(tilt.abs() / LEVEL));
        let way = facing(heading, tilt + tip);
        let at = at - facing(heading, tilt) * beam.back + vec3(0.0, 0.0, beam.over);
        let glow = Glow { reach: reach * beam.reach, strength: beam.strength };
        self.cone(at, way, glow, (beam.whole, beam.gone), share, tag);
    }

    /// Lamps that light one place share what it can take before it burns out white:
    /// four divers at one ore are little brighter than one, and a crystal pales in a
    /// lamp. What weakens what is by its [`Sort`]. A cone's place is where it shines,
    /// `near` units ahead of it.
    fn share(&mut self, near: f32, whole: f32) {
        let place = |lamp: &Lamp| lamp.at + lamp.cone.map_or(Vec3::ZERO, |(way, ..)| way * near);
        self.all.retain(|lamp| lamp.strength > 0.0);
        let all: Vec<_> = self.all.iter().map(|lamp| (place(lamp), lamp.strength, lamp.sort)).collect();
        for (lamp, &(at, ..)) in self.all.iter_mut().zip(&all) {
            let sum: f32 = (all.iter())
                .filter(|(.., sort)| *sort <= lamp.sort)
                .map(|(other, strength, _)| strength * (1.0 - (*other - at).length() / near).max(0.0))
                .sum();
            lamp.strength *= (whole / sum.max(whole)).min(1.0);
        }
    }

    /// The crystals, the lit plants and the vents, and the lumen, which pales as it is
    /// cut: a shard of it takes `shard` tenths of a step.
    fn grown(&mut self, tuning: &LampTuning, mining: &Mining, shard: u32, hides: &dyn Fn(Vec3) -> bool, hulls: &[Hull]) {
        let eye = self.eye;
        for (id, spot) in seabed::spots_near(eye.ground(), self.full) {
            let (color, glow) = match spot.stands {
                Stands::Lit => (TEAL, tuning.crystal),
                Stands::Crystal if spot.name() == "crystal_blue" => (BLUE, tuning.crystal),
                Stands::Crystal => (ROSE, tuning.crystal),
                Stands::Lantern => (TEAL, tuning.stalk),
                Stands::Bulb | Stands::GlowCap => (PALE, tuning.stalk),
                Stands::GlowWeed => (PALE, tuning.weed),
                Stands::Glim => (WARM, tuning.glim),
                Stands::Vent => (HOT, tuning.vent),
                Stands::SmallVent => (HOT, tuning.small_vent),
                Stands::Ember => (HOT, tuning.ember_rock),
                Stands::Node(Ore::Lumen) | Stands::Loose(Ore::Lumen) => {
                    // In a site's field they stand so near that every third lamp is enough,
                    // and all of them would leave none of the frame's for what is round it.
                    let crowded = id % 3 != 0 && sites::at(spot.pos().ground()).is_some();
                    if crowded || hides(spot.pos()) {
                        continue;
                    }
                    let node = mining.at(id);
                    let left = (node.left as f32 - node.cut as f32 / shard.max(1) as f32).max(0.0);
                    let share = left / mining::most(spot.stands).max(1) as f32;
                    let glow = if node.is_cut() { tuning.lumen } else { tuning.nugget };
                    let at = node.heart() + vec3(0.0, 0.0, 3.0);
                    self.glow(at, TEAL, glow, share.min(1.0).sqrt(), ("node", id));
                    continue;
                }
                _ => continue,
            };
            if hides(spot.pos()) {
                continue;
            }
            if let Some((at, whole)) = seabed::light_of(id, spot, eye, hulls, self.tick) {
                self.glow(at, color, glow, whole, (spot.name(), id));
            }
        }
    }

    /// The trees of the trench, each by its foot and at its crown.
    fn giant(&mut self, tuning: &LampTuning) {
        for (id, at) in giants::lights_near(self.eye.ground(), self.full + tuning.tree.reach) {
            self.glow(at, TEAL, tuning.tree, 1.0, ("tree", id));
        }
    }

    /// The creatures that shine, and what they spit.
    fn living(&mut self, tuning: &LampTuning, life: &Life) {
        for creature in &life.creatures {
            let turn = pointing(creature.heading, creature.tilt);
            let on = |place: Vec3| creature.pos + turn.apply(place);
            let tag = (creature.kind.tag(), creature.id);
            match creature.kind {
                Kind::Glow => self.glow(creature.pos, TEAL, tuning.jelly, 1.0, tag),
                // At its lure: it is what a diver sees of it first.
                Kind::Maw => self.glow(on(vec3(23.0, 0.0, 16.0)), PALE, tuning.maw, 1.0, tag),
                Kind::Cinder | Kind::Emberwing => self.glow(on(vec3(14.0, 0.0, 5.0)), HOT, tuning.cinder, 1.0, tag),
                Kind::Squid => {
                    let flash = creature.grip.as_ref().map_or(0.0, |grip| grip.flash);
                    self.glow(on(vec3(-26.0, 0.0, 12.0)), TEAL, tuning.warden, 0.3 + 0.7 * flash, tag);
                }
                Kind::Warden => self.glow(on(vec3(44.0, 0.0, 8.0)), PALE, tuning.warden, 1.0, tag),
                _ => {}
            }
        }
        for bait in &life.baits {
            self.glow(bait.pos, TEAL, tuning.maw, 1.0, ("bait", bait.id));
        }
        self.sort = Sort::Passing;
        for ember in &life.embers {
            self.glow(ember.pos, HOT, tuning.ember, 1.0, ("ember", ember.id));
        }
        self.sort = Sort::Stands;
    }

    /// The `most` nearest of those that light anything in view, the last of them
    /// faded over `fades` units, so that one comes and goes at nothing. One that is
    /// out of view, or as good as out, ranks behind by that and is not left out at
    /// once, or those that fade would jump as it came. The few that are soon over
    /// are kept apart, or they would put out what stands for as long.
    fn thinned(self, camera: &Camera3, tuning: &LampTuning) -> Vec<Lamp> {
        let (mut stand, mut pass) = (Vec::new(), Vec::new());
        for lamp in self.all {
            let out = out_of_view(&lamp, camera);
            let off = (lamp.at - camera.from).length() - lamp.reach;
            if off >= self.full {
                continue;
            }
            let weak = (0.1 / lamp.strength - 1.0).max(0.0) * 60.0;
            let first = if lamp.sort == Sort::Carried { tuning.first } else { 0.0 };
            let ranks = if lamp.sort == Sort::Passing { &mut pass } else { &mut stand };
            ranks.push((off + out + weak - first, out, lamp));
        }
        let mut kept = Vec::new();
        // What is soon over comes and goes at once as it is, and embers fly in a
        // bunch: faded by one another none of them would shine.
        for (mut ranks, most, fades) in [(stand, tuning.most, true), (pass, PASSING, false)] {
            ranks.sort_by(|a, b| a.0.total_cmp(&b.0));
            // From the middle of the last few and not from the first left out: one that
            // comes at once, a creature that wakes, moves that only a little.
            let last = ranks.get((most + 1).saturating_sub(LAST)..=most).filter(|_| fades);
            let least = last.map(|last| last.iter().map(|(rank, ..)| rank).sum::<f32>() / last.len() as f32);
            ranks.truncate(most);
            for (rank, out, mut lamp) in ranks {
                lamp.strength *= least.map_or(1.0, |least| ((least - rank) / tuning.fades).clamp(0.0, 1.0));
                if out <= 0.0 && lamp.strength > 0.0 {
                    kept.push(lamp);
                }
            }
        }
        kept
    }
}

/// How far a lamp's ball is out of the cone round the view that holds its corners:
/// 0 for one that touches it.
fn out_of_view(lamp: &Lamp, camera: &Camera3) -> f32 {
    Cone::of(camera).map_or(0.0, |cone| (cone.off(lamp.at) - lamp.reach).max(0.0))
}

/// Puts lamps in the scene that is open.
fn put(d: &mut DrawList, lamps: &[Lamp]) {
    for lamp in lamps {
        let added = d.lamp(lamp.at, lamp.reach, lamp.color).strength(lamp.strength);
        let added = match lamp.cone {
            Some((way, whole, gone)) => added.cone(way, whole, gone),
            None => added,
        };
        added.tag(lamp.tag.0, lamp.tag.1);
    }
}

/// The lamps of the sea alone, for a picture of it with no player or craft in it:
/// what grows, the lumen, and what lives there.
pub fn of_the_sea(d: &mut DrawList, camera: &Camera3, full: f32, tick: u32, tuning: &LampTuning, mining: &Mining, life: &Life) {
    let mut lamps = Lamps::new(tuning, camera.from, full, tick, None);
    lamps.grown(tuning, mining, u32::MAX, &|_| false, &[]);
    lamps.giant(tuning);
    lamps.living(tuning, life);
    put(d, &lamps.done(camera, tuning));
}

impl World {
    /// Puts the lamps of a scene in it: those of what is drawn on `side` of the
    /// water, or of all for an eye under it, which has one scene. `own` is the member
    /// whose eye it is.
    pub(crate) fn light(&self, d: &mut DrawList, camera: &Camera3, side: Option<Side>, full: f32, own: Option<u8>) {
        put(d, &self.lamps(camera, side, full, own));
    }

    /// The lamps that a scene shows.
    pub fn lamps(&self, camera: &Camera3, side: Option<Side>, full: f32, own: Option<u8>) -> Vec<Lamp> {
        let (tuning, eye) = (&self.tuning.lamps, camera.from);
        // The dark of the scene asks the same: `water::Hidden::rooms`.
        if tuning.most == 0 || self.crafts.within(eye).is_some() {
            return Vec::new();
        }
        let mut lamps = Lamps::new(tuning, eye, full, self.tick, side);
        self.lamps_carried(&mut lamps, own);
        if side != Some(Side::Over) {
            // What a base stands over is not drawn, and neither is its light.
            let shard = self.tuning.laser.shard_steps * 10;
            lamps.grown(tuning, &self.mining, shard, &|at| self.crafts.hides(at), &self.crafts.hulls(self.tick));
            lamps.giant(tuning);
            lamps.living(tuning, &self.life);
            self.lamps_burning(&mut lamps);
            self.lamps_built(&mut lamps);
            self.lamps_works(&mut lamps);
        }
        if side != Some(Side::Under) {
            self.lamps_dropped(&mut lamps);
        }
        lamps.done(camera, tuning)
    }

    /// The divers' lamps and the crafts'.
    fn lamps_carried(&self, lamps: &mut Lamps, own: Option<u8>) {
        let (tuning, side) = (&self.tuning.lamps, lamps.side);
        for diver in self.crew.divers.iter().filter(|diver| diver.awake() && diver.lamp) {
            let member = diver.member;
            let reach = diver.kit.stats(&self.tuning.supply).lamp;
            // One ashore lights the sand, and the shallows too; one who swims, the
            // water alone.
            let over = if side == Some(Side::Over) { self.stands_ashore(member) } else { 1.0 };
            let worn = diver.kit.works(Good::Headlamp, &self.tuning.supply);
            if (reach <= 0.0 && !worn) || over <= 0.0 {
                continue;
            }
            let Some(mut held) = self.lamp_held(member, own == Some(member)) else { continue };
            held.share *= over;
            let mut beam = if diver.kit.worn.level(Slot::Lamp) > 1 { tuning.arc_lamp } else { tuning.hand };
            // From behind them it would light a friend's own back, and wash out the
            // paint that tells who they are.
            if own != Some(member) {
                beam.back = 0.0;
            }
            let head = held.head + aside(held.look.0) * 7.0;
            if reach > 0.0 {
                lamps.beam(head, held.look, &beam, reach, held.share, ("diver", u32::from(member)));
            }
            // A headlamp shines wide from over their brow, by itself or beside the other.
            if worn {
                let mut beam = tuning.head;
                if own != Some(member) {
                    beam.back = 0.0;
                }
                let reach = self.tuning.supply.rig.head_reach;
                lamps.beam(held.head, held.look, &beam, reach, held.share, ("headlamp", u32::from(member)));
            }
        }
        for craft in self.crafts.list.iter().filter(|craft| craft.lit() && (craft.docked.is_none() || self.crafts.hangs(craft))) {
            let reach = craft.stats(&self.tuning).lamp;
            let look = (craft.heading, craft.tilt);
            let pose = craft.pose(self.tick);
            match craft.kind {
                // Her two floods look over the bow and down, on the water and under it.
                CraftKind::Tender => {
                    let floods = pose.to_world(vec3(66.0, 0.0, 34.0));
                    lamps.beam(floods, (craft.heading, 0.0), &tuning.tender, reach, 1.0, ("boat", craft.id));
                    if side != Some(Side::Under) {
                        lamps.glow(pose.to_world(vec3(0.0, 0.0, 52.0)), PALE, tuning.deck, 1.0, ("boat", craft.id));
                        // And the davit's own, over the aft deck and what hangs by it.
                        lamps.glow(pose.to_world(vec3(-67.0, 18.0, 44.0)), PALE, tuning.deck, 1.0, ("davit", craft.id));
                    }
                }
                CraftKind::Jetski => {
                    // Her two lamps, as one.
                    let nose = pose.to_world(vec3(13.0, 0.0, 4.0));
                    lamps.beam(nose, (craft.heading, 0.12), &tuning.tender, reach, 1.0, ("jetski", craft.id));
                }
                // Her floods over the bow, and one over her aft deck and the winch.
                CraftKind::Marlin => {
                    let floods = pose.to_world(vec3(20.0, 0.0, 33.0));
                    lamps.beam(floods, (craft.heading, 0.12), &tuning.tender, reach, 1.0, ("marlin", craft.id));
                    if side != Some(Side::Under) {
                        lamps.glow(pose.to_world(vec3(-30.0, 0.0, 38.0)), PALE, tuning.deck, 1.0, ("marlin", craft.id));
                    }
                    // The one on the ball under her looks where its gunner does.
                    if let Some(rig) = craft.rig.as_ref().filter(|rig| rig.drop > 0.0) {
                        let (heading, tilt) = rig.guns[usize::from(marlin::BALL)].aim;
                        let ahead = pose.turn.apply(facing(heading, tilt));
                        let at = pose.to_world(marlin::ball_at(rig.drop)) + ahead * 9.0;
                        lamps.beam(at, heading_tilt(ahead), &tuning.pike, reach, rig.drop / marlin::BALL_DOWN, ("ball", craft.id));
                    }
                }
                // Over its decks and its drydock, and under it one for who swims there.
                CraftKind::Rig => {
                    let lit = if side == Some(Side::Under) { &[][..] } else { &rig::LAMPS[..] };
                    for at in lit {
                        lamps.glow(rig::AT + *at, PALE, tuning.deck, 1.0, ("rig", craft.id));
                    }
                    if side != Some(Side::Over) {
                        lamps.glow(rig::AT + rig::DOCK + vec3(0.0, 0.0, -14.0), PALE, tuning.deck, 1.0, ("dock", craft.id));
                    }
                }
                _ if side == Some(Side::Over) => {}
                CraftKind::Pike => {
                    // Out of the water, on the boat's crane, it lights nothing in it: it
                    // comes little by little as it is let down.
                    let share = (1.0 - craft.pos.z / DRIES).clamp(0.0, 1.0);
                    if share > 0.0 {
                        let at = pose.to_world(vec3(16.0, 0.0, -1.3));
                        lamps.beam(at, look, &tuning.pike, reach, share, ("sub", craft.id));
                    }
                }
                CraftKind::Walker => {
                    let at = pose.to_world(vec3(5.0, 0.0, 10.0));
                    lamps.beam(at, look, &tuning.pike, reach, 1.0, ("sub", craft.id));
                }
                CraftKind::Grampus => {
                    lamps.beam(pose.to_world(vec3(171.0, 0.0, -27.0)), look, &tuning.grampus, reach, 1.0, ("grampus", craft.id));
                    let down = vec3(0.0, 0.0, -1.0);
                    lamps.cone(pose.to_world(vec3(84.0, 0.0, -40.0)), down, tuning.keel, (30.0, 60.0), 1.0, ("grampus", craft.id));
                    for y in [-46.0, 46.0] {
                        lamps.glow(pose.to_world(vec3(55.0, y, 5.0)), PALE, tuning.sides, 1.0, ("grampus", craft.id));
                    }
                }
            }
        }
    }

    /// Flares, blasts, sparks, beams and welds: none is as weak by day as the lamps.
    fn lamps_burning(&self, lamps: &mut Lamps) {
        let (tuning, tick) = (&self.tuning.lamps, self.tick);
        let least = |lamps: &Lamps, at: Vec3| lamps.dark(at).max(tuning.least);
        lamps.sort = Sort::Carried;
        for flare in &self.supply.hands.flares {
            // Slower and less than the cube that burns: its pool is wide.
            let (beat, _) = trig::sin_cos((tick + flare.id * 7) as f32 * 0.21);
            let age = tick.wrapping_sub(flare.born);
            let left = self.tuning.supply.hands.flare.saturating_sub(age);
            let burns = (age.min(left) as f32 / FLARES).min(1.0);
            let share = least(lamps, flare.at) * burns * (0.95 + 0.05 * beat);
            lamps.burn(flare.at + vec3(0.0, 0.0, 3.0), FLARE, tuning.flare, share, ("flare", flare.id));
        }
        lamps.sort = Sort::Passing;
        for (id, blast) in self.arms.blasts.iter().enumerate() {
            let left = 1.0 - (tick.wrapping_sub(blast.born) as f32 / arms::BLAST_BURNS as f32).min(1.0);
            let glow = Glow { reach: tuning.blast.reach * (blast.reach / 80.0).clamp(0.4, 1.4), ..tuning.blast };
            lamps.burn(blast.pos, BLAST, glow, least(lamps, blast.pos) * left * left, ("blast", id as u32));
        }
        // What burns its way through the water lights it as it goes.
        for shot in self.arms.torpedoes.iter().filter(|shot| shot.shot != arms::Shot::Rivet) {
            lamps.glow(shot.pos, FLARE, tuning.spark, 1.0, ("shot", shot.id));
        }
        // A bolt gun fires four times a second: its sparks light nothing, or the
        // floor would flicker with it.
        for (id, flash) in self.supply.hands.flashes.iter().enumerate() {
            if matches!(flash.kind, Some(Good::RailSpear | Good::ShockLance)) {
                let left = 1.0 - (tick.wrapping_sub(flash.born) as f32 / crate::supply::hands::FLASH_STEPS as f32).min(1.0);
                lamps.glow(flash.to, PALE, tuning.spark, left, ("flash", id as u32));
            }
        }
        // A hit: a flash on the side of it that is seen.
        for hurt in self.hurts() {
            if let Some(one) = self.life.creatures.iter().find(|one| one.id == hurt.id) {
                let wide = self.tuning.life.breed(one.kind).radius;
                let to = crate::ways::unit(lamps.eye - one.pos);
                let glow = Glow { reach: tuning.hit.reach + wide * 2.0, ..tuning.hit };
                lamps.burn(one.pos + to * (wide + 9.0), PALE, glow, hurt.left(tick), ("hit", one.id));
            }
        }
        lamps.sort = Sort::Works;
        for beam in &self.mining.beams {
            let from = self.cutter_tip(beam.by).unwrap_or(beam.from);
            let heart = mining::Node::whole(beam.node).heart();
            let back = crate::ways::unit(from - heart) * 6.0;
            lamps.glow(heart + back, PALE, tuning.beam, 1.0, ("beam", u32::from(beam.by)));
        }
        for (member, at) in self.torches() {
            lamps.glow(at, PALE, tuning.weld, 1.0, ("weld", u32::from(member)));
        }
        for decoy in &self.crafts.decoys {
            lamps.glow(decoy.pos + vec3(0.0, 0.0, 7.6), PALE, tuning.beacon, 1.0, ("decoy", decoy.id));
        }
        lamps.sort = Sort::Passing;
        for craft in &self.crafts.list {
            if let Some(born) = craft.gear.arc {
                let left = 1.0 - (tick.wrapping_sub(born) as f32 / crate::craft::gear::ARC_STEPS as f32).min(1.0);
                for ball in [1, 3, 5] {
                    let at = craft.frame().to_world(vec3(grampus::BALLS[ball].0, 0.0, 0.0));
                    lamps.glow(at, PALE, tuning.arc, left, ("arc", ball as u32));
                }
            }
        }
        lamps.sort = Sort::Stands;
    }

    /// The bases as they are seen from outside.
    fn lamps_built(&self, lamps: &mut Lamps) {
        let tuning = &self.tuning.lamps;
        for base in self.crafts.bases.iter().filter(|base| !base.hull.dark()) {
            for piece in &base.pieces {
                let at = piece.foot();
                let (sin, cos) = trig::sin_cos(f32::from(piece.side % 4) * TAU / 4.0);
                let out = crate::base::plan::ROOM_HALF + 6.0;
                let (off, color, glow) = match piece.part {
                    Part::Lamp => (vec3(4.0, 0.0, 25.8), ROOMS, tuning.post),
                    Part::DockPool => (vec3(0.0, 0.0, -8.0), ROOMS, tuning.pool),
                    Part::Window => (vec3(out * cos, out * sin, 12.0), TEAL, tuning.window),
                    Part::Hatch => (vec3(out * cos, out * sin, 18.0), ROOMS, tuning.window),
                    _ => continue,
                };
                lamps.glow(base.frame.to_world(at + off), color, glow, 1.0, ("base", piece.id));
            }
        }
    }

    /// The lamps of what works on the seabed by itself, as it goes on and off.
    fn lamps_works(&self, lamps: &mut Lamps) {
        let tuning = &self.tuning.lamps;
        lamps.sort = Sort::Works;
        let works = &self.crafts.works;
        for drill in works.drills.iter().filter(|drill| self.drills_now(drill)) {
            let off = if drill.is_rig() { vec3(-15.0, 13.0, 37.0) } else { vec3(0.0, 0.0, 39.0) };
            let at = drill.at + Turn3::about_z(drill.heading).apply(off);
            lamps.glow(at, ROOMS, tuning.window, 1.0, ("works", drill.id));
        }
        for turret in works.turrets.iter().filter(|turret| turret.hp > 0 && turret.shots > 0) {
            lamps.glow(turret.at + vec3(0.0, 0.0, 22.0), TEAL, tuning.nugget, 1.0, ("works", turret.id));
        }
        lamps.sort = Sort::Stands;
    }

    /// What orbit sends: fire as it comes down and the buoy's lamp once it lies.
    fn lamps_dropped(&self, lamps: &mut Lamps) {
        let (tuning, tick) = (&self.tuning.lamps, self.tick);
        // A buoy's lamp is on for a quarter of a second in each: it swells and sinks here.
        let (beat, _) = trig::sin_cos((tick % 60) as f32 / 60.0 * TAU);
        let beat = 0.6 + 0.4 * beat;
        for drop in &self.supply.drops {
            let Some(at) = drop.pos(tick, &self.tuning.supply.drop) else { continue };
            let timing = &self.tuning.supply.drop;
            match (drop.phase(tick, timing), drop.vessel) {
                (Phase::Waiting, _) => {}
                // One on a cable keeps its own lamp, till it is at the foot.
                (Phase::Down, None) if drop.cable.is_some() => {
                    let left = (at.z - drop.cable.unwrap_or(0.0)) / 40.0;
                    lamps.glow(at + vec3(0.0, 0.0, 9.0), BUOY, tuning.beacon, beat * left.clamp(0.0, 1.0), ("pod", drop.id));
                }
                (Phase::Down, None) => {
                    let buoy = (at.ground() + vec2(14.0, 5.0)).at_height(at.z + 14.0);
                    lamps.glow(buoy, BUOY, tuning.beacon, beat, ("drop", drop.id));
                }
                // It lets go and climbs away, its rockets burning until they are gone.
                (Phase::Down, Some(_)) => {
                    let up = supply::show::climbed(drop, tick);
                    let share = 1.0 - (up / supply::show::CLIMBS).min(1.0);
                    lamps.glow(drop.at.at_height(up), FIRE, tuning.rocket, share, ("drop", drop.id));
                }
                // The fire goes out as the chute opens, and its own lamp is left.
                (Phase::Gliding, None) => {
                    let fire = 1.0 - supply::show::opened(drop, tick, timing).clamp(0.0, 1.0);
                    if fire > 0.0 {
                        lamps.glow(at, FIRE, tuning.rocket, fire, ("drop", drop.id));
                    }
                    let lamp = at + vec3(0.0, 0.0, 9.0);
                    lamps.glow(lamp, BUOY, tuning.beacon, (1.0 - fire) * beat, ("pod", drop.id));
                }
                (Phase::Falling | Phase::Gliding, _) => {
                    lamps.glow(at, FIRE, tuning.rocket, 1.0, ("drop", drop.id));
                }
            }
        }
        for riser in &self.supply.risers {
            if let Some((at, share)) = riser.pos(tick).zip(riser.lit(tick)) {
                lamps.glow(at + vec3(0.0, 0.0, 12.0), BUOY, tuning.beacon, beat * share, ("riser", riser.hull * 2 + u32::from(riser.hums)));
            }
        }
    }
}
