# Opposition Agent search-exile groundwork

For the subsequent printed-card registration and any-color spending, see the
[Opposition Agent validation report](REPORT.md).

Base revision `1222e3fa`. Frozen Oracle identity
`1f438b8f-fe23-4f3b-ab2e-f6c33676c462`.

The new search rule transfers private choices while an opponent searches
their own library. A card found by the supported fetch and tutor flows goes
to exile with a paid play permission bound to its new identity. The grant
survives source departure and cleanup and expires when the card leaves exile.
The named-card search also grants permission only for selected cards from
the searching opponent's own library. Cards selected from hand or graveyard
continue to follow the named search's existing exile rules.

Both seats exercised a fetch for Island and a tutor for Lightning Bolt
through ordinary Session and strict replay. The non-chooser's submission is
rejected without mutation. After the source leaves and the turn changes,
the beneficiary plays Island under their control or pays for Bolt as
normal. In both cases the permission clears after the zone change. The
initial run identified a stale library reference left by the exile move.
The corrected move removes the searched identity from the library before
the shuffle continues.

Reproduce with `cargo test --locked --offline -p mtg-runner --lib search_exile`
under the shared build lock. Set `SEARCH_EXILE_EVIDENCE_DIR` to an existing
directory to export the recordings.

Opposition Agent remains unregistered. The remaining printed mechanics
include spending mana as though it were any color and exposing the
controlled player's permitted private information during the search.
Native comparison, original-case review, live desktop acceptance, and
production qualification remain open.
