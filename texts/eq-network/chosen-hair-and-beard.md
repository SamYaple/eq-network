# Give new characters on EQEmu the hair and beard the player chose

**What was wrong.** On an EQEmu server a new character does not look as chosen. EQEmu takes the hair style for the color of the hair and the color for the style, and does the same with the beard and its color. A human man with hair style 1, hair color 14, beard 3 and beard color 9 becomes one with style 14, color 1, beard 9 and beard color 3, and some of these don't exist.

**What changes.** The Titanium creation request now has the four values where EQEmu reads them:

| Offset | Before | Now |
| --- | --- | --- |
| 4 | hair style | hair color |
| 8 | beard | beard color |
| 12 | beard color | beard |
| 28 | hair color | hair style |

What changes on each server type:

- EQEmu: new characters look as chosen. Characters that exist already stay as they are.
- Project 1999: nothing. Its rules offer only the face, and the four values are 0.
- Quarm and TAKP: nothing. Their own request was right.
- RoF2: nothing.

**Evidence.** EQEmu's [`CharCreate_Struct` for Titanium](https://github.com/EQEmu/EQEmu/blob/8cc44c5c59c6714b0ec60b51048139b7bf11b57c/common/patches/titanium_structs.h#L576-L599) gives the four places, [`Client::OPCharCreate`](https://github.com/EQEmu/EQEmu/blob/8cc44c5c59c6714b0ec60b51048139b7bf11b57c/world/client.cpp#L1762-L1768) copies them to the character, and the character list sends them back at the offsets where eq-network reads them.

I don't know what the original client writes there, and EQEmu's comments doubt the order: "Might be hairstyle", "Might be beard" and so on. The old order was the one of these comments. EQEmu's structures for the next clients ([SoF](https://github.com/EQEmu/EQEmu/blob/8cc44c5c59c6714b0ec60b51048139b7bf11b57c/common/patches/sof_structs.h#L641-L672), SoD and UF) have the same layout without the doubts: hair color at 4 and hair style at 28 as here, but the beard at 8 and its color at 12. If the original Titanium client does that too, its characters get beard and beard color swapped on EQEmu, and this would be a deliberate difference. I can record it as one if your reading says so.

**Compatibility.** No type or function changes.

**Tests.** The existing test of every offered look now expects EQEmu's order. It fails with the old order, and with only the hair or only the beard corrected.

**Checks.** On Linux with Rust 1.99.1, at cba222c9, every command listed in `AGENTS.md` passes (6,248 tests).

**Not checked.** Windows, and a real server. To try it on a local EQEmu with the Luclin models: create a human man with a colored beard and compare him in the character list with the preview.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
