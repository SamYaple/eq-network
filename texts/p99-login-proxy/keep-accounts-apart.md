# Don't let one local account replace another

**What was wrong.** Two slips in **Local Accounts** cost an account, without any message:

- **Add Account** with a name that already exists replaces that account's password and aliases. Version 1 refused this ("Account '…' already exists").
- An alias that is another account's name takes that account's place. It is gone from the list at once and from `local_accounts.csv` with the same save. The `.bak` copy still has it until the next save.

Names and aliases share one table, and the last entry wins.

**What changes.** Both are now refused, and the message names the account that uses the name. Upper and lower case count as the same, as they do when logging in. An account typed with capital letters no longer lists its own name as an alias. SSO accounts are not touched.

**Compatibility.** A file that already contains such an alias (version 1 allowed it) now loads with both accounts. The alias is skipped and the log says so. Until now, the account with that name was missing. Otherwise a file loads as in version 1: names that differ only in case are one account, and for a name or alias that comes twice, the last row counts. `docs/parity.md` has a row for the difference.

**Tests and checks.** On Linux, at 64d7c6a, the format check, Clippy with `-D warnings`, all 213 workspace tests, the 116 interface tests and `npm run build` pass. On Windows, before the last rebase, Clippy and all 215 workspace tests pass too. New tests cover the file, the commands and the form. I broke four rules, one at a time: an alias in a file takes another account's place, saving accepts a name that is in use, the form adds an account with an existing name, and an account's own name shows up as its alias. The test for each failed.

**Not checked.** A real login. To try it, add an account with a name you already have, then give another one that name as an alias. Both should be refused, and the list should stay as it was.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
