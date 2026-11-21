# Sink into Stupor // Soporific Springs

From `15ebcc04`, the registration adds the 100th of 745 selected Oracle
identities. Across 1,595 frozen variants, complete main-deck and sideboard
definitions rise from 102 to 108. Each of the six newly complete variants
has one main-deck copy. The card appears in 82 frozen main decks and no
frozen sideboards. Production admission remains open.
[Identity and roster audit](identity-a01.json)

## Implementation

Sink into Stupor is the blue `{1}{U}{U}` instant face of one physical card.
It uses ordinary targeted casting and staged funding. Both the stack and
battlefield branches require opponent control. The battlefield branch checks
the permanent's current types. The stack branch accepts spells, including
copies and uncounterable spells. It excludes abilities. Resolution rechecks
the target and uses the shared zone move to the physical owner's hand. A
spell copy leaves the stack and ceases to exist at the state-based action
check. The real card uses a fresh object ID after moving.
[Pinned Oracle faces and clauses](../../../../tickets/parallel-implementation/selected/card-bcc6eece-75ea-494c-b33a-d4477d504e0b.md) ·
[Definition and cast resolution](../../../../crates/mtg-cards/src/interaction_family.rs) ·
[Zone routing](../../../../crates/mtg-core/src/game/zones.rs)

The existing land-play action selects Soporific Springs when available.
It follows ordinary land timing, the land-play limit and identity-bound
play permissions. The replacement prompt lets the entering land's controller
pay 3 life or enter tapped. Once a valid choice is submitted, payment and
entry complete without a priority window. A player with exactly 3 life can
pay and loses after entry. The battlefield face is a colorless nonbasic land
with mana value 0 and a tap ability for blue. On departure, the physical
card has its instant front characteristics again. Relevant rules include
CR 119.4, 305.1, 400.7, 608.2b, 614.12, 704.5e and 712.6–11.
[Pinned Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt) ·
[Land play](../../../../crates/mtg-core/src/game/turns.rs) ·
[Entry replacement](../../../../crates/mtg-core/src/game/entries/replacements.rs)

## Paired-seat verification

| Window | Checkpoints |
| --- | --- |
| Return spell | Sink targets an opponent's Sink on the stack. The target returns to its owner's hand and the underlying creature stays on the battlefield. |
| Return copy | A copied Lightning Bolt leaves the stack and disappears. The physical Bolt remains on the stack and later resolves. |
| Return owned permanent | Invoke the Winds gives the opponent control of the caster's creature. The bot then casts Sink, returning the creature to its physical owner's hand. |
| Target departs | Lightning Bolt removes the targeted creature before resolution. Sink finishes with the paid resources spent. |
| Pay, decline and insufficient life | The ordinary land play consumes the turn's allowance. Paying enters untapped and the land can produce blue immediately. Declining or having only two life enters tapped. |
| Blood Moon | Rust and Forge apply the existing land-type effect to the prospective entrant. It enters untapped and produces red. XMage offers the life choice and enters tapped when declined. |

The Session checks both private observations, stale and wrong-seat choices,
off-turn casting, payment atomicity and replay. Additional paired replays cover
uncounterability, own-spell and ability exclusion, paying the last three life,
Dauthi Voidwalker's permission for either face, restoration of the front after
Wasteland, a prohibition on paying life, and a separate tapped-entry effect.
The desktop form exercises both face labels, the cast target and funding form,
and the two land-entry buttons through application-local AccessKit input.
[Comparison inputs](../../../../fixtures/sink-into-stupor/windows.json) ·
[Session checks](../../../../crates/mtg-runner/src/session/sink_into_stupor_tests.rs) ·
[Desktop forms](../../../../crates/mtg-desktop/tests/decision_forms.rs)

## Pinned reference evidence

Thirty of 32 paired native comparisons matched Rust, including all 16 Forge
comparisons. Forge and XMage run the printed card in both seats. Native adapters assert
card and stack identity, the source of mana spent, who receives the returned
card, and the state at the choice and resolution checkpoints. The two mismatches
are the paired Blood Moon windows. The pinned XMage Blood Moon original asserts
the older behavior for Grasslands. CR 614.12 projects existing continuous
effects onto the entrant. CR 305.7 removes printed abilities when a
basic-land-type-setting effect makes the land a Mountain. That removes the
Spring's own as-enters clause from the entry event. The reference difference
is retained for R01 review.
[Comparison](comparison.json) · [Reference pins](../../../../data/reference-engines.json) ·
[Forge adapter](../../../../tools/sink-into-stupor/forge/MagicAiSinkIntoStuporTest.java) ·
[XMage adapter](../../../../tools/sink-into-stupor/xmage/MagicAiSinkIntoStuporTest.java)

The direct XMage original `TwoFacedLandAllowedTest#testModalAllowed` and its
three legality controls passed. The Pathway back-face return original passed
as a companion for restoring the front face. Forge's name hits were deck
entries. The two original tests using those lists cover deck classification.
[Rust and native results](receipt.json) · [Raw evidence](raw.tar.gz)

## Regression checks

Two Rust runs reproduced 16 projections and 28 recordings byte-for-byte
across 604 checkpoints. The engine, card registry, policy and replay suites
passed 624 tests. The runner passed 130 library tests and 58 integration
tests. The headless desktop suites passed 56. Eight worker child fixtures
were ignored for direct execution. Formatting, Clippy with warnings denied
and 46 Python tests passed. The frozen pool and 94 archived
runtime inputs verified. All 846 generated C03 files verified, and the
generated A01 dependency block matches the base bytes.
[Validation receipt](receipt.json)

## Qualification gates

R01 disposition of the pinned XMage Blood Moon discrepancy, independent
whole-card review, live desktop acceptance, production deck admission and
A01 full-roster matches, sideboarding, worker parity and resume equivalence
remain open. The implementation covers a modal card with a spell front and
a land back. Face-down play and other unmodeled card-play permissions remain
with their shared mechanics.
[C03 acceptance criteria](../../../../tickets/parallel-implementation/selected/card-bcc6eece-75ea-494c-b33a-d4477d504e0b.md) ·
[A01 acceptance criteria](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Run from the implementation revision in the receipt. The native runner
uses the primary checkout's pinned reference archives and offline Maven
dependencies under `.tmp`. Set `STUPOR_REFERENCE_DEPS` to use another copy.
Cargo and Maven serialize through the Git-common lock. Native JVMs use
headless mode and the desktop tests run in memory. Host display and
session endpoints are unset.
[Focus policy](../../../TEST_FOCUS_POLICY.md)

```bash
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/sink-into-stupor.XXXXXX")
mkdir "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
STUPOR_PROJECTIONS="$run/rust" STUPOR_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib sink_into_stupor
flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-desktop --features gui-tests \
  --lib --test decision_forms --test replay
tools/sink-into-stupor/run-native.sh forge "$run/forge"
tools/sink-into-stupor/run-native.sh xmage "$run/xmage"
python3 tools/delver/compare.py fixtures/sink-into-stupor/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/sink-into-stupor/audit.py "$run/identity-a01.json"
```

The comparator writes the measured report and exits 1 for the two pinned
XMage disagreements. The historical verification uses the archived
inputs linked from the primary checkout.
