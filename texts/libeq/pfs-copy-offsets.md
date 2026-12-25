# Keep a copied PFS archive readable when the original has gaps

**What was wrong.** `PfsReader::to_writer` copies each file to the next free position, but kept the position it had in the original. That is right only while the original has no gaps. After `remove`, or when an archive is edited a second time as in the README's example, the files behind the gap could no longer be read from the copy.

**What changes.** A copied entry gets the position it is written to. Copying an archive without gaps still gives the identical file.

**Evidence.** Nothing new about the format: `FORMAT.md` says that an entry's offset points to the first block of its file.

**Compatibility.** Programs that use the library need no change.

**Tests and checks.** The new tests edit an archive one file at a time, remove a file from the middle, and check that a copy without gaps is identical. The first two fail without the change. On Linux with Rust 1.99.1, the format check, Clippy with `-D warnings`, with and without the `serde` feature, and all 177 workspace tests pass.

**Not checked.** Real archives of the game. The tests build their own.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
