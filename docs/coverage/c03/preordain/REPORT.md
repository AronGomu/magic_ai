# Preordain implementation and validation

Preordain is registered in the blue selection family as an untargeted blue
sorcery with cost `{U}` and mana value 1. Its frozen Oracle identity is
`ac641490-ca14-48d7-8cc4-b69ce984befa`. The source audit at base `3f57a9f3`
moves from 92 to 93 of 745 selected definitions. Preordain occurs in 54
frozen main decks. Seventeen of those variants now lack one definition.
There are still 42 of 1,595 variants with every main-deck and sideboard
definition present.
[Frozen C03 ticket](../../../../tickets/parallel-implementation/selected/card-ac641490-ca14-48d7-8cc4-b69ce984befa.md) · [Identity and roster audit](identity-a01.json)

## Cast, scry, and draw

The ordinary spell cast and funding path enforces the printed blue cost,
sorcery timing, and an empty stack. A counter can stop the spell before
either instruction runs. The resolving spell gives its controller a
private look at up to two cards. The choice assigns every looked-at
object to exactly one ordered destination. Each list is in draw order.
Reordering preserves library object IDs. A successful choice advances
straight to the standard draw handler, with ordinary draw replacement
and the loss check for attempting to draw from an empty library.

The single printed ability uses the normal spell object and its printed
mana cost. The relevant pinned rules include CR 107.4a, 117.1a, 121.1,
307.1, 400.7, 608.2c, 609.3, 701.22a, and 704.5b.
[Card family](../../../../crates/mtg-cards/src/cantrip_family.rs) · [Resolution](../../../../crates/mtg-core/src/game/resolution.rs) · [Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Session, bot, desktop form, and replay

Both caster seats exercise all six two-card partitions and orders, both
one-card choices, and an empty library. Session rejects incorrect
payments, stale revisions, wrong actors, omitted or repeated cards,
and IDs outside the look window without changing either frame or the
game snapshot. The looked-at card names, remaining library order, and
drawn card stay private. The redirected draw case uses two identically
named cards and verifies the exact post-scry IDs in the caster's library.

The bot funds the cast and makes its scry choice through Session. It
uses the existing cantrip ranking, preferring land during development.
When the look covers the entire library it keeps the best known card
on top. The headless desktop harness submits the cast and all six
two-card choices in both seats, including rearranging each destination.

Two Rust runs produced 18 byte-identical projections and 28
byte-identical recordings. Each recording is deserialized, verified,
and re-executed with both permitted observations. The desktop replay
test checks that only the caster's ordinary replay view shows the
prompt and decision. Explicit inspection gives access to the full
checkpoint separately.
[Session cases](../../../../crates/mtg-runner/src/session/preordain_tests.rs) · [Desktop forms](../../../../crates/mtg-desktop/tests/decision_forms.rs) · [Replay privacy](../../../../crates/mtg-desktop/tests/replay.rs)

## Pinned native comparisons

Forge and XMage each passed all 18 authored windows. The adapters use the
unmodified printed spell and supply only the scripted player choices.
All 34 non-cleanup comparisons match exactly. In the two empty-library
windows XMage sees a failed draw, an empty stack, and Preordain in the
caster's graveyard before the loss. The opponent wins in all three
engines. XMage then clears the eliminated player's graveyard, while the
Rust and Forge final snapshots retain the resolved spell there. The
comparison retains both terminal outputs and the pre-loss checkpoint.
[Shared windows](../../../../fixtures/preordain/windows.json) · [Native comparison](comparison.json) · [Reference revisions](../../../../data/reference-engines.json)

The six original XMage Preordain cases passed, covering the two top
orders, the two split choices, and the two bottom orders. Its seventh
`ScryTest` case covers zero-card scry with Graven Lore and Matoya. That
case remains native evidence for the shared event rule. Forge's original
cantrip classifier and its #4299 timing case under Teferi, Time Raveler
also passed. Other Forge hits use Preordain as deck data.

## Regression verification

The branch passed 620 core, card, policy, and replay tests, 107 runner
library tests, 36 runner integration tests, 22 headless desktop form tests,
and the desktop replay privacy test. Workspace Clippy with the GUI test
feature and warnings denied passed. The live registry has 136 runtime
entries. The frozen P02B hash assertions use the shared historical
projection and still match.

The S02 freeze and all 846 generated C03 files verified. The 29 Python
tests passed. The A01 generated section and existing frozen files match
the base bytes. The first C03 verification reported missing ignored
historical gap audits in the worktree. Copying the original bytes from
the main checkout resolved the links. The archive retains that attempt,
the initial Rust test errors, and the successful reruns.
[Validation receipt](receipt.json) · [Raw logs, projections, and recordings](raw.tar.gz)

## Scope

The card and its shared decision path still require independent
whole-card review on integrated source. General scry event consumers,
amount-changing scry effects, and simultaneous multi-player scry remain
shared mechanics work. The comparisons cover the scry decision and
resolution state. Public count announcements in native logs are outside
the projection. Production deck admission, live desktop acceptance,
and A01 campaign qualification remain open.

## Reproduce

Use the pinned native clones, offline Maven cache, and Maven toolchain
under the main checkout's `.tmp`. Set `PREORDAIN_REFERENCE_DEPS` if
those dependencies are stored elsewhere. The desktop form harness uses
local AccessKit events in memory. The native adapters use AWT headless
mode and separate Java homes.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

```bash
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/preordain.XXXXXX")
mkdir "$run/rust" "$run/replays"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
PREORDAIN_PROJECTIONS="$run/rust" PREORDAIN_RECORDINGS="$run/replays" \
  flock -x "$lock" cargo test --locked --offline -p mtg-runner --lib preordain
flock -x "$lock" cargo test --locked --offline -p mtg-desktop --features gui-tests --test decision_forms
flock -x "$lock" cargo test --locked --offline -p mtg-desktop --test replay hidden_resolution_choices_require_the_actor_or_explicit_inspection
tools/preordain/run-native.sh forge "$run/forge"
tools/preordain/run-native.sh xmage "$run/xmage"
python tools/preordain/compare.py fixtures/preordain/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
```
