# Delver of Secrets implementation and validation

Delver of Secrets // Insectile Aberration supplies the last registry definition
for 27 frozen variants. The audit at base `fc924b77` moves from 94 to 95 of
745 selected Oracle identities and from 43 to 70 of 1,595 variants with all
main-deck and sideboard definitions present. Delver appears in 75 frozen main
decks. The 27 variants pass frozen scope checks and still await production
admission. [Oracle identity and roster audit](identity-a01.json)

## Card behavior

The physical card uses frozen Oracle identity
`edd531b9-f615-4399-8c8c-1c5e18c4acbf`. Delver of Secrets costs `{U}` and
enters as a blue 1/1 Human Wizard. Its trigger goes on the stack at the
beginning of its controller's upkeep. On resolution the controller alone
sees their current top card and may reveal it to both players. The choice
is available for any nonempty top card, including a land or a card looked
at after the trigger's source has left the battlefield. Both choices
leave the library and its object identities in place.
[Frozen C03 card](../../../../tickets/parallel-implementation/selected/card-edd531b9-f615-4399-8c8c-1c5e18c4acbf.md) · [Definition](../../../../crates/mtg-cards/src/delver_family.rs) · [Choice handling](../../../../crates/mtg-core/src/game/resolution.rs)

Revealing an instant or sorcery turns the same battlefield object to
Insectile Aberration. Its back face is a blue 3/2 Human Insect with flying,
a blue color indicator, and no printed mana cost. Its battlefield mana value
is 1 from the front face. The engine keeps the same object ID and applies
existing continuous effects to the new face. A core test verifies preserved
controller, owner, tap status, counters, and marked damage. In Session combat,
the transformed creature retains attack readiness, excludes a ground blocker,
allows a flying blocker, and deals three unblocked damage. Bouncing it returns
Delver of Secrets to hand under a fresh zone identity.
[Characteristics](../../../../crates/mtg-core/src/game/characteristics.rs) · [Core state test](../../../../crates/mtg-core/src/game/phase_triggers/tests.rs) · [Session cases](../../../../crates/mtg-runner/src/session/delver_tests.rs)

The upkeep and independence of the trigger use CR 503.1a, 603.2b, 603.3a,
and 113.7a. The reveal and identity boundaries use 701.20 and 701.27.
The back-face mana value and flying checks use 202.3b, 712.6, and 702.9.
[Pinned Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Paired Session, desktop, and replay

The Session windows cover a revealed instant, revealed sorcery, declined
instant, revealed land, declined land, empty library, and source removed
in response. The cast uses ordinary staged blue funding. The trigger is
absent in the opponent's upkeep and during a skipped upkeep. Stifle stops
the trigger before the look. Both Session views conceal hidden library
objects and the opponent receives no private prompt. Wrong seats, stale
revisions, and unrelated actions are rejected without changing the game
snapshot or either frame.

The controlled bot reveals a card when it can transform the source.
The in-memory desktop harness uses AccessKit clicks to exercise all
four button outcomes in both seats. Replay verifies that only the
actor receives the prompt and raw decision in ordinary views. Both
perspectives receive the public card name after acceptance. Across two
runs, 14 comparison projections and 22 verified recordings are
byte-identical.
[Fixture windows](../../../../fixtures/delver/windows.json) · [Decision forms](../../../../crates/mtg-desktop/tests/decision_forms.rs) · [Replay views](../../../../crates/mtg-desktop/tests/replay.rs)

## Pinned native engines

Forge and XMage each pass all 14 authored windows. All 28 comparisons with
Rust match at the normal cast, upkeep stack, optional choice, and
post-resolution checkpoints. Native adapters run the printed definitions,
supply the chosen answer, and assert that the library IDs stay in order
and that the transformed permanent keeps its battlefield identity. Forge
uses a game timestamp to test that identity. XMage uses a zone-change
counter. The adapters observe a private look and a distinct public reveal
path. Forge issues an empty look callback in the empty-library window.
Both engines produce no reveal decision in that window.
[Comparison](comparison.json) · [Native revisions](../../../../data/reference-engines.json)

Forge also passes `StickerApplyTest#testNameStickerFollowsTransformAndFaceDown`.
XMage passes both `NightSideCMCTest` originals and
`TransformTest#testMoonmistDelver`. Those exercise name stickers,
mana-value-sensitive bounce and destruction, and both directions of
Moonmist's external transform. The Rust windows independently cover
the back-face mana value and the bounce identity boundary. The upstream
inventory also includes deck data, network serialization, and cards
using Delver as a copy, replacement, or watcher subject. The native
inventory and source pins are retained in the raw archive.
[Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz)

## Regression checks

The engine and card suites passed 621 tests, the runner library passed
113, and the selected runner integrations passed 17. The headless
desktop form and replay suites passed 34 tests. Formatting, workspace
Clippy with warnings denied, 29 Python tests, the S02 freeze, and all
846 generated C03 files verified. The existing bounce and Flow State
native comparison now uses the registered Delver in place of its
placeholder and matches its prior projected states.
[Regression logs and provenance](receipt.json)

## Qualification gates

Independent whole-card review still needs to disposition upstream
cross-card interactions, including general external and reverse
transforms, transforming token copies, Sneak, and native-only setup
mechanics such as stickers. Live desktop acceptance, production deck
admission, and A01 full-roster paired matches, sideboarding, and
worker-count and resume equivalence remain open. The frozen C03
prerequisites, historical catalogue hashes, and admission metadata
retain their original evidence.
[A01 acceptance criteria](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

The tests use the blank in-memory AccessKit surface and headless JVMs
with isolated Java homes. Both build paths serialize through the
Git common directory's `magic-ai-serial-build.lock`. The native runner
uses the pinned source clones, the offline Maven cache, and the Maven
toolchain under the main checkout's `.tmp` directory. Set
`DELVER_REFERENCE_DEPS` to use those dependencies from another directory.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

```bash
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/delver.XXXXXX")
mkdir "$run/rust" "$run/replays"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
DELVER_PROJECTIONS="$run/rust" DELVER_RECORDINGS="$run/replays" \
  flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib delver
flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-desktop --features gui-tests \
  --test decision_forms --test replay
tools/delver/run-native.sh forge "$run/forge"
tools/delver/run-native.sh xmage "$run/xmage"
python tools/delver/compare.py fixtures/delver/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python tools/delver/audit.py "$run/identity-a01.json"
```
