# Moonshadow validation

Moonshadow is registered as a black `{B}` 7/7 Elemental with menace. It enters
as a 1/1 with six `-1/-1` counters through the shared entry replacement planner.
The ordinary graveyard trigger removes one counter for each event that puts
one or more permanent cards into its controller's graveyard. The effect uses
the exact battlefield identity that triggered it.
[Frozen C03 owner](../../../../tickets/parallel-implementation/selected/card-a3635b3f-839c-4fe5-83a5-7c70e8630184.md) ·
[Definition](../../../../crates/mtg-cards/src/combat_family.rs) ·
[Identity and rules pins](identity-a01.json)

## Rules and Session coverage

- Menace uses the shared combat legality check. In each seat, the freshly cast
  creature cannot attack on the first turn. On the caster's next turn, the
  defending player cannot commit a single block and can commit two blockers.
- The entry replacement uses the prospective permanent's printed abilities.
  Under Torpor Orb, Moonshadow enters with six counters and later graveyard
  events still trigger. The ability-loss test checks a permanent entering with
  zero counters and a previously entered permanent retaining its counters.
  Mockingbird uses its as-enters decision and receives six counters, menace and
  flying.
- The graveyard check runs after batch destinations, zone identities and
  continuous effects are committed. It uses the card's type in the graveyard,
  the graveyard's owner and the source's current controller. It covers all six
  permanent card types and excludes tokens, transient copies, instants,
  sorceries and moves replaced with exile. One source triggers once per batch.
  Separate sources each trigger and use the ordinary APNAP and trigger-order
  decisions.
- A queued trigger resolves after ability loss or a control change. A queued
  trigger whose source has returned to hand cannot affect the recast creature.
  Shared state-based actions cancel opposing stat counters simultaneously with
  graveyard moves. Tests check the source's counter gate after that event and
  confirm that indestructible does not protect a zero-toughness creature.

