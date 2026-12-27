//! Long rough voyages, by hands made of code with a player's inputs alone:
//! one drives the large sub about, turning, diving and running into things,
//! while the others walk her rooms from post to post, weld what is bitten
//! open, dive out and come back, and take the small sub out of her bay and
//! dock it again. Friends leave and come back, the world is saved and loaded
//! on the way, and every step is checked. `cargo test --test voyage --
//! --nocapture` says what each voyage came to.

use std::collections::{BTreeMap, VecDeque};

use abyss::craft::deck::{DIVER_RADIUS, Deck};
use abyss::craft::station::{Post, Station};
use abyss::craft::{CraftKind, grampus};
use abyss::crew::{At, Prompt};
use abyss::life::{Kind, Quarry};
use abyss::supply::goods::Good;
use abyss::vessels::VesselEvent;
use abyss::ways::{heading_tilt, wrapped};
use abyss::{Event, FIRE, MINE, PING, Tuning, USE, World};
use engine::prelude::*;

const GRID: f32 = 2.0;

/// What a hand is about.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Goal {
    Choose,
    /// At a post, or on the way to it.
    Post(Post, Vec3, f32),
    /// To a breach, by its place, and weld it.
    Weld(Vec3),
    /// Out in the sea for so many steps, then back in.
    Swim(u32),
    /// Out in the small sub for so many steps, then back to a berth.
    Sail(u32),
}

struct Hand {
    member: u8,
    drives: bool,
    goal: Goal,
    path: VecDeque<Vec3>,
    /// The steps it has been at this goal, and at its post.
    age: u32,
    held: u32,
    order: Input,
}

#[derive(Default)]
struct Log {
    /// How often each kind of goal was reached, and given up on.
    done: BTreeMap<String, u32>,
    failed: Vec<String>,
    welded: u32,
    breached: u32,
    bumps: i32,
    lost: u32,
    out: u32,
    crushed: i32,
    bitten: i32,
}

struct Voyage {
    world: World,
    hands: Vec<Hand>,
    /// The hands who have left, by the step they come back at.
    away: Vec<(u32, u8)>,
    rng: Rng,
    log: Log,
    /// The world it began from, and every step's inputs.
    began: World,
    inputs: Vec<Vec<Input>>,
}

/// The way over the floors from `from` to `to`, by doors and ladders.
fn way(deck: &Deck, shut: u64, from: Vec3, to: Vec3) -> Option<VecDeque<Vec3>> {
    let cell = |at: Vec3| ((at.x / GRID).round() as i32, (at.y / GRID).round() as i32, at.z.round() as i32);
    let place = |(x, y, z): (i32, i32, i32)| vec3(x as f32 * GRID, y as f32 * GRID, z as f32);
    let near = |at: Vec3| {
        let (x, y, z) = cell(at);
        let around = (-10..=10).flat_map(|dx| (-10..=10).map(move |dy| (x + dx, y + dy, z)));
        around
            .filter(|c| deck.stands(place(*c), DIVER_RADIUS, shut))
            .min_by(|a, b| (place(*a) - at).length().total_cmp(&(place(*b) - at).length()))
    };
    let (first, last) = (near(from)?, near(to)?);
    let mut came: BTreeMap<(i32, i32, i32), (i32, i32, i32)> = BTreeMap::new();
    let mut open = VecDeque::from([first]);
    came.insert(first, first);
    while let Some(now) = open.pop_front() {
        if now == last {
            let mut path = VecDeque::from([if (place(last) - to).length() < GRID { to } else { place(last) }]);
            let mut at = now;
            while at != first {
                path.push_front(place(at));
                at = came[&at];
            }
            return Some(path);
        }
        let mut next: Vec<_> = [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|(x, y)| (now.0 + x, now.1 + y, now.2)).into();
        for ladder in deck.ladders {
            if (place(now).ground() - ladder.at).length() > 4.0 {
                continue;
            }
            let (low, high) = (deck.rooms[ladder.rooms.0].floor, deck.rooms[ladder.rooms.1].floor);
            let end = if (place(now).z - low).abs() < 1.0 { high } else { low };
            next.extend(near(ladder.at.at_height(end)));
        }
        for at in next {
            if !came.contains_key(&at) && deck.stands(place(at), DIVER_RADIUS, shut) {
                came.insert(at, now);
                open.push_back(at);
            }
        }
    }
    None
}

