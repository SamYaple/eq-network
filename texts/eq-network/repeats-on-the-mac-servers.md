# Stay connected at TAKP's character selection when a packet is lost

**What was wrong.** On TAKP a single lost packet could end the wait at character selection after 30 seconds, with "server did not acknowledge a packet".

Every packet carries a packet number. TAKP's server drops a number it has seen before it reads the rest, and we repeated a packet under its old number. So when the server's acknowledgement got lost, it ignored every repeat and never acknowledged again. In a zone the next message brings a new acknowledgement, and nobody notices. At character selection and creation we send nothing else, and after ten repeats the session gave up.

There was a second mistake next to it. When packets are missing further back, TAKP's server uses another form of acknowledgement: it names one packet, and a bit field counts on from there. We counted that field from packet one. Early in a session we could take a packet for acknowledged that the server never got.

**What changes**

- TAKP (login, world and zone): every repeat has a packet number of its own, as from the original clients. The message inside keeps its number, so the server still takes it once. How often and how long we repeat stays the same. The second form is read as the server means it.
- Quarm: repeats have new numbers there too. Its server compares them with nothing and never sends the second form, so players notice nothing.
- Project 1999, EQEmu and RoF2: nothing. They use the other kind of session.

**Evidence**

- TAKP's servers use [rdplib](https://github.com/solar984/rdp) since August, a reconstruction of the original clients' transport. Its [description](https://github.com/solar984/rdp/blob/4de42fed009da7e999326ab27df36185c9b2b562/docs/PROTOCOL.md) says: "A retransmission keeps its reliable message ID but gets the sender's current packet sequence."
- [`rx_validate_seqnum_arrival`](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/submodules/rdplib/src/rx.c#L223-L260) drops a number it has seen, or one more than 64 behind the newest. [`rx_append_ack`](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/submodules/rdplib/src/rx.c#L454-L512) writes the second form.
- Quarm's [`ProcessPacket`](https://github.com/SecretsOTheP/EQMacEmu/blob/c2cd2651045ab063b236b08f3a9e83cbf10289e9/common/eq_stream.cpp#L2016) only stores the number.

I ran `OldSession` against a small server on that library, over a link that loses and delays packets (not part of this PR):

| Lost | Sessions | Ended before | Ended after |
| --- | --- | --- | --- |
| only the first acknowledgement, at character selection | 100 | 100 | 0 |
| 1 % of all packets, 45 s at character selection | 1,000 | 14 | 0 |
| 5 % of all packets, 45 s at character selection | 500 | 35 | 0 |
| 5 % of all packets, 80 messages in 0.8 s | 1,200 | 83 | 0 |

With the change, every message arrived once and in order. In a zone no session ended either way (800 sessions of a minute, four messages a second, 2 to 10 % loss).

The new packet numbers do nearly all of this. With them alone, 1 of the 1,200 sessions in the last row still ended. That we could take a packet for acknowledged is from reading the code; no run showed it.

**Compatibility.** No type or function changes.

**Tests.** New: 70 messages whose acknowledgements are lost, with the server's rule for packet numbers, and an acknowledgement after a gap. The test for the resend expects the new number. They fail for each of five broken versions: the old number, one new number for all repeats, a new number with the old checksum, the bit field counted from packet one, and the named packet left open.

**Checks.** On Linux (GitHub's `ubuntu-latest`) with Rust 1.99.0, at 8957e28a, every command listed in `AGENTS.md` passes (6,252 tests).

**Not checked.** Windows, and a real TAKP server. To try it on a local one under Linux: `sudo tc qdisc add dev lo root netem loss 20%`, wait a minute at character selection, a few times. `sudo tc qdisc del dev lo root` ends the loss.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
