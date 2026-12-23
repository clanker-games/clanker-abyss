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

use std::f32::consts::PI;

use engine::prelude::*;

use crate::World;
use crate::crew::{At, Diver, MEMBERS};
use crate::figure::{Knock, Pose, Shares, Stance, Tool, wholly};
use crate::gait::{self, Going};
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
}

impl Cue {
    /// A way in the world in the diver's own frame: ahead, to their right, up.
    fn local(&self, way: Vec3) -> Vec3 {
        Turn3::about_z(-self.heading).apply(way)
    }

    fn wet(&self) -> bool {
        self.at == At::Water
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
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Motion {
    last: Cue,
    shares: Shares,
    hold: f32,
    /// Their rounds, and how winded they are, 0 to 1.
    going: Going,
    winded: f32,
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
            going: Going { phase: rounds, breath: rounds, kick: effort(cue), pace, way },
            winded: 0.0,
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

    /// One step on in their strokes or their steps, and their breath.
    fn go_round(&mut self, last: &Cue, cue: &Cue, walks: Vec2) {
        let walking = self.shares[Pose::Walk as usize];
        let going = &mut self.going;
        // They kick hardest as they set off.
        let gains = (effort(cue) - effort(last)).max(0.0);
        let kick = if last.wet() { effort(cue) + gains * 14.0 } else { effort(cue) };
        going.kick = mix(going.kick, kick.min(1.5), 0.12);

        // Their legs turn at once while they stand, where it does not show,
        // and little by little as they go. They turn through ahead and never
        // round behind: the trunk goes a part of the way with them, and a way
        // a whole turn off is another to it.
        let (way, pace) = legs(walks, going.pace < -2.0);
        if pace != 0.0 && walking < 0.2 {
            going.way = way;
        } else if pace != 0.0 {
            going.way += ((way - going.way) * 0.2).clamp(-TURN, TURN);
        }
        going.pace = mix(going.pace, pace, 0.2);

        let round = if cue.wet() {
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
        let woke = last.out.is_some() && cue.out.is_none();
        let put = last.wet() && cue.wet() && (cue.pos - last.pos).length() > JUMP;
        if put || (woke && !cue.wet()) {
            *self = Motion::settled(cue);
            return;
        }

        let ease = if cue.out.is_some() || self.shares[Pose::Limp as usize] > 0.3 { EASE_LIMP } else { EASE };
        let walks = cue.walks(Some(&last));
        let shares = if matches!(cue.at, At::Deck { .. }) { afoot(walks.length()) } else { cue.shares };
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
            *motion = match (*motion, cue) {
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
        let shares = match diver.at {
            At::Helm { .. } | At::Guns { .. } => wholly(Pose::Helm),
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

    /// A member's figure as it is drawn now: where it is, how it is turned and
    /// how it stands, as `figure::draw` takes them. For the frame, and for an
    /// example or a test that looks at one: nothing in a step may read it.
    pub fn figure(&self, member: u8) -> (Vec3, Turn3, Stance) {
        let diver = self.crew.get(member);
        let cue = self.cue(diver);
        let mut motion = None;
        self.motions.show(&mut motion, |motions, motion| {
            *motion = motions.0[usize::from(member) - 1].filter(|motion| motion.last.at == cue.at);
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
                let own = if matches!(diver.at, At::Deck { .. }) { diver.heading } else { 0.0 };
                (pose.to_world(diver.pos), pose.turn * Turn3::about_z(own), stance)
            }
            None => {
                let turn = pointing(cue.heading + motion.spin, cue.tilt * swims);
                stance.reach = smooth(motion.reach);
                stance.reach_to = turn.inverse().apply(motion.reach_to);
                (diver.pos, turn, stance)
            }
        }
    }
}
