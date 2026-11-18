# M06 authoritative runtime integration

Base: `59e4ea475deabb315eb7ad9d2b14751ed00c8a23`, continuing the unmerged M06
branch from accepted main `dd9ad16b9d64b74ce1a3f791d9331e6aed274293`.
This delivery installs the runtime boundary. It does not certify whole cards,
close every rule-613 obligation, or close M03D exact-original translation.
Parent review remains required. The prior [M06 report](../m06/REPORT.md), receipts,
failures and artifacts remain historical and unchanged.

## One authoritative lifecycle

`State.layers`, persisted inside `Snapshot`, owns effect identities, the monotonic
clock, source identities, fixed affected objects, durations, original controllers,
and permanent/attachment timestamps. Queries evaluate from base characteristics;
they do not mutate clocks or remove abilities destructively from definitions.

Normal targeted `Effect::ChangeCharacteristics` and resolving
`Instruction::ContinuousEffect` are producers. They run behind ordinary
priority, target, payment and transactional `Game::act` validation. There is no
administrative action that installs an effect outside gameplay. Resolved effects
freeze their affected set, retain only those object identities, and can last
until cleanup, until their battlefield source leaves, or indefinitely. Moving
an object creates a fresh identity; it cannot inherit a departed object's effect.
Static effects registered with `Definitions::set_continuous_effects` reselect
from current state and require their source's printed ability to survive.

The runtime groups changes into layers 2/3/4/5/6/7b/7c/7d. Its evaluator infers
same-layer dependencies by checking whether applying another effect changes the
affected set or the existence of a source ability. It rebuilds that graph as
remaining effects apply. Dependency loops use timestamp order while waiting for
external prerequisites. Even a loop releases only one effect before rebuilding
the graph (CR 613.8c). Callers of the runtime supply neither dependency edges
nor timestamps. The old explicit kernel API remains for compatibility; gameplay
uses the inferred path. P/T changes have constant parameters and cannot influence
the supported selectors; dependency probes therefore do not execute hypothetical
P/T arithmetic orders. Actual arithmetic remains checked.

An effect that began in an earlier layer retains the same affected set in later
layers after source-ability removal. Removal suppresses unstarted keyword/static
producers, and later resolving keyword grants can reapply a keyword. Supported
graveyard-dependent P/T, delirium, Equipment grants, counters, resolved prowess
bonuses and controller anthems participate when runtime effects are present.
Losing a producer does not erase already-resolved bonuses or permanent counters.

Control outcomes are materialized through the existing combat/readiness reset.
The original controller is retained independently so expiration/source departure
can restore control without restoring readiness. Drake exchanges now create
ordered lasting control instances. Attachments receive new timestamps on actual
attachment, including reattachment to the same target. Newly entered permanents
are tracked for continuous-control readiness even before they become creatures.
Mana, fetch and supported tapped artifact/land abilities respect this readiness;
legacy `TapForMana` delegates to the shared current mana validator.

Both persisted halves of a Drake exchange retain the Drake's source identity;
the changed target is stored separately. Capacity is checked before inserting a
new base-controller entry. The source identity has serialized-state
assertions in the control regression.

## Consumers and actual action/replay evidence

| Boundary | Current routing and executable evidence | Independent evidence limit |
|---|---|---|
| Daze Island / fetch land subtype | Current type/subtype queries; real registered Daze/Force/fetch prompts before and after casting an authored static source | Rust ordinary replay; no new native exact Daze/fetch translation |
| Price / Wasteland | Current Land/Basic status; changed basic land becomes a legal Wasteland target and contributes to real Price resolution | Rust action/replay branch, not full card qualification |
| Blast / pitch / cast colors | Current colors in pitch choices, targets, resolving blast predicates and public cast-color history | Rust actual Pyroblast mode and pitch prompts; native color change for the paid Frog sequence |
| Mana | Basic-land subtype mana derived from current types; ordinary printed one-mana choices retained; both explicit and legacy tap actions share validation | New legacy-action/ability-removal/animated-land readiness tests |
| Ability discovery | Printed static restrictions, supported activation validators, cast/entry/draw/death/mill/phase/combat watchers and keyword predicates honor removal | Both-seat paid Jump/Frog/Jump native sequence; no generic new trigger/activation grant compiler |
| P/T and delirium | Current graveyard types feed conditions, supported star P/T and Flow State's condition; current P/T, counters, equipment and temporary bonuses feed combat/SBAs | Both-seat native intermediate P/T and cleanup; supported star-ability removal has a regression |
| Control / identity | Source departure, fresh reentry identity, restored control with lost readiness, persisted snapshot and monotonic clocks | Actual Game actions and snapshot round-trip; fresh eleven-case Drake/Orb bounded native regression, not full lifecycle closure |
| Class / Cutter / Siege / Veil / generalist / U02 | Existing core/replay regressions retained; selected host contracts are recorded in the receipt | Fresh six-case Talent and six-case Cutter native regressions; host regression is not GUI/manual acceptance or whole-card qualification |

