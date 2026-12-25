# Start the game from any Linux drive and remember the client after a restart

**What was wrong.** The launcher recognises an EverQuest folder by its path, device number, inode and creation time. On Linux and macOS, not all of these stay the same, and some drives don't have all of them:

- Drives mounted with `ntfs-3g` have no creation time. Starting the game, copying files into the installation, switching textures, and setting up the proxy or NinjaLooter always fail there with "Cannot determine installation creation time".
- The device number follows the order in which the system finds its drives. When that changes, the launcher forgets the chosen client.
- On exFAT and FAT32 drives, Linux numbers all files anew with every mount. So the client is forgotten after every restart.

I saved a choice of client on two new disk images per file system, unmounted them and mounted them again, once in the same and once in the other order:

| Drive | Same order | Other order | With this change |
| --- | --- | --- | --- |
| ext4, btrfs, XFS, NTFS with `ntfs3` | remembered | forgotten | remembered |
| exFAT, FAT32 | forgotten | forgotten | remembered |
| NTFS with `ntfs-3g` | error | error | remembered |

**What changes.** On Linux and macOS, a folder is now recognised by its path and creation time, or by its path and inode if there is no creation time. Windows keeps its values. The lock that keeps two launches of one installation apart only has to know which folder it is right now, so it still uses device number and inode.

**What it costs.** After this update, players on Linux and macOS have to choose their client once more, because the saved values look different. NinjaLooter and the proxy are verified again, as in a new folder. While there are only release candidates, few players are affected. If you'd rather avoid it, I can make the launcher accept the old values too.

**Tests.** `a_folder_without_a_birth_time_keeps_its_choice` uses `/proc`, which has no creation time either. The old code fails it with the message above. `first_switch_and_first_launch_cannot_both_pass_the_gate` now uses two real folders made right after each other. It fails if the lock goes by creation time, because they usually have the same one.

On Linux with Rust 1.99.1, at ecb5d37, the Python tests, format check, Clippy with `-D warnings`, the build and all 617 workspace tests pass. On Windows, Clippy and all 609 tests pass.

I also ran the tests of `eq-install` with their temporary folders on such drives, in a container. 45 of them fail on main on NTFS with `ntfs-3g` and pass here, and 40 on exFAT with `exfat-fuse`, which has no creation times either. They include starting the game, copying maps, switching textures, and setting up the proxy and NinjaLooter. No test fails that didn't fail before.

**Not checked.** macOS, not even whether it builds: I had no Mac. Nothing in the change is written for macOS alone.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
