# Snow-Covered Island validation

Snow-Covered Island is registered in the controlled turn catalogue as a
colorless Basic Snow Land — Island, Oracle ID
`5b2460a5-6ae5-4cad-ba94-1a9e98e6e4c0`. It reuses the printed Snow metadata
and the intrinsic `{T}: Add {U}` ability supplied by the Island subtype.
Its single face has no mana cost, mana value 0, and blue color identity.
The Basic supertype supplies the ordinary deck copy-limit exception.
CR 100.2a, 202.3a, 205.4, 207.2a, and 305.6.
[Frozen pool](../../../../data/selected-pool/frozen/pool.json) ·
[Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt) ·
[C03 card owner](../../../../tickets/parallel-implementation/selected/card-5b2460a5-6ae5-4cad-ba94-1a9e98e6e4c0.md)

## Roster definition coverage

Snow-Covered Island occurs in 51 frozen variants. It was the sole missing
definition for `0a23b45249ccbc0a8de3e4bf98bdead5adc252b191b41563451ed9d11e4e099e`,
which runs one main-deck copy. The source inventory moves from 82 to 83 of
745 selected identities and from 16 to 17 of 1,595 variants with complete
registry membership. Five variants are still one definition away. One of
those now lacks only Red Elemental Blast after previously missing both
cards. These counts measure definition presence by Oracle ID at this
branch's checkpoint. Deck admission and campaign qualification remain open.
[A01 checkpoint](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md) ·
[Registry audit in the raw evidence](raw.tar.gz)

## Headless play and replay

| Window | Verified in both seat orders |
| --- | --- |
| Play and tap | The hand card is private. Playing it creates a public, untapped battlefield object with Basic, Snow and Island, and uses the ordinary land play. It taps immediately for exactly one blue mana without a stack entry. Mana persists through a priority pass and empties at beginning of combat. |
| Fetch | Flooded Strand, Polluted Delta, Scalding Tarn and Misty Rainforest offer Snow-Covered Island from the searcher's library. Bloodstained Mire offers Snow-Covered Mountain and excludes the Island. Paying life and sacrificing the fetch precede the search. The selected land enters untapped with a new identity and uses zero land plays. The opposing library stays private. |
| Daze | The alternative cost offers the tapped Snow-Covered Island. It excludes the caster's Snow-Covered Mountain and the opponent's Island. The returned land has a new hand identity and the previously produced blue mana remains in the caster's pool. The Lightning Bolt controller receives the `{1}` decision. Declining puts both spells in their owners' graveyards and leaves life totals at 20. |
| Replay and Session | The 14 prepared rules recordings verify both permitted observations. Altering a seat's observed mana or Snow supertype, or changing the fetch's random tape, fails verification. One complete bot development match and its two headless human-seat equivalents exercise the 44-copy Basic exception and ordinary land and mana choices. Their accepted decisions and observations agree, with human/bot provenance retained. |

Illegal timing, stale objects, wrong mana colors, wrong actors, and
ineligible search and return choices are rejected atomically. The land play
and intrinsic mana ability carry no targets, triggers, replacements, or
generated objects of their own. The library choice and Daze's spell target
belong to the respective fetch land and spell. CR 106.4, 116.2a, 118.9,
305.1–.6, 400.7, 601.2b–h, 605.3, 608.2, and 701.23–.24.
[Rules and Session tests](../../../../crates/mtg-runner/tests/basic_land_decisions/snow_covered_island.rs) ·
[Registration and serialization tests](../../../../crates/mtg-cards/tests/family_registration.rs)

## Pinned reference checkpoints

All eight prepared checkpoints match in Rust, pinned Forge, and pinned
XMage. They cover ordinary land play and mana, Flooded Strand,
Bloodstained Mire, and Daze in each seat and compare candidate names,
paid life and sacrifice, returned and entered objects, stack counts, mana
and life totals, and the Daze payment decision. Forge measures new hand
identity by game timestamp. XMage uses the physical card's zone-change
counter. Rust verifies both observations, hidden object IDs and shuffle
replay in its own fixtures. The three additional Island fetches have Rust
coverage in both seats.
[Comparison](comparison.json) ·
[Pinned native runner](../../../../tools/snow-covered-island/run-native.sh)

The Forge test inventory has a printing-selection assertion and a deck-list
mention. `CardDbCardMockTestCase.testSnowCoveredBasicLandsWithCartArtPreference`
checks Snow-Covered Island printing selection and passed. The deck-list
mention is setup for a plan-printing diagnostic. XMage has a
booster-generation mention and two passing gameplay originals.
`GravenLoreTest.test_scry2` exercises scry based on Snow-source mana spent.
`ManaWasSpentToCastTest.testSnowMana3` checks Berg Strider's Snow-dependent
untap restriction. The XMage gameplay originals belong to the open
Snow-mana provenance work in Rust.

## Verification and preservation

All 678 selected Rust regression tests passed, along with formatting and
Clippy with warnings denied for the changed packages. The repeated focused
run reproduced all 31 recordings and projections byte for byte. The
pinned debug runner independently verified all 14 prepared rules
recordings. The optional optimized runner build was still queued on the
shared lock at handoff.

The S02 freeze and all 846 C03 publication files verified. The 13 C03
and four registry audit tests passed. The prior receipts, frozen data,
generated card owner, and A01 generated dependency block match the base
bytes. The receipt preserves the first Rust test compile error and the
Forge adapter's Java API correction alongside the passing runs.

Rust and Java ran with display and desktop session sockets unset. The
native adapters used headless AWT, isolated test profiles and native test
callbacks. Cargo and native runs held the Git-common
`magic-ai-serial-build.lock`.
[Receipt](receipt.json) · [Raw evidence](raw.tar.gz) ·
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

## Acceptance boundary

Rust currently tracks mana by color and amount. `{S}` payments and effects
that inspect mana spent from a Snow source require separate shared work.
Broader selected-pool interactions and independent card and mechanic review
remain open. The human tests drive the headless Session API. P03 live human
play, production admission, qualified replays, and full-roster A01 matches,
sideboarding, worker parity, and resume trace equivalence remain open.

## Reproduce

Use a clean checkout at the source commit in the receipt with the pinned
reference clones, offline Maven cache, and Maven toolchain. Set
`SNOW_ISLAND_REFERENCE_DEPS` when those dependencies live outside the
primary checkout's `.tmp` directory.

```bash
set -euo pipefail
run=$(mktemp -d /tmp/snow-island-evidence.XXXXXX)
common=$(git rev-parse --path-format=absolute --git-common-dir)
lock="$common/magic-ai-serial-build.lock"
mkdir "$run/rust"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
MAGIC_BASIC_LAND_ARTIFACTS="$run/rust" flock -x "$lock" cargo test --locked --offline -j 2 \
  -p mtg-runner --test basic_land_decisions snow_covered_island
for recording in "$run"/rust/snow-island-*.json; do
  "$run/target/debug/mtg-runner" rules-verify "$recording"
done
for engine in forge xmage; do
  tools/snow-covered-island/run-native.sh "$engine" "$run/$engine"
  for window in play flooded-strand bloodstained-mire daze; do
    for seat in One Two; do
      diff -u <(jq -S . "$run/rust/projection-$window-$seat-snow-island.json") \
        <(jq -S . "$run/$engine/projection/$window-$seat.json")
    done
  done
done
```
