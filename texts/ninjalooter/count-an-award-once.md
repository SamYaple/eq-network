# Count an award once when it was posted in two channels

If the operator posts the award in guild chat and shouts it as well, the log has the line twice. A **Full raid** replay closes the auction at the first one and records a second award at the other, so the winner is charged twice. Version 1 does the same.

The same award (item, winners, amount) now counts once if it comes again within the drop cooldown, which is 60 seconds by default. Another winner or price is still an award of its own, and so is a second item that was put up again in between. If two identical items go to the same winner at the same price within that time and the log has no opening for the second one, it is no longer counted. `docs/rust-port.md` names the difference from version 1.

I found this by running random raids through version 1 and the Rust engine: about 30,000 with live input and 8,500 full replays. I haven't seen a real log with an award in two channels. The other kinds of differences I looked at are either listed in `docs/rust-port.md` or places where the Rust engine is more exact.

**Test.** `an_award_posted_in_two_channels_counts_once`. It fails without the change, when only the item is compared, when the cooldown is left out, and when an opening in between is ignored.

Format check, Clippy with `-D warnings` and all 87 workspace tests pass on Linux.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
