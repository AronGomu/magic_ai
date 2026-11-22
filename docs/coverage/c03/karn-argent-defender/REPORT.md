# Karn, Argent Defender validation

Karn is playable through the ordinary development Session as a colorless `{2}`
legendary 1/3 artifact creature with the Golem subtype. Its single frozen Oracle
clause reuses the artifact-or-creature entry suppressor already used by
Doorkeeper Thrull. The shared entry detector evaluates the entrant's current
types and abilities on the post-entry battlefield. This covers Karn's own entry
and either player's triggers. The effect lasts while Karn is on the battlefield
with its printed ability. Karn has no activated ability, intrinsic target,
extra cast cost, alternate face, or related Oracle object.
[Definition](../../../../crates/mtg-cards/src/interaction_family.rs) ·
[Entry detector](../../../../crates/mtg-core/src/game/entries.rs) ·
[Frozen owner](../../../../tickets/parallel-implementation/selected/card-aecc621f-67da-41a7-9d47-05ded302ae35.md) ·
[Identity and rules audit](identity-a01.json)

## Paired-seat play

The cast consumes two red mana as generic payment. Both Essence Wardens stay
at 20 when Karn resolves, with zero entry triggers. Karakas presents Karn as
its sole legal target, taps to pay for the ability, and returns Karn to its
owner's hand. The Session checks separate hand, stack, battlefield and returned
hand IDs and hides each opponent hand. The second entry in each window samples
the restored trigger rules. Losing Karn never replays the first entry.
[Shared windows](../../../../fixtures/karn-argent-defender/windows.json) ·
[Session cases](../../../../crates/mtg-runner/src/session/karn_argent_defender_tests.rs)

| Window | While Karn has its static ability | Following Karakas |
| --- | --- | --- |
| Ichor Wellspring | The artifact enters with zero triggers and no draw. | The second Wellspring triggers once and draws one. |
| Stitcher's Supplier | Its entry and both Wardens are quiet. Lightning Bolt kills it and its death trigger still mills three. | The second Supplier mills three. The two Wardens each gain one life. |
| Up the Beanstalk | Its enchantment entry triggers once and draws one. | The second Beanstalk triggers once and draws one. |

The additional Rust timing and copy cases exercise human and bot decisions
and check privacy. The bot submits the same legal creature cast from a funded
pool. The opponent cannot cast their own Karn off-turn. An opponent's Raise
the Alarm resolves over Karn on the stack. The two simultaneous tokens cause four Warden
triggers in APNAP order. The next pair of tokens still enters after Karn
resolves, with zero entry triggers. The replay cases reject wrong-seat,
underfunded, stale and invalid choices atomically, including invalid trigger
ordering and a noncandidate Karakas target.
[Session cases and replay assertions](../../../../crates/mtg-runner/src/session/karn_argent_defender_tests.rs)

Mockingbird can use its as-enters replacement to copy Karn, which keeps the
copy's Bird subtype and flying. The controlling player chooses the copy under
the legend rule. The copy enters without queuing a Warden trigger.
Unable to Scream blanks the surviving artifact creature. Gilded Drake then
has a legal target and successfully exchanges control with the opposing
Warden. Disenchant restores Karn's ability, and the next Drake has neither an
entry trigger nor a target prompt. CR 614.1c covers the entry replacement and
CR 704.5j covers the state-based legend choice. Both tests are relevant even
though Karn's own text offers no choice.
[Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt) ·
[Session cases](../../../../crates/mtg-runner/src/session/karn_argent_defender_tests.rs)

## Pinned native comparisons

All six paired-seat projections agree with pinned Forge and XMage, including
the immediate trigger stack and the Karakas restoration boundary. One related
Forge original and six related XMage originals passed.

Both engines contain Karn's printed implementation at the pinned revisions.
The authored tests use regular native spell, target and trigger machinery.
Forge starts the ordinary main-phase game model and steps its stack, and
XMage drives the ordinary main-phase priority loop with strict choices. The
projection compares the printed characteristics, paid mana, lack of cast
targets, immediate trigger sources/controllers and the post-resolution state.
It also compares the Karakas target, tap and return. Per-engine assertions
check zone movement using each engine's object model.
[Adapters and runner](../../../../tools/karn-argent-defender) ·
[Reference pins](../../../../data/reference-engines.json) ·
[Comparison](comparison.json)

