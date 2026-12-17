//! Real server policy/zone dispatch with synthetic world-object packets.
use super::*;
use crate::client::{session::feature::testing, ServerProtocol};
use eq_network_game::inventory::InventoryCommand;
use eq_network_game::items::ItemCommand;
use eq_network_game::{doors::DoorAnswer, stamp::Admitted};
use eq_network_game::{doors::DoorCommand, stamp::Stamp};
use eq_network_game::{
    objects::ObjectUpdate,
    world::{Capability, WorldEvent},
};

fn read(protocol: ServerProtocol, opcode: u16, body: &[u8]) -> Vec<Message> {
    let server = servers::server_type(protocol);
    server.wire().messages(opcode, body, server.item_rules())
}

fn staged(protocol: ServerProtocol) -> (Features, World) {
    let server = servers::server_type(protocol);
    let mut features = Features::new(server, "Tester", eq_network_game::food::AutoEat::default());
    let mut world = World::new(5);
    let mut object = vec![0; 222];
    object[12..16].copy_from_slice(&71_u32.to_le_bytes());
    let model = b"IT63_ACTORDEF";
    object[156..156 + model.len()].copy_from_slice(model);
    // Synthetic zlib of one44-byte record: model DOOR, size100, ID3,
    // initial endpoint1 and inversion1. No captured bytes are used.
    let doors = vec![
        1, 0, 120, 156, 115, 241, 247, 15, 98, 192, 11, 82, 128, 152, 153, 129, 145, 145, 129, 1,
        0, 55, 58, 1, 158,
    ];
    for (opcode, body) in [
        (0xf641, vec![0, 0]),
        (0x2c40, object),
        (0xf741, doors),
        (0x8e40, vec![3, 3]),
    ] {
        let messages = read(protocol, opcode, &body);
        assert_eq!(messages.len(), 1);
        for message in messages {
            assert!(!matches!(message, Message::Unreadable { .. }));
            features
                .admit(&message, &mut world, Instant::now())
                .unwrap();
        }
    }
    (features, world)
}

#[test]
fn eqmac_admission_replays_state_and_offers_guarded_ordinary_door_use() {
    for protocol in [ServerProtocol::Takp, ServerProtocol::Quarm] {
        let wire = servers::server_type(protocol).wire();
        let (mut features, mut world) = staged(protocol);
        assert!(features.capabilities().contains(&Capability::GroundItems));
        assert!(features.capabilities().contains(&Capability::Doors));
        let outcome = testing::run_on(wire, |out| features.admitted(&mut world, out));
        outcome.result.unwrap();
        assert_eq!(outcome.sent, []);
        assert!(outcome.events.iter().any(|event| matches!(event,
            ClientEvent::World(WorldEvent::Doors(eq_network_game::doors::DoorUpdate::Spawn(doors)))
                if doors.len() == 1 && doors[0].id == 3 && doors[0].action == Some(3) && doors[0].active_endpoint() == Some(false))));
        assert!(outcome.events.iter().any(|event| matches!(event,
            ClientEvent::World(WorldEvent::Objects(ObjectUpdate::Snapshot(objects)))
                if objects.len() == 1 && objects[0].drop_id == 71)));
        world.player.admit(testing::player(7));
        let click = ClientCommand::Door(
            Stamp {
                session_id: 5,
                created: Instant::now(),
            }
            .on(DoorCommand::Click {
                door_id: 3,
                point: None,
            }),
        );
        let outcome = testing::run_on(wire, |out| features.handle(&click, &mut world, out));
        assert!(outcome.result.unwrap());
        assert_eq!(
            outcome.sent,
            [eq_network_game::doors::eqmac::click(3, 7).unwrap()]
        );
        // The closing action immediately after spawn can leave the hinge at
        // its placed pose. A subsequent received opening really starts motion.
        let outcome = testing::run_on(wire, |out| -> Result<()> {
            for message in read(protocol, 0x8e40, &[3, 2]) {
                features.observe(&message, &mut world, out)?;
            }
            Ok(())
        });
        outcome.result.unwrap();
        assert_eq!(outcome.sent, []);
        let outcome = testing::run_on(wire, |out| features.handle(&click, &mut world, out));
        assert!(outcome.result.unwrap());
        assert_eq!(outcome.sent, []);
        assert!(
            matches!(outcome.events.as_slice(), [ClientEvent::World(WorldEvent::DoorAnswer(Admitted { event: DoorAnswer::Action { error: Some(reason), .. }, .. }))] if reason == "door is moving")
        );
        // Ordinary use waits for the local hinge to settle.
        let outcome = testing::run_on(wire, |out| {
            features.tick(Instant::now() + Duration::from_millis(800), &mut world, out)
        });
        outcome.result.unwrap();
        let outcome = testing::run_on(wire, |out| features.handle(&click, &mut world, out));
        assert!(outcome.result.unwrap());
        assert_eq!(
            outcome.sent,
            [eq_network_game::doors::eqmac::click(3, 7).unwrap()]
        );
        assert_eq!(
            wire.encode(
                &eq_network_game::request::Request::ClickDoor {
                    door_id: 3,
                    held: None
                },
                eq_network_game::request::Sender {
                    name: "Tester",
                    spawn_id: Some(7)
                }
            )
            .unwrap(),
            eq_network_game::doors::eqmac::click(3, 7).unwrap()
        );
    }
}

