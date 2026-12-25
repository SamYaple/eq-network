# Keep unseen triggers from being targeted on Quarm and TAKP

**What was wrong.** On Quarm and TAKP we left a spawn's body type unread, so a host could not know which spawns can't be targeted. In eq-client the target keys take the nearest NPCs, drawn or not, and so they pick a zone's unseen triggers too. These servers undo such a choice and record the player for a possible hack. TAKP's public database has 2,804 spawn points with such NPCs, in 131 zones.

**What changes**

- Quarm and TAKP: a spawn says its body type, and `GameDialect::targeting` names the types that can't be targeted: 11, 60, 66 and 67.
- eq-client already follows these rules for its target keys, clicks and map. It needs the new pin and one test changed; I have that ready.
- Project 1999, EQEmu and RoF2: nothing.

**Evidence**

- The body type is at 78 in the spawn record, on [TAKP](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/common/patches/mac_structs.h#L158) and on [Quarm](https://github.com/SecretsOTheP/EQMacEmu/blob/4e606e2357585f4e9c3b8fffc67995c12950e03b/common/patches/mac_structs.h#L158). Their Mac encoders fill it in ([TAKP](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/common/patches/mac.cpp#L367), [Quarm](https://github.com/SecretsOTheP/EQMacEmu/blob/4e606e2357585f4e9c3b8fffc67995c12950e03b/common/patches/mac.cpp#L457)).
- `Mob::IsUnTargetable` lists the types, on [TAKP](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/mob.cpp#L5061-L5068) and on [Quarm](https://github.com/SecretsOTheP/EQMacEmu/blob/4e606e2357585f4e9c3b8fffc67995c12950e03b/zone/mob.cpp#L5223-L5230). `Handle_OP_TargetCommand` puts the old target back and records the player ([TAKP](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/client_packet.cpp#L8211-L8229), [Quarm](https://github.com/SecretsOTheP/EQMacEmu/blob/4e606e2357585f4e9c3b8fffc67995c12950e03b/zone/client_packet.cpp#L9582-L9600)).
- Inferred: the original program doesn't send such a target. Only for `/target` do the servers [say that it does](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/client_packet.cpp#L8169-L8180), and there they record nothing.

**Stricter than the servers in one case.** They let a spawn of type 66 pass if its race isn't the invisible man's (127). This rule goes by the body type alone. TAKP's database has four such NPCs, by their names helpers too (`Invisman`, `Utilman`, `SHHBarconv`, `NXSEslofinv`).

**Left open.** Whether the program also hides these spawns' names, as Titanium's does for types above 64. The servers' `bodytypes.h` says so, but it is shared with EQEmu. If your read of the program confirms it, it is one number in `EQMAC_TARGETING`.

**Compatibility.** Nothing to change in a host. `SpawnState::body_type` is now set on these servers, and `targets::EQMAC_TARGETING` is new.

**Tests.** The body type and what is refused, in both packets that carry spawn records; and the whole list of refused types. They fail when the body type stays unread, is read from the next field, when type 66 is missing, with Titanium's rules, and without rules.

**Checks.** On Linux (GitHub's `ubuntu-latest`) with Rust 1.99.0, at 70a249a0, every command listed in `AGENTS.md` passes (6,252 tests).

**Not checked.** Windows, and a real server. To try it: go to Grieg's End on a local TAKP server and press F8 a few times; the server's player events should show no "attempting to target something untargetable".

🤖 Generated with [Claude Code](https://claude.com/claude-code)
