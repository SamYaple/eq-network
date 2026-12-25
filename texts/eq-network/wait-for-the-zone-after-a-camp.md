# Keep camps on TAKP and Quarm from ending in an error

**What was wrong.** On TAKP and Quarm a camp sometimes ended with "server closed session" instead of the character list. The camp itself had worked, but the player had to log in again.

Both zone servers answer the logout before they tell the world server about it and close the connection. Until the world server knows, it refuses the account, because one of its characters still seems to be in a zone. We went to the world server as soon as the answer arrived, and were sometimes too early.

**What changes**

- TAKP and Quarm: after the answer the session waits for the zone to close the connection, for 10 seconds at most. Then it waits half a second more, because the zone's word travels on a connection of its own and can reach the world server after the close. Both times are our choice. The character list comes about half a second later than before.
- A change of zones goes on with the answer, as before.
- Project 1999, EQEmu and RoF2: nothing.

**Evidence**

- TAKP: [`Client::Logout`](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/client.cpp#L1130-L1139) answers, then [`FinishDisconnect`](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/client_process.cpp#L620-L658) saves, tells the world server and closes. The world server refuses in [`GetSessionLimit`](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/world/client.cpp#L1631-L1648).
- Quarm: the same in [`Handle_OP_Logout`](https://github.com/SecretsOTheP/EQMacEmu/blob/4e606e2357585f4e9c3b8fffc67995c12950e03b/zone/client_packet.cpp#L6589), [`~Client`](https://github.com/SecretsOTheP/EQMacEmu/blob/4e606e2357585f4e9c3b8fffc67995c12950e03b/zone/client.cpp#L424-L495) and [`GetSessionLimit`](https://github.com/SecretsOTheP/EQMacEmu/blob/4e606e2357585f4e9c3b8fffc67995c12950e03b/world/client.cpp#L1694-L1708).

I ran a private TAKP server (c905527b, with no connection to any network), where 14 game masters camped again and again. A game master logs out at once, a player only after 30 seconds.

| Delay each way | Failed before | Failed after |
| --- | --- | --- |
| none | 224 of 3,201 | 4 of 2,631 |
| 10 ms | 142 of 2,733 | 2 of 2,599 |

The first number comes from an older main (f7b76d7e), the second from 1a5d9d3c. What still failed has other causes: twice the world server no longer knew the login's key, and four times it never answered. I think the client had used a port again that the server still knew from the connection before. How often a camp fails on a real server I don't know.

**Compatibility.** `ServerRules` gains the public field `held_until_close`. Only code that lists every field itself has to change; eq-client doesn't.

**Tests.** New: a camp on the Mac servers lasts until the zone has closed, a change of zones there goes on with the reply, a camp on a Titanium server ends with the reply, and a zone that never closes holds the player no longer than the limit. They fail for each of nine broken versions, among them: no wait at all, no half second, waiting on every server or at every exit, and waiting on after the player quits.

**Checks.** On Linux (GitHub's `ubuntu-latest`) with Rust 1.99.0, at cd237c8d, every command listed in `AGENTS.md` passes (6,308 tests). On Windows, Clippy and the tests with all features pass too (3,240).

**Not checked.** Quarm's server, where I only read the code. To try it on a local one: camp a few dozen times with a game master and see whether the character list comes each time.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
