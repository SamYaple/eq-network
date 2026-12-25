//! Runs many Mac sessions against a server on TAKP's transport library over
//! a link that delays and loses datagrams, and says how they ended.
//!
//! usage: rdplab <server> <scenario> <sessions> <seconds> <loss %> <ms one way>
//! Scenarios: `one-ack` loses only the first datagram with an acknowledgment;
//! `selection` sends one message and waits, as at character selection;
//! `zone` sends four a second; `burst` sends 80 in the first 0.8 seconds;
//! `handoff` waits for a last message behind which the server closes at once
//! and lingers for 30 seconds, as TAKP's world does behind the zone's
//! address; `camp` does the same with the zone's linger of one second.
use eq_network_transport::legacy::OldSession;
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap},
    net::{SocketAddr, UdpSocket},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc, Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

type Parcel = Reverse<(Instant, u64, usize, bool, Vec<u8>)>;

struct Link {
    front: UdpSocket,
    back: UdpSocket,
    client: Mutex<Option<SocketAddr>>,
}

#[derive(Default)]
struct Outcome {
    error: Option<String>,
    after: Duration,
    sent: u32,
    handled: u32,
    received: u32,
    wrong: u32,
    slowest: Duration,
}

fn random(state: &AtomicU64) -> u64 {
    let mut x = state.load(Ordering::Relaxed);
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    state.store(x, Ordering::Relaxed);
    x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11
}

fn message(
    index: u32,
    number: u32,
    (answers, size, every): (u32, u32, u32),
    length: usize,
) -> Vec<u8> {
    let mut body = Vec::with_capacity(length);
    for word in [index, number, answers, size, every] {
        body.extend_from_slice(&word.to_le_bytes());
    }
    body.resize(length.max(20), 0);
    body
}

fn play(address: SocketAddr, scenario: &str, index: u32, seconds: u64) -> Outcome {
    let mut out = Outcome::default();
    let stop = AtomicBool::new(false);
    let mut session = OldSession::connect_cancellable(address, &stop).unwrap();
    let began = Instant::now();
    let mut sent_at: Vec<Instant> = Vec::new();
    // Sending ends early enough for every repeat to come through.
    let quiet = Duration::from_secs(seconds.saturating_sub(12));
    let mut run = || -> anyhow::Result<()> {
        loop {
            let now = began.elapsed();
            if now >= Duration::from_secs(seconds) {
                return Ok(());
            }
            let due = match scenario {
                "zone" if now < quiet => u32::try_from(now.as_millis() / 250).unwrap() + 1,
                "zone" => 0,
                "burst" => u32::try_from(now.as_millis() / 10).unwrap().min(79) + 1,
                _ => 1,
            };
            while out.sent < due {
                let wish = match scenario {
                    "zone" => (
                        0,
                        60,
                        if quiet > now + Duration::from_secs(1) {
                            100
                        } else {
                            1000
                        },
                    ),
                    "burst" => (0, 60, 250),
                    _ if out.sent == 0 => (5, 300, 0),
                    _ => (0, 0, 0),
                };
                let length = if out.sent == 0 { 200 } else { 40 };
                session.send(0x5818, &message(index, out.sent, wish, length))?;
                sent_at.push(Instant::now());
                out.sent += 1;
            }
            if let Some(packet) = session.receive()? {
                let number = u32::from_le_bytes(packet.body[0..4].try_into().unwrap());
                let handled = u32::from_le_bytes(packet.body[4..8].try_into().unwrap());
                if number == out.received {
                    out.received += 1;
                } else {
                    out.wrong += 1;
                }
                for at in &sent_at[out.handled as usize..(handled as usize).min(sent_at.len())] {
                    out.slowest = out.slowest.max(at.elapsed());
                }
                out.handled = out.handled.max(handled);
            }
        }
    };
    let result = run();
    out.after = began.elapsed();
    out.error = result.err().map(|error| error.to_string());
    out
}

