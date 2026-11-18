# M06 implementation handoff

Base: accepted main `dd9ad16b9d64b74ce1a3f791d9331e6aed274293`.
Status: partial implementation; **M06 acceptance remains pending**. No card,
mechanic, deck or historical seal is promoted. No merge or remote PR.

## Implemented boundary

`game::layers::evaluate` accepts immutable base characteristics and explicit
continuous-effect components. It orders control, name, type/supertype/subtype,
color, ability, base P/T, P/T modification and switching; applies declared
same-layer semantic dependencies ahead of timestamps; orders dependency cycles
by timestamp; and retains an effect's original affected set across later layers
after its source ability is removed. A later independent ability grant can
reapply an ability. Duplicate components, inconsistent effect identities,
missing sources, unknown dependency identities and P/T overflow fail closed. Evaluation never mutates the base.

This is an explicit-effect seam, **not an installed runtime layer engine**.
Callers supply dependencies and timestamps. General copy/CDA/face-down effects,
text substitution, restrictions forbidding ability grants, dynamic dependency
discovery/reassessment under 613.8c, effect duration and timestamp generation
(including Equipment reattachment) remain obligations. One component per effect
per layer is supported; combine changes in a future validated producer rather
than silently dropping duplicate components. Identical timestamp ties currently
use supplied effect identity; APNAP timestamp ordering must be supplied by the
producer. There is no layer-1 or 7a implementation.

`Definitions::set_color_indicator`, `Definitions::colors` and
`Definitions::set_controller_anthem` are bounded live-game companion APIs. Color
indicators override cost-derived colors, including empty sets. Indicators feed
pitch choices, cast-color history, targeting-source colors, blast resolution,
and colorless counter predicates. Anthems modify actual creature stats according
to the source's current controller and battlefield presence. Definition merge,
serialization, replacement, removal and retention preserve/clear the metadata.
These metadata abilities are not yet subject to the explicit evaluator's ability
removal; mixing that evaluator into runtime queries is still required.

## M03D coordination

M03D can register the real Belenon War Anthem back-face Enchantment, give it
`set_color_indicator(name, {White})`, and install `[1, 1]` with
`set_controller_anthem`. No fake creature/artifact planeswalker is introduced.
The animation seam expresses additive Creature type while retaining Planeswalker,
Human/Soldier subtypes in the same type component, then base 6/6, with a
shared effect identity across layers. It does not implement
Gideon's activation, expiry, prevention bypass or simultaneous damage/loyalty
routing. M03D exact-original closure, real DFC identity/MV/zone handling, both
observations, targets and seeded replay remain with their owners.

## Outstanding acceptance matrix

- Type/name/supertype/control changes in live gameplay: explicit evaluator only;
  no authoritative State/Snapshot effect installation or action/replay contract.
  Control changes still use existing Drake gain/exchange readiness handling.
- Daze Island, fetch basic-land subtype, Price nonbasic, Wasteland legality:
  existing printed-definition consumers remain. No claim that they now query
  continuous types/supertypes. Layer-aware mana derivation also remains pending.
- Blast and pitch: indicator-aware, but arbitrary live continuous color changes
  still need authoritative effect integration. Off-stack trigger last-known
  colors and generic DFC/copy characteristic behavior remain pending.
- Delirium/Flow State: current printed graveyard-type behavior retained; general
  all-zone characteristic-defining/copy effects remain pending.
- Drake, Class bounce/copy and Cutter attachment/haste/trample/prowess: existing
  Rust regressions retained, but new independent native lifecycle comparisons
  are still required. The new layer API is not evidence for those lifecycles.
- No general ability-removal routing into static/trigger/activation discovery or
  Equipment/conditional producers yet. Existing bounded modifiers remain intact.
- Q01/C03 exact clause dispositions, full original applicability inventory,
  dual-engine intermediate decisions, both observations and seeded replay remain
  open. A bounded final native checkpoint is not a substitute.

## Evidence and isolation

