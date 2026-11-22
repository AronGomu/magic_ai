# Cabal Therapy C03 and A01 validation

Cabal Therapy supplies the final missing definition for 14 frozen Hogaak Tempo
variants on base `5420fe08`. The compiled registry covers 142 of 745 selected
card identities. The number of variants with complete main-deck and
sideboard definitions rises from 277 to 291 of 1,595. Cabal Therapy
appears in 105 variants with 234 main-deck and 17 sideboard copies.
[Compiled catalogue audit and exact variant IDs](identity-a01.json)

## Frozen Oracle and rules

Cabal Therapy is a black sorcery with mana cost `{B}` and mana value 1. Its
frozen Oracle identity is `018107d1-ebf7-4657-bc91-c8374af55cc5`. The spell
has two clauses, no generated objects, and no deck-limit exception.
[Oracle and rule hashes](identity-a01.json) ·
[C03 card gate](../../../../tickets/parallel-implementation/selected/card-018107d1-ebf7-4657-bc91-c8374af55cc5.md)

Either player can be chosen as the target at announcement. The caster chooses
an exact nonland Oracle name after the target is rechecked on resolution.
The frozen face data supplies name eligibility independently of the compiled
playable definitions. Both seats then receive the name and the full hand
reveal. Matches move together through the shared graveyard replacement path.
The caster must still name a card if the hand is empty or the name misses.
A countered spell or a spell with an illegal target has no naming decision or
reveal.
[Resolution decisions](../../../../crates/mtg-core/src/game/resolution.rs) ·
[Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt)

Flashback requires an owned graveyard copy, legal sorcery timing, and the
sacrifice of one controlled creature. The usual casting prohibitions apply.
The engine moves the card to the stack, locks the total cost, and validates
the sacrifice against the current creature types and controller. Creature
lands and tokens can pay the cost. Taxes still require payment. Flashback
exiles the spell when it resolves, is countered, or would leave the stack
for another zone. A competing replacement such as Dauthi Voidwalker's may
also apply to the original event.
[Cast and cost handling](../../../../crates/mtg-core/src/game/casting.rs) ·
[Stack exit and replacement handling](../../../../crates/mtg-core/src/game/zones.rs)

## Paired native windows

| Window | Checked outcome |
| --- | --- |
| Hand, multiple hits | Reveal four cards, discard both Brainstorms |
| Hand, miss | Name Black Lotus and reveal the hand with zero discards |
| Hand, self-target | Name a split half and discard the matching split card |
| Flashback, resolution | Sacrifice before priority, then name, reveal, discard, and exile |
| Flashback, counter | Sacrifice remains paid, card exiles without a reveal |
| Flashback, return to hand | Sacrifice remains paid, card exiles without a reveal |

Each window runs in both seats. Projections cover target, mana value, mana
payment, the sacrifice before priority, and the resulting name, reveal,
hand, discards, and spell destination. Each harness separately checks that
the name is still unset on the stack. Forge verifies a new stack object
and a new timestamp on exit. XMage checks the zone-change counter and
captures the hand through its transient public reveal event.
[Shared fixture inputs](../../../../fixtures/cabal-therapy/windows.json) ·
[Reference engine pins](../../../../data/reference-engines.json)

Pinned Forge and XMage each matched all 12 windows. Fourteen direct Forge
originals passed unchanged, covering naming, AI choices, and illegal-cast
recovery. XMage's two direct originals passed unchanged, covering a split
card and Grafdigger's Cage. The native source search also identified broader
AI and deck fixtures that mention Cabal Therapy. Those remain part of the
campaign and policy review. The raw archive preserves the draft harness
failures and the successful native results.
[Exact projections and original-test dispositions](comparison.json) ·
[Native runner](../../../../tools/cabal-therapy/run-native.sh) ·
[Raw evidence](raw.tar.gz)

## Session and replay

The paired Session tests cover illegal or stale choices, actor privacy,
Grafdigger's Cage, target revalidation, a taxed sacrifice of Dryad Arbor,
and competing replacements for the discard batch and for stack exit.
The bot paid with a token and made the same blind guess in two scenarios
with different hidden cards. In both seats the opponent received the
chosen name and revealed names only when the effect disclosed them.
[Session tests](../../../../crates/mtg-runner/src/session/cabal_therapy_tests.rs)

Two runs reproduced 24 strict Session recordings and 12 projections byte
for byte. The runner verified 142 checkpoints. The headless desktop reader
verified 284 seat perspectives and 24 inspector frames. Both readers
rejected a land-name substitution and an altered second-seat observation.
[Replay verification](replays.json)

The in-memory desktop form required both a target and a sacrifice before
the flashback cast. It accepted an exact nonland name at resolution and
rejected a land name in both seats. The desktop form and replay suites
passed 68 tests. The workspace libraries passed 720 with eight ignored.
Card, policy, and replay suites passed 273, and the historical runner
suite passed 27.
[Offscreen form test](../../../../crates/mtg-desktop/tests/decision_forms.rs) ·
[Validation receipt](receipt.json)

Formatting, strict all-target and all-feature Clippy, 38 coverage tests,
the frozen-pool check, and all 846 generated C03 checks passed. The
historical coverage check verified all 94 archived source bindings.
Rust and Maven runs used the Git-common `magic-ai-serial-build.lock`.
The stock replay readers and the native engines ran headlessly. The form
tests used in-memory egui and application-local AccessKit input.
[Test focus policy](../../../TEST_FOCUS_POLICY.md) ·
[Raw evidence](raw.tar.gz)

## Validation scope and remaining gates

The naming choice uses the frozen Oracle faces and the shared naming catalogue.
Interchangeable-name equivalence remains an open catalogue issue. The discard
batch uses the engine's deterministic graveyard ordering. Rule 404.3 owner
ordering still needs a shared decision when the order is relevant.
[Oracle naming catalogue](../../../../data/oracle/nameable-card-names.json) ·
[Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt)

Whole-card review and live desktop acceptance remain open. The 14 variants
still require production admission. A01 still needs paired complete matches,
exact sideboarding, worker-count parity, and resumed-trace equivalence.
[C03 gate](../../../../tickets/parallel-implementation/selected/card-018107d1-ebf7-4657-bc91-c8374af55cc5.md) ·
[A01 campaign gate](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Use the project commits in the receipt. In a linked worktree, make the
primary checkout's historical inputs readable at `artifacts/` and
`.tmp/references/xmage`. The native runner uses the pinned clones and Maven
cache under the primary checkout's `.tmp`. Set `CABAL_REFERENCE_DEPS` to
select a different cache location.

```bash
run=$(mktemp -d /var/tmp/cabal-therapy-validation.XXXXXX)
tools/cabal-therapy/run-rust.sh "$run/rust" "$run/target"
tools/cabal-therapy/run-native.sh forge "$run/forge"
tools/cabal-therapy/run-native.sh xmage "$run/xmage"
python3 tools/cabal-therapy/audit.py compare "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
