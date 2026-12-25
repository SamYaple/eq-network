# Keep reaching the login server when the network changes

**What was wrong.** After the computer loses its network address while the proxy runs, nobody can log in until the proxy is restarted. A short network drop or switching off a VPN can be enough. The socket to the login server is connected, and connecting pins the address the computer has at that moment. Once that address goes away, every packet to the login server fails with "send to upstream failed". On Windows this stays so even when the same address comes back. Version 1 sent from an unconnected socket and didn't have this problem.

**What changes.** The socket stays unconnected, so the system picks the address for each packet. The check that connecting did for free, that a packet really comes from the login server, is now made in the proxy with the existing `is_upstream_peer`.

**Compatibility.** Nothing else changes for EQ, the login server or an SSO backend. Waking from sleep already restarts these sockets.

**Tests and checks.** I ran the proxy against a small stand-in for the login server and took the computer's address away:

| | main | this branch |
| --- | --- | --- |
| Windows (GitHub's `windows-latest`), the same address comes back | EQ gets no answer, error 10022 for every packet | EQ gets its session |
| Linux, another address takes over | EQ gets no answer, "Network is unreachable" | EQ gets its session |
| Linux, the same address comes back | EQ gets its session | EQ gets its session |

Two tests are new. `only_the_login_server_is_heard` fails when packets from others are passed on or answered, and `the_upstream_socket_pins_no_address` when the socket is connected again. On Linux, at 7e8b0d8, the format check, Clippy with `-D warnings` and all 213 workspace tests pass. The interface is unchanged, so I did not run its tests.

**Not checked.** A real VPN or Wi-Fi. To try it, start the proxy, switch Wi-Fi off and on again, and log in.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
