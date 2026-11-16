# Parallel MTG implementation plan

Date: November 16, 2026. This execution plan supplements the acceptance contract in
[the original M1–M7 plan](PLAN_2026_11_14_rust_mtg.md). It changes work ordering and
ownership; the release scope and completion gates remain unchanged.

The objective is to increase completed, qualified work per integration cycle.
Run independent corpus, reference, card, policy and client work concurrently,
while giving shared rules and schema changes explicit owners. First qualify the
existing featured Izzet matchup, then expand through the release corpus using
one ticket per card and reusable mechanic prerequisites.

## Verified starting point

The sealed native devour checkpoint reports 620 Rust tests, 309 Python tests and
329 native comparison scenarios: 314 exact matches and 15 retained discrepancies,
plus a separate XMage Dauthi chooser finding. All M1–M7 gates remain open and no
whole deck is certified. See [STATUS](STATUS.md).

Reuse these existing components:

| Component | Existing implementation | Work to build on it |
| --- | --- | --- |
| Rules | Opening, priority, costs, combat, triggers, replacement journals, identities, death/mill events, radiation and devour | Complete missing rule families and qualify interactions |
| Content | Controlled card definitions and reference-backed scenarios | Reconcile coverage, finish whole-card qualification, expand selected pool |
| Replay | Versioned recordings, observations, deterministic verification and perspective checks | Cover every new prompt/schema and complete-match acceptance |
| Matches | Exact featured Izzet main/sideboards, seeded matches and fixed sideboard plan | Qualify all registered cards and complete match behavior |
| Gauntlet | Persistent workers, receipts, cancellation, resume and cross-worker trace comparisons | Extend admission, plans and qualification across release decks |
| Desktop | Live choices, deck selection/import, match flow, sideboarding and verified replay export | Full featured acceptance, interruption handling, accessibility, Wayland and packaging |
| References | Pinned XMage/Forge adapters and evidence validation | Close required discrepancies and upstream dispositions; broaden decision comparisons |
| Performance | Initial pinned measurements and profiling | Representative equivalent workloads and final numerical gate |

The primary scope contains 756 Oracle identities and 1,709 variants; the broader
candidate matrix contains 1,309 identities. These are provisional scope sets.
At inspection the matrix listed 68 controlled implementations and was known to
have stale records. They are not reliable counts of qualified or remaining cards.
Use Oracle identities to reconcile runtime definitions, reviews and fixtures.

The checkout currently has no commits and its implementation files are untracked.
A reproducible committed source baseline is a prerequisite for agent worktrees.
The original implementation thread is still active and reconciling coverage;
its next announced investigation is Veil of Summer. Reserve that work for its
existing owner until a handoff is recorded.

## Work ownership and concurrency

Use one integration owner and independent worker checkouts. With four available
agent slots, use the parent as integrator plus three workers. These are work
lanes, not six agents that must all run at once. Rotate a freed slot to the next
ready ticket. If more capacity becomes available, split reference, policy and
desktop lanes before adding a second shared-rules writer.

| Lane | Owned paths and outputs | Coordination boundary |
| --- | --- | --- |
| Integration and rules | `mtg-core`, shared schemas, central catalogue registration, final checkpoint indices | One owner for a shared file/API at a time; approve proposed contract changes before dependent coding |
| Corpus and coverage | Corpus review tooling, per-card evidence records, scope manifests | Integrator publishes generated global matrix/catalogue after merging records |
| Card implementation | Assigned card modules, card-specific scenarios and tests | Existing mechanic APIs only; missing primitive becomes a separate dependency ticket |
| Native validation | Family-specific Java adapters, projections, dispositions and comparison tests | Use frozen input/build identities; separate native build/output directories |
| Policy and gauntlet | `mtg-policy`, runner scheduling/match modules and associated tests | Shared observation/prompt/recording changes go through integration |
| Desktop and release | `mtg-desktop`, client acceptance and packaging | Consume stable decisions; coordinate changes to shared match/session interfaces |

