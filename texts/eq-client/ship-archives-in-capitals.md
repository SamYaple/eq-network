# Read a ship's archive name in capitals

**What was wrong.** A zone's `<zone>_chr.txt` names the archive of each ship. `imports` lowercases that name, but only after `zone_name` has refused it for its capitals, so the conversion had no effect. The test passed because its last line had the same name in lower case.

**What changes.** The name is lowercased first.

**Evidence.** Reading the code. I don't know of an installed file with capitals there, so there is no release note.

**Tests.** The present test now has the name in capitals only. It fails without the change.

**Checks.** On Linux with Rust 1.99.1, at 5e67d666, every command listed in `AGENTS.md` passes. On Windows (GitHub's `windows-latest`, Rust 1.99.0), with my other branches merged in, Clippy and the tests of every crate but `eq-client-render` pass. The render tests crash there on `main` too (#1597).

**Not checked.** A real installation.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
