# Show and pick up every item on the ground on Quarm

**What was wrong.** On Quarm some items that a player drops can't be picked up: those whose model has a five-digit number. Quarm has 16 bytes for the name of the model, so `IT10650_ACTORDEF` arrives as `IT10650_ACTORDE`. eq-network doesn't know that ending, takes the item for scenery and refuses to pick it up. eq-client doesn't even show it.

**What changes.** A model that ends in `_ACTORDE` counts as an item's model too. Its name is passed on as the server sent it.

- Quarm: these items can be picked up.
- TAKP: the same for servers from before 16 December. Since then TAKP sends the whole name.
- EQEmu, Project 1999 and RoF2: nothing. Their packet has room for the whole name.

**Evidence.** Quarm's [`Object_Struct`](https://github.com/SecretsOTheP/EQMacEmu/blob/4e606e2357585f4e9c3b8fffc67995c12950e03b/common/eq_packet_structs.h#L1746-L1770) has 16 bytes for the name, and [the code for a dropped item](https://github.com/SecretsOTheP/EQMacEmu/blob/4e606e2357585f4e9c3b8fffc67995c12950e03b/zone/object.cpp#L218-L244) copies only as much of the ending as fits. TAKP's public database of 18 November has 926 items with such a model, and 431 of them can be dropped. I haven't seen Quarm's own data.

**Compatibility.** No type or function changes. `GroundObject::kind` now says `Item` for these models. eq-client then draws the item as a bag, as it does with every item whose model it can't find, and offers it for picking up.

**Tests.** The existing test of which models are items now has the cut name too. It fails with the old rule.

**Checks.** On Linux with Rust 1.99.1, at e6069385, every command listed in `AGENTS.md` passes (6,248 tests).

**Not checked.** Windows, and a real server.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