#[test]
fn a_new_eqmac_zone_replays_empty_state_and_never_reuses_an_old_object() {
    for protocol in [ServerProtocol::Takp, ServerProtocol::Quarm] {
        let server = servers::server_type(protocol);
        let mut features =
            Features::new(server, "Tester", eq_network_game::food::AutoEat::default());
        let mut world = World::new(6);
        world.player.admit(testing::player(7));
        let outcome = testing::run_on(server.wire(), |out| features.admitted(&mut world, out));
        outcome.result.unwrap();
        assert!(outcome.events.iter().any(|event| matches!(event, ClientEvent::World(WorldEvent::Doors(eq_network_game::doors::DoorUpdate::Spawn(doors))) if doors.is_empty())));
        assert!(outcome.events.iter().any(|event| matches!(event, ClientEvent::World(WorldEvent::Objects(ObjectUpdate::Snapshot(objects))) if objects.is_empty())));
        let old_object = ClientCommand::Item(
            Stamp {
                session_id: 6,
                created: Instant::now(),
            }
            .on(ItemCommand::PickUp { drop_id: 71 }),
        );
        let outcome = testing::run_on(server.wire(), |out| {
            features.handle(&old_object, &mut world, out)
        });
        assert!(outcome.result.unwrap());
        assert_eq!(outcome.sent, []);
        assert_eq!(features.holds(&world, Instant::now()), []);
    }
}

#[test]
fn eqmac_policy_routes_pickups_and_foreign_removal_cancels_the_wait() {
    for protocol in [ServerProtocol::Takp, ServerProtocol::Quarm] {
        let wire = servers::server_type(protocol).wire();
        let (mut features, mut world) = staged(protocol);
        world.player.admit(testing::player(7));
        *world.admitted.write(&super::OWNER) = Some(Instant::now());
        let pickup = || {
            ClientCommand::Item(
                Stamp {
                    session_id: 5,
                    created: Instant::now(),
                }
                .on(ItemCommand::PickUp { drop_id: 71 }),
            )
        };
        let outcome = testing::run_on(wire, |out| features.handle(&pickup(), &mut world, out));
        assert!(outcome.result.unwrap());
        assert_eq!(
            outcome.sent,
            [eq_network_game::objects::eqmac::pickup(71, 7)]
        );
        assert!(world.inventory.items().is_empty());
        let outcome = testing::run_on(wire, |out| features.handle(&pickup(), &mut world, out));
        assert!(outcome.result.unwrap());
        assert_eq!(outcome.sent, []);
        let gone = [71_u32.to_le_bytes(), 9_u32.to_le_bytes()].concat();
        let outcome = testing::run_on(wire, |out| {
            hear(
                read(protocol, 0x2b40, &gone),
                &mut features,
                &mut world,
                out,
                true,
            )
        });
        assert!(outcome.result.unwrap().is_none());
        assert_eq!(outcome.sent, []);
        assert!(world.objects.entries().is_empty());
        assert!(world.inventory.items().is_empty());
        assert_eq!(features.holds(&world, Instant::now()), []);
        // A snapshot is authoritative inventory state, not pickup success.
        let outcome = testing::run_on(wire, |out| {
            hear(
                read(protocol, 0xf641, &[0, 0]),
                &mut features,
                &mut world,
                out,
                true,
            )
        });
        assert!(outcome.result.unwrap().is_none());
        assert_eq!(features.holds(&world, Instant::now()), []);
        let denied = [u32::MAX.to_le_bytes(), 7_u32.to_le_bytes()].concat();
        let outcome = testing::run_on(wire, |out| {
            hear(
                read(protocol, 0x2b40, &denied),
                &mut features,
                &mut world,
                out,
                true,
            )
        });
        assert!(outcome.result.unwrap().is_none());
        assert_eq!(features.holds(&world, Instant::now()), []);
    }
}

