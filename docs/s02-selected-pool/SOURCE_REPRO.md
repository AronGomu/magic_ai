# S02 integrated-source reproducibility correction

Integrated main: `f2db91a65cb4b2de9da7d76b1833c98a8bc8e8e9` (fast-forwarded into
the existing S02 branch). No native build or runtime change was made by this fix.
C03 publication `11d50c9434802ea96a3c4bfe6c3de5860db86a09` remains unmerged
and unmodified in its own checkout.

## Defect and evidence boundary

The recovery pool intentionally hashes the source/test evidence used during its
review. The freezer incorrectly compared all those historical hashes against
mutable current files. P02B/P02C/P03 integration legitimately changed 11 pinned
Rust files, beginning with cantrip `a4f8f5...` versus current `d92f6b...`.
C03's failure and all eleven exact pairs are preserved in
`source-repro/c03-failure.json`; the same failure was reproduced after merging
main in `before-fix.log`.

Historical membership/Oracle/mechanic/test review must be reproducible without
asserting that current runtime source is unchanged. The fix follows P02C's
historical archive-verification separation. It does not rewrite an old expected
hash, skip a mismatched source, or label current code qualified by old tests.

## Committed historical source bindings

`data/selected-pool/source-baselines/manifest.json` records:

- Recovery source identity: commit `3c12f2e40548c081e729d65222eef41bb062bb86`,
  all 228 indexed `crates/` and `tools/` inputs with original SHA-256, original
  Git blob identity and an explicit committed content-addressed snapshot path.
- Freeze source identity: commit `d063ebf58ee9780a41e7c0004d297d069e1ed185`,
  the two original freezer/test source inputs and their exact bytes.
- Original recovery artifact identity and original frozen pool identity. The
  original freeze input-hash mapping is separately preserved in
  `freeze-inputs.json` with its original commit/pool hash.

Every snapshot was extracted from its stated commit with `git show`; extraction
verified that its bytes equal the **unchanged** expected hash already in the
historical artifact. The snapshots are committed files, not symlinks to current
sources and not references requiring historical artifacts on another machine.
Offline regeneration needs no Git executable/history or native binary.

`tools/selected_pool_sources.py` pins both manifests' hashes and baseline commits,
checks the exact logical binding sets, and verifies **every** snapshot against
both SHA-256 and Git blob identity. It fails for missing bytes, modified bytes,
changed manifest/hash/binding/commit, or missing logical entries. It never falls
back to a live source, even if the live file happens to match. Corpus, Oracle,
rules and acquisition inputs still verify their original expected live-file
hashes; altered corpus/rules inputs are tested failures.

The freezer's original `input_hashes` retain their historical meaning and exact
values. In particular, its own old source hash identifies the reviewed original
source bytes, not the implementation of this corrected regenerator. The latter
has a separate current identity report. No artifact is relabeled as having run
on current runtime source.

## Current source identity and honest gaps

`--audit-current /fresh/report.json` writes a separate read-only source inventory:

- Verified historical commits, snapshot manifest identity and original pool hash.
- Every current Rust source and Cargo manifest/lockfile hash, plus an aggregate
  `current_source_inventory_sha256`. This is explicitly **not** the runner's
  `engine_source_hash` and not evidence of a native build.
- All 11 changed historical runtime paths and both hashes, exactly matching
  C03's report; seven additional current Rust files; other current manifest
  metadata that was never part of the old Rust evidence set.
- Hashes of the corrected regenerator/verifier and tests.
- Explicit historical-evidence applicability limits and no qualification grant.

`--strict-current` remains fail-closed when historical Rust paths differ or
additional Rust files exist. Its expected rejection is retained in the logs.
This optional check is distinct from deterministic historical pool regeneration.
Current source gaps are **not** silently resolved by P02C's source migration:
downstream C03/A01 and native qualification must use the appropriate current
source identity/evidence. The 65 bounded matrix reviews remain exactly the old
bounded evidence, and all whole-card qualification flags remain false.

## Invariance and C03 compatibility

All six `data/selected-pool/frozen/` files are unchanged, byte-for-byte, both from
commit `d063ebf5` and in a fresh regeneration. All prior pool/proposal/index
artifacts and expected hashes remain intact. `source-repro/invariance.json`
records each original/current/rebuilt agreement, the 11-pair comparison and
count invariance:

- 745 selected playable identities; 67 dependency objects; 812 reviewed rows.
- 1,595 variants; 1,294 reviewed paragraphs; 96 semantic edges; 36 faces.
- All 4,778 observation dispositions unchanged, including 1,111 unresolved
  candidates outside the selected subset.
- No membership, matrix evidence, primitive prerequisite, qualification or
  schema change.

**C03 regeneration notice:** frozen schema remains 1 and the existing `build()`
return shape and six output files remain unchanged. No C03 pool/dispositions/Q01
input hash changes; no backlog/ticket regeneration is required because of this
fix. C03's integrated validation/evidence should be rerun after merging the fix
and include the newly committed snapshot directory. Its publication files and
owners were not edited. Optional new CLI flags only write fresh audit receipts;
they do not add fields/files to the frozen artifact.

The unmerged C03 tests were run read-only using its checkout on `PYTHONPATH`
with the corrected local S02 verifier, alongside Q01 and all focused S02 tests.
All 95 tests pass. The S02-only focused suite passes all 77 tests. No tests from
the C03 checkout write its publication files; generated test outputs use temporary
directories. The expected mocked HTTP429 diagnostic is an existing test fixture.

## Commands and preserved evidence

```sh
python3 tools/freeze_selected_pool.py --output /absolute/fresh-directory
python3 tools/freeze_selected_pool.py --verify data/selected-pool/frozen
python3 tools/freeze_selected_pool.py --verify data/selected-pool/frozen --audit-current /absolute/fresh-report.json
# Intentionally rejects integrated runtime drift; not an acceptance pass:
python3 tools/freeze_selected_pool.py --verify data/selected-pool/frozen --strict-current
PYTHONPATH=tools python3 -m unittest test_selected_pool_sources test_selected_pool_freeze test_selected_pool test_selected_pool_recovery test_captured_inventory test_card_matrix test_bulk_oracle test_oracle
```

Ticket-local ignored attempts, initial failure, earlier/final passing logs,
strict-mode rejection, fresh rebuilt output and identity reports are in
`artifacts/s02-source-repro/` in this checkout. Tracked evidence is
`docs/s02-selected-pool/source-repro/`. Keep ignored run evidence when integrating.
Original historical `/home/aron/Projects/Magic_AI/artifacts` and `.tmp` were not
modified. No Cargo/rustc/Maven/Qt/native build, new worktree/subagent, remote PR,
merge into main, C03 publication edit or qualification promotion was performed.
