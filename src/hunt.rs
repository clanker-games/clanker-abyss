//! What the crew does from the deck of the MARLIN, their fishing boat: the hunt they
//! start themselves.
//!
//! A pot of chum goes down on the winch's line, and what lives at that depth of the
//! zone comes for it, in waves, each once the last is beaten: [`answers`]. Two come
//! deeper. While a call is out, and a little longer, the boat is prey; at any other
//! time nothing minds her. A maw's heart on the same hook, let down in deep water, calls
//! one thing only.
//!
//! The crew stands to her [`crate::marlin::MOUNTS`]: a harpoon at the bow, whose line
//! holds what it strikes, a ball of glass under her keel with two barrels, which turns
//! all round, and the winch. Whoever steers has the harpoon while nobody stands to it,
//! and rolls depth charges off the stern; and whoever is in the ball creeps her along
//! while nobody steers. So one alone can fight her from either. Fitted with tubes, the
//! ball fires torpedoes too. What dies near her is gaffed aboard, straight into the
//! crew's stores.
//!
//! Shots are straight lines from the muzzle to what lies under the cross, a little
//! ahead of what swims: the eye is over the harpoon, or in the middle of the ball, and
//! water and waves do not bend them.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::arms;
use crate::craft::fit::Fitting;
use crate::craft::{Craft, CraftKind, Part};
use crate::crew::{At, Prompt};
use crate::life::{Kind, Mood, Prey, Quarry};
use crate::marlin::{self, BALL, BALL_DOWN, BARRELS, GUNS, HARPOON, MOUNTS, TUBES, WINCH};
use crate::pieces;
use crate::seabed::{self, CEILING, Zone};
use crate::squid::{EYE_WIDE, EYE_WORTH};
use crate::supply::goods::Good;
use crate::supply::stock::Stock;
use crate::surface::swell;
use crate::vessels::VesselEvent;
use crate::water;
use crate::ways::{facing, heading_tilt, pointing, unit, wrapped};
use crate::{Event, FIRE, MINE, Place3, World};

// The numbers.

/// A gun of the deck.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GunTuning {
    /// Units a second a shot flies, and how far.
    pub speed: f32,
    pub reach: f32,
    /// The hits it takes from what it strikes, and the steps between two shots.
    pub damage: i32,
    pub wait: u32,
    /// How far it is heard under the water.
    pub heard: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HuntTuning {
    pub harpoon: GunTuning,
    /// The steps the harpoon's line holds, the units a second it draws in what it
    /// holds, by itself and with a hand at the reel, and the share of its speed that
    /// is left to what is held.
    pub line_holds: u32,
    pub line_draws: f32,
    pub line_reels: f32,
    pub line_slows: f32,
    /// The steps between two hurts of what is held, and the units a second that what is
    /// too heavy to draw in tows the boat at.
    pub line_hurts: u32,
    pub line_tows: f32,
    pub repeater: GunTuning,
    /// What a shot heats a repeater by, of 1000, and what it cools a step.
    pub heats: u32,
    pub cools: u32,
    /// A depth charge: how fast it sinks, how deep it bursts at the most, how near a
    /// creature it does before that, how far the blast reaches, the hits it takes at its
    /// middle and at its edge, the steps between two, and how far it is heard.
    pub charge_sinks: f32,
    pub charge_deep: f32,
    pub charge_near: f32,
    pub charge_reach: f32,
    pub charge_damage: i32,
    pub charge_edge: i32,
    pub charge_wait: u32,
    pub charge_heard: f32,
    /// The biogel a pot of chum takes, the units a second the winch runs, and how much
    /// line is out before anything hears it.
    pub chum: u32,
    pub winds: f32,
    pub calls_from: f32,
    /// The steps to the first wave, and from one beaten to the next; how many there
    /// are. Each swims in from out of sight, ten seconds or more.
    pub first: u32,
    pub between: u32,
    pub waves: u8,
    /// The steps the boat is still prey after the last of them.
    pub minded: u32,
    /// How far round where the last wave of a call was beaten nothing more comes for
    /// chum, and for how many steps.
    pub fished_round: f32,
    pub fished_for: u32,
    /// How far off what floats is gaffed, and the units a second it comes at.
    pub gaffs: f32,
    pub gaffed_at: f32,
    /// How deep the water is at the least that a maw's heart is worth letting down in,
    /// how much line it wants, and the steps it hangs there before it is found.
    pub bait_over: f32,
    pub bait_line: f32,
    pub bait_waits: u32,
}

// The state.

/// What hangs on the winch's line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Load {
    #[default]
    Nothing,
    Chum,
    Bait,
}

/// A gun as it stands: the way it points in the boat's frame, its heading and tilt; the
/// steps until it may fire again; and for a repeater how hot it is, of 1000, and
/// whether it is shut till it has cooled.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gun {
    pub aim: (f32, f32),
    pub wait: u32,
    pub heat: u32,
    pub shut: bool,
}

/// The harpoon's line, fast in a creature.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub creature: u32,
    pub left: u32,
    /// Whether a hand is at the reel this step.
    pub reeled: bool,
}

/// All that is worked from the deck of a MARLIN.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rig {
    pub guns: [Gun; GUNS],
    /// How far the ball is let down, from 0 to [`BALL_DOWN`], and the torpedoes in the
    /// tubes on it.
    pub drop: f32,
    pub tubes: u32,
    pub line: Option<Line>,
    /// How much of the winch's line is out, in units, and what is on it.
    pub out: f32,
    pub load: Load,
    /// The steps it has called for without a stop, 0 while it does not.
    pub calls: u32,
    /// The waves that have come for this load, the steps to the next, and those of the
    /// last that are still about.
    pub waves: u8,
    pub next: u32,
    pub called: Vec<Called>,
    /// How many of all that came were killed, and how many got away.
    pub beaten: u32,
    pub lost: u32,
    /// The best haul any of the waves promises.
    pub haul: u32,
    /// The steps the boat is still prey for.
    pub prey: u32,
    /// The steps until another charge may roll.
    pub charge_wait: u32,
}

/// One that came for the call, and where it was last.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Called {
    pub id: u32,
    pub since: u32,
}

impl Default for Rig {
    fn default() -> Rig {
        let gun = |n: usize| Gun { aim: (MOUNTS[n].faces, 0.0), wait: 0, heat: 0, shut: false };
        Rig {
            guns: std::array::from_fn(gun),
            drop: 0.0,
            tubes: 0,
            line: None,
            out: 0.0,
            load: Load::Nothing,
            calls: 0,
            waves: 0,
            next: 0,
            called: Vec::new(),
            beaten: 0,
            lost: 0,
            haul: 0,
            prey: 0,
            charge_wait: 0,
        }
    }
}

impl Rig {
    /// Whether a harpoon lies in the gun.
    pub fn loaded(&self) -> bool {
        self.guns[usize::from(HARPOON)].wait < 24
    }

    /// Put a load on the hook: the call for it begins anew.
    pub(crate) fn put_on(&mut self, load: Load, tuning: &HuntTuning) {
        self.load = load;
        self.waves = 0;
        self.next = if load == Load::Bait { tuning.bait_waits } else { tuning.first };
        (self.beaten, self.lost, self.haul) = (0, 0, 0);
    }

    /// Whether anything hunts for this call, or will.
    pub fn hunts(&self) -> bool {
        self.calls > 0 || !self.called.is_empty()
    }
}

/// What is on its way from a gun of the deck.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    Harpoon,
    Round,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shot {
    pub id: u32,
    pub sort: Sort,
    pub by: u8,
    pub craft: u32,
    pub pos: Vec3,
    /// Of length 1.
    pub way: Vec3,
    /// The units it still flies.
    pub left: f32,
}

/// A depth charge on its way down.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Charge {
    pub id: u32,
    pub pos: Vec3,
    pub vel: Vec3,
}

/// The hunt's part of the state beside each boat's own [`Rig`].
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Hunt {
    pub shots: Vec<Shot>,
    pub charges: Vec<Charge>,
    /// Where chum was fished out lately, and the step it was: nothing more comes for it
    /// there till a while has gone.
    pub fished: Vec<(Vec2, u32)>,
}

