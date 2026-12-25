# Don't end a Titanium login over an unreadable chat packet

**What was wrong.** While the world connection was open, a chat packet the client couldn't read ended a Titanium login. In a zone, and with EQMac and RoF2, it leaves a gap and a decode error record instead, through `record_chat`. Titanium's world stage had its own copy of that code, which passed the error on.

**What changes.** Titanium's world stage and the zone stage now use `record_chat` too, so there is one copy instead of three. The other stages behave as before.

**Evidence.** None is needed about the original client: this is what the library already does with such a packet everywhere else. I haven't seen a server send one here.

**Compatibility.** Nothing breaks. A host gets the `Gap` and the decode error where the run used to fail.

**Tests.** `an_unreadable_communication_does_not_end_the_login` sends a channel message that is too short during the login. It fails without the change.

**Checks.** On Linux with Rust 1.99.1, at 86aa70d0, every command listed in `AGENTS.md` passes: format, Clippy and tests with and without all features, the doc tests, both docs builds, and the check of the fuzz crate. I did not run `cargo deny`; no dependency changes.

**Not checked.** A live server.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