fn started(start: &str, seed: u64) -> World {
    let tuning = Tuning { start: start.into(), ..Tuning::default() };
    World::new(seed, tuning)
}

impl Voyage {
    fn new(start: &str, seed: u64, players: u8) -> Voyage {
        let mut world = started(start, seed);
        let id = world.crew.get(1).aboard().expect("the first is aboard");
        // The others begin beside them.
        let at = world.crafts.aboard(id).expect("it is there");
        let feet = at.rooms(|_, stations, _| stations.iter().map(|s| s.feet).collect::<Vec<_>>()).expect("rooms");
        for member in 1..=players {
            for good in [Good::AbyssalSuit, Good::Rebreather, Good::JetFins] {
                world.crew.get_mut(member).kit.worn.wear(good);
            }
        }
        for member in 2..=players {
            let diver = world.crew.get_mut(member);
            (diver.at, diver.pos) = (At::Deck { craft: id }, feet[usize::from(member) % feet.len()]);
            diver.known = true;
        }
        let hands = (1..=players)
            .map(|member| Hand {
                member,
                drives: member == 1 && start == "grampus",
                goal: Goal::Choose,
                path: VecDeque::new(),
                age: 0,
                held: 0,
                order: Input::NONE,
            })
            .collect();
        let began = world.clone();
        Voyage { began, inputs: Vec::new(), world, hands, away: Vec::new(), rng: Rng::new(seed ^ 0x5EA), log: Log::default() }
    }

    fn count(&mut self, what: &str) {
        *self.log.done.entry(what.into()).or_default() += 1;
    }

    /// The mouse's move that turns a view the whole way from one to another.
    fn turn(&self, by: f32) -> i16 {
        (by * 0.5 / self.world.tuning.diver.sensitivity).clamp(-90.0, 90.0) as i16
    }

    /// Toward a place in the world, swimming or in the small sub.
    fn toward(&self, member: u8, to: Vec3) -> Input {
        let (heading, tilt) = self.world.view_of(member);
        let go = to - self.world.body(member);
        let (want, down) = heading_tilt(go);
        let turn = wrapped(want - heading);
        let steep = go.ground().length() < 12.0;
        Input {
            up: turn.abs() < 0.6 && !steep,
            a: go.z > 4.0,
            b: go.z < -4.0,
            look: (if steep { 0 } else { self.turn(turn) }, self.turn(if steep { -tilt } else { down - tilt })),
            ..Input::NONE
        }
    }

    /// Choose what a hand goes to next.
    fn choose(&mut self, index: usize) {
        let hand = &self.hands[index];
        let (member, drives) = (hand.member, hand.drives);
        let diver = self.world.crew.get(member);
        let goal = match diver.at {
            At::Water => Goal::Swim(0),
            At::Deck { craft } => {
                let aboard = self.world.crafts.aboard(craft).expect("it is there");
                if !aboard.roomy() {
                    return;
                }
                let feet = diver.pos;
                if aboard.rooms(|deck, _, _| deck.on_ladder(feet).is_some()) == Some(true) {
                    self.hands[index].order = Input { b: true, ..Input::NONE };
                    return;
                }
                let (posts, breaches) = aboard
                    .rooms(|_, stations, hull| {
                        let breaches: Vec<Vec3> = hull.breaches.iter().map(|breach| breach.at).collect();
                        (stations.to_vec(), breaches)
                    })
                    .expect("rooms");
                let wrecked = self.world.crafts.get(craft).is_some_and(|craft| !craft.whole());
                let near = |a: &Vec3, b: &Vec3| (*a - feet).length().total_cmp(&(*b - feet).length());
                let go = |station: Station| Goal::Post(station.post, station.feet, station.facing);
                if drives && !wrecked {
                    go(posts.iter().copied().find(|s| s.post == Post::Helm).expect("a helm"))
                } else if let Some(breach) = breaches.into_iter().min_by(near).filter(|_| !wrecked) {
                    Goal::Weld(breach)
                } else {
                    let others: Vec<Station> = posts.into_iter().filter(|s| s.post != Post::Helm).collect();
                    let gunner = member == 2;
                    let guns = others.iter().copied().find(|s| gunner && s.post == Post::Guns);
                    if let Some(guns) = guns { go(guns) } else { go(others[self.rng.range_f32(0.0, others.len() as f32 - 0.01) as usize]) }
                }
            }
            _ => return,
        };
        let hand = &mut self.hands[index];
        (hand.goal, hand.age, hand.held) = (goal, 0, 0);
        hand.path.clear();
        self.find_way(index);
    }

