# Submerge validation

Submerge is registered as a blue Instant with mana cost `{4}{U}` and mana
value 5. The definition closes the sole registry gap for two frozen A01
variants, each with one sideboard copy. At this branch's base, adding the
card increases selected definitions from 82 to 83 of 745 and variants with
complete main-deck and sideboard definitions from 16 to 18 of 1,595.
Whole-card review, production deck admission, and campaign qualification
remain open.
[Selected card ticket](../../../../tickets/parallel-implementation/selected/card-99427ebe-c00d-4206-84ca-9764f6e952c6.md) · [A01 identity audit](identity-a01.json)

## Printed clauses

The frozen Oracle object has one face, two ability paragraphs, and no
keyword, deck-limit exception, or generated-object dependency.

- The caster can waive the printed mana cost when they control an Island
  and their opponent controls a Forest. The prompt uses current battlefield
  controllers and land subtypes. Tapped lands and nonbasic lands with the
  applicable subtypes qualify. It is an instant, so the ordinary priority
  and cast-origin rules apply on either turn. The waiver substitutes zero
  for the base mana cost. Any cost modifiers still apply, and the chosen
  total locks before mana abilities can change the board.
- The caster chooses one creature on either side. At resolution the shared
  targeting code checks the announced creature again. The shared zone
  router allocates a new object and inserts it at the front of the owner's
  library. When a moved token ceases to exist, its temporary library entry
  is removed as part of the same state-based-action processing.

The receipt binds both exact paragraph hashes and the frozen Oracle
object. The relevant rules include CR 111.7, 115.1a, 117.1a, 118.9a–d,
202.3, 205.3i, 304.1, 400.3, 400.7, 601.2b–c, 601.2f–h, 608.2b, and 704.5d.
[Pinned Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Scenario coverage

The pinned Forge and XMage source definitions both use the printed clauses.
The authored cases use native casting and targeting, with a read-only
probe of alternative eligibility at announcement. All 32 comparisons
agree on the included checkpoints. Each engine passed the eight windows
in both caster seats, with zero failures or skips. The native test
inventories found no direct references to Submerge at either pin.
[Shared fixture](../../../../fixtures/submerge/windows.json) · [Comparison](comparison.json)

The Rust Session measures library sizes at the resolution checkpoint
and verifies the top cards through both players' next draw steps. The
native adapters read the corresponding top cards at the resolution
checkpoint.

| Window | Outcome |
| --- | --- |
| Ordinary | The caster pays five mana and the opponent's creature goes above the previously top card. |
| Ordinary with optional waiver | Both costs are offered. The caster chooses and pays the ordinary cost. |
| Off-turn dual lands | Volcanic Island and Taiga permit the waiver on the opponent's turn. The caster's own creature goes to their library. |
| Missing Island, missing Forest, or reversed controllers | The waiver is unavailable and the fixture lacks mana for the printed cost. |
| Target dies in response | The opponent's Lightning Bolt kills the creature. Submerge leaves the stack with the other creature and both library tops intact. |
| Creature owned by the other player | Invoke the Winds transfers control. Submerge puts the creature on its owner's library. |

The Session checks staged funding, stale revisions, wrong actors, a
nonbattlefield target, and incomplete allocations. Rejected actions
preserve both observations and the canonical state. The recordings check
public and private views at every decision with an empty random tape.
The replay verifier rejects a changed cost choice. The paired Rust-only
windows cover a tax funded by sacrificing the qualifying Island and a
bot using the waiver with a tapped Island to move a token that then
ceases to exist. The desktop tests select the target and waive the cost
in both pooled and staged forms through in-memory AccessKit input.
[Session tests](../../../../crates/mtg-runner/src/session/submerge_tests.rs) · [Desktop form test](../../../../crates/mtg-desktop/tests/decision_forms.rs)

## Verification

The Rust regression runs passed 614 core, card, policy, and replay tests,
61 counter and Session tests, 18 desktop decision-form tests, and nine
enabled desktop worker regressions.
Formatting and workspace Clippy with warnings denied passed. The C03
generator reproduced all 846 files and its 13 tests passed. The frozen
S02 outputs verified and all four registry index tests passed.

Two focused Rust runs produced byte-identical projections for all 16
shared windows and byte-identical recordings for all 20 Session runs.
The receipt binds the source commits, inputs, toolchains, and compiled
tests. The raw archive contains both replay runs, native projections,
and build logs.
[Receipt](receipt.json) · [Raw evidence](raw.tar.gz)

The first Rust compile needed two test fixture imports. The first Session
run then tried to open a funding prompt for the zero-cost cast, which the
ordinary flow submits directly. The native harnesses needed a Forge list
API compatible with its pinned Java release and the correct arguments to
the XMage board observer. Forge preserves the hand card's timestamp as
it creates the stack object, so the adapter checks its stack membership
and hand departure. The final creature movement still checks timestamps.
Both historical A01 audit files were copied into the isolated worktree
for C03's link check and matched the originals byte for byte. The initial
failures are in the evidence archive.

Cargo and both native builds used the Git-common serial build lock.
Test processes ran with display and session endpoints unset. The native
adapters used isolated JVM homes, and desktop interaction stayed
inside the application-local harness.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

## Reproduce

Run from a clean checkout with the pinned reference clones, the offline
Maven cache, and the Maven toolchain in the project root's `.tmp`.
Set `SUBMERGE_REFERENCE_DEPS` for another dependency directory.

```bash
run=$(mktemp -d /tmp/submerge-validation.XXXXXX)
mkdir "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
export CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
SUBMERGE_PROJECTIONS="$run/rust" SUBMERGE_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib submerge
flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-desktop --features gui-tests --test decision_forms
tools/submerge/run-native.sh forge "$run/forge"
tools/submerge/run-native.sh xmage "$run/xmage"
python3 tools/submerge/compare.py fixtures/submerge/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
```
