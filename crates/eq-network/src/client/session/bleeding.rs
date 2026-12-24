//! The player's own deaths that TAKP never names to them.
//!
//! TAKP tells a player killed by a blow that they died (`OP_Death`), but
//! not one killed by a tick of damage or by their own hand, nor one who
//! bleeds out while unconscious (`zone/attack.cpp` `GenerateDeathPackets`,
//! `CalcHPRegen` in `zone/client_mods.cpp`).
//!
//! The server ends the first two lives itself: it leaves the corpse, and
//! closes the session 25 seconds later unless the player asks their way
//! home (`zone/zoning.cpp` `GoToDeath`). Whatever kills a player, it first
//! cancels a trade in their own name, open or not (`zone/client.cpp`
//! `SendLogoutPackets`), and it does that at no other time. The session
//! takes this farewell for the player's death where no trade explains it
//! and the server's own word doesn't follow.
//!
//! It never ends the third. The official client reports such a death
//! itself, and TAKP takes the report without checking the player's HP
//! (`zone/client_packet.cpp` `Handle_OP_Death`). The host asks for the
//! report when it finds the player's HP, with what their items add, at the
//! threshold; the session refuses one the server's own word rules out.
//!
//! Either way the player is then dead to every feature and to the host, as
//! if the server had said so: the session hears the death it made happen
//! ([`World::happened`]) as it hears the server's, so one feature,
//! transfers, owns the death.
//!
//! TAKP's report leaves out what the player's items add, so a living
//! player in HP gear can show the threshold, and TAKP kills whoever the
//! client names. So the session takes a report only once it can count what
//! the items add, on the server type's own rule ([`ItemCount`]), and that
//! count with the server's report is at or below the threshold. Until a
//! server type has a count, the session refuses every report and names no
//! threshold, so a host asks for none.
//!
//! A wrong count alone must not kill a living player either. The server's
//! reports show by themselves whether the player bleeds: it takes one point
//! every six seconds, and only from a player at 0 HP or below
//! (`CalcHPRegen`). So the last report must also be one point below the one
//! before it, which costs a player who bleeds out six seconds at most.
use super::{
    feature::{Feature, Handled, Out, Refused, World},
    zoning, ClientCommand, ClientEvent,
};
use anyhow::Result;
use eq_network_game::{control::VitalsCommand, stamp::Stamped};
use eq_network_game::{
    exchange::ExchangeUpdate,
    inventory::{takp_item_hit_points, Wearer},
    message::Message,
    request::Request,
    world::{Capability, WorldEvent},
};
use std::time::{Duration, Instant};

/// How long the server's own word of a death may follow its farewell. Both
/// leave in one step, so only a lost packet comes between them.
const NAMED: Duration = Duration::from_secs(1);

/// How long after the session's own cancel of a trade the server's answer
/// may come. The answer looks like the farewell.
const ANSWER: Duration = Duration::from_secs(10);

/// How a server type counts the HP the player's items add, which its HP
/// report leaves out, from what the session knows of them; or why it
/// cannot. Only called once the player's items are known.
pub(super) type ItemCount = fn(&World) -> Result<i32, &'static str>;

/// The one worn effect among TAKP's items that adds HP, and how much:
/// Spiritual Discipline, on the Bandana of Joanne's Discipline (item 29555).
/// Read from TAKP's own database (`utils/sql/database_full`, the dump of
/// 2026-11-18), where 723 items have a worn effect.
const SPIRITUAL_DISCIPLINE: (u32, i64) = (2072, 150);

/// The HP TAKP counts for the player's items ([`takp_item_hit_points`]).
///
/// It leaves out an item above the player's level, which TAKP counts only
/// for an account of status 80 or more.
pub(super) fn takp_items(world: &World) -> Result<i32, &'static str> {
    let wearer = world.player.as_ref().and_then(|player| {
        Some(Wearer {
            level: player.level,
            race: player.race,
            class: player.class?,
        })
    });
    let Some(wearer) = wearer else {
        return Err("The player's class is not known, so their items cannot be counted");
    };
    let (discipline, adds) = SPIRITUAL_DISCIPLINE;
    let count = takp_item_hit_points(&world.inventory, wearer, |spell_id, _| {
        Some(if spell_id == discipline { adds } else { 0 })
    });
    Ok(i32::try_from(count.hit_points).unwrap_or(i32::MAX))
}

