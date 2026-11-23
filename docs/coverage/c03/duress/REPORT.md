# Duress C03 and A01 validation

Duress supplies the final missing definition for one frozen Hogaak Tempo
variant and one Dimir Tempo variant from base `eabe9115`. Each has two
sideboard copies. The compiled catalogue rises from 149 to 150 of 745
selected identities, and the number of variants with complete definitions
rises from 330 to 332 of 1,595. Both exact lists opened in both development
deck slots and reached a human decision with the headless worker.
[Frozen owner ticket](../../../../tickets/parallel-implementation/selected/card-33d405ea-7a9a-4970-b70f-9c05d90dd6f0.md) · [Compiled roster audit](identity-a01.json)

## Frozen Oracle and Session behavior

The frozen identity `33d405ea-7a9a-4970-b70f-9c05d90dd6f0` binds a black
sorcery with mana cost `{B}` and mana value 1. Its one paragraph targets
an opponent at cast announcement. The target must still be legal at
resolution. Both seats see the target's full hand at the reveal, and only
the caster receives the choice. When the hand contains an eligible card,
the choice requires exactly one card with neither the creature type nor
the land type. The chosen card moves through the shared graveyard
replacement path. Duress changes no life totals.
[Frozen clause and rule hashes](identity-a01.json) · [Shared resolution](../../../../crates/mtg-core/src/game/resolution.rs)

The paired cases exercise a staged black payment, mana and target failures,
wrong-seat and stale responses, and a rejected attempt to pass priority
during the mandatory choice. Ordinary creatures, artifact creatures,
lands, Dryad Arbor, and the creature face of Brazen Borrower are ineligible.
An empty hand finishes automatically. A nonempty hand with zero eligible
cards remains visible through an acknowledgment with no discard. Both bots
staged the cast and handled eligible and ineligible hands. The form tests
used application-local AccessKit input in an in-memory egui context.
[Session cases](../../../../crates/mtg-runner/src/session/duress_tests.rs) · [Desktop forms](../../../../crates/mtg-desktop/tests/decision_forms.rs)

Duress has one face and one spell clause. Keyword, alternative-cost,
simultaneous-discard, generated-object, and special deck-limit obligations
are inapplicable to that clause. The response with Lazotep Plating exercises
target revalidation after a continuous effect grants player hexproof.
The Dauthi Voidwalker interaction exercises a replaced zone change and
verifies the fresh object and its void counter.
[Pinned rulebook](../../../../data/rules/MagicCompRules-20261106.txt) · [Authored windows](../../../../fixtures/duress/windows.json)

## Pinned engines and strict replay

Forge and XMage each matched all 14 Rust projections across seven windows
in both seats. The windows cover a mixed hand, a single eligible card,
an ineligible hand, an empty hand, a counterspell, a target gaining
hexproof, and a discard exiled by Dauthi Voidwalker. The projections
check legal targets, the announced target and payment, the reveal,
the mandatory candidate set and chosen card, final hand and public zones,
and life totals. Forge and XMage continue automatically when the revealed
hand has no eligible card. The Rust acknowledgment is exercised in the
Session and form tests.
[Comparison](comparison.json) · [Pinned revisions](../../../../data/reference-engines.json)

The unchanged XMage Nephalia Academy tests passed for accepting and
declining the discard replacement and for the self-discard control. The
replacement cases remain native-only evidence. The four Forge source files
that mention Duress cover broader AI and deck behavior. The unchanged
Storm tutor case passed and uses Duress as one of its tutor options. Draft
harness failures are retained with the successful runs.
[Native original inventory and logs](raw.tar.gz) · [Native runner](../../../../tools/duress/run-native.sh)

Two Rust runs produced 18 byte-identical recordings and 14 byte-identical
projections. The runner verified 96 replay checkpoints. The headless
desktop reader verified 192 seat perspectives and 18 inspection frames.
Both readers rejected a self-target, short payment, ineligible discard,
declined mandatory choice, and altered second-seat reveal. The two views
agree on the public reveal while unrevealed hand and library identities
remain private.
[Validation receipt](receipt.json)

The regressions passed 759 workspace library tests with eight existing
ignores, 74 offscreen desktop form and replay tests, 273 card, policy and
replay tests, 14 Thoughtseize and graveyard replacement tests, and 27
historical replay tests. Formatting and strict workspace Clippy passed.
The coverage checks passed 35 tests, verified 846 generated files and 94
historical source bindings, and confirmed the frozen inputs were unchanged.
[Validation receipt](receipt.json)

## Remaining qualification

Independent whole-card review and live desktop acceptance remain open.
The XMage Academy cases need shared optional discard-to-library replacement
support before they can be translated. Production admission remains open
for both frozen variants. A01 still requires paired full matches, exact
sideboarding, worker-count parity, and resume equivalence.
[C03 gate](../../../../tickets/parallel-implementation/selected/card-33d405ea-7a9a-4970-b70f-9c05d90dd6f0.md) · [A01 campaign gate](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Use the implementation revision pinned in the receipt. From a linked
worktree, expose the primary checkout's archived inputs at `artifacts/`
and its pinned XMage clone at `.tmp/references/xmage` for the historical
audit. Set `DURESS_REFERENCE_DEPS` if the pinned clones, offline Maven
cache, and toolchain use a different root. The runners use the Git-common
`magic-ai-serial-build.lock`, private runtime directories, and headless
processes with host display and session endpoints cleared.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

```bash
run=$(mktemp -d /var/tmp/duress-validation.XXXXXX)
tools/duress/run-rust.sh "$run/rust" target
tools/duress/run-native.sh forge "$run/forge"
tools/duress/run-native.sh xmage "$run/xmage"
python3 tools/duress/validate.py compare "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