    fn find_way(&mut self, index: usize) {
        let hand = &self.hands[index];
        let to = match hand.goal {
            Goal::Post(_, feet, _) => feet,
            Goal::Weld(at) => at,
            _ => return,
        };
        let diver = self.world.crew.get(hand.member);
        let Some(aboard) = diver.aboard().and_then(|id| self.world.crafts.aboard(id)) else {
            return;
        };
        let path = aboard.rooms(|deck, _, _| {
            // A breach is in a wall: to the floor by it.
            let to = match deck.room_at(to) {
                Some(room) => to.ground().at_height(deck.rooms[room].floor),
                None => deck.rooms.iter().map(|room| {
                    let (x, y) = (to.x.clamp(room.x.0 + 4.0, room.x.1 - 4.0), to.y.clamp(room.y.0 + 4.0, room.y.1 - 4.0));
                    vec3(x, y, room.floor)
                }).min_by(|a, b| (*a - to).length().total_cmp(&(*b - to).length())).expect("rooms"),
            };
            way(deck, 0, diver.pos, to)
        });
        match path.flatten() {
            Some(path) => self.hands[index].path = path,
            None => self.give_up(index, "no way"),
        }
    }

    fn give_up(&mut self, index: usize, why: &str) {
        let hand = &self.hands[index];
        let diver = self.world.crew.get(hand.member);
        let said = format!(
            "step {}: member {} {:?}: {why} at {:?} {:?}, prompt {:?} out {} seat {:?} use {} away {:?} page {:?} path {:?} heading {}",
            self.world.tick, hand.member, hand.goal, diver.at, diver.pos, self.world.prompt(hand.member), diver.out, diver.seat, diver.input.held(USE), self.away, diver.kit.screen.is_open(), hand.path.iter().take(3).collect::<Vec<_>>(), diver.heading
        );
        self.log.failed.push(said);
        self.hands[index].goal = Goal::Choose;
    }

