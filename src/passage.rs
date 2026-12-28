//! How one is seen to go through a hatch, which the game does in a step: a
//! base's door in a wall, the pool in the GRAMPUS's dive room, under her hull, or
//! the ladder in her command room to the hatch in her back. It is only drawn, as `motion.rs` is, and told from the state alone.
//!
//! A way through has two parts with the wall between them: the way in the
//! water, to or from the hatch's mouth, and the way in the rooms. An eye is
//! always on one side of the wall and sees one of them. Whoever goes through
//! sees both, with a moment in the dark as they pass the wall.

use engine::prelude::*;

use crate::World;
use crate::base::parts::Part;
use crate::base::plan::{self, ROOM_HALF};
use crate::craft::{Aboard, Craft, CraftKind, Pose, grampus};
use crate::haul::Way;
use crate::crew::{At, MEMBERS};
use crate::motion::Side;
use crate::{shore, sub};
use crate::ways::{between, mix, smooth, unit};

/// How far one swims in a step to a hatch's mouth, and the fewest and the most
/// steps it takes; the steps from where one stood in the rooms to a door, and
/// to the pool and down into it, and to a ladder and up it into the hatch; how far one
/// swims in a step from the mouth out to where the diver is, and the fewest and the
/// most steps it takes; and those after which the doors are shut again.
const SWIMS: f32 = 1.5;
const SWIMS_IN: (u32, u32) = (14, 26);
const WALKS_OUT: u32 = 12;
const DROPS_OUT: u32 = 18;
const CLIMBS_OUT: u32 = 24;
const COMES_OUT: f32 = 1.15;
const SWIMS_OUT: (u32, u32) = (16, 46);
/// The fewest from the hatch in her back, where their eye comes out from under it.
const RISES_OUT: u32 = 52;
const SHUTS: u32 = 20;
/// The steps a door takes to open, and before and after the wall that it is
/// dark.
const OPENS: f32 = 6.0;
const DARK: f32 = 5.0;
/// How far from a hatch's mouth one in the water may be who goes in by it.
const NEAR: f32 = 48.0;
/// How far before the mouth one comes straight at it.
const STRAIGHT: f32 = 12.0;
/// How high the feet are over the floor of one who is in the hatch over the ladder, and
/// the share of the steps out by it that they take to the ladder.
const IN_THE_LID: f32 = 15.0;
const TO_THE_LADDER: f32 = 0.3;
/// How high over the straight way one goes who jumps off her back, for all of her
/// half breadth.
const HOPS: f32 = 11.0;
/// The most of its way a door goes in a step.
const DOOR: f32 = 0.24;
/// How many hatches near one are kept.
pub(crate) const GATES: usize = 3;

/// The hatch by one who is in the water or in rooms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Gate {
    /// The craft or the base it is a hatch of, where that is, and the number of
    /// the hatch's piece: 0 for the GRAMPUS, whose hatches have no doors that slide.
    pub hull: u32,
    pub pose: Pose,
    pub piece: u32,
    /// Where the middle of one in its mouth is, seen from the water, and the
    /// way out from there, in the hull's frame.
    mouth: Vec3,
    out: Vec3,
}

impl Gate {
    /// The hatch in the GRAMPUS's back, for one who came out by it to a place in the
    /// world: itself, unless that is right by another.
    pub fn over_her(self, at: Vec3) -> Gate {
        if self.pose.to_local(at).z < 8.0 {
            return self;
        }
        Gate { mouth: grampus::TOP_MOUTH, out: vec3(0.0, 0.0, 1.0), ..self }
    }
}

/// A way through a hatch: into the rooms or out of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pass {
    pub gate: Gate,
    pub leaves: bool,
    /// The steps since, and where in the hull's frame they were then: their
    /// middle in the water, their feet in the rooms.
    pub step: u32,
    pub from: Vec3,
    /// The step at which they are in the wall, and the steps from there out to where the
    /// diver is.
    pub wall: u32,
    comes: u32,
    /// The way in the rooms from where one comes to stand to the hatch.
    pub side: Side,
    /// How far the way they look was turned as they came in, which the game
    /// does at once.
    pub turned: (f32, f32),
    /// Whether they have turned back: what is left is the doors.
    pub off: bool,
}

