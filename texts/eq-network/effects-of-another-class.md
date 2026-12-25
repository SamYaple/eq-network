# Don't get players recorded for clicking an item of another class

**What was wrong.** Some item effects work from the pack, but only for the item's classes (kind 5, such as the Mask of Tinkering for Bards and Rogues). We sent a right-click on one for every class. EQEmu (for Titanium), Quarm and TAKP refuse it and record the player for a possible hack. The player gets no word about it, and on Quarm and TAKP the gems stay locked for five seconds, because no answer comes at all. TAKP's public database has 226 such items and 105 of them can be traded, so carrying one for a friend is enough.

**What changes**

- Such a click is refused before anything is sent, with "Your class cannot use this item". On Titanium the refusal names the program's line 0xb5, "Your race, class, or deity cannot use this item."
- eq-client shows it like its other refusals. It needs only the new pin.
- Every other kind of effect goes out as before, and so does a click when the class isn't known. Race and deity are not checked, because the servers don't look at them here.

**Evidence**

- The servers' rule: [EQEmu](https://github.com/EQEmu/EQEmu/blob/8cc44c5c59c6714b0ec60b51048139b7bf11b57c/zone/spells.cpp#L7430-L7452), [TAKP](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/spells.cpp#L329-L341), [Quarm](https://github.com/SecretsOTheP/EQMacEmu/blob/4e606e2357585f4e9c3b8fffc67995c12950e03b/zone/spells.cpp#L373-L385).
- EQEmu records only clients older than Seeds of Faydwer. To newer ones it says line 181 (0xb5) instead. So the old programs refuse the click themselves. That is inferred, and so is the line.
- Your read of the program's item path (R49-34 e 8) names the level and the worn test, not this one. It may sit earlier, in the right-click.

**Compatibility.** Nothing to change in a host. `Inventory::check_item_class` and `ITEM_NOT_ALLOWED_LINE` are new.

**Tests.** On all four server types: an effect for another class sends nothing, holds no cast and says why; one for the player's class, one of another kind and one for an unknown class still go out. And the line on Titanium. They fail without the check, when it covers every kind of effect, when it looks at the next class, when an unknown class is refused, and with another line.

**Checks.** On Linux (GitHub's `ubuntu-latest`) with Rust 1.99.0, at eb07ba34, every command listed in `AGENTS.md` passes (6,250 tests).

**Not checked.** Windows, and a real server. To try it: on a local TAKP server, give a Warrior item 1135 (Mask of Tinkering) and right-click it in the pack. The server's player events should show no "Attempted to click a race/class restricted effect".

🤖 Generated with [Claude Code](https://claude.com/claude-code)
