# Notice the player's own death by poison on TAKP

**What was wrong.** When a tick of poison or another damage spell kills the player on TAKP, the server tells everybody about it except the player. The library knew that and left it open. For the player, nothing happens: the character goes on standing there, and after 25 seconds the server closes the session. They then have to log in again to come back at their bind point.

I saw it on a private TAKP server (c905527b, with no connection to any network): "died of poison: NOT NOTICED after 26.0 s, server closed session". With this change the same death was noticed after 1.9 seconds.

**What changes.** Whatever kills a player, TAKP first cancels a trade in the player's own name, whether one is open or not. The session now takes this packet for the player's death if

- no trade is open, and the session closed none in the last ten seconds,
- the server's last report has the player's HP at the threshold for death or below,
- and no other word of the death comes within a second.

Then `WorldEvent::Death` names the player, without a killer, and the session asks for the way home as after any other death.

On each server type:

- **TAKP:** as above.
- **Quarm:** nothing. It already tells such a death by its bind offer.
- **EQEmu (Titanium), Project 1999, RoF2:** nothing. They name the death to the player.

**Evidence** (TAKP at c905527b)

- [`GenerateDeathPackets`](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/attack.cpp#L3270-L3282) skips the player for a tick of damage and for a death by their own hand.
- [`SendLogoutPackets`](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/client.cpp#L440-L447) is the cancel. Only [`Client::Death`](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/attack.cpp#L1296) and [`Sacrifice`](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/client.cpp#L3539) call it.
- [`GoToDeath`](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/zoning.cpp#L845-L854) starts the 25 seconds.
- The ten seconds and the one second are my choice. A cancel that answers the session's own looks the same, so the ten seconds leave it time to arrive.

**Compatibility.** No public type or function changes. eq-client needs only the new pin.

**Tests.** Three, in `eqmac_death_tests.rs`:

- `takps_farewell_is_the_players_death_where_it_names_none`: the death by poison, up to the way home.
- `a_death_takp_names_is_told_once_with_its_killer`: a blow, which the server does name.
- `a_cancel_that_can_mean_something_else_is_no_death`: an open trade, a trade just closed, another player's name, and HP above the threshold.

I checked them with nine broken versions, among them: no wait for a better word, any HP, any name, and a death told twice. Every one failed at least one test.

**Checks.** On Linux (GitHub's `ubuntu-latest`) with Rust 1.99.0, at ad8865a9, every command listed in `AGENTS.md` passes (6,254 tests).

**Still open**

- A player who dies of poison with a trade window open, or within ten seconds after closing one, is still not told.
- A player who bleeds out while unconscious is not covered. There the server waits for the client's word, and the library holds it back until it can count what the player's items add.

**Not checked.** Windows, and a public server. To try it on a local TAKP server, with a game master beside the player:

1. Target the player: `#set hp 60`.
2. `#npctypespawn 614`, then target that skeleton: `#npccast <player's name> 825`. The spell takes 200 points a tick.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
