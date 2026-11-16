# U02 — Recover an interrupted interactive match without freezing the client

## What to build

Make cancellation, window closure and stuck-worker containment reliable during live play and replay export.

Execution lane: Desktop. Status: implemented; native and UI acceptance pending exclusive BUILD access (R01 owns the slot).

## Acceptance criteria

- [ ] Use the same validated session contract for normal play and interruption.
- [ ] Test cancellation during a human choice, worker computation and replay/export work.
- [ ] A stuck worker is contained without fabricating a Magic result or accepting stale input.
- [ ] The UI remains responsive and temporary output is cleaned up; verify normal replay/export still works.

## Blocked by

- [P03 — Verify shared decision contracts across headless and live play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)


## Implementation handoff

Implemented from integrated main `30822797` with P03 accepted. See
[U02 implementation and pending checks](../../docs/U02.md) and
[non-native validation receipt](../../docs/u02-validation/receipt.json).

Owns only desktop lifecycle, cancellation, quarantine, replay-load containment,
export cleanup and focused tests. No core rules/targeting/catalogue or card
qualification changes. Existing P03 live assertions remain unchanged. Native
compilation and test execution were prohibited while R01 owns BUILD; no native
or GUI pass/acceptance is claimed. All acceptance boxes remain pending execution.

A stuck thread is isolated from UI publication and prevents replacement live
work; it is not forcibly terminated. UI navigation is bounded to a 250 ms grace
period. Temporary cleanup waits for blocked filesystem calls to return. See U02
for exact checks, expected evidence and remaining limitations.
