//! What a diver's hands are at, told from the state for the figure's sake: a
//! torch on a breach, a wheel, a console, a page. `motion.rs` eases the hands
//! to it and off it again, and `figure.rs` bends the arms so that they get
//! there. And what a torch gives off, and how a breach looks as it closes.
//!
//! All of it is only drawn. What welding does, and when, is in
//! `vessels/hands.rs` and `craft/hull.rs`, and nothing here is read there.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use engine::prelude::*;

use crate::craft::hull::Breach;
use crate::craft::station::{Post, Station};
use crate::craft::{Aboard, CraftKind, Does, grampus};
use crate::crew::{At, Diver, Prompt};
use crate::figure::{self, Grip, Tool};
use crate::vessels::hands::Page;
use crate::ways::{heading_tilt, mix, pointing, smooth, unit};
use crate::{MINE, USE, World, boat, jetski, marlin, water};

/// How fast a wheel comes round to where it is held, a share of the way a
/// step, and how far each wheel is turned at the most, in radians.
const STEERS: f32 = 0.1;
const TENDER_TURNS: f32 = 1.0;
const YOKE_TURNS: f32 = 0.75;
/// How far ahead of the feet at a post the console's keys are, how high, and
/// how far to each side the hands are on them.
const KEYS: Vec3 = vec3(5.0, 1.9, 8.1);
/// The steps from one key to the next.
const TAPS: u32 = 19;
/// Where a tablet is held, from the hips, and where the other hand taps it.
const TABLET: Vec3 = vec3(3.4, -1.9, 2.4);
const TAPPED: Vec3 = vec3(3.0, -0.5, 3.5);
/// Where the bars of a suit bay's rig are held, from the footplate's middle: ahead,
/// to each side and over it. `rig` in `scripts/art_rooms.py` stands them there.
pub const RIG_BARS: Vec3 = vec3(1.6, 5.2, 9.0);
/// How far the torch goes round the edge of a hole.
const EDGE: f32 = 1.3;

const HOT: Color = Color::hex(0xf4_ff_ff);
const FLAME: Color = Color::hex(0xb8_ff_f2);
const SPARK: Color = Color::hex(0xff_d2_7a);
const EMBER: Color = Color::hex(0xff_8a_3a);
const BEAD: Color = Color::hex(0x8a_94_a6);
const SPRAY: Color = Color::hex(0x9a_e6_f0);
const DARK: Color = Color::hex(0x10_14_1c);

/// What a diver's hands are at. A place is told as the diver's own is, in the
/// frame of what they are aboard, or in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Work {
    /// The welder on a hole, or on the hull of a wreck.
    Weld { at: Vec3 },
    /// A gun or the winch of a MARLIN, by where it turns, how it points, and how far
    /// behind that its two grips are, to a side and up.
    Gun { pivot: Vec3, aim: (f32, f32), grips: Vec3 },
    /// The boat's wheel, or the large sub's, or the jetski's bars.
    Wheel,
    Yoke,
    Bars,
    /// A console, from the feet of one who faces it, and whether its keys are
    /// tapped or its grips held.
    Console { feet: Vec3, faces: f32, taps: bool },
    /// A page on a tablet.
    Page,
    /// The cutter, held in both hands.
    Cut,
    /// The two bars of a suit bay's rig, from the feet of one who stands on it.
    Rig { feet: Vec3, faces: f32 },
}

impl Work {
    /// The way their body is held to it, in the frame of what they are aboard;
    /// None where it stays the way they look.
    pub fn faces(&self, pos: Vec3) -> Option<f32> {
        match *self {
            Work::Weld { at } => Some(trig::atan2(at.y - pos.y, at.x - pos.x)),
            Work::Gun { aim, .. } => Some(aim.0),
            Work::Wheel | Work::Yoke | Work::Bars => Some(0.0),
            Work::Console { faces, .. } | Work::Rig { faces, .. } => Some(faces),
            Work::Page | Work::Cut => None,
        }
    }

    /// Whether the hands may go on from this to `next` without letting go: not
    /// from one hole to another.
    pub fn goes_on_as(&self, next: &Work) -> bool {
        match (self, next) {
            (Work::Weld { at }, Work::Weld { at: to }) => (*to - *at).length() < 2.0,
            _ => std::mem::discriminant(self) == std::mem::discriminant(next),
        }
    }