Exact commands, results and hashes are recorded in [receipt.json](receipt.json).
The broad workspace execution began on interim source, before final layer tests
and validation/metadata-cleanup fixes; it is not represented as a final-source
workspace rerun. Final core/library execution and strict Clippy are recorded
separately. The broad command returned **143**, despite reaching the final doc-test harness
and recording no failed test-result lines; it is not counted as a clean
workspace-command pass. The broad run's exact source snapshot was not frozen before build;
its affected test/helper executables and log are retained. Native work
uses fresh ticket-local archived pinned sources under `artifacts/m06/native`,
never the historical copies. Maven runs serially, with DISPLAY/WAYLAND_DISPLAY/
WAYLAND_SOCKET removed and Java headless enabled; no windows, workspace switch,
global input, pointer movement or restore-after-focus mechanism is used. Rust
workspace tests use default features: desktop process/helper tests have no
native windows. GUI acceptance was not run.

`MagicAiM06BelenonTest#testDefeated` invokes the real pinned XMage original and
exports actual final Knight P/T and Anthem color/type. Rust constructs the
resulting companion state using the real token characteristics and the bounded
anthem API. Matching these four fields earns companion credit only: the Rust
probe does not translate the original's casts, choices or checkpoints. Forge
comparison and all Gideon original translation/comparison remain pending.

The first Rust compilation failed on private field access; its diagnostic is
retained. The initial failing source was not frozen before editing, so exact
failed-source provenance cannot be claimed. Subsequent attempts are source-bound.
Failed name-query Oracle fetches are retained. The second attempt fetched exact
Scryfall printing endpoints `/cards/mom/20` and `/cards/roe/21`; full JSON and
source hashes pin Belenon and Gideon text. This is source pinning, not card
qualification or evidence for unexecuted behaviors.
All historical failures/discrepancies/seals remain untouched.

## Unapplied retro

Future work should freeze source manifests before every compilation, including
the first failing compile; install the explicit layer model through one staged
runtime API that also resets control readiness and persists replay data; and
compile producer dependencies from the supported semantics, with per-effect
613.8c reassessment. These are proposals, not policy changes applied here.

## Local review and audit

Self-review only, as requested: no reviewer subagent was created. Standards:
existing serde-default metadata conventions and atomic catalogue merge behavior
are retained; `fmt` and strict Clippy are the mechanical checks. Spec review:
the live-runtime integration and missing comparison gates listed above
are blocking findings. This change does not satisfy the ticket's full acceptance
criteria. No independent reviewer approval is claimed. Targeted correctness and
verification audit caught metadata cleanup omissions (fixed before final checks)
and the need to bind comparison output to a test executable, not merely JSON.
Independent review of declared dependency cycle semantics is still required.

Final-source library checks: **303 passed, 8 ignored child-only fixtures**;
strict `cargo clippy --workspace --all-targets -- -D warnings` and
`cargo fmt --all -- --check` passed. The frozen Rust companion test executed
exactly one passing test and produced a bound output checkpoint.

Native execution completed with Maven exit 0 and exactly one passing JUnit
`testDefeated` case. The fresh native checkpoint and frozen Rust execution match
all four bounded companion fields. The provenance verifier passed, followed by
five positive/negative gate tests, including changed Rust output, changed native
JUnit, failed native execution and missing receipt rejection. No synthetic native
output was substituted. Full native compiled-class and source manifests are
committed as lossless `.json.gz` receipts; archives, compiled classes, Maven
cache, workspace binaries and the frozen Rust test executable remain under the
absolute evidence root recorded in `receipt.json`. Do not clean that root.

No final-source host/UI rerun, general live layer integration, timestamp-native
comparison or missing lifecycle comparison is claimed. The broad command's 143
status and missing initial source snapshots remain evidence limitations, even
though its individual reported test harnesses all passed. BUILD is released only
after confirming no owned build/test processes remain. Parent review is pending.

Raw Maven/JUnit logs are retained byte-for-byte, including their trailing
whitespace. The whitespace check passes for implementation, scripts, ticket
edits and this report; raw evidence is not normalized to satisfy that check.
