# P00 — Establish a reproducible baseline for isolated agent work

## What to build

Make the current implementation reproducible from an identified source revision so independent agents can work without overwriting the active session.

Execution lane: Integration. Status: accepted 2026-11-16 for the source-baseline scope; qualification remains unchanged.

## Acceptance criteria

- [x] Coordinate a checkpoint handoff with the active implementation owner; reserve its in-flight work until handed off.
- [x] Preserve existing source, manifests, frozen binaries and archived evidence without discarding untracked work.
- [x] Create a reviewed source baseline excluding regenerable build products and verify a fresh checkout can build and run a representative replay.
- [x] Record source/build identities, reproduction commands and one integrator plus three worker slots.

## Blocked by

None (can start immediately).

## Implementation-owner handoff - paused 2026-11-16

The owner stopped at the user's request; the handoff prerequisite is recorded. Source-baseline and fresh-checkout acceptance remain open. No engine work is reserved by this paused thread. Assign one owner before resuming shared-file changes. Read [the resume checkpoint](RESUME_2026_11_16.md): sealed schema-41 baseline, unsealed metadata changes, completed commands and pending validation. No build or verifier remains running. Preserve the untracked checkout; no source commit exists.

## Implementation result — 2026-11-16

Accepted against the paused owner handoff. Source baseline:
`f6367c9c9ca5bf1d39181bb03d29dd248c189768` on local `main` (no remote).
See [P00 receipt](../../docs/baselines/P00.md) for ownership, source/build
identities, preservation inventory, fresh-clone commands, test/replay results and
limitations. Frozen binaries and all archived evidence remain local and
byte-identical; their tracked inventory does not replace a backup. No later
ticket or qualification work was implemented. The parent integrator owns the
next assignments; up to three worker slots remain unassigned after this handoff.
