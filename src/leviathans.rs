//! The leviathans: the warden of the trench and the giant squid of the open dark.
//! There is one of each, and it is the same one from session to session.
//!
//! One that is wounded keeps its wounds while it is out of sight, and mends slowly.
//! One that is killed is dead: its place is empty for some of the game's days,
//! [`LeviathanTuning::days`], and then the crew hears that another has come. They
//! chase far and do not lose heart soon ([`Hunt::gives_up`](crate::life)), so one who
//! swims is not rid of them by swimming: what is safe is a cave too narrow for them,
//! a base, or a craft that can fight.
//!
//! What is kept of each is an [`Elder`], in [`Life::elders`]; one that nobody has met
//! has none yet.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::life::{Bait, Creature, Kind, Life, Prey, Quarry};
use crate::craft::grampus;
use crate::dens::{SQUID, dens};
use crate::seabed::{self, CEILING, floor_height};
use crate::supply::SupplyEvent;
use crate::ways::{facing, heading_tilt, wrapped};
use crate::squid::drawn_in;
use crate::supply::goods::Good;
use crate::supply::stock::Stock;
use crate::surface::DAY;
use crate::{Event, World, crew};
use crate::crew::At;
use crate::craft::CraftKind;

/// What a leviathan does that the crew is told of. A coiler that has hold of a diver
/// seizes and lets go too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Does {
    /// It has found somebody, and is coming.
    Stirs,
    Seizes,
    LetsGo,
    /// It flees behind a cloud of ink.
    Inks,
    Dies,
    /// Another has come where one died.
    Returns,
}

/// The numbers of the leviathans.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeviathanTuning {
    /// How far off its prey is when one gives up, and the steps it looks for one that
    /// it cannot see.
    pub lose: f32,
    pub unseen: u32,
    /// The steps from when the warden finds somebody to its first charge.
    pub warns: u32,
    /// The game's days until another comes where one died.
    pub days: f32,
    /// The steps in which one out of sight mends a hit.
    pub mends: u32,
    /// The part of a hit that a diver's own weapon does to one.
    pub by_hand: f32,
    /// What orbit pays for one dead, and the cores in it.
    pub warden: u32,
    pub squid: u32,
    pub cores: u32,
}

pub(crate) fn since_v0_9() -> LeviathanTuning {
    LeviathanTuning {
        lose: 1500.0,
        unseen: 2400,
        warns: 260,
        days: 3.0,
        mends: 600,
        by_hand: 0.5,
        warden: 2500,
        squid: 3500,
        cores: 3,
    }
}

/// One leviathan, as the world remembers it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Elder {
    pub kind: Kind,
    /// The hits it has left.
    pub hp: i32,
    /// The steps until another comes, 0 while this one lives; [`JUST`] in the step it
    /// died.
    pub away: u32,
    /// How many of its kind the crew has killed.
    pub killed: u32,
    /// Whether it has fled once from its wounds.
    pub fled: bool,
    /// The creature it is while it is awake, and where that was last.
    #[serde(default)]
    pub awake: Option<u32>,
    #[serde(default)]
    pub at: Vec3,
}

const JUST: u32 = u32::MAX;

impl Elder {
    /// It as a save keeps it: no creature of this session's.
    pub(crate) fn asleep(self) -> Elder {
        Elder { awake: None, ..self }
    }
}

impl Kind {
    /// One of the great ones, of which there is one each.
    pub const fn leviathan(self) -> bool {
        matches!(self, Kind::Warden | Kind::Squid)
    }

    /// What the crew calls one.
    const fn named(self) -> &'static str {
        match self {
            Kind::Warden => "THE WARDEN",
            _ => "THE GIANT SQUID",
        }
    }
}

impl Life {
    pub fn elder(&self, kind: Kind) -> Option<&Elder> {
        self.elders.iter().find(|elder| elder.kind == kind)
    }

    /// Whether the one of a kind is dead, and no other has come yet.
    pub fn gone(&self, kind: Kind) -> bool {
        self.elder(kind).is_some_and(|elder| elder.away > 0)
    }

    fn elder_mut(&mut self, kind: Kind, hp: i32) -> &mut Elder {
        let at = self.elders.iter().position(|elder| elder.kind == kind).unwrap_or_else(|| {
            self.elders.push(Elder { kind, hp, away: 0, killed: 0, fled: false, awake: None, at: Vec3::ZERO });
            self.elders.len() - 1
        });
        &mut self.elders[at]
    }

