# U02 — Recover an interrupted interactive match without freezing the client

## What to build

Make cancellation, window closure and stuck-worker containment reliable during live play and replay export.

Execution lane: Desktop. Status: process recovery and isolated real-window validation executed; parent independent acceptance review pending. BUILD belongs to M03; no follow-up builds.

## Acceptance criteria

- [x] Use the same validated session contract for normal play and interruption.
- [x] Test cancellation during a human choice, worker computation and replay/export work.
- [x] A stuck worker is contained without fabricating a Magic result or accepting stale input.
- [x] The UI remains responsive and temporary output is cleaned up; verify normal replay/export still works.

## Blocked by

- [P03 — Verify shared decision contracts across headless and live play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)


## Executed focus-safe native-window follow-up

All requested native behavior was exercised using the existing matched frozen
helper, clients, runner and lifecycle probe; no Cargo/rustc/Maven/Qt invocation.
The initially missing tools were provisioned as detached-signature/hash-verified
distro packages extracted into a fresh ticket-local root, with compatible existing
distro dependencies recorded. No sudo/system install, user/compositor configuration
change, host display/socket, workspace switch, activation or global input.

New empty authenticated Xvfb displays have private HOME/cache/runtime/socket
credentials, disabled TCP and server-PID ownership checks. Local XTest events target
only the explicit private display and owned client windows. Native screenshots
were captured there and critical states inspected directly. This is automated
real-window interaction, not a human manual session.

Passed human-choice cancellation; OS-stalled pending submit cancellation; window
close/reap of a stopped live child; active live computation cancellation (30 ms
of observed child user CPU after final combat, then SIGSTOP); same-client fresh
human-choice recovery; normal native match completion/save/replay to frame 713/713;
real FIFO-blocked replay cancellation and close/reap; same-viewer verified replay
recovery; actual export staging interruption at 16,379 bytes with Cancel and at 32,755
bytes with window Close. Both unpublished staging directories were removed and
children reaped. The prior verified published export stayed byte-identical, and
fresh native play/replay worked after shutdown. Frozen stock runner independently
verified the 4,219,986-byte native export. The unsymbolized SIGSTOP cases do not
claim reproduction of a specific engine instruction deadlock; earlier real infinite
CPU-child tests provide the nonreturning-process proof.

See [window receipt](../../docs/u02-native-window-validation.json) and
[U02](../../docs/U02.md). `artifacts/u02-native-window/` preserves provisioning
failures, an early X11 screenshot error/cleanup, invalid fixture rejection,
a watcher attempt without interruption credit, all commands/results/screenshots,
package URLs/signatures/hashes, exact harness sources and final process/identity
audit. No frozen U02/helper/display process remains. The previous native receipt
is unchanged; its missing-display limitation is superseded by this follow-up.
Three existing focus harness tests and three new no-window safety tests pass.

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
display/session/input endpoints and only application-local Harness input at that checkpoint.
Cancelled/recovered captures were inspected. No host activation, global input,
workspace switching or compositor changes occurred. The earlier real-window
preflight exited 77 (Xvfb/xdpyinfo missing); that limitation is resolved by the
separately preserved native-window follow-up above.

All attempts remain under `artifacts/u02-process-native/`, including the import
compile failure and the missing-assertion test fixture failure with exact hashed
source snapshots. Previous receipts/artifacts remain untouched. Historical paths
were mounted read-only for Python. Matching helper, clients, probe and 101 test
executables are frozen with command/source/binary identities in
`artifacts/u02-process-native/frozen-01/manifest.json`.

U02 holds no BUILD slot and no U02 process remains running; M03 retains BUILD. Parent independent review
is required before merge. Uninterruptible kernel/filesystem I/O and staging after
abrupt parent death remain documented limits, not unconditional cleanup claims.
No main merge/remote PR, card qualification, original-reference promotion or
full M6 acceptance.

On later M03 integration, preserve its authorized Loyalty/Defense `CounterKind`
display-label arms in `decisions.rs`. This frozen-binary follow-up changes no
product runtime file and does not merge M03 or take its BUILD slot.