The tests use actual casts, costs, legal target prompts, spell resolution and
cleanup. The paid sequence records and verifies both ordinary observations for
both casting seats. Public characteristics agree between observers, hidden hand
and library identities are excluded, and mutations to either observer's
recorded characteristics fail ordinary replay verification. Source-lifetime and
dependency tests run real Game actions, not standalone characteristic maps.

The fresh XMage adapter independently pays for Jump, Turn to Frog, and a later
Jump on Runeclaw Bear, then advances across cleanup. The comparison derives Rust
fields from the ordinary recording and compares five intermediate states for
each seat: initial; flying grant; ability removal/blue Frog/base 1/1; later flying
reapplication; and expiry. It also checks creature/subtype, controller, stack and
tapped mana sources. These are ten actual native intermediate checkpoints,
not the prior four-field Belenon companion. The constrained Rust fixture models
this Bear sequence; it is not a universal Turn to Frog catalogue implementation.
Original-test translation credit and card/deck qualification credit remain zero.

The additional [mirror comparison](mirrors/comparison.json) reexecutes the 23
existing project-owned Drake/Orb, Talent and Cutter scenarios through a frozen
Rust runner and a separate pristine pinned XMage source copy. Each Rust case
produces an ordinary schema-43 recording and passes `rules-verify`, including
both observations. Native callbacks capture Drake target requests and entry,
Talent entry/activation/level-two and graveyard choices, and Cutter second/third
casts, flurry/prowess and optional attachments. All selected fields match. This
is fresh bounded regression evidence, not a revalidation of historical seals,
both complete native observations, or the missing Class-copy/Drake-readiness/
Cutter-cleanup interaction matrix. Forge was archived but not executed here.

## Recording/source identity

Rules recording schema is **43**, explicitly replacing 42 for this change.
Snapshot includes the effect lifecycle and clocks. View includes only the
characteristics visible to its actor. The new View field has a decode default so
an older JSON shape can reach the explicit schema rejection; it is not a record
migration. Tests deserialize an old-shaped schema-42 record and require the
frozen-verifier rejection. They also reject a modified current record.

`rules::engine_source_hash` now includes both `game/layers.rs` and
`game/continuous.rs`. Existing content/source identity gates and shared staged
host decisions remain in place. Case/input schema 5 remains supported. No
historical recording, seal or catalogue qualification is resealed or promoted.

## Remaining matrix — not full closure

- Copy/face-down/merged characteristics, arbitrary CDA layers 1/7a, full text
  substitution, multi-name effects and the complete Oracle type/subtype taxonomy
  remain outside this bounded compiler. Supported star/graveyard stats are not
  a claim of general CDA closure. Full subtype replacement semantics such as
  CR 305.7 require dedicated producers rather than only additive/remove patches.
- Dependency discovery is for the implemented constant changes, source guards
  and type/color/controller/zone selectors. Arbitrary generated abilities,
  data-dependent operations, CDA dependencies and comprehensive complex-loop
  native qualification are not claimed. Simultaneous timestamp-choice/APNAP
  decisions are not exposed; deterministic object order is used for initial or
  simultaneous registrations.
- Ability grants/individual removal support modeled keywords. All-ability removal
  masks the routed printed keyword/static/activation/trigger producers. Generic new triggered/static/activated
  ability grants, prohibitions that an object cannot have an ability, keyword
  counters and arbitrary text-box copying still need implementation. Existing
  bounded permanent targeting-grant vectors and graveyard replacement/prevention
  consumers are not all lowered into this layer engine; their mixed
  removal/timestamp combinations remain unqualified off-mirror work.
- Control-changing effects on non-battlefield objects are unsupported and a
  changed controller there is rejected atomically. Aura attachment-specific
  control effects and control restrictions are not a general closed contract.
  Siege protector repair/order when a continuous control effect expires remains
  an off-mirror integration obligation; unchanged accepted Siege paths do not
  qualify that combination.
- Basic-land mana and current one-mana printed options are routed. A land that
  simultaneously gains an intrinsic one-mana ability alongside a distinct
  multi-mana/nonstandard-cost ability still needs a multiple-mana-ability prompt
  contract; the existing printed nonstandard ability remains the represented one.
- Arbitrary hand/stack type changes that change which casting action/timing a
  definition uses, general copy/DFC identity/MV/face handling, changed-name
  named-activation restrictions/searches and current/LKI colors of already-stacked abilities whose sources change color remain
  off-mirror obligations. Supported live spell colors and ordinary printed-source
  M01 behavior do not close those cases.
- Drake readiness/control and Class/Cutter regressions are retained and the 23
  existing bounded cases have fresh independent native comparisons. Native
  Drake readiness after repeated control changes, Class levels after bounce or
  copy, and comprehensive Cutter attachment/haste/trample/prowess cleanup under
  mixed continuous effects remain open. Complex changing dependency loops have
  an actual-Game regression but no independent native loop comparison here.
  No card ticket or deck gate is promoted by these tests.