/// Reporting that the player bled out, at the HP the server type takes as
/// death.
pub(super) struct BleedingOut {
    /// The HP at or below which the server leaves the player's death to the
    /// client.
    threshold: i32,
    /// How the server type counts the HP the player's items add; None
    /// until the session has its rule, which holds every report back.
    items: Option<ItemCount>,
    /// The player's current HP in the server's last report for them, which
    /// leaves out what equipped items add.
    reported: Option<i32>,
    /// Whether that report was one point below the one before it, as the
    /// server's reports of a player who bleeds are.
    bleeding: bool,
    /// When the server said farewell to the player, while the death it
    /// means has no name yet.
    farewell: Option<Instant>,
}

/// The death the server would have named: the player's corpse keeps their
/// spawn ID, as TAKP's own death packets say.
fn death(spawn_id: u16) -> Message {
    Message::Event(WorldEvent::Death(zoning::Death {
        spawn_id: u32::from(spawn_id),
        killer_id: 0,
        corpse_id: u32::from(spawn_id),
        bind_zone_id: 0,
        corpse_name: None,
    }))
}

impl BleedingOut {
    pub(super) const fn new(threshold: i32, items: Option<ItemCount>) -> Self {
        Self {
            threshold,
            items,
            reported: None,
            bleeding: false,
            farewell: None,
        }
    }

    /// Keeps the server's last word on the player's HP. The same report
    /// again says nothing new.
    fn note(&mut self, message: &Message, world: &World) {
        if let Message::Event(WorldEvent::HitPoints {
            spawn_id, current, ..
        }) = message
        {
            if world.is_player(*spawn_id) && self.reported != Some(*current) {
                self.bleeding = self.reported.and_then(|hp| hp.checked_sub(1)) == Some(*current);
                self.reported = Some(*current);
            }
        }
    }

    /// The player's HP, the server's last report with what their items add,
    /// if it is a bleed-out, or why not.
    fn dying(&self, world: &World) -> Result<i32, &'static str> {
        if world.lifecycle.is_dead() {
            return Err("The player is already dead");
        }
        let Some(count) = self.items else {
            return Err(
                "The session cannot count the HP the player's items add on this server yet",
            );
        };
        let Some(reported) = self.reported else {
            return Err("No HP report yet, so the player cannot have bled out");
        };
        if !world.inventory.received() || world.inventory.stale() {
            return Err("The player's items are not known, so their HP cannot be counted");
        }
        let current = reported.saturating_add(count(world)?);
        if current > self.threshold {
            return Err("The player's HP, with what their items add, is above the death threshold");
        }
        if !self.bleeding {
            return Err("The server's last reports do not show the player bleeding");
        }
        Ok(current)
    }
}

impl Feature for BleedingOut {
    #[cfg(test)]
    fn kept_rules(&self) -> Vec<(&'static str, String)> {
        vec![("own_death_report", format!("{:?}", Some(self.threshold)))]
    }

    fn capabilities(&self) -> Vec<Capability> {
        vec![Capability::BleedingOut]
    }

    /// Takes the server's farewell, which looks like the end of a trade. It
    /// means a death only where no trade is open or was just closed, and
    /// where the HP reported just before allow it.
    fn explain(&mut self, message: &mut Message, world: &World, now: Instant) {
        let Message::Event(WorldEvent::Exchange(ExchangeUpdate::Cancelled { by })) = message else {
            return;
        };
        let answered = world
            .trade_closed
            .is_some_and(|closed| now.saturating_duration_since(closed) < ANSWER);
        if world.is_player(*by)
            && world.exchange.is_none()
            && !answered
            && self.reported.is_some_and(|hp| hp <= self.threshold)
        {
            self.farewell = Some(now);
            *message = Message::Withheld;
        }
    }

    fn hears(&self, message: &Message, world: &World) -> bool {
        matches!(message, Message::Event(WorldEvent::HitPoints { spawn_id, .. }) if world.is_player(*spawn_id))
    }

