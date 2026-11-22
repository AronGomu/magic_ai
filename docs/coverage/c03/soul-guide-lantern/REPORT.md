# Soul-Guide Lantern validation

Soul-Guide Lantern is registered as a colorless artifact with mana cost
`{1}` and mana value one. The implementation follows the three printed
paragraphs of frozen Oracle identity `1b5e6560-ff2e-4475-96cb-63f64c8a86db`.
The frozen row contains one face, zero keywords, and zero related objects.
[Oracle object and rule bindings](identity-a01.json) ·
[Definition](../../../../crates/mtg-cards/src/soul_guide_lantern_family.rs)

The entry ability requires one card from either graveyard. The shared
trigger pipeline offers the choice when it puts the ability on the stack,
drops it if there are no legal targets, and rechecks the chosen identity
at resolution. The two activated abilities use the same tap and sacrifice
transaction. The free ability exiles the current contents of the ability
controller's opponent's graveyard in one batch. The paid ability uses one
generic mana and the shared draw path. Both activations are untargeted,
use priority timing, and remain on the stack after the sacrifice. Zone
changes preserve ownership and renew each moved object's identity.
[Shared entry detection](../../../../crates/mtg-core/src/game/entries.rs) ·
[Shared costs](../../../../crates/mtg-core/src/game/sacrifice.rs) ·
[Pinned Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Pinned comparisons

All 16 seat-specific runs matched Rust, Forge, and XMage at the cast,
entry announcement, entry resolution, activation, response, and final
checkpoints. The projections include legal and chosen targets, costs,
stack size, graveyard and exile contents, and hand and library sizes.
The native adapters observed the actual tap event and asserted that the
sacrifice and exile moves created fresh zone identities. Forge retains
its internal timestamp on the hand-to-stack move, which the adapter
checks through the two zones.
[Authored windows](../../../../fixtures/soul-guide-lantern/windows.json) ·
[Comparison and trace hashes](comparison.json) ·
[Native revisions and logs](raw.tar.gz)

| Window | Result |
| --- | --- |
| Own entry, draw | The trigger exiles its controller's Ponder. Paying the second ability draws one card and leaves both graveyards intact after paying costs. |
| Opposing entry, sweep | The trigger exiles an opposing Lightning Bolt. The activation exiles the remaining opposing land and artifact together. |
| Empty graveyards | There is no entry target. The free activation remains legal and moves zero cards on resolution. |
| Sacrifice replaced | Opposing Leyline of the Void exiles Lantern as a cost. The paid ability still draws. |
| Draw countered | Stifle counters the paid ability. The mana and sacrifice remain paid. |
| Graveyard updated | Lightning Bolt resolves in response to the free ability. The graveyard sweep includes that Bolt and the preexisting card. |
| Entry target invalidated | Ghost Vacuum exiles the chosen card in response. The entry trigger leaves that new object unchanged. |
| Entry suppressed | Doorkeeper Thrull suppresses the entry trigger. The free activation still exiles the opposing graveyard. |

The pinned Forge search found two deck strings in
`FlatMonteCarloVintageMetaTest`. The surrounding test checks AI deck
classification and has no Lantern rules assertion. The pinned XMage search
found no Lantern reference in its test tree. The authored comparisons
exercise each clause directly.
[Original inventory and source hashes](raw.tar.gz)

## Session, replay, and desktop

The Session tests reject a missing target, a player or non-graveyard
object as the entry target, a stale revision, the wrong seat, an unknown
ability, an invalid sacrifice, insufficient mana, duplicate funding
sources, and excess payment. Those rejections leave the game and both
views unchanged. The two public views agree on the stack and moved
objects and hide the other hand and library contents. The bot prefers an
opposing graveyard card, uses the free sweep when it has a hit, and
funds the draw on the opponent's turn when useful. Rust also checks
that Null Rod blocks both activations, that drawing in response leaves
the entry trigger pending, and that a stolen Lantern goes to its owner's
graveyard before the opponent-graveyard sweep can exile it.
[Session tests](../../../../crates/mtg-runner/src/session/soul_guide_lantern_tests.rs)

Two runs produced identical bytes for 28 rules recordings and 16 Rust
projections. Both replay CLIs verified the recordings and rejected edits
to the activation choice, mana payment, and mandatory target. The
desktop replay CLI checked 320 seat-specific views and kept the other
seat's decision actions private. The
desktop form selects between identically named cards in different
graveyards, submits the free activation, and announces the paid
activation through the shared payment query in both seats. The desktop
tests use in-memory egui and application-local AccessKit events. Native
tests use headless JVMs with isolated source and dependency copies.
Cargo and Maven share the exclusive Git-common
`magic-ai-serial-build.lock`.
[Desktop forms](../../../../crates/mtg-desktop/tests/decision_forms.rs) ·
[Focus policy](../../../TEST_FOCUS_POLICY.md) · [Receipt](receipt.json)

## Frozen roster impact

| Registration | Selected definitions out of 745 | Definition-complete variants out of 1,595 |
| --- | ---: | ---: |
| Base `13046579` | 116 | 127 |
| With Lantern | 117 | 127 |
| With Blood Moon | 117 | 127 |
| With both | 118 | 128 |

Lantern occurs in 77 variants, with 47 main-deck copies and 33 sideboard
copies across those variants. Izzet Delver variant
`8c5e3cb1c44bd391da300bb8ce6e476d27f0b7263b566ef2a8b98d071416d734`
contains two Lanterns and one Blood Moon in its sideboard. Its exact
development preflight reports Blood Moon as the remaining missing
definition in this checkout. The combined count comes from the frozen
variant audit. The frozen play-admission field remains false.
[Identity and roster audit](identity-a01.json) ·
[Exact frozen development fixture and preflight](raw.tar.gz)

The S02 freeze, 846 generated C03 files, accepted P02B catalogue
digests, and 94 historical source bindings verified. The two earlier
A01 gap-audit files retained their hashes.
[Validation receipt](receipt.json)

Independent C03 adjudication and live worker-to-desktop acceptance
remain open. The authored matrix leaves copied abilities, overlapping
interactive replacements, and broader draw restrictions outside its
comparison scope. A01 still requires production admission, representative
full games and sideboarding, worker-count parity, and campaign resume.
[C03 ticket](../../../../tickets/parallel-implementation/selected/card-1b5e6560-ff2e-4475-96cb-63f64c8a86db.md) ·
[A01 gate](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduction

Use the desktop follow-up commit in the receipt. The native runner reads
the pinned repositories, Maven, and its offline dependencies from the
primary checkout's `.tmp` directory by default. The historical checks
read the primary checkout's retained artifacts and reference trees via
worktree-local links. The raw evidence includes the intermediate harness
failures and corrected reruns.
[Native runner](../../../../tools/soul-guide-lantern/run-native.sh) ·
[Reference pins](../../../../data/reference-engines.json) · [Raw evidence](raw.tar.gz)

```bash
run=$(mktemp -d /tmp/lantern.XXXXXX)
mkdir "$run"/{recordings,projection,runtime,config,cache,data,tmp}
chmod 700 "$run/runtime"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export CARGO_TARGET_DIR="$PWD/target" TMPDIR="$run/tmp"
export XDG_RUNTIME_DIR="$run/runtime" XDG_CONFIG_HOME="$run/config"
export XDG_CACHE_HOME="$run/cache" XDG_DATA_HOME="$run/data"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
LANTERN_RECORDINGS="$run/recordings" LANTERN_PROJECTIONS="$run/projection" \
  flock -x "$lock" cargo test --locked --offline -p mtg-runner --lib soul_guide_lantern
flock -x "$lock" cargo test --locked --offline -p mtg-desktop --features gui-tests --test decision_forms
flock -x "$lock" cargo build --locked --offline -p mtg-runner -p mtg-desktop --bins
LANTERN_NATIVE_SCRATCH="$run" tools/soul-guide-lantern/run-native.sh forge "$run/forge"
LANTERN_NATIVE_SCRATCH="$run" tools/soul-guide-lantern/run-native.sh xmage "$run/xmage"
python3 tools/soul-guide-lantern/compare.py fixtures/soul-guide-lantern/windows.json \
  "$run/projection" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
python3 tools/soul-guide-lantern/verify-replays.py "$run/recordings" "$CARGO_TARGET_DIR/debug" "$run/cli"
PYTHONPATH=tools python3 tools/soul-guide-lantern/audit.py "$run/identity-a01.json"
```
