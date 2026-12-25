# Start the proxy before the network is up

**What was wrong.** If the login server's name can't be resolved when the app starts, for example because Wi-Fi comes up a few seconds after sign-in, the app shows "Failed to start UDP proxy, check if another instance is running, and restart." **OK** then closes the app. The name was looked up before the port for EQ was opened, and either failure gave this message.

**What changes.** This part is the same for SSO accounts and local ones.

- The proxy opens its port for EQ first and looks for the login server in the background, trying every five seconds until that works. The message only appears when the port itself can't be opened, which is what it describes.
- What EQ sent in the meantime is dropped. EQ repeats its current request anyway, and an older one belongs to a login that EQ has given up: EQEmu's login server would answer only the oldest and ignore the current one.
- Waking from sleep goes through the same code, so it no longer gives up after five tries when only the network is missing.

**Compatibility.** A wrong `login_server` in `proxyconfig.ini` no longer stops the app from starting either. The status then says that the proxy is running, and only the log has a warning with the reason. The messages to an SSO backend stay the same.

#46 also changes `udp.rs`. The overlap is a few lines at the start of the task. I'm happy to rebase if that goes first.

**Tests and checks.** On Linux, at ab7395d, the format check, Clippy with `-D warnings` and all 216 workspace tests pass. The interface is unchanged, so I did not run its tests. Three tests are new: `tries_until_the_network_is_up`, `drops_what_waited_and_reads_what_comes_next` and `proxy_starts_and_stops_while_the_login_server_is_unreachable`. The first fails when the proxy gives up after the second try, the second when nothing is dropped, and the third with the old code and when stopping has to wait for the login server.

**Not checked.** A real sign-in without a network. To try it, switch Wi-Fi off, start the app, switch Wi-Fi on again and log in after about ten seconds.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
