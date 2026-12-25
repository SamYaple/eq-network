# Don't take a sleeping PC for a hang

**What was wrong.** On Windows, `Instant` counts the time the PC spends asleep ([Microsoft's documentation](https://learn.microsoft.com/en-us/windows/win32/sysinfo/acquiring-high-resolution-time-stamps)). When the PC wakes, the crash watchdog can look before the window has drawn its next frame. It then sees hours of silence and writes a `window-stall` report with a minidump, or a `network-stall` one.

**What changes.** The watchdog pauses for a second between two looks. If that takes five seconds or more, no thread was running in the meantime, so the limit now starts again after the pause. A thread that is still stuck after waking is reported 15 seconds later as usual.

**Evidence.** I found this by reading the code and haven't reproduced it on Windows.

**Tests.** `time_the_pc_slept_is_no_stall` covers the first look after an hour's sleep, and both sides of the limit for a thread that stays stuck. It fails without the change.

**Checks.** On Linux with Rust 1.99.1, at a3b1921e, every command listed in `AGENTS.md` passes. On Windows (GitHub's `windows-latest`, Rust 1.99.0), with my other branches merged in, Clippy and the tests of every crate but `eq-client-render` pass. The render tests crash there on `main` too (#1597).

**Not checked.** A PC that really sleeps. To see it on Windows: start the client, let the PC sleep for a minute and wake it. No new folder should appear in `crash-reports`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
