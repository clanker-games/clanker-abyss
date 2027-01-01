//! How the divers' figures move from one step to the next: what eases from a
//! pose into another, goes round in its strokes, its steps and its breath
//! (`gait.rs`), leans, rocks to a stop, is thrown by a bite, goes limp
//! and reaches out to a friend. `figure.rs` draws what comes of it.
//!
//! It is only drawn. [`Motions`] is a `Decor` of the `World`, in no save and
//! no hash, and nothing in the game may read it. A `Decor` skips the steps a
//! rollback match makes again, and it is in those that most of what a friend
//! far away does turns up. So everything here is told from the state as it
//! stands, [`World::cues`], against the state as it was last seen, and never
//! from an event: health that has dropped is a bite, a wait until the next
//! strike that has gone up is a strike, as old as the wait has come down, and a
//! diver who was out cold and is awake in the water was revived. What was seen
//! last may have been a guess, and never have been.

use std::f32::consts::{FRAC_PI_2, PI};

use engine::prelude::*;

use crate::{World, boat};
use crate::craft::{Aboard, Craft, Does, grampus};
use crate::crew::{At, Diver, HEAD, MEMBERS, MIDDLE};
use crate::figure::{self, Grip, Knock, Pose, Shares, Stance, Tool, wholly};
use crate::gait::{self, Climb, Going};
use crate::haul::{Haul, Way};
use crate::shore;
use crate::passage::{Doors, GATES, Gate, Pass};
use crate::supply::gear::Slot;
use crate::supply::goods::Good;
use crate::ways::{between, facing, heading_tilt, mix, pointing, smooth, unit, wrapped};
use crate::work::{self, Work};

/// The share of the way to a new pose a figure goes in a step, and to and
/// from being out cold, which is slower.
const EASE: f32 = 0.14;
const EASE_LIMP: f32 = 0.055;
/// The same for one who stands up in the shallows, and for how far they and
/// their eye are up.
const EASE_SHORE: f32 = 0.09;
/// How fast ahead, in units a second, a diver begins to swim lying along the
/// way they go, and is all the way down.
const SWIMS: (f32, f32) = (6.0, 20.0);
/// The speed a drift is a share of: a diver's with no fins.
const SPEED: f32 = 46.0;
/// The spring that what throws a body swings on: how hard it pulls back, and
/// how fast it dies down. It swings about once in 29 steps.
const SPRING: f32 = 0.06;
const DAMP: f32 = 0.27;
/// The least health lost at once that shows: less is the deep's slow crush.
pub(crate) const FELT: i32 = 3;
/// How far from a diver, past its own size, what bit them may be.
const BITER: f32 = 60.0;
/// The steps a hand stays out to one it has revived, the share of the way it
/// goes out and comes back in a step, and how near they are.
const REACH: u32 = 28;
const REACH_OUT: f32 = 0.125;
const REACH_IN: f32 = 0.0625;
const REACHED: f32 = 34.0;
/// The steps one has been out cold who can be revived: a rollback match makes
/// up to twelve steps again, and one seen out for fewer may never have been.
const SURELY_OUT: u32 = 13;
/// The rounds a step of one who holds still in the water, of one who swims as
/// fast as they can, and of the breath of one at rest and one who is winded.
const PADDLE: f32 = 1.0 / 120.0;
const KICK: f32 = 1.0 / 44.0;
const REST: f32 = 1.0 / 210.0;
const WINDED: f32 = 1.0 / 85.0;
/// The share of the way to being winded, or to rest again, a step goes.
const TIRES: f32 = 1.0 / 260.0;
/// How fast on their feet, in units a second, one is all the way walking, and
/// how far off ahead, in radians, one goes before their legs go backwards; one
/// who does goes on to a little less.
const STEPS: f32 = 10.0;
const BACKWARDS: f32 = 1.92;
const FORWARDS: f32 = 1.45;
/// The most, in radians, the legs of one who runs turn in a step.
const TURN: f32 = 0.25;
/// The share of the way a figure goes in a step to being off the ground, and to
/// and from a ladder, and that its body turns to face it.
const EASE_LEAP: f32 = 0.24;
const EASE_CLIMB: f32 = 0.15;
/// The speed a jump starts and ends at, and the least speed of a fall that the
/// knees give at.
const JUMPS: f32 = 48.0;
const LANDS: f32 = 14.0;
/// The most the rise of one in a jump changes in a step, as it is seen.
const RISES: f32 = 0.22;
/// The spring of the knees, which gives by [`GIVES`] units a step for each unit
/// a second of a fall.
const KNEES: f32 = 0.075;
const KNEES_DAMP: f32 = 0.36;
const GIVES: f32 = 0.027;
/// The way a ladder in rooms faces a climber from, in the craft's own frame.
const TO_LADDER: f32 = -FRAC_PI_2;
/// How high the ladder to a hatch over it is: its rungs end under the lid.
const LID: f32 = grampus::HIGH;
/// The part of the way aboard that is seen in a step, and how much faster one
/// goes who is needed further on; and how near where they come to stand one is
/// who has just come aboard.
const HAUL: f32 = 1.0 / 38.0;
const HASTE: f32 = 0.5;
const ABOARD: f32 = 9.0;
/// How a figure that is behind its diver catches up, along the way they went:
/// once more as fast as they did for so many steps of theirs left to make, and
/// at the most. It is there when it has less than one left.
const CATCH_UP: f32 = 1.0 / 14.0;
const HURRIES: f32 = 0.8;
/// The way between two places kept of it, as one walks in a step: more goes by
/// unseen in steps made again.
const APART: f32 = 0.75;
/// The speed of one who walks off to where they came to stand.
const OFF: f32 = 42.0;
/// How a figure catches up with one who has gone back into the water: the share
/// of the way it goes in a step, and the most, in units.
const SWEPT: (f32, f32) = (0.12, 1.2);
/// How far to a side a head turns, and the share of the way it goes in a step.
const LOOKS: f32 = 1.2;
const EASE_LOOK: f32 = 0.18;
/// The share of the way the hands go in a step to what they are at, and the
/// steps a hand is out to take a thing.
const EASE_HANDS: f32 = 0.14;
/// How far, in radians, from the way to their work one may face and take hold.
const FACING: f32 = 0.9;
/// The share of the way the lamp of a friend goes in a step to where they look.
const EASE_LAMP: f32 = 0.2;
/// The most, in radians, one turns to their work in a step.
const TO_WORK: f32 = 0.14;
const TAKES: u32 = 14;
/// Units moved in one step that no one swims: the figure is put, not eased.
const JUMP: f32 = 24.0;

/// What a diver is doing at a step, as the state has it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Cue {
    at: At,
    pos: Vec3,
    vel: Vec3,
    heading: f32,
    tilt: f32,
    /// How what they are aboard is turned in the world.
    turn: Turn3,
    /// The way they face aboard, in the craft's own frame, which is that of
    /// `pos` and `vel` there.
    faces: f32,
    /// How fast they swim at the most, and the game's own count of their
    /// strokes, where a figure's begins.
    swims: f32,
    stride: u32,
    /// The pose, or the share of each, they are going to.
    shares: Shares,
    tool: Option<Tool>,
    health: i32,
    /// The weapon they wear, the steps from one strike of it to the next, and
    /// those left. The last stand still while they build or are out cold.
    weapon: Tool,
    wait: u32,
    wait_left: u32,
    /// How long they have been out cold, or None for one awake.
    out: Option<u32>,
    /// Whether they hold `use`, with which one revives a friend.
    uses: bool,
    /// The way to what has most likely just bitten them, in the world.
    biter: Option<Vec3>,
    /// For one on a ladder, how high over the floor at its foot they are, and
    /// how high the floor at its head is.
    rungs: Option<(f32, f32)>,
    /// For one who stands where a boat's ladder leads, the way they came.
    side: Option<Side>,
    /// The hatches by them, for one in the water or in rooms, one of each hull,
    /// with the way in the rooms that leads to it.
    gates: [Option<(Gate, Side)>; GATES],
    /// What their hands are at, and how they hold what they steer by.
    work: Option<Work>,
    steers: Vec2,
    /// How much they carry.
    carries: u32,
    /// For one ashore, how the ground rises under them along x and y.
    grade: Vec2,
}

/// A place a diver has been at that their figure is still to come to: the
/// speed there, and for one on a ladder where on it they were.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Went {
    pos: Vec3,
    vel: Vec3,
    rungs: Option<(f32, f32)>,
}

