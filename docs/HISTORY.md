# Historical implementation checkpoints

This is a preserved historical log. Counts, running process handles and pending
work below are superseded by STATUS.md.

# Implementation status

The full M1–M7 plan remains the acceptance contract. None of its completion gates
has passed. This document distinguishes useful foundations from completed milestones.

## Current verified checkpoint

- Paper collection completed: 740 published decks across 115 events; archived
  pages re-parsed offline to verify every requested deck identity and card count.
- Combined candidate corpus: 2,218 event submissions, 1,690 Oracle-normalized
  variants, no acquisition gaps or unresolved card names. There are 310 source
  archetype labels awaiting taxonomy review; selected release scope is not frozen.
- 1,228 published card names resolve to 1,222 Oracle identities plus 113 referenced
  identities. Semantic dependency closure and historical legality remain unverified.
- Original XMage LightningBoltTest: six passed, zero failed/errors/skipped.
  Versioned XML and source-linked dispositions are preserved. This does not prove
  Rust implementation or differential agreement.
- 29 Rust tests, 24 Python tests and strict Clippy pass. Scenario schema v2 adds
  explicit checkpoint assertions; v1 recordings are intentionally incompatible.
- Prior paper/XMage exec handles listed below have completed successfully.

## M1 — in progress

Preserved the ranking, 20 featured lists, 301-name initial inventory, interview,
and research with source checksums. Acquired 1,493 published MTGO lists across
55 Deck Scout events (1,061 unique text-normalized variants). Collector checked
all displayed per-event deck counts and reached the start-date boundary.
Original selected-archetype mapping remains unset intentionally.

Oracle acquisition covers the union of original fixtures and newly recovered
MTGO lists. Its cached-response normalizer can resume after interruption.
Accessible paper sources have been found, including MTGTop8; acquisition and
ranking reconciliation remain. All-variants completeness is false.

Required: paper acquisition, event/submission deduplication across sources,
reviewed archetype taxonomy, date/ranking reconciliation, historical legality,
Oracle face aliases, semantic token/reference closure, card/mechanic/test matrix.

## M2 — initial infrastructure

Rust workspace builds; zone-scenario replay and strict deck import tests exist.
Original reference revisions are preserved in data/reference-engines.json.
The original six-method XMage Lightning Bolt suite passes. A project-owned Java
adapter runs six shared player/creature-damage cases; their final normalized state agrees
with Rust. Intermediate legal-decision comparisons, Forge adapters and warm
equivalent-workload Java benchmarks remain pending.
The replay engine identifier is a protocol label; source/build/content hashes
must be added before recordings can qualify for M3 acceptance.

## M3–M7 — not complete

Core primitives allocate fresh identities on zone change, reject invalid
transitions without mutation, and keep hidden cards out of actor observations.
A controlled rules slice implements priority, explicit mana payment and
player-damage instant resolution. Complete turns, combat,
triggers, continuous effects, mulligans and any supported full matchup remain
unimplemented.

Policy has a budget and typed opening-choice contract, not a generalist bot.
Runner has scenario commands, not persistent match workers, cancellation,
verified atomic receipts, resume, sideboarding or best-of-three matches.
Desktop has a replay presentation model, not the requested Linux client.
No performance qualification or release claim is made.

## Next work

1. Reconcile the 310 source archetype labels with the selected top 20 and freeze coverage.
2. Reconcile ranking dates, event identities, historical legality and semantic dependencies.
3. Build card/mechanic/test coverage gates using the normalized union.
4. Run Forge and additional applicable XMage tests from the pinned sources.
5. Extend neutral scenarios with assertions and controlled randomness; build adapters.
6. Implement the smallest fully supported real scoped matchup, then expand cards,
   workers, bot, Linux client and measured release qualification as the plan requires.

## Verified checks

13 Rust tests and 4 offline corpus tests pass. Strict Clippy passes. CLI
scenario execution produced four checkpoints and replay verification passed.
The official Comprehensive Rules effective November 6, 2026 are archived in
data/rules with their source URL and SHA-256 digest.

## Oracle acquisition interruption

The initial normalizer was terminated (exit 143). Cache inspection found 881
HTTP 429 name responses; the earlier script had incorrectly continued on rate
limits. It also expanded token backlinks into unrelated records. The corrected
normalizer stops on HTTP 429, honors cached cooldowns, checkpoints atomically,
and follows forward references only. Offline reconstruction recovered 96 of
963 requested names and 114 objects. Acquisition remains incomplete, with
missing responses explicitly recorded in data/oracle/catalog.json. Two new
regression tests verify fail-stop behavior and network-free offline assembly.

## Bulk Oracle normalization

