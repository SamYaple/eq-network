# Delete the downloads that a crash left behind

An installation collects its files in a private folder below the launcher's settings (`staging/.eq-launcher-torrent-…`) and deletes that folder at the end. If a crash, a power failure or a Windows restart ends the launcher while it checks or copies the files, the folder stays for good. For the HD graphics pack that is 6.6 GiB. Nothing uses the folder again, the README does not mention it, and the next attempt counts it as used space.

**Review changes** now deletes such folders before it checks the free space. If that fails, it goes on and tries again the next time.

Two launchers can run at the same time, so a folder that is still in use must stay. Every download therefore holds a shared lock for as long as its folder exists, and the clean-up only runs when it can get the lock for itself. The lock file is `staging.lock`, beside the folder, because the existing tests expect an idle staging folder to be empty. The resumable part of a torrent download (`.eq-launcher-resume-v1`) is not touched.

`create_stage` now returns a small `Stage` type that keeps the folder and its lock together. `eq-torrent` passes it on in place of `TempDir`.

A launcher from before this change takes no lock. If one is installing while a newer one opens a preview, the newer one would delete its folder, and that installation would stop with an error.

**Tests**
- `abandoned_stages_are_deleted_but_never_one_in_use`: two downloads at once beside an abandoned folder, a resumable download, another folder and a link into the game.
- `one_review_routes_new_packs_and_repairs_without_duplicate_files` now also starts one preview with an abandoned folder.
- I broke the change in four ways: no lock, no deletion, delete every folder, no call from the preview. One of the two tests fails each time.

**Checks.** On Linux: format check, Clippy with `-D warnings`, the build, all 617 workspace tests and the Python tests pass. Not run on Windows or macOS.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