    /// One wakes: it has the wounds it had.
    pub(crate) fn woken(&mut self, creature: &mut Creature) {
        let elder = self.elder_mut(creature.kind, creature.hp);
        elder.awake = Some(creature.id);
        elder.at = creature.pos;
        creature.hp = elder.hp.max(1);
        if elder.fled {
            creature.grip.get_or_insert_default().fled = true;
        }
    }

    /// Take the dead out of the sea. A leviathan among them is remembered, and blood is
    /// in the water where each was. Whatever hurts a creature calls this after.
    pub fn bury(&mut self) {
        let dead: Vec<(Kind, u32, Vec3)> =
            self.creatures.iter().filter(|creature| creature.hp <= 0).map(|creature| (creature.kind, creature.id, creature.pos)).collect();
        for (kind, id, at) in dead {
            self.bleed(at);
            if kind.leviathan() {
                let elder = self.elder_mut(kind, 0);
                (elder.hp, elder.away, elder.at, elder.awake) = (0, JUST, at, None);
                elder.killed += 1;
            }
            self.creatures.retain(|creature| creature.id != id);
        }
    }

    /// Bring the giant squid to a place, from out of sight: whether it lives and comes.
    /// One that is already about turns to it.
    pub fn call_squid(
        &mut self,
        at: Vec3,
        eyes: &[Vec3],
        tuning: &crate::life::LifeTuning,
        rng: &mut Rng,
        ids: &mut Ids,
    ) -> bool {
        if self.gone(Kind::Squid) {
            return false;
        }
        if let Some(squid) = self.creatures.iter_mut().find(|creature| creature.kind == Kind::Squid) {
            if !squid.hunting() {
                squid.raids = Some(at);
                squid.mood = crate::life::Mood::Roam;
            }
            return true;
        }
        let sent = self.send(&[Kind::Squid], at, eyes, tuning, rng, ids);
        if let Some(squid) = self.creatures.last_mut().filter(|_| !sent.is_empty()) {
            squid.mood = crate::life::Mood::Roam;
        }
        !sent.is_empty()
    }
}

/// How long the great bait hangs in the water, what it takes to eat it up, and the ball
/// it is.
const BAIT_STEPS: u32 = 9000;
const BAIT_HP: i32 = 400;
const BAIT_WIDE: f32 = 5.0;

impl World {
    /// Hang the great bait at a place in the water: a diver's hand does it, and a boat's
    /// line may. The giant squid comes for it, if it lives: whether it does.
    pub fn hang_bait(&mut self, at: Vec3) -> bool {
        let id = self.ids.next_id();
        self.life.baits.push(Bait { id, pos: at, hp: BAIT_HP, left: BAIT_STEPS });
        let eyes: Vec<Vec3> = self.crew.here().iter().map(|&member| self.body(member)).collect();
        let World { life, tuning, rng, ids, .. } = self;
        let comes = life.call_squid(at, &eyes, &tuning.life, rng, ids);
        let dead = self.life.gone(Kind::Squid);
        self.tell(match (comes, dead) {
            (true, _) => "Far off, something vast has turned",
            (false, true) => "Nothing answers: the giant squid is dead",
            (false, false) => "Nothing that large comes here: try deeper water",
        });
        comes
    }

    /// Member 1 at the helm of the large sub on her way to the trench, the giant squid at
    /// home beside it, and a great bait in their pack.
    pub(crate) fn stage_squid(&mut self) {
        self.stage_grampus();
        let at = vec3(3350.0, 2190.0, floor_height(SQUID.x, SQUID.y) + 190.0);
        for craft in self.crafts.list.iter_mut().filter(|craft| !matches!(craft.kind, CraftKind::Tender | CraftKind::Rig)) {
            let off = if craft.kind == CraftKind::Grampus { Vec3::ZERO } else { grampus::BAY_HANG };
            (craft.pos, craft.heading) = (at + off, -std::f32::consts::FRAC_PI_2);
        }
        self.outfit(1, "deep");
        let pack = &mut self.crew.get_mut(1).kit.pack;
        pack.add(Good::Bait, 1);
    }

