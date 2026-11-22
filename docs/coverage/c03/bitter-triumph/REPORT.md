# Bitter Triumph C03 and A01 validation

Bitter Triumph supplies the last missing definition for two frozen Dimir Tempo
variants based on local main `16c7cb1c`. Each has one sideboard copy. The
compiled roster rises from **198 to 200 of 1,595 definition-complete variants**
and **135 to 136 of 745 selected identities**. Bitter Triumph occurs in 35
variants, with 8 main-deck and 38 sideboard copies.
[Compiled audit and exact variant IDs](identity-a01.json) ·
[Dimir Tempo deck gate](../../../../tickets/parallel-implementation/selected/deck-06.md)

The live catalogue guards pin 182 compiled definitions and 179 names found
by the literal source scanner. The scanner misses Rough, Tumble, and Veil
of Summer. Only Veil is a selected identity, and both checks give the same
two-variant increase.
[Catalogue membership and guard hashes](identity-a01.json)

## Frozen behavior

The single black instant has mana cost `{1}{B}`, mana value two, and two
pinned clauses. The caster must discard a card from their own hand or pay
three life in addition to the mana cost. The instant destroys one target
creature or planeswalker of either controller.
[Printed definition](../../../../crates/mtg-cards/src/spells_tokens_family.rs) ·
[Frozen face, clauses, and rules hashes](identity-a01.json) ·
[Card gate](../../../../tickets/parallel-implementation/selected/card-776341cb-d2ec-423f-9250-92dc8bd8d503.md)

The targeted cast announces the selected cost and target before staging mana
abilities. A discard candidate is a current card in the caster's hand other
than the spell being cast. The engine accounts for mana taxes and rechecks
payment after funding. It moves a discarded card through the normal zone
replacement path. A cast permission that waives the printed mana cost
still requires a discard or life payment. A failed submission preserves the
previous game state and Session revision.
[Shared casting and payment](../../../../crates/mtg-core/src/game/casting.rs) ·
[Session tests](../../../../crates/mtg-runner/src/session/bitter_triumph_tests.rs)

