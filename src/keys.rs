//! The buttons as they are named on the screen, each once and beside what it works
//! (asked by the owner on 2026-12-27): a gun's by the gun, the pack's by the pack. A
//! button is the engine's picture of it (its A215), a small mouse with that button lit or
//! the name of what the player has bound for the device in hand.
//!
//! What a body or a hull does by itself, to rise, to jump, to steer, has nothing on the
//! screen to stand by. Those are [`World::habits`], and the hint bar has them until the
//! diver has done each often enough to know it, [`Learned`], and again whenever they
//! have done nothing at all for [`IDLE`] steps: so who forgot has only to stop.

use engine::buttons::{Align, LOOK, Look};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::craft::CraftKind;
use crate::crew::{At, Diver};
use crate::hud::{AMBER, DIM, INK};
use crate::letters::{OF_BUTTONS, pieces, room, width};
use crate::{BUILD, FIRE, LAMP, VIEW, World, sub};

/// The steps without a press or a turn of the head after which the bar is whole again.
pub const IDLE: u32 = 360;

/// A thing a diver does with no picture of it on the screen. A save has how often each was
/// done by its place here, so a new one goes at the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Habit {
    Jump,
    Rise,
    Sink,
    /// A boat's throttle and rudder, a jetski's, and the large sub's.
    Steer,
    Ride,
    Command,
    View,
    Lamp,
    Build,
    /// The walking suit's.
    Punch,
    Brace,
}

impl Habit {
    pub const ALL: [Habit; 11] = [
        Habit::Jump,
        Habit::Rise,
        Habit::Sink,
        Habit::Steer,
        Habit::Ride,
        Habit::Command,
        Habit::View,
        Habit::Lamp,
        Habit::Build,
        Habit::Punch,
        Habit::Brace,
    ];

    /// How often it is done before it is known: presses, or steps for what is held.
    pub const fn enough(self) -> u8 {
        match self {
            Habit::Steer | Habit::Ride | Habit::Command => 180,
            Habit::View | Habit::Lamp | Habit::Build => 2,
            _ => 4,
        }
    }

    /// Whether a diver does it with this step's input.
    fn done(self, diver: &Diver) -> bool {
        let (now, fresh) = (diver.moves(), diver.moves().newly_pressed(&diver.prev));
        match self {
            Habit::Jump | Habit::Rise => fresh.a,
            Habit::Sink | Habit::Brace => fresh.b,
            Habit::Steer | Habit::Ride | Habit::Command => now.up || now.down || now.left || now.right,
            Habit::View => fresh.held(VIEW),
            Habit::Lamp => fresh.held(LAMP),
            Habit::Build => fresh.held(BUILD),
            Habit::Punch => fresh.held(FIRE),
        }
    }
}

/// How often a member has done each [`Habit`], kept in the save.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Learned(Vec<u8>);

impl Learned {
    /// Those of one who knows every button.
    pub fn all() -> Learned {
        let mut known = Learned::default();
        for habit in Habit::ALL {
            for _ in 0..habit.enough() {
                known.count(habit);
            }
        }
        known
    }

    pub fn knows(&self, habit: Habit) -> bool {
        self.0.get(habit as usize).is_some_and(|times| *times >= habit.enough())
    }

    fn count(&mut self, habit: Habit) {
        let place = habit as usize;
        if self.0.len() <= place {
            self.0.resize(place + 1, 0);
        }
        self.0[place] = self.0[place].saturating_add(1).min(habit.enough());
    }
}

impl World {
    /// What a diver may do where they are that has no place on the screen, with the hint
    /// of each.
    pub fn habits(&self, member: u8) -> Vec<(Habit, Hint)> {
        let diver = self.crew.get(member);
        let mut habits = Vec::new();
        if !diver.free() || diver.build.is_some() {
            return habits;
        }
        let mut may = |habit: Habit, hint: Hint| habits.push((habit, hint));
        let rise = || Hint::key(buttons::A, "rise");
        match diver.at {
            At::Water => {
                may(Habit::Rise, rise());
                may(Habit::Sink, Hint::key(buttons::B, "sink"));
                if !self.kits().is_empty() {
                    may(Habit::Build, Hint::key("{build}", "build"));
                }
            }
            At::Ashore => may(Habit::Jump, Hint::key(buttons::A, "jump")),
            At::Deck { craft } => match self.crafts.aboard(craft) {
                Some(aboard) if !aboard.roomy() => may(Habit::Jump, Hint::key(buttons::A, "jump")),
                Some(crate::craft::Aboard::Base(_)) => may(Habit::Build, Hint::key("{build}", "build")),
                _ => {}
            },
            At::Helm { craft } => {
                let Some(craft) = self.crafts.get(craft).filter(|craft| craft.docked.is_none()) else {
                    return habits;
                };
                match craft.kind {
                    CraftKind::Tender | CraftKind::Marlin => may(Habit::Steer, Hint::note("up and down: throttle, left and right: rudder")),
                    CraftKind::Rig => {}
                    CraftKind::Jetski => may(Habit::Ride, Hint::note("up and down: go, left and right: steer")),
                    CraftKind::Grampus => {
                        may(Habit::Command, Hint::note("up, down: speed  left, right: rudder"));
                        may(Habit::Rise, rise());
                        may(Habit::Sink, Hint::key(buttons::B, "dive"));
                        may(Habit::View, Hint::key("{view}", if diver.outside { "inside" } else { "outside" }));
                    }
                    CraftKind::Walker => {
                        may(Habit::Punch, Hint::key("{fire}", "punch"));
                        may(Habit::Brace, Hint::key("hold {b}", if craft.legs.stands { "brace" } else { "drop hard" }));
                    }
                    // On the water it is as high as it goes.
                    CraftKind::Pike if sub::up(craft) => may(Habit::Sink, Hint::key(buttons::B, "dive")),
                    CraftKind::Pike => {
                        may(Habit::Rise, rise());
                        may(Habit::Sink, Hint::key(buttons::B, "sink"));
                    }
                }
            }
            At::Guns { .. } | At::Mount { .. } => {}
        }
        if matches!(diver.at, At::Water | At::Ashore) && diver.kit.lit(&self.tuning.supply) > 0.0 {
            habits.push((Habit::Lamp, Hint::key("{lamp}", "lamp")));
        }
        habits
    }

