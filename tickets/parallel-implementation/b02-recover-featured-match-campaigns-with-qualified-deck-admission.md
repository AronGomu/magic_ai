# B02 — Recover featured-match campaigns with qualified deck admission

## What to build

Run the first qualified matchup as reliable whole-match jobs across worker counts, cancellation and resume.

Execution lane: Policy and runner. The campaign infrastructure is implemented and
validated with a project-authored development fixture. The first qualified
featured campaign remains pending Q02.

## Acceptance criteria

- [ ] Admit only qualified/legal registered cards and validate the whole sideboard pool.
- [ ] Compare complete canonical recordings across repeated runs, worker counts and interrupted/resumed campaigns.
- [ ] Atomic receipts reject duplicate or changed-input resume hits.
- [ ] Match/game outcomes and technical incidents remain separate and every requested job is accounted for.

## Blocked by

- [B01 — Play the featured matchup with legal generalist decisions](b01-play-the-featured-matchup-with-legal-generalist-decisions.md)
- [Q02 — Qualify the first complete deterministic featured matchup](q02-qualify-the-first-complete-deterministic-featured-matchup.md)

## Infrastructure validation

- `qualified-match-gauntlet` uses the existing live admission gate in the
  scheduler and workers. A test-only catalog exercises registration failures for
  a card on the second player's sideboard with no plan to use it, size and copy
  limits, and missing runtime definitions. Production validation criteria are
  unchanged.
- Campaign identity binds the match input, play catalog, executable, engine and
  content. Receipt replay rejects changed or duplicate evidence. A no-replace
  publication test covers interruption after the commit link but before staged
  name cleanup.
- The two seed-2 chooser jobs in the existing forest-creature fixture match the
  complete standalone recording bytes across fresh one-worker runs, a two-worker
  run, and explicit cancellation after one committed match followed by resume.
  Completed-campaign resume verifies both receipts without issuing jobs.
  Cancellation and technical incidents are accounted for separately from wins
  and draws.

The [validation receipt](../../docs/b02/validation-receipt.json) pins the
implementation and fixture hashes, exact commands and logs, campaign summaries,
recording hashes and the serial BUILD release probe. Tests used headless Rust and
worker stdin/stdout with host display variables unset. No desktop workspace,
global input or focus interaction was used. Existing featured fixtures and their
historical evidence retain their recorded scopes. The test catalog establishes
admission behavior only. Q02 must supply the qualified featured catalog before
running the featured campaign.
