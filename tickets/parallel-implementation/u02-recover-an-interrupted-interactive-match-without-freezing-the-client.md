# U02 — Recover an interrupted interactive match without freezing the client

## What to build

Make cancellation, window closure and stuck-worker containment reliable during live play and replay export.

Execution lane: Desktop. Status: killable-process implementation prepared for parent review; native execution blocked by M02 BUILD ownership. No acceptance claimed.

## Acceptance criteria

- [ ] Use the same validated session contract for normal play and interruption.
- [ ] Test cancellation during a human choice, worker computation and replay/export work.
- [ ] A stuck worker is contained without fabricating a Magic result or accepting stale input.
- [ ] The UI remains responsive and temporary output is cleaned up; verify normal replay/export still works.

## Blocked by

- [P03 — Verify shared decision contracts across headless and live play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)


## Process-boundary correction for parent review

Parent rejected quarantine as incomplete recovery: a nonreturning thread retained
resources and blocked replacement work. The new implementation replaces that
runtime with a killable `mtg-desktop-worker`, private generation/build-bound IPC,
progress watchdog, termination/reaping, owned export staging cleanup and fresh
match/replay admission without a global quarantine gate. GUI root shutdown drains
supervisors after event-loop closure; Linux parent-death SIGKILL is a fallback.

Canonical Session revisions, actor views, typed Submit/Query routing and production
recording verification are preserved in the child. Additive Deserialize derives
change the match source fingerprint, not rules/recording schemas. No core rules,
targeting, catalogue or policy logic changed, and no card qualification.

Tests are prepared with actual nonreturning CPU children, blocked FIFO I/O,
unpublished partial writes, kill after verified publication, stale IPC/build
rejection, EOF without process exit, reaping/zombie assertions, fresh admission,
root shutdown and headless replay cancel/retry. They have NOT been compiled/run.
Existing M01 exact-source Worker and P03 export tests remain required on this path.
No old native/GUI receipt qualifies the new implementation.

Read [current U02 guide](../../docs/U02.md),
[process preparation receipt](../../docs/u02-process-validation.json), and
[test focus policy](../../docs/TEST_FOCUS_POLICY.md). Non-native formatting,
Python preflight tests and source checks are recorded under
`artifacts/u02-process-boundary/prepare-01/`. The isolated native-window harness
preflight exited 77 (Xvfb/xdpyinfo absent), launching nothing. It uses a new empty
authenticated virtual display/private runtime and application-local input only;
never host activation, workspace switches, pointer/keys or compositor changes.
Real-window checks remain specifically pending. No sudo/install was performed.

M02 still owns BUILD: no Cargo/rustc/Maven/Qt build or new native test execution.
After release, execute the exact U02 native/M01/P03/headless checks and strict
Clippy, freeze the matching helper/clients/test binaries with source/command/hash
identities, retain failures, and obtain parent review before merge. Kernel
uninterruptible I/O and abnormal parent-death staging recovery remain explicit
limits; no unconditional resource/output cleanup is asserted.

All previous `artifacts/u02-resume/` and validation receipts remain historical and
unchanged. In particular, earlier host-window observations are excluded from
policy-compliant acceptance and their global-input scripts must not be rerun.
No main merge, remote PR or global evidence reseal.