#[test]
fn projected_empty_cursor_allows_pickup_without_acknowledging_prior_moves() {
    use eq_network_game::inventory::{InventoryMove, InventorySlot, InventoryUpdate, MoveQuantity};

    for protocol in [ServerProtocol::Takp, ServerProtocol::Quarm] {
        let wire = servers::server_type(protocol).wire();
        let (mut features, mut world) = staged(protocol);
        let mut player = testing::player(7);
        player.class = Some(1);
        player.race = 1;
        player.level = 10;
        world.player.admit(player);
        *world.own_spawn = Some(7);
        features
            .admit(
                &Message::Event(WorldEvent::Inventory(InventoryUpdate::Snapshot(vec![
                    testing::item(30),
                ]))),
                &mut world,
                Instant::now(),
            )
            .unwrap();
        *world.admitted.write(&super::OWNER) = Some(Instant::now());
        let movement =
            ClientCommand::Inventory(Stamp::now(5).on(InventoryCommand::Move(InventoryMove {
                sequence: None,
                revision: world.inventory.revision(),
                from: InventorySlot::CURSOR,
                to: InventorySlot(22),
                quantity: MoveQuantity::Whole,
            })));
        assert_eq!(features.refusal(&movement, &world, Instant::now()), None);
        let outcome = testing::run_on(wire, |out| features.handle(&movement, &mut world, out));
        assert!(outcome.result.unwrap());
        assert_eq!(outcome.sent.len(), 1);
        assert_eq!(world.inventory.unresolved_predictions(), 1);
        assert!(!world.inventory.items().contains_key(&InventorySlot::CURSOR));
        let pickup = ClientCommand::Item(
            Stamp {
                session_id: 5,
                created: Instant::now(),
            }
            .on(ItemCommand::PickUp { drop_id: 71 }),
        );
        assert_eq!(features.refusal(&pickup, &world, Instant::now()), None);
        let outcome = testing::run_on(wire, |out| features.handle(&pickup, &mut world, out));
        assert!(outcome.result.unwrap());
        assert_eq!(
            outcome.sent,
            [eq_network_game::objects::eqmac::pickup(71, 7)]
        );
        assert_eq!(world.inventory.unresolved_predictions(), 1);

        let mut item = [0; 360];
        item[..14].copy_from_slice(b"Synthetic item");
        item[180..182].copy_from_slice(&1234_i16.to_le_bytes());
        let outcome = testing::run_on(wire, |out| {
            hear(
                read(protocol, 0x7841, &item),
                &mut features,
                &mut world,
                out,
                true,
            )
        });
        assert!(outcome.result.unwrap().is_none());
        assert_eq!(
            world.inventory.items()[&InventorySlot::CURSOR].details.id,
            1234
        );
        assert_eq!(world.inventory.unresolved_predictions(), 1);
        assert!(!world.inventory.stale());
        let removed = [71_u32.to_le_bytes(), 7_u32.to_le_bytes()].concat();
        let outcome = testing::run_on(wire, |out| {
            hear(
                read(protocol, 0x2b40, &removed),
                &mut features,
                &mut world,
                out,
                true,
            )
        });
        assert!(outcome.result.unwrap().is_none());
        assert_eq!(world.inventory.unresolved_predictions(), 1);
        assert_eq!(features.holds(&world, Instant::now()), []);
    }
}

