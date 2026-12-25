# Check for a running client and a renamed AppImage before downloading

**Apply changes** checks for a running EQ client when it installs the files, which is after everything has been downloaded. The error then drops the staging folder with all of it, up to 7 GB for the 4x textures. The message also says that some files may have changed, although nothing was written.

It now checks before the first download as well, so the message comes at once and says that no game files changed.

This does not cover a client that is started during the download: the files are still lost then. The launcher could wait for the client to close and then install. I left that out because it needs a new status in the UI, but I can do it if you want it.

The second commit does the same for the launcher's own update on Linux. If the AppImage was renamed, the update was offered, downloaded and only then refused with "Expected an installed eq-launcher AppImage". That check now comes before the download, and the message says which name the file needs.

**Tests.** `one_review_routes_new_packs_and_repairs_without_duplicate_files` now also applies the changes while a stand-in for the client runs. It fails without the first commit. The check of the AppImage name has no test of its own, because it needs a running AppImage, and I haven't tried it with one.

On Linux, the format check, Clippy with `-D warnings`, the build, all 615 workspace tests and the Python tests pass. On Windows, Clippy and all 607 workspace tests pass too.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