/// What happens on a hunt.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "does", rename_all = "snake_case")]
pub enum HuntEvent {
    /// A gun of the deck was fired.
    Shot { member: u8, sort: Sort, at: Place3 },
    /// A repeater is too hot to fire.
    Hot { craft: u32, at: Place3 },
    /// The harpoon's line holds a creature, or lets it go.
    Hooked { craft: u32, creature: u32, at: Place3 },
    Parted { craft: u32, at: Place3 },
    /// A depth charge rolled off.
    Rolled { member: u8, at: Place3 },
    /// The winch's line was loaded.
    Loaded { member: u8, load: Load, at: Place3 },
    /// The call went out, and a wave of so many came for it.
    Calling { craft: u32, at: Place3 },
    Answered { craft: u32, wave: u8, count: u32, at: Place3 },
    /// The last of them is beaten: what orbit pays for came aboard.
    Beaten { craft: u32, haul: u32, at: Place3 },
    /// What floated by the boat was gaffed into the stores.
    Gaffed { craft: u32, pieces: u32, at: Place3 },
    Mended { member: u8, craft: u32, at: Place3 },
}

impl HuntEvent {
    pub fn at(&self) -> Place3 {
        use HuntEvent as E;
        match *self {
            E::Shot { at, .. }
            | E::Hot { at, .. }
            | E::Hooked { at, .. }
            | E::Parted { at, .. }
            | E::Rolled { at, .. }
            | E::Loaded { at, .. }
            | E::Calling { at, .. }
            | E::Answered { at, .. }
            | E::Beaten { at, .. }
            | E::Gaffed { at, .. }
            | E::Mended { at, .. } => at,
        }
    }

    pub fn sound(&self) -> Option<&'static str> {
        use HuntEvent as E;
        Some(match self {
            // The drum that beats from then on says it.
            E::Calling { .. } => return None,
            E::Shot { sort: Sort::Harpoon, .. } => "harpoon",
            E::Shot { sort: Sort::Round, .. } => "repeater",
            E::Hot { .. } => "dry",
            E::Hooked { .. } => "hooked",
            E::Parted { .. } => "page_deny",
            E::Rolled { .. } => "splash_in",
            E::Loaded { .. } => "chum",
            E::Answered { .. } => "alerted",
            E::Beaten { .. } => "contract",
            E::Gaffed { .. } => "gather",
            E::Mended { .. } => "weld",
        })
    }
}

// What comes.

/// How deep a call is heard as one from the shallows, from the middle water, or from the
/// deep, in units.
const MIDDLE_WATER: f32 = 130.0;
const DEEP_WATER: f32 = 320.0;

/// What comes for a pot `deep` units down over a zone, in the wave of a number from 0:
/// each kind and how many of it; and the haul all three waves of it are worth. It is
/// sharks that come first of all, and more of them each time.
pub fn answers(zone: Zone, deep: f32, wave: u8) -> (Vec<(Kind, u32)>, u32) {
    let more = u32::from(wave);
    if deep >= DEEP_WATER {
        return match zone {
            Zone::Trench | Zone::Vents => (vec![(Kind::Maw, 1 + more.min(1)), (Kind::Lancer, more), (Kind::GreatShark, more / 2)], 6),
            _ => (vec![(Kind::Lancer, 2 + more), (Kind::GreatShark, more.min(1))], 4),
        };
    }
    if deep >= MIDDLE_WATER {
        return match zone {
            Zone::Reef | Zone::Lantern | Zone::Flats | Zone::Kelp => (vec![(Kind::Shark, 2 + more), (Kind::Coiler, more.min(1))], 2),
            _ => (vec![(Kind::Shark, 2 + more), (Kind::Lancer, 1 + more / 2)], 3),
        };
    }
    match zone {
        Zone::Reef | Zone::Lantern | Zone::Flats | Zone::Kelp => (vec![(Kind::Snapper, 2), (Kind::Shark, 1 + more)], 1),
        _ => (vec![(Kind::Shark, 2 + more), (Kind::Snapper, 1)], 2),
    }
}

/// What a maw's heart calls.
const GIANT: Kind = Kind::Squid;

/// The names of what comes, for the line at the winch.
fn names(zone: Zone, deep: f32) -> String {
    let (kinds, _) = answers(zone, deep, 2);
    let words: Vec<&str> = kinds.iter().filter(|(_, count)| *count > 0).map(|(kind, _)| many(*kind)).collect();
    words.join(", ")
}

const fn many(kind: Kind) -> &'static str {
    match kind {
        Kind::Snapper => "SNAPPERS",
        Kind::Lancer => "LANCERS",
        Kind::Maw => "MAWS",
        Kind::Coiler => "COILERS",
        Kind::Shark => "SHARKS",
        Kind::GreatShark => "A GREAT SHARK",
        _ => "SOMETHING",
    }
}

/// How fast the boat may go for a call to be heard.
const DRIFTS: f32 = 40.0;
/// How far from the boat what was called has got away.
const AWAY: f32 = 1200.0;
/// How far off the giant turns round again when it flees.
const BACK: f32 = 520.0;
/// How long one that was called may take before the next wave no longer waits for it.
const PATIENCE: u32 = 60 * 75;
/// How deep a wave comes in at the most, from however deep it was called: so that who
/// is on deck sees it come.
const RUNS_AT: f32 = 34.0;
/// The ball from which on what is on the line tows the boat, and is not drawn in.
const HEAVY: f32 = 16.0;
/// How near the hull the line draws what it holds.
const SHORT: f32 = 34.0;
/// How far along her middle line the balls of her are that are bitten, and how wide.
const BITTEN: [f32; 6] = [-46.0, -27.0, -8.0, 11.0, 30.0, 48.0];
const BITTEN_ROUND: f32 = 20.0;
/// The heat at which a repeater shuts, and opens again.
const TOO_HOT: u32 = 1000;
const COOLED: u32 = 380;

/// How far behind a gun, and over it, the eye of who stands to it is.
const EYE_BACK: f32 = 23.0;
const EYE_UP: f32 = 9.0;
/// The same behind the boat for who steers her.
const HELM_BACK: f32 = 165.0;
const HELM_OVER: f32 = 34.0;
const HELM_UP: f32 = 34.0;

/// Where a line meets a ball, how far along it.
fn meets(from: Vec3, way: Vec3, ball: Vec3, radius: f32) -> Option<f32> {
    let to = ball - from;
    let along = to.dot(way);
    let off = (to - way * along).length();
    (along >= -radius && off <= radius).then_some(along.max(0.0))
}

impl World {
    /// The eye of one who stands to a gun or the winch of a MARLIN, or steers her, and the
    /// way they look. It is told from the state alone, since shots go by it.
    pub fn deck_sight(&self, member: u8) -> Option<(Vec3, Vec3)> {
        let diver = self.crew.get(member);
        let craft = self.crafts.get(diver.aboard()?).filter(|craft| craft.kind == CraftKind::Marlin)?;
        let heading = wrapped(craft.heading + diver.heading);
        let ahead = facing(heading, diver.tilt);
        match diver.at {
            At::Mount { mount, .. } => {
                let pivot = MOUNTS.get(usize::from(mount))?.pivot;
                if mount == BALL {
                    // By their own eyes, in the middle of it.
                    let eye = craft.pose(self.tick).to_world(marlin::ball_eye(craft.rig.as_ref()?.drop));
                    return Some((eye, ahead));
                }
                let from = craft.pose(self.tick).to_world(pivot + vec3(0.0, 0.0, EYE_UP));
                let mut eye = from - ahead * EYE_BACK;
                eye.z = eye.z.max(swell(eye.ground(), self.tick) + 7.0);
                Some((eye, ahead))
            }
            At::Helm { .. } => {
                let from = craft.pos + vec3(0.0, 0.0, HELM_OVER);
                let mut eye = from - ahead * HELM_BACK + vec3(0.0, 0.0, HELM_UP);
                eye.z = eye.z.max(16.0);
                Some((eye, unit(from + ahead * 400.0 - eye)))
            }
            _ => None,
        }
    }

