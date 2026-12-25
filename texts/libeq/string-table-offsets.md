# Write WLD files that read back the same

**What was wrong.** Reading a `.wld` and writing it again could give a file with wrong names, or one that this crate refuses to read. There are six separate causes. `cjab/libeq` and `djhenry/libeq` have all of them too:

- **Names after a non-ASCII character.** Strings were stored by their position in the decoded text, but a reference counts bytes of the file. A character such as `É` is one byte in the file and two in a Rust string, so every name after it was looked up in the wrong place.
- **Size of the string table.** The header repeated the size from the file that was read, while the table is padded when it is written. If the original table was not padded, everything after it was off by up to 3 bytes.
- **Texture lists (0x03).** One whose length was already a multiple of 4 got 4 extra zero bytes.
- **Meshes (0x36) with an odd number of mesh operations.** The padding was worked out from the operations alone instead of the whole fragment, which could add 4 or 5 bytes.
- **Old vertex animations (0x2e).** The flags were written big-endian.
- **Names of textures (0x01, 0x03, 0x2c) and user data of actors (0x15) and zones (0x29).** They have a size of their own, but were always written with exactly one zero at the end. With none or several in the original, the size no longer fitted, and user data ended in stray characters when it was read again.

**What changes.** Strings are stored by their position in the file, and the header gives the size of the table as it is written. The padding, which was computed in seven places, comes from one function. A name or user data with its own size is written with exactly that size. Files that load today load the same, apart from the names after a non-ASCII character, which are now right.

**Evidence.** I read and rewrote 14 real files with 26,397 fragments. Every fragment now comes back byte for byte. Without the change, four of the files can't be read again: `gfaydark.wld`, its `_chr` and `_obj` files, and `gequip.wld`. In these files, names and user data always have exactly one zero at the end, so the last cause only matters for files from other tools. A fuzzer found it.

**Compatibility.** No public function or type changes. A document that an older version saved through the `serde` feature keeps the old positions of its strings.

**Tests and checks.** Each of the six fixes has a test that fails without it. On Linux with Rust 1.99.1, the format check, Clippy with `-D warnings`, with and without the `serde` feature, and all 181 tests pass. The fuzzer then rewrote 1.9 million damaged files and compared each fragment, without another finding.

**Not checked.** The other archives of the game, and the original client with a rewritten file.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
