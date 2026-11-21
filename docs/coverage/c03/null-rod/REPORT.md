# Null Rod implementation and validation

Null Rod adds the 97th of 745 selected Oracle identities. Its definition
closes the sole registry gap in nine frozen variants at `159fcc54`, bringing
the number with every main-deck and sideboard definition from 81 to 90 of
1,595. Each newly complete variant has one sideboard copy. The frozen
admission data still disallows production play for all nine.
[Frozen identity and variant audit](identity-a01.json)

## Card and rules

Null Rod is a colorless artifact for `{2}` with Oracle identity
`2f83ca86-e23d-40f7-8085-6928d8cfef9b`. Its one clause reads “Activated
abilities of artifacts can't be activated.” The source applies while its
printed static ability is active on the battlefield, including when tapped.
Both players' activation checks use the source permanent's current artifact
type. The same mana check supplies priority and funding prompts and verifies
each staged activation before its costs. Nonmana activation checks apply the
prohibition before payment or stacking. The rules used here are CR 101.2,
109.2, 113.6, 113.7a, 601.2g–h, 602.5, 605.3, 611.3b, and 734.1.
[Frozen card](../../../../tickets/parallel-implementation/selected/card-2f83ca86-e23d-40f7-8085-6928d8cfef9b.md) ·
[Definition](../../../../crates/mtg-cards/src/interaction_family.rs) ·
[Activation legality](../../../../crates/mtg-core/src/game/prohibitions.rs) ·
[Pinned Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Session and replay

Each native window runs in both Session seat orders.

| Window | Checked behavior |
| --- | --- |
| Cast and departure | Stage the two-mana cast. Lotus Petal and Tormod's Crypt remain available while Rod is in hand and on the stack. On the battlefield, Rod blocks both artifacts for both players while basic land mana stays available. Disenchant removes Rod. The controlled bot activates Crypt and the human action funds Lightning Bolt with Petal. Their costs and effects resolve. |
| Current artifact type | Mycosynth Lattice can be cast while Rod applies. As Lattice adds the artifact type, Island's intrinsic mana and both Wasteland activations become unavailable. The lands retain their land type and printed abilities. The bot passes in the resulting window. |

The Session tests reject blocked direct and staged actions, plus stale and
wrong-seat submissions. The staged Disenchant attempt supplies a valid Plains
activation before a prohibited Petal activation. The rejected preview and
submission preserve the complete state and both observations, including mana,
tap and sacrifice costs, stack and revision. Re-execution rejects inserted
illegal actions at the recorded checkpoints. Both observers see the same public
objects and stack and see only their own hidden hand. Two runs reproduce all
four projections and six recordings byte-for-byte across 58 checkpoints.

Additional paired Session checks reject staged equip while Cori-Steel Cutter
still creates and attaches to a Monk through its cast trigger. A core test
changes an artifact source's current type, exercises two tapped Rods, removes
and restores a Rod's ability, and resolves a preexisting activation under the
restored prohibition. The prepared Rust Lattice definition models its
battlefield type clause. The other printed Lattice clauses do not affect the
generic-only cast or the subsequent activation checks.
[Prepared inputs](../../../../fixtures/null-rod/windows.json) ·
[Session verification](../../../../crates/mtg-runner/src/session/null_rod_tests.rs) ·
[Core verification](../../../../crates/mtg-core/src/game/prohibitions/tests.rs)

## Pinned native comparison

All eight comparisons with pinned Forge and XMage match the Rust projections.
The shared checkpoints cover the Rod cast and battlefield transition, legal
mana and nonmana activations, current battlefield types, and restored
activation outcomes.
Each engine checks its own zone representation. Forge rejects a prohibited
Crypt transaction before costs and excludes Petal from affordable Bolt payment.
XMage checks its playable-ability list and available mana and executes the
restored activations in the beginning of combat step after Disenchant.
[Comparison](comparison.json) ·
[Forge adapter](../../../../tools/null-rod/forge/MagicAiNullRodTest.java) ·
[XMage adapter](../../../../tools/null-rod/xmage/MagicAiNullRodTest.java)

XMage's pinned test source contains no original cases naming Null Rod. The
Forge references are deck entries and an AI deck-filter assertion in
`FlatMonteCarloVintageMetaTest`. The authored adapters exercise activation
legality.

## Verification

The core, cards, policy, replay and runner library suites passed. The
optional workspace sweep recorded 804 passes before it was stopped during
the broader runner integrations. Both dedicated Flute cases and all 36
in-memory desktop form and replay tests passed. Formatting, Clippy with
warnings denied, 35 Python tests, the frozen pool, and all 846 generated
C03 files verified. The generated A01 block matches the base bytes.

The receipt and archive pin the implementation, Oracle and rules, native
revisions, adapter source and class hashes, comparisons, raw test outputs and
earlier harness failures. Tests used engine calls, headless JVMs and a blank
in-memory desktop harness with application-local inputs. Processes ran with the
host display and session sockets unset. Builds took the exclusive
Git-common `magic-ai-serial-build.lock`.
[Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz) ·
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

Independent whole-card review, live desktop acceptance, production deck
admission, and A01 full-roster match, sideboarding, worker parity, and resume
checks remain open.
[A01 acceptance criteria](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Run from the repository root on the branch containing this report. The receipt
records the tested runtime and adapter commits. The native runner uses the
pinned sources, offline Maven cache, and toolchain under the primary checkout's
`.tmp` directory. Set `NULL_ROD_REFERENCE_DEPS` to point to another copy of
those dependencies.

```bash
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/null-rod.XXXXXX")
mkdir "$run/rust" "$run/replays"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
NULL_ROD_PROJECTIONS="$run/rust" NULL_ROD_RECORDINGS="$run/replays" \
  flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib null_rod
tools/null-rod/run-native.sh forge "$run/forge"
tools/null-rod/run-native.sh xmage "$run/xmage"
python tools/delver/compare.py fixtures/null-rod/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python tools/null-rod/audit.py "$run/identity-a01.json"
```
