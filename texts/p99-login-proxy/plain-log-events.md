# Give each log event only the data it has

**What was wrong.** Nothing a player notices, so there is no release note. `LogPatterns::classify` returned one struct with nine optional fields for every kind of line. Each kind listed all the fields it doesn't have, and the log watcher had to unwrap the others again.

**What changes.** This makes the log code about 140 lines shorter:

- `LogEvent` is an enum now, and each kind carries only its own data. A line the proxy has no use for gives `None`. The fields `detail` and `slayer` were never read, so they are gone.
- The watcher sends every update through one closure.
- A `/who` line gives one update with level and class instead of two, so the character file is written once.
- `character_is_tracked` existed in both file watchers and is shared now.

**Compatibility.** The settings, the character file and the messages to an SSO backend stay the same.

**Tests and checks.** TESTING

**Not checked.** Windows, and a running EverQuest.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