The printed card has a single face, a fixed cost, a mandatory untargeted
trigger and no generated objects. The added decisions in these tests belong to
the other spells, copy effects or ordinary combat and stack procedures. The
prepared Session fixtures cast Moonshadow to establish its entry history. The
engine's prepared battlefield setup represents objects already in play.
[Core cases](../../../../crates/mtg-core/src/game/triggers/graveyard_arrival_tests.rs) ·
[Paired Session cases](../../../../crates/mtg-runner/src/session/moonshadow_tests.rs) ·
[Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Pinned native comparisons

Both seat orders match the pinned Forge and XMage engines in all three windows.
The projection records the paid Moonshadow spell, each immediate trigger wave,
remaining counters, power and toughness, menace, graveyard and exile membership,
library sizes, and life. The adapters use the reference engines' native cards,
costs and stack resolution.

| Window | Observed result |
| --- | --- |
| Graveyard origins | Lightning Bolt kills the caster's Grizzly Bears. Stitcher's Supplier mills two lands and an instant in one event. Thoughtseize discards the caster's Delver of Secrets. Each event removes one counter, leaving Moonshadow at 4/4. |
| Simultaneous under Torpor Orb | Two individual deaths grow Moonshadow to 3/3. Pyroclasm kills two of its controller's creatures and one opponent creature in one event. The spell leaves one Moonshadow trigger, which grows it to 4/4. |
| Graveyard replacement | Dauthi Voidwalker exiles the first mill batch. Voidwalker going to the opponent's graveyard also leaves all six counters. The next Supplier mills into the caster's graveyard and queues one trigger. |

XMage's pinned `MoonshadowTest#testTriggerFromAllZones` and
`TorporOrbTest#testMoonshadow` both passed unchanged. The project-authored
windows exercise their rules with registered enablers. The exact original
XMage scripts use Thought Scour, One with Nothing and Mogg Fanatic in places
where these windows use Supplier, Thoughtseize and ordinary destruction. The
Forge census found Moonshadow in two Vintage deck lists. Its related
`GameSimulationTest#testHushbringer` passed unchanged as a suppression control.
Native block declarations, copy decisions and source-bounce responses remain
outside the compared projection. The paired Rust Session cases cover them.
[Shared windows](../../../../fixtures/moonshadow/windows.json) ·
[Reference pins](../../../../data/reference-engines.json) ·
[Comparison](comparison.json) · [Originals and adapter logs](raw.tar.gz)

## Replay and roster

Two Session runs produced ten byte-identical recordings and six byte-identical
projections. All 298 recorded checkpoints have both permitted observations
verified. The tests use normal human actions and one funded bot cast. They
check hidden hands and library identities, wrong-seat submissions, underpaid
and stale casts, invalid discard and copy choices, trigger ordering, and an
illegal block. The headless desktop CLI matches 244 seat perspectives and ten
inspector frames. Both CLI replay readers reject tampered payment, block and
second-seat counter data.
[Validation receipt](receipt.json) · [Recordings and replay logs](raw.tar.gz)

The workspace library run passed 623 tests with eight ignored. The shared
entry, graveyard, damage and discard regressions passed 38 tests. The headless
desktop run passed 11 replay cases and the paired featured-match worker test.
The card and replay suites passed 258 tests, the historical runner suites
passed 27, and the in-memory desktop forms passed 42. Formatting and workspace
Clippy with warnings denied passed.
[Build and test logs](raw.tar.gz)

At base `7616e125`, Moonshadow increases selected registry coverage from 120
to 121 of 745 identities. All 807 frozen copies are main-deck cards, across
202 variants. The roster has 129 of 1,595 definition-complete variants. The
closest three affected variants each lack three definitions. The S02 freeze,
846 generated C03 files, earlier A01 audits and historical source bindings
were verified. The live catalogue guard and the compatibility catalogue were
updated for the requested base.
[Per-variant audit](identity-a01.json) ·
[A01 owner](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

The archive retains the preliminary harness failures. The Forge adapter
needed the pinned color API and double-faced script path. XMage required
Java 8 syntax and an explicit upkeep choice for the original Delver probe.
The final batch fixture uses Child of Night for that death to avoid the upkeep
choice. Neither reference engine required a patch.
The broader Rust run found a second live catalogue count guard. The guard
fix is pinned separately from the runtime used in the comparisons.
[Preliminary and final logs](raw.tar.gz)

## Remaining acceptance

Independent C03 whole-card review and end-user live desktop acceptance remain
open. Production admission and A01 campaigns still need full matches, paired
seats, sideboard decisions, worker-count parity and resumed-trace equivalence.
The evidence is pinned to the requested base. Local `main` advanced to the
Massacre integration while validation ran, so integration must apply the
combined catalogue guard and verify the integrated head.
[C03 acceptance](../../../../tickets/parallel-implementation/selected/card-a3635b3f-839c-4fe5-83a5-7c70e8630184.md) ·
[A01 acceptance](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Run at the implementation commit identified in the receipt.
The native runner prepares disposable pinned Git archives, offline Maven
copies and private Java homes. All builds use the Git-common lock. Session
and CLI checks use private XDG paths with the host display, session bus and
compositor variables cleared. The desktop forms use an in-memory egui surface
and application-local AccessKit input. No host desktop interaction is required.
[Receipt](receipt.json) · [Test focus policy](../../../TEST_FOCUS_POLICY.md) · [Build and test logs](raw.tar.gz)

```bash
run=$(mktemp -d /var/tmp/moonshadow.XXXXXX)
mkdir "$run"/{recordings,rust,config,cache,data,tmp}
mkdir -m 700 "$run/runtime"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export XDG_RUNTIME_DIR="$run/runtime" XDG_CONFIG_HOME="$run/config"
export XDG_CACHE_HOME="$run/cache" XDG_DATA_HOME="$run/data"
export TMPDIR="$run/tmp" CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
MOONSHADOW_RECORDINGS="$run/recordings" MOONSHADOW_PROJECTIONS="$run/rust" \
  flock -x "$lock" cargo test --locked --offline -p mtg-runner --lib moonshadow
flock -x "$lock" cargo test --locked --offline -p mtg-core --lib graveyard_arrival_tests
tools/moonshadow/run-native.sh forge "$run/forge"
tools/moonshadow/run-native.sh xmage "$run/xmage"
python3 tools/delver/compare.py fixtures/moonshadow/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/moonshadow/audit.py "$run/identity-a01.json"
```
