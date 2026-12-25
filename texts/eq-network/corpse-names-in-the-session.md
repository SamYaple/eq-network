# Make /corpse and /corpsedrag work on a player who died in view

**What was wrong.** When a player dies next to you, `/corpse`, `/corpsedrag` and `/corpsedrop` on the corpse do nothing. The session sends the name from its own spawn table, and after a death that table still has the living name: `Friend` instead of `Friend's corpse12`. The servers ignore the request without a word, until you zone or the corpse is sent again.

This is #66. It says that nothing reads the table's corpse names, but these three commands do. Closes #66.

**What changes.** A spawn that dies in view takes the name of its corpse in the session's table too, as #66 proposes. Two places that worked the name out from the living one now read it from the table: a second death of the same spawn, and the server's rename of an NPC's corpse.

What changes on each server type:
- EQEmu and Project 1999: the three commands name the corpse as the server does.
- Quarm and TAKP: the same, and `Death` carries `corpse_name` there too. A host then shows `a gnoll's corpse` after a death, as it does on EQEmu, and no longer `a gnoll`.
- RoF2: nothing.

The code left Quarm and TAKP out "until it is seen on TAKP". I haven't seen it there, only read it in both servers' source. If you want to see it first, I'll take that part out.

**Evidence.** All three servers name a corpse in `Corpse::CalcCorpseName`, with the same code and the comment "the client does this too, so it's unchangeable" ([EQEmu](https://github.com/EQEmu/EQEmu/blob/8cc44c5c59c6714b0ec60b51048139b7bf11b57c/zone/corpse.cpp#L625-L642), [TAKP](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/corpse.cpp#L649-L664), [Quarm](https://github.com/SecretsOTheP/EQMacEmu/blob/4e606e2357585f4e9c3b8fffc67995c12950e03b/zone/corpse.cpp#L686-L701)). They look a corpse up by exactly that name and return when there is none (EQEmu: [`Handle_OP_CorpseDrag`](https://github.com/EQEmu/EQEmu/blob/8cc44c5c59c6714b0ec60b51048139b7bf11b57c/zone/client_packet.cpp#L5489-L5504), [`OPGMSummon`](https://github.com/EQEmu/EQEmu/blob/8cc44c5c59c6714b0ec60b51048139b7bf11b57c/zone/client_process.cpp#L1883-L1897)). EQEmu sends a rename for an NPC's corpse only, none for a player's. That Project 1999 does the same is inferred from EQEmu.

**Compatibility.** No type or function changes. A host on Quarm or TAKP now gets a `corpse_name` where it got `None`.

**Tests.** A new test lets a player die in view and asks for both commands on EQEmu, Project 1999, Quarm and TAKP. The rename test now lets the NPC die first, as on a server. I checked them with five broken versions: the old code, a table that keeps the living name, no rule for Quarm and TAKP, the rule applied twice, and no lookup for the rename. Each one failed in the test for it.

**Checks.** On Linux with Rust 1.99.1, at aaf6ea04, every command listed in `AGENTS.md` passes (6,250 tests).

**Not checked.** Windows, and a real server. To try it on a local EQEmu: let one of two grouped characters die beside the other and type `/corpsedrag` with the corpse targeted.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