    fn admit(&mut self, message: &Message, world: &mut World, _now: Instant) -> Result<()> {
        self.note(message, world);
        Ok(())
    }

    /// Tells the host the HP the server type takes as death, once the
    /// session can count what the player's items add there: a host asks
    /// for nothing it would refuse.
    fn admitted(&mut self, _world: &mut World, out: &mut Out<'_, '_>) -> Result<()> {
        if self.items.is_none() {
            return Ok(());
        }
        out.log.send(ClientEvent::World(WorldEvent::DeathThreshold(
            self.threshold,
        )))
    }

    fn owns(&self, command: &ClientCommand) -> bool {
        matches!(
            command,
            ClientCommand::Vitals(Stamped {
                command: VitalsCommand::BledOut,
                ..
            })
        )
    }

    /// Reports the player's death, and makes it so for the whole session.
    fn carry_out(
        &mut self,
        _command: &ClientCommand,
        world: &mut World,
        out: &mut Out<'_, '_>,
    ) -> Handled {
        let current = match self.dying(world) {
            Ok(current) => current,
            Err(reason) => return Err(Refused::because(reason).into()),
        };
        let Some(spawn_id) = *world.own_spawn else {
            return Err(Refused::because("The zone never named the player's spawn").into());
        };
        let Some(level) = world.player.as_ref().map(|player| player.level) else {
            return Err(Refused::because("The zone never described the player").into());
        };
        out.request(&Request::BledOut { level })?;
        out.log.diagnostic(format!(
            "Death: reported that the player bled out at {current} HP with what their items add (threshold {})",
            self.threshold
        ))?;
        world.happened(death(spawn_id));
        Ok(())
    }

    fn observe(
        &mut self,
        message: &Message,
        world: &mut World,
        _out: &mut Out<'_, '_>,
    ) -> Result<()> {
        self.note(message, world);
        Ok(())
    }

    /// Makes the death known that the server's farewell meant, where its own
    /// word of it has not come.
    fn tick(&mut self, now: Instant, world: &mut World, out: &mut Out<'_, '_>) -> Result<()> {
        let unnamed = self
            .farewell
            .is_some_and(|said| now.saturating_duration_since(said) >= NAMED);
        if !unnamed {
            return Ok(());
        }
        self.farewell = None;
        let Some(spawn_id) = world.own_spawn.filter(|_| !world.lifecycle.is_dead()) else {
            return Ok(());
        };
        out.log.diagnostic(
            "Death: the server said farewell to the player and named no death, as after a tick of damage"
                .into(),
        )?;
        world.happened(death(spawn_id));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::{feature::testing, inventory::Carried, wire};
    use super::*;
    use eq_network_game::stamp::Stamp;
    use eq_network_game::{
        command::EncodedCommand,
        inventory::{Inventory, InventoryItem, InventorySlot, InventoryUpdate},
        items::{EquipmentRules, WornEffect},
        world::ItemHitPoints,
    };
    use std::time::Instant;

    /// The server's report of this spawn's HP, without what items add.
    fn report(spawn_id: u16, current: i32) -> Message {
        Message::Event(WorldEvent::HitPoints {
            spawn_id,
            current,
            maximum: 100,
            items: ItemHitPoints::LeftOutOfCurrent,
        })
    }

    fn bled_out() -> ClientCommand {
        ClientCommand::Vitals(
            Stamp {
                session_id: 5,
                created: Instant::now(),
            }
            .on(VitalsCommand::BledOut),
        )
    }

    /// A server type's count that finds the player's items add `HP`.
    #[allow(clippy::unnecessary_wraps, reason = "the signature every count has")]
    const fn adding<const HP: i32>(_world: &World) -> Result<i32, &'static str> {
        Ok(HP)
    }

    /// An admitted player, spawn 7, whose items the session knows.
    fn world() -> World {
        let mut world = World::new(5);
        let mut player = testing::player(7);
        (player.level, player.race, player.class) = (34, 1, Some(1));
        world.player.admit(player);
        *world.own_spawn = Some(7);
        *world.admitted = Some(Instant::now());
        let mut inventory = Inventory::default();
        inventory.apply(InventoryUpdate::Snapshot(Vec::new()));
        *world.inventory = inventory.into();
        world
    }