    /// What lies under the cross of one at a gun, for a shot from `muzzle` at a speed: a
    /// little ahead of a creature that swims there, or else the water.
    fn under_the_cross(&self, (eye, way): (Vec3, Vec3), muzzle: Vec3, speed: f32) -> Vec3 {
        let mut best: Option<(f32, Vec3)> = None;
        for creature in self.life.creatures.iter().filter(|creature| !creature.kind.calm()) {
            let radius = self.tuning.life.breed(creature.kind).radius;
            for (at, wide) in creature.balls(radius) {
                let Some(along) = meets(eye, way, at, wide + 3.0 + (at - eye).length() * 0.012) else { continue };
                if best.is_none_or(|(least, _)| along < least) {
                    let flies = (at - muzzle).length() / speed.max(1.0);
                    best = Some((along, at + creature.vel * flies));
                }
            }
        }
        if let Some((_, at)) = best {
            return at;
        }
        // From the deck, where the line goes into the water.
        let far = if eye.z > CEILING && way.z < -0.02 { ((eye.z - CEILING) / -way.z).min(460.0) } else { 460.0 };
        eye + way * far
    }

    /// The gun of a MARLIN that a member shoots with now, by its place in [`MOUNTS`]: the
    /// one they stand to, or the harpoon for who steers her while nobody stands to it.
    pub(crate) fn gun_of(&self, member: u8) -> Option<(u32, u8)> {
        let diver = self.crew.get(member);
        match diver.at {
            At::Mount { craft, mount } if mount != WINCH => Some((craft, mount)),
            At::Helm { craft } if self.crafts.get(craft).is_some_and(|craft| craft.kind == CraftKind::Marlin) => {
                let taken = At::Mount { craft, mount: HARPOON };
                let free = !self.crew.divers.iter().any(|mate| mate.here() && mate.at == taken);
                free.then_some((craft, HARPOON))
            }
            _ => None,
        }
    }

    /// Put a member at a gun or the winch.
    pub(crate) fn take_mount(&mut self, member: u8, craft: u32, mount: u8) {
        let diver = self.crew.get_mut(member);
        diver.at = At::Mount { craft, mount };
        // The ball turns to wherever one looks, and the rest have a front.
        if mount != BALL {
            diver.heading = MOUNTS[usize::from(mount)].faces;
        }
        diver.tilt = 0.3;
        let drop = self.crafts.get(craft).and_then(|craft| craft.rig.as_ref()).map_or(0.0, |rig| rig.drop);
        marlin::stand_to(diver, mount, drop);
    }

    /// Take a member off it, and put them on the deck beside it.
    pub(crate) fn leave_mount(&mut self, member: u8) {
        let diver = self.crew.get_mut(member);
        if let At::Mount { craft, mount } = diver.at {
            diver.at = At::Deck { craft };
            diver.pos = marlin::off_the_mount(mount).unwrap_or(diver.pos);
            diver.tilt = 0.1;
        }
    }

    /// The MARLINs as prey: only while they call, or what came for a call is about, and
    /// with somebody of the crew aboard.
    pub(crate) fn boat_prey(&self) -> Vec<Prey> {
        let mut prey = Vec::new();
        for craft in self.crafts.list.iter().filter(|craft| craft.whole()) {
            if craft.rig.as_ref().is_none_or(|rig| rig.prey == 0) {
                continue;
            }
            if !self.crew.divers.iter().any(|diver| diver.here() && diver.aboard() == Some(craft.id)) {
                continue;
            }
            let frame = craft.frame();
            prey.extend(BITTEN.map(|along| Prey {
                who: Quarry::Craft(craft.id),
                pos: frame.to_world(vec3(along, 0.0, -7.0)),
                radius: BITTEN_ROUND,
            }));
        }
        prey
    }

    // The hands.

    /// What a member's hands do at a post of a MARLIN: her guns, her charges, the winch.
    pub(crate) fn work_deck(&mut self, member: u8, events: &mut Vec<Event>) {
        let at = self.crew.get(member).at;
        match at {
            At::Mount { craft, mount: WINCH } => self.work_winch(member, craft, events),
            _ => {
                if let Some((craft, gun)) = self.gun_of(member) {
                    self.work_gun(member, craft, gun, events);
                }
            }
        }
        match at {
            At::Helm { craft } => self.roll_charge(member, craft, events),
            At::Mount { craft, mount: BALL } => self.fire_tube(member, craft, events),
            _ => {}
        }
    }

    /// Whether the ball of a boat is down far enough to see and to shoot.
    pub(crate) fn ball_open(&self, craft: &Craft) -> bool {
        craft.whole() && craft.rig.as_ref().is_some_and(|rig| rig.drop >= BALL_DOWN * self.tuning.marlin.ball.opens)
    }

    /// Fire a torpedo from the tubes on the ball, where she has them.
    fn fire_tube(&mut self, member: u8, id: u32, events: &mut Vec<Event>) {
        if !self.crew.get(member).holds(MINE) {
            return;
        }
        let pressed = self.crew.get(member).presses(MINE);
        let Some(sight) = self.deck_sight(member) else { return };
        let Some(craft) = self.crafts.get(id).filter(|craft| craft.whole()) else { return };
        let (pose, open, armed) = (craft.pose(self.tick), self.ball_open(craft), craft.fits.has(Fitting::Tubes));
        let shot = if craft.fits.has(Fitting::Warheads) { arms::Shot::Sulfur } else { arms::Shot::Torpedo };
        let Some(rig) = &craft.rig else { return };
        // From one tube and the other by turns.
        let side = if rig.tubes.is_multiple_of(2) { 1.0 } else { -1.0 };
        let (aim, left) = (rig.guns[usize::from(BALL)].aim, rig.tubes);
        let nose = marlin::ball_at(rig.drop) + pointing(aim.0, aim.1).apply(vec3(9.0, TUBES.0 * side, -TUBES.1));
        let from = pose.to_world(nose);
        if !armed || !open {
            if pressed {
                events.push(Event::Vessel(VesselEvent::Refused { member, at: from.into() }));
                if !armed {
                    self.crew.get_mut(member).kit.note("She has no torpedo tubes fitted");
                }
            }
            return;
        }
        if craft.fire_wait > 0 {
            return;
        }
        let (wait, life) = (self.tuning.torpedo.wait, self.tuning.torpedo.life);
        let craft = self.crafts.get_mut(id).expect("it was there");
        craft.fire_wait = wait;
        if left == 0 {
            events.push(Event::Dry { member, at: from.into() });
            return;
        }
        if let Some(rig) = &mut craft.rig {
            rig.tubes -= 1;
        }
        // To where the cross is, some way off.
        let way = unit(sight.0 + sight.1 * 240.0 - from);
        let from = from.ground().at_height(from.z.min(arms::RUNS));
        self.arms.fire(&mut self.ids, arms::Torpedo { id: 0, shot, by: member, pos: from, way, left: life }, events);
    }

    fn work_gun(&mut self, member: u8, id: u32, gun: u8, events: &mut Vec<Event>) {
        let Some(sight) = self.deck_sight(member) else { return };
        let tuning = self.tuning.marlin.hunt.clone();
        let numbers = if gun == HARPOON { &tuning.harpoon } else { &tuning.repeater };
        let mount = &MOUNTS[usize::from(gun)];
        let Some(craft) = self.crafts.get(id).filter(|craft| craft.whole()) else { return };
        let pose = craft.pose(self.tick);
        let own_pivot = if gun == BALL { marlin::ball_at(craft.rig.as_ref().map_or(0.0, |rig| rig.drop)) } else { mount.pivot };
        let open = gun != BALL || self.ball_open(craft);
        let pivot = pose.to_world(own_pivot);
        let target = self.under_the_cross(sight, pivot, numbers.speed);
        // The way it points to there, in the boat's own frame.
        let (heading, tilt) = heading_tilt(pose.turn.inverse().apply(unit(target - pivot)));
        let bears = open && wrapped(heading - mount.faces).abs() <= mount.arc + 0.12;
        let (up, down) = marlin::tilts(gun, heading);
        let aim = (mount.held(heading), tilt.clamp(up - 0.1, down + 0.25));
        let (holds, presses, reels) = {
            let diver = self.crew.get(member);
            (diver.holds(FIRE), diver.presses(FIRE), diver.holds(MINE) && gun == HARPOON && matches!(diver.at, At::Mount { .. }))
        };
        let tick = self.tick;
        let craft = self.crafts.get_mut(id).expect("it was there");
        let inherits = craft.vel;
        let Some(rig) = &mut craft.rig else { return };
        let own = &mut rig.guns[usize::from(gun)];
        own.aim.0 = wrapped(own.aim.0 + wrapped(aim.0 - own.aim.0) * 0.4);
        own.aim.1 += (aim.1 - own.aim.1) * 0.4;
        if let Some(line) = &mut rig.line {
            line.reeled = reels;
        }
        if !holds || own.wait > 0 {
            return;
        }
        let place: Place3 = pivot.into();
        if !bears {
            if presses {
                events.push(Event::Vessel(VesselEvent::Refused { member, at: place }));
            }
            return;
        }
        if own.shut {
            if presses {
                events.push(Event::Hunt(HuntEvent::Hot { craft: id, at: place }));
            }
            return;
        }
        own.wait = numbers.wait;
        let mut muzzle = pose.to_world(own_pivot + pointing(aim.0, aim.1).apply(vec3(mount.muzzle, 0.0, 0.0)));
        let sort = if gun == HARPOON {
            // The old line is cut for the new one.
            rig.line = None;
            Sort::Harpoon
        } else {
            own.heat += tuning.heats;
            if own.heat >= TOO_HOT {
                own.shut = true;
                events.push(Event::Hunt(HuntEvent::Hot { craft: id, at: place }));
            }
            // From one barrel and the other by turns.
            let side = if (tick / numbers.wait.max(1)).is_multiple_of(2) { BARRELS.0 } else { -BARRELS.0 };
            muzzle = muzzle + pose.turn.apply(pointing(aim.0, aim.1).apply(vec3(0.0, side, -BARRELS.1)));
            Sort::Round
        };
        // What is all but at the glass is shot at past the barrels' ends, not backward.
        let way = if (target - pivot).length() > mount.muzzle * 1.6 { unit(target - muzzle) } else { unit(target - pivot) };
        let shot = Shot { id: self.ids.next_id(), sort, by: member, craft: id, pos: muzzle + inherits * DT, way, left: numbers.reach };
        self.hunt.shots.push(shot);
        events.push(Event::Hunt(HuntEvent::Shot { member, sort, at: muzzle.into() }));
        self.life.alert(muzzle.ground().at_height(CEILING), numbers.heard);
    }

