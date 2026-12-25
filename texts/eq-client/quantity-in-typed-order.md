# Keep quickly typed keys in order in the quantity window and on the login screen

**What was wrong.** When several keys fall into one frame, two places lose their order. That happens during a stutter, at a low frame rate, or when a program does the typing.

The quantity window asks Bevy which keys went down since the last frame, and `get_just_pressed` answers "in arbitrary order", as its documentation says. So:

- two digits can come out the wrong way round, so 12 becomes 21,
- the same digit typed twice counts once, so 22 becomes 2,
- Enter can be taken before the digits typed ahead of it.

At a merchant that buys or sells a different number than the player typed.

The login screen reads the letters in order, but looks for Tab before them. When a password manager types the account, Tab, the password and Enter, the letters of the account that fall into the same frame as Tab go into the password box, and the login fails.

**What changes.** Both read the presses in the order they came. What stays: a held key counts once, a press that another field took back doesn't count, and a script's keys work as before, since a script sends the same events. On the login screen, letters that follow Enter in its frame no longer go into the box.

**Evidence.** Found by reading, and the new tests show both on the old code. I have not seen a wrong purchase or a failed login in play. How often two keys share a frame depends on the frame rate: at 20 frames per second a frame lasts 50 ms.

**Tests.** One new test types every pair of digits within one frame, then two digits and Enter. Another types account, Tab, password and Enter on the login screen, within one frame and spread over three. Both fail on the old code. I also broke the rules around them, one at a time:

- in the quantity window: a held key counts again, a key counts again when it is let go, a press that another field took back counts,
- on the login screen: letters after Enter count, a held Tab counts again, a Tab that another field took back counts.

The test failed each time.

**Checks.** On Linux with Rust 1.99.1, at 519334b2, every command listed in `AGENTS.md` passes.

**Not checked.** Windows, a real merchant and a real password manager. To try it, set a low frame rate limit. At a merchant with a stack for sale, open the quantity window and type two digits quickly. On the login screen, let a password manager type the account and password.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
