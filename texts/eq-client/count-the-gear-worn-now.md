# Let a player who changed their gear bleed out on TAKP

This needs eq-p99-tools/eq-network#LIBRARYPR, and moves the pin to it.

**What was wrong.** On TAKP the client has to report the death of a player who bled out. For that it counts the server's HP together with what the player's items add. After the player had put on or taken off a piece of gear with HP, it stopped counting until the next zone, because the Mac servers never confirm such a change. So that player lay there unconscious until something hit them.

**What changes**

- The client counts what is worn when the server's report arrives, as the shown HP already do.
- The pin moves to eq-network PINSHA. Before that, the library takes no such report on TAKP at all.

The other servers name such a death themselves, so nothing changes there.

**Evidence.** In the eq-network pull request, with links to TAKP's code. On a private TAKP server, with no connection to any network, a character who had just put on a bangle with 35 HP died at -11 HP with it, and came back at its bind point.

**Tests.** New: `a_bleed_out_counts_the_gear_as_it_was_last_changed`. A player takes off a piece with 100 HP and is dead at a report of -11. With the piece on again it takes -111.

**Checks.** CLIENTCHECKS

**Not checked.** A public server. To try it on a local TAKP server, with a game master beside the player: take off something that adds HP, `#set hp -5` on the player, and wait half a minute.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
