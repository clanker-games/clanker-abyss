//! Four players of the game over real iroh, all on this machine: what
//! `tests/matches.rs` checks over a link in memory.
//!
//! `cargo run -q -p tools --release --example crew-check` opens four
//! endpoints that reach each other by IP address, with no relay and nothing
//! sent elsewhere, and plays twenty seconds at 60 Hz, each on its own track.
//! `-- --webrtc` goes as a page in a browser does. `-- grampus` begins in
//! that scenario. All four must settle on the same inputs, and on the state
//! `sim` gives for them.

use std::process::ExitCode;
use std::time::Duration;
// A clock is read here and nowhere in the game: this only times it.
#[allow(clippy::disallowed_types)]
use std::time::Instant;

use abyss::{Tuning, World};
use engine::prelude::*;
use net::{DirectEndpoint, DirectRelay, IrohPackets, Packets, Reach, Rollback, RollbackLink};

const END: u64 = 1200;
const SEATS: u32 = World::PLAYERS;
const WINDOW: u32 = 12;
const TOKEN: u64 = 0x00AB_1555;

const TRACKS: [&str; SEATS as usize] = [
    "up~1,0:20 mine~-2,1:30 fire up+a:25 right~7,-2:10 b+up:20",
    "left:20 up~4,1:30 up+a:30 use up~-3,2:40 fire:5 b:30",
    "~260,0 up:35 use wait:2 up+right~1,0:50 use left+a~-3,0:30",
    "left~2,0:30 right+a:40 up~-5,3:50 mine:20 use tablet:2 ~9,6:12 fire:2 tablet:2",
];

struct Client {
    link: RollbackLink<World, DirectRelay<IrohPackets>>,
    track: Script,
    settled: Vec<Vec<Input>>,
    again: u64,
    stalls: u64,
    slowest: Duration,
}

impl Client {
    #[allow(clippy::disallowed_types)]
    fn tick(&mut self) -> Result<(), String> {
        let began = Instant::now();
        let mut events = Vec::new();
        let again = self.link.poll(&mut events, &mut self.settled);
        self.again += again.map_err(|error| error.to_string())?;
        if self.link.frame() < END {
            let local = self.track.input_at(self.link.frame());
            let stepped = self.link.step(local, &mut events, &mut self.settled);
            self.stalls += u64::from(!stepped && !self.link.rollback().ready());
        }
        self.slowest = self.slowest.max(began.elapsed());
        Ok(())
    }

    fn done(&self) -> bool {
        self.link.frame() >= END && self.settled.len() as u64 >= END
    }
}

fn links(reach: &Reach) -> Result<Vec<IrohPackets>, String> {
    let mut ends = Vec::new();
    let mut addresses = Vec::new();
    for _ in 0..SEATS {
        let mut end = DirectEndpoint::open(reach.clone(), Duration::from_secs(20))?;
        addresses.push(end.address()?.unwrap_or_default().to_string());
        ends.push(end);
    }
    let mut links = Vec::new();
    for (seat, end) in (0..).zip(ends) {
        links.push(end.link(seat, &addresses)?);
    }
    for _ in 0..2000 {
        for from in 0..links.len() {
            while let Some((to, text)) = links[from].take_signal() {
                links[to as usize].signal(from as u32, text);
            }
        }
        if links.iter_mut().all(IrohPackets::ready) {
            break;
        }
        for link in &mut links {
            if let Some(why) = link.take_error() {
                return Err(why);
            }
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    for link in &mut links {
        link.wait_ready(Duration::from_secs(1))?;
    }
    Ok(links)
}

fn check(reach: &Reach, start: &str) -> Result<(), String> {
    let tuning = Tuning {
        start: start.into(),
        ..Tuning::default()
    };
    let world = World::new(9, tuning);
    let links = links(reach)?;
    println!("crew-check: {SEATS} players connected");
    let mut clients: Vec<Client> = (0..)
        .zip(links)
        .map(|(seat, packets)| {
            let mut rollback = Rollback::new(SEATS, seat, World::ROLLBACK_DELAY, WINDOW);
            for at in 0..SEATS {
                rollback.member(at, at as u8 + 1);
            }
            let text = format!("{} ", TRACKS[seat as usize]).repeat(12);
            Client {
                link: RollbackLink::new(rollback, DirectRelay::new(SEATS, seat, TOKEN, packets), world.clone()),
                track: Script::parse_for::<World>(&text).unwrap_or_default(),
                settled: Vec::new(),
                again: 0,
                stalls: 0,
                slowest: Duration::ZERO,
            }
        })
        .collect();
    for _ in 0..END + 600 {
        if clients.iter().all(Client::done) {
            break;
        }
        for client in &mut clients {
            client.tick()?;
        }
        std::thread::sleep(Duration::from_micros(16_667));
    }
    let mut script = Script::new();
    for inputs in &clients[0].settled {
        script.add(inputs, 1);
    }
    let mut runner = Run::from_state(world, 0, script).runner();
    runner.run_to(END);
    let want = state_hash(runner.state());
    for (seat, client) in clients.iter().enumerate() {
        println!(
            "crew-check: player {seat} settled {} frames, stepped {} again, waited {} at its window, \
             its longest turn took {:.2} ms",
            client.settled.len(),
            client.again,
            client.stalls,
            client.slowest.as_secs_f64() * 1000.0
        );
        if !client.done() {
            return Err("the match did not settle in its time".to_string());
        }
        if client.settled != clients[0].settled || client.link.rollback().desync().is_some() {
            return Err(format!("player {seat} settled on other inputs than player 0"));
        }
        let hash = state_hash(client.link.state());
        if hash != want {
            return Err(format!("player {seat} ended on hash {hash}, and sim gives {want}"));
        }
    }
    println!("crew-check: all ended on hash {want}, which sim gives");
    for client in clients {
        client.link.into_relay().into_packets().close();
    }
    Ok(())
}

fn main() -> ExitCode {
    let (mut reach, mut start) = (Reach::Local, "boat".to_string());
    for word in std::env::args().skip(1) {
        match word.as_str() {
            "--webrtc" => reach = Reach::WebRtc { stun: false },
            other => start = other.to_string(),
        }
    }
    match check(&reach, &start) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("crew-check: failed: {why}");
            ExitCode::FAILURE
        }
    }
}
