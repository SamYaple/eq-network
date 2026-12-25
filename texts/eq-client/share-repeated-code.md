# Share a few helpers that were written several times

**What was wrong.** Nothing a player notices, so there is no release note. A few small pieces of code existed two to eight times.

**What changes.** About 70 lines less, and the same behaviour:

- `profile_files::hex` replaces four copies that turn a character or zone name into part of a file name.
- `Area` derives `Default`, so its zero value is no longer spelled out at each use.
- `Library::template_of` replaces the repeated lookup of an element's `DrawTemplate`.
- `placed_positions` and `keep_name` replace two copies each, and `parse_camera` uses `bounded_number` like its neighbours.

**Tests.** None are new: the present ones cover these paths.

**Checks.** On Linux with Rust 1.99.1, at d1d90e13, every command listed in `AGENTS.md` passes. On Windows (GitHub's `windows-latest`, Rust 1.99.0), with my other branches merged in, Clippy and the tests of every crate but `eq-client-render` pass. The render tests crash there on `main` too (#1597).

**Not checked.** The look on screen: I have no EverQuest installation here.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
