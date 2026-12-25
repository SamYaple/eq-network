# Install the MA Client again when its file is gone

If the file of the installed MA Client disappears, for example because an antivirus program removed it, the launcher can't bring it back. Selecting **MA Client** says "Installed MA Client is missing or damaged. Check MA Client options in More.", and that dialog has nothing to offer unless there is a previous version to roll back to. After a first installation there is none, so the player has to find and delete `current.json` by hand.

Without a previous version, a missing file now counts as not installed. Selecting **MA Client** then asks for the usual consent and downloads the client again.

The rest stays as it was: with a previous version you still get the error and the rollback, and a file with the wrong content is still refused and never overwritten.

**Tests.** `a_client_whose_file_is_gone_can_be_installed_again` is new, and `installation_hint_does_not_replace_verification` now expects the new answer for a missing file. Both fail without the change.

On Linux, the format check, Clippy with `-D warnings`, the build, all 615 workspace tests and the Python tests pass. On Windows, Clippy and all 608 workspace tests pass too.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
