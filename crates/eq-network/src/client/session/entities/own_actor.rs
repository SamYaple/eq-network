//! A single validated own-spawn receipt, separate from replaceable map entries.
use super::{Owner, OWNER};
use crate::client::session::feature::{Owned, World};
use eq_network_game::world::{PlayerState, SpawnKind, SpawnState, WorldEvent};

#[derive(Debug, Default)]
pub(in crate::client::session) enum OwnActor {
    #[default]
    Unseen,
    Received {
        id: u16,
        name: String,
        kind: SpawnKind,
    },
    Retired,
}

impl OwnActor {
    fn stage(&mut self, spawn: Option<SpawnState>) {
        if !matches!(self, Self::Unseen) {
            return;
        }
        *self = spawn
            .filter(|spawn| spawn.spawn_id != 0)
            .map_or(Self::Retired, |spawn| Self::Received {
                id: spawn.spawn_id,
                name: spawn.name,
                kind: spawn.kind,
            });
    }

    fn kind_for(&self, player: &PlayerState, own: Option<u16>) -> Option<SpawnKind> {
        match self {
            Self::Received { id, name, kind }
                if own == Some(*id)
                    && player.spawn_id == *id
                    && name.eq_ignore_ascii_case(&player.name) =>
            {
                Some(*kind)
            }
            _ => None,
        }
    }

    pub(super) fn observe(&mut self, event: &WorldEvent, own_death: bool) {
        if own_death {
            self.retire();
            return;
        }
        let Self::Received { id, .. } = self else {
            return;
        };
        let replaced = match event {
            WorldEvent::Spawns(spawns) => spawns.iter().any(|spawn| spawn.spawn_id == *id),
            WorldEvent::Despawn(removed) => *removed == *id,
            _ => false,
        };
        if replaced {
            self.retire();
        }
    }

    pub(super) fn retire(&mut self) {
        *self = Self::Retired;
    }
}

impl Owned<OwnActor, Owner> {
    /// Only the first validated handshake record can stage this admission's receipt.
    pub(in crate::client::session) fn stage_own_actor(&mut self, spawn: Option<SpawnState>) {
        self.write(&OWNER).stage(spawn);
    }
}

impl World {
    pub(in crate::client::session) fn own_actor_kind(&self) -> Option<SpawnKind> {
        if !self.ready() || self.ending() {
            return None;
        }
        self.own_actor
            .kind_for(self.player.as_ref()?, *self.own_spawn)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::session::feature::Feature;
    use crate::client::session::{entities::Entities, feature::testing};
    use eq_network_game::{message::Message, GameDialect};
    use std::time::Instant;

    fn received() -> World {
        let mut body = vec![0; 385];
        body[7..13].copy_from_slice(b"Tester");
        body[340..344].copy_from_slice(&7_u32.to_le_bytes());
        let mut world = World::new(5);
        *world.own_spawn = Some(7);
        let mut player = testing::player(7);
        player.name = "Tester".into();
        world.player.admit(player);
        world.own_actor.stage_own_actor(
            eq_network_game::world::titanium_spawns(&body)
                .unwrap()
                .pop(),
        );
        world
    }

    #[test]
    fn own_actor_receipt_requires_ready_current_profile_identity() {
        let mut world = received();
        assert_eq!(world.own_actor_kind(), None);
        *world.admitted = Some(Instant::now());
        assert_eq!(world.own_actor_kind(), Some(SpawnKind::Player));
        world.player.corrected().unwrap().name = "Other".into();
        assert_eq!(world.own_actor_kind(), None);
        world.player.corrected().unwrap().name = "tESTER".into();
        assert_eq!(world.own_actor_kind(), Some(SpawnKind::Player));
        *world.own_spawn = Some(8);
        assert_eq!(world.own_actor_kind(), None);
        *world.own_spawn = Some(7);
        world.player.corrected().unwrap().spawn_id = 8;
        assert_eq!(world.own_actor_kind(), None);
    }

    #[test]
    fn own_actor_death_and_connection_end_retire_without_later_regrant() {
        for death in [false, true] {
            let mut world = received();
            *world.admitted = Some(Instant::now());
            let mut entities = Entities::new(GameDialect::Titanium);
            if death {
                let mut body = vec![0; 32];
                body[..4].copy_from_slice(&7_u32.to_le_bytes());
                let event = WorldEvent::Death(eq_network_game::zoning::death(&body).unwrap());
                testing::run(|out| entities.observe(&Message::Event(event), &mut world, out))
                    .result
                    .unwrap();
            } else {
                entities.connection_ended(&mut world);
            }
            assert_eq!(world.own_actor_kind(), None);
            let mut body = vec![0; 385];
            body[7..13].copy_from_slice(b"Tester");
            body[340..344].copy_from_slice(&7_u32.to_le_bytes());
            world.own_actor.stage_own_actor(
                eq_network_game::world::titanium_spawns(&body)
                    .unwrap()
                    .pop(),
            );
            assert_eq!(world.own_actor_kind(), None);
            let mut next = received();
            *next.admitted = Some(Instant::now());
            assert_eq!(next.own_actor_kind(), Some(SpawnKind::Player));
        }
    }
}
