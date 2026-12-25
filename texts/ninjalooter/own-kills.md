# Record the kills you land yourself

EverQuest logs your own killing blow as "You have slain a spider!" and everybody else's as "a spider has been slain by Jim!". NinjaLooter only reads the second form, so **Time of Death Tracking** has no timer for a mob that the operator killed. Version 1 has the same gap. The login proxy already reads both forms.

Players and "Eye of" pets are still left out, and so is "You have been slain by".

**Test.** `kill_timers_include_your_own_kills`. It fails without the change.

Format check, Clippy with `-D warnings` and all 87 workspace tests pass on Linux. Clippy and the tests also passed on Windows, before the last rebase. I haven't run the comparison with version 1 on Windows, but its logs have no such line.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
