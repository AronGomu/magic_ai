# U02 — Recover an interrupted interactive match without freezing the client

## What to build

Make cancellation, window closure and stuck-worker containment reliable during live play and replay export.

Execution lane: Desktop. Status: process recovery natively/offscreen validated; parent review and isolated real-window acceptance pending. BUILD released.

## Acceptance criteria

- [x] Use the same validated session contract for normal play and interruption.
- [x] Test cancellation during a human choice, worker computation and replay/export work.
- [x] A stuck worker is contained without fabricating a Magic result or accepting stale input.
- [ ] The UI remains responsive and temporary output is cleaned up; verify normal replay/export still works.

## Blocked by

- [P03 — Verify shared decision contracts across headless and live play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)


## Executed process-boundary validation

Merged accepted M02 main `449a527d` without conflicts, preserving M01/M02,
schema42 and the focus policy. Real process recovery replaces rejected quarantine:
nonreturning CPU/FIFO/export children are killed and reaped; owned partial staging
is removed; published verified files and unrelated/replaced paths survive; stale
IPC/build messages fail closed. Actual fresh Session and verified replay recovery
follow containment. Root shutdown reaps an active child and permits a fresh
Session lifecycle. No returning-thread substitute or fabricated Magic result.

All prepared native checks executed. Final results: 666 default-workspace tests,
15 isolated offscreen GUI tests, 436 Python tests, formatting and strict workspace/
all-target Clippy pass. The 24 ignored entries are child fixture entry points,
not skipped acceptance cases. M01/M02 Worker and Session contracts, P03, normal
replay/export and target forms pass. Seven export pairs remain byte-identical;
M01/M02 Worker output equals Player One Session output; nested games remain
schema42. The frozen stock runner independently verifies P03/GUI exports.

Read [U02](../../docs/U02.md), [native receipt](../../docs/u02-process-native-validation.json)
and [test focus policy](../../docs/TEST_FOCUS_POLICY.md). Every GUI execution used
an empty offscreen surface, private fresh HOME/cache/runtime, no inherited host
display/session/input endpoints and only application-local Harness input.
Cancelled/recovered captures were inspected. No host activation, global input,
workspace switching or compositor changes occurred. The real-window probe is
built/frozen but preflight exited 77 (Xvfb/xdpyinfo missing); that exact check and
manual/native-window acceptance remain pending. This is why the final UI criterion
is not fully checked despite the passing headless responsiveness/cleanup evidence.

All attempts remain under `artifacts/u02-process-native/`, including the import
compile failure and the missing-assertion test fixture failure with exact hashed
source snapshots. Previous receipts/artifacts remain untouched. Historical paths
were mounted read-only for Python. Matching helper, clients, probe and 101 test
executables are frozen with command/source/binary identities in
`artifacts/u02-process-native/frozen-01/manifest.json`.

BUILD is released and no U02 process remains running. Parent independent review
is required before merge. Uninterruptible kernel/filesystem I/O and staging after
abrupt parent death remain documented limits, not unconditional cleanup claims.
No main merge/remote PR, card qualification, original-reference promotion or
full M6 acceptance.