/// The way aboard a boat: where one comes to stand, which way out from there
/// they came, and what they went up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Side {
    pub to: Vec3,
    pub out: Vec3,
    pub way: Way,
}

impl Side {
    /// That of the ladder nearest a place on a craft's deck.
    fn of(craft: &Craft, at: Vec3) -> Option<Side> {
        let near = |to: Vec3| (to - at).length();
        let ladder = (craft.kind.stations().iter())
            .filter(|station| station.does == Does::Ladder && near(station.to) < ABOARD)
            .min_by(|a, b| near(a.to).total_cmp(&near(b.to)))?;
        let (to, from) = (ladder.to, ladder.at - ladder.to);
        // Straight in from the side or the stern.
        let out = match from.x.abs() > from.y.abs() {
            true => vec3(from.x.signum(), 0.0, 0.0),
            false => vec3(0.0, from.y.signum(), 0.0),
        };
        // The outermost of what stands in the way there, if anything does.
        let rail = (craft.kind.blocks().iter())
            .filter(|block| {
                let across = |at: f32, low: f32, high: f32, out: f32| out != 0.0 || (at > low && at < high);
                across(to.x, block.min.x, block.max.x, out.x) && across(to.y, block.min.y, block.max.y, out.y)
            })
            .map(|block| (((block.min + block.max) * 0.5 - to).dot(out), block.max.z - to.z))
            .filter(|(off, high)| (0.0..from.dot(out)).contains(off) && *high > 1.0)
            .max_by(|(a, _), (b, _)| a.total_cmp(b));
        let way = rail.map_or(Way::Rungs, |(out, high)| Way::Rail { out, high });
        Some(Side { to, out, way })
    }

    /// Where one is, in the craft's frame, who is part of the way.
    pub fn place(&self, part: f32) -> Vec3 {
        let (out, up) = self.way.place(part);
        self.to + self.out * out + vec3(0.0, 0.0, up)
    }
}

impl Cue {
    /// A way in the world in the diver's own frame: ahead, to their right, up.
    fn local(&self, way: Vec3) -> Vec3 {
        Turn3::about_z(-self.heading).apply(way)
    }

    /// How high their head is over their place: their feet, or their middle in
    /// the water.
    fn head(&self) -> f32 {
        if self.wet() { 5.0 } else { 12.0 }
    }

    fn wet(&self) -> bool {
        self.at == At::Water
    }

    /// Whether they are on their feet, on a deck or ashore.
    fn afoot(&self) -> bool {
        matches!(self.at, At::Deck { .. } | At::Ashore)
    }

    /// Whether they are in the world by themself, and the middle of them there.
    fn alone(&self) -> Option<Vec3> {
        match self.at {
            At::Water => Some(self.pos),
            At::Ashore => Some(self.pos + vec3(0.0, 0.0, MIDDLE)),
            _ => None,
        }
    }

    /// The craft they steer.
    fn helm(&self) -> Option<u32> {
        match self.at {
            At::Helm { craft } => Some(craft),
            _ => None,
        }
    }

    /// The hatch by them of a hull.
    fn gate_of(&self, hull: u32) -> Option<(Gate, Side)> {
        self.gates.into_iter().flatten().find(|(gate, _)| gate.hull == hull)
    }

    /// The hull whose rooms they are in, if a hatch leads there.
    fn rooms(&self) -> Option<u32> {
        match self.at {
            At::Deck { craft } => self.gate_of(craft).map(|_| craft),
            _ => None,
        }
    }

    /// Whether they are on their feet with nothing under them: one who
    /// stands has no speed up or down at all.
    fn aloft(&self) -> bool {
        self.afoot() && self.vel.z != 0.0
    }

    fn climb(&self, still: bool) -> Climb {
        let (at, high) = self.rungs.unwrap_or((0.0, 26.0));
        Climb::on(at, high, still)
    }

    /// The way their body is held aboard by what they do there.
    fn held_to(&self) -> Option<f32> {
        if self.rungs.is_some() { Some(TO_LADDER) } else { self.work.and_then(|work| work.faces(self.pos)) }
    }

    /// The way their body faces aboard.
    fn turned(&self) -> f32 {
        self.held_to().unwrap_or(self.faces)
    }

    /// How far to the right of that they look. One at the guns looks through
    /// the periscope.
    fn looks(&self, body: f32) -> f32 {
        match (self.at, self.held_to()) {
            (At::Guns { .. }, _) | (_, None) => 0.0,
            _ => wrapped(self.faces - body).clamp(-LOOKS, LOOKS),
        }
    }

    /// How fast a diver on their feet goes ahead and to the right of the way
    /// their body faces, by the way they have made since `last`: a wall may
    /// stop one who walks.
    fn walks(&self, last: Option<&Cue>, body: f32) -> Vec2 {
        if !self.afoot() {
            return Vec2::ZERO;
        }
        let most = self.vel.ground().length();
        let went = match last.filter(|last| last.at == self.at) {
            Some(last) => (self.pos - last.pos) * (1.0 / DT),
            None => self.vel,
        };
        let went = Turn3::about_z(-body).apply(went).ground();
        // Steps made again may have put them elsewhere.
        went * (most / went.length().max(most).max(1e-3))
    }
}

/// How a diver on their feet stands: walking as they gain speed.
fn afoot(speed: f32) -> Shares {
    let mut shares = wholly(Pose::Walk);
    shares[Pose::Walk as usize] = smooth(speed / STEPS);
    shares[Pose::Stand as usize] = 1.0 - smooth(speed / STEPS);
    shares
}

/// The way legs are turned and the pace they keep to go `to`, ahead and to the
/// right: backwards for what is behind.
fn legs(to: Vec2, backwards: bool) -> (f32, f32) {
    let way = trig::atan2(to.y, to.x);
    if way.abs() > if backwards { FORWARDS } else { BACKWARDS } {
        (wrapped(way + PI), -to.length())
    } else {
        (way, to.length())
    }
}

/// A strike under way: with what, the steps since, those to the next there can
/// be, and how much of it shows, which fades when the weapon goes from the
/// hand.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Strike {
    tool: Tool,
    since: u32,
    wait: u32,
    shows: f32,
}

impl Strike {
    /// The one a diver's wait is from.
    fn of(cue: &Cue) -> Option<Strike> {
        let strikes = cue.wet() && cue.out.is_none() && cue.wait_left > 0;
        let since = cue.wait.checked_sub(cue.wait_left).filter(|_| strikes)?;
        Some(Strike { tool: cue.weapon, since, wait: cue.wait, shows: 1.0 })
    }
}

/// A lamp as it is seen in the hands of its diver: where their head is, the heading
/// and the tilt it points by, and how much of it is there, 0 to 1.
pub(crate) struct Held {
    pub head: Vec3,
    pub look: (f32, f32),
    pub share: f32,
}

/// What one figure remembers.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Motion {
    last: Cue,
    shares: Shares,
    hold: f32,
    /// Their rounds, and how winded they are, 0 to 1.
    going: Going,
    winded: f32,
    /// The way the body faces aboard, in the craft's own frame.
    faces: f32,
    /// How far the head is turned from it, to what one on a ladder looks at.
    look: f32,
    /// How fast the knees give.
    sinks: f32,
    /// The way aboard they are on, and how far the figure is from where its
    /// diver is, in the craft's frame: the game has them on the deck at once.
    haul: Option<Side>,
    behind: Vec3,
    /// How far one who comes ashore is up on their feet, 0 to 1, and how the
    /// ground rises under them.
    up: f32,
    grade: Vec2,
    /// The way the diver has gone since, each place with the speed there, and
    /// how far along it the figure is; and what they were seen to do last.
    trail: Vec<Went>,
    along: f32,
    seen: Cue,
    /// The way through a hatch they are on.
    pass: Option<Pass>,
    /// The doors that opened for them.
    doors: Option<Doors>,
    /// How they go through the water, in their own frame, as shares of
    /// [`SPEED`], and how fast they turn, both a little late.
    drift: Vec3,
    turning: f32,
    /// What throws them about, and how fast each part of it goes.
    knock: [f32; 4],
    speed: [f32; 4],
    /// How far one who is out cold has turned from where they faced.
    spin: f32,
    /// The heading and the tilt their lamp points by in the water, a little after
    /// their look: a friend's look may be put right at once in a late match. One who
    /// leaves the water keeps the last they had in it.
    lamp: (f32, f32),
    strike: Option<Strike>,
    /// The steps left to hold a hand out and the way to whom, in the world;
    /// and how far out it is, 0 to 1, and which way.
    reaches: u32,
    reaches_to: Vec3,
    reach: f32,
    reach_to: Vec3,
    /// What the hands are at, or were last, and how much of each is there, the
    /// right one's share first, and of the left hand on what the right one
    /// holds.
    work: Option<Work>,
    grips: [f32; 2],
    both: f32,
    /// How far down the head is bent, and the trunk, to what they are at.
    bends: (f32, f32),
    /// What the right hand held last.
    tool: Option<Tool>,
    /// The craft they steer, or steered last, and how its wheel is held.
    helm: Option<u32>,
    steer: Vec2,
}