impl Pass {
    pub fn new(gate: Gate, leaves: bool, from: Vec3, side: Side, turned: (f32, f32)) -> Pass {
        let wall = match (leaves, side.way) {
            (true, Way::Rail { .. }) => DROPS_OUT,
            (true, Way::Shaft { .. }) => CLIMBS_OUT,
            (true, _) => WALKS_OUT,
            (false, _) => (((from - gate.mouth).length() / SWIMS) as u32).clamp(SWIMS_IN.0, SWIMS_IN.1),
        };
        Pass { gate, leaves, step: 0, from, wall, comes: SWIMS_OUT.0, side, turned, off: false }
    }

    /// It with as many steps from the mouth out as the way to a place in the world asks.
    pub fn out_to(mut self, at: Vec3) -> Pass {
        let far = (self.gate.pose.to_local(at) - self.gate.mouth).length();
        // Their eye comes out after them and draws back: slower from under it.
        let least = if self.gate.out.z > 0.0 { RISES_OUT } else { SWIMS_OUT.0 };
        self.comes = ((far / COMES_OUT) as u32).clamp(least, SWIMS_OUT.1.max(least));
        self
    }

    /// How far one who comes out is from a place in the world they come to, with that
    /// share of the way left: straight from the mouth, but over the edge of her back.
    pub fn behind(&self, at: Vec3, left: f32) -> Vec3 {
        let way = self.mouth() - at;
        let aside = if self.gate.out.z > 0.0 { ((way.ground().length() - 10.0) / grampus::HALF).clamp(0.0, 1.0) } else { 0.0 };
        way * left + vec3(0.0, 0.0, HOPS * aside * 4.0 * left * (1.0 - left))
    }

    /// How far the eye of one who swims in has turned to look after them, 0 to 1.
    pub fn looks_after(&self) -> f32 {
        smooth(self.step as f32 / self.wall as f32)
    }

    /// Whether they are on their first side of it still.
    pub fn before(&self) -> bool {
        !self.off && self.step < self.wall
    }

    pub fn over(&self) -> bool {
        self.step > self.wall + SHUTS.max(self.comes)
    }

    /// Let go of the figure; the doors shut by themselves.
    pub fn leave_off(&mut self) {
        self.off = true;
        self.step = self.step.max(self.wall);
    }

    /// Where the middle of one is who swims to the mouth, in the hull's frame.
    pub fn swims_to(&self) -> Vec3 {
        let part = self.step as f32 / self.wall as f32;
        // Slowly off, and still going as they are in it.
        let part = mix(smooth(part), part, part);
        let (mouth, ahead) = (self.gate.mouth, self.gate.mouth + self.gate.out * STRAIGHT);
        between(between(self.from, ahead, part), between(ahead, mouth, part), part)
    }

    /// The share of the way from the mouth to the diver that is left for one
    /// who has come out of it, or None when they are there.
    pub fn swims_out(&self) -> Option<f32> {
        let part = (self.step - self.wall) as f32 / self.comes as f32;
        (!self.off && part < 1.0).then(|| 1.0 - smooth(part))
    }

    /// Where the feet of one are who goes to the hatch in the rooms.
    pub fn walks_to(&self) -> Vec3 {
        let part = self.step as f32 / self.wall as f32;
        match self.side.way {
            // To the pool's edge, and down into it feet first.
            Way::Rail { out, .. } => {
                let edge = self.side.to + self.side.out * (out - 1.0);
                let walks = 0.45;
                if part < walks {
                    return between(self.from, edge, part / walks);
                }
                let part = (part - walks) / (1.0 - walks);
                let hop = 7.0 * part * (1.0 - part);
                edge + self.side.out * (6.0 * smooth(part * 1.4)) + vec3(0.0, 0.0, hop - 15.0 * part * part)
            }
            // To the ladder's foot, and up it.
            Way::Shaft { high } => match self.climbs() {
                Some(up) => self.side.to + vec3(0.0, 0.0, up.min(high)),
                None => between(self.from, self.side.to, part / TO_THE_LADDER),
            },
            _ => between(self.from, self.side.place(0.0), part),
        }
    }