    /// Member 1 in the water over the slope, with a bolt gun and two sharks about.
    pub(crate) fn stage_sharks(&mut self) {
        let others = |den: &crate::dens::Den| {
            let near = |other: &&crate::dens::Den| (other.home - den.home).length() < 900.0 && matches!(other.kind, Kind::Lancer | Kind::GreatShark | Kind::Maw | Kind::Coiler | Kind::Snapper);
            dens().iter().filter(near).count()
        };
        // Not by the rig, round which nothing hunts.
        let far = |den: &&crate::dens::Den| crate::rig::off(den.home.ground()) > 1500.0;
        let sharks = dens().iter().filter(|den| den.kind == Kind::Shark && den.home.z < -160.0 && den.home.z > -340.0).filter(far);
        let den = sharks.min_by_key(|den| others(den)).expect("a den of sharks");
        let ways = (0..16).map(|n| Vec2::from_angle(n as f32 * std::f32::consts::TAU / 16.0 - 3.0));
        let places = ways.map(|way| den.home + (way * 170.0).at_height(0.0));
        let at = places.filter(|at| !seabed::blocked(*at, 12.0)).find(|at| !seabed::rock_between(*at, den.home)).unwrap_or(den.home);
        let (heading, _) = crate::ways::heading_tilt(den.home - at);
        let diver = self.crew.get_mut(1);
        (diver.at, diver.pos, diver.heading, diver.tilt) = (At::Water, at, heading, 0.0);
        self.outfit(1, "dusk");
        let World { life, tuning, ids, .. } = self;
        for side in [-40.0, 40.0] {
            life.loose(ids, &tuning.life, Kind::Shark, den.home + vec3(0.0, side, 0.0));
            if let Some(shark) = life.creatures.last_mut() {
                shark.mood = crate::life::Mood::Roam;
            }
        }
    }

    /// The baits a step's hands have let go of, and those that are spent.
    pub(crate) fn step_baits(&mut self, events: &[Event]) {
        for event in events {
            if let Event::Supply { what: SupplyEvent::Used { by, good: Good::Bait }, .. } = event {
                let member = *by as u8;
                let (heading, tilt) = self.view_of(member);
                let at = self.body(member) + facing(heading, tilt) * 16.0;
                self.hang_bait(at.ground().at_height(at.z.min(CEILING)));
            }
        }
        self.life.baits.retain_mut(|bait| {
            bait.left = bait.left.saturating_sub(1);
            bait.left > 0 && bait.hp > 0
        });
    }

    pub(crate) fn bait_prey(&self) -> impl Iterator<Item = Prey> {
        self.life.baits.iter().map(|bait| Prey { who: Quarry::Lure(bait.id), pos: bait.pos, radius: BAIT_WIDE })
    }

    /// One step of what is remembered of the leviathans, and of what is said of them.
    pub(crate) fn step_leviathans(&mut self, events: &mut Vec<Event>) {
        let tuning = self.tuning.life.leviathan.clone();
        let mut said = Vec::new();
        let tick = self.tick;
        let life = &mut self.life;
        for elder in &mut life.elders {
            let whole = self.tuning.life.breed(elder.kind).hp;
            let there = elder.awake.and_then(|id| life.creatures.iter().find(|creature| creature.id == id));
            match elder.away {
                0 => {
                    if let Some(creature) = there {
                        (elder.hp, elder.at) = (creature.hp, creature.pos);
                        elder.fled = creature.grip.as_ref().is_some_and(|grip| grip.fled);
                    } else {
                        elder.awake = None;
                        if elder.hp < whole && tick.is_multiple_of(tuning.mends.max(1)) {
                            elder.hp += 1;
                            elder.fled &= elder.hp * 4 < whole * 3;
                        }
                    }
                }
                JUST => {
                    elder.away = ((tuning.days * DAY as f32) as u32).max(1);
                    elder.fled = false;
                    said.push((elder.kind, Does::Dies, elder.at));
                }
                1 => {
                    elder.away = 0;
                    elder.hp = whole;
                    said.push((elder.kind, Does::Returns, elder.at));
                }
                _ => elder.away -= 1,
            }
        }
        let gone = life.elders.iter().filter(|elder| elder.away > 0).map(|elder| elder.kind);
        self.supply.requests.gone.clear();
        self.supply.requests.gone.extend(gone);
        for (kind, does, at) in said {
            events.push(Event::Leviathan { kind, does, who: None, at: at.into() });
        }
    }