    /// Runs a step against the `EQMac` wire, which carries the report.
    fn eqmac<R>(step: impl FnOnce(&mut Out<'_, '_>) -> R) -> testing::Outcome<R> {
        testing::run(|out| {
            out.wire = &wire::EqMac;
            step(out)
        })
    }

    /// Hears the server report this HP for this spawn.
    fn hear(bleeding: &mut BleedingOut, world: &mut World, spawn_id: u16, current: i32) {
        eqmac(|out| bleeding.observe(&report(spawn_id, current), world, out))
            .result
            .unwrap();
    }

    /// The host's report: what went out, and the session's diagnostics.
    fn ask(bleeding: &mut BleedingOut, world: &mut World) -> (Vec<EncodedCommand>, Vec<String>) {
        let outcome = eqmac(|out| bleeding.handle(&bled_out(), world, out));
        outcome.result.unwrap();
        let said = outcome
            .events
            .into_iter()
            .filter_map(|event| match event {
                ClientEvent::Diagnostic(said) => Some(said),
                _ => None,
            })
            .collect();
        (outcome.sent, said)
    }

    #[test]
    fn the_host_hears_the_threshold_as_the_zone_admits_the_player() {
        let mut bleeding = BleedingOut::new(-11, Some(adding::<0>));
        let mut world = world();
        let outcome = testing::run(|out| bleeding.admitted(&mut world, out));
        outcome.result.unwrap();
        assert!(matches!(
            outcome.events[..],
            [ClientEvent::World(WorldEvent::DeathThreshold(-11))]
        ));
        assert_eq!(bleeding.capabilities(), [Capability::BleedingOut]);
        assert!(bleeding.owns(&bled_out()));
    }

    #[test]
    fn a_report_goes_out_only_at_the_threshold_with_what_the_items_add() {
        let mut bleeding = BleedingOut::new(-11, Some(adding::<25>));
        let mut world = world();
        // No report yet: nothing goes out.
        let (sent, said) = ask(&mut bleeding, &mut world);
        assert_eq!(sent, []);
        assert!(said[0].contains("No HP report"), "{said:?}");
        // The server's -35 is -10 with the items' 25; another spawn's
        // report is not the player's.
        hear(&mut bleeding, &mut world, 7, -35);
        hear(&mut bleeding, &mut world, 8, -50);
        let (sent, said) = ask(&mut bleeding, &mut world);
        assert_eq!(sent, []);
        assert!(said[0].contains("above the death threshold"), "{said:?}");
        let news = world.take_news();
        assert!(news.is_empty(), "{news:?}");
        // -36 is -11 with them: it goes out, and the player's death is news.
        hear(&mut bleeding, &mut world, 7, -36);
        let (sent, _) = ask(&mut bleeding, &mut world);
        assert_eq!(sent, [eq_network_game::quarm::bled_out(7, 34).unwrap()]);
        let news = world.take_news();
        let [Message::Event(WorldEvent::Death(death))] = &news[..] else {
            panic!("{news:?}");
        };
        assert_eq!(
            (death.spawn_id, death.killer_id, death.corpse_id),
            (7, 0, 7)
        );
    }

    #[test]
    fn no_report_goes_out_while_the_players_items_are_unknown() {
        // A living player in HP gear: the server's -11 leaves their items'
        // HP out.
        let mut bleeding = BleedingOut::new(-11, Some(adding::<0>));
        let mut world = world();
        *world.inventory = Carried::default();
        hear(&mut bleeding, &mut world, 7, -11);
        let (sent, said) = ask(&mut bleeding, &mut world);
        assert_eq!(sent, []);
        assert!(said[0].contains("items are not known"), "{said:?}");
        let news = world.take_news();
        assert!(news.is_empty(), "{news:?}");
    }

