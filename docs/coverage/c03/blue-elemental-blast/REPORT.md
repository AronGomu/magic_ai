# Blue Elemental Blast validation

Blue Elemental Blast is registered as a blue instant with mana cost `{U}`
and mana value 1. Its frozen Oracle identity is
`65e1558c-6b09-4ddc-b520-f19f4fb972af`. It occurs in 62 frozen sideboards.
One Izzet Delver variant with two sideboard copies gains its final
definition. From base `18383241`, selected definitions rise from 93 to 94
of 745, and definition-complete variants rise from 42 to 43 of 1,595.
[Frozen C03 ticket](../../../../tickets/parallel-implementation/selected/card-65e1558c-6b09-4ddc-b520-f19f4fb972af.md) · [Identity and roster audit](identity-a01.json)

## Oracle clauses

| Clause | Behavior |
| --- | --- |
| Choose one | The caster announces one mode with an eligible target before paying `{U}`. Priority omits the cast when neither mode has a target. |
| Counter target red spell | The target must be a spell on the stack with red among its current colors. Shared counter handling applies after the legality recheck. |
| Destroy target red permanent | The target must be a permanent on the battlefield with red among its current colors. Shared destruction handling applies after the legality recheck. |

Both modes allow either player's objects. Losing red or leaving the
targeted zone makes the chosen target illegal. Hydroblast can target any
otherwise legal spell or permanent. Its effect checks for red on
resolution. The frozen Blue Elemental Blast definition has one face, no
keywords or deck-limit exception, and no linked objects.

The relevant pinned rules include CR 105.2, 115.1a, 117.1a, 202.2–3,
400.7, 601.2b–c, 601.2f–h, 608.2b, 608.2h, 613.1e, 700.2a, 700.2c,
701.6, and 701.8.
[Registered spell family](../../../../crates/mtg-cards/src/spells_tokens_family.rs) · [Pinned Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Session, policy, forms, and replay

The Session exercises both modes, own targets, color and zone filters,
and loss of the original target in both seats. A separate case excludes
a triggered ability from a red source. Rejected wrong-actor,
stale-revision, wrong-mode, illegal-target, and unpaid submissions
preserve the game snapshot and both player frames. The bot funds both
useful modes and passes without an eligible red target.

The in-memory desktop form starts at priority with both modes available.
In both seats it selects the mode and legal target, previews and undoes
an unusable red mana source, then stages an Island and confirms payment.
The resulting stack object retains the chosen mode and target. Replay
deserializes and re-executes the exact decision records, checks public
stack agreement and hidden opposing objects, and rejects a changed mode.
Repeated Rust runs produced 34 byte-identical projections and 44
byte-identical recordings. The 30 Red Elemental Blast projections also
matched their archived bytes.
[Session cases](../../../../crates/mtg-runner/src/session/red_elemental_blast_tests.rs) · [Desktop form cases](../../../../crates/mtg-desktop/tests/decision_forms.rs)

## Pinned native windows

Forge and XMage each passed all 34 windows, covering 17 scenarios in
both caster seats. All 68 comparisons matched the Rust checkpoints.

The shared windows exercise a red spell and red permanent, own targets,
missing red targets, and Hydroblast against nonred targets. Painter's
Servant adds red to colorless and blue objects. Removing Painter leaves
the original object in its zone while it loses red. Separate responses
counter the targeted spell or exile the targeted permanent. Another red
permanent remains available in the latter case and stays on the battlefield.

The projections cover viable modes, per-mode targets, the committed mode
and target, mana spent, target identity and red status before resolution,
and final public zones and life. Rust presets Painter's color in the test
fixture. Forge and XMage choose red through their native controllers.
XMage gives Painter an earlier turn to reach the same announcement state.
The comparison uses relative caster/opponent roles at each checkpoint.
The pinned original test-source search found no direct Blue Elemental
Blast cases in either engine.
[Shared fixture](../../../../fixtures/blue-elemental-blast/windows.json) · [Native comparison](comparison.json) · [Reference pins](../../../../data/reference-engines.json)

The first Forge run failed the two removed-spell cases. The adapter was
evaluating the printed target predicate on an old spell reference after
Counterspell resolved. The corrected adapter looks up the spell's stack
instance before evaluating the current target, as Forge's resolver does.
The raw evidence retains that first run and the source checksums.

## Regression verification

The headless runs passed 620 core, card, policy, and replay tests,
110 Runner library tests, and 23 in-memory desktop form tests. The P02B
catalogue assertions matched the accepted historical hashes. The S02
freeze and all 846 generated C03 files verified, the generated A01 block
matched the base bytes, and all 23 Python checks passed.

The featured modal match replay, desktop replay privacy check, and
standalone Session atomicity and Supplier checks passed. Formatting and
workspace Clippy with warnings denied passed. The optional B01 full-match
batch was stopped to release the serial lock for the Forge rerun. Its
partial log is retained with the completed Runner integration results.

Cargo and the native builds acquired the Git-common
`magic-ai-serial-build.lock`. The desktop harness ran in memory with the
host display and session endpoints unset.
[Run receipt](receipt.json) · [Raw results and replay recordings](raw.tar.gz)

## Scope

Independent whole-card review on integrated source, production deck
admission, live desktop acceptance, and full A01 campaign qualification
remain open. These fixtures cover ordinary priority, staged funding, and
the specified response windows. Compound cases involving targeting
protection, prevention of countering or destruction, copying, and
replacement effects remain outside this card's comparison.

## Reproduce

Use a checkout with the pinned engine clones, offline Maven cache, and
Maven toolchain under the main checkout's `.tmp`. Set
`ELEMENTAL_BLAST_REFERENCE_DEPS` if those dependencies are elsewhere.
The native adapters use AWT headless mode and isolated Java homes. The
desktop test sends AccessKit events to the in-memory egui harness.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

```bash
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/blue-elemental-blast.XXXXXX")
mkdir "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
BLUE_ELEMENTAL_BLAST_PROJECTIONS="$run/rust" BLUE_ELEMENTAL_BLAST_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib blue_elemental_blast
flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-desktop --features gui-tests --test decision_forms
tools/red-elemental-blast/run-native.sh forge "$run/forge" blue
tools/red-elemental-blast/run-native.sh xmage "$run/xmage" blue
python3 tools/red-elemental-blast/compare.py fixtures/blue-elemental-blast/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
```
