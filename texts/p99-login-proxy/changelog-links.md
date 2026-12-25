# Open changelog links in the browser

**What was wrong.** A click on a link in the **Changelog** tab replaced the app with the web page, and there is no way back. Notes of release candidates link to GitHub.

**What changes.** Such a link opens in the browser, and the app stays where it is. Nothing else changes, for SSO accounts or local ones.

**Compatibility.** Settings and the messages to an SSO backend stay the same. The app may already open web addresses (`opener:default`), so it needs no new permission.

**Tests and checks.** On Linux, at 28a3846, the 116 interface tests and `npm run build` pass. The Rust code is unchanged, so I did not run its checks. The new test clicks a link. It fails when the app follows the link too, and when nothing opens.

**Not checked.** The real window, on Windows or Linux: the test replaces the function that opens the browser. To try it, click any link in the **Changelog** tab.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