    /// Tell the crew what the leviathans did in a step, and pay for one that is dead.
    pub(crate) fn tell_of_leviathans(&mut self, events: &[Event]) {
        let told: Vec<(Kind, Does, [f32; 3])> = (events.iter())
            .filter_map(|event| match event {
                Event::Leviathan { kind, does, at, .. } if kind.leviathan() => Some((*kind, *does, *at)),
                _ => None,
            })
            .collect();
        for (kind, does, at) in told {
            let named = kind.named();
            match does {
                Does::Stirs => self.tell(&format!("{named} has seen you")),
                Does::Inks => self.tell(&format!("{named} flees behind its ink")),
                Does::Dies => {
                    let numbers = &self.tuning.life.leviathan;
                    let pays = if kind == Kind::Squid { numbers.squid } else { numbers.warden };
                    let left = Stock::of(&[(Good::Core, numbers.cores), (Good::Lumen, numbers.cores * 2)]);
                    self.supply.credits += pays;
                    let at = vec3(at[0], at[1], at[2]);
                    self.supply.hands.leave(&mut self.ids, at + vec3(0.0, 0.0, 8.0), left, self.tick, true);
                    self.tell_for(&format!("{named} is dead. Orbit pays {pays} for it"), SAID);
                }
                Does::Returns => {
                    let place = if kind == Kind::Squid { "under the wall" } else { "in the trench" };
                    self.tell_for(&format!("Orbit hears something vast {place}: another has come"), SAID);
                }
                Does::Seizes | Does::LetsGo => {}
            }
        }
    }

    /// What is held is held fast: a diver is drawn to what has them, and struggles
    /// loose, and a craft makes little way.
    pub(crate) fn hold_fast(&mut self) {
        let numbers = &self.tuning.life.grip;
        for creature in &mut self.life.creatures {
            let Some(who) = creature.grips() else { continue };
            match who {
                Quarry::Diver(member) => {
                    let diver = self.crew.get_mut(member);
                    if !diver.awake() || diver.at != At::Water {
                        continue;
                    }
                    if diver.input.a && !diver.prev.a {
                        creature.struggled();
                    }
                    let next = drawn_in(diver.pos, creature.keeps_at());
                    if !crew::stops(&self.crafts, next, self.tick) {
                        diver.pos = next;
                    }
                    diver.vel = Vec3::ZERO;
                    // It turns them to face it, and then they look where they like.
                    let steps = creature.grip.as_ref().map_or(0, |grip| grip.steps);
                    if creature.kind == Kind::Squid && steps < numbers.turns {
                        let (heading, tilt) = heading_tilt(creature.pos - diver.pos);
                        // A little aside, so that they see it past themself.
                        let side = if wrapped(diver.heading - heading) > 0.0 { 0.85 } else { -0.85 };
                        let heading = heading + side;
                        diver.heading = wrapped(diver.heading + wrapped(heading - diver.heading) * 0.12);
                        diver.tilt += (tilt - 0.12 - diver.tilt) * 0.12;
                    }
                }
                Quarry::Craft(id) => {
                    if let Some(craft) = self.crafts.get_mut(id) {
                        let keeps = if craft.kind == CraftKind::Grampus { numbers.drags_large } else { numbers.drags };
                        craft.vel = craft.vel * keeps;
                    }
                }
                Quarry::Lure(_) | Quarry::Works(_) => {}
            }
        }
    }

    /// Whether the giant squid has a diver in its arms.
    pub(crate) fn in_its_arms(&self, member: u8) -> bool {
        self.held_by(member).is_some_and(|creature| creature.kind == Kind::Squid) && self.crew.get(member).at == At::Water
    }

    /// What holds a diver, or the craft they are in.
    pub fn held_by(&self, member: u8) -> Option<&Creature> {
        let diver = self.crew.get(member);
        let aboard = diver.aboard();
        self.life.creatures.iter().find(|creature| match creature.grips() {
            Some(Quarry::Diver(held)) => held == member && aboard.is_none(),
            Some(Quarry::Craft(id)) => aboard == Some(id),
            _ => false,
        })
    }

    /// The leviathan that hunts near a place, if one does.
    pub fn hunted_by(&self, at: Vec3) -> Option<&'static str> {
        (self.life.creatures.iter())
            .find(|creature| creature.kind.leviathan() && creature.hunting() && (creature.pos - at).length() < self.tuning.life.leviathan.lose)
            .map(|creature| creature.kind.named())
    }
}

/// The steps the great news shows for.
const SAID: u32 = 720;
