# Load a character's socials when two of them share a name

**What was wrong.** The social editor lets two socials have one name, and a test says so on purpose. The file reader doesn't, when both were made by command. These steps lead there:

1. `/social set Pull | /sit`
2. `/social set Rest | /sit`
3. Right-click Pull in the Actions window and rename it to Rest.
4. `/social set Rest | /stand`. It rewrites the first Rest, as `docs/gameplay.md` describes ("Set the same name again to edit it").

The file then holds two command-made entries named Rest. At the next start the client refuses it as a whole ("Duplicate social settings entry"). The character has no socials, and none can be saved, until somebody repairs the file by hand.

**What changes.** The reader no longer refuses a second entry of the same name. Every entry has its own number and place, so both load and neither is lost. Files that are refused today load again. A command that names a social still means the first one of that name, and the file format stays the same.

**Evidence.** Found by reading, and the new test shows it on the old code. I don't know of a player who ran into it.

**Tests.** A new test makes, rewrites, renames and removes socials in every order of four steps, and reads the file back after each order. It fails on the old code. The reader checked for double names in two places. With only the check for entries that have a colour or another place put back, the test fails too. With only the other one put back it passes: that one never strikes, because only the editor can give a social a name that is already taken, and it always stores a colour with it. I removed it as well, since it guards nothing.

**Checks.** On Linux with Rust 1.99.1, at e7f35262, every command listed in `AGENTS.md` passes.

**Not checked.** Windows, and the steps above in the running client.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
