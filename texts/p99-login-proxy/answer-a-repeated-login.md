# Look a login up only once when EQ sends it again

**What was wrong.** EQ sends its login again until the login server acknowledges it. The proxy took each copy as a new login:

- A copy in the usual form, behind an ACK, was looked up again. For an SSO account that is another request to the SSO server, and while the proxy waits for the answer it reads nothing from the login server. So a slow SSO server delayed the login several times over. Version 1 dropped such copies while it waited. The native proxy has the same guard (`auth_in_flight`), but it never takes effect: the loop in `udp.rs` waits for the answer before it reads the next packet, and by then the flag is cleared.
- A copy that comes alone wasn't recognised as a login. It went on with the typed name and password, and if the first one was lost, the login server refused it.

**What changes.** The proxy remembers what it sent for EQ's login, by the login's number, and sends the same again for every copy. It asks the SSO server once and counts the login once. A login with a new number or in a new session is handled as before. The guard without effect is gone.

Your draft #46 already does this for MA Client's logins (`Delivery`). This is the same rule for every login, so that part may become shorter there. The two change the same lines in `proxy.rs`; if #46 comes first, I'll rebase this one.

**Compatibility.** Settings and messages stay the same. An SSO server only gets fewer requests.

**Evidence.** I ran the proxy's engine against a small model of EQ and of EQEmu's login server, 200 logins each. I don't know after what time EQ repeats its login, or whether the copy comes alone. So I assumed 0.6 seconds and tried both forms:

| EQ's copies | A lookup takes | Before: lookups for one login, and the server list appears after | After |
| --- | --- | --- | --- |
| behind an ACK | 0.7 s | 4, 3 s (up to 14 s) | 1, 1.1 s |
| behind an ACK | 2 s | 14, 20 s (up to 80 s) | 1, 2.4 s |
| behind an ACK | 5 s | 24, not within 2 minutes | 1, 5.4 s |
| alone, 3% of the packets lost | any time | 3 of 100 logins refused | none refused |

**Tests and checks.** On Linux, at 46b52d4, the format check, Clippy with `-D warnings` and all 219 workspace tests pass. The interface is unchanged, so I did not run its tests. Three new tests cover a repeated local login, a repeated SSO login before and after the answer, and a new login that must not count as a repeat. I tried five broken versions, and at least one of these tests failed for each.

**Not checked.** The real EQ and a real SSO server. To try it, let the SSO server answer a `login_auth` after three seconds: it should get one request, and the login should then go on at once.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
