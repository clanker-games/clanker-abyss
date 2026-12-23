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

use crate::World;
use crate::craft::{Aboard, Craft, Does};
use crate::crew::{At, Diver, MEMBERS};
use crate::figure::{Knock, Pose, Shares, Stance, Tool, wholly};
use crate::gait::{self, Climb, Going};
use crate::haul::{Haul, Way};
use crate::supply::gear::Slot;
use crate::supply::goods::Good;
use crate::ways::{between, facing, mix, pointing, smooth, unit, wrapped};

/// The share of the way to a new pose a figure goes in a step, and to and
/// from being out cold, which is slower.
const EASE: f32 = 0.14;
const EASE_LIMP: f32 = 0.055;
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
const FELT: i32 = 3;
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
}

/// The way aboard a boat: where one comes to stand, which way out from there
/// they came, and what they went up.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Side {
    to: Vec3,
    out: Vec3,
    way: Way,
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
    fn place(&self, part: f32) -> Vec3 {
        let (out, up) = self.way.place(part);
        self.to + self.out * out + vec3(0.0, 0.0, up)
    }
}

impl Cue {
    /// A way in the world in the diver's own frame: ahead, to their right, up.
    fn local(&self, way: Vec3) -> Vec3 {
        Turn3::about_z(-self.heading).apply(way)
    }

    fn wet(&self) -> bool {
        self.at == At::Water
    }

    /// Whether they are on a deck with nothing under their feet: one who
    /// stands has no speed up or down at all.
    fn aloft(&self) -> bool {
        matches!(self.at, At::Deck { .. }) && self.vel.z != 0.0
    }

    fn climb(&self, still: bool) -> Climb {
        let (at, high) = self.rungs.unwrap_or((0.0, 26.0));
        Climb::on(at, high, still)
    }

    /// The way their body faces aboard.
    fn turned(&self) -> f32 {
        if self.rungs.is_some() { TO_LADDER } else { self.faces }
    }