    /// What a hand holds this step.
    fn input(&mut self, index: usize) -> Input {
        let member = self.hands[index].member;
        let diver = self.world.crew.get(member).clone();
        if diver.out > 0 || !diver.here() {
            self.hands[index].goal = Goal::Choose;
            return Input::NONE;
        }
        // Any page that is open is closed after a while.
        if diver.panel.is_some() || diver.kit.screen.is_open() {
            self.hands[index].held += 1;
            return match self.hands[index].held % 40 {
                0 => Input::NONE.holding(USE),
                10 => Input { down: true, ..Input::NONE },
                _ => Input::NONE,
            };
        }
        self.hands[index].age += 1;
        let age = self.hands[index].age;
        match (self.hands[index].goal, diver.at) {
            (_, At::Helm { craft }) if self.world.crafts.get(craft).is_some_and(|c| c.kind == CraftKind::Grampus) => {
                // Drive: something else to do every few seconds.
                if age % 200 == 1 {
                    let rng = &mut self.rng;
                    self.hands[index].order = Input {
                        left: rng.chance(0.3),
                        right: rng.chance(0.3),
                        a: rng.chance(0.25),
                        b: rng.chance(0.35),
                        ..Input::NONE
                    };
                }
                let order = self.hands[index].order;
                if self.shocks(craft) && self.world.tick.is_multiple_of(2) {
                    return Input { ..order }.holding(MINE);
                }
                let ring = age % 200 == 20;
                Input { up: ring && age % 600 < 400, down: ring && age % 600 >= 400, ..order }
            }
            (Goal::Sail(left), At::Helm { craft }) => {
                if left > 0 {
                    self.hands[index].goal = Goal::Sail(left - 1);
                    let look = (if left % 160 < 40 { 6 } else { 0 }, 0);
                    return Input { up: true, b: left > 200, look, ..if left % 100 == 50 { Input::NONE.holding(FIRE) } else { Input::NONE } };
                }
                if self.world.prompt(member) == Some(Prompt::Dock { craft }) {
                    self.count("docked");
                    self.hands[index].goal = Goal::Choose;
                    return Input::NONE.holding(USE);
                }
                if age > 5400 {
                    self.give_up(index, "never docked");
                    self.hands[index].goal = Goal::Sail(0);
                    self.hands[index].age = 0;
                }
                let taken = self.world.crafts.taken();
                let berth = self.world.crafts.berths(self.world.tick).into_iter().find(|berth| {
                    berth.takes == CraftKind::Pike && !berth.crane && !taken.contains(&(berth.host, berth.takes))
                });
                berth.map_or(Input::NONE, |berth| {
                    let from = self.world.body(member);
                    // From below, not through her.
                    let off = (berth.drop - from).ground().length();
                    let under = if off > 60.0 { -30.0 } else { 0.0 };
                    self.toward(member, berth.drop + vec3(0.0, 0.0, under))
                })
            }
            (_, At::Helm { .. }) => {
                self.hands[index].goal = Goal::Sail(0);
                Input::NONE
            }
            (Goal::Swim(left), At::Water | At::Ashore) => {
                if left > 0 {
                    self.hands[index].goal = Goal::Swim(left - 1);
                    return Input { up: true, b: left % 90 < 30, look: (4, 0), ..Input::NONE };
                }
                if let Some(Prompt::Climb { .. }) = self.world.prompt(member) {
                    self.count("climbed in");
                    self.hands[index].goal = Goal::Choose;
                    return Input::NONE.holding(USE);
                }
                if age > 3600 {
                    self.give_up(index, "never got back in");
                    self.hands[index].goal = Goal::Swim(0);
                    self.hands[index].age = 0;
                }
                self.home(member).map_or(Input::NONE, |to| self.toward(member, to))
            }
            (_, At::Water | At::Ashore) => {
                self.hands[index].goal = Goal::Swim(0);
                Input::NONE
            }
            (Goal::Post(Post::Guns, ..), At::Guns { .. }) => {
                self.hands[index].held += 1;
                let held = self.hands[index].held;
                let id = diver.guns().expect("at the guns");
                if self.shocks(id) && self.world.tick.is_multiple_of(2) {
                    return Input::NONE.holding(MINE);
                }
                if let Some((look, near)) = self.aim(member, 400.0) {
                    if held > 200 { self.hands[index].held = 100; }
                    let input = if near && held.is_multiple_of(2) { Input::NONE.holding(FIRE) } else { Input::NONE };
                    return Input { look, ..input };
                }
                match held {
                    5 => Input::NONE.holding(PING),
                    20 => Input::NONE.holding(MINE),
                    240.. => {
                        self.count("manned the guns");
                        self.hands[index].goal = Goal::Choose;
                        Input::NONE.holding(USE)
                    }
                    _ => Input { look: (12, 0), ..if held % 60 < 5 { Input::NONE.holding(FIRE) } else { Input::NONE } },
                }
            }
            (_, At::Guns { .. } | At::Mount { .. }) => Input::NONE.holding(USE),
            (Goal::Choose | Goal::Swim(_) | Goal::Sail(_), At::Deck { craft }) => {
                if self.world.crafts.aboard(craft).is_some_and(|aboard| !aboard.roomy()) {
                    // On the boat: off its side, and swim for the crew.
                    if self.hands[index].goal == Goal::Choose {
                        self.count("woke on the boat");
                        self.hands[index].goal = Goal::Swim(0);
                    }
                    return Input { up: true, a: age.is_multiple_of(30), ..Input::NONE };
                }
                self.hands[index].order = Input::NONE;
                self.choose(index);
                self.hands[index].order
            }
            (goal, At::Deck { .. }) => self.walk(index, goal),
        }
    }

