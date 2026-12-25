# Show the bags and books another player offers on TAKP

**What was wrong.** On TAKP, a bag or a book that another player puts into a trade had no name. The library only knew that the slot was taken (`ExchangeUpdate::Unread`), and eq-client draws a "?" with "Unreadable item" there. Players could not see what they were being given.

TAKP sends 276 bytes of a bag's item record and 264 of a book's, not all 360, because the original client copies no more of them. The library read whole records only.

**What changes**

- TAKP: a cut record is read as far as it goes. The part TAKP leaves out holds charges, an effect and a required level, and these read as none. A bag shows with its name, picture, weight and number of places, a book with its name and picture.
- A record that can't be read at all still takes its slot, as an unreadable item with its name and picture, the same as in the inventory. That goes for both Mac servers.
- Quarm: offered bags and books were already shown, since it sends whole records. Nothing changes there.
- Project 1999, EQEmu and RoF2: nothing.

What lies inside an offered bag is still not told to the host.

**Evidence**

- TAKP: [`ENCODE(OP_TradeItemPacket)`](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/common/patches/mac.cpp#L441-L482) and [the two sizes](https://github.com/EQMacEmu/Server/blob/c905527b09e5681e77b209fadaf12531e13e7cde/common/patches/mac_structs.h#L196-L198). It sends the item's class as the record's kind.
- Quarm: [the same function](https://github.com/SecretsOTheP/EQMacEmu/blob/4e606e2357585f4e9c3b8fffc67995c12950e03b/common/patches/mac.cpp#L540-L575) sends 360 bytes and leaves the kind at 0. So the kind is not compared with the record's class.
- On a private TAKP server (c905527b, with no connection to any network) I saw the cut packets arrive: 286 bytes for a bag, 274 for a book.

**Compatibility.** **Breaking:** `ExchangeUpdate::Unread`, `exchange::eqmac::TradeMessage` and `exchange::eqmac::TradeItem` are gone, and `exchange::eqmac::decode` returns the `ExchangeUpdate` itself. eq-client has an arm for `Unread` and the drawing of the "?". Both can go with the new pin, and I have a branch ready for that.

**Tests.** New:

- `what_they_offer_shows_in_its_slot_until_they_take_it_back`
- `a_bag_and_a_book_show_though_takp_cuts_their_records`: the cut record reads the same as the whole one, and a shorter one is refused.
- `a_record_that_does_not_read_still_takes_its_slot`

They fail for each of five broken versions, among them: whole records only, the five trailing bytes read as part of the record, and one length for both kinds.

**Changed tests.** `their_slots_empty_and_unread_records_keep_their_place` expected a bag's cut record to be unread. The three new tests replace it. The session's test loses its part about `Unread`.

**Checks.** On Linux (GitHub's `ubuntu-latest`) with Rust 1.99.0, at be3d360e, every command listed in `AGENTS.md` passes (6,304 tests).

**Not checked.** Windows. To try it on a local TAKP server: open a trade between two characters and put a bag, then a book, into it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
