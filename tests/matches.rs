//! Matches of the crew: clients of the game over a link in memory that is
//! late, out of order and loses packets, as the shipped game's are over iroh.
//! Each steps at once on guesses of what the others do. All must settle on
//! one world, the one `sim` gives for the inputs they held, also when a
//! friend leaves, another member takes the seat, or one comes in late.

use abyss::crew::At;
use abyss::life::Kind;
use abyss::pins::PinKind;
use abyss::supply::SupplyEvent;
use abyss::supply::goods::Good;
use abyss::supply::stock::Stock;
use abyss::{Event, Tuning, World};
use engine::prelude::*;
use net::{DirectRelay, Message, PacketHub, Relay, Rollback, RollbackLink};

const SEATS: u32 = World::PLAYERS;

/// How far a client steps past what it knows, as the player's does.
const WINDOW: u32 = 12;
const DELAY: u32 = World::ROLLBACK_DELAY;
const TOKEN: u64 = 0x00AB_1555;

/// What each seat does, over and over: the first cuts, throws darts and
/// swims, the second dives off the boat, the third takes the helm, the last
/// walks about and dives.
const TRACKS: [&str; SEATS as usize] = [
    "up~1,0:20 mine~-2,1:30 fire up+a:25 boost right~7,-2:10 ping b+up:20",
    "left:20 up~4,1:30 up+a:30 use up~-3,2:40 fire:5 b:30",
    "~260,0 up:35 use wait:2 up+right~1,0:50 use left+a~-3,0:30",
    "left~2,0:30 right+a:40 up~-5,3:50 mine:20 use tablet:2 ~9,6:12 fire:2 ~-14,3:9 fire:2 tablet:2 mark:2",
];

fn track(seat: u32) -> Script {
    let text = format!("{} ", TRACKS[seat as usize]).repeat(12);
    Script::parse_for::<World>(&text).expect("a valid script")
}

struct Client {
    link: RollbackLink<World>,
    track: Script,
    settled: Vec<Vec<Input>>,
    /// The most frames it was past a guess, and the frames it made again.
    deepest: u64,
    again: u64,
}

impl Client {
    /// The client of seat `seat` in a match begun from `world`, whose seats
    /// are played by `members`, 0 for a seat no one took.
    fn new(hub: &PacketHub, seat: u32, world: &World, members: &[u8]) -> Client {
        let mut relay = DirectRelay::new(SEATS, seat, TOKEN, hub.packets(seat));
        let mut rollback = Rollback::new(SEATS, seat, DELAY, WINDOW);
        for (at, member) in (0..).zip(members) {
            if *member == 0 {
                relay.absent(at);
                rollback.unseated(at);
            } else {
                rollback.member(at, *member);
            }
        }
        Client::of(RollbackLink::new(rollback, Box::new(relay), world.clone()), seat)
    }

    fn of(link: RollbackLink<World>, seat: u32) -> Client {
        Client {
            link,
            track: track(seat),
            settled: Vec::new(),
            deepest: 0,
            again: 0,
        }
    }

    fn done(&self, end: u64) -> bool {
        self.link.frame() >= end && self.link.rollback().settled() >= end
    }

    fn tick(&mut self, end: u64) {
        let mut events = Vec::new();
        self.again += self.link.poll(&mut events, &mut self.settled).expect("a good link");
        if self.link.frame() < end {
            let local = self.track.input_at(self.link.frame());
            self.link.step(local, &mut events, &mut self.settled);
            self.deepest = self.deepest.max(self.link.rollback().guessed());
        }
    }
}

/// A thing that happens to a seat at a tick of the match.
#[derive(Clone, Copy)]
enum Happens {
    /// Its client's window closes.
    Leaves(u32),
    /// A client comes to the seat, playing the member.
    Comes(u32, u8),
}

/// A client coming to a match: its seat, its member, its link until it is in,
/// and what the link gave before the match's state arrived.
type Coming = (u32, u8, Option<Box<dyn Relay>>, Vec<Message>);