    /// Whether it is nearly straight over one at `pos` or under them, where
    /// the way they face is all one.
    pub fn is_upright_of(&self, pos: Vec3) -> bool {
        matches!(*self, Work::Weld { at } if (at - pos).ground().length() < (at.z - pos.z).abs() * 0.5)
    }

    /// Whether each hand is put on a place, the right one first; and whether
    /// the left holds what the right one does.
    pub const fn hands(&self) -> ([bool; 2], bool) {
        match self {
            Work::Weld { .. } => ([true, false], true),
            Work::Gun { .. } | Work::Wheel | Work::Yoke | Work::Bars | Work::Console { .. } | Work::Page | Work::Rig { .. } => ([true, true], false),
            Work::Cut => ([false, false], true),
        }
    }

    /// How far down the head is bent to it, and the trunk, for one at a place
    /// with their head `high` over it.
    pub fn bends(&self, pos: Vec3, high: f32) -> (f32, f32) {
        match *self {
            Work::Weld { at } => {
                let way = at - pos - vec3(0.0, 0.0, high);
                let down = trig::atan2(-way.z, way.ground().length().max(3.0)).clamp(-0.6, 0.9);
                (down, 0.12 + down.max(0.0) * 0.35)
            }
            Work::Console { taps: true, .. } => (0.35, 0.2),
            Work::Console { taps: false, .. } => (-0.1, 0.2),
            Work::Yoke => (0.0, 0.06),
            Work::Page => (0.5, 0.0),
            Work::Rig { .. } => (-0.06, 0.0),
            Work::Gun { aim, .. } => (aim.1 * 0.5, 0.12),
            Work::Wheel | Work::Bars | Work::Cut => (0.0, 0.0),
        }
    }

    /// Where the hands are at a step, the right one first, in the frame `pos`
    /// is told in. A tablet is held from the hips, which are at `hips` over
    /// `pos`, by one turned `own`.
    pub fn grips(&self, (pos, own, hips): (Vec3, Turn3, f32), steer: Vec2, tick: u32) -> [Vec3; 2] {
        let sides = [1.0, -1.0];
        match *self {
            Work::Weld { at } => {
                // Round the edge of the hole, now and then back on itself.
                let round = trig::sin_cos(trig::sin(tick as f32 * 0.021) * 5.0);
                let way = (at - pos).ground();
                let (sin, cos) = trig::sin_cos(trig::atan2(way.y, way.x));
                let edge = vec3(-sin, cos, 0.0) * (round.1 * EDGE) + vec3(0.0, 0.0, round.0 * EDGE * 0.7);
                [at + edge; 2]
            }
            Work::Wheel => {
                let turn = Turn3::about(vec3(1.0, 0.0, 0.0), wheel(steer));
                sides.map(|side| boat::WHEEL + turn.apply(vec3(-0.3, side * 2.45, 0.9)))
            }
            Work::Yoke => {
                let (at, turn) = yoke(grampus::HELM_DESK, PI, steer);
                // The yoke faces its helmsman, so its right is their left.
                sides.map(|side| at + turn.apply(vec3(0.3, side * -2.3, 0.0)))
            }
            Work::Bars => jetski::grips(steer),
            Work::Gun { pivot, aim, grips } => {
                let turn = pointing(aim.0, aim.1);
                sides.map(|side| pivot + turn.apply(vec3(grips.x, side * grips.y, grips.z)))
            }
            Work::Console { feet, faces, taps } => {
                let turn = Turn3::about_z(faces);
                [0, 1].map(|hand| {
                    let side: f32 = sides[hand];
                    let (off, up) = if taps { tapping(tick, hand as u32) } else { (Vec2::ZERO, 0.0) };
                    feet + turn.apply(vec3(KEYS.x + off.x, side * KEYS.y + off.y, KEYS.z + up))
                })
            }
            Work::Page => {
                let (off, up) = tapping(tick, 0);
                let tapped = TAPPED + vec3(-up * 0.8, off.y * 0.7, off.x * 0.5);
                [tapped, TABLET].map(|at| pos + own.apply(at + vec3(0.0, 0.0, hips)))
            }
            Work::Cut => [Vec3::ZERO; 2],
            Work::Rig { feet, faces } => {
                let turn = Turn3::about_z(faces);
                sides.map(|side| feet + turn.apply(vec3(RIG_BARS.x, side * RIG_BARS.y, RIG_BARS.z)))
            }
        }
    }
}

