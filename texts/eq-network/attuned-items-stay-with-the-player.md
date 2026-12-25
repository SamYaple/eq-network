# Don't lose attuned items in a trade with another player

**What was wrong.** EQEmu deletes a no-drop item offered to another player, with everything it holds, and disconnects the player who offered it. The library refuses NO DROP items for that reason, but it looks only at the definition's flag. So these still went out:

- an attuned item, and an item with a no-drop augment in it;
- a bag holding one of them. The whole bag is lost then.

EQEmu also attunes an attuneable item when it is put on, and says nothing about it. For an item put on in this session the library kept saying that it can be dropped on the ground. EQEmu deletes it there too, and nothing lands on the ground.

**What changes**

- The trade check uses the same no-drop mark as the ground drop, which already covers attuned items and augments. The refusal now reads "NO DROP and attuned items cannot be traded".
- An attuneable item is no-drop from the move that puts it on. Until then it can be traded and dropped as before.
- NPCs still take all of these.

On each server type:

- **EQEmu (Titanium):** as above.
- **Project 1999:** the same code runs. Items whose `Attuneable` field is 0 behave as before; the one item in the recorded P99 clip (`npc-give`) has 0. I expect that of all of them there, but could not check it.
- **TAKP, Quarm:** nothing changes. Their items have no such field and no augments.

**Evidence**

- EQEmu [deletes the item and disconnects](https://github.com/EQEmu/EQEmu/blob/4aceae18b94ffaafc08e2b17bc41cd72c77f795d/zone/inventory.cpp#L1867-L1906), by the [same test as for a ground drop](https://github.com/EQEmu/EQEmu/blob/4aceae18b94ffaafc08e2b17bc41cd72c77f795d/common/item_instance.cpp#L900-L932).
- It [attunes on putting on](https://github.com/EQEmu/EQEmu/blob/4aceae18b94ffaafc08e2b17bc41cd72c77f795d/zone/inventory.cpp#L2079-L2092) and sends no packet there. The next record of the item says it, usually in the next zone.
- `Attuneable` is field 125 of the item text, counted in [`SerializeItem`](https://github.com/EQEmu/EQEmu/blob/4aceae18b94ffaafc08e2b17bc41cd72c77f795d/common/patches/titanium.cpp#L3512) from the fields the library already reads (`PotionBelt` is 129, `StackSize` 131).
- What the Titanium program does when an item is put on is not read. That it marks the item itself is inferred, because the server doesn't tell it.

**Compatibility.** Breaking: `ItemPlacement` gains the public field `attuneable`. eq-client needs only the new pin.

**Tests.** From the server's item text to the refusal: an attuneable sword can be dropped and offered before it is worn and neither after; an ordinary one always can. An item is attuneable by its own definition or an augment's, a bag is not by what it holds. Moving it around changes nothing, putting it on does, also in place of a worn item. At least one of them fails in each of eleven broken versions I tried: the trade check looks at only the flag or only the mark, a worn item gets no mark or keeps its number for the ground drop, every move or every worn item is marked, only plain moves or only swaps mark it, the next field is read, an augment's field is ignored, or a bag takes over what it holds.

**Changed tests.**

- `a_bag_with_an_unreadable_item_in_it_is_handed_to_nobody` makes its NO DROP items tradeable by clearing their flag. It now clears the no-drop mark too, because the trade check reads both.
- One line of `npc-give.expected` gains `attuneable: false`, the new field. Nothing else in that file changed.

**Checks.** On Linux (GitHub's `ubuntu-latest`) with Rust 1.99.0, at 31408dfa, every command listed in `AGENTS.md` passes (6,254 tests).

**Not checked.** Windows, and a real server. To try it on a local EQEmu server: put an attuneable item on, take it off and offer it to a second player. It should stay on the cursor, with the line above in the chat.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