/// Logs in, hears five messages, asks, and waits for the last message.
fn part(address: SocketAddr, closing: u32, index: u32, seconds: u64) -> Outcome {
    let mut out = Outcome::default();
    let stop = AtomicBool::new(false);
    let mut session = OldSession::connect_cancellable(address, &stop).unwrap();
    let began = Instant::now();
    let mut run = || -> anyhow::Result<()> {
        session.send(0x5818, &message(index, 0, (5, 300, 0), 200))?;
        out.sent = 1;
        while out.received < 6 {
            anyhow::ensure!(
                began.elapsed() < Duration::from_secs(seconds),
                "no last message in time"
            );
            let Some(packet) = session.receive()? else {
                continue;
            };
            let number = u32::from_le_bytes(packet.body[0..4].try_into().unwrap());
            if number == out.received {
                out.received += 1;
            } else {
                out.wrong += 1;
            }
            if out.received == 5 && out.sent == 1 {
                session.send(0x0180, &message(index, 1, (1, 200, closing), 40))?;
                out.sent = 2;
            }
        }
        session.close()
    };
    let result = run();
    out.after = began.elapsed();
    out.error = result.err().map(|error| error.to_string());
    if out.error.is_none() {
        out.slowest = out.after;
    }
    out.handled = out.sent;
    out
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let server: SocketAddr = arguments[0].parse().unwrap();
    let scenario = arguments[1].clone();
    let sessions: usize = arguments[2].parse().unwrap();
    let seconds: u64 = arguments[3].parse().unwrap();
    let loss: f64 = arguments[4].parse().unwrap();
    let delay = Duration::from_millis(arguments[5].parse().unwrap());
    let links: Arc<Vec<Link>> = Arc::new(
        (0..sessions)
            .map(|_| {
                let back = UdpSocket::bind("127.0.0.1:0").unwrap();
                back.connect(server).unwrap();
                Link {
                    front: UdpSocket::bind("127.0.0.1:0").unwrap(),
                    back,
                    client: Mutex::new(None),
                }
            })
            .collect(),
    );
    let (parcels, waiting) = mpsc::channel::<Parcel>();
    {
        let links = Arc::clone(&links);
        thread::spawn(move || {
            let mut heap: BinaryHeap<Parcel> = BinaryHeap::new();
            loop {
                let wait = heap.peek().map_or(Duration::from_secs(1), |next| {
                    next.0 .0.saturating_duration_since(Instant::now())
                });
                if let Ok(parcel) = waiting.recv_timeout(wait) {
                    heap.push(parcel);
                }
                while heap.peek().is_some_and(|next| next.0 .0 <= Instant::now()) {
                    let Reverse((_, _, link, to_server, data)) = heap.pop().unwrap();
                    if to_server {
                        let _ = links[link].back.send(&data);
                    } else if let Some(client) = *links[link].client.lock().unwrap() {
                        let _ = links[link].front.send_to(&data, client);
                    }
                }
            }
        });
    }
    let serial = Arc::new(AtomicU64::new(0));
    let seed: u64 = std::env::var("SEED").map_or(0, |seed| seed.parse().unwrap());
    let (lost, carried) = (Arc::new(AtomicU64::new(0)), Arc::new(AtomicU64::new(0)));
    for link in 0..sessions {
        let dropped_ack = Arc::new(AtomicBool::new(false));
        for to_server in [true, false] {
            let (links, parcels, serial) =
                (Arc::clone(&links), parcels.clone(), Arc::clone(&serial));
            let (lost, carried, dropped_ack) = (
                Arc::clone(&lost),
                Arc::clone(&carried),
                Arc::clone(&dropped_ack),
            );
            let scenario = scenario.clone();
            let state = AtomicU64::new(
                (link as u64 + 1 + seed * 10_000) * 2_654_435_761 + u64::from(to_server),
            );
            thread::Builder::new()
                .stack_size(256 * 1024)
                .spawn(move || {
                    let mut buffer = vec![0; 2048];
                    loop {
                        let length = if to_server {
                            let Ok((length, client)) = links[link].front.recv_from(&mut buffer)
                            else {
                                continue;
                            };
                            *links[link].client.lock().unwrap() = Some(client);
                            length
                        } else {
                            let Ok(length) = links[link].back.recv(&mut buffer) else {
                                continue;
                            };
                            length
                        };
                        carried.fetch_add(1, Ordering::Relaxed);
                        let lose = if scenario == "one-ack" {
                            !to_server
                                && buffer[1] & 4 != 0
                                && !dropped_ack.swap(true, Ordering::Relaxed)
                        } else {
                            (random(&state) % 1_000_000) as f64 / 10_000.0 < loss
                        };
                        if lose {
                            lost.fetch_add(1, Ordering::Relaxed);
                            continue;
                        }
                        let number = serial.fetch_add(1, Ordering::Relaxed);
                        let _ = parcels.send(Reverse((
                            Instant::now() + delay,
                            number,
                            link,
                            to_server,
                            buffer[..length].to_vec(),
                        )));
                    }
                })
                .unwrap();
        }
    }
    let players: Vec<_> = (0..sessions)
        .map(|index| {
            let address = links[index].front.local_addr().unwrap();
            let scenario = scenario.clone();
            thread::sleep(Duration::from_millis(3));
            thread::Builder::new()
                .stack_size(512 * 1024)
                .spawn(move || {
                    let index = u32::try_from(index).unwrap();
                    match scenario.as_str() {
                        "handoff" => part(address, u32::MAX, index, seconds),
                        "camp" => part(address, u32::MAX - 1, index, seconds),
                        _ => play(address, &scenario, index, seconds),
                    }
                })
                .unwrap()
        })
        .collect();
    let mut errors: BTreeMap<String, Vec<f32>> = BTreeMap::new();
    let (mut fine, mut unheard, mut wrong) = (0, 0, 0);
    let mut slowest = Vec::new();
    for player in players {
        let out = player.join().unwrap();
        wrong += out.wrong;
        if let Some(error) = out.error {
            errors
                .entry(error)
                .or_default()
                .push(out.after.as_secs_f32());
        } else if scenario != "selection" && scenario != "one-ack" && out.handled < out.sent {
            unheard += 1;
        } else {
            fine += 1;
        }
        slowest.push(out.slowest.as_secs_f32());
    }
    slowest.sort_by(f32::total_cmp);
    println!(
        "{scenario}, {sessions} sessions of {seconds} s, {loss} % lost, {} ms one way: {fine} fine, {unheard} with messages the server never got, {wrong} messages out of order; {} of {} datagrams lost",
        delay.as_millis(),
        lost.load(Ordering::Relaxed),
        carried.load(Ordering::Relaxed),
    );
    for (error, times) in &errors {
        let first = times.iter().copied().fold(f32::MAX, f32::min);
        println!(
            "  ended with \"{error}\": {} (the first after {first:.1} s)",
            times.len()
        );
    }
    if scenario == "handoff" || scenario == "camp" {
        let at = |part: f32| slowest[((slowest.len() - 1) as f32 * part) as usize];
        println!(
            "  the last message came after: median {:.2} s, 90 % {:.2} s, 99 % {:.2} s, longest {:.2} s",
            at(0.5),
            at(0.9),
            at(0.99),
            at(1.0)
        );
    }
    if scenario == "zone" || scenario == "burst" {
        let at = |part: f32| slowest[((slowest.len() - 1) as f32 * part) as usize];
        println!(
            "  slowest message per session until its effect came back: median {:.2} s, 90 % {:.2} s, longest {:.2} s",
            at(0.5),
            at(0.9),
            at(1.0)
        );
    }
}
