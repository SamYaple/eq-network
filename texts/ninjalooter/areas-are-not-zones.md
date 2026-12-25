# Keep the zone when you walk into an arena's PvP area

When you walk into the pit of an arena, EverQuest writes "You have entered an Arena (PvP) area." to the log. NinjaLooter took that for the name of a new zone. The zone in the window, and the zone of each later kill in **Time of Death Tracking** and in the export, stayed "an Arena (PvP) area" until the next zone change or `/who`.

EQEmu's server sends a second line of this kind when someone casts levitation where it doesn't work: "You have entered an area where levitation effects do not function." ([`spells.cpp`](https://github.com/EQEmu/EQEmu/blob/master/zone/spells.cpp)). Names that start with a lower-case "an " no longer count as a zone. [EQTool](https://github.com/smasherprog/EqTool) leaves out the same two kinds of lines.

Version 1 doesn't match the first line because of its brackets, but it does take the second one for a zone.

**Test.** `an_area_within_a_zone_is_not_a_new_zone`. It fails without the change.

Format check, Clippy with `-D warnings` and all 87 workspace tests pass on Linux. I know the first line from old public logs and from EQTool's code, and haven't seen it in a log from P99 myself.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