Replaced individual name lookup acquisition with an archived Scryfall Oracle
bulk snapshot published 2026-11-14T22:02:04.457+00:00. Its 39,295 records remain
available for catalog metadata without claiming playability. All 963 current
fixture/MTGO names resolve to 962 identities. Forward all_parts dependencies
are resolved using bulk records and 22 additional exact reference requests.
The bulk catalog records provenance, explicit edges, and reviewed corrections
for Lorien Revealed and the two different Pick Your Poison cards.

This finishes name acquisition for the current input inventory, not M1: paper
lists, taxonomy reconciliation, historical legality and semantic dependency
closure remain. The old partial catalog is retained as acquisition history;
data/oracle/bulk-catalog.json is the current normalization artifact.
Seven bulk-normalization tests, two acquisition tests and four corpus tests pass.

## Paper collection and reference-engine preparation

The MTGTop8 collector exhausted 17 pages of the source two-month index and
selected 115 paper events in the frozen date window. Per-deck acquisition is
still running; data/corpus/mtgtop8/inventory.json is atomically checkpointed.
Deck counts are checked against each page, and event roster coverage is retained.
The parser uses the site-declared ISO-8859-1 encoding. Four archived-page parser
tests pass. This does not settle source taxonomy or all-variants completeness.

Both upstream engines were cloned under .tmp/references and checked out at the
plan revisions. Source inventories are saved under data/references: 268 Forge
and 2,295 XMage Java test-source files. Lexical disabled-test markers occur in
15 and 78 files respectively; these are review candidates, not final test counts
or applicability decisions. Original license files are preserved alongside them.

Maven 3.9.11 is installed project-locally, with a verified SHA-512 download
record in data/maven-toolchain.json. The first original XMage LightningBoltTest
reactor build is running; its log is artifacts/reference-tests/xmage-lightning-bolt.log.
No upstream test pass has yet been established. Java available here is OpenJDK 27.

Active exec handles at this checkpoint: paper collector 47034; XMage test 17772.
Poll these handles or verify process termination before restarting either job.

## First rules differential slice

Shared testDamageOpponent/testDamageSelf scenarios now execute in Rust and in
the pinned XMage engine. Final life, hand, graveyard, battlefield/tapped status
and stack size agree, and Rust replays verify. Rules recordings bind source,
lockfile and immutable definitions. The Java adapter compares final projections
only; it does not export all intermediate legal choices. See docs/SCENARIOS.md.
Additional regression tests cover illegal-action rollback, response ordering,
priority retention, explicit generic payment, lethal damage and phase boundaries.
No card or deck is promoted to validated/playable based on these narrow checks.

## Creature damage differential extension

All six LightningBoltTest scenarios now run through the shared adapter and Rust,
with matching final state including creature power/toughness and marked damage.
Tarmogoyf grows after the spell reaches the graveyard and survives its damage;
a second Bolt kills Craw Wurm. Tests also reject noncreature targets without
mutation and ensure a dead target is not reacquired under its graveyard identity.
Rules scenario/recording schema is now 2. The broader card implementation and
legal-decision differential gates remain incomplete. 29 Rust tests and Clippy pass.

The initial Forge launch failed because its .mvn settings path is relative to
the working directory; that log is preserved as forge-settings-path-failure.log.
The corrected GameSimulationTest and ManaCostBeingPaidTest reactor run starts
from the pinned Forge checkout and is active under exec handle 21224.
Its log is artifacts/reference-tests/forge-simulation.log; no result claimed yet.


## 2026-11-15 — turn/combat checkpoint

Goldfish collector session 10300 stopped at a published 57-main/14-sideboard list
(8016122). The parser now preserves and flags source-size anomalies, and session
22482 resumed from verified archives. Original Melee source review returned 403;
no quantities have been invented. Corpus freeze remains pending.

The shared core gained continuous controlled turns, basic combat and casting,
transactional turn prompts, cleanup and draws. Fourteen focused tests, a 256-case
generated combat test and a cleanup/hidden-information regression were added.
Original XMage combat baseline: 22 passing cases. One first-strike scenario now
agrees across Rust/XMage/Forge and verifies with recording schema 4. Forge adapter
setup failures (unused imports, then a developer phase setter that cleared combat)
were corrected; logs are retained under `artifacts/reference-tests`. These were
project adapter failures, not original upstream baseline failures.

Verification at this checkpoint: 56 Rust tests, 45 Python tests, strict Clippy;
six damage comparisons and one first-strike comparison pass. No M1–M7 milestone
completion or whole-card/deck support is claimed. Next implementation work is
opening/mulligan flow and more reusable scoped-card mechanics.


## 2026-11-15 — opening-flow checkpoint

