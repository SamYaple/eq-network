# Put doc comments back on the items they describe

**What was wrong.** 23 doc comments describe the item above or below the one they stand on. Each time, a new function was inserted between a comment and its item, so the new one got both comments and the old one none. `cargo doc` shows them that way too.

**What changes.** Only comments move, no code. Two were dropped instead, because their function has a comment of its own by now. `Raids::removed` had none, and says in one line what it does.

**Checks.** On Linux with Rust 1.99.1, at e4418d56, every command listed in `AGENTS.md` passes.

**Not checked.** Nothing else: no code changes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