impl Motion {
    /// A figure already doing what it does.
    fn settled(cue: &Cue) -> Motion {
        let walks = cue.walks(None, cue.turned());
        let (way, pace) = legs(walks, false);
        let rounds = cue.stride as f32 / 256.0;
        Motion {
            last: *cue,
            shares: cue.shares,
            hold: held(cue),
            going: Going {
                phase: rounds,
                breath: rounds,
                kick: effort(cue),
                pace,
                way,
                rise: (cue.vel.z / JUMPS).clamp(-1.0, 1.0),
                sink: 0.0,
                climb: cue.climb(true),
                lead: gait::leading(rounds, pace),
                haul: Haul { way: Way::Rungs, part: 1.0 },
                ground: Vec2::ZERO,
                wades: wades(cue),
            },
            winded: 0.0,
            faces: cue.turned(),
            look: 0.0,
            sinks: 0.0,
            haul: None,
            behind: Vec3::ZERO,
            up: share(cue.at == At::Ashore),
            grade: cue.grade,
            trail: Vec::new(),
            along: 0.0,
            seen: *cue,
            pass: None,
            doors: None,
            drift: if cue.wet() { cue.local(cue.vel) * (1.0 / SPEED) } else { Vec3::ZERO },
            turning: 0.0,
            knock: [0.0; 4],
            speed: [0.0; 4],
            spin: spun(cue),
            lamp: (cue.heading, cue.tilt),
            strike: Strike::of(cue),
            reaches: 0,
            reaches_to: Vec3::ZERO,
            reach: 0.0,
            reach_to: Vec3::ZERO,
            work: cue.work,
            grips: cue.work.map_or([0.0; 2], |work| work.hands().0.map(share)),
            both: cue.work.map_or(0.0, |work| share(work.hands().1)),
            bends: cue.work.map_or((0.0, 0.0), |work| work.bends(cue.pos, cue.head())),
            tool: cue.tool,
            helm: cue.helm(),
            steer: cue.steers,
        }
    }

    /// One step on to what the hands are at, and off it.
    fn go_to_work(&mut self, last: &Cue, cue: &Cue) {
        // What was in another frame is nowhere in this one. One who is still on
        // their way aboard has their hands full.
        if last.at.aboard() != cue.at.aboard() {
            (self.work, self.grips, self.both) = (None, [0.0; 2], 0.0);
        }
        let now = cue.work.filter(|_| self.haul.is_none() && self.pass.is_none_or(|pass| pass.off));
        // From one thing to another, the hands leave the first.
        let same = |work: &Work| self.work.is_none_or(|was| was.goes_on_as(work));
        let left = self.grips[0].max(self.grips[1]).max(self.both) < 0.15;
        let on = now.filter(|work| left || same(work));
        if let Some(work) = on {
            self.work = Some(work);
        }
        // One who has their back to it turns round first.
        // In the water they do not turn to it, and reach for it only ahead.
        let body = if cue.at.aboard().is_some() { self.faces } else { cue.heading };
        let on = on.filter(|work| {
            let faces = work.faces(cue.pos).filter(|_| !work.is_upright_of(cue.pos));
            faces.is_none_or(|way| wrapped(way - body).abs() < FACING)
        });
        let (hands, both) = on.map_or(([false; 2], false), |work| work.hands());
        for (grip, on) in self.grips.iter_mut().zip(hands) {
            *grip = mix(*grip, share(on), EASE_HANDS);
        }
        self.both = mix(self.both, share(both), EASE_HANDS);
        let bends = on.map_or((0.0, 0.0), |work| work.bends(cue.pos, cue.head()));
        self.bends = (mix(self.bends.0, bends.0, EASE_HANDS), mix(self.bends.1, bends.1, EASE_HANDS));
        self.helm = cue.helm().or(self.helm);
        self.steer = work::steered(self.steer, cue.steers);
    }

    /// Throw the body about: lean ahead, roll to the left, twist to the right
    /// and the limbs out, each about 1.6 times what it is given here at its most.
    fn push(&mut self, by: [f32; 4]) {
        for (speed, by) in self.speed.iter_mut().zip(by) {
            *speed += by;
        }
    }

    /// One step on in the way aboard: up it, and after it, on their feet, the
    /// way the diver has gone in the meantime, by the same steps, rails and
    /// jumps. What they are seen to do now, late as it is.
    fn come_aboard(&mut self, last: &Cue, cue: &Cue) -> Cue {
        if !matches!(cue.at, At::Deck { .. }) {
            // Back in the water with the figure still on its way: it follows.
            // One who stands up in the shallows, or floats again, does it from
            // where they were.
            let from = last.alone().filter(|_| last.at != cue.at).zip(cue.alone());
            let behind = if last.alone().is_some() { self.behind } else { last.turn.apply(self.behind) };
            let behind = behind + from.map_or(Vec3::ZERO, |(from, to)| (from - to).ground().at_height(from.z - to.z));
            let far = behind.length();
            self.behind = match cue.alone().is_some() && far > 0.05 {
                true => behind * (1.0 - (far * SWEPT.0).min(SWEPT.1) / far),
                false => Vec3::ZERO,
            };
            self.haul = None;
            self.trail.clear();
            return *cue;
        }
        // One who comes out of the water where a boat's ladder leads climbed it.
        if let Some(side) = cue.side.filter(|_| last.alone().is_some() && last.out.is_none()) {
            self.boards(side);
            // Both hands go to it, whatever was in them.
            self.hold = 0.0;
        } else if last.at != cue.at {
            self.haul = None;
            self.trail.clear();
        } else if let Some(side) = self.haul {
            let ahead = smooth((cue.pos - side.to).length() / 8.0);
            self.going.haul.part += HAUL * (1.0 + HASTE * ahead);
        }
        if self.trail.is_empty() {
            self.behind = Vec3::ZERO;
            return *cue;
        }
        self.goes_by(cue);
        if let Some(side) = self.haul {
            self.behind = side.place(self.going.haul.part) - cue.pos;
            self.haul = self.haul.filter(|_| self.going.haul.part < 1.0);
            return Cue { pos: side.place(1.0), vel: Vec3::ZERO, rungs: None, ..*cue };
        }
        let left = (self.trail.len() - 1) as f32 - self.along;
        let faster = 1.0 + (left * CATCH_UP).min(HURRIES);
        if left <= faster {
            self.trail.clear();
            self.behind = Vec3::ZERO;
            return *cue;
        }
        self.along += faster;
        let gone = self.along as usize;
        self.trail.drain(..gone);
        self.along -= gone as f32;
        let (from, Went { pos: to, vel, rungs }) = (self.trail[0].pos, self.trail[1]);
        let pos = from + (to - from) * self.along;
        self.behind = pos - cue.pos;
        // They are on a ladder where they come to it, and not before.
        let shares = if rungs.is_some() { wholly(Pose::Climb) } else { cue.shares };
        Cue { pos, vel: (vel.ground() * faster).at_height(vel.z), rungs, shares, ..*cue }
    }

    /// They come aboard by a ladder, a rail or a hatch.
    fn boards(&mut self, side: Side) {
        // One who comes in by a door walks from there, and by a hatch over a ladder they
        // climb down.
        let door = matches!(side.way, Way::Door { .. } | Way::Shaft { .. });
        self.haul = (!door).then_some(side);
        self.going.haul = Haul { way: side.way, part: 0.0 };
        let (end, along) = (side.place(if door { 0.0 } else { 1.0 }), side.out * -OFF);
        if let Way::Shaft { .. } = side.way {
            self.sets_off(end, Vec3::ZERO);
            self.goes_to(side.to, Vec3::ZERO, Some((0.0, LID)));
            return;
        }
        self.sets_off(end, along);
        self.goes_to(side.to, along, None);
    }

