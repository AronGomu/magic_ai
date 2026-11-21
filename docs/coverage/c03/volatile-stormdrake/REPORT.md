# Volatile Stormdrake validation

Volatile Stormdrake is registered as a blue 3/2 Creature — Drake with mana
cost `{1}{U}`, mana value 2, flying, and hexproof from opposing activated
and triggered abilities. It closes the sole definition gap for the Izzet
Delver variant ending in `e20a`, which registers one sideboard copy. At
base `0055c589`, this change increases selected definitions from 85 to 86
of 745 and variants with complete main and sideboard definitions from 20
to 21 of 1,595. The source audit counts registry membership. Independent
whole-card review, the native discrepancy below, production deck
admission, and A01 campaign qualification remain open.
[Selected card ticket](../../../../tickets/parallel-implementation/selected/card-08d64b16-9221-4532-890c-d5cdbf181e28.md) · [Exact Oracle and A01 identity audit](identity-a01.json)

## Printed clauses

- Flying uses the shared blocker rules. Hexproof checks the controller of
  the activated or triggered ability against Stormdrake's current
  controller during target selection and again on resolution. Either
  player's spells can target it. Its controller can still target it
  with their own abilities. CR 702.9, 702.11, 602.2, 603.3d, and 608.2b.
- The mandatory entry trigger requires one creature controlled by an
  opponent of the trigger's controller. When the game has no legal
  target, it removes the waiting trigger. The trigger rechecks that
  target on resolution. Exchange requires both battlefield identities
  and different current controllers. It preserves each permanent's
  owner, zone identity, and attachments. CR 603.6a, 400.7, 608.2b, and
  701.12a–b.
- After a successful exchange, the trigger's controller gets four public
  energy counters and may pay the acquired creature's current mana
  value in energy. The pending choice holds resolution open with no
  priority window. The player can acknowledge or decline a zero
  payment. Declining or lacking sufficient energy sacrifices the
  acquired permanent through the shared zone router. CR 107.14,
  117.2e, 118.3, 118.5, 118.12a, 122.1, 202.3, and 701.21a.

The frozen identity has one face and two ability paragraphs. The
card has no deck-limit exception or generated-object dependency.
[Comprehensive Rules pin](../../../../data/rules/MagicCompRules-20261106.txt) · [Frozen paragraph IDs and Oracle object hash](identity-a01.json)

## Paired-seat scenarios

| Window | Result in Rust |
| --- | --- |
| Pay two | The original trigger controller receives four energy, pays two, and keeps the same Grizzly Bears object. |
| Decline two | The Bears go to their owner's graveyard, and four energy remains. |
| Insufficient | Craw Wurm costs six energy. It is sacrificed without a payment prompt, and four energy remains. |
| Pay zero and decline zero | Both choices are available for Ornithopter. Paying keeps it. Declining sacrifices it. Both leave four energy. |
| Source or target dies | Lightning Bolt can legally target Stormdrake. The departed object prevents exchange or makes the target illegal. The surviving creature retains its controller. |
| Same controller | The opponent takes Stormdrake in response. The target is still legal, and the same-controller exchange does nothing. |
| Controller invalidates target | The caster takes the Bears in response. The trigger's target becomes illegal. |
| Stifle, no target, opposing Stormdrake, and Torpor Orb | Stifle counters the trigger. Without legal targets or under Torpor Orb, the ability never goes on the stack. |
| Sacrifice with Rest in Peace | The Bears go to exile on decline, retaining the owner and receiving a new zone identity. |

Rust tests stage casting payment, reject illegal targets and payments
transactionally, and verify the two permitted observations at each
replay checkpoint. Both seats can spend previously banked energy after
turn changes, including a deterministic bot choice. The acquired
Stormdrake can attack on its controller's following turn and evade
ground blockers. A targeted loyalty ability can choose a Drake its
controller controls, and loses that target if the opponent takes the
Drake during the response window. The Ray of Command test definition
models its immediate control change and untap. The comparison ends in
the same main phase, before its end-step instructions.
[Shared fixture](../../../../fixtures/volatile-stormdrake/windows.json) · [Session tests](../../../../crates/mtg-runner/src/session/volatile_stormdrake_tests.rs) · [Desktop decision forms](../../../../crates/mtg-desktop/tests/decision_forms.rs)

