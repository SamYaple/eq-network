# Texts and test scripts from the review

This branch belongs to the handover of the review of the eq-p99-tools repositories. It shares no history with the code and isn't meant to be merged.

## `texts`

`texts/<repository>/<branch>.md` is the text for the pull request of each finished branch on the forks of SamYaple. The first line is the title. Words in capitals, such as `LIBRARYPR`, are still to be filled in. Each text names the commit and the number of tests of its last check, so update both after a rebase.

```sh
git show FETCH_HEAD:texts/eq-network/stop-sneaking-on-the-mac-servers.md > ../text.md
gh pr create --title "$(head -1 ../text.md | cut -c3-)" --body "$(tail -n +3 ../text.md)"
```

## `labs`

Small scripts that ran on GitHub's machines. None of them is part of a pull request. To run one, make a branch in your fork of the repository, put the `.yml` file into `.github/workflows/` and the other files where the last column says, and push the branch under the name that the file lists under `branches:`. The runs always end green, so read their logs.

| Folder | Repository | What it does | Other files go to |
| --- | --- | --- | --- |
| `eq-network-linux` | eq-network | `check.sh`: every command of `AGENTS.md` for one commit. `versions.py`: names of commits, and broken versions that the new tests must catch. `rdplab`: TAKP's own transport library against `OldSession` on a line that loses packets. `outage`: a computer that loses its network, on Linux and Windows | `.github/linux-check/` |
| `eq-client-windows-check` | eq-client | `branch-check.yml`: every command of `AGENTS.md` for the commit below the newest one, on Linux and Windows. `windows-check.yml` and `stack-check.yml`: the render tests on Windows several times in a row, with the stack of a crash. `targets-check.yml`: the target tests with an older or newer library | `.github/windows-check/` |
| `eq-client-routes` | eq-client | Automatic walks through random scenes: does a search end, and do the steps follow the way it found. `routes-compare.yml` compares two versions way by way | see `patches/eq-client-routes-check.patch` |
| `eq-client-early-log` | eq-client | What the client writes before its log file is open | see `patches/eq-client-early-log-check.patch` |
| `launcher-windows-check` | eq-launcher | The tests on Windows | `.github/windows-check/` |
| `launcher-device-check` | eq-launcher | Recognising a folder on other kinds of drives, after they were mounted again | `.github/device-check/` |
| `ninjalooter-windows-check` | ninjalooter | The tests on Windows, and the checks of Rust and UI | `.github/windows-check/` |
| `proxy-windows-check` | p99-login-proxy | The tests on Windows | `.github/windows-check/` |
| `proxy-address-check` | p99-login-proxy | The proxy when the computer's address changes | `.github/address-check/` |
| `proxy-exit-check` | p99-login-proxy | The proxy when Windows shuts down or macOS quits it | `.github/exit-check/` |
| `patches` | eq-client | Tests that were branches of their own: long sessions (`soak`), crowds of up to 800 characters (`crowd`) and automatic walks (`walkers`), all on d4a991f8; `routes` on 83ef3f29; `early-log` on 4ef213fa | apply with `git apply` |

Some lists of commits in these scripts name branches that are merged by now, or older versions of a branch. Put your own commit there.

The private TAKP or Quarm server is not here. It is the branch `takp-lab` on the fork of eq-client, with the library on the branch of the same name on the fork of eq-network.