- M03D can now produce a real source-bound, until-cleanup planeswalker animation
  through a loyalty ability's continuous instruction. Current types drive both
  creature damage and loyalty removal. Its real Gideon activation/prevention
  companion, exact Belenon cast/trigger/DFC checkpoints, both full native
  observations and original translation remain M03D/M05 work. The prior Belenon
  companion is not counted as runtime or exact-original closure.

## Evidence, isolation and review

[receipt.json](receipt.json) binds commands, exact frozen input inventories,
logs, executable hashes, Oracle/rules pins, native source archives, compiled classes,
Maven dependencies and comparison results. Source inventories were created
before every attempt, including failures and formatting attempts. Source copies
and all logs are retained under the ticket-local evidence root. From the sealed
attempt wrapper onward executable outputs are retained automatically. The early
failed test binary for attempt-10 was not retained before overwrite; its exact
source inventory and failure log remain. Attempt-15's failed executable was
retained separately. This limitation is not disguised as exact binary evidence.
Attempts 01–15 also lack machine-recorded command/exit receipts; their exact
source versions and raw named logs remain. Later wrapper receipts record the
command and exit status directly. [attempts.json](attempts.json) indexes these
distinctions. The content-addressed `source-blobs.tar.gz` retains every copied
compilation-source version; each member is named by the SHA-256 in its attempt's
lossless source manifest. Large executable files, archives, caches and native
class copies remain under the absolute evidence root in `receipt.json`; do not
clean that root. [frozen-executables.json](frozen-executables.json) records hashes.

The first host-contract attempt was deliberately interrupted for the old-JSON
compatibility fix; its source/log/executables remain and it earns no complete
host-pass credit. Superseded successful Rust recordings and comparisons remain
immutable. The final receipt identifies the accepted final-source attempts.

The cycle correction retains an actual failing-before/passing-after runtime
test and its executables (`cycle-before-actual`, `cycle-after`). The initial
`cycle-before` filter selected zero tests and earns no acceptance credit. The
first post-correction library run also failed the older fixed-edge test's
whole-cycle expectation; that expectation was corrected to reconsider a
dependent after its own prerequisite, as required by CR 613.8c. Its failure and
source remain immutable in `final-libraries-v9`.

Rust checks use default features and no native desktop windows. The attempt
wrapper removes DISPLAY, WAYLAND_DISPLAY and WAYLAND_SOCKET. XMage runs on its
own pinned source copy, offline local Maven cache and Java headless mode, also
without host display variables. No graphical input, occupied workspace, global
input, pointer movement or restore-after-focus method was used. No GUI/manual
acceptance is claimed. Native BUILD and Cargo/rustc checks are serial.

Self-review only, per the no-agent instruction. Review corrections included
legacy record decoding, supported star-ability removal, avoiding hypothetical
arithmetic overflow in dependency probes, rejecting unsupported non-battlefield
control, and routing the legacy mana action plus tap readiness through the
shared validator, per-effect cycle reconsideration, and Drake source attribution.
Independent parent review remains pending.

## Final validation scope

| Receipt | Outcome |
|---|---|
| `final-libraries-v11`: `cargo test --workspace --lib` | 315 passed, 8 child-only fixtures ignored |
| `final-runtime-v11`: ordinary runtime and consumer replay integration tests | 2 passed; both casting seats and observations |
| `final-clippy-v11`: `cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| `final-format-check-v11`: `cargo fmt --all -- --check` | Passed |
| `host-stability-v11`: live/replay/selection/process_shutdown | 18 passed, no ignored tests |
| `runtime-compare-v11`, `runtime-negative-v11` | 10 native intermediate checkpoints match; 7 integrity tests passed |
| `mirror-comparison-v11`, `mirror-negative-v11` | 23 bounded native cases match; 7 integrity tests passed |
| `host-runtime-v10`: M01/M02/M03B live contracts | 24 passed, 24 child-only fixtures ignored; before the final source-attribution/comment correction |
| `host-contracts-final`: B01/live/M01/M02/M03B/shutdown/replay/selection/Veil/loyalty | 59 passed, 40 child-only fixtures ignored; earlier V7 source, with exact final-source delta in the receipt |

V8 and V10 repeated the M01/M02/M03B host boundary successfully. These earlier
runs are retained at their own source versions; they are not reported as V11
passes. V11 adds the final source-attribution assertion and fresh ordinary
recordings/comparisons. Broad Veil/loyalty/B01 host coverage was not repeated at
V11; the final workspace library and replay suites cover their affected shared
modules. No final-source GUI acceptance is claimed.

Necessary Rust executables and native class files are retained under the receipt's
evidence root. BUILD is released after the [process audit](handoff.json), with no
owned build, test, worker or native process remaining. No agent, main merge,
remote operation or PR was used.

## Unapplied retro

A future change can expand exact native coverage to the control/Equipment/Class
and complex dependency boundary, introduce typed ability identities for generic
ability grants, and add explicit multiple-mana-ability and timestamp-choice
contracts. These are remaining engineering proposals, not a policy redesign or
an applied historical reseal. Keep this ticket's frozen evidence roots intact.
