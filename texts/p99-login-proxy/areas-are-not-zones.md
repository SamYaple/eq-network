# Keep a character's location when it walks into an arena's PvP area

**What was wrong.** When you walk into the pit of an arena, EverQuest writes "You have entered an Arena (PvP) area." to the log. The proxy took that for a zone: the character's **Park Location** became "an arena (pvp) area", in the list and in the message to the guild's SSO, until the next zone change or `/who`. Tags that look for characters in a zone can't find it during that time.

EQEmu's server sends a second line of this kind when someone casts levitation where it doesn't work: "You have entered an area where levitation effects do not function." ([`spells.cpp`](https://github.com/EQEmu/EQEmu/blob/master/zone/spells.cpp)). After that one, a new bind point would be reported wrongly too.

**What changes.** A name that starts with a lower-case "an " no longer counts as a zone. [EQTool](https://github.com/smasherprog/EqTool) leaves out the same two kinds of lines.

**Compatibility.** The messages to an SSO backend and the files keep their form. A wrong location that is already stored goes away with the next zone change or `/who`. Version 1 has the same mistake.

**Tests and checks.** The new test is `an_area_within_a_zone_is_not_a_new_zone`. It fails without the change. On Linux, at be67e7a, the format check, Clippy with `-D warnings` and all 212 workspace tests pass. The interface is unchanged, so I did not run its tests.

**Not checked.** I know the first line from old public logs and from EQTool's code, and haven't seen it in a log from P99 myself.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
