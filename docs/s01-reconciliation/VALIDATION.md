# S01 validation and integration handoff

Source baseline: `a317aa7e`. Branch: `t3/reconcile-legacy-list-inventory`.
Implementation scope: new deterministic offline inventory tooling/tests, new
inventory/report and S01 ticket only. No native build or release qualification.

## Results

- 4,778 captured corpus observations; 4,641 deduplicated submissions;
  2,577 distinct normalized main/sideboard variants; zero normalization failures.
- All 20 earlier featured captures match the later same-publisher deck IDs and
  normalized payloads. Their original provenance and archive/export verification
  are retained separately; none introduces an additional normalized variant.
- 16 evidence-verified cross-source event groups. One conflicting-list review
  remains preserved in `union.submission_review`; it is not silently corrected.
- 2,545 primary observations have exact selected source-ID membership evidence.
  No content-only taxonomy decision is promoted to source membership.
- Zero secondary archive verification failures. Inventory binds 7,130 input files
  by SHA-256, including earlier featured evidence.
- All 4,778 corpus observations and all 20 early observations have explicit
  unresolved dispositions. The exact rolling ranking boundary/time and historical
  publication availability cannot be recovered from these captures. Provisional
  nonselected signatures retain their original reasons without final exclusion.

Validation commands (offline, no Cargo/Maven/native build):

```sh
python3 -m py_compile tools/reconcile_captured_inventory.py
python3 -m unittest discover -s tools -p 'test_captured_inventory.py'
PYTHONPATH=tools python3 -m unittest test_captured_inventory test_normalized_corpus test_event_reconciliation test_taxonomy test_goldfish test_goldfish_audit test_corpus
python3 tools/reconcile_captured_inventory.py --output artifacts/s01-reconciliation-validation/rebuild-with-featured
python3 tools/reconcile_captured_inventory.py --verify data/corpus/s01-reconciliation
git diff --check
```

The 11 new tests and 31 existing focused corpus tests pass (42 total). This is
not the full Python suite, which belongs to P01. The initial test attempt failed
because its mocked report omitted `reason_counts`; the fixture was corrected.
The original traceback remains in `validation-logs/tests-first.log`; no failed
attempt was removed. Later logs record the passing tests. No product behavior
was changed in response to that fixture failure.

Byte-for-byte rebuild verification passed for the final inventory and report
(`validation-logs/verify-featured.log`, exit zero).

Verification rebuilds from captured inputs and compares both inventory/report
bytes, without timestamps or checkout paths in the generated output. Output
creation refuses an existing directory. Self-review: no out-of-scope edits or
qualification promotion; no independent reviewer was launched, per assignment.

## Exact evidence paths and preservation

Tracked, cherry-pickable outputs in this checkout:

- `data/corpus/s01-reconciliation/inventory.json`
- `data/corpus/s01-reconciliation/REPORT.md`
- `docs/s01-reconciliation/validation-logs/`

New ignored output root (copy separately before deleting the T3 checkout):
`/home/aron/.t3/worktrees/Magic_AI/t3-a3f11115-6e0bf6af213fb7c8/artifacts/s01-reconciliation-validation/`.
It retains initial inventory generation, expanded featured generation, initial
and later test logs, and the byte-verification logs. The final tracked outputs
are copied from `rebuild-with-featured/`. The earlier initial inventory was moved
to `initial-inventory/` within this fresh ticket-specific root, not discarded.

Historical artifacts and `.tmp` at `/home/aron/Projects/Magic_AI` were left intact.
The source captures needed for this ticket were already committed under `data/`
and `docs/`; no symlinks, old-evidence edits or network fetching were necessary.
No shared evidence seal, card matrix, card review, reference qualification, engine,
global status, backlog README, S02 pool or other ticket was modified.

Integration owns acceptance, cherry-picking and promotion. No remote, PR or merge.
