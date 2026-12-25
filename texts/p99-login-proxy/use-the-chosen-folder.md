# Use the chosen EverQuest folder at once

**What was wrong.** **Browse…** on the **Advanced** tab took any program and saved its path, and only then showed an error. The next start used the wrong path. A folder whose `eqclient.ini` is missing or can't be written got the same error, and also came into use only at the next start.

**What changes.**

- **Browse…** accepts only `eqgame.exe`, as version 1 did, and says so for any other program. Nothing is saved then.
- The folder is used at once, for SSO accounts and local ones. If logging can't be switched on there, the message about it still appears, because without the log the app can't tell who is playing.

**Compatibility.** The settings and the messages to an SSO backend stay the same. A wrong path that was saved earlier stays until the player chooses the folder again.

**Tests and checks.** On Linux, at 47c6a16, the format check, Clippy with `-D warnings`, all 212 workspace tests, the 116 interface tests and `npm run build` pass. On Windows, before the last rebase, Clippy and all 214 workspace tests pass too. New tests cover the choice of the program and the page after a failed log. Each fails when its rule is switched off. That the folder is in use before the error comes back has no test, since the command needs a running app.

**Not checked.** The file dialog itself. To try it, choose `LaunchPad.exe` under **Browse…** and see whether the folder stays as it was. Then choose the `eqgame.exe` of a folder without an `eqclient.ini`: the new folder and the message should both show.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