The core now initializes hands from explicit shuffle outcomes and implements London
mulligan declarations, redraws, ordered bottom choices, forced zero-card keep and
transition to the first upkeep. Both players declare before either redraws. Random
tape consumption rolls back with invalid/failed transitions. The development
opening policy now uses authoritative prompts instead of a duplicate validator.

Rules input schema 4 adds opening setup; recording schema 5 binds the new source
and records opening prompts. Rust opening replay verifies. Existing six damage
and one combat comparisons still pass. Original XMage LondonMulliganTest (7) and
Forge OpeningHandTest (13) pass, archived separately; opening differential work
is unfinished. Verification: 66 Rust tests, strict Clippy, 46 Python tests.

Goldfish collection remains live (session 22482), with 1,900/2,545 decks at this
checkpoint. Union assembly now retains anomaly and platform/capture review flags
and checks primary completeness against actual counts. No M1–M7 gate has passed.


## 2026-11-15 — resumable spell resolution

Added draw/look/order/keep/shuffle instructions, private resolution prompts and
transactional choices for controlled Brainstorm, Ponder and Stock Up fixtures.
Failed draws are checked after the complete spell resolves. Counterspell now
validates and removes stack targets; regressions cover countering a counter and
losing a target. Rust-only Ponder replay uses input schema 5 and recording schema 6.
No cantrip/counterspell differential or whole-card certification is claimed.

Verification: 76 Rust tests and strict Clippy pass; existing six damage and one
first-strike comparisons refreshed. The collector was terminated at 2,034 lists
and later interrupted at 2,142. Session 91954 resumes verified archives; 2,183 lists
are recovered at this checkpoint. Partial files rebuild from cache during resume,
so temporary lower progress counts do not indicate deletion of archived responses.


## 2026-11-15 — counterspell reference and primary-source audit

Counterspell countering Lightning Bolt now agrees across Rust/XMage/Forge, bringing
shared final-projection cases to eight. Original XMage CounterspellTest's four
methods passed separately; split spells/copies remain unsupported. Reference
receipts and regression tests distinguish counter, combat and damage families.
The source-linked XMage baseline ledger now contains 39 executions; Forge has 138.

An offline primary audit verified 2,361 acquired list archives against roster and
checkpoint fields. Acquisition continues in session 91954. The audit preserves the
57-main-card anomaly and does not certify frozen release scope. Verification is
76 Rust tests and strict Clippy, plus 49 Python tests. No milestone gate has passed.


## 2026-11-15 — expanded candidate work matrix

Replaced the stale featured-only card matrix with a reproducible, input-hashed
inventory of all 1,222 normalized candidate identities plus 113 metadata references.
Rows preserve aliases, Oracle text/faces, snapshot legality and variant/submission/
source links. Mechanic review and whole-card validation remain pending. Two builder
regressions cover alias/provenance preservation and stale/missing/inconsistent data.
Primary collection remains live in session 91954, passing 2,450/2,545 lists.


## 2026-11-15 — primary acquisition completed

Session 91954 completed successfully: all 2,545 primary roster lists recovered.
The full offline audit passed against the final inventory hash; no membership
mismatches. Added two explicit accent aliases and fetched two unresolved token
references. Expanded catalog: 1,319 published names → 1,309 Oracle identities plus
119 reference identities, zero unresolved names/references. Expanded union: 4,751
source submissions / 2,577 variants, no acquisition gaps or normalization failures.
These submission counts retain unreconciled cross-source duplicates.

Regenerated taxonomy and card matrix. Taxonomy: 2,046 selected variants, 198 excluded,
333 needing review. Primary platforms: 1,398 MTGO, 1,147 unverified. Historical
capture availability, source anomaly, platform/event identity, legality, semantic
closure and mechanic review remain required; M1 is not complete.


## 2026-11-15 — restored typed-land build

Conflicting shared-file edits left duplicate then missing typed-land definitions.
Consolidated the current core around one `TypedLand { types }` representation and
`mana_prompt`/`TapLand` choice interface. Added all ten original duals as controlled
fixtures and tests for their twenty color choices, atomic rejection, tapping once
and paying for Brainstorm. Existing eight differential projections were refreshed.
Full scoped deck play and all release milestones remain incomplete.


## 2026-11-15 — self-play mana staging

Connected ControlledPolicy/runner source selection to authoritative mana prompts,
with own-hand cost-based color choices and fixed work accounting. Unified explicit
mana activation for basic and typed lands. Added autonomous/repeated cantrip games
for four blue duals and a regression proving an exhausted color-choice budget does
not mutate game state. 85 Rust tests, strict Clippy and all eight existing
reference comparisons pass. Full scoped matchups remain unfinished.