Current hotspots include `mtg-core/src/game.rs`, `game/definitions.rs`,
`game/casting.rs`, `game/resolution.rs`, and `mtg-cards/src/lib.rs`. Separate
checkouts prevent overwritten files, but do not eliminate semantic conflicts.
Tickets must name allowed paths and shared registration points explicitly.

Before expanding card concurrency, extract card definitions into family modules
with deterministic registration. Retain immutable, ordered definitions and all
existing behavior. Introduce only the seams needed by the next ready tickets;
a full engine rewrite is not a prerequisite. The integrator handles small shared
registration edits so card workers need not all edit `lib.rs`.

## Ticket structure and readiness

Create one card ticket per Oracle identity in the reconciled selected pool,
including already implemented cards that still need qualification. Include
referenced tokens/objects through explicit dependency tickets. Candidate cards
outside confirmed membership remain marked provisional. Fixture-only support
does not imply release-pool membership.

Use five ticket types: scope, mechanic, card, integration/qualification and
tooling/product. A card can be locally implemented while still blocked on
qualification. Track implementation and qualification as separate fields.

Each card ticket contains:

- Oracle identity, pinned text/faces, main/sideboard usage and source lists.
- Existing code, tests and native evidence to preserve; remaining ability gaps.
- Required mechanic, token and reference-metadata dependencies.
- Named owner, allowed files, base revision and shared API assumptions.
- Rules scenarios, applicable upstream cases, disabled/failure dispositions and
  interaction coverage; exclude irrelevant upstream cases with reasons.
- Required policy/UI choices, replay checks and hidden-information checks.
- Completion evidence and unresolved interactions. Claims must match tested scope.

A ticket is ready when dependencies and write ownership are settled and its
acceptance scenarios are specified. Reference preparation can start earlier
against the agreed fixture contract; native comparisons require the actual
integrated Rust implementation. Never implement approximate card behavior to
unblock a deck.

Example: Gluttonous Slime needs a qualification ticket reusing completed devour
work and evidence, rather than another implementation from scratch. Veil of
Summer needs an ability audit and prerequisites for applicable targeting
restrictions, turn-scoped permissions and uncounterability; its precise remaining
work must follow the active owner's investigation.

## Initial executable backlog

These local planning IDs can become issue identifiers later. Dependencies are
hard blockers unless the work column explicitly allows preparation first.

