# P03 — Verify shared decision contracts across headless and live play

## What to build

Exercise one existing choice through the engine, bot, live client and replay so workers have an executable shared contract and explicit integration ownership.

Execution lane: Integration. Status: proposed; implementation and qualification must be checked against the active checkpoint.

## Acceptance criteria

- [ ] Document prompt/observation/recording compatibility and ownership of shared schemas and registration.
- [ ] A representative legal choice works through bot and human inputs and reproduces in replay.
- [ ] Invalid or stale input leaves state unchanged and inspector visibility does not alter bot observations.
- [ ] Record migration rules for future prompt/schema changes and ticket-local evidence publication.

## Blocked by

- [P00 — Establish a reproducible baseline for isolated agent work](p00-establish-a-reproducible-baseline-for-isolated-agent-work.md)
