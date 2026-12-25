# End sneaking with a second press on TAKP and Quarm

**What was wrong.** On TAKP and Quarm a player who sneaked could not stop on purpose. A second press of Sneak was refused with "You are already sneaking". The player went on at half the walking speed until they attacked, cast a spell, opened a shop or changed zones.

On the EQEmu servers a second press does end it, because the server takes `OP_Sneak` as on and off. The two Mac servers take every `OP_Sneak` as a new attempt to sneak. They end it when the client says so itself, with `OP_SpawnAppearance`, and nothing in the library sent that.

**What changes**

- TAKP and Quarm: a press of Sneak while sneaking sends that packet (type 15, value 0). The server tells everybody except the player, so the session tells the host itself (`AppearanceChange::Sneaking(false)`). It doesn't wait for the ability's recovery, which is for the next attempt.
- Project 1999, EQEmu and RoF2: nothing. The second press goes out as before.

**Evidence**

- TAKP: [`Handle_OP_Sneak`](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/client_packet.cpp#L7772-L7816) and the [sneaking branch of `Handle_OP_SpawnAppearance`](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/client_packet.cpp#L7937-L7953).
- Quarm: the same in [`Handle_OP_Sneak`](https://github.com/SecretsOTheP/EQMacEmu/blob/c2cd2651045ab063b236b08f3a9e83cbf10289e9/zone/client_packet.cpp#L9128-L9173) and [`Handle_OP_SpawnAppearance`](https://github.com/SecretsOTheP/EQMacEmu/blob/c2cd2651045ab063b236b08f3a9e83cbf10289e9/zone/client_packet.cpp#L9298-L9314).
- I tried it on a private TAKP server (c905527b, with no connection to any network): six characters sneaked and stopped again, and another player beside them saw it end each time.
- That the original client sends this packet on a second press is inferred from what the servers accept.

**Compatibility.** **Breaking:** the new `Request::StopSneaking` needs an arm in an exhaustive match. eq-client has none, so it needs only the new pin.

**Tests.** New:

- `a_second_press_of_sneak_ends_it_on_the_mac_servers`: the packet, the news for the host, and that recovery doesn't hold it back.
- `titaniums_second_press_of_sneak_is_the_same_request`.
- `only_the_eqmac_client_says_that_it_stopped_sneaking`: the encoding, and that Titanium has none.

They fail for each of six broken versions, among them: the old refusal, no news for the host, Hide's packet, and the Mac packet on every server.

**Changed test.** `eqmac_abilities_keep_server_stealth_state_and_cancellation_separate_from_recovery` no longer expects the refusal of a second press.

**Checks.** On Linux (GitHub's `ubuntu-latest`) with Rust 1.99.0, at 010c834a, every command listed in `AGENTS.md` passes (6,270 tests).

**Not checked.** Windows, and Quarm's server, where I only read the code. To try it on a local one: sneak with a rogue, ranger, monk or bard, press Sneak again, and see whether the character runs again and a second player no longer sees it sneak.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
