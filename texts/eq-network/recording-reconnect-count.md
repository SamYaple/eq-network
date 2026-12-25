# Count reconnects again after a recorded stay in a zone

**What was wrong.** `RunOptions::reconnect_attempts` says the count starts again after a connection that kept the player in the zone for the reconnect delay. That worked only for a zone the client plays (`ConnectionStage::Ready`). A run that only records (`ConnectionStage::Recording`) never started again, so it ended for good after five lost connections in all, even if they were days apart.

**What changes.** Both stages now count as a stay. Everything else about reconnecting stays the same.

**Compatibility.** Nothing breaks. A recording run now goes on for as long as the documentation says.

**Tests.** `a_recorded_stay_in_a_zone_counts_as_a_played_one_does` covers both stages, and one that doesn't count. It fails without the change.

**Checks.** On Linux with Rust 1.99.1, at 30fbdfde, every command listed in `AGENTS.md` passes: format, Clippy and tests with and without all features, the doc tests, both docs builds, and the check of the fuzz crate. I did not run `cargo deny`; no dependency changes.

**Not checked.** A live server.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
