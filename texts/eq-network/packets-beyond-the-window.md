# Stay connected after an outage in a busy zone

**What was wrong.** While a player's connection is down, the server keeps sending. So the first packets that arrive afterwards are new ones. If one of them was 2,048 or more ahead of the first missing one, the session ended with "incoming reliable window exceeded", although the server was about to send everything again. In a fight with 150 reliable packets a second, 15 seconds of bad Wi-Fi are enough.

I found this by reading and have not seen it in play.

**What changes.** Such a packet is now left out without a receipt, like one for which there is no room to hold it. The server sends it again, and by then the missing ones are through.

What changes on each server type: EQEmu and Project 1999, and their login, world and chat servers, which use the same kind of session. Nothing on Quarm and TAKP: their servers stop [100 packets ahead](https://github.com/SecretsOTheP/EQMacEmu/blob/4e606e2357585f4e9c3b8fffc67995c12950e03b/common/eq_stream.cpp#L2654-L2659).

**Evidence.** EQEmu's [`InternalQueuePacket`](https://github.com/EQEmu/EQEmu/blob/8cc44c5c59c6714b0ec60b51048139b7bf11b57c/common/net/reliable_stream_connection.cpp#L1565-L1587) sends every new packet at once, however many wait for an acknowledgment. [`ProcessResend`](https://github.com/EQEmu/EQEmu/blob/8cc44c5c59c6714b0ec60b51048139b7bf11b57c/common/net/reliable_stream_connection.cpp#L1126-L1252) sends everything again from the first missing one on, in portions, because the "observed client receive window is 300 packets, 140KB". It gives up after 30 seconds. EQEmu's [older stream](https://github.com/SecretsOTheP/EQMacEmu/blob/4e606e2357585f4e9c3b8fffc67995c12950e03b/common/eq_stream.cpp#L755-L950), which Quarm still has for newer clients, limits only the bytes it sends in one go, not how far ahead they are. That Project 1999 works like one of the two is inferred.

I also played outages against a small model of these rules (not part of this PR):

| Outage | Packets a second | Before | After |
| --- | --- | --- | --- |
| 10 s | 150 | caught up after 0.9 s | the same |
| 15 s | 150 | session ended | caught up after 1.3 s |
| 20 s | 150 | session ended | caught up after 1.7 s |
| 25 s | 100 | session ended | caught up after 1.4 s |

**Compatibility.** No type or function changes. `eq-network-replay` used to stop reading a conversation at such a gap. It now reads on and counts the packets behind the gap, as for a shorter one.

**Tests.** A new test in `reorder_tests.rs`: packets beyond the window get no receipt and aren't held, and all arrive in order once the server sends them again. I checked it with three broken versions: the old code, holding these packets after all, and sending a receipt for them. It failed for each.

**Checks.** On Linux with Rust 1.99.1, at 1dd68e55, every command listed in `AGENTS.md` passes (6,250 tests).

**Not checked.** Windows, a real server, and a real outage.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
