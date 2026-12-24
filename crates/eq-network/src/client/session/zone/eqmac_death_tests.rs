//! Deaths TAKP names to everybody but the player, and the one it leaves to
//! the client, through its own features and its wire's reading.
use super::super::{
    exchange::{Exchange, Stage},
    feature::testing,
};
use super::*;
use crate::client::ServerProtocol;
use crate::world::{ItemHitPoints, Position, WorldEvent};
use eq_network_game::{
    command::EncodedCommand,
    control::VitalsCommand,
    exchange::{eqmac, Partner, TradeCommand},
    food::AutoEat,
    inventory::{Inventory, InventoryUpdate},
    quarm,
    stamp::Stamp,
    zoning::{BindPoint, Death},
};

/// An admitted player, spawn 7, whose bind point the zone has told.
struct Life {
    server: &'static dyn servers::ServerType,
    features: Features,
    world: World,
    began: Instant,
}

impl Life {
    fn new(protocol: ServerProtocol) -> Self {
        let server = servers::server_type(protocol);
        let mut features = Features::new(server, "Tester", AutoEat::default());
        let mut world = World::new(5);
        *world.own_spawn = Some(7);
        world.player.admit(testing::player(7));
        *world.admitted.write(&super::OWNER) = Some(Instant::now());
        testing::run_on(server.wire(), |out| features.admitted(&mut world, out))
            .result
            .unwrap();
        let mut life = Self {
            server,
            features,
            world,
            began: Instant::now(),
        };
        life.hears(
            0.0,
            vec![Message::Bind(BindPoint {
                zone_id: 2,
                position: Position::default(),
            })],
        );
        life
    }

    /// Hears these messages this many seconds in and serves the timers, as
    /// one turn of the zone's loop: the deaths the host heard of, and how
    /// often the player asked to leave the zone.
    fn hears(&mut self, seconds: f32, messages: Vec<Message>) -> (Vec<Death>, usize) {
        let outcome = testing::run_on(self.server.wire(), |out| -> Result<()> {
            out.now = self.began + Duration::from_secs_f32(seconds);
            let (features, world) = (&mut self.features, &mut self.world);
            hear(messages, features, world, out, true)?;
            features.tick(out.now, world, out)?;
            settle(features, world, out, true)?;
            Ok(())
        });
        outcome.result.unwrap();
        let deaths = outcome.events.into_iter().filter_map(|event| match event {
            ClientEvent::World(WorldEvent::Death(death)) => Some(death),
            _ => None,
        });
        let asked = outcome.sent.iter();
        let asked = asked.filter(|packet| packet.opcode == quarm::ZONE_CHANGE);
        (deaths.collect(), asked.count())
    }

    /// Asks this many seconds in, as a host would, that the player bled out:
    /// what went to the server, and how many deaths the host heard of.
    fn asks(&mut self, seconds: f32) -> (Vec<EncodedCommand>, usize) {
        let command = ClientCommand::Vitals(Stamp::now(5).on(VitalsCommand::BledOut));
        let outcome = testing::run_on(self.server.wire(), |out| -> Result<()> {
            out.now = self.began + Duration::from_secs_f32(seconds);
            let (features, world) = (&mut self.features, &mut self.world);
            assert!(features.handle(&command, world, out)?);
            settle(features, world, out, true)?;
            Ok(())
        });
        outcome.result.unwrap();
        let deaths = outcome
            .events
            .iter()
            .filter(|event| matches!(event, ClientEvent::World(WorldEvent::Death(_))));
        (outcome.sent, deaths.count())
    }

    /// What a tick of poison that kills sends the player: their HP, without
    /// what their items add, and a trade's cancel in this spawn's name.
    fn farewell(&self, current: i32, by: u16) -> Vec<Message> {
        let mut body = by.to_le_bytes().to_vec();
        body.extend([0, 0]);
        let mut messages = vec![Message::Event(WorldEvent::HitPoints {
            spawn_id: 7,
            current,
            maximum: 2008,
            items: ItemHitPoints::LeftOutOfCurrent,
        })];
        messages.extend(self.server.wire().messages(
            eqmac::CANCEL_OPCODE,
            &body,
            self.server.item_rules(),
        ));
        assert_eq!(messages.len(), 2);
        messages
    }
}