    /// One step on in the way through a hatch: what they are seen to do in it,
    /// or None for one who is in none or has it behind them.
    fn go_through(&mut self, last: &Cue, cue: &Cue) -> Option<Cue> {
        if let Some(pass) = &mut self.pass {
            pass.step += 1;
            if pass.over() {
                self.pass = None;
            }
        }
        let awake = last.out.is_none() && cue.out.is_none();
        // The hull whose rooms they come into or go out of.
        let by = cue.rooms().filter(|_| last.wet()).or_else(|| last.rooms().filter(|_| cue.wet())).filter(|_| awake);
        if let Some(((was, side), (gate, _))) = by.and_then(|hull| last.gate_of(hull).zip(cue.gate_of(hull))) {
            let near = |side: &Side| (cue.pos - side.to).length() < ABOARD;
            // One who turns back before they are through the wall is on the side
            // the game has them on again.
            let turns = self.pass.filter(|pass| pass.before() && pass.leaves == last.wet());
            // Out again by another way than they were coming in by, through the
            // hull: they are seen to come out there.
            let round = turns.is_some_and(|pass| cue.wet() && pass.elsewhere(&gate));
            if let (Some(mut pass), false) = (turns, round) {
                pass.leave_off();
                self.pass = Some(pass);
                self.haul = None;
                self.behind = self.seen.pos - cue.pos;
                self.sets_off(self.seen.pos, cue.vel);
                self.goes_by(cue);
                // They turn from the way they faced, which the game does at once.
                if cue.wet() {
                    self.spin = wrapped(self.seen.heading - cue.heading);
                } else {
                    self.faces = wrapped(self.seen.faces + self.faces - cue.faces);
                }
                return Some(Cue { pos: self.seen.pos, vel: Vec3::ZERO, rungs: None, side: None, ..*cue });
            } else if last.wet() && near(&side) {
                let from = was.pose.to_local(last.pos + self.behind);
                let turned = (wrapped(last.heading - cue.heading), last.tilt - cue.tilt);
                self.pass = Some(Pass::new(was, false, from, side, turned));
                self.boards(side);
            } else if cue.wet() {
                let from = last.pos + self.behind;
                let gate = if matches!(side.way, Way::Shaft { .. }) { gate.over_her(cue.pos) } else { gate };
                let mut pass = Pass::new(gate, true, from, side, (0.0, 0.0)).out_to(cue.pos);
                if round {
                    pass.step = pass.wall;
                }
                self.pass = Some(pass);
                self.haul = None;
                self.trail.clear();
            }
        }
        let mut pass = self.pass.filter(|pass| !pass.off)?;
        // They have gone back already, or are out cold, or it is there no more.
        let hull = pass.gate.hull;
        let on = if pass.leaves { cue.wet() } else { cue.rooms() == Some(hull) };
        // One who is out and swims on may be past every hatch before their figure is with
        // them.
        let gate = cue.gate_of(hull).or((pass.leaves && !pass.before()).then_some((pass.gate, pass.side)));
        let Some((gate, _)) = gate.filter(|_| on && awake) else {
            // The pool's hull may be left far behind by one who is out of it.
            if pass.before() {
                self.behind = Vec3::ZERO;
                self.trail.clear();
                self.haul = None;
            }
            pass.leave_off();
            self.pass = Some(pass);
            return None;
        };
        pass.gate.pose = gate.pose;
        self.pass = Some(pass);
        let seen = self.seen;
        let turn = |from: f32, to: f32| from + wrapped(to - from).clamp(-TURN, TURN);
        if !pass.leaves {
            if pass.before() {
                self.goes_by(cue);
                let pos = pass.gate.pose.to_world(pass.swims_to());
                let way = pos - last_place(&seen, &pass);
                // They turn the way they go, and lie along it.
                let (heading, tilt) = heading_tilt(way);
                let level = way.ground().length() > 0.2;
                self.behind = Vec3::ZERO;
                return Some(Cue {
                    at: At::Water,
                    pos,
                    vel: way * (1.0 / DT),
                    heading: if level { turn(seen.heading, heading) } else { seen.heading },
                    tilt: seen.tilt + (tilt.clamp(-1.2, 1.2) - seen.tilt) * 0.2,
                    shares: wholly(Pose::Swim),
                    rungs: None,
                    side: None,
                    ..*cue
                });
            }
            if pass.step == pass.wall {
                // In the dark they are on their feet, or their hands on the edge.
                self.faces = trig::atan2(-pass.side.out.y, -pass.side.out.x);
                let climbs = matches!(pass.side.way, Way::Shaft { .. });
                self.shares = match self.haul {
                    Some(_) => wholly(Pose::Haul),
                    None if climbs => wholly(Pose::Climb),
                    None => afoot(OFF),
                };
                self.stills();
                let pos = pass.side.place(0.0);
                let rungs = climbs.then_some((pos.z - pass.side.to.z, LID));
                if climbs {
                    self.faces = TO_LADDER;
                }
                self.seen = Cue { pos, vel: Vec3::ZERO, faces: self.faces, rungs, ..*cue };
            }
            return None;
        }
        let door = matches!(pass.side.way, Way::Door { .. });
        if pass.before() {
            let pos = pass.walks_to();
            let was = if seen.wet() { pos } else { seen.pos };
            let way = pos - was;
            let to = trig::atan2(pass.side.out.y, pass.side.out.x);
            self.behind = pass.gate.pose.to_world(pos) - cue.pos;
            let climbs = pass.climbs();
            return Some(Cue {
                at: At::Deck { craft: gate.hull },
                pos,
                vel: way * (1.0 / DT),
                heading: seen.heading,
                faces: turn(seen.faces, to),
                turn: pass.gate.pose.turn,
                shares: if climbs.is_some() { wholly(Pose::Climb) } else { cue.shares },
                rungs: climbs.map(|up| (up, LID)),
                side: None,
                tool: None,
                ..*cue
            });
        }
        if pass.step == pass.wall {
            self.shares = wholly(if door { Pose::Swim } else { Pose::Tread });
            self.stills();
        }
        let Some(left) = pass.swims_out() else {
            self.behind = Vec3::ZERO;
            return None;
        };
        let behind = pass.behind(cue.pos, left);
        let went = if pass.step == pass.wall { Vec3::ZERO } else { behind - self.behind };
        self.behind = behind;
        let shares = if door && left > 0.3 { wholly(Pose::Swim) } else { cue.shares };
        Some(Cue { pos: cue.pos + behind, vel: cue.vel + went * (1.0 / DT), shares, ..*cue })
    }

    /// What threw them about on the one side of a wall is over on the other.
    fn stills(&mut self) {
        (self.knock, self.speed, self.sinks, self.look) = ([0.0; 4], [0.0; 4], 0.0, 0.0);
        self.hold = 0.0;
        self.going.sink = 0.0;
        self.drift = Vec3::ZERO;
    }

    /// The figure is to go after its diver from a place.
    fn sets_off(&mut self, pos: Vec3, vel: Vec3) {
        (self.trail, self.along) = (vec![Went { pos, vel, rungs: None }], 0.0);
    }

    /// The diver has gone on to where they are now.
    fn goes_by(&mut self, cue: &Cue) {
        self.goes_to(cue.pos, cue.vel, cue.rungs);
    }

    fn goes_to(&mut self, pos: Vec3, vel: Vec3, rungs: Option<(f32, f32)>) {
        let Some(from) = self.trail.last().map(|went| went.pos) else { return };
        let way = pos - from;
        // One who stands leaves nothing to catch up with.
        if way.length() < 0.01 {
            return;
        }
        // One place for a step, however fast, and more for steps not seen.
        let apart = (vel.length() * DT * 1.1).max(APART);
        let steps = (way.length() / apart).ceil().clamp(1.0, 40.0);
        self.trail.extend((1..=steps as u32).map(|step| {
            let at = from + way * (step as f32 / steps);
            // On the rungs only where the ladder is.
            let rungs = rungs.filter(|_| (at - pos).ground().length() < 1.0).map(|(up, high)| (up + at.z - pos.z, high));
            Went { pos: at, vel, rungs }
        }));
    }

