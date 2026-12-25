# Start with settings from version 1 that contain letters such as é

Version 1 saves `ninjalooter.ini` with `open(CONFIG_FILENAME, "w")`, so in the Windows encoding. Version 2 accepts only UTF-8. With a folder such as `C:\José\EverQuest`, or a dash (–) or curly quote in a message, it doesn't start: it shows "Invalid text encoding in ninjalooter.ini" and closes.

Text that isn't UTF-8 is now read as Windows-1252. The next save writes UTF-8, and `ninjalooter.ini.bak` keeps the original bytes, so version 1 can still read it. Files with NUL bytes, such as UTF-16 or damaged ones, are refused as before.

`encoding_rs` is already in `Cargo.lock` through the audio crates. On a system with another code page, such as Polish or Russian, NinjaLooter now starts, but the special letters come out wrong and have to be corrected once in the settings.

**Test.** `settings_in_the_windows_encoding_load_and_keep_an_exact_backup`. It fails without the change.

Format check, Clippy with `-D warnings` and all 87 workspace tests pass on Linux. Clippy and the tests also passed on Windows, before the last rebase. I haven't run the comparison with version 1 on Windows.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