    /// Whether something that hunts is close enough by a sub for her shock.
    fn shocks(&self, id: u32) -> bool {
        let craft = self.world.crafts.get(id).expect("it is there");
        self.world.life.creatures.iter().any(|creature| {
            creature.hunting() && grampus::out_of(craft.frame().to_local(creature.pos)) < 40.0
        })
    }

    /// The mouse's move onto the nearest hunter, and whether it is aimed at.
    fn aim(&self, member: u8, reach: f32) -> Option<((i16, i16), bool)> {
        let from = self.world.view(u32::from(member) - 1).0;
        let hunters = self.world.life.creatures.iter().filter(|c| c.hunting()).map(|c| c.pos);
        let near = hunters.filter(|at| (*at - from).length() < reach);
        let at = near.min_by(|a, b| (*a - from).length().total_cmp(&(*b - from).length()))?;
        let (want, down) = heading_tilt(at - from);
        let (heading, tilt) = self.world.view_of(member);
        let (turn, tip) = (wrapped(want - heading), down - tilt);
        Some(((self.turn(turn), self.turn(tip)), turn.abs().max(tip.abs()) < 0.06))
    }

    /// The nearest way into what there is to live in.
    fn home(&self, member: u8) -> Option<Vec3> {
        let body = self.world.body(member);
        let subs = self.world.crafts.list.iter().filter(|c| c.kind == CraftKind::Grampus);
        let ways = subs.flat_map(|c| grampus::WAYS_OUT.map(|at| c.frame().to_world(at)));
        let hatches = self.world.crafts.bases.iter().flat_map(|base| {
            let hatches = base.pieces.iter().filter(|piece| piece.part == abyss::base::parts::Part::Hatch);
            hatches.map(|hatch| base.frame.to_world(abyss::base::plan::hatch_out(hatch)))
        });
        ways.chain(hatches).min_by(|a, b| (*a - body).length().total_cmp(&(*b - body).length()))
    }

    fn walk(&mut self, index: usize, goal: Goal) -> Input {
        let member = self.hands[index].member;
        let diver = self.world.crew.get(member).clone();
        if self.hands[index].age > 1800 {
            self.give_up(index, "took half a minute");
            return Input::NONE;
        }
        if let Goal::Weld(at) = goal {
            let id = diver.aboard().expect("aboard");
            let left = self.world.crafts.aboard(id).and_then(|a| a.rooms(|_, _, hull| hull.breaches.iter().any(|b| b.at == at)));
            if left != Some(true) {
                self.count("breach is shut");
                self.hands[index].goal = Goal::Choose;
                return Input::NONE;
            }
        }
        while let Some(next) = self.hands[index].path.front().copied() {
            let go = next - diver.pos;
            if go.z.abs() > 0.02 && !matches!(self.world.crafts.aboard(diver.aboard().unwrap_or(0)).and_then(|a| a.rooms(|d, _, _| d.on_ladder(diver.pos).is_none() && go.z.abs() < 1.0)), Some(true)) {
                // By a ladder: hold it all the way.
                return Input { a: go.z > 0.0, b: go.z < 0.0, ..Input::NONE };
            }
            if go.ground().length() < 1.6 {
                self.hands[index].path.pop_front();
                continue;
            }
            let turn = wrapped(trig::atan2(go.y, go.x) - diver.heading);
            return Input { up: turn.abs() < 0.35, look: (self.turn(turn), 0), ..Input::NONE };
        }
        match goal {
            Goal::Weld(_) => {
                if !matches!(self.world.prompt(member), Some(Prompt::Weld { .. })) {
                    self.give_up(index, "no weld here");
                }
                Input::NONE.holding(USE)
            }
            Goal::Post(post, _, facing) => {
                let turn = wrapped(facing - diver.heading);
                if turn.abs() > 0.1 {
                    return Input { look: (self.turn(turn), 0), ..Input::NONE };
                }
                let prompt = self.world.prompt(member);
                let next = match (post, prompt) {
                    (_, Some(Prompt::Weld { .. })) => return Input::NONE.holding(USE),
                    (Post::Hatch, Some(Prompt::Out { .. })) => Goal::Swim(150),
                    (Post::Bay, Some(Prompt::Board { .. })) => Goal::Sail(300),
                    (Post::Guns, Some(Prompt::Guns { .. })) | (Post::Helm, Some(Prompt::Helm { .. })) => goal,
                    _ => Goal::Choose,
                };
                self.count(&format!("{post:?} {}", prompt.map_or("nothing", |p| p.words())));
                let hand = &mut self.hands[index];
                (hand.goal, hand.age, hand.held) = (next, 0, 0);
                if prompt.is_some() && self.world.tick.is_multiple_of(2) { Input::NONE.holding(USE) } else { Input::NONE }
            }
            _ => Input::NONE,
        }
    }