/// What a match came to.
struct Played {
    clients: Vec<Option<Client>>,
    /// The frame each seat was given at.
    given: Vec<(u32, u64)>,
    settled: Vec<Vec<Input>>,
}

/// Plays a match begun from `world` to frame `end` over packets that take up
/// to `late` ticks with a tenth of them lost. Every client still in must end
/// where the first does, and where `sim` does, every step checked.
fn played(
    world: &World,
    members: [u8; SEATS as usize],
    end: u64,
    late: u64,
    happens: &[(u64, Happens)],
) -> Played {
    played_as(world, members, end, late, happens, &[])
}

/// [`played`], where a seat may have a track of its own, over and over.
fn played_as(
    world: &World,
    members: [u8; SEATS as usize],
    end: u64,
    late: u64,
    happens: &[(u64, Happens)],
    tracks: &[(u32, &str)],
) -> Played {
    let hub = PacketHub::new(SEATS, 5, (1, late), 100);
    let mut clients: Vec<Option<Client>> = (0..SEATS)
        .map(|seat| {
            let taken = members[seat as usize] != 0;
            taken.then(|| {
                let mut client = Client::new(&hub, seat, world, &members);
                if let Some((_, own)) = tracks.iter().find(|(of, _)| *of == seat) {
                    client.track = Script::parse_for::<World>(&format!("{own} ").repeat(12)).expect("a valid script");
                }
                client
            })
        })
        .collect();
    let mut coming: Vec<Coming> = Vec::new();
    let mut taken = members.map(|member| member != 0);
    let mut given = Vec::new();
    for tick in 0..end * 20 {
        if clients.iter().flatten().all(|client| client.done(end)) && coming.is_empty() {
            break;
        }
        hub.tick();
        for (_, what) in happens.iter().filter(|(at, _)| *at == tick) {
            match *what {
                Happens::Leaves(seat) => {
                    hub.close_seat(seat);
                    clients[seat as usize] = None;
                    taken[seat as usize] = false;
                }
                Happens::Comes(seat, member) => {
                    let mut relay = DirectRelay::new(SEATS, seat, TOKEN, hub.reopen(seat));
                    for other in (0..SEATS).filter(|other| *other != seat) {
                        if !taken[other as usize] {
                            relay.absent(other);
                        }
                    }
                    taken[seat as usize] = true;
                    coming.push((seat, member, Some(Box::new(relay)), Vec::new()));
                }
            }
        }
        // As the shipped player does: a seat coming pauses the match, and the
        // lowest seat still in gives it the seat once all stand still.
        for client in clients.iter_mut().flatten() {
            if !client.link.rollback().coming().is_empty() {
                client.link.pause_for_coming();
            }
        }
        if let Some(first) = clients.iter_mut().flatten().next()
            && first.link.rollback().still()
        {
            for seat in first.link.rollback().coming() {
                let member = coming.iter().find(|(at, ..)| *at == seat).expect("it comes").1;
                given.push((seat, first.link.frame()));
                first.link.give_back(seat, member).expect("the seat is given");
            }
        }
        for client in clients.iter_mut().flatten() {
            client.tick(end);
        }
        for (seat, _, relay, held) in &mut coming {
            let mine = relay.as_mut().expect("not yet in");
            mine.poll(held);
            if let Some(bytes) = mine.take_state() {
                let link = RollbackLink::came_back(
                    &bytes,
                    *seat,
                    (DELAY, WINDOW),
                    relay.take().expect("not yet in"),
                    std::mem::take(held),
                );
                clients[*seat as usize] = Some(Client::of(link.expect("the match sent"), *seat));
            }
        }
        coming.retain(|(_, _, relay, _)| relay.is_some());
    }

    let first = clients.iter().flatten().next().expect("a client still in");
    let settled = first.settled.clone();
    for client in clients.iter().flatten() {
        let link = &client.link;
        assert!(client.done(end), "a client stopped at {}", link.frame());
        assert_eq!(link.rollback().desync(), None);
        let from = settled.len() - client.settled.len();
        assert!(client.settled[..] == settled[from..], "the inputs differ");
    }
    // What `sim` makes of the same inputs, every step checked.
    let mut script = Script::new();
    for inputs in &settled {
        script.add(inputs, 1);
    }
    let run = Run::from_state(world.clone(), 0, script);
    if let Err(failure) = check_per_step(&run) {
        panic!("{failure}");
    }
    let mut runner = run.runner();
    runner.run_to(run.end());
    for client in clients.iter().flatten() {
        assert_eq!(state_hash(client.link.state()), state_hash(runner.state()));
    }
    Played { clients, given, settled }
}