/// How far the boat's wheel is turned under a hand. Its axis is ahead, and to
/// the right its top goes to the right.
fn wheel(steer: Vec2) -> f32 {
    -steer.x * TENDER_TURNS
}

/// How the boat's wheel lies under a hand that steers so.
pub fn boat_wheel(steer: Vec2) -> Turn3 {
    Turn3::about(vec3(1.0, 0.0, 0.0), wheel(steer))
}

/// Where the yoke of a helm's desk is that stands at `desk`, turned `heading`,
/// and how it lies, under a hand that steers so: it turns with the rudder, and
/// comes out to rise and goes in to dive.
pub fn yoke(desk: Vec3, heading: f32, steer: Vec2) -> (Vec3, Turn3) {
    let column = pointing(heading, -0.42);
    let at = desk + Turn3::about_z(heading).apply(vec3(4.6, 0.0, 9.4));
    // Its axis is to the helmsman.
    let turn = column * Turn3::about(vec3(1.0, 0.0, 0.0), steer.x * YOKE_TURNS);
    (at + column.apply(vec3(steer.y * 0.7, 0.0, 0.0)), turn)
}

/// A number from 0 to 1 that is as good as thrown, for show.
fn thrown(a: u32, b: u32) -> f32 {
    let mixed = (a.wrapping_mul(0x9e37_79b1) ^ b.wrapping_mul(0x85eb_ca6b)).wrapping_mul(0xc2b2_ae35);
    ((mixed ^ (mixed >> 15)) % 1024) as f32 / 1023.0
}

/// Where a hand that goes from key to key is at a step: how far off its place,
/// and how high over the keys.
fn tapping(tick: u32, hand: u32) -> (Vec2, f32) {
    let at = tick + hand * (TAPS / 2 + 1);
    let (beat, part) = (at / TAPS, (at % TAPS) as f32 / TAPS as f32);
    let key = |beat: u32| vec2(thrown(beat, hand) - 0.5, (thrown(beat, hand + 7) - 0.5) * 1.8);
    let gone = smooth(part * 1.5);
    let (from, to) = (key(beat), key(beat + 1));
    let up = 1.0 - (gone * 2.0 - 1.0).abs();
    (from + (to - from) * gone, up * 0.7)
}

/// How a helmsman holds what they steer by: to the right, and up.
pub(crate) fn steers(diver: &Diver) -> Vec2 {
    match diver.at {
        At::Helm { .. } => {
            let input = diver.moves();
            vec2(input.axis_x(), f32::from(i8::from(input.a) - i8::from(input.b)))
        }
        _ => Vec2::ZERO,
    }
}

/// One step on to where a wheel is held.
pub(crate) fn steered(was: Vec2, to: Vec2) -> Vec2 {
    let now = was + (to - was) * STEERS;
    if now.length() < 0.002 && to == Vec2::ZERO { Vec2::ZERO } else { now }
}

