# Let a player who bled out on TAKP die

**What was wrong.** On TAKP a player who fell unconscious and got no help lay there for good. The server takes a point every six seconds, down to -11 HP and further. It never ends that death itself: it waits for the client to report it, as the original client does.

The library had the report, but held it back. TAKP's HP reports leave out what the player's items add, so -11 in a report can be a living player, and nothing counted the items for the session yet. The player could only wait until something hit them.

**What changes**

- TAKP: the session now counts what the worn items add (`inventory::takp_item_hit_points`), tells the host at which HP the player is dead (`WorldEvent::DeathThreshold`) and takes `VitalsCommand::BledOut` once server and items together are at -11 or below.
- A wrong count alone must not kill anybody. So the session also wants the server's own sign that the player bleeds: the last report one point below the one before. A player who bleeds out waits six seconds longer for it at most.
- `takp_item_hit_points` counts moves of items in flight as made, and still names them as unsettled. Until now it counted nothing while there were any. TAKP answers a move only when it refuses it, so after one move there was no count until the next zone.
- Project 1999, EQEmu and RoF2: nothing.
- Quarm: nothing yet. Its code looks as if it had the same gap. I would do that separately.

**Evidence** (TAKP at c905527b)

- [`CalcHPRegen`](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/client_mods.cpp#L199-L211) takes the point, and [`DoHPRegen`](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/client_process.cpp#L1914-L1922) sends the report but doesn't look for a death.
- [`HasDied`](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/attack.cpp#L3794-L3801) takes a player below -10 as dead.
- [`Handle_OP_Death`](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/client_packet.cpp#L3473) takes the client's word without a look at the HP. That is why the session is careful with it.
- I tried it on a private TAKP server (c905527b, with no connection to any network), twice in each of two rounds. A character with items that add HP went down and was left alone. It died as soon as the count reached -11, about 20 seconds after it fell, and was back at its bind point. In the first case the server's last report was -46, in the second -11.

**Compatibility.** No public type or function changes, but `takp_item_hit_points` now returns a count while moves are in flight. eq-client already asks for this death once it hears of the threshold, but not after the player has changed their gear in that zone. I have a small branch ready for that.

**Tests.** New:

- `a_player_who_bleeds_out_on_takp_dies_once`
- `takp_counts_what_the_player_wears`
- `a_wrong_count_alone_kills_nobody`
- `a_move_in_flight_counts_as_made`

They and the changed ones fail for each of ten broken versions, among them: no count, a count without what was just put on, and a report taken without the sign that the player bleeds.

**Changed tests**

- `takp_takes_no_bleed_out_report_until_it_counts_what_the_items_add` is now `takp_takes_a_bleed_out_report_only_with_what_the_items_add`: with one HP from an item the player at -11 lives, without it they die.
- Three others hear two reports one point apart where one was enough before.

**Checks.** On Linux (GitHub's `ubuntu-latest`) with Rust 1.99.0, at 1bb8aa7d, every command listed in `AGENTS.md` passes (6,278 tests).

**Not checked.** Windows, and a public server. To try it on a local TAKP server, with a game master beside the player: target the player, `#set hp -5`, and wait half a minute.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