    fn step(&mut self) {
        let mut seats = [Input::AWAY; 4];
        for index in 0..self.hands.len() {
            let member = self.hands[index].member;
            if self.away.iter().any(|(_, gone)| *gone == member) {
                continue;
            }
            let input = self.input(index);
            seats[usize::from(member) - 1] = Input { member, ..input };
        }
        let was: Vec<_> = self.world.crew.divers.iter().map(|diver| (diver.at, diver.pos)).collect();
        let mut events = Vec::new();
        self.inputs.push(seats.to_vec());
        self.world.step_players(&seats, &mut events);
        if let Err(problem) = self.world.check_invariants() {
            panic!("step {}: {problem}", self.world.tick);
        }
        // Aboard one is never moved but by one's own feet.
        for (diver, (at, pos)) in self.world.crew.divers.iter().zip(was) {
            if let (At::Deck { craft }, At::Deck { craft: before }) = (diver.at, at)
                && diver.here() && craft == before && self.world.crafts.aboard(craft).is_some_and(|a| a.roomy())
            {
                let far = (diver.pos - pos).length();
                assert!(far < 3.0 || events.iter().any(|e| matches!(e, Event::Woke { .. } | Event::Joined { .. })), "member {} is thrown {far} from {pos:?} to {:?}, {:?} {}", diver.member, diver.pos, diver.input, diver.heading);
            }
        }
        for event in &events {
            match event {
                Event::Joined { member, .. } | Event::Woke { member } => {
                    for hand in self.hands.iter_mut().filter(|hand| hand.member == *member) {
                        (hand.goal, hand.age) = (Goal::Choose, 0);
                        hand.path.clear();
                    }
                }
                Event::Vessel(VesselEvent::Welded { .. }) => self.log.welded += 1,
                Event::Vessel(VesselEvent::Breached { .. }) => self.log.breached += 1,
                Event::Vessel(VesselEvent::Bumped { damage, .. }) => self.log.bumps += damage,
                Event::Vessel(VesselEvent::Crushed { damage, .. }) => self.log.crushed += damage,
                Event::Bitten { who: Quarry::Craft(_), damage, .. } => self.log.bitten += damage,
                Event::CraftLost { .. } => self.log.lost += 1,
                Event::BlackedOut { .. } => self.log.out += 1,
                _ => {}
            }
        }
        let tick = self.world.tick;
        self.away.retain(|(back, _)| *back > tick);
    }

    /// The world as a save of it makes it, and all of them back in it.
    fn save_and_load(&mut self) {
        let save = self.world.save().expect("it saves");
        let again = World::load(9, self.world.tuning.clone(), &save).expect("it loads");
        assert_eq!(again.save().expect("it saves"), save, "a save of a loaded world differs");
        self.world = again;
        for hand in &mut self.hands {
            hand.goal = Goal::Choose;
        }
    }