| Pinned originals | Disposition |
| --- | --- |
| Forge `GameSimulationTest#testHushbringer` | Ran the mixed simultaneous artifact/creature entry regression for the narrower creature suppressor. |
| Forge Vintage Monte Carlo fixture containing Karn | Deck-list workload entry. It supplies no independent Karn-specific rules assertion. |
| Forge Doorkeeper Thrull deck and metadata cases | Exercise deck construction and card metadata. |
| XMage `TorporOrbTest#testWallOfOmens` and `test_OneOrMoreTokensEnter` | Ran the nearest creature-entry and simultaneous-token originals. |
| XMage `TorporOrbTest#testPitDweller` and `PersistTest#testInteractionWithToporOrb` | Ran the entry and death boundary originals. |
| XMage `TorporOrbTest#testMoonshadow` | Ran the neighboring as-enters counter and non-entry trigger case. |
| XMage `TorporOrbTest#testHushbringer` | Ran the neighboring death-suppressor control. Hushbringer has a separate death-suppression clause. |

The original census found no Karn-specific rules assertion at either pin.
The three mirrored Karn windows are project-authored. The separate Rust
copy/ability-loss and opponent-token cases have Rust replay evidence. Broader
cross-card and upstream applicability review remains with the C03 owner.
[Native source census, reports and projections](raw.tar.gz)

## Replay and roster

Both Rust executions produced ten byte-identical Session recordings and six
byte-identical projections. The Session validates both observations at every
step and rejects tampering in either seat. The Ichor Wellspring probe is a
fixture-local definition of its entry clause. Its graveyard clause is outside
the scenario. Those two recordings verify with the same fixture definitions.
The standard runner and headless desktop replay tools verify the other eight.
[Receipt](receipt.json) · [Raw recordings](raw.tar.gz)

The headless desktop diagnostic matched 216 seat perspectives and eight
inspector frames. The runner and desktop readers both rejected a changed
Karn payment and an altered second-seat observation.
[Replay diagnostics](raw.tar.gz)

Karn appears in 12 frozen sideboards with 17 copies and zero main-deck copies.
The registered-definition total advances from 117 to 118 of 745. None of
those 12 variants has all definitions, so the roster remains at 127 of 1,595
definition-complete variants. The frozen S02 files, the 846 generated C03
files, the archived A01 audits and 94 historical source bindings verified.
The accepted P02B catalogue bytes also verified.
[Frozen variants and source audit](identity-a01.json) ·
[Validation receipt](receipt.json)

The workspace library run passed 607 tests with eight ignored. The card and
replay suites passed 258 tests. The historical runner cases passed 27 tests,
the entry regressions passed 20, and the in-memory desktop forms passed 41. Formatting and workspace Clippy
with warnings denied passed.
[Build and test logs](raw.tar.gz)

## Retro and remaining gates

The first Forge adapter asserted a fresh card timestamp at hand-to-stack.
This Forge pin retains that timestamp and uses a separate ability stack item.
The corrected adapter checks movement out of hand, the spell on the stack, and
the new battlefield and returned-hand timestamps. The XMage adapter reads
targets through the spell's stack ability. The Rust copy assertion initially
omitted Mockingbird's extra Bird subtype. The archived logs include these
failures and the initial historical verification with missing local evidence
paths. The corrected coverage verification bound the existing local archives
and reference tree for read-only checks.
[Preserved diagnostic logs](raw.tar.gz)

Independent card-owner adjudication and production admission remain open.
The full A01 gate still requires selected-card acceptance, paired full
matches, sideboarding, worker-count parity and resumable campaigns.
Live graphical acceptance is outside this headless run. Recompute the exact
live catalogue count and digest when the parallel registration is integrated.
[A01 acceptance](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md) ·
[C03 card acceptance](../../../../tickets/parallel-implementation/selected/card-aecc621f-67da-41a7-9d47-05ded302ae35.md)

## Reproduce

Run at the implementation commit named in the receipt. The JVMs are headless
and use disposable pinned source, offline Maven copies and private Java user
homes. Cargo and Maven take the exclusive Git-common
`magic-ai-serial-build.lock`. The Session and CLI checks use private XDG paths
with host display, session and compositor variables cleared. The desktop
form suite uses in-memory egui and application-local AccessKit input.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

```bash
run=$(mktemp -d /var/tmp/karn.XXXXXX)
mkdir "$run"/{recordings,rust,runtime,config,cache,data,tmp}
chmod 700 "$run/runtime"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export XDG_RUNTIME_DIR="$run/runtime" XDG_CONFIG_HOME="$run/config"
export XDG_CACHE_HOME="$run/cache" XDG_DATA_HOME="$run/data"
export TMPDIR="$run/tmp" CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
KARN_RECORDINGS="$run/recordings" KARN_PROJECTIONS="$run/rust" \
  flock -x "$lock" cargo test --locked --offline -p mtg-runner --lib karn_argent_defender
tools/karn-argent-defender/run-native.sh forge "$run/forge"
tools/karn-argent-defender/run-native.sh xmage "$run/xmage"
python3 tools/karn-argent-defender/compare.py fixtures/karn-argent-defender/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/karn-argent-defender/audit.py "$run/identity-a01.json"
```
