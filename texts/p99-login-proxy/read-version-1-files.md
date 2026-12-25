# Load settings and accounts the way version 1 did

**What was wrong.** Some files from version 1 don't load in version 2:

- **`local_accounts.csv`** was always written in the Windows encoding. One letter such as é in a password or alias, and version 2 shows no accounts at all.
- **An account row without aliases** (`name,password`) was fine in version 1. In version 2 it also hides every account.
- **`proxyconfig.ini`** was in the Windows encoding until 1.4.0. A folder such as `C:\José\EverQuest` keeps it from loading. If EverQuest is then found in a usual place, startup saves the default settings over the file, and the API tokens are gone.

**What changes.**

- Both files are read by one function. It takes text that isn't UTF-8 as Windows-1252 and leaves out a byte order mark, which Notepad may add.
- An account row without aliases is accepted, and one without a password is skipped, as in version 1.
- Startup no longer saves over settings that didn't load, and a save no longer replaces a file it can't read.
- `parse_proxyconfig_ini` read the file eleven times. It now reads it once.

**Compatibility.** Files that load today load the same way. They are still written as UTF-8. A PC with another Windows encoding, such as the Polish one, will still show some wrong letters, because the file doesn't say which encoding it is in. The messages to an SSO backend stay the same.

**Tests and checks.** On Linux, at 537e88c, the format check, Clippy with `-D warnings` and all 216 workspace tests pass. On Windows, before the last rebase, Clippy and all 217 workspace tests pass too. The interface is unchanged, so I did not run its tests. Five tests are new. I switched off each of the six rules in turn (the encoding, the byte order mark, the row without aliases, the row without a password, the startup, the save), and one or two of them failed each time. The one for the startup uses the mock keyring and a temporary folder. The one for the save relies on file permissions, so it runs on Linux and macOS only.

**Not checked.** Files written by a real version 1: the tests build theirs from its code. To try it, put an account with an é in its password into version 1.4, and start this version with the same folder.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