    /// How high on the ladder to a hatch over it one is who goes out by it.
    pub fn climbs(&self) -> Option<f32> {
        let Way::Shaft { high } = self.side.way else { return None };
        let up = (self.step as f32 / self.wall as f32 - TO_THE_LADDER) / (1.0 - TO_THE_LADDER);
        (self.leaves && up > 0.0).then(|| high * up.min(1.0))
    }

    /// How far a place in the world is out from the mouth, and the way out.
    pub fn out_of(&self, at: Vec3) -> (f32, Vec3) {
        let pose = self.gate.pose;
        ((pose.to_local(at) - self.gate.mouth).dot(self.gate.out), pose.turn.apply(self.gate.out))
    }

    /// How far one who comes out, with that share of the way left, is still kept from being
    /// seen from in the hatch. Beside her their eye is let down little by little.
    pub fn kept_out(&self, left: f32) -> f32 {
        if self.gate.out.z > 0.0 { smooth(left * 1.15) } else { (left * 4.0).min(1.0) }
    }

    /// Where the mouth is in the world.
    pub fn mouth(&self) -> Vec3 {
        self.gate.pose.to_world(self.gate.mouth)
    }

    /// Whether another hatch is another way through this one's hull.
    pub fn elsewhere(&self, gate: &Gate) -> bool {
        (gate.mouth - self.gate.mouth).length() > 1.0
    }

    /// How far open the outer and the inner door are to be, 0 to 1.
    fn doors(&self) -> (f32, f32) {
        if self.off {
            return (0.0, 0.0);
        }
        let (step, wall) = (self.step as f32, self.wall as f32);
        // The one they go to opens before them and shuts behind them, and then
        // the other does.
        let first = if step <= wall { smooth(step / OPENS) } else { 1.0 - smooth((step - wall) / OPENS) };
        let second = smooth((step - wall + 4.0) / 4.0).min(1.0 - smooth((step - wall - 11.0) / OPENS));
        if self.leaves { (second, first) } else { (first, second) }
    }

    /// How dark it is for them, 0 to 1.
    pub fn dark(&self) -> f32 {
        if self.off {
            return 0.0;
        }
        smooth(1.3 - (self.step as f32 - self.wall as f32).abs() / DARK)
    }

    /// How far the way they are seen to look is still from the way they do: it
    /// turns in the dark, and never swings their eye through a hull.
    pub fn askew(&self) -> (f32, f32) {
        if self.before() { self.turned } else { (0.0, 0.0) }
    }
}

/// The doors of a base's hatch as they are now: the number of its piece, and
/// how far open the outer and the inner one are, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Doors {
    piece: u32,
    open: (f32, f32),
}

impl Doors {
    /// A step on for whoever is on a way through, or was: they slide, however
    /// often one turns back. None once both are shut.
    pub fn step(now: Option<Doors>, pass: Option<&Pass>) -> Option<Doors> {
        let was = now.filter(|now| pass.is_none_or(|pass| pass.gate.piece == now.piece));
        let (piece, open) = match (was, pass) {
            (Some(was), _) => (was.piece, was.open),
            (None, pass) => (pass?.gate.piece, (0.0, 0.0)),
        };
        let to = pass.map_or((0.0, 0.0), Pass::doors);
        let slid = |from: f32, to: f32| from + (to - from).clamp(-DOOR, DOOR);
        let open = (slid(open.0, to.0), slid(open.1, to.1));
        (pass.is_some() || open != (0.0, 0.0)).then_some(Doors { piece, open })
    }
}

