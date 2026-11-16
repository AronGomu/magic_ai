# P01 — Reconcile card implementation and qualification coverage

## What to build

Produce an auditable coverage report that reflects existing code and sealed evidence rather than stale pending records.

Execution lane: Corpus. Status: implemented; pending parent review. Qualification remains unchanged.

## Acceptance criteria

- [x] Reconcile definitions, Oracle identities, card reviews and completed upstream dispositions, including Supplier, radiation and Zulaport/devour.
- [x] Report implementation, qualification, provisional membership and remaining interactions separately.
- [x] Preserve existing discrepancies and evidence provenance; do not promote a card solely because a definition or passing scenario exists.
- [x] Regenerate coverage deterministically and verify that existing deck admission remains unchanged.

## Blocked by

- [P00 — Establish a reproducible baseline for isolated agent work](p00-establish-a-reproducible-baseline-for-isolated-agent-work.md)

## Progress handed off - 2026-11-16

Partial reconciliation is complete locally, not sealed as a new full checkpoint. Seven original mill/radiation/Zulaport methods now link to matching Rust recordings and both native comparisons in `data/references/completed-mill-death-ledger.json`. Supplier's stale review/fixture metadata was reconciled and the matrix regenerated. Verification confirms all 1,308 other candidate rows and runtime sources unchanged; all 68 reviews remain bounded. Three focused reconciliation tests pass.

Do not repeat these mutations. Read [the resume checkpoint](RESUME_2026_11_16.md) and `artifacts/coverage-reconcile-local/verification-first.json`, then finish the broader P01 audit. Run the full Python suite and create a new evidence index before sealing. No discrepancy or whole-card/deck gate was cleared.

## Completed P01 audit — 2026-11-16

Completed from committed baseline `a317aa7e`, preserving the already-reconciled
Supplier/mill/radiation/Zulaport metadata without repeating mutations. The
read-only coverage audit separates 104 source-registered turn definitions, 301
provisional names, 1,309 candidate identities, 68 bounded reviews, qualification
evidence and remaining interactions. All other 1,308 candidate rows are unchanged.

See [P01 coverage report](../../docs/coverage/P01.md) for reproducible commands,
limits, preservation and admission details. Fresh evidence is isolated in
`artifacts/p01-coverage-reconcile/`. The new schema-41 index
`artifacts/p01-coverage-reconcile/coverage-reconcile-evidence.json` preserves all
9,266 previous seal entries, including four archived originals, and is explicitly
pending integrator promotion. Runtime hashes and 329/314/15 native counts plus
the separate XMage Dauthi chooser finding remain unchanged. No Rust, Cargo, Maven
or native builds were run. Historical 620 Rust tests are retained, not rerun.

Both read-only verifiers pass; matrix regeneration and repeated coverage output
are deterministic. All 20 featured decks reject identically under archived/current
diagnostic admission catalogs using the pinned frozen runner. The full 319-test
Python suite passes in a fresh final log; earlier failed audit attempts remain
in the same evidence directory. No whole-card/deck qualification or M1–M7 gate
is promoted. Parent review/integration remains required; no remote or PR exists.
