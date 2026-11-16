# S02 selected pool: proposed, acceptance open

**Historical stage.** Current selected membership, completed semantic/matrix
review, acceptance boundary and reproduction are in [FREEZE.md](FREEZE.md).
Earlier outputs and failures described below remain preserved.

**Historical first-pass report.** The transport diagnosis, scope interpretation,
legality results and missing-reference counts below are superseded by
[the recovery implementation](RECOVERY.md). Original outputs/failures remain
preserved; current output is `data/selected-pool/recovered-proposal/`.

S02 implements offline tooling and publishes a reproducible **proposed envelope**,
not an accepted freeze or a production play catalog. Source base is integrated
P00/P01/S01/P02A (`git` parent of this ticket commit). No engine, registration,
shared matrix/reviews, CARD/mechanic tickets or featured audit was changed.

## Artifacts and reproduction

- `data/selected-pool/proposed/pool.json`: exact identity/variant envelope,
  per-observation inclusion reasons, Oracle/mechanic/test rows, dependency graph,
  rule-defined objects, source hashes and reference revisions.
- `data/selected-pool/proposed/admission.json`: diagnostic results and exact
  normalized main/sideboard quantities for every captured variant.
- `data/selected-pool/proposed/summary.json` and `REPORT.md`: counts and blockers.
- `data/selected-pool/sources/`: raw primary-source HTML and Oracle reference
  response bodies, including all HTTP failures, with acquisition manifests.

```sh
python3 tools/build_selected_pool.py --output /absolute/fresh-directory
python3 tools/build_selected_pool.py --verify data/selected-pool/proposed
PYTHONPATH=tools python3 -m unittest test_selected_pool test_captured_inventory test_card_matrix test_bulk_oracle test_oracle
python3 tools/reconcile_captured_inventory.py --verify data/corpus/s01-reconciliation
git diff HEAD^ HEAD --check -- . ':!data/selected-pool/sources/*.html'
```

Build/verification makes no network requests. Output refuses existing directories.
S01 capture hashes, pinned bulk hash, supplemental response hashes and newly
captured primary-source hashes are checked. Tests, fixture directories, saved
reference evidence and all Rust source files are hashed without executing a
build. Saved test evidence resolves locally or read-only under
`/home/aron/Projects/Magic_AI`; another machine needs those historical files to
reproduce the evidence bindings exactly. Missing evidence remains explicit.
SHA-256 binds bytes, not correctness or certification.

## Results and validation boundary

The envelope contains all 2,577 S01 variants and 1,309 identities. No unresolved
variant or observation is dropped to make the scope smaller. All 4,778 historical
observations retain their S01 inclusion status and reasons. Earlier featured
captures remain bound through the S01 inventory/inputs; they introduce no new
variant. Canonical whole names, reviewed publisher aliases and unambiguous face
aliases resolve to the parent Oracle identity. The integration test verifies exact
quantity-preserving round trips for **every** variant. No captured identity is
unknown in the final admission report.

Dependency discovery yields 143 edges, 80 additional objects and 104 faces. Faces
keep the parent identity plus face index and hash. Recursion follows tokens,
meld parts/results and text-named references, never token/emblem producer
backlinks. Unreferenced combo metadata remains separately visible. Rule-generated
Ring/dungeon discovery is explicit. The Ring emblem (701.54c) and monarch
designation (726.1) have definitions hashed from the pinned Comprehensive Rules;
they are not invented playable Oracle cards or additional deck entries.

There remain **31 unresolved printing/rule-object discovery records**. Exact
source, target printing IDs/names and any available rules definition appear in
`dependencies.missing`. The 23 unique retrieval attempts (including named Ring
and Undercity searches) all returned HTTP 400; raw failures are preserved. There
is no same-name token substitution. Reading all captured individual responses
and the full bulk source did not recover these exact references. The missing
set includes Undercity, helper markers, tokens, and additional named card
printings; generic token/copy/choice/outside-game semantics still require review.
Discovery is deliberately not labeled complete semantic closure. All root
semantic reviews remain pending; no regex result certifies completeness.

All 68 existing mechanic reviews are retained as bounded reviews, alongside
pending rows, original test paths, interaction limits, pinned rules and
XMage/Forge revisions. All 266 distinct referenced test/evidence entries were
available at validation. No passing-test or definition-presence inference
promotes whole-card support.

