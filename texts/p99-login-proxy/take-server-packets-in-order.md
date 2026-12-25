# Keep EQ's server list current when packets repeat

**What was wrong.** The login server sends a packet again until it is acknowledged. EQEmu's current code goes further: right after any ACK it sends everything again that still waits for one ([`ProcessResend`, line 1175](https://github.com/EQEmu/EQEmu/blob/8cc44c5c59c6714b0ec60b51048139b7bf11b57c/common/net/reliable_stream_connection.cpp#L1126-L1252)). So repeats are normal, also on a good connection. The proxy took every copy as new:

- A fragment that came again after its server list was complete started a list that never ended. The next list disappeared into it.
- A missing fragment was acknowledged together with the one after it, so the server never sent it again.
- EQ got each copy of a normal message under a new number, so also a second answer to its login.

**What changes.** The proxy takes each packet of the login server once and in order. It acknowledges the repeats itself, because EQ never sees them. A packet behind a missing one waits until the server sends it again. This is the same for SSO accounts and local ones, and it needs two more things:

- The parts of a Combined packet go to EQ one by one, each once. EQ knows single ACKs and packets: the server sends them whenever only one is waiting ([`FlushBuffer`](https://github.com/EQEmu/EQEmu/blob/8cc44c5c59c6714b0ec60b51048139b7bf11b57c/common/net/reliable_stream_connection.cpp#L1590-L1615)). The separate password check for Combined packets is no longer needed.
- The numbers restart with a new session only. A second copy of the server's session answer, or 60 seconds without a packet from EQ, no longer restarts them in the middle of a session.

A refused SSO password that the server repeats also stays away from EQ now while the proxy tries the typed one. `docs/parity.md` names both differences from version 1.

**Compatibility.** Settings, `eqhost.txt` and the messages to an SSO backend stay the same. The proxy relies on the server to send again what isn't acknowledged, as it always has to for a lost packet. Your draft #46 changes some of the same lines in `proxy.rs` and also uses `idle_timeout_secs`, which this removes. If #46 comes first, I'll rebase this one.

**Evidence.** I ran the proxy's engine against a small model of EQEmu's login server with that rule, 100 logins for each kind of connection. EQ asked for the server list six times in each:

| Connection (40 ms each way) | List updates that reached EQ, before | After |
| --- | --- | --- |
| No faults | 3 of 6 | 6 of 6 |
| 1% of the packets lost | 2.6 of 6 | 6 of 6 |
| 1% overtaken by later ones | 2.6 of 6 | 6 of 6 |

Before, EQ also got the answer to its login twice each time, and the first list came up to 3 seconds late. That the public login server behaves like EQEmu's current code is inferred: since August it sends the same keyed checksums and repeats fragments (d5a91dd). The model isn't part of this PR; I can add it as a test if you like.

**Tests and checks.** On Linux, at 9fcf582, the format check, Clippy with `-D warnings` and all 216 workspace tests pass. The interface is unchanged, so I did not run its tests.

- One new test plays three lists of the captured session and loses, delays or repeats each packet up to the end of the first list in turn. EQ must get the same messages every time.
- Five smaller ones cover the proxy's ACK for a repeat, a packet behind a missing one, the parts of a Combined packet, a repeated refusal during the retry, and the restart of the numbers.
- I broke each of the five rules in turn, and at least one of these tests failed each time.

**Not checked.** The real login server. To try it, log in and stay on the server list for a minute: the player counts should change with every update. A tool such as clumsy can drop 5% of the incoming UDP packets for a harder test.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
