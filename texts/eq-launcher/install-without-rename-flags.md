# Install and update on Linux drives and systems with fewer features

Three cases on Linux where the launcher stops at the last step:

- **Installing Titanium onto an NTFS drive.** The finished folder is moved into place with `RENAME_NOREPLACE`. FUSE drivers such as ntfs-3g refuse that flag with "Invalid argument", after everything has been unpacked, and so does NFS. The folder for a new Titanium download has the same problem, so that one fails at the start. The launcher now creates the empty folder itself and renames onto it. That still replaces nothing that already exists: creating a folder fails if the name is taken, and the rename only replaces an empty one.
- **Updating the launcher on such a drive, or on exFAT.** The helper swaps the old and new AppImage with `RENAME_EXCHANGE`. ntfs-3g refuses that too, and `exfat-fuse` ignores the flag, so the old file is lost. On Linux, the helper now moves a copy of the old file to the other name instead. The launcher's own name still changes in one step. The helper also insists on a private folder and never got one where `chmod` has no effect. It now accepts a folder that is no more open than the one with the launcher.
- **Updating without FUSE.** For this case the README suggests `--appimage-extract-and-run`. The restart after an update didn't pass that on, so the new version couldn't start, the update was undone, and the old version couldn't start either. The launcher now restarts the way it was started. An AppImage that runs unpacked starts the launcher as a child process, so a new version that hangs is now stopped together with its process group.

There is no launcher index in eq-launcher-data yet, so nobody can have run into the last two. The helper is a copy of the running launcher, so a fix here only helps from the following update on. It should be out before the first update is offered.

macOS and Windows go on as before.

**Tests.** I ran the tests of `eq-install` with their temporary folders on real drives, in a container:

| Drive | Fail on main, pass here |
| --- | --- |
| NTFS with `ntfs-3g` | 18: the installation, all interrupted and resumed downloads, and the five tests of an update |
| exFAT with `exfat-fuse` | the five tests of an update |

Many others fail there with and without this change, mostly because such drives have no links, no `chmod` or no creation times. The last of these also keeps the game from starting on an `ntfs-3g` drive, which IDENTITYPR fixes. Each part also has a test that fails without it on any drive. One of them, `the_update_folder_is_no_more_open_than_the_launchers`, needs a working `chmod` itself.

The Python tests, format check, Clippy with `-D warnings`, the build and all 617 workspace tests pass on Linux. On Windows, Clippy and all 607 tests pass. I haven't run a real update of a released AppImage.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
