# Name the corpse and the spell of a resurrection right on TAKP

**What was wrong.** When a player on TAKP is offered a resurrection, eq-network names the corpse without its first two letters and gives a wrong number for the spell. TAKP and Quarm place these two differently in the same packet, and eq-network reads both servers' packets in Quarm's way.

The answer to the server was right all along, because the packet goes back unchanged. So a resurrection works. Only a program that shows or uses the two sees them wrong. In eq-client these are the script log and the script reports.

**What changes.**

| | Spell | Corpse |
| --- | --- | --- |
| Quarm | 4 bytes at 156 | from 160 |
| TAKP | 2 bytes at 156 | from 158 |

Both have the same length, so eq-network looks at the two bytes at 158. Quarm has the upper half of the spell's number there, which is 0 for every spell. TAKP has the first two letters of the corpse's name.

- TAKP: the spell and the corpse are right, in the offer and after it.
- Quarm: nothing.
- EQEmu, Project 1999 and RoF2: nothing. They have their own packet.

**Evidence.** `Resurrect_Struct` of [TAKP](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/common/eq_packet_structs.h#L2052-L2068) and of [Quarm](https://github.com/SecretsOTheP/EQMacEmu/blob/4e606e2357585f4e9c3b8fffc67995c12950e03b/common/eq_packet_structs.h#L1857-L1872), and the places where [TAKP](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/spells.cpp#L3412-L3435) and [Quarm](https://github.com/SecretsOTheP/EQMacEmu/blob/4e606e2357585f4e9c3b8fffc67995c12950e03b/zone/spells.cpp#L3656-L3675) fill it. TAKP's was the same in the version named in your docs.

**Compatibility.** No type or function changes.

**Tests.** A new test reads both servers' offers, and the test of a completed resurrection now also has TAKP's layout. I checked them with four broken versions: only Quarm's layout, only TAKP's, the spell always read as four bytes, and the completion left as it was. Each one failed in the test for it.

**Checks.** On Linux with Rust 1.99.1, at 713cde12, every command listed in `AGENTS.md` passes (6,250 tests).

**Not checked.** Windows, and a real server.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
