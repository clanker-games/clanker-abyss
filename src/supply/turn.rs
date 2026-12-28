//! One diver's turn at supply in a step: the pages they open, the pods and
//! the loose goods they come to, what they strike with and what they use.
//!
//! The crew's module says where a diver is and what is held, and is told what
//! to do to the diver: this is the one place the two meet.

use engine::prelude::*;

use super::goods::Good;
use super::hands::{Fight, Stroke};
use super::screens::{Hands as PageHands, Page};
use super::stock::Stock;
use super::{Asked, Kit, Place, Refusal, Supply, SupplyEvent};
use crate::life::{Life, LifeTuning};

/// The station a diver stands at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Station {
    #[default]
    None,
    /// The uplink to orbit: contracts and orders.
    Terminal,
    /// A workshop's bench.
    Bench,
    /// The crew's stores.
    Locker,
    /// The rig of a suit bay.
    Rig,
}

/// A diver as this step finds them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn<'a> {
    pub by: u32,
    pub place: Place,
    pub station: Station,
    /// Their middle, where a shot leaves them, and the way they aim, of
    /// length 1.
    pub at: Vec3,
    pub hand: Vec3,
    pub aim: Vec3,
    pub in_water: bool,
    /// Whether their hands are free to strike: not at a helm.
    pub free: bool,
    /// Whether use is for something else here, that is not supply's: a
    /// ladder, a friend, the wheel.
    pub claimed: bool,
    pub air: f32,
    pub health: f32,
    pub health_most: f32,
    pub input: &'a Input,
    pub prev: &'a Input,
    /// The game's actions: strike and press, use, and the pack.
    pub fire: Act,
    pub using: Act,
    pub pack: Act,
}

/// What a diver's turn comes to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Given {
    /// A page is open: the diver does nothing else with this step's input.
    pub busy: bool,
    /// The press of use was for supply.
    pub used: bool,
    /// Health and seconds of air to add.
    pub health: f32,
    pub air: f32,
}

/// The steps use is held for, with nothing near, to use a medgel.
pub const HEAL_HOLD: u32 = 40;

/// What a press of use does for a diver here, for the hint bar: a mark's
/// words, or None.
pub fn offers(supply: &Supply, kit: &Kit, turn: &Turn, tick: u32, tuning: &super::SupplyTuning) -> Option<&'static str> {
    if turn.in_water && supply.pod_near(turn.at, tick, tuning).is_some() {
        return Some("open the pod");
    }
    match turn.station {
        Station::Terminal => return Some("contracts and orders"),
        Station::Bench => return Some("workshop"),
        Station::Locker => return Some("the crew's stores"),
        Station::Rig => return Some("fit your suit"),
        Station::None => {}
    }
    let hurt = turn.health < turn.health_most * 0.7;
    (hurt && kit.pack.count(Good::Medgel) > 0).then_some("hold: medgel")
}

