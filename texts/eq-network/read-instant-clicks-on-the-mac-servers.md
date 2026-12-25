# Read Mac items whose click is instant

**What was wrong.** 43 click items in TAKP's database have a cast time of -1, such as the Fungi Covered Great Staff, the Riptide Spear and the Rod of the Protecting Winds. The library refuses a cast time below zero, so on TAKP and Quarm such an item counts as unreadable:

- It can't be moved, used, sold, traded or destroyed ("That item could not be read, so it cannot be used").
- A corpse and another player's offer don't show it.
- A shop doesn't open at all while somebody's item of this kind is for sale there. The list comes in one message, and one item that can't be read spoils all of it.

**What changes.** A cast time below zero reads as zero.

- **TAKP, Quarm:** as above.
- **EQEmu (Titanium), Project 1999, RoF2:** nothing. This is the Mac servers' reader only.

**Evidence**

- Both servers cast such an item at once: [TAKP](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/client_packet.cpp#L2537-L2544) and [Quarm](https://github.com/SecretsOTheP/EQMacEmu/blob/c2cd2651045ab063b236b08f3a9e83cbf10289e9/zone/client_packet.cpp#L3064-L3073) say "Also, -1 casttime was instant cast." and take anything below zero as zero.
- The item record [carries the number as it is](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/common/patches/mac.cpp#L809).
- I counted the 43 in TAKP's public database of 18 November. 18 of them are in creatures' loot tables. Quarm's items I did not count.
- What the official Mac client does with -1 is not read.

**Compatibility.** No type or function changes. eq-client needs only the new pin; it doesn't use this number.

**Tests.** An item with -1, -500 or the lowest number there is reads like the same item with 0, in the pack and in another player's offer, by TAKP's rules and by Quarm's. A shop with one such item shows it and the others. Three broken versions each fail one of them: the old refusal, the number's bits taken as they are, and its size without the sign.

**Checks.** On Linux (GitHub's `ubuntu-latest`) with Rust 1.99.0, at INSTANTSHA, every command listed in `AGENTS.md` passes (6,252 tests).

**Not checked.** Windows, and a real server. To try it on a local TAKP server: as a game master, `#summonitem 7319` (the Riptide Spear), move it from the cursor into a bag and click it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
