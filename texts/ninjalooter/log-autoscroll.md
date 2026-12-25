# Keep the log view scrolling when it is full

The log view keeps the newest 5,000 lines. Once it is full, its length stays the same when a line is added, and the automatic scrolling depended on that length. From then on it stayed where it was.

It now follows the newest line as well.

**Test.** `LogsPanel.test.tsx` fills a short log and checks that the view follows a new line, and that it stays where the user scrolled to while there is none. It fails without the change.

All 77 front-end tests, the type check and the build pass.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
