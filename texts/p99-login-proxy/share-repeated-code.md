# Remove code that was written twice

**What was wrong.** Nothing a player notices, so there is no release note. Three things existed twice.

**What changes.** About 60 lines less:

- `RuntimeStateView` had the same three fields as `RuntimeSnapshot`, and four places copied one into the other. `RuntimeSnapshot` is now serialized itself. The interface gets the same JSON.
- The **Launch EverQuest** button and the tray menu each had a copy of the code that finds the folder and starts the game. The tray now calls the button's command.
- `load_local_characters` tested for the legacy header and then did the same in both cases.

**Compatibility.** The settings and the messages to an SSO backend stay the same.

**Tests and checks.** On Linux, at 00c27cd, the format check, Clippy with `-D warnings`, all 211 workspace tests, the 115 interface tests and `npm run build` pass. On Windows, before the last rebase, Clippy and all 213 workspace tests pass too. There are no new tests, because nothing changes in what the code does.

**Not checked.** The tray menu, which needs a running desktop. To try it, start EverQuest from the tray.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