#[test]
fn pending_eqmac_pickup_allows_inventory_moves_and_cancellation_preserves_their_ledger() {
    use eq_network_game::inventory::{InventoryMove, InventorySlot, InventoryUpdate, MoveQuantity};
    for protocol in [ServerProtocol::Takp, ServerProtocol::Quarm] {
        let wire = servers::server_type(protocol).wire();
        let (mut features, mut world) = staged(protocol);
        let mut player = testing::player(7);
        player.class = Some(1);
        player.race = 1;
        player.level = 10;
        world.player.admit(player);
        *world.own_spawn = Some(7);
        features
            .admit(
                &Message::Event(WorldEvent::Inventory(InventoryUpdate::Snapshot(vec![
                    testing::item(22),
                ]))),
                &mut world,
                Instant::now(),
            )
            .unwrap();
        *world.admitted.write(&super::OWNER) = Some(Instant::now());
        let pickup = ClientCommand::Item(
            Stamp {
                session_id: 5,
                created: Instant::now(),
            }
            .on(ItemCommand::PickUp { drop_id: 71 }),
        );
        let outcome = testing::run_on(wire, |out| features.handle(&pickup, &mut world, out));
        assert!(outcome.result.unwrap());
        assert_eq!(
            outcome.sent,
            [eq_network_game::objects::eqmac::pickup(71, 7)]
        );
        assert!(features.refusal(&pickup, &world, Instant::now()).is_some());
        assert_eq!(
            features
                .holds(&world, Instant::now())
                .iter()
                .map(|(resource, _)| *resource)
                .collect::<Vec<_>>(),
            [actions::Resource::GroundPickup]
        );

        let movement =
            ClientCommand::Inventory(Stamp::now(5).on(InventoryCommand::Move(InventoryMove {
                sequence: None,
                revision: world.inventory.revision(),
                from: InventorySlot(22),
                to: InventorySlot(23),
                quantity: MoveQuantity::Whole,
            })));
        assert_eq!(features.refusal(&movement, &world, Instant::now()), None);
        let outcome = testing::run_on(wire, |out| features.handle(&movement, &mut world, out));
        assert!(outcome.result.unwrap());
        assert_eq!(outcome.sent.len(), 1);
        assert_eq!(world.inventory.unresolved_predictions(), 1);
        assert!(!world.inventory.items().contains_key(&InventorySlot(22)));
        assert!(world.inventory.items().contains_key(&InventorySlot(23)));
        let gone = [71_u32.to_le_bytes(), 9_u32.to_le_bytes()].concat();
        let outcome = testing::run_on(wire, |out| {
            hear(
                read(protocol, 0x2b40, &gone),
                &mut features,
                &mut world,
                out,
                true,
            )
        });
        assert!(outcome.result.unwrap().is_none());
        assert_eq!(outcome.sent, []);
        assert_eq!(features.holds(&world, Instant::now()), []);
        assert_eq!(
            world.inventory.unresolved_predictions(),
            1,
            "pickup cancellation is not an inventory move acknowledgement"
        );
    }
}

#[test]
fn eqmac_snapshot_cancels_the_wait_without_making_a_late_refusal_answer_a_new_pickup() {
    for protocol in [ServerProtocol::Takp, ServerProtocol::Quarm] {
        let wire = servers::server_type(protocol).wire();
        let (mut features, mut world) = staged(protocol);
        world.player.admit(testing::player(7));
        *world.own_spawn = Some(7);
        *world.admitted.write(&super::OWNER) = Some(Instant::now());
        testing::run_on(wire, |out| features.admitted(&mut world, out))
            .result
            .unwrap();
        let pickup = || {
            ClientCommand::Item(
                Stamp {
                    session_id: 5,
                    created: Instant::now(),
                }
                .on(ItemCommand::PickUp { drop_id: 71 }),
            )
        };
        let outcome = testing::run_on(wire, |out| features.handle(&pickup(), &mut world, out));
        assert!(outcome.result.unwrap());
        let outcome = testing::run_on(wire, |out| {
            hear(
                read(protocol, 0xf641, &[0, 0]),
                &mut features,
                &mut world,
                out,
                true,
            )
        });
        assert!(outcome.result.unwrap().is_none());
        assert_eq!(outcome.sent, []);
        assert_eq!(features.holds(&world, Instant::now()), []);
        assert!(world.inventory.items().is_empty());
        let outcome = testing::run_on(wire, |out| features.handle(&pickup(), &mut world, out));
        assert!(outcome.result.unwrap());
        assert_eq!(
            outcome.sent,
            [eq_network_game::objects::eqmac::pickup(71, 7)]
        );
        let refused = [u32::MAX.to_le_bytes(), 7_u32.to_le_bytes()].concat();
        let outcome = testing::run_on(wire, |out| {
            hear(
                read(protocol, 0x2b40, &refused),
                &mut features,
                &mut world,
                out,
                true,
            )
        });
        assert!(outcome.result.unwrap().is_none());
        assert!(features
            .refusal(&pickup(), &world, Instant::now())
            .is_some());
        // The local bound eventually cancels, without another outbound request.
        let outcome = testing::run_on(wire, |out| {
            features.tick(Instant::now() + Duration::from_secs(3), &mut world, out)
        });
        outcome.result.unwrap();
        assert!(
            outcome
                .sent
                .iter()
                .all(|packet| packet.opcode != eq_network_game::objects::eqmac::CLICK_OPCODE),
            "other features may heartbeat, but the pickup is never retried"
        );
        assert_eq!(features.holds(&world, Instant::now()), []);
    }
}

