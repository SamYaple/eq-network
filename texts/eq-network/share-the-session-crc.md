# Use one session CRC, and put three comments back in place

Nothing changes in behaviour:

- `crc.rs` and `modern.rs` each had their own version of the session's CRC-32, one of them with a hand-made table. Both now use the one built on `crc32fast`, which was already a dependency.
- `LoginPacket` checked a length twice and kept a constant in a field.
- Three doc comments had ended up on the function above or below the one they describe: `MovementGuard::interval`, `Spawns::mark_corpse` and `Entities::name_the_player`.

**Tests.** None are new. The existing ones compare the CRC with known values.

**Checks.** On Linux with Rust 1.99.1, at c94707be, every command listed in `AGENTS.md` passes: format, Clippy and tests with and without all features, the doc tests, both docs builds, and the check of the fuzz crate. I did not run `cargo deny`; no dependency changes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