    /// Roll a depth charge off the stern, for who steers.
    fn roll_charge(&mut self, member: u8, id: u32, events: &mut Vec<Event>) {
        if !self.crew.get(member).presses(MINE) {
            return;
        }
        let wait = self.tuning.marlin.hunt.charge_wait;
        let tick = self.tick;
        let Some(craft) = self.crafts.get_mut(id).filter(|craft| craft.kind == CraftKind::Marlin && craft.whole()) else {
            return;
        };
        let from = craft.pose(tick).to_world(marlin::RACK);
        let Some(rig) = craft.rig.as_mut().filter(|rig| rig.charge_wait == 0) else { return };
        if craft.torpedoes == 0 {
            events.push(Event::Dry { member, at: from.into() });
            return;
        }
        rig.charge_wait = wait;
        craft.torpedoes -= 1;
        let vel = craft.vel * 0.7 - facing(craft.heading, 0.0) * 22.0;
        self.hunt.charges.push(Charge { id: self.ids.next_id(), pos: from, vel });
        events.push(Event::Hunt(HuntEvent::Rolled { member, at: from.into() }));
    }

    fn work_winch(&mut self, member: u8, id: u32, events: &mut Vec<Event>) {
        let diver = self.crew.get(member);
        let (drive, chums, baits) = (-diver.moves().axis_y(), diver.presses(FIRE), diver.presses(MINE));
        let numbers = &self.tuning.marlin.hunt;
        let (chum, winds, first) = (numbers.chum, numbers.winds, numbers.first);
        let tick = self.tick;
        let Some(craft) = self.crafts.get_mut(id).filter(|craft| craft.whole()) else { return };
        let over = marlin::call_at(craft, tick).0.ground();
        let place: Place3 = over.at_height(marlin::SHEAVE.z).into();
        let bottom = (-seabed::floor_height(over.x, over.y) - 24.0).max(0.0);
        let Some(rig) = &mut craft.rig else { return };
        // Forward is up, and back is down.
        let was = rig.out;
        rig.out = (rig.out - drive * winds * DT).clamp(0.0, bottom.min(LINE_MOST));
        // It is heard where it comes to rest, and not on its way there.
        if rig.out != was && rig.waves == 0 && rig.load == Load::Chum {
            rig.next = rig.next.max(first);
        }
        if !chums && !baits {
            return;
        }
        let load = if chums { Load::Chum } else { Load::Bait };
        let up = rig.out <= NEAR_UP;
        let cost = if chums { (Good::Biogel, chum) } else { (Good::Bait, 1) };
        // The bait comes off the hook again, as long as nothing has it.
        if baits && rig.load == Load::Bait && up {
            rig.load = Load::Nothing;
            self.supply.stores.add(Good::Bait, 1);
            events.push(Event::Hunt(HuntEvent::Loaded { member, load: Load::Nothing, at: place }));
            return;
        }
        let why = if rig.load != Load::Nothing {
            Some("There is something on the line already".to_string())
        } else if !up {
            Some("Bring the line up first".into())
        } else if !self.supply.stores.take(cost.0, cost.1) {
            Some(if chums { format!("Chum takes {chum} biogel from the stores") } else { "No maw heart in the stores: a maw leaves one".into() })
        } else {
            None
        };
        if let Some(why) = why {
            self.crew.get_mut(member).kit.note(&why);
            events.push(Event::Vessel(VesselEvent::Refused { member, at: place }));
            return;
        }
        rig.put_on(load, &self.tuning.marlin.hunt);
        events.push(Event::Hunt(HuntEvent::Loaded { member, load, at: place }));
    }

    /// Mend a MARLIN by the pump, a step of holding `use` there.
    pub(crate) fn mend_deck(&mut self, member: u8, id: u32, events: &mut Vec<Event>) {
        let every = self.tuning.marlin.mend_every.max(1);
        if !self.tick.is_multiple_of(every) {
            return;
        }
        let whole = self.crafts.get(id).map_or(0, |craft| craft.stats(&self.tuning).hull);
        let Some(craft) = self.crafts.get_mut(id).filter(|craft| craft.whole()) else { return };
        if craft.hull.points < whole {
            craft.hull.points += 1;
            if craft.hull.points == whole {
                let at = craft.pos.into();
                events.push(Event::Hunt(HuntEvent::Mended { member, craft: id, at }));
            }
        }
    }

    // A step.

    /// One step of the hunt, before the creatures': the guns' waits, the call and who
    /// comes for it, the line, the shots, the charges, and what is gaffed.
    pub(crate) fn step_hunt(&mut self, events: &mut Vec<Event>) {
        let boats: Vec<u32> = self.crafts.list.iter().filter(|craft| craft.rig.is_some()).map(|craft| craft.id).collect();
        for id in boats {
            self.step_guns(id);
            self.step_call(id, events);
            self.step_line(id, events);
            self.gaff(id, events);
        }
        self.step_shots(events);
        self.step_charges(events);
    }

    fn step_guns(&mut self, id: u32) {
        let cools = self.tuning.marlin.hunt.cools;
        let manned: [bool; GUNS] = std::array::from_fn(|gun| self.crew.here().iter().any(|&member| self.gun_of(member) == Some((id, gun as u8))));
        // The ball is down while somebody is in it, as far as the water lets it.
        let ball = self.tuning.marlin.ball;
        let Some(craft) = self.crafts.get(id) else { return };
        let to = if manned[usize::from(BALL)] && craft.whole() { marlin::ball_room(craft) } else { 0.0 };
        let Some(rig) = self.crafts.get_mut(id).and_then(|craft| craft.rig.as_mut()) else { return };
        // Up it goes twice as fast, for that is out of the way of a rock.
        rig.drop = if to > rig.drop { (rig.drop + ball.winds * DT).min(to) } else { (rig.drop - 2.0 * ball.winds * DT).max(to) };
        rig.charge_wait = rig.charge_wait.saturating_sub(1);
        for ((gun, manned), mount) in rig.guns.iter_mut().zip(manned).zip(&MOUNTS) {
            gun.wait = gun.wait.saturating_sub(1);
            gun.heat = gun.heat.saturating_sub(cools);
            gun.shut &= gun.heat > COOLED;
            if !manned {
                gun.aim.0 = wrapped(gun.aim.0 + wrapped(mount.faces - gun.aim.0) * 0.03);
                gun.aim.1 *= 0.97;
            }
        }
        if let Some(line) = rig.line.as_mut().filter(|_| !manned[0]) {
            line.reeled = false;
        }
    }