    /// How fast a diver on their feet goes ahead and to their right, by the
    /// way they have made since `last`: a wall may stop one who walks.
    fn walks(&self, last: Option<&Cue>) -> Vec2 {
        if !matches!(self.at, At::Deck { .. }) {
            return Vec2::ZERO;
        }
        let most = self.vel.ground().length();
        let went = match last.filter(|last| last.at == self.at) {
            Some(last) => (self.pos - last.pos) * (1.0 / DT),
            None => self.vel,
        };
        let went = Turn3::about_z(-self.faces).apply(went).ground();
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
    /// The way the diver has gone since, each place with the speed there, and
    /// how far along it the figure is; and what they were seen to do last.
    trail: Vec<(Vec3, Vec3)>,
    along: f32,
    seen: Cue,
    /// How they go through the water, in their own frame, as shares of
    /// [`SPEED`], and how fast they turn, both a little late.
    drift: Vec3,
    turning: f32,
    /// What throws them about, and how fast each part of it goes.
    knock: [f32; 4],
    speed: [f32; 4],
    /// How far one who is out cold has turned from where they faced.
    spin: f32,
    strike: Option<Strike>,
    /// The steps left to hold a hand out and the way to whom, in the world;
    /// and how far out it is, 0 to 1, and which way.
    reaches: u32,
    reaches_to: Vec3,
    reach: f32,
    reach_to: Vec3,
}

impl Motion {
    /// A figure already doing what it does.
    fn settled(cue: &Cue) -> Motion {
        let walks = cue.walks(None);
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
            },
            winded: 0.0,
            faces: cue.turned(),
            look: 0.0,
            sinks: 0.0,
            haul: None,
            behind: Vec3::ZERO,
            trail: Vec::new(),
            along: 0.0,
            seen: *cue,
            drift: if cue.wet() { cue.local(cue.vel) * (1.0 / SPEED) } else { Vec3::ZERO },
            turning: 0.0,
            knock: [0.0; 4],
            speed: [0.0; 4],
            spin: spun(cue),
            strike: Strike::of(cue),
            reaches: 0,
            reaches_to: Vec3::ZERO,
            reach: 0.0,
            reach_to: Vec3::ZERO,
        }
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
            let behind = if last.wet() { self.behind } else { last.turn.apply(self.behind) };
            let far = behind.length();
            self.behind = match cue.wet() && far > 0.05 {
                true => behind * (1.0 - (far * SWEPT.0).min(SWEPT.1) / far),
                false => Vec3::ZERO,
            };
            self.haul = None;
            self.trail.clear();
            return *cue;
        }
        // One who comes out of the water where a boat's ladder leads climbed it.
        if let Some(side) = cue.side.filter(|_| last.wet() && last.out.is_none()) {
            self.haul = Some(side);
            self.going.haul = Haul { way: side.way, part: 0.0 };
            // Both hands go to it, whatever was in them.
            self.hold = 0.0;
            let (end, along) = (side.place(1.0), side.out * -OFF);
            (self.trail, self.along) = (vec![(end, along)], 0.0);
            self.goes_by(side.to, along);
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
        self.goes_by(cue.pos, cue.vel);
        if let Some(side) = self.haul {
            self.behind = side.place(self.going.haul.part) - cue.pos;
            self.haul = self.haul.filter(|_| self.going.haul.part < 1.0);
            return Cue { pos: side.place(1.0), vel: Vec3::ZERO, ..*cue };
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
        let ((from, _), (to, vel)) = (self.trail[0], self.trail[1]);
        let pos = from + (to - from) * self.along;
        self.behind = pos - cue.pos;
        Cue { pos, vel: (vel.ground() * faster).at_height(vel.z), ..*cue }
    }

    /// The diver has gone on to a place.
    fn goes_by(&mut self, pos: Vec3, vel: Vec3) {
        let Some((from, _)) = self.trail.last().copied() else { return };
        let way = pos - from;
        // One who stands leaves nothing to catch up with.
        if way.length() < 0.01 {
            return;
        }
        // One place for a step, however fast, and more for steps not seen.
        let apart = (vel.length() * DT * 1.1).max(APART);
        let steps = (way.length() / apart).ceil().clamp(1.0, 40.0);
        self.trail.extend((1..=steps as u32).map(|step| (from + way * (step as f32 / steps), vel)));
    }

    /// One step on aboard: up a ladder, off the ground and back on it.
    fn go_aboard(&mut self, last: &Cue, cue: &Cue) {
        // Their body turns to what they climb, and back to the way they look,
        // with which it goes at once when it is there.
        let climbs = match self.haul {
            Some(side) if self.going.haul.part < 0.7 => Some(trig::atan2(-side.out.y, -side.out.x)),
            _ => cue.rungs.map(|_| TO_LADDER),
        };
        self.faces = match climbs {
            Some(way) if self.going.haul.part == 0.0 => way,
            Some(way) => self.faces + (wrapped(way - self.faces) * EASE_CLIMB).clamp(-TURN, TURN),
            None => cue.faces + wrapped(self.faces - last.faces) * (1.0 - EASE_CLIMB),
        };
        // The head turns to what they look at, by little and little: what is
        // behind them is as near by the one shoulder as by the other.
        let look = if cue.rungs.is_some() { wrapped(cue.faces - self.faces).clamp(-LOOKS, LOOKS) } else { 0.0 };
        self.look = mix(self.look, look, EASE_LOOK);
        if let Some((at, _)) = cue.rungs {
            self.going.climb = match last.rungs {
                Some((was, _)) => self.going.climb.toward(cue.climb((at - was).abs() < 0.05)),
                None => cue.climb(false),
            };
        }

        let going = &mut self.going;
        let deck = matches!(cue.at, At::Deck { .. });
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
        let walking = self.shares[Pose::Walk as usize] + self.shares[Pose::Leap as usize];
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
        let put = last.wet() && cue.wet() && (cue.pos - last.pos).length() > JUMP;
        if put || (woke && !cue.wet()) {
            *self = Motion::settled(cue);
            return;
        }

        let ease = if cue.out.is_some() || self.shares[Pose::Limp as usize] > 0.3 { EASE_LIMP } else { EASE };
        // From here on it is what they are seen to do that counts, which is late
        // on a deck they have just come up to and the same anywhere else.
        self.seen = self.come_aboard(&last, cue);
        let (last, cue) = (seen, &self.seen.clone());
        self.go_aboard(&last, cue);
        let hauls = self.haul.filter(|_| self.going.haul.part < 0.9);
        let walks = cue.walks(Some(&last));
        let (shares, ease) = match cue.at {
            At::Deck { .. } if cue.rungs.is_some() => (cue.shares, EASE_CLIMB),
            At::Deck { .. } if hauls.is_some() => (wholly(Pose::Haul), if self.going.haul.part == 0.0 { 1.0 } else { EASE }),
            At::Deck { .. } if cue.aloft() => (wholly(Pose::Leap), EASE_LEAP),
            At::Deck { .. } => (afoot(walks.length()), if self.shares[Pose::Leap as usize] > 0.2 { EASE_LEAP } else { ease }),
            _ => (cue.shares, ease),
        };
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
        // Another thing in the hand comes up from below.
        if cue.tool.is_some() && last.tool.is_some() && cue.tool != last.tool {
            self.hold *= 0.45;
        }
        self.hold = mix(self.hold, held(cue), 0.2);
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
        for (knock, speed) in self.knock.iter_mut().zip(&mut self.speed) {
            *speed -= *knock * SPRING + *speed * DAMP;
            *knock = (*knock + *speed).clamp(-0.9, 0.9);
        }
        self.reaches = if cue.wet() && cue.out.is_none() { self.reaches.saturating_sub(1) } else { 0 };
        self.reach = if self.reaches > 0 { self.reach + REACH_OUT } else { self.reach - REACH_IN }.clamp(0.0, 1.0);
        self.reach_to = unit(between(self.reach_to, self.reaches_to, 0.2));
    }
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

/// Every member's figure; None for one who is not here.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Motions([Option<Motion>; MEMBERS]);

impl Motions {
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
        let shares = match diver.at {
            At::Helm { .. } | At::Guns { .. } => wholly(Pose::Helm),
            At::Deck { .. } if rungs.is_some() => wholly(Pose::Climb),
            At::Deck { .. } if diver.vel.z != 0.0 => wholly(Pose::Leap),
            At::Deck { .. } => afoot(diver.vel.ground().length()),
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
            tool: self.in_hand(diver),
            weapon: World::weapon(diver),
            wait: self.tuning.supply.hands.of(diver.kit.worn.at(Slot::Weapon)).wait,
            wait_left: diver.kit.strike_wait,
            health: diver.health,
            out,
            uses: diver.input.held(crate::USE),
            biter,
            rungs,
            side,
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
            Some(_) => Tool::RailSpear,
        }
    }

    /// What a diver has in their right hand: in the water, the cutter while
    /// they cut, and their weapon else and while they strike.
    fn in_hand(&self, diver: &Diver) -> Option<Tool> {
        if diver.at != At::Water || diver.out > 0 {
            return None;
        }
        let cuts = diver.holds(crate::MINE) && diver.kit.strike_wait == 0;
        Some(if cuts { Tool::Cutter } else { World::weapon(diver) })
    }

    /// How far a member's figure is from where they are, in the world: one who
    /// has just come aboard is still on their way up. For the frame alone.
    pub(crate) fn figure_behind(&self, member: u8) -> Vec3 {
        let diver = self.crew.get(member);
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
        (stance.tool, stance.hold) = (cue.tool, motion.hold);
        stance.aim = cue.tilt.clamp(-0.6, 0.6);
        stance.drift = motion.drift;
        let [lean, roll, twist, limbs] = motion.knock;
        let swims = stance.share(Pose::Swim);
        // They bank into a turn, and lean the way they are carried.
        let bank = motion.turning * -4.0 * mix(0.4, 1.0, swims) - motion.drift.y * mix(0.3, 0.15, swims);
        stance.knock = Knock { lean, roll: roll + bank, twist, limbs };
        if let Some(strike) = motion.strike {
            stance.blow = self.tuning.moves.blow(strike.tool, strike.since as f32).faded(strike.shows);
        }

        match diver.aboard().and_then(|id| self.crafts.aboard(id)) {
            Some(craft) => {
                let pose = craft.pose(self.tick);
                let own = if matches!(diver.at, At::Deck { .. }) { motion.faces } else { 0.0 };
                stance.look = motion.look * stance.share(Pose::Climb);
                (pose.to_world(diver.pos + motion.behind), pose.turn * Turn3::about_z(own), stance)
            }
            None => {
                let turn = pointing(cue.heading + motion.spin, cue.tilt * swims);
                stance.reach = smooth(motion.reach);
                stance.reach_to = turn.inverse().apply(motion.reach_to);
                (diver.pos + motion.behind, turn, stance)
            }
        }
    }
}
