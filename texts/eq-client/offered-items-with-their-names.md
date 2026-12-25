# Drop the "?" for offered items the library could not read

This needs eq-p99-tools/eq-network#LIBRARYPR, and moves the pin to it.

**What was wrong.** When another player offered a bag or a book on TAKP, the trade window showed a "?" with "Unreadable item", because eq-network could not read the shorter records TAKP sends. It now shows such an item with its name and picture, so nothing sets that mark any more.

**What changes**

- `Exchange::unread`, the "?" and its tooltip are gone. A record that still can't be read comes as an item with its name and picture and is drawn like any other.
- The pin moves to eq-network PINSHA.

**Evidence.** See the eq-network pull request for the server's code and the packets.

**Tests.** `another_players_trade_shows_their_side_and_both_clicks_until_anything_goes_in` no longer has steps for an unread item, since the library has no such update any more. It still checks that putting an item in and taking it out undo both clicks.

**Checks.** CLIENTCHECKS

**Not checked.** The window itself with a real trade. To try it on a local TAKP server: open a trade between two characters and put a bag and a book into it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
