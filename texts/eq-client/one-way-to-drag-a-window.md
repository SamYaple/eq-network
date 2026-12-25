# Make every window dragged by its body the same way

**What was wrong.** Nothing a player notices, so there is no release note. The Player, Target and Status panels got their drag surface from `windows::passive` and its key from `windows::identify`. Every other window dragged by its body gets both from `windows::drag_anywhere`. A new panel that calls only the first of the two could be dragged, but would forget where it was put. That was the bug #57 fixed. Closes #58.

**What changes.** `passive` and `identify` are gone, and the three panels call `drag_anywhere`, which now also adds the `WindowId` and, where there is none yet, the `Frame`. The Spells and Actions panels, which have a title bar, no longer get a whole-panel surface that is taken away again.

The windows look and move as before. The one difference inside: Spells and Actions no longer keep a left-over `Interaction` component. Nothing reads it, and clicks don't pass through these panels either way, since `block_clicks` covers every frame.

**Tests.** One new test: every window the HUD spawns has exactly one drag surface, and that one has the window's own key. It passes on the old code too. I checked it with four broken versions: no key, another window's key, a second surface on a window with a title bar, and a window without its title bar. It failed for each.

**Checks.** On Linux with Rust 1.99.1, at 6f1b351b, every command listed in `AGENTS.md` passes (7,265 tests).

**Not checked.** The look on screen: I have no EverQuest installation here.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