    #[test]
    fn a_server_type_without_a_count_takes_no_report_and_names_no_threshold() {
        let mut bleeding = BleedingOut::new(-11, None);
        let mut world = world();
        let outcome = testing::run(|out| bleeding.admitted(&mut world, out));
        outcome.result.unwrap();
        assert!(outcome.events.is_empty(), "{:?}", outcome.events);
        // Knowing the player's items opens nothing.
        hear(&mut bleeding, &mut world, 7, -200);
        let (sent, said) = ask(&mut bleeding, &mut world);
        assert_eq!(sent, []);
        assert!(said[0].contains("cannot count"), "{said:?}");
        assert!(!world.lifecycle.is_dead());
    }

    #[test]
    fn a_report_before_admission_counts() {
        let mut bleeding = BleedingOut::new(-11, Some(adding::<0>));
        let mut world = world();
        for current in [-11, -12] {
            bleeding
                .admit(&report(7, current), &mut world, Instant::now())
                .unwrap();
        }
        let (sent, _) = ask(&mut bleeding, &mut world);
        assert_eq!(sent.len(), 1);
    }

    #[test]
    fn a_wrong_count_alone_kills_nobody() {
        // This count misses what the player's items add, so it takes a
        // living player for one far below the threshold.
        let mut bleeding = BleedingOut::new(-11, Some(adding::<0>));
        let mut world = world();
        for current in [80, -50, -45, -45] {
            hear(&mut bleeding, &mut world, 7, current);
            assert_eq!(ask(&mut bleeding, &mut world).0, [], "at {current}");
        }
        let (_, said) = ask(&mut bleeding, &mut world);
        assert!(said[0].contains("do not show"), "{said:?}");
        // The server takes one point only from a player who bleeds. Its
        // report a second time changes nothing.
        hear(&mut bleeding, &mut world, 7, -46);
        hear(&mut bleeding, &mut world, 7, -46);
        assert_eq!(ask(&mut bleeding, &mut world).0.len(), 1);
    }

    #[test]
    fn takp_counts_what_the_player_wears() {
        let with_effect = |mut item: InventoryItem, spell_id| {
            item.details.equipment = Some(EquipmentRules {
                worn: Some(WornEffect {
                    spell_id,
                    effect_type: 2,
                    level: 0,
                    level2: 0,
                }),
                ..EquipmentRules::default()
            });
            item
        };
        let mut world = world();
        assert_eq!(takp_items(&world), Ok(0));
        // Haste adds no HP; the discipline adds 150 to the item's own 100.
        let mut items = vec![
            with_effect(testing::worn_item(1, 25), 998),
            with_effect(testing::worn_item(2, 100), 2072),
            testing::worn_item(22, 400),
        ];
        let mut inventory = Inventory::default();
        inventory.apply(InventoryUpdate::Snapshot(items.clone()));
        *world.inventory = inventory.clone().into();
        assert_eq!(takp_items(&world), Ok(275));
        // What the player just put on counts, whatever the server says of it.
        items[2].slot = InventorySlot(20);
        inventory.apply(InventoryUpdate::Prediction(items));
        *world.inventory = inventory.into();
        assert_eq!(takp_items(&world), Ok(675));
        // Without a class nothing can be told.
        let mut player = testing::player(7);
        player.class = None;
        world.player.admit(player);
        assert!(takp_items(&world).is_err());
    }

    #[test]
    fn a_heal_after_the_report_rules_it_out() {
        let mut bleeding = BleedingOut::new(-11, Some(adding::<0>));
        let mut world = world();
        for current in [-20, 15] {
            hear(&mut bleeding, &mut world, 7, current);
        }
        let (sent, said) = ask(&mut bleeding, &mut world);
        assert_eq!(sent, []);
        assert_eq!(said.len(), 1);
    }

    #[test]
    fn the_dead_report_no_second_death() {
        let mut bleeding = BleedingOut::new(-11, Some(adding::<0>));
        let mut world = world();
        hear(&mut bleeding, &mut world, 7, -10);
        hear(&mut bleeding, &mut world, 7, -11);
        assert_eq!(ask(&mut bleeding, &mut world).0.len(), 1);
        // The zone loop hands the news on; transfers marks the death.
        world.take_news();
        world.died();
        let (sent, said) = ask(&mut bleeding, &mut world);
        assert_eq!(sent, []);
        assert!(said[0].contains("already dead"), "{said:?}");
    }
}
