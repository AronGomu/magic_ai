# Flusterstorm

Flusterstorm completes the registry for two frozen Izzet Delver variants at
base `189766bb`. Their sideboards contain one and two copies, respectively.
Across 1,595 frozen variants, registry completeness rises from 110 to 112.
The selected definition count rises from 101 to 102 of 745.
[Oracle identity and roster audit](identity-a01.json) ·
[C03 card ticket](../../../../tickets/parallel-implementation/selected/card-86bf58f2-7f25-4e10-b797-25e0e8e67769.md)

## Implementation

The registered blue instant costs `{U}` and targets an instant or sorcery on
the stack. The same predicate applies when announcing the original, choosing a
new target for a copy, and checking the target at resolution. Each resolving
spell offers its target's controller a separate optional `{1}` payment through
the shared mana funding and counter operations.
[Registry](../../../../crates/mtg-cards/src/interaction_family.rs) ·
[Target and tax resolution](../../../../crates/mtg-core/src/game.rs)

Storm queues an untargeted ability through the existing spell-cast event. It
captures both seats' prior casts that turn and the spell's announcement. The
trigger uses the original spell while it is on the stack and its captured
announcement after it leaves. Each copy can keep the original target or choose
its own legal target. Stack copies retain the announced cost choices, leave the
cast counts unchanged, and cease to exist after leaving the stack. Players can
counter the Storm ability separately.
[Cast event](../../../../crates/mtg-core/src/game/triggers.rs) ·
[Copy resolution](../../../../crates/mtg-core/src/game/resolution.rs) ·
[Pinned Comprehensive Rules, especially 113.7a, 608.2h, 702.40, 704.5e and 707.10](../../../../data/rules/MagicCompRules-20261106.txt) ·
[Wizards' Flusterstorm rulings](https://magic.wizards.com/en/news/feature/modern-horizons-release-notes-2019-05-31)

## Pinned comparison

All 20 paired native projections match Rust at the Forge and XMage pins. The
projections record the cast's target, mana paid and Storm ability count, whether
the original is still on the stack at the copy checkpoint, the copies' stack
order and targets, the payer and decision for each tax, and both players' final
life and graveyards.

| Window | Result |
| --- | --- |
| Both taxes paid | Both `{1}` payments take place and Lightning Bolt deals damage. |
| Copy paid, original declined | The copy leaves Bolt on the stack. The original counters it. |
| Independent retargeting | The copies target Lightning Bolt and Daze independently. Each spell's controller gets its own tax decision. Both spells are countered. |
| Original countered | Counterspell removes Flusterstorm. The pending ability still makes the one copy, using the count from before Counterspell was cast. |
| Trigger countered | Stifle stops Storm. Flusterstorm stays on the stack and offers its own tax decision. |

[Paired inputs](../../../../fixtures/flusterstorm/windows.json) ·
[Projection comparison](comparison.json) ·
[Reference pins](../../../../data/reference-engines.json)

XMage's unchanged `FlusterstormTest` and all nine `StormTest` methods passed.
The Rust translation of `testThatFlusterstormGoesToGraveyard` checks both seats
against the original Spark Spray setup. Its test-only companion implements the
cast effect used in the test. The nine adjacent XMage methods cover general
Storm behavior and have separate setups. The Forge source inventory found card
mentions in AI deck fixtures, and the authored Forge adapter exercises the
printed card in native play.
[Validation receipt](receipt.json) · [Raw logs, projections and replays](raw.tar.gz)

## Session and replay checks

The Session tests verify both seats, mandatory copy placement with optional
retargeting, stale and wrong-seat rejection, and atomic rejection of illegal
targets and unfunded payments. A later cast counts a resolved artifact and live
spells, including the earlier Flusterstorm. Land play, mana, an activated
ability and earlier stack copies leave the count alone. A later Flusterstorm
can target a spell copy. The generalist can submit a keep-target choice through
the same copy prompt. The staged tax preview leaves the snapshot intact, and
funded submission taps the payer's chosen land and spends the mana.
[Session tests](../../../../crates/mtg-runner/src/session/flusterstorm_tests.rs)

Two headless runs reproduced all ten projections and 14 recordings across 210
checkpoints byte-for-byte. The rules CLI verified the 12 recordings using the
standard registry. The two Spark Spray recordings verified with the companion
catalogue in the Session tests.

The shared stack, copy, cast-watcher, staged-payment and decision regressions
passed, along with 29 in-memory desktop form tests, Clippy with warnings denied,
and formatting. The frozen pool, 846 generated C03 files, A01 dependency block,
94 archived runtime inputs and 35 Python checks passed verification. The
non-desktop workspace sweep completed 850 tests before it was stopped during a
long featured-modal match test. The separate M02 full-match replay was also
stopped while in progress.
[Validation receipt](receipt.json) · [Raw logs and recordings](raw.tar.gz)

## Scope

The implementation covers one printed instance of Storm on a targeted spell in
turn-tracked play. Additional or granted instances and untargeted Storm spells
need separate definition support. Whole-card review, live desktop acceptance,
production deck admission, and A01 full-roster matches, sideboarding, worker
parity and resume equivalence remain pending.
[A01 acceptance](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Cargo and Maven use the Git-common build lock. The tests use no host display
or input. Maven uses fresh archived copies from the pinned engines and offline
dependencies in the primary checkout's `.tmp`, or `FLUSTERSTORM_REFERENCE_DEPS`
when set. The desktop regression uses an in-memory AccessKit harness.
[Focus policy](../../../TEST_FOCUS_POLICY.md) ·
[Native runner](../../../../tools/flusterstorm/run-native.sh)

```bash
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/flusterstorm.XXXXXX")
mkdir "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
FLUSTERSTORM_PROJECTIONS="$run/rust" FLUSTERSTORM_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib flusterstorm
tools/flusterstorm/run-native.sh forge "$run/forge"
tools/flusterstorm/run-native.sh xmage "$run/xmage"
python3 tools/delver/compare.py fixtures/flusterstorm/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/flusterstorm/audit.py "$run/identity-a01.json"
```
