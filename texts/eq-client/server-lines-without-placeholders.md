# Show the line for a gained ability point without "%2" on Quarm and TAKP

**What was wrong.** A player on Quarm or TAKP who gains an ability point and then has exactly one reads "You now have 1 ability point%2." The game's string is "You now have %1 ability point%2.", and the servers send "(s)" for `%2`, or an empty text when it is one point. The list of arguments that eq-network gives us ends at the first empty one, and the chat leaves a placeholder without an argument as it is.

**What changes.** In a line from the server, a placeholder past the end of the list now shows nothing, because an empty argument stood there. The change is in `Messages::linked`, which writes the server's lines.

What stays: the client's own lines still show a placeholder that they were given nothing for, and a string that the installation lacks looks as before.

Two rarer lines change too, because the server gives them too few arguments: the refusal of a spell that only works up to a level (string 1226) loses its "%1", and on Quarm the answer to a successful beggar (string 1195) its "%3".

**Evidence.** [TAKP](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/exp.cpp#L584) and [Quarm](https://github.com/SecretsOTheP/EQMacEmu/blob/4e606e2357585f4e9c3b8fffc67995c12950e03b/zone/exp.cpp#L773) send the empty text. TAKP's code says about the original Mac client: ["The client reads nine strings, including empty arguments."](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/zone/client.cpp#L3135) So a placeholder can't be left over there. The list ends at the first empty argument in [eq-network](https://github.com/eq-p99-tools/eq-network/blob/4ed6cbd7/crates/eq-network-game/src/chat.rs#L1114) and, for Titanium, in [EQEmu's own encoder](https://github.com/EQEmu/EQEmu/blob/8cc44c5c59c6714b0ec60b51048139b7bf11b57c/common/patches/titanium.cpp#L661-L688).

I took the strings from the comments in the servers' `string_ids.h`, since I have no game files here. What the original Titanium client shows for a missing argument I don't know. In EQEmu's zone server I found no line that lacks one.

**Tests.** A new test reads one string with all its arguments, with an empty one and with none, and checks that the client's own lines still show a forgotten argument. I checked it with three broken versions: the placeholder left as it was, the item links looked up past the end of the list, and the new rule for the client's own lines too. Each one failed.

**Checks.** On Linux with Rust 1.99.1, at ec7cc466, every command listed in `AGENTS.md` passes (7,272 tests).

**Not checked.** Windows, macOS and a real server. To try it on Quarm or TAKP: spend all ability points and gain one.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