impl Supply {
    /// One diver's turn.
    pub fn turn(
        &mut self,
        turn: &Turn,
        kit: &mut Kit,
        (life, breeds): (&mut Life, &LifeTuning),
        asked: &mut Asked,
        open: &impl Fn(Vec2, f32) -> bool,
    ) -> Given {
        let mut given = Given::default();
        let fresh = turn.input.newly_pressed(turn.prev);
        // The feed waits under an open page, to be read when it closes.
        if !kit.screen.is_open() {
            kit.step_notes();
        }
        kit.strike_wait = kit.strike_wait.saturating_sub(1);
        if turn.place.stores {
            self.stow(turn.by, kit, asked.events);
        }

        // An open page has all of the input, and the key that opened it, or
        // the pack's, closes it.
        if kit.screen.is_open() {
            let hands = PageHands::of(turn.input, turn.prev, turn.fire);
            if fresh.held(turn.pack) || fresh.held(turn.using) {
                kit.screen.close();
            } else {
                self.work_screen(turn.by, &hands, kit, &turn.place, asked, open);
            }
            given.busy = true;
            self.effects(turn, asked, &mut given);
            return given;
        }
        if fresh.held(turn.pack) {
            kit.screen.open(Page::Pack, self);
            given.busy = true;
            return given;
        }

        if fresh.held(turn.using) && !turn.claimed {
            given.used = self.use_near(turn, kit, asked);
            given.busy = kit.screen.is_open();
        }
        kit.heal_held = if turn.input.held(turn.using) && !given.used && !turn.claimed {
            kit.heal_held + 1
        } else {
            0
        };
        let hurt = turn.health < turn.health_most;
        if kit.heal_held == HEAL_HOLD && hurt && kit.pack.take(Good::Medgel, 1) {
            kit.note("Medgel used");
            asked.events.push(SupplyEvent::Used {
                by: turn.by,
                good: Good::Medgel,
            });
        }

        // The last breath is a flask's, if they have one, after the spare lung's.
        if turn.in_water && turn.air <= 1.0 && kit.spare(asked.tuning) == 0 && kit.pack.take(Good::AirFlask, 1) {
            kit.note("Air flask used");
            asked.events.push(SupplyEvent::Used {
                by: turn.by,
                good: Good::AirFlask,
            });
        }

        // What floats near, and the pack full of it.
        if turn.in_water {
            let full = kit.room(asked.tuning) == 0;
            let near = |at: Vec3| (at - turn.at).length() <= asked.tuning.hands.take;
            if full && self.hands.loot.iter().any(|loot| near(loot.at)) {
                kit.note("Your pack is full");
            }
            let taken = self.hands.take_near(turn.at, kit, asked.tuning);
            for (good, count) in taken {
                asked.events.push(SupplyEvent::Took { by: turn.by, good, count });
            }
        }

        if turn.free && turn.input.held(turn.fire) && !given.busy && kit.strike_wait == 0 {
            let weapon = kit.stats(asked.tuning).weapon;
            kit.strike_wait = asked.tuning.hands.of(weapon).wait;
            let way = life.struck_from_its_arms(turn.by as u8, turn.hand, turn.aim);
            let mut fight = Fight {
                life,
                breeds,
                tuning: &asked.tuning.hands,
                ids: asked.ids,
                tick: asked.tick,
                events: asked.events,
            };
            let stroke = Stroke {
                by: turn.by,
                from: turn.hand,
                way,
                weapon,
                quiet: kit.quiet(asked.tuning),
            };
            self.hands.strike(&stroke, &mut fight);
        }
        self.effects(turn, asked, &mut given);
        given
    }

    /// Use what is near: a pod, or the station. Whether there was anything.
    fn use_near(&mut self, turn: &Turn, kit: &mut Kit, asked: &mut Asked) -> bool {
        if turn.in_water {
            let before = kit.pack.clone();
            match self.open_pod(turn.by, turn.at, kit, asked.tick, asked.tuning, asked.events) {
                Ok(()) => {
                    for (good, count) in kit.pack.clone().lines() {
                        let more = count - before.count(good).min(count);
                        if more > 0 {
                            kit.note_goods(good, more);
                        }
                    }
                    return true;
                }
                Err(Refusal::Nothing) => {}
                Err(refusal) => {
                    kit.note(refusal.text());
                    return true;
                }
            }
        }
        let page = match turn.station {
            Station::None => return false,
            Station::Terminal if !turn.place.uplink => {
                kit.note("The uplink has no power");
                return true;
            }
            Station::Terminal if self.contracts.met.is_empty() => Page::Contracts,
            Station::Terminal => kit.screen.last,
            Station::Bench => Page::Workshop,
            Station::Locker => Page::Pack,
            Station::Rig if !turn.place.suits => {
                kit.note("The suit bay has no power");
                return true;
            }
            Station::Rig => Page::Rig,
        };
        kit.screen.open(page, self);
        true
    }

    /// What this step's uses give the diver who used them.
    fn effects(&mut self, turn: &Turn, asked: &mut Asked, given: &mut Given) {
        let tuning = &asked.tuning.hands;
        let mut flares = 0;
        for event in asked.events.iter() {
            if let SupplyEvent::Used { by, good } = event
                && *by == turn.by
            {
                match good {
                    Good::Medgel => given.health += tuning.medgel,
                    Good::AirFlask => given.air += tuning.flask,
                    Good::Flare => flares += 1,
                    _ => {}
                }
            }
        }
        for _ in 0..flares {
            self.hands.light(asked.ids, turn.hand + turn.aim * 14.0, asked.tick);
        }
    }

    /// A diver is lost at a place: what was in their pack floats there, and
    /// they keep what they wear.
    pub fn lose(&mut self, kit: &mut Kit, at: Vec3, tick: u32, ids: &mut Ids) {
        let goods: Stock = std::mem::take(&mut kit.pack);
        self.hands.leave(ids, at, goods, tick, true);
        kit.screen.close();
        kit.notes.clear();
    }
}
