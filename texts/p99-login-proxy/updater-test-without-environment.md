# Stop a proxy test from failing now and then on Linux

**What was wrong.** `portable_app_directory_prefers_current_exe_parent` fails in about one of 100 runs on Linux (16 of 1,500 here). Another test sets the environment variable `APPIMAGE` for the whole test program, and the function under test reads it. If both run at the same moment, it gets the other test's temporary folder.

**What changes.** `replace_appimage` takes the path as a parameter, and its caller reads `APPIMAGE`. The test passes its own path and leaves the environment alone. The updater does the same as before, with the same messages.

**Compatibility.** Nothing changes for players, so there is no release note.

**Tests and checks.** With the change, 6,000 runs of the app's unit tests had no failure. On Linux, at 104e0d3, the format check, Clippy with `-D warnings` and all 211 workspace tests pass. The interface is unchanged, so I did not run its tests.

**Not checked.** A real update of an AppImage.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