## Pinned native comparison

Forge passed 28 authored cases. XMage passed 28 authored cases and all
three unmodified upstream tests. The reviewed Forge test inventory
contains no direct Stormdrake case. The three XMage originals exercise
Ravenous Chupacabra's triggered target, Alluring Siren's activated
target, and Murder's spell target. The corresponding Rust checks
exercise the same source classes using the opposing Drake entry
trigger, the loyalty activation, and Lightning Bolt.
[Reference pins](../../../../data/reference-engines.json) · [Original-test receipts and source hashes](receipt.json)

The included casting, target, response, payment, and final-state
checkpoints match in 52 of 56 Rust-to-native comparisons. The remaining
four are the same-controller exchange in both seats and both reference
engines.

After Ray of Command resolves in this case, the opponent controls both
creatures and the original caster still controls the trigger. CR
701.12b makes the attempted exchange do nothing. Rust leaves both
creatures on the battlefield and offers no payment. Both native pins
award four energy and offer payment anyway. After declining, Forge
moves the opponent's Grizzly Bears to the graveyard and XMage leaves
them on the battlefield. The Forge exchange implementation marks both
cards as exchanged without testing for equal controllers. XMage's
exchange implementation discards the effect for equal controllers, and
Stormdrake's ability continues into its energy grant. The readings of
these pinned sources and the observed differences are bounded to this
window. The R01 discrepancy remains open.
[Checkpoint comparison](comparison.json) · [R01 acceptance criteria](../../../../tickets/parallel-implementation/r01-resolve-retained-cross-engine-rule-disagreements.md)

## Verification and reproduction

The headless regressions passed 614 core, card, policy, and replay
tests, 79 runner library tests, 20 control, copy, or replacement
regressions, and 28 enabled desktop checks. Two focused runs produced
byte-identical projections for the 28 shared cases and byte-identical
recordings for all 32 Session replays. S02 verified the frozen scope,
the C03 generator reproduced all 846 files, and the 13 C03 and four
coverage-index tests passed. Formatting and workspace Clippy with
warnings denied passed. The historical P02B registry bytes and the
A01 generated dependency block also verified.

All Cargo and Maven builds use the Git-common `magic-ai-serial-build.lock`.
The commands unset host display and session endpoints. The JVMs use
headless mode and isolated homes. The desktop tests render in memory
and submit both pay and sacrifice through application-local AccessKit
input. The raw evidence retains the first Rust compilation error and
the first native attempts, the stale registry count assertion, and
the first lint run. Forge's first adapter read a dynamic cost as
a numeric literal and XMage's used a local declaration unsupported by
its pinned test compiler. The second native attempts use the original
card definitions and produce every projection.
[Test focus policy](../../../TEST_FOCUS_POLICY.md) · [Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz)

From the checkout, use the pinned reference clones, Maven cache, and
toolchain under the primary project's `.tmp` directory. Set
`STORMDRAKE_REFERENCE_DEPS` for another dependency directory.

```sh
run=$(mktemp -d /tmp/stormdrake-validation.XXXXXX)
mkdir "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
export CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
STORMDRAKE_PROJECTIONS="$run/rust" STORMDRAKE_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib volatile_stormdrake
flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-desktop --features gui-tests --test decision_forms
tools/volatile-stormdrake/run-native.sh forge "$run/forge"
tools/volatile-stormdrake/run-native.sh xmage "$run/xmage"
python3 tools/volatile-stormdrake/compare.py fixtures/volatile-stormdrake/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
```

The comparator writes the full report and returns status 1 while the
same-controller differences exist.