/// How far back from each member's head the eye behind them is drawn, as a share
/// of the way: at once nearer, where something is in the way, and by little
/// and little out again. It is only kept where something often is: by a hatch, on a
/// deck, by the cay and for one in a sub.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Eyes {
    drawn: [f32; MEMBERS],
    /// How far the floor lifts the eye of one in a sub, [`sub::lift`].
    lifts: [Option<f32>; MEMBERS],
    /// The share of the way back that the eye of one the giant squid has is, so that it
    /// sees them and it.
    held: [f32; MEMBERS],
}

/// The share of the way an eye goes in a step to where it sees one who is held.
const HELD: f32 = 0.05;

/// The share of the way an eye goes back in a step.
const DRAWS: f32 = 0.07;
/// The same towards them, for a trunk between.
const NEARS: f32 = 0.07;
/// And both behind a sub, which goes by one rock after another: slow, so that the eye
/// does not swing to and fro between them.
const SUB_DRAWS: f32 = 0.025;
const SUB_NEARS: f32 = 0.04;

impl Default for Eyes {
    fn default() -> Eyes {
        Eyes { drawn: [1.0; MEMBERS], lifts: [None; MEMBERS], held: [0.0; MEMBERS] }
    }
}

impl Eyes {
    /// One step on: `lift` is how far the floor lifts each one's eye, if they are in a
    /// sub, and `free` how far back it may be, or None where that is nothing to keep, by
    /// where it is and how it is lifted now: little by little, where it draws back.
    pub(crate) fn follow(&mut self, lift: impl Fn(u8) -> Option<f32>, held: impl Fn(u8) -> bool, free: impl Fn(u8, f32, Option<f32>) -> Option<f32>) {
        for (index, share) in self.held.iter_mut().enumerate() {
            *share += (if held(index as u8 + 1) { 1.0 } else { 0.0 } - *share) * HELD;
        }
        for (index, (eye, up)) in self.drawn.iter_mut().zip(&mut self.lifts).enumerate() {
            let member = index as u8 + 1;
            *up = lift(member).map(|to| up.map_or(to, |was| to.clamp(was - sub::LIFTS_BY, was + sub::LIFTS_BY)));
            *eye = free(member, *eye, *up).unwrap_or(1.0);
        }
    }
}

/// Whose own eye is so near them that they are left out of what they see,
/// [`World::too_near`]: only drawn, as the eyes are, and worked after them.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Close([bool; MEMBERS]);

impl Close {
    /// One step on: `off` is how far each one's eye is from them, and how near is too
    /// near and how far is not.
    pub(crate) fn follow(&mut self, off: impl Fn(u8) -> Option<(f32, (f32, f32))>) {
        for (index, close) in self.0.iter_mut().enumerate() {
            *close = off(index as u8 + 1).is_some_and(|(off, (near, far))| off < if *close { far } else { near });
        }
    }

    pub(crate) fn is(&self, member: u8) -> bool {
        self.0[usize::from(member) - 1]
    }
}

/// The dark of a wall that one goes through, over the scene.
pub(crate) fn draw_dark(d: &mut DrawList, dark: f32) {
    if dark > 0.0 {
        let (wide, high) = crate::CANVAS_SIZE;
        let color = Color::rgba(6, 14, 24, (dark.min(1.0) * 255.0) as u8);
        d.rect(Rect::new(0.0, 0.0, wide as f32, high as f32), color).tag("dark", 0);
    }
}

impl Side {
    /// The way in the rooms by the GRAMPUS's pool: over its lip, as over a
    /// rail.
    fn by_pool() -> Option<Side> {
        let hatch = grampus::hatch_of(grampus::HATCH_OUT)?;
        let pool = grampus::STANDS.iter().zip(grampus::WHATS);
        let (pool, _) = pool.into_iter().find(|(stand, what)| {
            *what == crate::craft::interior::What::Pool && (stand.x.0..stand.x.1).contains(&hatch.feet.x) && stand.y.0 > hatch.feet.y
        })?;
        let way = Way::Rail { out: pool.y.0 - hatch.feet.y, high: 1.2 };
        Some(Side { to: hatch.feet, out: vec3(0.0, 1.0, 0.0), way })
    }