    /// Counts what a diver does of it, and the steps they do nothing.
    pub(crate) fn learn(&mut self, member: u8) {
        let diver = self.crew.get(member);
        let still = Input { member: 0, pointer: None, ..diver.input } == Input::NONE;
        let idle = if diver.free() && still { diver.idle.saturating_add(1).min(IDLE) } else { 0 };
        let done: Vec<Habit> = match idle {
            0 => (self.habits(member).into_iter().map(|(habit, _)| habit))
                .filter(|habit| !diver.learned.knows(*habit) && habit.done(diver))
                .collect(),
            _ => Vec::new(),
        };
        let diver = self.crew.get_mut(member);
        diver.idle = idle;
        for habit in done {
            diver.learned.count(habit);
        }
    }
}

/// How a button's name stands in the middle of its key, and one that does nothing yet.
const ON_KEY: Look = Look { align: Align::Middle, color: INK, lit: AMBER, dim: Color::hex(0x12_30_42), edge: Color::rgba(0, 0, 0, 0), letters: Some(OF_BUTTONS), ..LOOK };
const WAITS: Look = Look { color: DIM, lit: DIM, dim: LIP, ..ON_KEY };
/// The key under a name, and its lower lip.
const KEY: Color = Color::rgba(66, 112, 134, 240);
const LIP: Color = Color::rgba(10, 30, 44, 240);

/// A button as a key with its name on it, whose room is at the left of `at`, the top of
/// the words beside it. One that a pad has nothing for has no key, or
/// it would be an empty one there.
pub(crate) fn key(d: &mut DrawList, at: Vec2, mark: &str, color: Color, tag: (&'static str, u32)) {
    let at = Rect::new(at.x + 1.0, at.y - 2.25, room(mark) - 2.0, 11.5);
    let named = World::ACTIONS.iter().find(|action| mark.strip_prefix('{').and_then(|mark| mark.strip_suffix('}')) == Some(action.name));
    if named.is_none_or(|action| action.pad.is_some()) {
        d.round_rect(at, 3.0, LIP).tag(tag.0, tag.1);
        d.round_rect(Rect::new(at.x, at.y, at.w, at.h - 0.75), 3.0, KEY).tag(tag.0, tag.1);
    }
    let look = if color == DIM { &WAITS } else { &ON_KEY };
    d.button(vec2(at.center().x, at.y + 2.25), mark, look).tag(tag.0, tag.1);
}

/// A button whose right is at `at`, the top of the words it stands before.
pub(crate) fn before(d: &mut DrawList, at: Vec2, mark: &str, ready: bool, tag: (&'static str, u32)) {
    key(d, vec2(at.x - room(mark), at.y), mark, if ready { INK } else { DIM }, tag);
}

/// A line of the screen with its buttons drawn as buttons, `{fire} TORPEDOES 3`: as wide
/// as [`width`] has it. In a dim line they are dim too.
pub(crate) fn line(d: &mut DrawList, at: Vec2, text: &str, color: Color, tag: (&'static str, u32)) {
    let mut x = at.x;
    for piece in pieces(text) {
        let wide = width(piece);
        if piece.starts_with('{') {
            before(d, vec2(x + wide, at.y), piece, color != DIM, tag);
        } else {
            d.text(vec2(x, at.y), piece, color).tag(tag.0, tag.1);
        }
        x += wide;
    }
}

/// A name in a panel with its button before it, `{fire} Bolt gun`, close together: the
/// name begins where that of any button of the row's width does.
pub(crate) fn row(d: &mut DrawList, at: Vec2, text: &str, color: Color, ready: bool, tag: (&'static str, u32)) {
    let (mark, name) = text.split_once(' ').filter(|(mark, _)| mark.starts_with('{')).unwrap_or(("", text));
    let mut x = at.x;
    if !mark.is_empty() {
        x += room(mark) + 4.0;
        before(d, vec2(x - 4.0, at.y), mark, ready, tag);
    }
    d.text(vec2(x, at.y), name, color).tag(tag.0, tag.1);
}
