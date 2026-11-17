# U02 — Recover an interrupted interactive match without freezing the client

## What to build

Make cancellation, window closure and stuck-worker containment reliable during live play and replay export.

Execution lane: Desktop. Status: implemented and compiled; bounded host handling validated. Full acceptance pending stuck-thread containment review and isolated native-window checks. BUILD released.

## Acceptance criteria

- [x] Use the same validated session contract for normal play and interruption.
- [x] Test cancellation during a human choice, worker computation and replay/export work.
- [ ] A stuck worker is contained without fabricating a Magic result or accepting stale input.
- [ ] The UI remains responsive and temporary output is cleaned up; verify normal replay/export still works.

## Blocked by

- [P03 — Verify shared decision contracts across headless and live play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)


## Implementation handoff

U02 commit `cee898e1` merged accepted M01/schema42 main `df9f1fba` without
conflicts, then focus-policy main `872abbc6` (documentation only). Source commit
`1b8b3a9debe1c23ed32d92d44c65bd7246268d5a` passed 62 focused native test
executions, formatting and strict workspace/all-target Clippy with GUI tests.
The current Rust hashes match that tested source. P03, M01 Worker exports and
M01 target forms pass; ordinary/rejected-inspected export pairs remain identical.

The two checked criteria cover revision-validated human input and native host
computation/export interruption gates. The other criteria remain open for full
acceptance: a quarantined thread cannot publish stale choices or accumulate
replacement workers, but retains CPU/memory if it never returns; new live work
then requires exit/restart. Temporary cleanup is proven on ordinary writable
filesystems, waits on blocked calls, and ignores removal errors in Drop.

Read [U02](../../docs/U02.md), [native receipt](../../docs/u02-native-validation.json),
and [test focus policy](../../docs/TEST_FOCUS_POLICY.md). Focus-safe GUI reruns
passed 14 tests with a private empty runtime, offscreen egui/WGPU rendering and
application-local AccessKit input, no inherited host display/session endpoints,
and no compilation. Their screenshots were inspected. Earlier host-window checks
are retained as pre-constraint observations and excluded from graphical acceptance.
All future real-window checks require an empty isolated nested/virtual display,
explicit private socket and display-local input/capture/cleanup with no change
to the user's current workspace, focus or pointer. No such surface is established;
those checks remain pending. No manual human acceptance is claimed.

Fresh outputs and all incomplete attempts are retained under
`artifacts/u02-resume/`. Frozen executables and command/source/binary identities
are in `artifacts/u02-resume/frozen-runtime-01/manifest.json`; its focus-policy
addendum restricts future test use. Historical main-checkout artifacts and `.tmp`
were read only. No merge into main, remote PR, core rules/targeting/catalogue
change, or card qualification. No build or focus-capable test remains running.
