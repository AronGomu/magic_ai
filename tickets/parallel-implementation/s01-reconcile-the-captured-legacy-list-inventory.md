# S01 — Reconcile the captured Legacy list inventory

## What to build

Produce a reviewed list inventory that distinguishes qualifying lists from excluded or unresolved candidates.

Execution lane: Corpus. Status: implemented for integrator review; missing historical evidence remains explicitly unresolved.

## Acceptance criteria

- [x] Reconcile ranking dates and capture availability, taxonomy, paper/MTGO platform and event identities.
- [x] Deduplicate submissions while retaining every distinct main/sideboard variant and provenance.
- [x] Every exclusion or unresolved case has a recorded reason; repeated processing produces identical results.

## Blocked by

- [P00 — Establish a reproducible baseline for isolated agent work](p00-establish-a-reproducible-baseline-for-isolated-agent-work.md)

## Implementation and acceptance boundary — 2026-11-16

Started from committed `a317aa7e` in the T3-provided isolated branch
`t3/reconcile-legacy-list-inventory`. No shared seals, engine, card matrix,
reference qualification, other tickets, or S02 pool were changed. No native
builds, network acquisition, additional agents, worktrees, or PR were launched.

- `tools/reconcile_captured_inventory.py` revalidates archived ranking DOM order,
  exact source IDs, intended calendar dates, primary widget/roster fidelity,
  secondary main/sideboard payloads, verified original-event links, taxonomy
  dependency hashes, and earlier featured-list captures.
- `data/corpus/s01-reconciliation/inventory.json` retains raw observations,
  normalized variants/submissions, event review, early featured payloads,
  per-observation reasons, capture timestamps and input hashes.
  `data/corpus/s01-reconciliation/REPORT.md` describes policy and reproduction.
- `tools/test_captured_inventory.py` covers source-order determinism, aliases,
  separate events, distinct sideboards, duplicate provenance, normalization
  failures, missing archives, capture timing, provisional exclusions, anomalies,
  early/later variant differences, date exclusion and overwrite refusal.

Acceptance means complete, repeatable **disposition accounting for the captured
inputs**, including honest unresolved outcomes. It does not assert that missing
historical facts were recovered: the source's precise rolling boundary and
ranking capture time are unverified; later captures do not prove earlier
availability; provisional content signatures do not prove exact source taxonomy;
unsupported event aliases remain separate. Provisional exclusions remain
unresolved rather than being invented as final exclusions. No historical list
qualification, all-variants completeness, legality or final pool freeze is claimed.

See `docs/s01-reconciliation/VALIDATION.md` for checks, retained failure evidence,
exact output paths and integration instructions. Original evidence at
`/home/aron/Projects/Magic_AI` was read only; all new outputs are ticket-specific.