impl World {
    /// What a diver's hands are at.
    pub(crate) fn work(&self, diver: &Diver) -> Option<Work> {
        if diver.out > 0 {
            return None;
        }
        let aboard = diver.aboard().and_then(|id| self.crafts.aboard(id));
        let post = |post: Option<Post>| -> Option<Station> {
            let far = |station: &Station| (station.feet - diver.pos).length();
            aboard.as_ref()?.rooms(|_, stations, _| {
                let own = stations.iter().filter(|station| post.is_none_or(|post| station.post == post));
                own.min_by(|a, b| far(a).total_cmp(&far(b))).copied()
            })?
        };
        match diver.at {
            At::Helm { craft } => {
                return match self.crafts.get(craft)?.kind {
                    CraftKind::Tender => Some(Work::Wheel),
                    CraftKind::Grampus => Some(Work::Yoke),
                    CraftKind::Jetski => Some(Work::Bars),
                    CraftKind::Pike | CraftKind::Walker | CraftKind::Rig => None,
                    // Her throttles, to both sides of her desk.
                    CraftKind::Marlin => Some(Work::Console { feet: diver.pos, faces: 0.0, taps: false }),
                };
            }
            At::Mount { craft, mount } => {
                let rig = self.crafts.get(craft)?.rig.as_ref()?;
                let at = marlin::MOUNTS.get(usize::from(mount))?;
                let aim = rig.guns.get(usize::from(mount)).map_or((at.faces, 0.0), |gun| gun.aim);
                let pivot = if mount == marlin::BALL { marlin::ball_at(rig.drop) } else { at.pivot };
                return Some(Work::Gun { pivot, aim, grips: at.grips });
            }
            At::Guns { .. } => {
                let station = post(Some(Post::Guns))?;
                return Some(Work::Console { feet: diver.pos, faces: station.facing, taps: false });
            }
            At::Deck { .. } | At::Water | At::Ashore => {}
        }
        if let Some(open) = diver.panel {
            // From further off than its keys can be reached, on a tablet.
            // The boat and the rig have no rooms: a chart table is to the left of the way
            // each lies, and the console of the drydock looks out over it.
            if let Some(Aboard::Craft(craft)) = &aboard
                && let Some(station) = craft.station_near(diver.pos).filter(|station| (station.at - diver.pos).length() < 2.0)
                && station.does == (if open.page == Page::Chart { Does::Chart } else { Does::Refit })
            {
                let faces = if station.does == Does::Chart { -FRAC_PI_2 } else { 0.0 };
                return Some(Work::Console { feet: diver.pos, faces, taps: true });
            }
            let by = post(None).filter(|station| (station.feet - diver.pos).length() < 2.0);
            let keys = |station: Station| Work::Console { feet: diver.pos, faces: station.facing, taps: true };
            return Some(by.map_or(Work::Page, keys));
        }
        if self.at_the_rig(diver) {
            return Some(Work::Rig { feet: diver.pos, faces: diver.heading });
        }
        if diver.kit.screen.is_open() {
            return Some(Work::Page);
        }
        if diver.build.is_some() {
            return None;
        }
        // What `use` would do is much to ask, and only one who holds it does it.
        if diver.holds(USE) {
            match self.prompt(diver.member) {
                Some(Prompt::Weld { breach, .. }) => {
                    let at = aboard.as_ref()?.rooms(|deck, _, hull| {
                        let breach = hull.breaches.iter().find(|held| held.id == breach)?;
                        let room = &deck.rooms[usize::from(breach.room)];
                        Some(breach.at + vec3(0.0, inward(breach, room.y) * 0.9, 0.0))
                    })??;
                    return Some(Work::Weld { at });
                }
                Some(Prompt::Patch { craft }) => {
                    let craft = self.crafts.get(craft)?;
                    let own = craft.frame().to_local(diver.pos);
                    let on = own - grampus::outward(own) * grampus::out_of(own);
                    return Some(Work::Weld { at: craft.frame().to_world(on) });
                }
                _ => {}
            }
        }
        let cuts = diver.at == At::Water && diver.holds(MINE) && diver.kit.strike_wait == 0;
        cuts.then_some(Work::Cut)
    }

    /// How the wheel of a craft is held now, eased. For the frame alone.
    pub(crate) fn wheel_of(&self, craft: u32) -> Vec2 {
        let mut held = Vec2::ZERO;
        self.motions.show(&mut held, |motions, held| *held = motions.wheel(craft));
        held
    }

    /// Every torch that is at work, with what it gives off, but one in a room
    /// that member `own`, whose eye it is, does not see into.
    pub(crate) fn draw_welds(&self, d: &mut DrawList, eye: Vec3, reach: f32, own: Option<u8>) {
        let within = self.crafts.within(eye);
        for diver in self.crew.divers.iter().filter(|diver| diver.here()) {
            let hull = self.figure_aboard(diver.member);
            let rooms = hull.and_then(|id| self.crafts.aboard(id)).filter(|aboard| aboard.roomy());
            let roomy = rooms.is_some();
            if roomy != within.is_some() || (roomy && within != hull) {
                continue;
            }
            let shows = |rooms: &Aboard| self.rooms_show(rooms, eye, self.figure_feet(diver.member));
            if Some(diver.member) != own && !rooms.as_ref().is_none_or(shows) {
                continue;
            }
            let Some((feet, tip, to)) = self.torch(diver.member) else { continue };
            let shine = if roomy { 1.0 } else { water::shine(tip, eye, reach) };
            let floor = if roomy { feet.z } else { f32::NEG_INFINITY };
            draw_arc(d, tip, to, floor, self.tick, shine, u32::from(diver.member));
        }
    }

