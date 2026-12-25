# Close an interrupted repair once it is finished

When a repair stops halfway (a crash, an error, or **Cancel** after the first replaced file), its journal stays open and the launcher names the unfinished files. That is right. But finishing the repair does not close the old journal. Every later check hashes its files once more. And as soon as an update changes one of them, the launcher says "An earlier repair or pack change was interrupted. Preview and apply the remaining changes before playing." from then on, with nothing left to apply.

A repair that runs to its end now also closes the older journals that have nothing left to do: every file in them is as planned, or this repair has just installed another version of it. A journal with unfinished files stays open. `pending` still only reads, and all saved originals stay where they are.

If an update has already changed a file of such a journal, the warning stays until a repair installs that file again. From the journal alone the launcher cannot tell this case from an unfinished repair.

**Tests**
- `finishing_an_interrupted_repair_closes_its_journal`: cancel a repair of three files after the first, repair the second (the journal stays open), then the third (it closes), then update a file.
- `an_update_closes_an_interrupted_repair_of_an_older_version`: the remaining file comes in a newer version.
- I broke the change in four ways: never close, always close, ignore the files of this run, look only at the files of this run. At least one of the two tests fails each time.
- I also ran a small repair and stopped it at each of its file operations, once with a kill and once with an error (about 175 runs, with `strace`). Then I finished the repair and updated one file. Before this change 74 of the runs ended with the false warning, now none does.

**Checks.** On Linux: format check, Clippy with `-D warnings`, the build, all 618 workspace tests and the Python tests pass. Not run on Windows or macOS.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