    /// One step on aboard: up a ladder, off the ground and back on it.
    fn go_aboard(&mut self, last: &Cue, cue: &Cue) {
        // Their body turns to what they climb, and back to the way they look,
        // with which it goes at once when it is there.
        let held = match self.haul {
            Some(side) if self.going.haul.part < 0.7 => Some(trig::atan2(-side.out.y, -side.out.x)),
            _ => cue.held_to(),
        };
        self.faces = match held {
            Some(way) if self.going.haul.part == 0.0 => way,
            Some(way) => {
                let most = if cue.rungs.is_some() || self.haul.is_some() { TURN } else { TO_WORK };
                self.faces + (wrapped(way - self.faces) * EASE_CLIMB).clamp(-most, most)
            }
            None => {
                let off = wrapped(self.faces - last.faces);
                cue.faces + off - (off * EASE_CLIMB).clamp(-TO_WORK, TO_WORK)
            }
        };
        // The head turns to what they look at, by little and little: what is
        // behind them is as near by the one shoulder as by the other.
        self.look = mix(self.look, if self.haul.is_some() { 0.0 } else { cue.looks(self.faces) }, EASE_LOOK);
        if let Some((at, _)) = cue.rungs {
            self.going.climb = match last.rungs {
                Some((was, _)) => self.going.climb.toward(cue.climb((at - was).abs() < 0.05)),
                None => cue.climb(false),
            };
        }

        let going = &mut self.going;
        let deck = cue.afoot();
        if cue.aloft() {
            let rise = (cue.vel.z / JUMPS).clamp(-1.0, 1.0);
            // One who is hardly down from a jump goes on from how they came
            // down, on the same leg.
            if self.shares[Pose::Leap as usize] < 0.2 {
                going.rise = rise;
                if !last.aloft() {
                    going.lead = gait::leading(going.phase, going.pace);
                }
            } else {
                going.rise += (rise - going.rise).clamp(-RISES, RISES);
            }
        } else if deck && last.at == cue.at && last.vel.z < -LANDS && self.haul.is_none() {
            self.sinks += -last.vel.z.max(-JUMPS * 1.4) * GIVES;
            // They come down on the leg that is ahead.
            going.phase = if going.lead < 0.0 { 0.47 } else { 0.97 };
        }
        self.sinks -= going.sink * KNEES + self.sinks * KNEES_DAMP;
        going.sink = if deck { (going.sink + self.sinks).clamp(0.0, 2.6) } else { 0.0 };
    }

    /// One step on in their strokes or their steps, and their breath.
    fn go_round(&mut self, last: &Cue, cue: &Cue, walks: Vec2) {
        // One in a jump is turned the way they went too.
        let walking = [Pose::Walk, Pose::Leap, Pose::Waddle].map(|pose| self.shares[pose as usize]).iter().sum::<f32>();
        let going = &mut self.going;
        // They kick hardest as they set off.
        let gains = (effort(cue) - effort(last)).max(0.0);
        let kick = if last.wet() { effort(cue) + gains * 14.0 } else { effort(cue) };
        going.kick = mix(going.kick, kick.min(1.5), 0.12);

        // Their legs turn at once while they stand, where it does not show,
        // and little by little as they go. They turn through ahead and never
        // round behind: the trunk goes a part of the way with them, and a way
        // a whole turn off is another to it.
        // Off the ground they stay as they left it.
        let aloft = cue.aloft();
        let (way, pace) = if aloft { (going.way, going.pace) } else { legs(walks, going.pace < -2.0) };
        if pace != 0.0 && walking < 0.2 {
            going.way = way;
        } else if pace != 0.0 {
            going.way += ((way - going.way) * 0.2).clamp(-TURN, TURN);
        }
        going.pace = mix(going.pace, pace, 0.2);

        let round = if aloft {
            0.0
        } else if cue.wet() {
            mix(PADDLE, KICK, going.kick)
        } else if cue.at == At::Ashore {
            // Their fins come down as the state counts it, and is heard.
            let counted = cue.stride as f32 / 256.0;
            let counted = if going.pace < 0.0 { gait::lands(going.pace) - counted } else { counted };
            let off = (counted - going.phase + 0.5).rem_euclid(1.0) - 0.5;
            let goes = going.pace * DT / gait::waddled(going.pace);
            goes + (off * 0.06).clamp(-goes.abs() * 0.4, goes.abs() * 0.4)
        } else {
            going.pace * DT / gait::stride(going.pace)
        };
        going.phase = (going.phase + round).rem_euclid(1.0);
        let works = if cue.wet() { going.kick.min(1.0) } else { going.pace.abs() / 42.0 };
        self.winded = mix(self.winded, works.min(1.0), TIRES);
        going.breath = (going.breath + mix(REST, WINDED, self.winded)).rem_euclid(1.0);
    }

    fn step(&mut self, cue: &Cue) {
        let last = std::mem::replace(&mut self.last, *cue);
        let seen = self.seen;
        let woke = last.out.is_some() && cue.out.is_none();
        let put = last.alone().zip(cue.alone()).is_some_and(|(from, to)| (to - from).length() > JUMP);
        if put || (woke && !cue.wet()) {
            *self = Motion::settled(cue);
            return;
        }
        self.lamp = match (last.wet(), cue.wet()) {
            (true, true) => (
                wrapped(self.lamp.0 + wrapped(cue.heading - self.lamp.0) * EASE_LAMP),
                mix(self.lamp.1, cue.tilt, EASE_LAMP),
            ),
            (false, true) => (cue.heading, cue.tilt),
            (_, false) => self.lamp,
        };

        let ease = if cue.out.is_some() || self.shares[Pose::Limp as usize] > 0.3 { EASE_LIMP } else { EASE };
        // From here on it is what they are seen to do that counts, which is late
        // on a deck they have just come up to and the same anywhere else.
        let through = self.go_through(&last, cue);
        // One who is through the wall was seen there in the dark.
        let seen = if self.seen == seen { seen } else { self.seen };
        self.seen = match through {
            Some(through) => through,
            None => self.come_aboard(&last, cue),
        };
        self.doors = Doors::step(self.doors, self.pass.as_ref());
        let (last, cue) = (seen, &self.seen.clone());
        self.go_aboard(&last, cue);
        let hauls = self.haul.filter(|_| self.going.haul.part < 0.9);
        let walks = cue.walks(Some(&last), self.faces);
        let (shares, ease) = match cue.at {
            At::Deck { .. } if cue.rungs.is_some() => (cue.shares, EASE_CLIMB),
            At::Deck { .. } if hauls.is_some() => (wholly(Pose::Haul), if self.going.haul.part == 0.0 { 1.0 } else { EASE }),
            At::Deck { .. } if cue.aloft() => (wholly(Pose::Leap), EASE_LEAP),
            At::Deck { .. } => (afoot(walks.length()), if self.shares[Pose::Leap as usize] > 0.2 { EASE_LEAP } else { ease }),
            At::Ashore if cue.out.is_none() => {
                let swam = self.shares[Pose::Swim as usize] + self.shares[Pose::Tread as usize] > 0.1;
                (cue.shares, if swam { EASE_SHORE } else { EASE_LEAP })
            }
            _ => (cue.shares, ease),
        };
        let up = share(cue.at == At::Ashore);
        self.up = if (self.up - up).abs() < 0.01 { up } else { mix(self.up, up, EASE_SHORE) };
        self.grade = self.grade + (cue.grade - self.grade) * 0.15;
        self.going.wades = mix(self.going.wades, wades(cue), 0.1);
        for (share, to) in self.shares.iter_mut().zip(shares) {
            *share = mix(*share, to, ease);
        }
        self.go_round(&last, cue, walks);
        // It runs on by its own count, as the wait stands still at times. One
        // that stood still in steps made again seems to have gone up, but no
        // strike comes before the last one's wait is over.
        let may = self.strike.is_none_or(|strike| strike.since.saturating_add(1) >= strike.wait);
        self.strike = Strike::of(cue).filter(|_| may && cue.wait_left > last.wait_left).or_else(|| {
            let holds = cue.wet() && cue.out.is_none();
            self.strike.map(|strike| Strike {
                since: strike.since.saturating_add(1),
                shows: if holds && cue.weapon == strike.tool { strike.shows } else { mix(strike.shows, 0.0, EASE) },
                ..strike
            })
        });
        // Another thing in the hand comes up from below, but not in both hands
        // or from the arm of one who swims, which is over their head.
        if cue.tool.is_some() && last.tool.is_some() && cue.tool != last.tool {
            self.hold *= mix(0.45, 1.0, self.shares[Pose::Swim as usize].max(self.both));
        }
        self.hold = mix(self.hold, held(cue), if cue.wet() { 0.2 } else { 0.12 });
        self.tool = cue.tool.or(self.tool.filter(|_| !cue.wet() && self.hold > 0.2));
        self.go_to_work(&last, cue);
        self.spin = mix(self.spin, spun(cue), if cue.out.is_some() { 1.0 } else { 0.08 });

        let (was, turn) = (self.drift, wrapped(cue.heading - last.heading));
        let drift = if cue.wet() { cue.local(cue.vel) * (1.0 / SPEED) } else { Vec3::ZERO };
        self.drift = between(was, drift, 0.12);
        self.turning = mix(self.turning, if cue.wet() { turn.clamp(-0.15, 0.15) } else { 0.0 }, 0.12);
        if last.wet() && cue.wet() {
            // What a body gains or loses of its way, it rocks by.
            let gained = cue.local(cue.vel - last.vel) * (1.0 / SPEED);
            self.push([gained.x * -0.13, gained.y * 0.1, 0.0, gained.x.min(0.0) * -0.06]);
        }

        let lost = last.health - cue.health;
        if lost >= FELT {
            let hard = (lost as f32 / 25.0).clamp(0.4, 1.0);
            // Away from what bit. With nothing near they double up: no air.
            match cue.biter.map(|way| cue.local(way)) {
                Some(way) => {
                    let side = if way.y < 0.0 { -1.0 } else { 1.0 };
                    self.push([-0.4 * way.x * hard, 0.38 * way.y * hard, 0.28 * side * hard, 0.42 * hard]);
                }
                None => self.push([0.22 * hard, 0.0, 0.1 * hard, 0.2 * hard]),
            }
        }
        if revived(&last, cue) {
            // The first breath.
            self.push([-0.1, 0.0, 0.0, 0.2]);
        }
        if cue.uses && cue.wet() && last.wet() && cue.carries > last.carries && cue.work.is_none() {
            // They have taken what they look at.
            (self.reaches, self.reaches_to) = (TAKES, facing(cue.heading, cue.tilt + 0.25));
            if self.reach == 0.0 {
                self.reach_to = self.reaches_to;
            }
        }
        for (knock, speed) in self.knock.iter_mut().zip(&mut self.speed) {
            *speed -= *knock * SPRING + *speed * DAMP;
            *knock = (*knock + *speed).clamp(-0.9, 0.9);
        }
        self.reaches = if cue.wet() && cue.out.is_none() { self.reaches.saturating_sub(1) } else { 0 };
        self.reach = if self.reaches > 0 { self.reach + REACH_OUT } else { self.reach - REACH_IN }.clamp(0.0, 1.0);
        self.reach_to = unit(between(self.reach_to, self.reaches_to, 0.2));
    }
}