| ID | Work and deliverable | Dependencies | Owner lane |
| --- | --- | --- | --- |
| P00 | Coordinate checkpoint handoff with active writer; preserve source, frozen binaries and evidence; create reviewed source commit and baseline identity | None | Integration |
| P01 | Reconcile runtime definitions, matrix and completed upstream dispositions; emit distinct implemented/qualified/gap states | P00 | Corpus |
| P02 | Introduce minimal family registration seam and ticket-local evidence records; prove deterministic catalogue behavior unchanged | P00 | Integration |
| P03 | Inventory shared prompt/observation/schema contracts and assign shared-file ownership; document migration rules | P00 | Integration |
| S01 | Reconcile taxonomy, ranking window, platform/event identity and original capture availability | P00 | Corpus |
| S02 | Historical legality, semantic token/reference closure, reviewed full card/mechanic/test matrix and scope freeze | S01; P01 | Corpus |
| Q01 | Audit every registered featured Izzet main/sideboard ability and interaction; produce explicit qualification blockers | P01 | Reference or card |
| Q02 | Resolve all required Izzet gaps through mechanic/card tickets; finish first complete deterministic matchup acceptance | Q01; relevant tickets | Integration |
| R01 | Triage 15 discrepancy scenarios and separate Dauthi finding against pinned rules; resolve or explicitly dispose each required case | P00; prepare alongside P01 | Reference |
| R02 | Expand applicable upstream dispositions, controlled randomness and meaningful decision/state projections for each ready card family | P01; family contract | Reference |
| C01 | Finish active Veil investigation and implement its reusable prerequisites and card scenarios | P03; active-owner handoff | Rules |
| C02 | Qualify existing Izzet cards one Oracle ticket at a time, reusing current code and evidence | Q01; needed mechanic tickets | Card and reference |
| C03 | Implement remaining selected cards through individual tickets grouped by shared mechanic | P01; P02; each mechanic; final membership from S02 | Card |
| B01 | Audit and extend legal generalist decisions and deck plans using permitted observations; test budget and hidden-information behavior | P03; preparation on existing fixtures | Policy |
| B02 | Qualify supported-deck admission, full sideboard plans, match failures and identical recordings across workers/resume | B01; Q02 for first deck; C03 for full roster | Policy and runner |
| U01 | Complete actual featured-match UI acceptance, missing decision forms and actionable import errors | P03; Q01 for preparation; Q02 for final acceptance | Desktop |
| U02 | Stronger interactive interruption, Wayland/accessibility acceptance, polish and Linux packaging | U01; stable match/session contract | Desktop |
| F01 | Prepare pinned equivalent interactive, graveyard, permanent-heavy and combo workloads; record time, memory and durable I/O | P00; existing fixtures; representative decks as ready | Performance |
| F02 | Establish measured numerical gate; profile demonstrated bottlenecks and preserve trace equivalence for optimizations | F01; qualified representative workloads | Performance and rules |
| A01 | Audit all selected card tickets and required upstream cases; full-roster end-to-end campaigns | S02; C03; R01; R02; B02 | Integration |
| A02 | Final M1–M7 release acceptance, manual client evidence, reproducibility and performance gate | A01; U02; F02 | Integration |

R01 is not satisfied merely by documenting a mismatch. Required unresolved
disagreements remain blockers under the original acceptance contract. Existing
exact matches cover stated projections, not every possible rule interaction.

## Execution waves

### Wave 0 — establish safe parallel work

Integrator completes P00, P03 and the small P02 seam. Worker A handles P01 and
scope review. Worker B prepares Q01 and R01 from frozen evidence. Worker C audits
client/policy gaps against existing fixtures without changing core contracts.
No worker edits the active implementation checkout. Source commits must exclude
regenerable build products while retaining reproducible evidence manifests and
locatable archived evidence. Do not discard untracked existing work.

Exit: all workers share an identifiable source baseline, explicit ownership,
reproducible commands and ready tickets. Avoid waiting for the whole scope freeze
before continuing already confirmed cards.

### Wave 1 — qualify the existing matchup

Integrator/rules owner handles high-fan-out primitives and the active Veil work
when it fits the agreed queue. Worker A continues S01/S02. Worker B qualifies
existing Izzet cards and resolves reference blockers. Worker C improves the
first match's bot/client acceptance, taking one owned subsystem at a time.

Prefer the featured Izzet mirror because real main/sideboard imports, seeded
games, match recordings and resume campaigns already exist. Q01 may overturn
that choice if another selected matchup has substantially fewer qualification
blockers. Choose by missing mechanics and required interactions, not card count
alone. Full sideboards remain in qualification even if the development policy
usually leaves some cards unused.

Exit: a real scoped matchup passes M3 acceptance with a reviewed evidence manifest;
milestone status changes only after the acceptance audit, not after another seed
batch or successful game.

### Wave 2 — expand cards and decks continuously

Keep one rules/integration owner, one card worker, one reference worker and one
rotating scope/product worker within the four-slot limit. After scope closure,
use the freed lane for a second independent card family or product work.
Separate card and reference work can overlap on agreed scenarios; qualification
joins only after both outputs integrate.

Order ready tickets by (1) unlocking the first matchup, (2) unlocking other
nearly complete scoped decks, (3) reusable mechanic fan-out across selected cards,
and (4) independent work that fills an idle lane. Count real main/sideboard usage
and cost uncertainty. Bring difficult required mechanics forward so they do not
all collect at the end. A shared mechanic affecting layers, replacement order,
copies, costs or loops needs a focused rules ticket before dependent card work.