The 39 focused Python tests pass, including 15 S02 tests. They cover graph
recursion, cycles, token backlinks, missing/ambiguous exact references, faces,
rule-generated objects, illegal/unknown/unqualified admission, invalid quantities,
output overwrite refusal, tamper detection and all-variant identity round trips.
S01 byte verification and S02 byte verification pass. This is not a full Python
suite rerun or native validation. No Cargo, rustc, Maven or Qt build was run.

The new admission helper is an **offline rejection diagnostic**, not wired into
runtime admission. It reports size/quantity/identity, legality and support
blockers and always rejects a proposed envelope, even if someone flips its
acceptance flag. It does not implement companion/construction exceptions or
claim to certify a legal supported list. Existing production behavior is unchanged.

## Historical evidence investigation and exact remaining needs

The ranking DOM, captured acquisition timestamps, roster/widget archives, S01
featured evidence and historical artifact directory were inspected. The only
historical artifact directory with corpus reconciliation evidence was already
represented by the captured inventory. No independent ranking timestamp or
historical publication ledger was recovered. A current website cannot recreate
an unavailable earlier roster. S01's exact selected membership evidence for
2,545 observations remains useful, but does not resolve all other inclusion gates.

New official captures provide dated findings beyond the older February MTR:

- August 10, 2026 announcement: The Fantasticar banned effective August 10.
- October 12, 2026 announcement: no Legacy changes; next scheduled announcement
  November 30. Its body was retrieved successfully even though the web reader
  returned an error for that URL.
- Current official Legacy banned list: no exact candidate-name match. All
  candidate snapshot Legacy statuses are `legal`.

These findings narrow the review; they do not establish event-date legality.
The current banned list is not an effective-dated historical ledger, a scheduled
announcement is not proof against an unscheduled change, and a selected printing's
release date is not necessarily the Oracle identity's first release. We do not
backdate snapshot legality or label candidates historically illegal on a
present-day match. The current-list diagnostic would flag such a match for review.
Raw sources/URLs/hashes are in the manifests; no mutable network data is needed
to regenerate the proposal.

To accept S02, obtain or explicitly resolve:

1. Exact November 14 ranking capture time and the source's rolling cutoff policy,
   plus evidence of list publication/availability at that capture, not just event
   dates or November 15 acquisition times. Reconcile ranking counts vs rosters.
2. Source taxonomy membership and original event/platform evidence for each
   flagged observation. Preserve distinct IDs and every main/sideboard variant.
3. Complete effective-dated Legacy legality/release evidence across October 16–
   November 14, including paper/MTGO availability and any platform divergence;
   evaluate each actual event, rather than substituting a current legal flag.
4. Recover or rules-resolve each exact dependency recorded as missing, then
   review the full semantic closure (including unnamed generated objects,
   copies, choices and outside-game access) and qualify required definitions.
5. Complete card/mechanic/test review and whole-card qualification through the
   owners' lanes. These artifacts cannot substitute for their validation.

Acceptance remains open for **all four S02 criteria**. No empty pool was frozen,
no completeness claim was made, and no historical observation was silently
promoted. This source commit is ready for parent review/integration only.

## Failure preservation

Ticket-local outputs are at `artifacts/s02-validation/` in this isolated checkout.
Keep this directory when integrating; it is ignored by Git. Earlier builds and
admission diagnostics are retained, including the pre-canonical-alias diagnostic,
pre-supplemental discovery and pre-rules proposal. A rule extraction attempt
incorrectly assumed numbered CR headings omit their final period; its traceback
and subsequent failed publish/verification/tests remain in `build-rules.log`,
`publish-final.log`, `verify-final.log` and `focused-final.log`. The extractor now
handles that syntax; corrected generation/verification/tests pass. New HTTP 400
failure bodies are tracked under sources rather than discarded or retried over.
Tracked validation logs mirror all ticket logs. No historical artifact or `.tmp`
file was modified, no subagent/worktree/remote PR was created, and no main merge
was performed.

Raw captured HTML retains upstream trailing whitespace for byte/hash fidelity.
The unrestricted diff whitespace check reports those source lines; the check
excluding immutable HTML snapshots passes. Both results are preserved in the
validation logs.
