# Red Elemental Blast validation

Red Elemental Blast is registered as a red instant with mana cost `{R}`
and mana value 1. It closes the last registry gap in one frozen Izzet
Delver variant, which uses one sideboard copy. At the branch base,
registering it raises coverage from 85 to 86 of 745 selected identities
and from 20 to 21 of 1,595 variants with every main-deck and sideboard
definition present. Whole-card qualification, production deck admission,
and campaign qualification remain open.
[A01 identity audit](identity-a01.json) · [C03 card ticket](../../../../tickets/parallel-implementation/selected/card-bb329a5c-b9f9-4973-a53f-090024146325.md)

## Pinned Oracle clauses

| Clause | Behavior |
| --- | --- |
| Choose one | The caster chooses one available mode and one target before paying `{R}`. The priority menu omits a cast with no legal mode. |
| Counter target blue spell | The stack object must be a spell that currently has blue among its colors. Either player's spell can qualify. Resolution checks the same target again and uses the shared counter handling. |
| Destroy target blue permanent | The battlefield object must currently have blue among its colors. Either player's permanent can qualify. Resolution checks the same target again and uses the shared destruction handling. |

Pyroblast can announce either mode against an otherwise legal target of any
color. Its effect checks for blue at resolution. A selected target that loses
blue becomes illegal for Red Elemental Blast. For Pyroblast the same target
remains legal and its effect does nothing. If the target leaves its zone,
both spells lose the target. The pinned card has one face, no keyword or
deck-limit exception, and creates no token or other linked object.

The relevant rules include CR 115.1a, 117.1a, 202.2–3, 601.2b–c,
601.2f–h, 608.2b, 608.2h, 613.1e, 700.2a, 700.2c, 701.6, and 701.8.
[Frozen Oracle faces and clause IDs](identity-a01.json) · [Pinned Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Authored windows

Pinned Forge and XMage each passed the 15 authored windows in both caster
seats with zero failures or skips. All 60 comparisons agree at the included
checkpoints. The native test-source inventories found no direct Red
Elemental Blast references at either pin.
[Comparison](comparison.json) · [Reference pins](../../../../data/reference-engines.json)

| Window | Observed behavior |
| --- | --- |
| Blue spell or permanent, including the caster's own | Counter or destroy moves the target to its owner's graveyard. Nonblue permanents are excluded from the destroy list. |
| No blue target | The respective mode and target are unavailable for Red Elemental Blast. The blast stays in hand and the Mountain remains untapped. |
| Pyroblast with an initially nonblue target | Both the colorless spell and the colorless permanent are legal for their respective modes. They survive resolution. |
| Painter stays | Painter's Servant adds blue to the colorless spell or permanent, making it eligible and allowing Red Elemental Blast to counter or destroy it. |
| Painter leaves in response | Swords to Plowshares removes Painter before either blast resolves. The colorless spell goes on to enter the battlefield, or the selected land stays in play. |
| Permanent leaves in response | Swords to Plowshares exiles Gilded Drake. The second blue permanent stays on the battlefield. |

The Session checks the ordinary modal, target, and payment prompts, including
the available red mana before and after a staged tap. Rejected stale,
wrong-actor, wrong-zone, wrong-color, and incomplete-payment submissions
preserve state. The bot funds each useful mode and passes when there is no
blue target. Replay records both perspectives after every decision, checks
opponent-hand privacy and shared stack details, and rejects a changed mode.
[Shared fixture](../../../../fixtures/red-elemental-blast/windows.json) · [Rust Session tests](../../../../crates/mtg-runner/src/session/red_elemental_blast_tests.rs)

The Rust Painter fixture starts with blue preselected. The native adapters
choose blue through the original as-enters choice. The comparison covers
viable modes, per-mode target sets, the committed mode and target, red
payment, target identity and color around resolution, and final public
zones and life. XMage uses a later turn for the Painter windows so its
script reaches the announcement after Painter enters. Full priority and
turn equivalence, arbitrary color-changing effects, and compound
interactions remain outside these fixtures.

The first Forge run queried a battlefield-oriented candidates list for the
counter mode and intercepted the wrong color-choice callback. The first
XMage run let the destroy window start while Painter was still on the stack.
The corrected adapters use Forge's native stack target check and color
callback and let Painter resolve before the XMage announcement. The
reference card sources were checksum-verified after both builds.

## Verification

Two Rust runs produced byte-identical projections for all 30 shared
windows and byte-identical recordings for all 38 Session runs. The C03
generator reproduced all 846 files, all 17 C03 and coverage-index tests
passed, and the S02 freeze verified. The historical A01 gap audits
passed byte-for-byte comparison against the copies in the project root.

The Rust regressions passed 614 core, card, policy and replay tests,
66 counter Session tests, 11 modal integration tests, and 18 desktop
decision-form tests. The registry checks verified both the current
catalogue membership and the accepted historical projection. The
featured-match replay passed on a fresh run after the earlier test
process exited mid-replay. The raw archive includes that attempt and
the initial native adapter failures. Formatting and workspace Clippy
with warnings denied passed.
[Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz)

Cargo and both native builds used the Git-common serial build lock.
Test processes ran with host display and session endpoints unset.
The native adapters used isolated JVM homes. Desktop decision-form input
stayed in the in-memory egui AccessKit harness.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

## Reproduce

Use a clean checkout with the pinned engine clones, offline Maven cache and
Maven toolchain under the project root's `.tmp`. Set
`RED_ELEMENTAL_BLAST_REFERENCE_DEPS` if those tools are elsewhere.

```bash
run=$(mktemp -d /tmp/red-elemental-blast.XXXXXX)
mkdir "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
RED_ELEMENTAL_BLAST_PROJECTIONS="$run/rust" RED_ELEMENTAL_BLAST_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib red_elemental_blast
tools/red-elemental-blast/run-native.sh forge "$run/forge"
tools/red-elemental-blast/run-native.sh xmage "$run/xmage"
python3 tools/red-elemental-blast/compare.py fixtures/red-elemental-blast/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
```
