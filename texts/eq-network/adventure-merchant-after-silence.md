# Let a silent adventure merchant block the others for 15 seconds, not until the next zone

**What was wrong.** After an adventure merchant sends no list, the session refuses every adventure merchant until the player zones: "The previous unkeyed merchant list has not arrived." The request timed out after 5 seconds, but only a late list lifted the refusal that followed. This is the kind of wait that #627 ended for other features.

**What changes.** The request waits by the shared rules, as `WaitedRequest::AdventureOpening`: 5 seconds as before, then 10 more in which a late list is dropped and no other adventure merchant can be asked. The list doesn't name its merchant, so a late one could be taken for another merchant's. The refusals now read "Wait for an answer from the adventure merchant" and "No answer from the adventure merchant yet. Try again in a moment".

What changes on each server type: stock EQEmu only. No other type offers `PointPurchases`.

**Evidence.** EQEmu's `Client::Handle_OP_AdventureMerchantRequest` returns without a list when the merchant is closed (and only says so), gone, of another class, or out of reach. I found this by reading and have not seen it in play. That a list doesn't come later than 15 seconds is the shared rules' assumption, not a new one.

**Compatibility.** `waits::WaitedRequest` gains `AdventureOpening`, which is breaking for a host that matches every kind. eq-client doesn't. A host now also gets `RequestWait` and one `Unanswered` gap for these requests. `Update::NoAnswer` comes as before.

**Tests.** A new test asks two merchants: the first never answers, answers late, and the second gets its own list. It failed with each of four broken versions: the refusal never ends (the old behavior), another merchant can be asked at once, a late list counts, and the host isn't told.

**Checks.** On Linux with Rust 1.99.1, at 8642944f, every command listed in `AGENTS.md` passes.

**Not checked.** Windows, and a real server. To try it on a local EQEmu: close an adventure merchant with a quest script, ask for the list, and ask another adventure merchant 15 seconds later.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