impl Motion {
    /// Put a figure's hands where they are at a step: `at` is its place in the
    /// frame its work is told in, how it is turned there, and how high over it
    /// its hips are.
    fn puts_hands(&self, stance: &mut Stance, at: (Vec3, Turn3, f32), tick: u32) {
        let Some(work) = self.work else { return };
        let places = work.grips(at, self.steer, tick);
        for (hand, place) in places.into_iter().enumerate() {
            stance.grips[hand] = Grip {
                at: at.1.inverse().apply(place - at.0),
                share: smooth(self.grips[hand]),
                tip: hand == 0 && matches!(work, Work::Weld { .. }),
            };
        }
        stance.tablet = matches!(work, Work::Page) && self.grips[1] > 0.3;
        if matches!(work, Work::Cut) {
            // The cutter shakes in the hands.
            stance.blow.kick += trig::sin(tick as f32 * 2.1) * 0.02 * self.both;
        }
    }
}

const fn share(on: bool) -> f32 {
    if on { 1.0 } else { 0.0 }
}

/// How deep one ashore wades: 1 is up to the neck.
fn wades(cue: &Cue) -> f32 {
    if cue.at == At::Ashore { (-cue.pos.z / shore::SWIMS).clamp(0.0, 1.0) } else { 0.0 }
}

/// Where the middle of one was seen in the water, or is as they set out.
fn last_place(seen: &Cue, pass: &Pass) -> Vec3 {
    if seen.wet() { seen.pos } else { pass.gate.pose.to_world(pass.swims_to()) }
}

/// Whether a friend has brought a diver round: one who wakes by themself
/// wakes aboard.
fn revived(last: &Cue, cue: &Cue) -> bool {
    last.out.is_some_and(|steps| steps >= SURELY_OUT) && cue.out.is_none() && cue.wet()
}

/// How fast one in the water goes, beside the fastest they swim.
fn effort(cue: &Cue) -> f32 {
    if cue.wet() && cue.out.is_none() { cue.vel.length() / cue.swims.max(1.0) } else { 0.0 }
}

/// How far the right arm is raised for what a diver holds.
fn held(cue: &Cue) -> f32 {
    f32::from(u8::from(cue.tool.is_some()))
}

/// One who is out cold turns slowly as they drift.
fn spun(cue: &Cue) -> f32 {
    cue.out.map_or(0.0, |steps| steps as f32 * 0.002)
}

/// One who is seen on the other side of a wall from where the game has them:
/// their middle in the world if they are still in the water, their feet in the
/// hull's frame if still in its rooms; the way they lie in the one and the way
/// they face in the other.
pub(crate) struct Passing {
    pub pass: Pass,
    pub pos: Vec3,
    look: (f32, f32),
    faces: f32,
}

/// Every member's figure; None for one who is not here.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Motions([Option<Motion>; MEMBERS]);

impl Motions {
    /// How the wheel of a craft is held, by whoever is at it or was last.
    pub(crate) fn wheel(&self, craft: u32) -> Vec2 {
        let held = self.0.iter().flatten().filter(|motion| motion.helm == Some(craft));
        held.map(|motion| motion.steer).fold(Vec2::ZERO, |a, b| if b.length() > a.length() { b } else { a })
    }

    /// One step on, to where the crew is now.
    pub(crate) fn follow(&mut self, cues: &[Option<Cue>; MEMBERS]) {
        let was = self.0.each_ref().map(|motion| motion.as_ref().map(|motion| motion.last));
        for (motion, cue) in self.0.iter_mut().zip(cues) {
            *motion = match (motion.take(), cue) {
                (Some(mut motion), Some(cue)) => {
                    motion.step(cue);
                    Some(motion)
                }
                (None, Some(cue)) => Some(Motion::settled(cue)),
                (_, None) => None,
            };
        }
        // The state does not say who revived them. It is who holds `use`; or,
        // heard of after they let it go, whoever of those near faces them most.
        for (mate, (was, cue)) in was.iter().zip(cues).enumerate() {
            let (Some(was), Some(cue)) = (was, cue) else { continue };
            if !revived(was, cue) {
                continue;
            }
            let by = (cues.iter().enumerate())
                .filter(|(friend, _)| *friend != mate)
                .filter_map(|(friend, by)| by.filter(|by| by.wet() && by.out.is_none()).map(|by| (friend, by)))
                .filter(|(_, by)| (cue.pos - by.pos).length() < REACHED)
                .map(|(friend, by)| {
                    let way = unit(cue.pos - by.pos);
                    (friend, way, facing(by.heading, by.tilt).dot(way) + if by.uses { 2.0 } else { 0.0 })
                })
                .max_by(|(_, _, a), (_, _, b)| a.total_cmp(b));
            if let Some((friend, way, _)) = by
                && let Some(motion) = &mut self.0[friend]
            {
                (motion.reaches, motion.reaches_to) = (REACH, way);
                if motion.reach == 0.0 {
                    motion.reach_to = way;
                }
            }
        }
    }
}

