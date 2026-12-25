# Release file locks at once

Some tests fail now and then on Linux because a lock they have just released still counts as taken. In about ten runs of the whole suite I got this twice: `first_switch_and_first_launch_cannot_both_pass_the_gate` with "Another launch or graphics switch is starting. Try again.", and `stale_reviews_downgrades_running_or_unknown_proxies_fail_before_download` with "Another update is in progress". The failed CI runs [51217294933](https://github.com/eq-p99-tools/eq-launcher/actions/runs/51217294933) and [50580444286](https://github.com/eq-p99-tools/eq-launcher/actions/runs/50580444286) look like the same thing.

On Unix, closing a locked file releases the lock only when no copy of the open file is left. A process that another thread is starting has such a copy until it runs its program.

All locks now go through a small `Lock` type that unlocks explicitly before it closes the file. That works no matter who still has a copy. The only lock left out is the one on a partly downloaded Titanium archive, which is also the file being written.

Players will hardly ever have noticed, so there is no release note.

**Test.** `a_copy_of_the_file_does_not_hold_the_lock` uses a cloned handle in place of the starting process. It fails without the explicit unlock.

Format check, Clippy with `-D warnings`, the build, all 617 workspace tests and the Python tests pass on Linux. On Windows, Clippy and all 610 workspace tests pass too.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