    /// The way in the rooms by the ladder under the hatch in her back: out is to its rungs.
    fn by_ladder() -> Option<Side> {
        let hatch = grampus::hatch_of(grampus::TOP_MOUTH)?;
        Some(Side { to: hatch.feet, out: vec3(0.0, -1.0, 0.0), way: Way::Shaft { high: IN_THE_LID } })
    }
}

impl World {
    /// How far back a member's eye may be, by a hatch: `was` is where it is.
    pub(crate) fn free_eye(&self, member: u8, was: f32, lift: Option<f32>) -> Option<f32> {
        let diver = self.crew.get(member);
        if !diver.here() {
            return None;
        }
        // One in rooms sees by their own eyes, and one in a sub has the rocks to look
        // past, and the boat.
        if let Some(craft) = self.piloted(member) {
            let (hard, soft) = self.free_sub(craft, self.sub_line(craft, lift));
            return Some(soft.clamp(was - SUB_NEARS, was + SUB_DRAWS).min(hard));
        }
        if matches!(diver.at, At::Deck { .. }) && self.figure_aboard(member).is_some_and(|id| self.crafts.is_home(id)) {
            let free = self.free_on_deck(member);
            // One who is still on their way aboard is seen all of it: no crate that goes
            // by behind them holds the eye near them after it.
            return Some(if self.boards(member) { free } else { free.min(was + DRAWS) });
        }
        if let Some(id) = self.figure_aboard(member) {
            return self.crafts.aboard(id).is_some_and(|aboard| aboard.roomy()).then_some(0.0);
        }
        // It draws back slower behind one who comes out over her back: they go the way it does.
        let draws = if self.by_hatch(member).is_some_and(|(pass, _)| pass.leaves && pass.gate.out.z > 0.0) { DRAWS * 0.3 } else { DRAWS };
        if matches!(diver.at, At::Water | At::Ashore) {
            // A trunk is thin and gone by at once, so the eye goes to the near
            // side of one little by little, as it draws back.
            let (head, wanted) = self.eye_line(member);
            let clear = shore::clear(head, wanted).min(self.clear_of_the_giant(head, wanted));
            // The land behind one who begins to swim is in its way at once, too.
            if diver.at == At::Water && self.stands_ashore(member) > 0.0 {
                return Some(self.free_by_hatch(member).min(clear).clamp(was - NEARS, was + draws));
            }
            // Off the beach it is kept for when they stand up, and it can go back.
            if was < 1.0 || clear < 1.0 || shore::by_the_cay(head) {
                return Some(self.free_by_hatch(member).min(clear.max(was - NEARS)).min(was + draws));
            }
        }
        let kept = was < 1.0 || self.passing(member).is_some() || self.gates_near(diver.pos)[0].is_some();
        kept.then(|| self.free_by_hatch(member).min(was + draws))
    }

    /// The sub a member is shut up in.
    fn piloted(&self, member: u8) -> Option<&Craft> {
        self.crew.get(member).helm().and_then(|id| self.crafts.get(id)).filter(|craft| craft.kind.closed())
    }

    /// How far the floor lifts the eye of a member who is in a sub.
    pub(crate) fn lifts(&self, member: u8) -> Option<f32> {
        self.piloted(member).map(|craft| sub::lift(craft, &self.tuning.camera))
    }

    /// The same as it is drawn, if it is.
    pub(crate) fn drawn_up(&self, member: u8) -> Option<f32> {
        let mut lift = None;
        self.eyes.show(&mut lift, |eyes, lift| *lift = eyes.lifts[usize::from(member) - 1]);
        lift
    }

    /// How far back a member's eye is drawn, as a share of the way.
    pub(crate) fn drawn(&self, member: u8) -> f32 {
        let mut drawn = 1.0;
        self.eyes.show(&mut drawn, |eyes, drawn| *drawn = eyes.drawn[usize::from(member) - 1]);
        drawn
    }