impl World {
    /// What every diver who is here does now, for their figures.
    fn cue(&self, diver: &Diver) -> Cue {
        let (heading, tilt) = self.view_of(diver.member);
        let out = (diver.out > 0).then(|| self.tuning.diver.out.saturating_sub(diver.out));
        let aboard = match diver.at {
            At::Deck { craft } => self.crafts.aboard(craft),
            _ => None,
        };
        let rungs = aboard.and_then(|aboard| aboard.rooms(|deck, _, _| deck.climbed(diver.pos)).flatten());
        let side = aboard.and_then(|aboard| match aboard {
            Aboard::Craft(craft) if !aboard.roomy() => Side::of(craft, diver.pos),
            _ => None,
        });
        let gates = match (diver.at, &aboard) {
            (At::Water, _) => self.gates_near(diver.pos),
            (_, Some(aboard)) if aboard.roomy() => [self.gate(aboard, diver.pos, false), None, None],
            _ => [None; GATES],
        };
        let shares = match diver.at {
            At::Helm { .. } if self.rides(diver.member).is_some() => wholly(Pose::Ride),
            At::Helm { .. } | At::Guns { .. } | At::Mount { .. } => wholly(Pose::Helm),
            At::Deck { .. } if rungs.is_some() => wholly(Pose::Climb),
            At::Deck { .. } if diver.vel.z != 0.0 => wholly(Pose::Leap),
            At::Deck { .. } => afoot(diver.vel.ground().length()),
            At::Ashore if out.is_some() => wholly(Pose::Limp),
            At::Ashore if diver.vel.z != 0.0 => wholly(Pose::Leap),
            At::Ashore => wholly(Pose::Waddle),
            At::Water if out.is_some() => wholly(Pose::Limp),
            At::Water => {
                // Only one who goes the way they look lies down to swim.
                let ahead = pointing(heading, tilt).inverse().apply(diver.vel).x;
                let swims = smooth((ahead - SWIMS.0) / (SWIMS.1 - SWIMS.0));
                let mut shares = wholly(Pose::Swim);
                shares[Pose::Swim as usize] = swims;
                shares[Pose::Tread as usize] = 1.0 - swims;
                shares
            }
        };
        let biter = (self.life.creatures.iter())
            .filter(|_| diver.at == At::Water)
            .map(|creature| (creature.pos - diver.pos, self.tuning.life.breed(creature.kind).radius))
            .filter(|(way, radius)| way.length() < BITER + radius)
            .min_by(|(a, _), (b, _)| a.length().total_cmp(&b.length()))
            .map(|(way, _)| unit(way));
        let work = self.work(diver);
        Cue {
            at: diver.at,
            pos: diver.pos,
            vel: diver.vel,
            heading,
            tilt,
            turn: aboard.map_or(Turn3::default(), |aboard| aboard.pose(self.tick).turn),
            faces: diver.heading,
            swims: diver.gear(&self.tuning).swim,
            stride: diver.stride,
            shares,
            tool: self.in_hand(diver, work),
            weapon: World::weapon(diver),
            wait: self.tuning.supply.hands.of(diver.kit.worn.at(Slot::Weapon)).wait,
            wait_left: diver.kit.strike_wait,
            health: diver.health,
            out,
            uses: diver.input.held(crate::USE),
            biter,
            rungs,
            side,
            gates,
            work,
            steers: work::steers(diver),
            carries: diver.kit.pack.lines().map(|(_, count)| count).sum(),
            grade: if diver.at == At::Ashore { shore::lies(diver.pos) } else { Vec2::ZERO },
        }
    }

    pub(crate) fn cues(&self) -> [Option<Cue>; MEMBERS] {
        std::array::from_fn(|index| {
            let diver = &self.crew.divers[index];
            diver.here().then(|| self.cue(diver))
        })
    }

    /// The weapon a diver wears, or the knife of one with none.
    fn weapon(diver: &Diver) -> Tool {
        match diver.kit.worn.at(Slot::Weapon) {
            None => Tool::Knife,
            Some(Good::BoltGun) => Tool::BoltGun,
            Some(Good::ShockLance) => Tool::ShockLance,
            Some(Good::BrimstoneGun) => Tool::Brimstone,
            Some(_) => Tool::RailSpear,
        }
    }

    /// What a diver has in their right hand: a welder at a breach, the builder
    /// while they build; in the water the cutter while they cut, and their
    /// weapon else and while they strike.
    fn in_hand(&self, diver: &Diver, work: Option<Work>) -> Option<Tool> {
        if diver.out > 0 {
            return None;
        }
        match work {
            Some(Work::Weld { .. }) => Some(Tool::Welder),
            Some(Work::Cut) => Some(Tool::Cutter),
            Some(_) => None,
            None if diver.build.is_some() => Some(Tool::Builder),
            None => (diver.at == At::Water).then(|| World::weapon(diver)),
        }
    }

    /// Where the tip of a member's cutter is seen to be, while they cut. For
    /// the frame alone.
    pub(crate) fn cutter_tip(&self, member: u8) -> Option<Vec3> {
        if self.crew.get(member).at != At::Water {
            return None;
        }
        let (at, turn, stance) = self.figure(member);
        figure::tool_tip(at, turn, &stance).filter(|_| stance.tool == Some(Tool::Cutter) && stance.hold > 0.5)
    }

    /// The doors that are open for anyone. For the frame alone.
    pub(crate) fn hatch_doors(&self) -> Vec<Doors> {
        let mut doors = Vec::new();
        self.motions.show(&mut doors, |motions, doors| {
            doors.extend(motions.0.iter().flatten().filter_map(|motion| motion.doors));
        });
        doors
    }

    /// Where a member is seen who is on the other side of a hatch's wall from
    /// where the game has them, and the way through it. For the frame alone.
    pub(crate) fn passing(&self, member: u8) -> Option<Passing> {
        let at = self.crew.get(member).at;
        let mut passing = None;
        self.motions.show(&mut passing, |motions, passing| {
            let motion = motions.0[usize::from(member) - 1].as_ref().filter(|motion| motion.last.at == at);
            *passing = motion.and_then(|motion| {
                let pass = motion.pass.filter(Pass::before)?;
                let seen = &motion.seen;
                Some(Passing { pass, pos: seen.pos, look: (seen.heading, seen.tilt), faces: motion.faces })
            });
        });
        passing
    }

    /// The way through a hatch that a member is on, for one who is seen in the
    /// water before it, and how much of it is left there, 1 to 0. For the frame
    /// alone.
    pub(crate) fn by_hatch(&self, member: u8) -> Option<(Pass, f32)> {
        let mut by = None;
        self.motions.show(&mut by, |motions, by| {
            let pass = motions.0[usize::from(member) - 1].as_ref().and_then(|motion| motion.pass);
            *by = pass.and_then(|pass| match pass.leaves {
                false => pass.before().then_some((pass, 1.0)),
                true if pass.before() => None,
                true => pass.swims_out().map(|left| (pass, left)),
            });
        });
        by
    }

    /// How dark it is for a member who goes through a wall, 0 to 1.
    pub(crate) fn dark(&self, member: u8) -> f32 {
        let mut dark = 0.0;
        self.motions.show(&mut dark, |motions, dark| {
            *dark = motions.0[usize::from(member) - 1].as_ref().and_then(|motion| motion.pass).map_or(0.0, |pass| pass.dark());
        });
        dark
    }

    /// The hull whose rooms a member's figure is in, or the craft whose deck it
    /// is on. For the frame alone.
    pub(crate) fn figure_aboard(&self, member: u8) -> Option<u32> {
        match self.passing(member) {
            Some(passing) => passing.pass.leaves.then_some(passing.pass.gate.hull),
            None => self.crew.get(member).aboard(),
        }
    }

    /// Where the feet of a member's figure are in the rooms it is in, in their
    /// frame. For the frame alone.
    pub(crate) fn figure_feet(&self, member: u8) -> Vec3 {
        let diver = self.crew.get(member);
        match self.passing(member) {
            Some(passing) => passing.pos,
            None => match diver.aboard().and_then(|id| self.crafts.aboard(id)) {
                Some(aboard) => diver.pos + aboard.pose(self.tick).turn.inverse().apply(self.figure_behind(member)),
                None => diver.pos,
            },
        }
    }

    /// Where the head of a member's figure is in the world, about which their
    /// own eye is. For the frame alone.
    pub(crate) fn figure_head(&self, member: u8) -> Vec3 {
        match self.passing(member) {
            Some(Passing { pass, pos, .. }) if pass.leaves => {
                pass.gate.pose.to_world(pos + vec3(0.0, 0.0, crate::crew::HEAD))
            }
            Some(Passing { pos, .. }) => {
                let (heading, tilt) = self.view_of(member);
                pos + facing(heading, tilt) * 4.0 + vec3(0.0, 0.0, 2.0)
            }
            None => self.head(member) + self.figure_behind(member) + self.rises(member),
        }
    }