fn at(start: &str) -> World {
    let tuning = Tuning {
        start: start.into(),
        ..Tuning::default()
    };
    World::new(9, tuning)
}

#[test]
fn four_friends_settle_on_one_world() {
    let played = played(&at("boat"), [1, 2, 3, 4], 900, 5, &[]);
    let world = played.clients[0].as_ref().unwrap().link.state();
    assert_eq!(world.crew.here(), [1, 2, 3, 4]);
    // The guesses were put to work: it is no lockstep match in disguise.
    for client in played.clients.iter().flatten() {
        assert!(client.deepest >= 2 && client.again > 20, "{} {}", client.deepest, client.again);
    }
}

#[test]
fn two_and_three_friends_settle_on_one_world() {
    for members in [[1, 2, 0, 0], [3, 1, 8, 0]] {
        let played = played(&at("boat"), members, 500, 4, &[]);
        let world = played.clients[0].as_ref().unwrap().link.state();
        let want: Vec<u8> = members.into_iter().filter(|member| *member != 0).collect();
        assert_eq!(world.crew.here(), want);
    }
}

/// Things from a suit bay on all four, with hunters for the guns and coils to answer:
/// each works by itself or by a press, and on a guess like all else.
#[test]
fn what_is_fitted_to_four_suits_settles_on_one_world() {
    let mut world = at("fitted");
    // All in first, for who comes in is put on the boat.
    let all = [1, 2, 3, 4].map(|member| Input { up: true, ..Input::NONE }.as_member(member));
    world.step_players(&all, &mut Vec::new());
    let on = [
        [Good::JoltCoil, Good::Booster, Good::EchoMask],
        [Good::ShoulderGun, Good::Booster, Good::Magnet],
        [Good::ShoulderGun, Good::SpareLung, Good::Muffler],
        [Good::Headlamp, Good::JoltCoil, Good::Magnet],
    ];
    let (by, tuning) = (world.crew.get(1).pos, world.tuning.life.clone());
    for (member, on) in (1..).zip(on) {
        let diver = world.crew.get_mut(member);
        diver.at = At::Water;
        diver.pos = by + vec3(0.0, 14.0 * (f32::from(member) - 1.0), 10.0);
        diver.kit.worn.wear(Good::ThermalSuit);
        diver.kit.rig.on = on.to_vec();
        // One by each, near enough to bite before the guns have it.
        let at = by + vec3(26.0, 14.0 * (f32::from(member) - 1.0), 16.0);
        world.life.loose(&mut world.ids, &tuning, Kind::Lancer, at);
    }
    world.life.alert(by, 400.0);
    let played = played(&world, [1, 2, 3, 4], 700, 5, &[]);
    let mut script = Script::new();
    for inputs in &played.settled {
        script.add(inputs, 1);
    }
    let run = Run::from_state(world, 0, script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    let count = |is: fn(&SupplyEvent) -> bool| {
        (runner.events().iter()).filter(|e| matches!(&e.event, Event::Supply { what, .. } if is(what))).count()
    };
    let shots = count(|e| matches!(e, SupplyEvent::Shot { .. }));
    let (jolts, pushes) = (count(|e| matches!(e, SupplyEvent::Jolted { .. })), count(|e| matches!(e, SupplyEvent::Boosted { .. })));
    println!("{shots} shots, {jolts} jolts, {pushes} pushes");
    assert!(shots > 0 && jolts > 0 && pushes > 0);
}

/// A fight with a sub, a hunter and torpedoes, where a wrong guess shows.
#[test]
fn a_fight_settles_on_one_world() {
    played(&at("hunt"), [1, 2, 3, 4], 700, 6, &[]);
}

#[test]
fn a_friend_leaves_and_the_rest_play_on() {
    let played = played(&at("boat"), [1, 2, 3, 0], 700, 4, &[(200, Happens::Leaves(1))]);
    let world = played.clients[0].as_ref().unwrap().link.state();
    assert_eq!(world.crew.here(), [1, 3]);
    assert!(played.settled.last().unwrap()[1].away);
}

#[test]
fn a_friend_comes_in_late_to_a_seat_no_one_took() {
    let played = played(&at("boat"), [1, 2, 0, 0], 800, 4, &[(250, Happens::Comes(2, 5))]);
    let world = played.clients[2].as_ref().expect("it came in").link.state();
    assert_eq!(world.crew.here(), [1, 2, 5]);
    assert_eq!(world.crew.get(5).seat, Some(2));
    assert_eq!(played.given.len(), 1);
}

/// The crew's pins are in the state a late friend is sent, and stay when the one
/// who set them leaves.
#[test]
fn a_friend_who_comes_in_late_has_the_pins() {
    let mut world = at("boat");
    let mut pin = |member, at, kind| world.set_pin(member, at, kind, &mut Vec::new()).expect("a pin");
    pin(2, vec2(3300.0, 4600.0), PinKind::Ore);
    pin(1, vec2(2700.0, 4900.0), PinKind::Danger);
    let happens = [(150, Happens::Leaves(1)), (300, Happens::Comes(2, 5))];
    let played = played(&world, [1, 2, 0, 0], 600, 4, &happens);
    let late = played.clients[2].as_ref().expect("it came in").link.state();
    assert_eq!(late.crew.here(), [1, 5]);
    assert_eq!(late.pins, world.pins);
}

/// Members of a shared world come and go: 2 leaves, 6 takes the seat, then 2
/// comes back to another. What is member 2's waits for them.
#[test]
fn members_change_seats_and_keep_what_is_theirs() {
    let mut world = at("boat");
    world.crew.get_mut(2).known = true;
    world.crew.get_mut(2).kit.pack = Stock::of(&[(Good::Copper, 3), (Good::Cobalt, 1)]);
    let happens = [
        (150, Happens::Leaves(1)),
        (300, Happens::Comes(1, 6)),
        (500, Happens::Comes(3, 2)),
    ];
    let played = played(&world, [1, 2, 3, 0], 900, 4, &happens);
    let world = played.clients[0].as_ref().unwrap().link.state();
    assert_eq!(world.crew.here(), [1, 6, 3, 2]);
    assert_eq!(world.crew.get(2).seat, Some(3));
    assert_eq!(played.given.len(), 2);
    let kept = world.kept();
    let theirs = kept.crew.iter().find(|diver| diver.member == 2).expect("they are kept");
    let pieces = |stock: &Stock| stock.lines().map(|(_, count)| count).sum::<u32>();
    let aboard = pieces(&world.supply.stores);
    assert!(pieces(&theirs.kit.pack) + aboard >= 4, "the ore of member 2 is lost");
}

/// A shared world's session: made from the save of the one before, the same
/// on every machine, and saved again.
#[test]
fn a_session_begins_from_the_last_ones_save() {
    let before = played(&at("boat"), [1, 2, 3, 4], 400, 4, &[]);
    let last = before.clients[0].as_ref().unwrap().link.state();
    let save = last.save().expect("a world is saved at any step");
    let load = || World::load(77, Tuning::default(), &save).expect("its own save");
    assert_eq!(state_hash(&load()), state_hash(&load()));
    let world = load();
    assert_eq!(world.played, last.played);
    let after = played(&world, [4, 1, 0, 0], 400, 4, &[]);
    let world = after.clients[0].as_ref().unwrap().link.state();
    assert_eq!(world.crew.here(), [4, 1]);
    assert_eq!(world.kept().crew.len(), 4);
}

/// Aboard the large sub, with a hull of rooms, doors and stations, and in a
/// base: the crafts with the most state of their own.
#[test]
fn a_crew_in_the_large_sub_and_in_a_base_settles_on_one_world() {
    for start in ["grampus", "base"] {
        let happens = [(200, Happens::Leaves(2)), (320, Happens::Comes(2, 7))];
        let played = played(&at(start), [1, 2, 3, 4], 600, 5, &happens);
        let world = played.clients[0].as_ref().unwrap().link.state();
        assert_eq!(world.crew.here(), [1, 2, 7, 4], "{start}");
    }
}

/// All that came with the rig: on it, in the ball under the MARLIN, at an uplink, by the
/// float, building, at the gunner's two views, by self-repair and with the launcher. The
/// first seat works what its start is for while friends come after it.
fn settles_at(start: &str, first: &str) {
    for members in [[1, 2, 0, 0], [1, 2, 3, 4]] {
        let played = played_as(&at(start), members, 420, 5, &[], &[(0, first)]);
        let world = played.clients[0].as_ref().unwrap().link.state();
        assert_eq!(world.crew.here().len(), members.iter().filter(|member| **member != 0).count(), "{start}");
        assert_eq!(world.crafts.rig().pos, abyss::rig::AT, "{start}");
    }
}

#[test]
fn crews_on_the_rig_and_at_the_new_weapons_settle_on_one_world() {
    settles_at("platform", "up:50 use wait:3 down:2 a wait:3 use ~200,0 up:60");
    settles_at("ball", "~40,30 fire:20 mine:2 up+right:30 ~-60,-20 fire:20 use:2 wait:10");
    settles_at("launcher", "build:2 ~20,0 up:20 fire:2 build:2 a:20 wait:10");
    settles_at("gunner", "fire:10 view:2 ~30,10 mine:2 fire:10 view:2 wait:10");
}

#[test]
fn crews_who_trade_build_and_mend_settle_on_one_world() {
    settles_at("uplink", "use:2 right:2 wait:2 a:2 wait:2 down:2 a:2 wait:2 use:2 wait:4");
    settles_at("float", "use:2 wait:2 a:2 wait:3 down:2 a:2 wait:3 use:2 wait:20");
    settles_at("outpost", "fire:2 ~40,10 fire:2 use:2 wait:2 right:2 a:2 wait:4 ~-60,0 fire:2");
    settles_at("mender", "use:2 wait:80 up:20 ~60,0 use:2 wait:20");
}

/// One rides the jetski about, into the boat and up to her hook, while another
/// has the boat's wheel and a friend comes in late.
#[test]
fn a_ride_on_the_jetski_settles_on_one_world() {
    let world = at("jetski");
    let ride = "up~1,0:40 up+left:55 up:30 use:1 wait:9 up+right:45 use:1 wait:9 down:30";
    let happens = [(180, Happens::Leaves(1)), (260, Happens::Comes(1, 6))];
    let played = played_as(&world, [1, 2, 3, 0], 700, 5, &happens, &[(0, ride)]);
    let world = played.clients[0].as_ref().unwrap().link.state();
    assert_eq!(world.crew.here(), [1, 6, 3]);
    let ski = world.crafts.list.iter().find(|craft| craft.kind == abyss::craft::CraftKind::Jetski).expect("a jetski");
    assert!((ski.pos - at("jetski").body(1)).length() > 40.0, "nobody rode her");
}

/// One in a sub comes up through the skin of the water and goes down again, by the
/// boat's side and into it, while another rides the jetski round it: it lies as high
/// on every machine, and has no state of its own that a late input could upset.
#[test]
fn a_sub_that_surfaces_and_dives_settles_on_one_world() {
    use abyss::craft::CraftKind;
    use abyss::crew::At;
    let mut world = at("jetski");
    world.step_players(&[1, 2, 3, 0].map(|member| Input { member, away: member == 0, ..Input::NONE }), &mut Vec::new());
    let boat = world.crafts.home().clone();
    let place = boat.frame().to_world(vec3(0.0, 90.0, -20.0));
    let id = world.add_craft(CraftKind::Pike, place, abyss::ways::wrapped(boat.heading - 1.5));
    let diver = world.crew.get_mut(2);
    (diver.at, diver.pos) = (At::Helm { craft: id }, Vec3::ZERO);
    let tracks = [
        (0, "up+right:90 up:40 up+left:50"),
        (1, "a:70 up:60 b:14 wait:20 up+b:50 a:30 ~3,2:20 up+right:40 ~-2,-2:20"),
    ];
    let happens = [(180, Happens::Leaves(2)), (260, Happens::Comes(2, 6))];
    let played = played_as(&world, [1, 2, 3, 0], 600, 6, &happens, &tracks);
    let (mut up, mut down) = (0, 0);
    let mut again = world;
    for inputs in &played.settled {
        let mut events = Vec::new();
        again.step_players(inputs, &mut events);
        for event in &events {
            up += u32::from(matches!(event, abyss::Event::Vessel(abyss::vessels::VesselEvent::Surfaced { .. })));
            down += u32::from(matches!(event, abyss::Event::Vessel(abyss::vessels::VesselEvent::Submerged { .. })));
        }
    }
    assert!(up >= 1 && down >= 1, "up {up} times and down {down}");
}

/// Two on deck and two in the sea want the jetski at once, on the hook and off
/// it, while the boat is under way: she has one rider on every machine.
#[test]
fn a_crew_that_wants_the_hook_at_once_settles_on_one_world() {
    use abyss::craft::{CraftKind, Does};
    use abyss::crew::At;
    let mut world = at("jetski");
    world.step_players(&[1, 2, 3, 4].map(|member| Input { member, ..Input::NONE }), &mut Vec::new());
    let boat = world.crafts.home().clone();
    let stands = |does: Does| abyss::boat::STATIONS.iter().find(|station| station.does == does).expect("a station").to;
    let ski = world.crafts.list.iter_mut().find(|craft| craft.kind == CraftKind::Jetski).expect("a jetski");
    (ski.pos, ski.heading) = (boat.frame().to_world(vec3(-38.0, -56.0, 0.0)).ground().at_height(0.0), boat.heading);
    let places = [
        (2, At::Deck { craft: boat.id }, stands(Does::Crane)),
        (3, At::Deck { craft: boat.id }, stands(Does::Helm)),
        (4, At::Water, boat.frame().to_world(vec3(-38.0, -62.0, -6.0))),
    ];
    for (member, at, pos) in places {
        let diver = world.crew.get_mut(member);
        (diver.at, diver.pos) = (at, pos);
    }
    let tracks = [
        (0, "use:1 wait:11 use:1 wait:33 up:7 use:1 wait:20 down:9"),
        (1, "use:1 wait:11 use:1 wait:5 use:1 wait:41"),
        (2, "use:1 wait:3 wait:60 up+right:90 down:60"),
        (3, "up:3 use:1 wait:8 use:1 wait:33 up+a:8 use:1 wait:3"),
    ];
    let happens = [(200, Happens::Leaves(1)), (300, Happens::Comes(1, 7))];
    let played = played_as(&world, [1, 2, 3, 4], 600, 6, &happens, &tracks);
    let (mut hooked, mut rode) = (0, 0);
    let mut again = world;
    for inputs in &played.settled {
        let mut events = Vec::new();
        again.step_players(inputs, &mut events);
        for event in &events {
            hooked += u32::from(matches!(event, abyss::Event::Vessel(abyss::vessels::VesselEvent::Docked { .. })));
            rode += u32::from(matches!(event, abyss::Event::Boarded { .. }));
        }
    }
    assert!(hooked >= 3 && rode >= 3, "hooked {hooked} times, boarded {rode}");
}

/// Two at the davit want the PIKE at once as the third turns the boat under them: she
/// has one pilot on every machine, on the way down and up again.
#[test]
fn a_crew_that_wants_the_davit_at_once_settles_on_one_world() {
    use abyss::craft::{CraftKind, Does};
    use abyss::crew::At;
    let mut world = at("davit");
    world.step_players(&[1, 2, 3, 4].map(|member| Input { member, ..Input::NONE }), &mut Vec::new());
    let boat = world.crafts.home().clone();
    let stands = |does: Does| abyss::boat::STATIONS.iter().find(|station| station.does == does).expect("a station").to;
    for (member, does) in [(1, Does::Davit), (2, Does::Davit), (3, Does::Helm), (4, Does::Crane)] {
        let diver = world.crew.get_mut(member);
        (diver.at, diver.pos) = (At::Deck { craft: boat.id }, stands(does));
    }
    let tracks = [
        (0, "use:1 wait:30 use:1 wait:55 use:1 wait:200 use:1 wait:40"),
        (1, "use:1 wait:33 use:1 wait:21 use:1 wait:130 use:1 wait:64"),
        (2, "use:1 wait:9 up+right:90 up:120 down+left:60"),
        (3, "wait:40 use:1 wait:90 use:1 wait:50"),
    ];
    let happens = [(200, Happens::Leaves(1)), (300, Happens::Comes(1, 7))];
    let played = played_as(&world, [1, 2, 3, 4], 700, 6, &happens, &tracks);
    let (mut let_go, mut boarded, mut again) = (0, 0, world);
    for inputs in &played.settled {
        let mut events = Vec::new();
        again.step_players(inputs, &mut events);
        for event in &events {
            let sub = again.crafts.list.iter().find(|craft| craft.kind == CraftKind::Pike).map(|craft| craft.id);
            boarded += u32::from(matches!(event, abyss::Event::Boarded { craft, .. } if Some(*craft) == sub));
            let_go += u32::from(matches!(event, abyss::Event::Vessel(abyss::vessels::VesselEvent::Undocked { craft, .. }) if Some(*craft) == sub));
        }
    }
    assert!(boarded >= 2 && let_go >= 1, "boarded {boarded} times, let go {let_go}");
}

/// One gets out of the walking suit and two who swim by it want it at once, and then it
/// does all it can: it has one driver on every machine, and every foot of it stands where it
/// stands on the others.
#[test]
fn a_crew_round_a_walking_suit_settles_on_one_world() {
    use abyss::crew::At;
    let mut world = at("walker");
    world.step_players(&[1, 2, 3, 4].map(|member| Input { member, ..Input::NONE }), &mut Vec::new());
    let suit = world.crafts.list.iter().find(|craft| craft.kind == abyss::craft::CraftKind::Walker).expect("a suit").clone();
    for (member, off) in [(2, vec3(-20.0, 14.0, 6.0)), (3, vec3(-20.0, -14.0, 6.0)), (4, vec3(-34.0, 0.0, 16.0))] {
        let diver = world.crew.get_mut(member);
        (diver.at, diver.pos) = (At::Water, suit.pose(0).to_world(off));
    }
    let tracks = [
        (0, "fire:20 use:1 wait:200 up:60"),
        (1, "wait:44 use:1 up:40 fire:20 up+a:50 b:50 mine:60 ~5,1:20 down:40"),
        (2, "wait:45 use:1 right:40 fire:20 up+a:50 b:50 mine:60 ~5,1:20 up:40"),
        (3, "up:60 wait:200"),
    ];
    let happens = [(200, Happens::Leaves(3)), (260, Happens::Comes(3, 8))];
    let played = played_as(&world, [1, 2, 3, 4], 460, 6, &happens, &tracks);
    let (mut boarded, mut strode, mut again) = (0, 0, world);
    for inputs in &played.settled {
        let mut events = Vec::new();
        again.step_players(inputs, &mut events);
        for event in &events {
            boarded += u32::from(matches!(event, abyss::Event::Boarded { craft, .. } if *craft == suit.id));
            strode += u32::from(matches!(event, abyss::Event::Vessel(abyss::vessels::VesselEvent::Strode { .. })));
        }
    }
    assert!(strode >= 5, "it strode {strode} times");
    assert!(boarded >= 1, "boarded {boarded} times");
}