    /// How far on the way back the eye of a member is for what has them, 0 to 1.
    pub(crate) fn drawn_by_it(&self, member: u8) -> f32 {
        let mut share = 0.0;
        self.eyes.show(&mut share, |eyes, share| *share = eyes.held[usize::from(member) - 1]);
        share
    }

    /// The hatch nearest a place in a hull's own frame, of those within reach
    /// of a swimmer, with the way in the rooms that leads to it. A place in the
    /// rooms is as near as the hatch's inner side is.
    pub(crate) fn gate(&self, aboard: &Aboard, at: Vec3, wet: bool) -> Option<(Gate, Side)> {
        let pose = aboard.pose(self.tick);
        match aboard {
            Aboard::Craft(craft) if craft.kind == CraftKind::Grampus => {
                let way = grampus::way_by(at);
                if wet && (way - at).length() > NEAR {
                    return None;
                }
                // In the rooms each deck has its own.
                let top = if wet { grampus::is_top(way) } else { at.z > grampus::LOWER + 1.0 };
                let side = if top { Side::by_ladder()? } else { Side::by_pool()? };
                // The ring in the keel, and the hatches in her flanks and back.
                let (mouth, out) = match (way.z < -30.0, grampus::is_top(way)) {
                    (true, _) => (vec3(way.x, 0.0, -36.0), vec3(0.0, 0.0, -1.0)),
                    (_, true) => (grampus::TOP_MOUTH, vec3(0.0, 0.0, 1.0)),
                    _ => (vec3(way.x, 33.0 * way.y.signum(), way.z), vec3(0.0, way.y.signum(), 0.0)),
                };
                Some((Gate { hull: craft.id, pose, piece: 0, mouth, out }, side))
            }
            Aboard::Craft(_) => None,
            Aboard::Base(base) => {
                let far = |piece: &&crate::base::Piece| (plan::hatch_out(piece) - at).length();
                let piece = (base.pieces.iter())
                    .filter(|piece| piece.part == Part::Hatch && far(piece) < NEAR)
                    .min_by(|a, b| far(a).total_cmp(&far(b)))?;
                let middle = plan::middle(Part::Room, piece.cell);
                let out = unit((plan::hatch_out(piece) - middle).ground().at_height(0.0));
                let mouth = middle + out * (ROOM_HALF + 2.0) + vec3(0.0, 0.0, 8.5);
                let side = Side { to: middle + out * 15.0, out, way: Way::Door { out: ROOM_HALF - 15.0 - 1.5 } };
                Some((Gate { hull: base.id, pose, piece: piece.id, mouth, out }, side))
            }
        }
    }

    /// The hatches by a swimmer, one of each hull that has one near.
    pub(crate) fn gates_near(&self, at: Vec3) -> [Option<(Gate, Side)>; GATES] {
        let large = self.crafts.list.iter().filter(|craft| craft.kind == CraftKind::Grampus).map(|craft| craft.id);
        let bases = self.crafts.bases.iter().map(|base| base.id);
        let mut near: Vec<(f32, (Gate, Side))> = (large.chain(bases))
            .filter_map(|id| {
                let aboard = self.crafts.aboard(id)?;
                let by = self.gate(&aboard, aboard.pose(self.tick).to_local(at), true)?;
                Some(((by.0.pose.to_world(by.0.mouth) - at).length(), by))
            })
            .collect();
        near.sort_by(|(a, _), (b, _)| a.total_cmp(b));
        std::array::from_fn(|index| near.get(index).map(|(_, by)| *by))
    }

    /// How far open the doors of the bases' hatches are: the number of each
    /// piece that is not shut, with its outer and its inner door, 0 to 1.
    pub fn doors(&self) -> Vec<(u32, f32, f32)> {
        let mut doors: Vec<(u32, f32, f32)> = Vec::new();
        for Doors { piece, open: (outer, inner) } in self.hatch_doors() {
            match doors.iter_mut().find(|(at, ..)| *at == piece) {
                Some(door) => (door.1, door.2) = (door.1.max(outer), door.2.max(inner)),
                None => doors.push((piece, outer, inner)),
            }
        }
        doors
    }
}