    fn hunted(&mut self, kind: Kind) {
        let subs = self.world.crafts.list.iter().find(|c| c.kind == CraftKind::Grampus).map(|c| c.pos);
        let Some(at) = subs.or(self.world.crafts.bases.first().map(|b| b.frame.pos + vec3(0.0, 0.0, 30.0))) else { return };
        let at = at + vec3(90.0, 130.0, 0.0);
        if at.z > -30.0 || abyss::seabed::solid(at, 14.0) {
            return;
        }
        let World { life, ids, tuning, .. } = &mut self.world;
        life.loose(ids, &tuning.life, kind, at);
    }
}

/// How a voyage goes: its start, its seed, how many play, and how long.
struct Plan {
    start: &'static str,
    seed: u64,
    players: u8,
    steps: u32,
    /// Whether it is saved and loaded on the way.
    loads: bool,
    /// Whether something is loosed at them, over what they meet.
    hunts: bool,
}

/// Sail it, with something loosed at them every 20 seconds and a friend gone
/// for 5 every 25.
fn sailed(plan: &Plan) -> Voyage {
    let mut voyage = Voyage::new(plan.start, plan.seed, plan.players);
    for step in 1..=plan.steps {
        voyage.step();
        if voyage.log.lost > 0 {
            break;
        }
        if plan.hunts && step % 1200 == 600 {
            voyage.hunted([Kind::Snapper, Kind::Lancer, Kind::Maw][(step / 1200 % 3) as usize]);
        }
        if plan.loads && step % 2700 == 0 {
            voyage.save_and_load();
        }
        if step % 1500 == 0 && plan.players > 1 {
            let gone = 2 + (step / 1500) as u8 % (plan.players - 1);
            voyage.away.push((voyage.world.tick + 300, gone));
        }
    }
    let log = &voyage.log;
    println!(
        "{} {}, {} aboard, {} steps: {:?}\n  {} breaches, {} welded; {} from bumps, {} from bites, {} crushed; lost {}, out cold {}",
        plan.start, plan.seed, plan.players, voyage.inputs.len(), log.done, log.breached, log.welded, log.bumps, log.bitten,
        log.crushed, log.lost, log.out
    );
    assert!(log.failed.is_empty(), "{}", log.failed.join("\n"));
    voyage
}

fn sail(start: &'static str, players: u8, seeds: std::ops::Range<u64>) {
    for seed in seeds {
        let voyage = sailed(&Plan { start, seed, players, steps: 7200, loads: true, hunts: true });
        // They were busy: nobody stood about.
        let done: u32 = voyage.log.done.values().sum();
        assert!(players == 1 || done > voyage.inputs.len() as u32 / 600, "{done} things done");
    }
}

#[test]
fn one_sails_alone() {
    sail("grampus", 1, 1..4);
}

#[test]
fn two_sail_her() {
    sail("grampus", 2, 10..13);
}

#[test]
fn three_sail_her() {
    sail("grampus", 3, 20..23);
}

#[test]
fn four_sail_her() {
    sail("grampus", 4, 30..34);
}

#[test]
fn four_live_in_a_base() {
    sail("base", 4, 40..41);
}

/// The same voyage from its inputs alone is the same voyage, from any frame,
/// friends leaving and coming back in the middle of it.
#[test]
fn a_voyage_is_the_same_twice() {
    let voyage = sailed(&Plan { start: "grampus", seed: 51, players: 4, steps: 2400, loads: false, hunts: false });
    let mut script = Script::new();
    for inputs in &voyage.inputs {
        script.add(inputs, 1);
    }
    let run = Run::from_state(voyage.began, 0, script);
    if let Err(divergence) = check_determinism(&run) {
        panic!("{divergence}");
    }
    if let Err(failure) = check_restore(&run) {
        panic!("{failure}");
    }
    let mut runner = run.runner();
    runner.run_to(run.end());
    assert_eq!(state_hash(runner.state()), state_hash(&voyage.world));
}
