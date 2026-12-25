# Pass over a zone's unseen triggers when targeting on Quarm and TAKP

**What was wrong.** **Target Nearest NPC**, **Cycle NPC Targets** and **Target Next** take the nearest NPCs, drawn or not. On Quarm and TAKP that included a zone's unseen triggers. These servers undo such a choice and record the player for a possible hack.

**What changes**

- The pin moves to the merge of LIBRARYPR, which reads the body type there and names the types that can't be targeted. The rules this client already follows on Titanium then hold on Quarm and TAKP as well.
- Clicking such a spawn keeps the current target, as on Titanium.
- Everything else stays: its name is still shown, because nobody has read yet whether the Mac program hides it.

**Evidence.** In LIBRARYPR, with links to both servers.

**Tests.** New: with an unseen trigger nearer than a guard, all three keys choose the guard. With the old pin F8 takes the trigger. The test that pinned "the Mac client refuses nothing" now names what it refuses, and it fails with the old pin as well.

**Checks.** CLIENTCHECKS

**Not checked.** A real server. To try it: go to Grieg's End on a local TAKP server and press F8 a few times.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
