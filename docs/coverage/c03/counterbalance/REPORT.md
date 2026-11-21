# Counterbalance

Counterbalance adds the 101st of 745 selected Oracle definitions at the
`77eda227` base. It completes the registry definitions of two of five
frozen variants that use it. Both newly complete variants are Izzet Delver,
one with a main-deck copy and one with a sideboard copy. Across the 1,595
frozen variants, definition completeness rises from 108 to 110.
[Identity and roster audit](identity-a01.json)

## Implementation

The frozen blue enchantment costs `{U}{U}`. The shared spell-cast event queues
an untargeted ability for each battlefield source with its printed abilities
whose controller is the caster's opponent. The ability captures the cast
spell's stack object and goes through ordinary trigger ordering. It keeps its
controller and spell reference if the enchantment leaves the battlefield.
A land play, an activated ability, and a copy placed directly on the stack
all bypass the cast event.
[Frozen Oracle card](../../../../tickets/parallel-implementation/selected/card-088dfd02-c0e0-41d1-9923-efe023fb2ad1.md) ·
[Registry](../../../../crates/mtg-cards/src/interaction_family.rs) ·
[Cast triggers](../../../../crates/mtg-core/src/game/triggers.rs)

As the ability resolves, the controller can reveal the current top card
without seeing its identity or mana value in the prompt. Accepting publishes
the card to both seats and leaves it in place. An empty library requires
no decision. If the spell is still on the stack and the values are equal,
the shared counter operation applies any counter prohibitions and zone
routing. The spell uses its announced X and chosen split half. The library
card uses X as zero and both halves of a split card. Alternative payments
leave the printed mana value intact. The choice to reveal is available
even after the linked spell leaves the stack.
[Resolution](../../../../crates/mtg-core/src/game/resolution.rs) ·
[Mana value](../../../../crates/mtg-core/src/game/characteristics.rs) ·
[Pinned Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Paired-seat validation

The Session checks both seats, stale and wrong-seat choices, invalid trigger
ordering, and the absence of hidden library IDs and mana values in either
observation. The generalist takes the same blind reveal action with either a
matching or mismatching hidden card. It declines when the linked spell is
already gone or publicly protected. The desktop form verifies the two
buttons and the visible spell label through application-local AccessKit input.

| Windows | Checkpoints |
| --- | --- |
| Match, miss, decline and empty library | The funded cast produces a trigger. A match counters it. A mismatch or decline lets it resolve. An empty library offers no reveal. |
| Zero mana value | An Island can match Lotus Petal on the stack. An empty library leaves Lotus Petal free to resolve. |
| X and split cards | Meltdown uses its announced X. Revealed Meltdown uses X as zero. Rough and Tumble use 2 and 6 on the stack. The complete library card uses 8. |
| Two triggers | The controller explicitly orders the triggers. The lower one may reveal even after the upper one counters the spell. Declining the upper trigger leaves the lower one able to counter it. |
| Counter prohibitions | The matching card is publicly revealed with either Veil of Summer's turn-wide protection or Mistrise Village's single-spell protection. The protected spell resolves. |
| Responses and faithfulness to the cast event | Brainstorm changes the top card, and Disenchant removes the source. A separate Counterspell response removes one of two Lightning Bolts without redirecting its trigger. The cast-from-hand check covers enchantment funding, land play, mana and a Twincast copy. A Daze cast with its return-land cost retains mana value 2. |

[Paired inputs](../../../../fixtures/counterbalance/windows.json) ·
[Session tests](../../../../crates/mtg-runner/src/session/counterbalance_tests.rs) ·
[Desktop form test](../../../../crates/mtg-desktop/tests/decision_forms.rs)

## Pinned reference comparison

Fifty of 60 paired native projections match Rust. The Forge and XMage
adapters run the printed card and record the actual cast, trigger sources,
controller, reveal decisions, public reveals, and final zones and life.
They check that each revealed card and the final library top retain the
prepared card identity.

- Both engines ask about an empty library in both seats. On accepting that
  prompt with Lotus Petal on the stack, Forge puts Petal into the graveyard
  without revealing a card. XMage allows Petal to resolve. CR 608.2d excludes
  the impossible reveal choice, and the Oracle clause requires a reveal
  before checking for a counter. The two Forge counter outcomes are retained
  for R01, along with the empty-library prompt differences.
- In the two-trigger window, XMage accepts the second choice after the spell
  has been countered, then skips the reveal. Forge and Rust reveal again.
  Counterbalance has no target and the reveal precedes the check on the
  linked spell. CR 115.10, 608.2d and 701.20 cover the independent reveal.
  Both XMage outcomes are retained for R01.

[Full comparison](comparison.json) ·
[Validation receipt](receipt.json) · [Raw logs and recordings](raw.tar.gz) ·
[Forge adapter](../../../../tools/counterbalance/forge/MagicAiCounterbalanceTest.java) ·
[XMage adapter](../../../../tools/counterbalance/xmage/MagicAiCounterbalanceTest.java)

The four unchanged XMage methods in `CounterbalanceTest` and
`SplitCardCmcTest` passed. The two direct methods use Death Grasp and
Wear // Tear. The adjacent split-card methods check the combined value in
hand and a Counterbalance miss when the library card's combined value differs.
The Rust and cross-engine authored windows exercise the same X and split
rules using Meltdown and Rough // Tumble. Exact Rust translations of those
upstream setups remain for qualification. Forge's two name hits are AI
lock recognition and tutor ranking. Both methods passed at the pin.
[Reference pins](../../../../data/reference-engines.json) · [Native test results](receipt.json)

## Regression checks

Two headless Rust runs reproduced 30 projections and 40 recordings
byte-for-byte across 332 checkpoints. The focused suites passed 624
core, registry, policy and replay tests, 176 runner tests and 57 desktop
tests. The eight desktop child fixtures were ignored for direct execution.
Clippy with warnings denied, formatting and 44 Python tests passed.
The P02B catalogue hashes, frozen pool, 94 archived runtime inputs and
all 846 generated C03 files passed verification. The A01 generated
dependency block matches the base.
The all-workspace invocation terminated during an M01 desktop worker suite.
The receipt records the completed focused regressions and the partial run
separately.
[Validation receipt](receipt.json) · [Raw logs and recordings](raw.tar.gz)

## Qualification gates

R01 disposition of the retained differences, independent whole-card review
and exact original applicability, live desktop acceptance, production deck
admission, and A01 full-roster matches, sideboarding, worker parity and resume
equivalence remain open. The comparisons exercise the supported single-X
and individual split-half casts. Fused split spells, face-down spells and
multiple-X mana costs still depend on shared casting and characteristic support.
[C03 card acceptance](../../../../tickets/parallel-implementation/selected/card-088dfd02-c0e0-41d1-9923-efe023fb2ad1.md) ·
[R01 review](../../../../tickets/parallel-implementation/r01-resolve-retained-cross-engine-rule-disagreements.md) ·
[A01 acceptance](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

The native harness uses the primary checkout's pinned reference sources
and offline Maven dependencies under `.tmp`. Use
`COUNTERBALANCE_REFERENCE_DEPS` for another copy. Cargo and Maven serialize
through the Git-common lock. Native JVMs run headlessly and the desktop
forms run in memory. Host display and session endpoints are unset.
[Focus policy](../../../TEST_FOCUS_POLICY.md)

```bash
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/counterbalance.XXXXXX")
mkdir "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
COUNTERBALANCE_PROJECTIONS="$run/rust" COUNTERBALANCE_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib counterbalance
flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-core -p mtg-cards -p mtg-policy -p mtg-replay
flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib --test beanstalk --test decision_contract \
  --test featured_modals --test m02_session --test m08_watchers --test m09_stack_copy \
  --test m09_card_copy --test q02_cutter
flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-desktop --features gui-tests \
  --lib --test decision_forms --test replay
tools/counterbalance/run-native.sh forge "$run/forge"
tools/counterbalance/run-native.sh xmage "$run/xmage"
PYTHONPATH=tools python3 tools/counterbalance/audit.py "$run/identity-a01.json"
python3 tools/delver/compare.py fixtures/counterbalance/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
```

The comparator writes measured differences and exits 1 while they remain.