fn ambiguous_item_click_fixture() -> (Features, World) {
    let server = servers::server_type(ServerProtocol::Project1999);
    let mut features = Features::new(server, "Tester", eq_network_game::food::AutoEat::default());
    let mut world = World::new(5);
    *world.admitted.write(&super::OWNER) = Some(Instant::now());
    *world.own_spawn = Some(7);
    world.player.admit(testing::player(7));
    let mut inventory = eq_network_game::inventory::Inventory::default();
    inventory.apply(eq_network_game::inventory::InventoryUpdate::Snapshot(
        Vec::new(),
    ));
    *world.inventory = inventory.into();
    let placed = Message::Event(WorldEvent::Objects(ObjectUpdate::Spawn(
        eq_network_game::objects::GroundObject {
            drop_id: 71,
            model: "IT63_ACTORDEF".into(),
            object_type: 0,
            position: eq_network_game::world::Position::default(),
        },
    )));
    features.admit(&placed, &mut world, Instant::now()).unwrap();
    (features, world)
}

fn ordinary_open_answer() -> Vec<Message> {
    container_open_answer(17, b"Forge")
}

fn container_open_answer(kind: u32, name: &[u8]) -> Vec<Message> {
    let mut body = vec![0; 92];
    for (offset, value) in [(0, 7_u32), (4, 71), (8, 1), (12, kind), (20, 1)] {
        body[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
    body[28..28 + name.len()].copy_from_slice(name);
    read(
        ServerProtocol::Project1999,
        eq_network_game::objects::CONTAINER_OPCODE,
        &body,
    )
}

#[test]
fn ground_item_click_can_receive_matching_ordinary_container_answer() {
    let (mut features, mut world) = ambiguous_item_click_fixture();
    let command = ClientCommand::Item(Stamp::now(5).on(ItemCommand::PickUp { drop_id: 71 }));
    let sent =
        testing::run(|out| apply_commands_now(&[command], &mut features, &mut world, out, true));
    sent.result.unwrap();
    assert_eq!(sent.sent.len(), 1);
    assert_eq!(sent.sent[0].opcode, eq_network_game::objects::CLICK_OPCODE);
    let opened =
        testing::run(|out| hear(ordinary_open_answer(), &mut features, &mut world, out, true));
    opened.result.unwrap();
    assert!(
        opened.sent.is_empty(),
        "a matching answer to the actual object click is asked for"
    );
    assert!(opened.events.iter().any(|event| matches!(event,
        ClientEvent::World(WorldEvent::Objects(ObjectUpdate::Container(view)))
            if view.drop_id == 71 && view.player_id == 7 && view.open)));
}

#[test]
fn a_container_answer_without_an_object_click_still_closes_and_is_not_published() {
    let (mut features, mut world) = ambiguous_item_click_fixture();
    let opened =
        testing::run(|out| hear(ordinary_open_answer(), &mut features, &mut world, out, true));
    opened.result.unwrap();
    assert_eq!(opened.sent.len(), 1);
    assert_eq!(
        opened.sent[0].opcode,
        eq_network_game::objects::CONTAINER_OPCODE
    );
    assert!(!opened.events.iter().any(|event| matches!(event,
        ClientEvent::World(WorldEvent::Objects(ObjectUpdate::Container(view))) if view.open)));
    assert!(!world.container.is_open());
}

#[test]
fn late_item_container_answer_closes_and_blocks_colliding_station_custody() {
    let (mut features, mut world) = ambiguous_item_click_fixture();
    features
        .admit(
            &Message::Event(WorldEvent::Objects(ObjectUpdate::Spawn(
                eq_network_game::objects::GroundObject {
                    drop_id: 72,
                    model: "FORGE".into(),
                    object_type: 17,
                    position: eq_network_game::world::Position::default(),
                },
            ))),
            &mut world,
            Instant::now(),
        )
        .unwrap();
    let pickup = ClientCommand::Item(Stamp::now(5).on(ItemCommand::PickUp { drop_id: 71 }));
    let sent =
        testing::run(|out| apply_commands_now(&[pickup], &mut features, &mut world, out, true));
    sent.result.unwrap();
    assert_eq!(sent.sent.len(), 1);
    let open = ClientCommand::Container(
        Stamp::now(5).on(eq_network_game::tradeskills::ContainerCommand::Open { drop_id: 72 }),
    );
    let sent =
        testing::run(|out| apply_commands_now(&[open], &mut features, &mut world, out, true));
    sent.result.unwrap();
    assert_eq!(sent.sent.len(), 1);
    assert!(world.container.expects(72));
    let reply =
        testing::run(|out| hear(ordinary_open_answer(), &mut features, &mut world, out, true));
    reply.result.unwrap();
    assert_eq!(reply.sent.len(), 1);
    assert!(!world.container.expects(72));
    assert!(!world.container.is_open());
    let other = eq_network_game::objects::ContainerView {
        player_id: 7,
        drop_id: 72,
        open: true,
        object_type: 17,
        icon: 1,
        name: "Other".into(),
    };
    assert!(
        world.container.represents(&other),
        "collision retains the blocked-stream fence"
    );
    assert!(!reply.events.iter().any(|event| matches!(event, ClientEvent::World(WorldEvent::Objects(ObjectUpdate::Container(view))) if view.open)));
    let item = testing::item(4000);
    let contents = testing::run(|out| {
        hear(
            vec![Message::Event(WorldEvent::Inventory(
                eq_network_game::inventory::InventoryUpdate::Set(vec![item]),
            ))],
            &mut features,
            &mut world,
            out,
            true,
        )
    });
    contents.result.unwrap();
    assert!(world.inventory.items().keys().all(|slot| !slot.is_world()));
    assert!(!contents
        .events
        .iter()
        .any(|event| matches!(event, ClientEvent::World(WorldEvent::Inventory(_)))));
}

#[test]
fn alternate_item_answers_reject_duplicates_expiry_and_replaced_placement() {
    for mode in 0..3 {
        let (mut features, mut world) = ambiguous_item_click_fixture();
        let click = || ClientCommand::Item(Stamp::now(5).on(ItemCommand::PickUp { drop_id: 71 }));
        testing::run(|out| apply_commands_now(&[click()], &mut features, &mut world, out, true))
            .result
            .unwrap();
        if mode == 0 {
            testing::run(|out| {
                apply_commands_now(&[click()], &mut features, &mut world, out, true)
            })
            .result
            .unwrap();
        } else if mode == 2 {
            let replacement = world.objects.entries().get(&71).unwrap().clone();
            testing::run(|out| {
                hear(
                    vec![Message::Event(WorldEvent::Objects(ObjectUpdate::Spawn(
                        replacement,
                    )))],
                    &mut features,
                    &mut world,
                    out,
                    true,
                )
            })
            .result
            .unwrap();
        }
        let reply = testing::run(|out| {
            if mode == 1 {
                out.now += std::time::Duration::from_secs(9);
            }
            hear(ordinary_open_answer(), &mut features, &mut world, out, true)
        });
        reply.result.unwrap();
        assert_eq!(reply.sent.len(), 1);
        assert!(!world.container.is_open());
    }
}

#[test]
fn alternate_item_answer_rejects_unsupported_container_type() {
    let (mut features, mut world) = ambiguous_item_click_fixture();
    let click = ClientCommand::Item(Stamp::now(5).on(ItemCommand::PickUp { drop_id: 71 }));
    testing::run(|out| apply_commands_now(&[click], &mut features, &mut world, out, true))
        .result
        .unwrap();
    let mut messages = ordinary_open_answer();
    let Message::Event(WorldEvent::Objects(ObjectUpdate::Container(view))) = &mut messages[0]
    else {
        unreachable!()
    };
    view.object_type = 53;
    let reply = testing::run(|out| hear(messages, &mut features, &mut world, out, true));
    reply.result.unwrap();
    assert_eq!(reply.sent.len(), 1);
    assert!(!world.container.is_open());
}

#[test]
fn provisional_answer_without_tradeskills_owner_still_closes() {
    let (mut features, mut world) = ambiguous_item_click_fixture();
    features.provided.retain(|feature| {
        !feature
            .capabilities()
            .contains(&Capability::WorldContainers)
    });
    let click = ClientCommand::Item(Stamp::now(5).on(ItemCommand::PickUp { drop_id: 71 }));
    let sent =
        testing::run(|out| apply_commands_now(&[click], &mut features, &mut world, out, true));
    sent.result.unwrap();
    assert_eq!(sent.sent.len(), 1);
    let reply =
        testing::run(|out| hear(ordinary_open_answer(), &mut features, &mut world, out, true));
    reply.result.unwrap();
    assert_eq!(reply.sent.len(), 1);
    assert!(!world.container.is_open());
    assert!(!reply.events.iter().any(|event| matches!(event, ClientEvent::World(WorldEvent::Objects(ObjectUpdate::Container(view))) if view.open)));
}

#[test]
fn titanium_ground_providers_have_a_container_answer_owner() {
    for protocol in [
        ServerProtocol::Project1999,
        ServerProtocol::EqEmu,
        ServerProtocol::EqEmuRof2,
        ServerProtocol::Quarm,
        ServerProtocol::Takp,
    ] {
        let server = servers::server_type(protocol);
        let features = Features::new(server, "Tester", eq_network_game::food::AutoEat::default());
        if server.wire().dialect() == eq_network_game::GameDialect::Titanium
            && features.capabilities().contains(&Capability::GroundItems)
        {
            assert!(features
                .capabilities()
                .contains(&Capability::WorldContainers));
        }
    }
}

#[test]
fn alternate_ordinary_lease_survives_reach_and_action_checks_and_is_not_pickup_busy() {
    let (mut features, mut world) = ambiguous_item_click_fixture();
    let click = ClientCommand::Item(Stamp::now(5).on(ItemCommand::PickUp { drop_id: 71 }));
    testing::run(|out| apply_commands_now(&[click], &mut features, &mut world, out, true))
        .result
        .unwrap();
    testing::run(|out| hear(ordinary_open_answer(), &mut features, &mut world, out, true))
        .result
        .unwrap();
    assert!(world.container.is_open());
    let reach = servers::server_type(ServerProtocol::Project1999)
        .wire()
        .reaches()
        .objects;
    assert!(world
        .container
        .check_action(&world, Instant::now(), reach)
        .is_ok());
    let tick = testing::run(|out| {
        features.tick(out.now + std::time::Duration::from_secs(1), &mut world, out)
    });
    tick.result.unwrap();
    assert!(world.container.is_open());
    assert!(world
        .container
        .check_action(&world, Instant::now(), reach)
        .is_ok());
    assert!(!features
        .holds(&world, Instant::now())
        .iter()
        .any(|(resource, _)| *resource == actions::Resource::GroundPickup));
    let item = testing::item(4000);
    testing::run(|out| {
        hear(
            vec![Message::Event(WorldEvent::Inventory(
                eq_network_game::inventory::InventoryUpdate::Set(vec![item]),
            ))],
            &mut features,
            &mut world,
            out,
            true,
        )
    })
    .result
    .unwrap();
    let combine = ClientCommand::Container(Stamp::now(5).on(
        eq_network_game::tradeskills::ContainerCommand::Combine {
            container: eq_network_game::inventory::InventorySlot(1000),
        },
    ));
    let sent =
        testing::run(|out| apply_commands_now(&[combine], &mut features, &mut world, out, true));
    sent.result.unwrap();
    assert_eq!(sent.sent.len(), 1);
    assert_eq!(
        sent.sent[0],
        eq_network_game::tradeskills::titanium_combine(eq_network_game::inventory::InventorySlot(
            1000
        ))
        .unwrap()
    );
}

#[test]
fn ordinary_barrel_reopens_after_unique_open_close_and_actual_clear() {
    let (mut features, mut world) = ambiguous_item_click_fixture();
    let click = || ClientCommand::Item(Stamp::now(5).on(ItemCommand::PickUp { drop_id: 71 }));
    let answer = || container_open_answer(19, b"Barrel");
    testing::run(|out| apply_commands_now(&[click()], &mut features, &mut world, out, true))
        .result
        .unwrap();
    testing::run(|out| hear(answer(), &mut features, &mut world, out, true))
        .result
        .unwrap();
    assert!(world.container.is_open());
    let close = ClientCommand::Container(
        Stamp::now(5).on(eq_network_game::tradeskills::ContainerCommand::Close { drop_id: 71 }),
    );
    let closing =
        testing::run(|out| apply_commands_now(&[close], &mut features, &mut world, out, true));
    closing.result.unwrap();
    assert_eq!(closing.sent.len(), 1);
    assert!(!world.container.idle(), "sending a close is not release");
    testing::run(|out| {
        hear(
            vec![Message::Event(WorldEvent::Inventory(
                eq_network_game::inventory::InventoryUpdate::Cursor(Vec::new()),
            ))],
            &mut features,
            &mut world,
            out,
            true,
        )
    })
    .result
    .unwrap();
    let released = testing::run(|out| {
        hear(
            read(
                ServerProtocol::Project1999,
                0x21ed,
                &[1, 0, 0, 0, 0, 0, 0, 0],
            ),
            &mut features,
            &mut world,
            out,
            true,
        )
    });
    released.result.unwrap();
    assert!(
        released.events.iter().any(|event| matches!(
            event,
            ClientEvent::World(WorldEvent::Inventory(
                eq_network_game::inventory::InventoryUpdate::WorldEmptied
            ))
        )),
        "the client receives the existing release event"
    );
    assert!(world.container.idle());
    testing::run(|out| apply_commands_now(&[click()], &mut features, &mut world, out, true))
        .result
        .unwrap();
    let reopened = testing::run(|out| hear(answer(), &mut features, &mut world, out, true));
    reopened.result.unwrap();
    assert_eq!(
        reopened.sent,
        [] as [eq_network_game::command::EncodedCommand; 0]
    );
    assert!(world.container.is_open());
}

#[test]
fn a_possible_combine_clear_does_not_rearm_the_closing_click() {
    let (mut features, mut world) = ambiguous_item_click_fixture();
    let click = ClientCommand::Item(Stamp::now(5).on(ItemCommand::PickUp { drop_id: 71 }));
    testing::run(|out| apply_commands_now(&[click], &mut features, &mut world, out, true))
        .result
        .unwrap();
    testing::run(|out| hear(ordinary_open_answer(), &mut features, &mut world, out, true))
        .result
        .unwrap();
    let item = testing::item(4000);
    testing::run(|out| {
        hear(
            vec![Message::Event(WorldEvent::Inventory(
                eq_network_game::inventory::InventoryUpdate::Set(vec![item]),
            ))],
            &mut features,
            &mut world,
            out,
            true,
        )
    })
    .result
    .unwrap();
    let combine = ClientCommand::Container(Stamp::now(5).on(
        eq_network_game::tradeskills::ContainerCommand::Combine {
            container: eq_network_game::inventory::InventorySlot(1000),
        },
    ));
    let sent =
        testing::run(|out| apply_commands_now(&[combine], &mut features, &mut world, out, true));
    sent.result.unwrap();
    assert_eq!(sent.sent.len(), 1);
    let close = ClientCommand::Container(
        Stamp::now(5).on(eq_network_game::tradeskills::ContainerCommand::Close { drop_id: 71 }),
    );
    testing::run(|out| apply_commands_now(&[close], &mut features, &mut world, out, true))
        .result
        .unwrap();
    let clear = || {
        read(
            ServerProtocol::Project1999,
            0x21ed,
            &[1, 0, 0, 0, 0, 0, 0, 0],
        )
    };
    testing::run(|out| hear(clear(), &mut features, &mut world, out, true))
        .result
        .unwrap();
    assert!(!world.container.idle());
    assert_eq!(world.objects.click_revision(71), Some(1));
    testing::run(|out| {
        hear(
            vec![Message::Event(WorldEvent::Combine(
                eq_network_game::tradeskills::CombineUpdate::Answered,
            ))],
            &mut features,
            &mut world,
            out,
            true,
        )
    })
    .result
    .unwrap();
    testing::run(|out| hear(clear(), &mut features, &mut world, out, true))
        .result
        .unwrap();
    assert!(world.container.idle());
    assert_eq!(world.objects.click_revision(71), None);
}

#[test]
fn settled_alternate_close_rejects_replay_without_a_new_click() {
    let (mut features, mut world) = ambiguous_item_click_fixture();
    let click = ClientCommand::Item(Stamp::now(5).on(ItemCommand::PickUp { drop_id: 71 }));
    testing::run(|out| apply_commands_now(&[click], &mut features, &mut world, out, true))
        .result
        .unwrap();
    testing::run(|out| {
        hear(
            container_open_answer(19, b"Barrel"),
            &mut features,
            &mut world,
            out,
            true,
        )
    })
    .result
    .unwrap();
    let close = ClientCommand::Container(
        Stamp::now(5).on(eq_network_game::tradeskills::ContainerCommand::Close { drop_id: 71 }),
    );
    testing::run(|out| apply_commands_now(&[close], &mut features, &mut world, out, true))
        .result
        .unwrap();
    testing::run(|out| {
        hear(
            read(
                ServerProtocol::Project1999,
                0x21ed,
                &[1, 0, 0, 0, 0, 0, 0, 0],
            ),
            &mut features,
            &mut world,
            out,
            true,
        )
    })
    .result
    .unwrap();
    assert!(world.container.idle());
    let replay = testing::run(|out| {
        hear(
            container_open_answer(19, b"Barrel"),
            &mut features,
            &mut world,
            out,
            true,
        )
    });
    replay.result.unwrap();
    assert_eq!(replay.sent.len(), 1);
    assert!(!world.container.is_open());
    assert!(!replay.events.iter().any(|event| matches!(event,
        ClientEvent::World(WorldEvent::Objects(ObjectUpdate::Container(view))) if view.open
    )));
}