    /// Where a member at a weld stands, the tip of their torch and where it burns.
    fn torch(&self, member: u8) -> Option<(Vec3, Vec3, Vec3)> {
        let (at, turn, stance) = self.figure(member);
        let Grip { at: to, share, tip } = stance.grips[0];
        if !tip || share < 0.75 || stance.tool != Some(Tool::Welder) {
            return None;
        }
        let tip = figure::tool_tip(at, turn, &stance)?;
        Some((at, tip, at + turn.apply(to)))
    }

    /// The torches at work in the water, by member, and the place of their light:
    /// a little off what they weld.
    pub(crate) fn torches(&self) -> Vec<(u8, Vec3)> {
        (self.crew.divers.iter().filter(|diver| diver.here() && diver.at == At::Water))
            .filter_map(|diver| {
                let (_, tip, to) = self.torch(diver.member)?;
                Some((diver.member, to + crate::ways::unit(tip - to) * 3.0))
            })
            .collect()
    }
}

/// The way into the room from a breach in one of its long walls: 1 or -1 of y.
fn inward(breach: &Breach, (low, high): (f32, f32)) -> f32 {
    if breach.at.y > (low + high) / 2.0 { -1.0 } else { 1.0 }
}

/// A torch's flame from its tip to where it burns, the light there, and the
/// sparks that fall from it.
fn draw_arc(d: &mut DrawList, tip: Vec3, to: Vec3, floor: f32, tick: u32, shine: f32, id: u32) {
    let flicker = thrown(tick / 2, id);
    let way = to - tip;
    if way.length() > 0.3 {
        let (heading, tilt) = heading_tilt(way);
        let wide = mix(0.3, 0.55, flicker);
        d.block(tip + way * 0.5, vec3(way.length(), wide, wide), FLAME)
            .orient(pointing(heading, tilt))
            .shine(shine)
            .no_shadow()
            .tag("weld", id);
    }
    let size = mix(0.9, 1.7, flicker);
    for (size, color, turn) in [(size, HOT, 0.0), (size * 0.8, FLAME, 0.8)] {
        d.block(to, vec3(size, size, size), color)
            .turn(turn + flicker * 3.0)
            .shine(shine)
            .no_shadow()
            .tag("weld", id);
    }
    // They fly back from what burns, and fall.
    let back = unit(vec3(-way.x, -way.y, 0.0));
    for spark in 0..12u32 {
        const LASTS: u32 = 26;
        let at = tick + spark * 11;
        let (round, age) = (at / LASTS, (at % LASTS) as f32 / 60.0);
        let throw = |k: u32| thrown(round * 16 + spark, id * 8 + k);
        let (sin, cos) = trig::sin_cos((throw(0) - 0.5) * PI);
        let out = vec3(back.x * cos - back.y * sin, back.x * sin + back.y * cos, 0.0) * mix(6.0, 26.0, throw(1));
        let place = to + out * age + vec3(0.0, 0.0, mix(-4.0, 22.0, throw(2)) * age - 70.0 * age * age);
        if place.z < floor + 0.2 {
            continue;
        }
        let left = 1.0 - (at % LASTS) as f32 / LASTS as f32;
        let size = mix(0.2, 0.5, left);
        d.block(place, vec3(size, size, size), if left > 0.5 { SPARK } else { EMBER })
            .turn(throw(3) * FRAC_PI_2)
            .shine(shine)
            .no_shadow()
            .tag("spark", id);
    }
}

