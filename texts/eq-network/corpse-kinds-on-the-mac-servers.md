# Let players summon and drag the corpse they come back to on Quarm and TAKP

**What was wrong.** On Quarm and TAKP we took every player's corpse in a spawn record for a creature's, and every creature's for a player's. The server sends the zone's corpses in these records when a player comes in. So after a corpse run `/corpse` and dragging refused the player's own corpse.

A corpse whose owner died in view was right, because we work that kind out ourselves.

**What changes**

- Quarm and TAKP: 3 is a player's corpse and 2 is any other. `/corpse`, dragging and, on Quarm, dropping now work for a player's corpse from a spawn record.
- In eq-client the names over corpses, the choice between Luclin and classic models and the map's label follow the kind, so they are right as well. It needs only the new pin.
- Project 1999, EQEmu and RoF2: nothing.

**Evidence**

- `Corpse::FillSpawnStruct` writes 3 for a player's corpse and 2 otherwise, on [TAKP](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/corpse.cpp#L1486-L1498) and on [Quarm](https://github.com/SecretsOTheP/EQMacEmu/blob/4e606e2357585f4e9c3b8fffc67995c12950e03b/zone/corpse.cpp#L2013-L2025). Their Mac encoders copy the byte. The comment in their `Spawn_Struct` says the opposite, and we followed it.
- The program numbers them the same way: Zeal, the public add-on for this client, has [`Player, NPC, NPCCorpse, PlayerCorpse`](https://github.com/CoastalRedwood/Zeal/blob/e0063d260c177dcc0ed9f37092588de2d8b92097/Zeal/game_structures.h#L132) for the type in the program's spawn.

**For #71 (Titanium), which this does not change:** EQEmu sent the same two numbers until [February 2015](https://github.com/EQEmu/EQEmu/commit/cefff6506f4446f58bd06a6413af09b86349c07f). Since then it sends 2 for every corpse, so there only the name tells them apart. P99 split off long before, so 3 may be a player's corpse there too. That is inferred; your recordings can settle it.

**Compatibility.** No type or function changes.

**Tests.** New: a player's and a creature's corpse in both packets that carry spawn records. It fails with the old order, and when both numbers give the same kind.

**Checks.** On Linux (GitHub's `ubuntu-latest`) with Rust 1.99.0, at d2049903, every command listed in `AGENTS.md` passes (6,250 tests).

**Not checked.** Windows, and a real server. To try it: die on a local TAKP server, go back to the zone from the bind point, target the corpse and type `/corpse`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
