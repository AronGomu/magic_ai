# P01 — Reconcile card implementation and qualification coverage

## What to build

Produce an auditable coverage report that reflects existing code and sealed evidence rather than stale pending records.

Execution lane: Corpus. Status: proposed; implementation and qualification must be checked against the active checkpoint.

## Acceptance criteria

- [ ] Reconcile definitions, Oracle identities, card reviews and completed upstream dispositions, including Supplier, radiation and Zulaport/devour.
- [ ] Report implementation, qualification, provisional membership and remaining interactions separately.
- [ ] Preserve existing discrepancies and evidence provenance; do not promote a card solely because a definition or passing scenario exists.
- [ ] Regenerate coverage deterministically and verify that existing deck admission remains unchanged.

## Blocked by

- [P00 — Establish a reproducible baseline for isolated agent work](p00-establish-a-reproducible-baseline-for-isolated-agent-work.md)

## Progress handed off - 2026-11-16

Partial reconciliation is complete locally, not sealed as a new full checkpoint. Seven original mill/radiation/Zulaport methods now link to matching Rust recordings and both native comparisons in `data/references/completed-mill-death-ledger.json`. Supplier's stale review/fixture metadata was reconciled and the matrix regenerated. Verification confirms all 1,308 other candidate rows and runtime sources unchanged; all 68 reviews remain bounded. Three focused reconciliation tests pass.

Do not repeat these mutations. Read [the resume checkpoint](RESUME_2026_11_16.md) and `artifacts/coverage-reconcile-local/verification-first.json`, then finish the broader P01 audit. Run the full Python suite and create a new evidence index before sealing. No discrepancy or whole-card/deck gate was cleared.
