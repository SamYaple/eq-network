# Don't show an item twice after it leaves a bag just put down on TAKP and Quarm

This repairs a case that #690 left.

**What was wrong.** On TAKP and Quarm, a player who puts a bag down and at once takes something out of it could see that item twice: where they moved it, and still in the bag.

Both servers send what a bag holds once it lies in a slot. If the player has moved something out by the time those records arrive, they tell of the past. The session took them for news. Moving the item that isn't there is refused, and TAKP then disconnects the player ("Disconnecting to avoid item loss, please relog."). Before #690 the same case left the inventory unusable until the next zone.

By hand this takes an action within one round trip to the server, or within about 3 seconds when the server's packet gets lost.

**What changes**

- TAKP and Quarm: the session notes what a bag holds when it sends the move that puts it down. The next record about each of those places is the repeated one. If a later move has changed that place, the session drops the record, and neither the inventory nor the host hears of it. Otherwise it goes on as before.
- There is no time limit. The server's stream is in order, so the repeated record always comes before any newer one about the same place.
- Project 1999, EQEmu and RoF2: nothing. EQEmu doesn't send a bag's contents again.

**Evidence**

- TAKP: [`Client::SwapItem`, step 7](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/inventory.cpp#L1535-L1553), for the pack and the bank.
- Quarm: [the same step](https://github.com/SecretsOTheP/EQMacEmu/blob/4e606e2357585f4e9c3b8fffc67995c12950e03b/zone/inventory.cpp#L2201-L2217), for the pack only. What the session notes about a bag in the bank stays unused there until the next zone.
- I saw it on a private TAKP server (c905527b, with no connection to any network). Players put bags down and moved things about at random, and the session's inventory was compared with the server's. Two characters were left with an item the server no longer had there. One of them had put the bag down 24 ms before taking the item out.

**Compatibility.** No change to the public API. The message is counted as skipped, not as a gap.

**Tests.** New:

- `what_a_bag_held_when_put_down_brings_nothing_back`, also with the server's packet lost once.
- `a_bag_put_down_twice_is_repeated_twice`
- `each_thing_in_a_bag_put_down_is_repeated_once`
- `nothing_else_is_repeated`: other records about the same places still count.
- `the_next_record_about_a_place_in_a_bag_put_down_is_the_repeated_one`

They fail for each of eight broken versions, among them: the old behaviour, a note that is never used up, the newest note first, notes for any move, and notes forgotten before the record comes.

**Checks.** On Linux (GitHub's `ubuntu-latest`) with Rust 1.99.0, at a0536044, every command listed in `AGENTS.md` passes (6,310 tests).

**Not checked.** Windows, and Quarm's server, where I only read the code. To try it on a local one: pick up a bag with something in it, put it into a free slot and take an item out at once, best over a slow line. Then look whether the item is still shown in the bag.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