Qualify decks incrementally. Keep unsupported imports rejected. Generalist bot,
client and workload coverage expand with admitted decks instead of waiting until
every card is implemented.

### Wave 3 — qualify the complete release

Run full-corpus campaigns, cross-worker/resume determinism, manual client flow,
packaging and performance qualification in parallel on the same release candidate.
Independent runs may use separate machines/output directories; comparable
performance measurements require controlled hardware and no competing heavy jobs.
Any engine/content change invalidates affected evidence and triggers the relevant
rechecks. Preserve prior checkpoints without silently relabelling them current.

## Integration and validation cadence

Every worker returns a small coherent change, its exact base/head identities,
test commands/results, artifact manifest, API changes and unresolved objections.
One owner promotes global catalogue, recording schema, generated coverage,
STATUS and sealed evidence indices. Workers contribute ticket-local records;
they do not concurrently overwrite those global outputs.

Use isolated build/native-output directories. Bound concurrent Cargo/Maven jobs
to available CPU/RAM; overlap design, implementation and review with heavy tests.
Adding agents that wait on the same saturated compiler does not improve delivery.

Run validation in layers:

1. During implementation: focused rules/card tests, illegal-choice atomicity,
   replay/policy/UI checks for changed choices and affected native scenarios.
2. On integration: formatting, strict Clippy, appropriate workspace/Python tests,
   deterministic catalogue/recording checks and interaction regressions between
   combined features. A schema/observation change requires all consumers checked.
3. On a coherent checkpoint: freeze a tested build; run full preservation and
   evidence-integrity checks and qualification campaigns. Existing required checks
   remain mandatory before promotion. Batch compatible card additions into this
   checkpoint instead of sealing a new full archive after every tiny edit.

If combined changes fail, hold promotion and minimize the regression. Old passed
logs do not qualify a changed source tree. Broad mechanics/schema changes need
broad preservation; a local documentation correction does not.

## Progress and completion measures

Track ready/blocked tickets and their blocker owners; integrated versus qualified
cards; qualified decks/matchups; required upstream cases with dispositions;
unresolved rule disagreements; and integration-cycle duration/failures. Report
confirmed release membership separately from provisional candidates.

Do not infer completion from test count, catalogue definitions, generated metadata
or the earlier rough one-third estimate. The next useful measurement is Q01's
reviewed gap list and S02's scope denominator. Use completed ticket cycle times
and dependency bottlenecks to estimate throughput after the first parallel wave;
no numerical speedup or delivery date is assumed.

Planning completes with this document. Creating external tickets, committing the
working implementation, changing active-thread ownership and launching workers
are execution actions for the next implementation run.

## Sources

- [Original acceptance contract](PLAN_2026_11_14_rust_mtg.md)
- [Latest checkpoint and preserved history](STATUS.md)
- [Card coverage matrix](../data/card-matrix.json)
- [Primary scope](../data/corpus/primary-scope.json)
- [Existing featured matches](MATCHES.md#featured-izzet-match-trials)
- [Gauntlet contracts](GAUNTLET.md)
- [Live client acceptance limits](LIVE_CLIENT.md#verified-scope)
- [Performance evidence and remaining gates](PERFORMANCE.md)
- [Active implementation thread](t3-thread://v2/d53f9984-a955-4ad1-a15f-f4667a425813/a5610c2b-c5d2-4028-a120-ed8514a74b07)

## Owner handoff recorded - November 16

The implementation owner is paused at the user's request. The earlier active-owner reservation is superseded by [the ticket resume checkpoint](../tickets/parallel-implementation/RESUME_2026_11_16.md). P00/P01 and M01/M02/VEIL now carry progress, source references and remaining checks. Assign ownership through P00 before resuming shared changes. No implementation agents were started by the paused owner.
