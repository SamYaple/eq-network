# Keep the Log tab scrolling when it is full

**What was wrong.** With **Auto-scroll** on, the **Log** tab stopped following new lines once it had 5,000. It scrolled when the number of lines changed, and from then on each new line pushes out the oldest one.

**What changes.** It now scrolls when the last line changes. If nothing new was logged, it still stays where the player has scrolled to. Nothing changes for logins, with SSO accounts or local ones.

**Compatibility.** Settings and the messages to an SSO backend stay the same.

**Tests and checks.** On Linux, at 450811f, the 116 interface tests and `npm run build` pass. The Rust code is unchanged, so I did not run its checks. The new test fails with the old condition, and also when the tab scrolls every time the log is read.

**Not checked.** The real window, on Windows or Linux. To try it, let the app run until the log is full and see whether the tab still follows. The level **Debug** fills it fastest.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
