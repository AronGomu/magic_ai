# U02 — Recover an interrupted interactive match without freezing the client

## What to build

Make cancellation, window closure and stuck-worker containment reliable during live play and replay export.

Execution lane: Desktop. Status: proposed; implementation and qualification must be checked against the active checkpoint.

## Acceptance criteria

- [ ] Use the same validated session contract for normal play and interruption.
- [ ] Test cancellation during a human choice, worker computation and replay/export work.
- [ ] A stuck worker is contained without fabricating a Magic result or accepting stale input.
- [ ] The UI remains responsive and temporary output is cleaned up; verify normal replay/export still works.

## Blocked by

- [P03 — Verify shared decision contracts across headless and live play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)