    /// How far the head of one who has just stood up in the shallows, or begun
    /// to swim there, is seen from where it is to be. For the frame alone.
    fn rises(&self, member: u8) -> Vec3 {
        let diver = self.crew.get(member);
        let to = match diver.at {
            At::Water => 0.0,
            At::Ashore => 1.0,
            _ => return Vec3::ZERO,
        };
        let mut up = to;
        self.motions.show(&mut up, |motions, up| {
            if let Some(motion) = motions.0[usize::from(member) - 1].as_ref().filter(|motion| motion.last.at == diver.at) {
                *up = motion.up;
            }
        });
        let swims = facing(diver.heading, diver.tilt) * 4.0 + vec3(0.0, 0.0, 2.0);
        (vec3(0.0, 0.0, HEAD - MIDDLE) - swims) * (up - to)
    }

    /// How far one is up on their feet ashore, 0 to 1. For the frame alone.
    pub(crate) fn stands_ashore(&self, member: u8) -> f32 {
        let mut up = share(self.crew.get(member).at == At::Ashore);
        self.motions.show(&mut up, |motions, up| {
            if let Some(motion) = &motions.0[usize::from(member) - 1] {
                *up = motion.up;
            }
        });
        up
    }

    /// The place about which a member's own eye is, for one seen in the water:
    /// their head, but for one who swims in by a hatch, whose eye stays where
    /// it was and looks after them. For the frame alone.
    pub(crate) fn eye_root(&self, member: u8) -> Vec3 {
        match self.passing(member) {
            Some(Passing { pass, .. }) if !pass.leaves => {
                let (heading, tilt) = self.view_of(member);
                let (heading, tilt) = (heading + pass.turned.0, tilt + pass.turned.1);
                pass.gate.pose.to_world(pass.from) + facing(heading, tilt) * 4.0 + vec3(0.0, 0.0, 2.0)
            }
            _ => self.under_the_roof(member, self.figure_head(member)),
        }
    }

    /// The head of one in the boat's wheelhouse, under its roof: up on a desk there it
    /// is in it.
    fn under_the_roof(&self, member: u8, head: Vec3) -> Vec3 {
        let Some(home) = self.crafts.tender() else {
            return head;
        };
        if self.figure_aboard(member) != Some(home.id) || boat::in_the_house(self.figure_feet(member)) == 0.0 {
            return head;
        }
        let pose = home.pose(self.tick);
        let at = pose.to_local(head);
        if at.z <= boat::EYE_IN_HOUSE { head } else { pose.to_world(at.ground().at_height(boat::EYE_IN_HOUSE)) }
    }

    /// The lamp of a member as it is seen in the water, or None for one who is out of
    /// it. The game has one who goes through a hatch or over a rail on the other side at
    /// once: their lamp stays with the figure, and goes out in the dark of the wall or as
    /// they climb. For the frame alone. `own` is for the one whose eye it is, who sees
    /// it point where they look at once.
    pub(crate) fn lamp_held(&self, member: u8, own: bool) -> Option<Held> {
        let diver = self.crew.get(member);
        let look = self.view_of(member);
        let share = 1.0 - self.dark(member);
        if let Some(Passing { pass, pos, .. }) = self.passing(member) {
            // They swim in by the way they looked, which the game has turned.
            let look = (look.0 + pass.turned.0, look.1 + pass.turned.1);
            let head = pos + facing(look.0, look.1) * 4.0 + vec3(0.0, 0.0, 2.0);
            return (!pass.leaves).then_some(Held { head, look, share });
        }
        let (mut eased, mut climbs) = (look, 1.0);
        self.motions.show(&mut (&mut eased, &mut climbs), |motions, (eased, climbs)| {
            if let Some(motion) = motions.0[usize::from(member) - 1].as_ref().filter(|motion| motion.last.at == diver.at) {
                **eased = motion.lamp;
                **climbs = if motion.haul.is_some() { motion.going.haul.part } else { 1.0 };
            }
        });
        let head = self.figure_head(member);
        match diver.at {
            At::Water | At::Ashore => Some(Held { head, look: if own { look } else { eased }, share }),
            _ => (climbs < 1.0).then_some(Held { head, look: eased, share: 1.0 - climbs }),
        }
    }

    /// How far a member's figure is from where they are, in the world: one who
    /// has just come aboard is still on their way up. For the frame alone.
    pub(crate) fn figure_behind(&self, member: u8) -> Vec3 {
        let diver = self.crew.get(member);
        match self.passing(member) {
            Some(Passing { pass, pos, .. }) if pass.leaves => {
                return pass.gate.pose.to_world(pos + vec3(0.0, 0.0, crate::crew::MIDDLE)) - diver.pos;
            }
            Some(Passing { pos, .. }) => return pos - self.body(member),
            None => {}
        }
        let mut behind = Vec3::ZERO;
        self.motions.show(&mut behind, |motions, behind| {
            if let Some(motion) = motions.0[usize::from(member) - 1].as_ref().filter(|motion| motion.last.at == diver.at) {
                *behind = motion.behind;
            }
        });
        match diver.aboard().and_then(|id| self.crafts.aboard(id)) {
            Some(aboard) if behind != Vec3::ZERO => aboard.pose(self.tick).turn.apply(behind),
            _ => behind,
        }
    }

    /// A member's figure as it is drawn now: where it is, how it is turned and
    /// how it stands, as `figure::draw` takes them. For the frame, and for an
    /// example or a test that looks at one: nothing in a step may read it.
    pub fn figure(&self, member: u8) -> (Vec3, Turn3, Stance) {
        let diver = self.crew.get(member);
        let cue = self.cue(diver);
        let mut motion = None;
        self.motions.show(&mut motion, |motions, motion| {
            *motion = motions.0[usize::from(member) - 1].clone().filter(|motion| motion.last.at == cue.at);
        });
        // A state just made, or one put back, has no motion yet.
        let motion = motion.unwrap_or_else(|| Motion::settled(&cue));

        let mut stance = Stance::new(Pose::Stand, 0);
        stance.shares = motion.shares;
        stance.going = motion.going;
        stance.wet = cue.wet();
        stance.fins = cue.alone().is_some();
        let rises = Turn3::about_z(-cue.heading - stance.going.way).apply(motion.grade.at_height(0.0));
        stance.going.ground = rises.ground();
        (stance.tool, stance.hold) = (motion.tool, motion.hold);
        stance.aim = cue.tilt.clamp(-0.6, 0.6);
        stance.both = smooth(motion.both);
        (stance.nod, stance.bends) = motion.bends;
        stance.drift = motion.drift;
        stance.gun = self.gun_way(diver, stance.wet);
        stance.burns = self.burns(diver);
        let [lean, roll, twist, limbs] = motion.knock;
        let swims = stance.share(Pose::Swim);
        // They bank into a turn, and lean the way they are carried.
        let bank = motion.turning * -4.0 * mix(0.4, 1.0, swims) - motion.drift.y * mix(0.3, 0.15, swims);
        stance.knock = Knock { lean, roll: roll + bank, twist, limbs };
        if let Some(strike) = motion.strike {
            stance.blow = self.tuning.moves.blow(strike.tool, strike.since as f32).faded(strike.shows);
        }

        if let Some(Passing { pass, pos, look: (heading, tilt), faces }) = self.passing(member) {
            stance.wet = !pass.leaves;
            stance.tool = None;
            return match pass.leaves {
                true => (pass.gate.pose.to_world(pos), pass.gate.pose.turn * Turn3::about_z(faces), stance),
                false => (pos, pointing(heading, tilt * swims), stance),
            };
        }
        match diver.aboard().and_then(|id| self.crafts.aboard(id)) {
            Some(craft) => {
                let pose = craft.pose(self.tick);
                stance.look = motion.look;
                let (feet, own) = (diver.pos + motion.behind, Turn3::about_z(motion.faces));
                motion.puts_hands(&mut stance, (feet, own, figure::STOOD), self.tick);
                (pose.to_world(feet), pose.turn * own, stance)
            }
            None => {
                let turn = pointing(cue.heading + motion.spin, cue.tilt * swims);
                stance.reach = smooth(motion.reach);
                stance.reach_to = turn.inverse().apply(motion.reach_to);
                let at = diver.pos + motion.behind;
                motion.puts_hands(&mut stance, (at, turn, 0.0), self.tick);
                // One who stands up is still tipped the way they swam: their hips
                // are over their feet all the same.
                let over = vec3(0.0, 0.0, if diver.at == At::Ashore { figure::STOOD } else { 0.0 });
                (at + over - turn.apply(over), turn, stance)
            }
        }
    }
}