The shared target predicate uses current types and target restrictions at
announcement and resolution. A removed target, a permanent that loses its
last allowed type, or a creature protected by Veil of Summer makes the only
target illegal. Cast payments stand when the spell fails to resolve.
Indestructible and regeneration affect destruction and leave target
eligibility intact. The card has no printed keywords, generated objects,
library instructions, or deck-limit exceptions.
[Shared targeting and resolution](../../../../crates/mtg-core/src/game.rs) ·
[Destruction](../../../../crates/mtg-core/src/game/destruction.rs) ·
[Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Native comparisons

Forge matches all 22 paired-seat projections. XMage matches 20. At two
life with Bitter Triumph as the caster's only hand card, XMage's playable
list offers the cast in both seats. Its actual attempt is rejected, and
life, hands, stack, and target are unchanged after the attempt. Rust and
Forge omit the cast. The two open R01 differences are limited to that
offer checkpoint.
[R01](../../../../tickets/parallel-implementation/r01-resolve-retained-cross-engine-rule-disagreements.md) ·
[Shared windows](../../../../fixtures/bitter-triumph/windows.json) ·
[Engine pins](../../../../data/reference-engines.json) ·
[Window-by-window projections](comparison.json)

| Window | Observed rule |
| --- | --- |
| Discard with both costs available | Ponder moves from the caster's hand and Grizzly Bears is destroyed. The caster keeps all their life. |
| Life with both costs available | On the opponent's turn, the caster pays three life and destroys Chandra, Chill of Compliance. Ponder stays in hand. |
| Discard at two life | The caster can cast by discarding Ponder. |
| No additional cost available | At two life with only Bitter Triumph in hand, the caster cannot cast it. |
| Life payment prohibited | Angel of Jubilation leaves the discard route available. |
| Target departs | Swords to Plowshares removes the target in response. Bitter Triumph leaves the stack and its paid life stays spent. |
| Target gains hexproof | Veil of Summer protects the target. The discarded Ponder stays in the graveyard. |
| Indestructible | Darksteel Gargoyle is eligible and remains on the battlefield. |
| Regeneration | Mending Touch saves Grizzly Bears and its regeneration taps it. |
| Graveyard replacement | Dauthi Voidwalker sends the caster's Ponder, Bears, and Triumph to exile with a void counter each. |
| Mana tax | Thalia adds one generic mana on top of the three-life route. |

The original-test census finds three Forge mentions in two Flat Monte Carlo
Standard files, all decklist entries. Pinned XMage has no direct
card-name hit in test sources. The printed-card adapters preserve the
actual native targets, payment, public zones, life, and hand sizes. Rust
uses the opt-in Thalia definition and test-local definitions for the relevant
Angel of Jubilation and Mending Touch abilities.
[Original search, adapter inputs, test logs, and projections](raw.tar.gz)

## Replay, isolation, and preservation

Two Rust runs produced **36 byte-identical recordings and
22 byte-identical projections**. The stock runner verified
28 recordings across 150 checkpoints, and the headless desktop reader verified
300 seat views and 28 inspector frames. The strict in-process verifier
checked 8 recordings with fixture definitions across 48 checkpoints. Both
readers rejected a forged opponent-hand discard, an altered second-seat
life total, a switched cost, and a wrong target. Other-seat observations
omit private hand identities, decision prompts, and submitted actions.
[Replay receipts, logs, and recordings](receipt.json) ·
[Raw evidence](raw.tar.gz)

Rust-only paired coverage includes damage during funding making a life
payment impossible, a target becoming a noncreature artifact, paying exactly
three life and losing before resolution, and Dauthi Voidwalker's free-cast
permission. The ordinary development bot funds both costs in their applicable
windows and declines the life-only cast at three life, even with the full mana
cost pooled. The in-memory desktop form selects and funds either cost in
each seat through application-local AccessKit input.
[Paired Session checks](../../../../crates/mtg-runner/src/session/bitter_triumph_tests.rs) ·
[Desktop form test](../../../../crates/mtg-desktop/tests/decision_forms.rs)

All 54 in-memory decision form and 11 desktop replay tests passed. The
workspace library suite passed 696 tests with 8 ignored.
The card, policy, and replay suites passed 273 tests, and
27 historical replay tests passed. Formatting, all-target
all-feature Clippy, and 35 Python tests passed.
[Validation counts and commands](receipt.json) ·
[Build logs and preserved drafts](raw.tar.gz)

All Rust and native builds acquired the common Git
`magic-ai-serial-build.lock`. The tests used private runtime paths and unset
host display, D-Bus, and compositor endpoints. The JVMs ran headless in
private pinned source archives. The frozen pool, 846 generated C03 files,
and 94 archived runtime source bindings verified. The historical inputs
used for these checks were copied by hash into this worktree.
[Focus policy](../../../TEST_FOCUS_POLICY.md) ·
[Rust runner](../../../../tools/bitter-triumph/run-rust.sh) ·
[Native runner](../../../../tools/bitter-triumph/run-native.sh) ·
[Run receipt](receipt.json)

## Remaining qualification

Independent whole-card review and manual live desktop acceptance remain open.
The evidence covers the listed typed actions, board interactions, and
bounded policy choices. C03 still requires disposition of broader original
and integration cases, including combinations with other replacement effects.
The two Dimir Tempo variants still require production deck admission, full
paired matches with sideboarding, worker-count parity, and resumed-trace
equivalence under A01.
[Card gate](../../../../tickets/parallel-implementation/selected/card-776341cb-d2ec-423f-9250-92dc8bd8d503.md) ·
[Dimir Tempo gate](../../../../tickets/parallel-implementation/selected/deck-06.md) ·
[A01 campaign gate](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Check out the source commit pinned in the receipt. The Rust runner uses
the archived inputs consumed by the coverage verifier. The recorded
staging script copies those inputs from the main checkout and checks their
hashes. Use a fresh output directory for each engine. The comparison tool
writes the report and returns one for the two retained XMage differences.

```bash
run=$(mktemp -d /var/tmp/bitter-triumph.XXXXXX)
tools/bitter-triumph/run-rust.sh "$run/rust"
tools/bitter-triumph/run-native.sh forge "$run/forge"
tools/bitter-triumph/run-native.sh xmage "$run/xmage"
python3 tools/delver/compare.py fixtures/bitter-triumph/windows.json \
  "$run/rust/projections" "$run/forge/projection" "$run/xmage/projection" \
  "$run/comparison.json"
```
