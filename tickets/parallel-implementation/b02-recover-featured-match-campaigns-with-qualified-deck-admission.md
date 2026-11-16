# B02 — Recover featured-match campaigns with qualified deck admission

## What to build

Run the first qualified matchup as reliable whole-match jobs across worker counts, cancellation and resume.

Execution lane: Policy and runner. Status: proposed; implementation and qualification must be checked against the active checkpoint.

## Acceptance criteria

- [ ] Admit only qualified/legal registered cards and validate the whole sideboard pool.
- [ ] Compare complete canonical recordings across repeated runs, worker counts and interrupted/resumed campaigns.
- [ ] Atomic receipts reject duplicate or changed-input resume hits.
- [ ] Match/game outcomes and technical incidents remain separate and every requested job is accounted for.

## Blocked by

- [B01 — Play the featured matchup with legal generalist decisions](b01-play-the-featured-matchup-with-legal-generalist-decisions.md)
- [Q02 — Qualify the first complete deterministic featured matchup](q02-qualify-the-first-complete-deterministic-featured-matchup.md)
