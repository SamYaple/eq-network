# Keep eqhost.txt right when the port or the folder changes

**What was wrong.** `eqhost.txt` could lead EQ to a port where nothing listens, so EQ couldn't log in at all:

- **Another port.** If another program already used the port entered under **Listening on**, the proxy stopped, but `eqhost.txt` kept the old one. The new port was set before the proxy stopped, so the old line was not recognised as the proxy's and was not restored.
- **Another folder.** After choosing another EverQuest folder while the proxy runs, the file in the old one still led to the proxy, even after the app was closed. The file in the new one was not changed, so that EQ logged in without the proxy.

**What changes.** The proxy stops first, and only then is the new port set. When the folder changes while the proxy runs, the file in the new one leads to the proxy and the old one is restored. This is the same for SSO accounts and local ones. A port that isn't valid is still refused before anything stops.

**Compatibility.** The settings, the backup of `eqhost.txt` and the messages to an SSO backend stay the same.

**Tests and checks.** On Linux, at 5024f28, the format check, Clippy with `-D warnings` and all 212 workspace tests pass. On Windows, before the last rebase, Clippy and all 214 workspace tests pass too. The interface is unchanged, so I did not run its tests. The new test in `crates/runtime/tests/eqhost.rs` uses two temporary folders and the mock keyring. I switched off each of the three rules in turn, and it failed each time.

**Not checked.** A real EverQuest. To try it, start the app twice with different settings folders, and enter the port of the first one in the second. EQ in the folder of the second should then log in without the proxy.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
