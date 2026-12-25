# Share the checksum and link helpers

`eq-install` had many private copies of three small helpers:

| Helper | Copies | Now |
| --- | --- | --- |
| Is this a lowercase SHA-256? | 19 | `trust::valid_pin` |
| Digest to hex | 12 | `trust::hex`, or the existing `trust::sha256` for a whole buffer |
| Is this a link or a reparse point? | 4 | `linked` in `lib.rs`, next to `fingerprint` |

The copies were the same apart from names, so nothing behaves differently and there is no release note. It removes about 180 lines.

I left two checks alone that also accept 40-digit commit hashes and torrent info hashes (`trust/launcher.rs`, `repair/torrent/catalog.rs`), and the code in `experiments/`, which can't see `eq-install`'s private functions.

I could not build `proxy_install/mac.rs`. Your CI covers macOS only if `ENABLE_MACOS` is set.

Format check, Clippy with `-D warnings`, the build, all 614 workspace tests and the Python tests in `tools` pass on Linux. On Windows, Clippy and all 607 workspace tests pass too.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