#[test]
fn takps_farewell_is_the_players_death_where_it_names_none() {
    let mut life = Life::new(ServerProtocol::Takp);
    let poison = life.farewell(-531, 7);
    assert_eq!(life.hears(1.0, poison), (vec![], 0));
    assert_eq!(life.hears(1.9, vec![]), (vec![], 0));
    let (deaths, _) = life.hears(2.0, vec![]);
    let [death] = &deaths[..] else {
        panic!("{deaths:?}");
    };
    assert_eq!(
        (death.spawn_id, death.killer_id, death.corpse_id),
        (7, 0, 7)
    );
    assert!(life.world.lifecycle.is_dead());
    // The dead player asks their way home, once.
    assert_eq!(life.hears(2.1, vec![]), (vec![], 1));
    assert_eq!(life.hears(5.0, vec![]), (vec![], 0));
}

#[test]
fn a_death_takp_names_is_told_once_with_its_killer() {
    let mut life = Life::new(ServerProtocol::Takp);
    let named = Death {
        spawn_id: 7,
        killer_id: 8,
        corpse_id: 7,
        bind_zone_id: 0,
        corpse_name: None,
    };
    let mut blow = life.farewell(-12, 7);
    blow.push(Message::Event(WorldEvent::Death(named.clone())));
    assert_eq!(life.hears(1.0, blow).0, [named]);
    assert_eq!(life.hears(3.0, vec![]).0, []);
}

#[test]
fn a_player_who_bleeds_out_on_takp_dies_once() {
    let mut life = Life::new(ServerProtocol::Takp);
    let mut player = testing::player(7);
    (player.level, player.race, player.class) = (34, 1, Some(1));
    life.world.player.admit(player);
    let mut inventory = Inventory::default();
    inventory.apply(InventoryUpdate::Snapshot(vec![testing::worn_item(1, 25)]));
    *life.world.inventory = inventory.into();
    let report = |current| {
        vec![Message::Event(WorldEvent::HitPoints {
            spawn_id: 7,
            current,
            maximum: 2008,
            items: ItemHitPoints::LeftOutOfCurrent,
        })]
    };
    // The server takes a point every six seconds. Its -35 is -10 with the
    // items' 25, and that player lives.
    for (seconds, current) in [(1.0, -33), (7.0, -34), (13.0, -35)] {
        assert_eq!(life.hears(seconds, report(current)), (vec![], 0));
        assert_eq!(life.asks(seconds), (vec![], 0), "at {current}");
    }
    life.hears(19.0, report(-36));
    assert_eq!(life.asks(19.0), (vec![quarm::bled_out(7, 34).unwrap()], 1));
    // The dead player asks their way home once, and the server's farewell
    // is no second death.
    let farewell = life.farewell(-36, 7);
    assert_eq!(life.hears(19.1, farewell), (vec![], 1));
    assert_eq!(life.hears(25.0, vec![]), (vec![], 0));
}

#[test]
fn a_cancel_that_can_mean_something_else_is_no_death() {
    let trade = Exchange {
        with: 8,
        partner: Partner::Player,
        stage: Stage::Open,
    };
    // Not dying, another's name, no HP known, and a server that names every
    // death otherwise.
    for (protocol, current, by, known) in [
        (ServerProtocol::Takp, -10, 7, true),
        (ServerProtocol::Takp, -531, 8, true),
        (ServerProtocol::Takp, -531, 7, false),
        (ServerProtocol::Quarm, -531, 7, true),
    ] {
        let mut life = Life::new(protocol);
        let mut messages = life.farewell(current, by);
        if !known {
            messages.remove(0);
        }
        life.hears(1.0, messages);
        assert_eq!(life.hears(9.0, vec![]).0, [], "{protocol:?} {current} {by}");
        assert!(!life.world.lifecycle.is_dead());
    }
    // The end of a trade, whose window it closes.
    let mut life = Life::new(ServerProtocol::Takp);
    *life.world.exchange = trade.into();
    let ended = life.farewell(-531, 7);
    life.hears(1.0, ended);
    assert!(life.world.exchange.is_none());
    assert_eq!(life.hears(9.0, vec![]).0, []);
    // The answer to the player's own cancel, while that can still come.
    let mut life = Life::new(ServerProtocol::Takp);
    *life.world.exchange = trade.into();
    let close = ClientCommand::Trade(Stamp::now(5).on(TradeCommand::Cancel));
    testing::run_on(life.server.wire(), |out| {
        out.now = life.began + Duration::from_secs(1);
        life.features.handle(&close, &mut life.world, out)
    })
    .result
    .unwrap();
    for (seconds, deaths) in [(10.9, 0), (13.0, 1)] {
        let answer = life.farewell(-11, 7);
        life.hears(seconds, answer);
        assert_eq!(life.hears(seconds + 1.0, vec![]).0.len(), deaths);
    }
}