/// The breaches of a hull whose rooms the eye is in: water that comes in
/// through a wall, and less of it the more of the hole is welded.
pub(crate) fn draw_breaches(d: &mut DrawList, aboard: &Aboard, tick: u32, weld: u32) {
    let pose = aboard.pose(0);
    let _ = aboard.rooms(|deck, _, hull| {
        for breach in &hull.breaches {
            let room = &deck.rooms[usize::from(breach.room)];
            let inward = inward(breach, room.y);
            let done = (breach.welded as f32 / weld.max(1) as f32).clamp(0.0, 1.0);
            for drop in 0..10u32 {
                if drop as f32 >= 10.0 - done * 8.0 {
                    break;
                }
                let age = (tick * 3 + drop * 13 + breach.id * 7) % 60;
                let t = age as f32 / 60.0;
                let along = ((drop * 29 % 11) as f32 - 5.0) * 0.5 * t;
                let at = breach.at + vec3(along, inward * (1.0 + 11.0 * t), 2.0 * t - 14.0 * t * t);
                if at.z > room.floor {
                    d.block(pose.to_world(at), vec3(1.4, 1.4, 1.4) * ((1.2 - 0.5 * t) * (1.0 - done * 0.5)), SPRAY)
                        .turn(age as f32)
                        .no_shadow()
                        .tag("breach", breach.id);
                }
            }
            let mut block = |off: Vec3, size: Vec3, color: Color, shine: f32| {
                d.block(pose.to_world(breach.at + vec3(off.x, off.y * inward, off.z)), size, color)
                    .turn(aboard.heading())
                    .shine(shine)
                    .no_shadow()
                    .tag("breach", breach.id);
            };
            let open = 1.0 - done * 0.8;
            block(vec3(0.0, 0.4, 0.0), vec3(4.0 * open, 0.8, 3.0 * open), DARK, 0.0);
            // The seam round it, bead by bead, the last of them still hot.
            let beads = done * BEADS as f32;
            for bead in 0..beads.ceil() as u32 {
                let (sin, cos) = trig::sin_cos(bead as f32 / BEADS as f32 * TAU);
                let hot = beads - (bead as f32) < 3.0;
                let off = vec3(cos * 2.1 * (1.0 - done * 0.3), 0.6, sin * 1.6 * (1.0 - done * 0.3));
                block(off, vec3(0.8, 0.6, 0.8), if hot { EMBER } else { BEAD }, if hot { 1.0 } else { 0.0 });
            }
        }
    });
}

/// The beads of a seam.
const BEADS: u32 = 14;

/// How far off the middle of a breach the self-repair's crawler goes round it.
const ROUND: f32 = 4.6;

/// The crawler of the large sub's self-repair on the wall by the breach it welds: it goes
/// round it with its torch to the seam as the weld goes on.
pub(crate) fn draw_mender(d: &mut DrawList, aboard: &Aboard, breach: &Breach, tick: u32, weld: u32) {
    let pose = aboard.pose(0);
    let _ = aboard.rooms(|deck, _, _| {
        let room = &deck.rooms[usize::from(breach.room)];
        let inward = inward(breach, room.y);
        let (sin, cos) = trig::sin_cos(breach.welded as f32 / weld.max(1) as f32 * TAU);
        // No lower than the floor, for a breach may be by it.
        let up = (sin * ROUND).max(room.floor + 1.6 - breach.at.z);
        let at = breach.at + vec3(cos * ROUND, 0.0, up);
        let mut block = |off: Vec3, size: Vec3, color: Color, shine: f32| {
            d.block(pose.to_world(at + vec3(off.x, off.y * inward, off.z)), size, color)
                .turn(aboard.heading())
                .shine(shine)
                .no_shadow()
                .tag("mender", breach.id);
        };
        for side in [-1.0, 1.0] {
            block(vec3(side * 1.3, 0.6, 0.0), vec3(0.8, 1.1, 3.2), DARK, 0.0);
        }
        block(vec3(0.0, 1.1, 0.0), vec3(2.2, 1.4, 2.6), CRAWLER, 0.0);
        let blinks = tick % 40 < 20;
        block(vec3(0.0, 1.9, 0.7), vec3(0.7, 0.4, 0.7), if blinks { HOT } else { EMBER }, 1.0);
        // From its nose to the seam.
        let to = vec3(-cos * 2.1, 0.7 * inward, breach.at.z + sin * 1.6 - at.z);
        let tip = vec3(-cos * 1.6, 1.2 * inward, (breach.at.z - at.z) * 0.35);
        let floor = pose.to_world(vec3(at.x, at.y, room.floor)).z;
        let to = vec3(to.x - cos * (ROUND - 4.2), to.y, to.z);
        draw_arc(d, pose.to_world(at + tip), pose.to_world(at + to), floor, tick, 1.0, breach.id);
    });
}

/// The crawler's paint.
const CRAWLER: Color = Color::hex(0xf0_b0_38);
