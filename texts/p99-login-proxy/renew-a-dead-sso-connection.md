# Notice when the connection to the SSO server is gone

**What was wrong.** When the computer sleeps or changes networks, the SSO server drops the proxy after a while, and the proxy never hears of it. The status stays "connected" and the account list stands still, so an account that somebody else is using by now can look free. The next SSO login fails, because only then does the proxy notice, and it passes the login on unchanged.

The proxy waits for the next message without a limit, and a connection that dies this way gives no error. After waking up, only the port for EQ is opened again.

**What changes.** After 45 seconds without a message the proxy sends a WebSocket ping frame, which every WebSocket server answers by itself. If nothing arrives within 15 seconds, it connects again, as after any other lost connection. roboToald sends something every 30 seconds, so normally no ping is needed.

**Compatibility.** The messages stay the same. A backend that never sends its own `ping` stays connected too, as long as its WebSocket library answers ping frames, which the standard requires (RFC 6455, 5.5.2). `docs/backend-protocol.md` said that there is no read timeout; that is corrected. Version 1 had no such check either, so there is a row in `docs/parity.md`. Local accounts are not affected.

**Tests and checks.** Two new tests let the real connection loop talk to a small backend on the same machine: `a_line_that_died_silently_is_replaced`, where the backend stops answering without closing, and `a_backend_with_nothing_to_say_stays_connected`. The first fails without the time limits, the second if the proxy gives up without asking. On Linux, at e22ccd1, the format check, Clippy with `-D warnings` and all 213 workspace tests pass. The interface is unchanged, so I did not run its tests.

**Not checked.** A real sleep; what happens then is read from the code of the proxy and of roboToald. To try it, connect to an SSO server, let the computer sleep for a few minutes and wake it. The log should say "the SSO server no longer answers, connecting again" within a minute, or name a read error.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