    /// Whether what a boat has on her line is heard now, and why not.
    pub fn call_heard(&self, craft: &Craft) -> Result<(), &'static str> {
        let Some(rig) = &craft.rig else { return Err("") };
        let numbers = &self.tuning.marlin.hunt;
        let home = self.crafts.home().pos;
        let wants = if rig.load == Load::Bait { numbers.bait_line } else { numbers.calls_from };
        match rig.load {
            Load::Nothing => Err("NOTHING ON THE LINE"),
            _ if (craft.pos - home).length() <= self.tuning.boat.safe + 60.0 => Err("TOO NEAR THE TENDER"),
            Load::Bait if -seabed::floor_height(craft.pos.x, craft.pos.y) < numbers.bait_over => Err("THE WATER IS TOO SHALLOW"),
            Load::Chum if rig.waves == 0 && self.fished_out(craft.pos.ground()) => Err("FISHED OUT HERE: SAIL ON"),
            Load::Bait if rig.waves == 0 && self.life.gone(GIANT) => Err("NOTHING ANSWERS: THE GIANT IS DEAD"),
            _ if rig.out < wants => Err("LET IT DOWN DEEPER"),
            _ if craft.vel.length() > DRIFTS => Err("TOO FAST TO CALL"),
            _ => Ok(()),
        }
    }

    /// Whether the crew has hunted here a little while ago.
    pub(crate) fn fished_out(&self, at: Vec2) -> bool {
        let numbers = &self.tuning.marlin.hunt;
        self.hunt.fished.iter().any(|&(place, born)| {
            (place - at).length() < numbers.fished_round && self.tick.wrapping_sub(born) < numbers.fished_for
        })
    }

    fn step_call(&mut self, id: u32, events: &mut Vec<Event>) {
        let Some(craft) = self.crafts.get(id).filter(|craft| craft.whole()) else { return };
        let heard = self.call_heard(craft).is_ok();
        let (boat, at) = (craft.pos, marlin::call_at(craft, self.tick).1);
        let numbers = self.tuning.marlin.hunt.clone();
        let (place, home, safe) = (craft.pos.into(), self.crafts.home().pos, self.tuning.boat.safe);
        // Who of those that came are still about.
        let mut rig = craft.rig.clone().expect("only those with one are asked");
        let was = rig.called.len();
        let life = &mut self.life;
        let (mut beaten, mut lost) = (0, 0);
        rig.called.retain(|called| {
            let Some(creature) = life.creatures.iter_mut().find(|creature| creature.id == called.id) else {
                beaten += 1;
                return false;
            };
            if (creature.pos - boat).length() > AWAY || self.tick.wrapping_sub(called.since) > PATIENCE {
                creature.raids = None;
                lost += 1;
                return false;
            }
            // It came for her, and goes after her where she goes. The giant looks her
            // over first, and once it has fled behind its ink it is soon back.
            if self.tick.is_multiple_of(30) {
                creature.raids = Some(boat.ground().at_height(-RUNS_AT));
                if creature.mood == Mood::Roam && creature.kind != GIANT {
                    creature.mood = Mood::Hunt;
                }
                if matches!(creature.mood, Mood::Flee { .. }) && (creature.pos - boat).length() > BACK {
                    creature.mood = Mood::Roam;
                }
            }
            true
        });
        rig.beaten += beaten;
        rig.lost += lost;
        if heard {
            if rig.calls == 0 {
                events.push(Event::Hunt(HuntEvent::Calling { craft: id, at: at.into() }));
            }
            rig.calls = rig.calls.saturating_add(1);
        } else {
            rig.calls = 0;
        }
        let waves = if rig.load == Load::Bait { 1 } else { numbers.waves };
        if was > 0 && rig.called.is_empty() {
            if rig.waves >= waves {
                self.finish_hunt(id, &mut rig, events);
            } else {
                rig.next = numbers.between;
            }
        }
        if heard && rig.load != Load::Nothing && rig.called.is_empty() && rig.waves < waves {
            rig.next = rig.next.saturating_sub(1);
            if rig.next == 0 {
                let deep = rig.out;
                self.send_wave(id, &mut rig, (boat, deep), events);
            }
        }
        if rig.hunts() {
            rig.prey = numbers.minded;
        } else {
            rig.prey = rig.prey.saturating_sub(1);
        }
        // By the TENDER the hunt is over.
        if (boat - home).length() <= safe && rig.called.is_empty() {
            rig.prey = 0;
        }
        let _: Place3 = place;
        if let Some(craft) = self.crafts.get_mut(id) {
            craft.rig = Some(rig);
        }
    }

    /// A wave comes for the call of a boat, from the depth it hangs at.
    fn send_wave(&mut self, id: u32, rig: &mut Rig, (boat, deep): (Vec3, f32), events: &mut Vec<Event>) {
        let (kinds, haul) = if rig.load == Load::Bait { (vec![(GIANT, 1)], 8) } else { answers(Zone::at(boat.ground()), deep, rig.waves) };
        // For more of a crew more of them come, and what they bring is shared by more.
        let aboard = self.crew.divers.iter().filter(|diver| diver.here() && diver.aboard() == Some(id)).count().clamp(1, 4) as u32;
        let kinds: Vec<(Kind, u32)> = if rig.load == Load::Bait { kinds } else { kinds.into_iter().map(|(kind, count)| (kind, (count * (2 + aboard)).div_ceil(3))).collect() };
        let haul = (haul * (1 + aboard)).div_ceil(2);
        let kinds: Vec<Kind> = kinds.into_iter().flat_map(|(kind, count)| (0..count).map(move |_| kind)).collect();
        let eyes: Vec<Vec3> = self.crew.here().iter().map(|&member| self.body(member)).collect();
        let at = boat.ground().at_height(-RUNS_AT);
        let (life, breeds) = (&mut self.life, &self.tuning.life);
        // Of the giant there is one, wherever it is, with the wounds it has.
        let sent: Vec<(u32, Kind)> = if rig.load == Load::Bait {
            life.call_squid(at, &eyes, breeds, &mut self.rng, &mut self.ids);
            life.creatures.iter().filter(|creature| creature.kind == GIANT).map(|creature| (creature.id, GIANT)).collect()
        } else {
            life.send(&kinds, at, &eyes, breeds, &mut self.rng, &mut self.ids)
        };
        let came = sent.len() as u32;
        let first = sent.first().and_then(|(id, _)| self.life.creatures.iter().find(|creature| creature.id == *id));
        let middle = first.map_or(boat, |creature| creature.pos);
        rig.called.extend(sent.iter().map(|&(id, _)| Called { id, since: self.tick }));
        rig.waves += 1;
        rig.haul = rig.haul.max(haul);
        if came == 0 {
            // Nowhere for them to come from: the next try is a while off.
            rig.next = self.tuning.marlin.hunt.between;
            return;
        }
        events.push(Event::Hunt(HuntEvent::Answered { craft: id, wave: rig.waves, count: came, at: middle.into() }));
        let waves = if rig.load == Load::Bait { 1 } else { self.tuning.marlin.hunt.waves };
        let said = if rig.load == Load::Bait { "Something vast is coming up".into() } else { format!("Wave {} of {waves}: {came} come up", rig.waves) };
        self.tell_aboard(id, &said);
    }

    /// The last wave of a load is beaten.
    fn finish_hunt(&mut self, id: u32, rig: &mut Rig, events: &mut Vec<Event>) {
        if rig.load == Load::Chum {
            let (now, lasts) = (self.tick, self.tuning.marlin.hunt.fished_for);
            self.hunt.fished.retain(|(_, born)| now.wrapping_sub(*born) < lasts);
            self.hunt.fished.extend(self.crafts.get(id).map(|craft| (craft.pos.ground(), now)));
        }
        // For those that got away there is less.
        let share = rig.beaten as f32 / (rig.beaten + rig.lost).max(1) as f32;
        let haul = (rig.haul as f32 * share).round() as u32;
        if haul > 0 {
            self.supply.stores.add(Good::Catch, haul);
        }
        let at = self.crafts.get(id).map_or([0.0; 3], |craft| craft.pos.into());
        events.push(Event::Hunt(HuntEvent::Beaten { craft: id, haul, at }));
        self.tell_aboard(id, &if haul > 0 { format!("Beaten off: {haul} prime catch in the stores") } else { "They got away".into() });
        (rig.load, rig.waves, rig.next, rig.calls) = (Load::Nothing, 0, 0, 0);
    }

    /// A line in the feed of everybody aboard a craft.
    fn tell_aboard(&mut self, id: u32, text: &str) {
        for diver in self.crew.divers.iter_mut().filter(|diver| diver.here() && diver.aboard() == Some(id)) {
            diver.kit.note(text);
        }
    }

    /// The harpoon's line: it draws in what it holds and wears it down, or is towed by
    /// what is too heavy for that.
    fn step_line(&mut self, id: u32, events: &mut Vec<Event>) {
        let numbers = &self.tuning.marlin.hunt;
        let Some(craft) = self.crafts.get_mut(id) else { return };
        let bow = craft.pose(self.tick).to_world(MOUNTS[0].pivot);
        let whole = craft.whole();
        let Some(line) = craft.rig.as_mut().and_then(|rig| rig.line.as_mut()) else { return };
        line.left = line.left.saturating_sub(1);
        let (left, reeled, held) = (line.left, line.reeled, line.creature);
        let creature = self.life.creatures.iter_mut().find(|creature| creature.id == held);
        let Some(creature) = creature.filter(|_| left > 0 && whole) else {
            let parted = left == 0;
            if let Some(rig) = &mut craft.rig {
                rig.line = None;
            }
            if parted {
                events.push(Event::Hunt(HuntEvent::Parted { craft: id, at: bow.into() }));
            }
            return;
        };
        let to = bow.ground().at_height(CEILING - 4.0) - creature.pos;
        let heavy = self.tuning.life.breed(creature.kind).radius > HEAVY;
        let pulls = if reeled { numbers.line_reels } else { numbers.line_draws };
        creature.vel = creature.vel * numbers.line_slows;
        if heavy {
            marlin::tow(craft, unit(to * -1.0) * numbers.line_tows);
        } else {
            // It fights the hook, and has no mind to bite.
            creature.bite_wait = creature.bite_wait.max(12);
            if to.length() > SHORT {
                creature.vel = creature.vel + unit(to) * (pulls * (1.0 - numbers.line_slows + 0.07));
            }
        }
        if left.is_multiple_of(numbers.line_hurts.max(1)) {
            creature.hp -= 1;
            let (at, dead) = (creature.pos, arms::hurt(creature, events) > 0);
            if dead {
                self.bury_struck(&[held]);
            } else {
                water::bubble(&mut self.bubbles, at, self.tick);
            }
        }
    }

    /// Take those killed out of the sea.
    fn bury_struck(&mut self, dead: &[u32]) {
        let slain: Vec<_> = (self.life.creatures.iter()).filter(|creature| dead.contains(&creature.id)).map(|creature| (creature.kind, creature.pos)).collect();
        self.life.bury();
        for (kind, at) in slain {
            self.slain(kind, at);
        }
    }

    fn step_shots(&mut self, events: &mut Vec<Event>) {
        let numbers = self.tuning.marlin.hunt.clone();
        let mut dead = Vec::new();
        let mut hooked = Vec::new();
        let (life, breeds, tick) = (&mut self.life, &self.tuning.life, self.tick);
        let bubbles = &mut self.bubbles;
        self.hunt.shots.retain_mut(|shot| {
            let gun = if shot.sort == Sort::Harpoon { &numbers.harpoon } else { &numbers.repeater };
            let flies = (gun.speed * DT).min(shot.left);
            let struck = (life.creatures.iter())
                .filter(|creature| creature.hp > 0)
                .filter_map(|creature| {
                    let near = creature.balls(breeds.breed(creature.kind).radius);
                    let along = near.filter_map(|(at, wide)| meets(shot.pos, shot.way, at, wide + 2.0)).min_by(f32::total_cmp)?;
                    // By an eye, where its line goes by one.
                    let eye = creature.eyes().any(|at| meets(shot.pos, shot.way, at, EYE_WIDE).is_some_and(|to| to <= along + EYE_WIDE));
                    (along <= flies).then_some((along, creature.id, if eye { EYE_WORTH } else { 1 }))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            if let Some((_, id, worth)) = struck
                && let Some(creature) = life.creatures.iter_mut().find(|creature| creature.id == id)
            {
                let holds = creature.grips().is_some() || matches!(creature.mood, Mood::Dazed { .. });
                if shot.sort == Sort::Harpoon || holds || creature.kind.calm() {
                    let thrown = creature.vel * 0.3 + shot.way * 40.0;
                    creature.struck(gun.damage * worth, thrown, 26);
                } else {
                    // A round stings and does not throw it, or it would never come near.
                    creature.hp -= gun.damage * worth;
                    creature.vel = creature.vel + shot.way * 9.0;
                    if matches!(creature.mood, Mood::Roam | Mood::Flee { .. }) && creature.kind.hunts() {
                        creature.mood = Mood::Hunt;
                    }
                }
                if arms::hurt(creature, events) > 0 {
                    dead.push(id);
                } else if shot.sort == Sort::Harpoon && !creature.kind.calm() {
                    hooked.push((shot.craft, id, creature.pos));
                }
                return false;
            }
            let was = shot.pos;
            shot.pos = shot.pos + shot.way * flies;
            shot.left -= flies;
            // What goes through the water leaves a trail of it.
            if shot.pos.z < CEILING && (tick + shot.id).is_multiple_of(2) {
                water::bubble(bubbles, was, tick);
            }
            shot.left > 0.0 && !seabed::solid(shot.pos, 0.5)
        });
        for (boat, creature, at) in hooked {
            let holds = numbers.line_holds;
            if let Some(rig) = self.crafts.get_mut(boat).and_then(|craft| craft.rig.as_mut()) {
                rig.line = Some(Line { creature, left: holds, reeled: false });
                events.push(Event::Hunt(HuntEvent::Hooked { craft: boat, creature, at: at.into() }));
            }
        }
        self.bury_struck(&dead);
    }

    fn step_charges(&mut self, events: &mut Vec<Event>) {
        let numbers = self.tuning.marlin.hunt.clone();
        let mut bursts = Vec::new();
        let life = &self.life;
        let breeds = &self.tuning.life;
        self.hunt.charges.retain_mut(|charge| {
            if charge.pos.z > 0.0 {
                charge.vel.z -= 120.0 * DT;
            } else {
                charge.vel = charge.vel * 0.93;
                charge.vel.z += (-numbers.charge_sinks - charge.vel.z) * 0.08;
            }
            charge.pos = charge.pos + charge.vel * DT;
            let near = charge.pos.z < CEILING - 6.0
                && (life.creatures.iter()).filter(|creature| !creature.kind.calm()).any(|creature| {
                    creature.balls(breeds.breed(creature.kind).radius).any(|(at, wide)| (at - charge.pos).length() <= wide + numbers.charge_near)
                });
            if near || charge.pos.z <= -numbers.charge_deep || seabed::solid(charge.pos, 2.0) {
                bursts.push(charge.pos);
                return false;
            }
            true
        });
        let burst = arms::Burst {
            reach: numbers.charge_reach,
            damage: numbers.charge_damage,
            edge: numbers.charge_edge,
            thrown: 90.0,
            heard: numbers.charge_heard,
        };
        for at in bursts {
            self.blast(at, &burst, None, events);
        }
    }

    /// Draw what floats near a boat with crew aboard to her side, and take it in.
    fn gaff(&mut self, id: u32, events: &mut Vec<Event>) {
        let numbers = &self.tuning.marlin.hunt;
        let Some(craft) = self.crafts.get(id).filter(|craft| craft.whole()) else { return };
        if !self.crew.divers.iter().any(|diver| diver.here() && diver.aboard() == Some(id)) {
            return;
        }
        let (frame, side) = (craft.frame(), craft.pos);
        let mut goods = Vec::new();
        for loot in self.supply.hands.loot.iter_mut() {
            let at = frame.to_local(loot.at);
            // To the side of her it is on, amidships.
            let to = vec3(at.x.clamp(-50.0, 30.0), at.y.clamp(-17.0, 17.0), -4.0) - at;
            if to.length() > numbers.gaffs {
                continue;
            }
            let step = numbers.gaffed_at * DT;
            if to.length() <= step + 4.0 {
                goods.append(&mut loot.goods.lines().collect::<Vec<_>>());
                loot.goods = Stock::new();
            } else {
                loot.at = loot.at + frame.way_out(unit(to)) * step;
            }
        }
        if goods.is_empty() {
            return;
        }
        self.supply.hands.loot.retain(|loot| !loot.goods.is_empty());
        let mut pieces = 0;
        for (good, count) in goods {
            self.supply.stores.add(good, count);
            pieces += count;
            self.tell_aboard(id, &format!("Gaffed: {count} {}", good.title().to_lowercase()));
        }
        events.push(Event::Hunt(HuntEvent::Gaffed { craft: id, pieces, at: side.into() }));
    }

    pub(crate) fn check_hunt(&self) -> Result<(), String> {
        if let Some(shot) = self.hunt.shots.iter().find(|shot| !shot.pos.is_finite() || !shot.way.is_finite()) {
            return Err(format!("shot {} is nowhere", shot.id));
        }
        if let Some(charge) = self.hunt.charges.iter().find(|charge| !charge.pos.is_finite()) {
            return Err(format!("charge {} is nowhere", charge.id));
        }
        for craft in &self.crafts.list {
            if craft.rig.is_some() != (craft.kind == CraftKind::Marlin) {
                return Err(format!("craft {} has a deck's rig and is none, or the other way round", craft.id));
            }
            let Some(rig) = &craft.rig else { continue };
            if !(0.0..=BALL_DOWN).contains(&rig.drop) {
                return Err(format!("craft {} has its ball {} units down", craft.id, rig.drop));
            }
            if !(0.0..=LINE_MOST).contains(&rig.out) || rig.guns.iter().any(|gun| !gun.aim.0.is_finite() || !gun.aim.1.is_finite()) {
                return Err(format!("craft {} has {} of line out, or a gun that points nowhere", craft.id, rig.out));
            }
        }
        for diver in self.crew.divers.iter().filter(|diver| diver.here()) {
            if let At::Mount { craft, mount } = diver.at {
                let twice = self.crew.divers.iter().any(|mate| mate.here() && mate.member != diver.member && mate.at == diver.at);
                if twice || usize::from(mount) >= MOUNTS.len() || self.crafts.get(craft).is_none_or(|craft| craft.rig.is_none()) {
                    return Err(format!("diver {} stands to post {mount} of {craft}, which is taken or none", diver.member));
                }
            }
        }
        Ok(())
    }
}

/// The most line the winch has, and how much of it is out at the most for the hook to be
/// in reach.
const LINE_MOST: f32 = 560.0;
const NEAR_UP: f32 = 4.0;

// The picture.

const ROUND: Color = Color::hex(0xff_e0_8a);
const ROPE: Color = Color::hex(0xe8_e2_cc);
const FOAM: Color = Color::hex(0xf0_fb_ff);
const SLICK: Color = Color::hex(0x8a_2f_4a);

impl World {
    /// The hunt's part of a scene: shots, lines, charges, and what of the call shows.
    pub(crate) fn draw_hunt(&self, d: &mut DrawList, part: Part, eye: Vec3, reach: f32) {
        let side = |at: Vec3| {
            let over = at.z > swell(at.ground(), self.tick);
            match part {
                Part::All => true,
                Part::Over => over,
                Part::Under => !over,
            }
        };
        for shot in self.hunt.shots.iter().filter(|shot| side(shot.pos)) {
            let (heading, tilt) = heading_tilt(shot.way);
            match shot.sort {
                Sort::Harpoon => {
                    let turn = pointing(heading, tilt);
                    d.solid("marlin_spear", shot.pos - turn.apply(vec3(20.0, 0.0, 0.0))).orient(turn).no_shadow().tag("spear", shot.id);
                }
                Sort::Round => {
                    d.block(shot.pos, vec3(9.0, 0.8, 0.8), ROUND)
                        .orient(pointing(heading, tilt))
                        .shine(water::shine(shot.pos, eye, reach))
                        .no_shadow()
                        .tag("round", shot.id);
                }
            }
        }
        for charge in self.hunt.charges.iter().filter(|charge| side(charge.pos)) {
            let turn = Turn3::about(vec3(0.0, 1.0, 0.0), self.tick as f32 * 0.11);
            pieces::solid(d, "marlin_charge", charge.pos, 0.0).orient(turn).tag("charge", charge.id);
        }
        for craft in self.crafts.list.iter().filter(|craft| (craft.pos - eye).length() < reach + 80.0) {
            let Some(rig) = &craft.rig else { continue };
            marlin::draw_call(craft, d, part, self.tick, &|at| water::shine(at, eye, reach));
            // The harpoon's line, to what it is fast in or flies.
            let bow = craft.pose(self.tick).to_world(MOUNTS[0].pivot + pointing(rig.guns[0].aim.0, rig.guns[0].aim.1).apply(vec3(11.0, 0.0, 0.0)));
            let flying = self.hunt.shots.iter().find(|shot| shot.sort == Sort::Harpoon && shot.craft == craft.id);
            let end = match (flying, rig.line) {
                (Some(shot), _) => Some(shot.pos - shot.way * 19.0),
                (None, Some(line)) => self.life.creatures.iter().find(|creature| creature.id == line.creature).map(|creature| creature.pos),
                _ => None,
            };
            if let Some(end) = end {
                draw_rope(d, bow, end, &side, craft.id);
            }
            if part != Part::Under && craft.whole() {
                self.draw_slick(d, craft, rig);
            }
        }
        if part == Part::Over {
            self.draw_risen(d, eye);
        }
    }

    /// The chum on the water over the call, drifting off in rags.
    fn draw_slick(&self, d: &mut DrawList, craft: &Craft, rig: &Rig) {
        if rig.calls == 0 || rig.load != Load::Chum {
            return;
        }
        let spread = (rig.calls as f32 / 600.0).min(1.0);
        let top = marlin::call_at(craft, self.tick).0.ground();
        for rag in 0..22_u32 {
            let age = ((self.tick + rag * 97) % 480) as f32 / 480.0;
            let mixed = seabed::mixed(rag as i32, craft.id as i32, 77);
            let turn = (mixed % 628) as f32 / 100.0;
            let far = (8.0 + 60.0 * age) * spread * (0.5 + (mixed % 100) as f32 / 160.0);
            let at = top + Vec2::from_angle(turn + age * 0.5) * far;
            let size = (3.0 + 7.0 * age) * (1.0 - age) * 1.6 * spread;
            d.block(at.at_height(swell(at, self.tick) + 0.15), vec3(size, size * 0.7, 0.3), SLICK).turn(turn).no_shadow().tag("chum", rag);
        }
    }

    /// Where one that hunts swims just under the waves by a MARLIN, the water shows it:
    /// a hump that runs before it, and foam to both sides of its way.
    fn draw_risen(&self, d: &mut DrawList, eye: Vec3) {
        let boats: Vec<Vec3> = self.crafts.list.iter().filter(|craft| craft.rig.as_ref().is_some_and(|rig| rig.prey > 0)).map(|craft| craft.pos).collect();
        if boats.is_empty() {
            return;
        }
        for creature in self.life.creatures.iter().filter(|creature| creature.hunting()) {
            let radius = self.tuning.life.breed(creature.kind).radius;
            let shows = (1.0 + (creature.pos.z + radius) / RISES).clamp(0.0, 1.0);
            let speed = creature.vel.ground().length();
            if shows <= 0.0 || speed < 8.0 || !boats.iter().any(|boat| (*boat - creature.pos).length() < 460.0) || (creature.pos - eye).length() > 700.0 {
                continue;
            }
            let way = creature.vel.ground().normalized();
            let aside = vec2(-way.y, way.x);
            let (strong, heading) = (shows * (speed / 90.0).clamp(0.3, 1.2), trig::atan2(way.y, way.x));
            let mut lay = |off: Vec2, size: Vec3, turn: f32, salt: u32| {
                let at = creature.pos.ground() + off;
                d.block(at.at_height(swell(at, self.tick) + size.z * 0.3), size, FOAM).turn(turn).no_shadow().tag("wake", creature.id * 16 + salt);
            };
            let wide = radius * 0.55;
            lay(way * wide, vec3(wide * 1.3, wide * 1.9, 1.6) * strong, heading, 0);
            for row in 1..=5_u32 {
                let back = row as f32;
                let beat = ((self.tick / 4 + row * 3 + creature.id) % 5) as f32 * 0.12;
                for side in [-1.0, 1.0] {
                    let off = way * (-back * radius * 0.75) + aside * (side * (wide * 0.7 + back * 2.6));
                    let left = strong * (1.0 - back / 6.5);
                    lay(off, vec3(5.5 + beat * 6.0, 1.7, 0.9) * left, heading - side * 0.35, row * 2 + u32::from(side > 0.0));
                }
            }
        }
    }
}

/// How far under the waves one still marks them.
const RISES: f32 = 44.0;

/// A rope between two places, sagging a little, what of it is on the side drawn.
fn draw_rope(d: &mut DrawList, from: Vec3, to: Vec3, side: &dyn Fn(Vec3) -> bool, id: u32) {
    const PARTS: u32 = 10;
    let sag = ((to - from).length() * 0.02).min(5.0);
    let at = |share: f32| from + (to - from) * share - vec3(0.0, 0.0, sag * 4.0 * share * (1.0 - share));
    for part in 0..PARTS {
        let (a, b) = (at(part as f32 / PARTS as f32), at((part + 1) as f32 / PARTS as f32));
        let middle = (a + b) * 0.5;
        if side(middle) {
            let (heading, tilt) = heading_tilt(b - a);
            d.block(middle, vec3((b - a).length() + 0.3, 0.5, 0.5), ROPE).orient(pointing(heading, tilt)).no_shadow().tag("rope", id);
        }
    }
}

/// What one at a post of a MARLIN reads beside the scene, and what the buttons do at a
/// gun or the winch.
pub(crate) struct Lines {
    pub strip: Vec<(String, Color)>,
    pub hints: Vec<Hint>,
}

impl World {
    /// The lines for one at a post or the helm of a MARLIN.
    pub(crate) fn deck_lines(&self, member: u8) -> Option<Lines> {
        use crate::hud::{AMBER, DIM, GOOD, INK, WARN};
        let diver = self.crew.get(member);
        let craft = self.crafts.get(diver.aboard()?).filter(|craft| craft.kind == CraftKind::Marlin)?;
        let rig = craft.rig.as_ref()?;
        let numbers = &self.tuning.marlin.hunt;
        let whole = craft.stats(&self.tuning).hull.max(1);
        let share = craft.hull.points as f32 / whole as f32;
        let (mut strip, mut hints) = (vec![(craft.kind.title().to_string(), INK)], Vec::new());
        strip.push((format!("HULL {:.0}%", (share * 100.0).ceil()), if share > 0.5 { GOOD } else if share > 0.25 { AMBER } else { WARN }));
        let waves = if rig.load == Load::Bait { 1 } else { numbers.waves };
        if !rig.called.is_empty() {
            strip.push((match self.life.creatures.iter().find(|creature| creature.kind == GIANT) {
                Some(giant) if rig.load == Load::Bait => {
                    format!("GIANT SQUID {:.0}%", (giant.hp as f32 / self.tuning.life.breed(GIANT).hp.max(1) as f32 * 100.0).ceil())
                }
                _ => format!("WAVE {} OF {waves}: {} LEFT", rig.waves, rig.called.len()),
            }, WARN));
        } else if rig.calls > 0 && rig.load == Load::Bait {
            strip.push(("SOMETHING STIRS DOWN THERE".into(), if self.tick % 60 < 40 { AMBER } else { DIM }));
        } else if rig.calls > 0 {
            strip.push((format!("CALLING: NEXT IN {}S", rig.next / 60 + 1), AMBER));
        }
        match diver.at {
            At::Helm { .. } => {
                strip.push((format!("{{mine}} CHARGES {}", craft.torpedoes), if craft.torpedoes == 0 { WARN } else if rig.charge_wait > 0 { DIM } else { INK }));
                if self.gun_of(member).is_some() {
                    strip.push(("{fire} HARPOON".into(), if rig.guns[0].wait == 0 { INK } else { DIM }));
                }
            }
            At::Mount { mount: HARPOON, .. } => {
                hints.push(Hint::key("{fire}", "harpoon"));
                let line = rig.line.map(|line| line.left);
                strip.push(match line {
                    Some(left) => (format!("ON THE LINE {}S", left / 60 + 1), GOOD),
                    None if rig.guns[0].wait == 0 => ("LOADED".into(), INK),
                    None => ("LOADING".into(), DIM),
                });
                if line.is_some() {
                    hints.push(Hint::key("hold {mine}", "reel it in"));
                }
            }
            At::Mount { mount: WINCH, .. } => {
                let zone = Zone::at(craft.pos.ground());
                strip.push((format!("LINE {:.0}M", rig.out / 8.0), INK));
                strip.push(match (rig.load, self.call_heard(craft)) {
                    (Load::Nothing, _) => ("NOTHING ON THE LINE".into(), DIM),
                    (_, Err(why)) => (why.into(), AMBER),
                    (Load::Bait, Ok(())) => ("THE HEART HANGS IN THE DEEP".into(), GOOD),
                    (Load::Chum, Ok(())) => (names(zone, rig.out), GOOD),
                });
                hints.push(Hint::note("up, down: the line"));
                match rig.load {
                    Load::Nothing if rig.out <= NEAR_UP => {
                        hints.push(Hint::key("{fire}", "chum"));
                        if self.stored(Good::Bait) > 0 {
                            hints.push(Hint::key("{mine}", "maw heart"));
                        }
                    }
                    Load::Bait if rig.out <= NEAR_UP => hints.push(Hint::key("{mine}", "take it off")),
                    _ => {}
                }
            }
            At::Mount { mount, .. } => {
                let gun = rig.guns[usize::from(mount)];
                hints.push(Hint::key("hold {fire}", "shoot"));
                if !self.ball_open(craft) {
                    let shoal = marlin::ball_room(craft) < BALL_DOWN * self.tuning.marlin.ball.opens;
                    strip.push(if shoal { ("TOO SHALLOW FOR THE BALL".into(), AMBER) } else { ("GOING DOWN".into(), DIM) });
                }
                if craft.fits.has(Fitting::Tubes) {
                    let color = if rig.tubes == 0 { WARN } else if craft.fire_wait > 0 { DIM } else { INK };
                    strip.push((format!("{{mine}} TORPEDOES {}", rig.tubes), color));
                }
                if self.crew.pilot(craft.id).is_none() {
                    hints.push(Hint::note("move: steer her"));
                }
                let color = if gun.shut { WARN } else if gun.heat > 650 { AMBER } else { INK };
                strip.push((if gun.shut { "TOO HOT".to_string() } else { format!("HEAT {}%", gun.heat / 10) }, color));
            }
            _ => {
                if !rig.hunts() && share >= 1.0 {
                    return None;
                }
            }
        }
        if let Some(prompt) = self.prompt(member) {
            hints.push(Hint::key("{use}", prompt.words()));
        }
        Some(Lines { strip, hints })
    }

    /// Whether a member aims from a deck: their cross and the hunters' marks show.
    pub(crate) fn aims_from_deck(&self, member: u8) -> bool {
        self.gun_of(member).is_some()
    }

    /// Whether a member is aboard a MARLIN: what she calls up goes by the zone.
    pub(crate) fn on_marlin(&self, member: u8) -> bool {
        let craft = self.crew.get(member).aboard().and_then(|id| self.crafts.get(id));
        craft.is_some_and(|craft| craft.kind == CraftKind::Marlin)
    }

    /// Whether a member is aboard a MARLIN that is hunted, or at her posts.
    pub(crate) fn fights_on_deck(&self, member: u8) -> bool {
        let rig = self.crew.get(member).aboard().and_then(|id| self.crafts.get(id)).and_then(|craft| craft.rig.as_ref());
        rig.is_some_and(|rig| rig.prey > 0 || self.aims_from_deck(member))
    }

    /// What `use` does at a station of a MARLIN that the TENDER has none of.
    pub(crate) fn deck_prompt(&self, member: u8, craft: &Craft, does: crate::craft::Does) -> Option<Prompt> {
        use crate::craft::Does;
        match does {
            Does::Mount(mount) => {
                let at = At::Mount { craft: craft.id, mount };
                let free = !self.crew.divers.iter().any(|mate| mate.here() && mate.member != member && mate.at == at);
                free.then_some(Prompt::Mount { craft: craft.id, mount })
            }
            Does::Mend => (craft.hull.points < craft.stats(&self.tuning).hull).then_some(Prompt::Mend { craft: craft.id }),
            _ => None,
        }
    }
}
