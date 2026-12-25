//! A session whose computer loses its network for a while.
//!
//! usage: outage serve <address> <seconds>
//!        outage <titanium|mac>[-thread] <server> <seconds>
//! With `-thread` the session reads its socket on a thread of its own, as in a zone.
//! The player's side sends ten messages a second and wants an answer to each.
use eq_network_transport::{legacy::OldSession, modern::Session, Transport};
use std::{
    net::{SocketAddr, UdpSocket},
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};

fn serve(address: SocketAddr, time: Duration) {
    let mut session = Session::serve(UdpSocket::bind(address).unwrap(), time).unwrap();
    let began = Instant::now();
    while began.elapsed() < time {
        match session.receive() {
            Ok(Some(packet)) => drop(session.send(packet.opcode, &packet.body)),
            Ok(None) => (),
            Err(_) => return,
        }
    }
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let address: SocketAddr = arguments[1].parse().unwrap();
    let time = Duration::from_secs(arguments[2].parse().unwrap());
    if arguments[0] == "serve" {
        return serve(address, time);
    }
    let stop = AtomicBool::new(false);
    let thread = arguments[0].ends_with("-thread");
    let mut session: Box<dyn Transport> = if arguments[0].starts_with("mac") {
        Box::new(OldSession::connect_cancellable(address, &stop).unwrap())
    } else {
        Box::new(Session::connect_cancellable(address, false, &stop).unwrap())
    };
    let began = Instant::now();
    let (mut sent, mut answered) = (0u32, 0u32);
    let why = loop {
        let now = began.elapsed();
        if now >= time {
            break "open to the end".to_owned();
        }
        if now + Duration::from_secs(5) < time && now.as_millis() / 100 >= u128::from(sent) {
            // For TAKP's library: a number, and one answer of 60 bytes.
            let body: Vec<u8> = [1, sent, 1, 60, 0]
                .iter()
                .flat_map(|word: &u32| word.to_le_bytes())
                .collect();
            if let Err(error) = session.send(0x5818, &body) {
                break format!("ended with \"{error:#}\"");
            }
            sent += 1;
        }
        let received = if thread {
            session.receive_until(Instant::now() + Duration::from_millis(20))
        } else {
            session.receive()
        };
        match received {
            Ok(Some(_)) => answered += 1,
            Ok(None) => (),
            Err(error) => break format!("ended with \"{error:#}\""),
        }
    };
    println!(
        "  {}: {why} after {:.1} s, {sent} messages sent, {answered} answered",
        arguments[0],
        began.elapsed().as_secs_f32()
    );
}
