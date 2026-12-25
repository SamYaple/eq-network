# Correct the docs on GM lines, reports and socials

**What was wrong.** Some pages describe how things worked before they changed. The first two can make a script do something on a public server that its author didn't expect.

| Page | It said | The client does | Since |
| --- | --- | --- | --- |
| `README.md`, `SUPPORT.md`, `scripts/examples.md`, `scripts/running.md` | `gm` steps work only on a local test server | It sends the line on every server. | #655 |
| `scripts/reference.md` | `bugreport` and `feedback` open a window unless the Typed Reports setting is on | Words after the command go to the staff at once. The setting is gone. | #706 |
| `gameplay.md` | A social refuses `/target`, `/assist` and `/camp` | It runs them. It refuses `/social`, `/exit` and a second `/pause` in one line. | #620 |
| `gameplay.md` | On P99 an unanswered `/assist` holds the next one until you zone | The next one can go after about 15 seconds. | #1397 |
| `gameplay.md` | Tells get no automatic reply while you are AFK | They get the installed away reply, as the section on languages says. | #620 |
| `gameplay.md`, `scripts/reference.md` | **Memorize While Standing**, **Auto Duck** | The options are called **Memorize Without Sitting** and **Allow Auto-Duck**. | |

**What changes.** Only the wording of these passages. The script pages are also the Help in the Scripts window, so players see the change there.

**Evidence.** The code and its own tests, such as `any_gm_line_goes_as_typed_on_any_session_and_generation`, `fixed_qol_typed_reports_ignore_legacy_false_and_use_the_normal_command_path` and `targets_and_departures_run_in_a_social_as_the_originals_do`. The times for `/assist` are in the table of waits in eq-network's `API-CONTRACT.md`.

**Left for you.** `gameplay.md` also says that the radius of the walking body "isn't yet taken from the model files", so that no body climbs more than 1.25 above its origin. Since c5e9829b the walk takes the radius from the character's model. I didn't touch that passage because you know better how high a body climbs now.

**Checks.** On Linux with Rust 1.99.1, at 745397da, every command listed in `AGENTS.md` passes, including the tests that run the examples and compile the pages into Help.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
