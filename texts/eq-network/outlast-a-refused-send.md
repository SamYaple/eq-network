# Stay in the game when Wi-Fi drops for a moment

**What was wrong.** While a computer is without a network, its system refuses to send. The first refused send ended the session. So a second without Wi-Fi ended the game, although a session is meant to outlast an outage, in a Titanium zone of up to three minutes.

**What changes**

- A datagram that the system refuses for want of a network counts as lost on its way. What is reliable goes out again, and the session goes on once the network is back with the same address.
- Windows gives a connected socket up together with its address and refuses every later send, also when the address is back. There the socket is connected again, on the same port, as soon as the way to the server starts at the same address as before.
- A network that stays away ends the session by the limits every outage has: three minutes in a Titanium zone, 15 seconds in other modern sessions, 30 seconds on Quarm and TAKP.
- Any other failure to send still ends the session at once. So does a login without a network, because `connect` fails.
- All of this is the same on every server type.

**Evidence.** I took the network from a computer five seconds into a session with ten messages a second, on GitHub's Linux and Windows machines (not part of this PR). For Quarm and TAKP the server ran on [TAKP's own transport library](https://github.com/solar984/rdp), otherwise on `Session::serve`:

| System, session | No network for | `main` | This branch |
| --- | --- | --- | --- |
| Linux, Titanium | 1, 5, 9 s | ended at once, "Network is unreachable" | goes on, no message lost |
| Linux, Quarm/TAKP | 1, 5 s | the same | goes on, no message lost |
| Linux, Quarm/TAKP | 9 s | the same | ended 0.8 s after the network was back, see below |
| Windows, Titanium | 1, 4 s | ended at once, "An invalid argument was supplied" | goes on, no message lost |

That one row is a fault of its own. TAKP's library asks for what is missing, but drops a repeat that carries its old packet number, and after ten repeats the session gives up. I have the fix in a separate branch and will open it as its own pull request. With both, that session goes on too and loses nothing. Quarm doesn't look at packet numbers.

The results are the same whether the session reads its socket itself or, as in a zone, on a thread of its own.

Windows answers with error 10022, `InvalidInput`, and only there does it count as a lost network. The others come from Linux: "Network is unreachable" when the address or route is gone, "No route to host" or "Permission denied" when a VPN holds traffic back while it reconnects.

**A difference from the original.** The original Mac transport ends its session at the first refused send ([`usend.c`](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/submodules/rdplib/src/usend.c#L30-L54), as recovered from the clients). So waiting is our choice for Quarm and TAKP, and I recorded it in `docs/session-termination.md`. What Titanium's program does I don't know. If you want the original's way on the Mac servers, `legacy.rs` only has to call `self.socket.send` again.

**Compatibility.** No type or function changes. `Transport::send` succeeds where it failed for want of a network.

**Tests.** New, for both kinds of sessions: a computer without a network for 12 seconds loses no message, for each of the errors; one that stays without it ends the session; another error ends it at once. One more test holds that a socket connected again keeps its port and what it has not read. They fail for each of five broken versions: the old behaviour, every error forgiven, one of the errors left out, and a resend that goes around the new function, in each of the two sessions. That Windows waits for the same address is held by no test. I tried a version that takes any network on GitHub's Windows machine, which has two: `send` worked again at once, but the server didn't know the new address, and the session ended after 16 seconds.

**Checks.** On Linux (GitHub's `ubuntu-latest`) with Rust 1.99.0, at ac0d7084, every command listed in `AGENTS.md` passes (6,262 tests). On Windows (`windows-latest`) I ran only `eq-network-transport`: Clippy and its 120 tests pass.

**Not checked.** macOS, real Wi-Fi and a real server. To try it in a zone: turn Wi-Fi off, wait three seconds, turn it on again.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
