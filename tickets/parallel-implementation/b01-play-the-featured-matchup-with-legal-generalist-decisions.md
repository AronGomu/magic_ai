# B01 — Play the featured matchup with legal generalist decisions

## What to build

Extend existing policy behavior into a complete featured-match plan using only permitted observations and bounded work.

Execution lane: Policy. Status: implementation and focused native development checks complete; parent review and qualification gates remain open.

## Acceptance criteria

- [x] Cover mulligans, casting/payment, targeting, combat, triggered/resolution choices and sideboarding actually needed by the fixture.
- [x] Run the same compiled policy/configuration through headless and human-opponent play.
- [x] Inspection does not change policy observations or canonical recordings; work exhaustion produces a technical incident.
- [x] Seeded paired-seat complete matches and deterministic re-execution verify; missing mechanics become explicit blockers.

## Blocked by

- [P03 — Verify shared decision contracts across headless and live play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)
- [Q01 — Audit qualification gaps in the featured Izzet matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)

## Implementation handoff — 2026-11-16

Prepared on the isolated B01 branch from current main `551d4169`.
See [B01 report](../../docs/B01.md) and
[source-check receipt](../../docs/b01-source-validation.json).

Generalist actor-view policy, shared runner routing, policy source identity,
focused policy/routing tests and seeded paired-seat complete-match/inspection
regression gates are implemented. Existing match plans/configuration are reused;
all 75 registered cards remain. Core, card catalogue and desktop lifecycle were
not edited. No native compilation/execution, remote PR or main merge occurred.

**Acceptance remains unchecked.** Formatting/parsing, whitespace and fixture
arithmetic pass. Exclusive P02C BUILD ownership blocks native type-check/tests
and complete deterministic match evidence. Q01's mechanic/card/pool qualification
gaps remain explicit blockers; tests must expose failures without fabricating a
Magic result or lowering qualification. Fresh ignored source evidence is under
`artifacts/b01-policy/source-attempt-02/`; copy without overwriting. The report
contains the pending build-owner commands and precise evidence limitations.


## Executed handoff — 2026-11-17

Resumed `ccc163eb`; merged accepted main `c7c5965` as `225d5e1c` before execution.
All four seeded/paired-chooser complete-match cases passed with both human seats,
inspection invariance, deterministic re-execution and replay verification. A joint
CLI/desktop build proves identical compiled policy library and helper bytes; the
real featured worker test passed. The frozen CLI matrix passed all 28 commands.
Focused Session, U02 worker/shutdown, M01/M02/VEIL/Siege/loyalty, app-local forms/GUI,
fmt and strict all-target GUI-enabled Clippy checks passed. Checkmarks describe
these bounded implementation checks, not parent acceptance or deck qualification.

See the [executed report](../../docs/B01.md),
[exact native receipts](../../docs/b01-validation/receipt.json) and
[BUILD release proof](../../docs/b01-validation/release.json).
All four unsuccessful/interrupted command attempts remain preserved and explicitly
disposed. No full uninterrupted workspace run, Java/reference rebuild or manual
native-window acceptance is claimed. No concrete runtime mechanic blocker was found
in the completed featured cases; remaining Q01/pool/whole-card qualification gates
still block promotion. Admission/qualification data and core mechanics are unchanged.
The only U02 runtime edit binds the new policy/dispatch sources into its existing
identity check; process/helper lifecycle behavior is unchanged.

Fresh bulky evidence is `artifacts/b01-native/` (474 inventoried files); copy it
without overwriting. No subagents, shell worktrees, remote PR or main merge were
used. No host focus/workspace/global input changed. BUILD is released with no
owned native process. The report records one unapplied mechanical-check retro
proposal; no retro change was applied.

## Parent acceptance — 2026-11-17

Accepted and merged after reviewing actor-view-only policy selection, bounded work, shared host dispatch, source identity coverage and real Worker/export tests. Parent verified stage receipt and current-source hashes and independently reran one frozen CLI case: two identical complete runs, both human seats with inspection on/off, and all seven replay/parity commands passed. The worker retains four complete seed/chooser cases and 28 CLI commands under their exact receipts; parent does not claim an independent rerun of all four. Complete evidence preserved at `artifacts/b01-completed-20261117/`; the independent case remains in worker `artifacts/b01-parent-cli/`. Acceptance is bounded supported-engine policy behavior only; no card/deck qualification, manual human session or full uninterrupted workspace pass is promoted. Historical pending-review notes remain unchanged.

## Interrupted seeded cases rerun

At `d7a255fb`, both seed-17 seat assignments and seed 7 with seat Two
choosing first passed their full headless Session checks. The test
binary ran directly after a serialized build. See the
[build log](../../artifacts/b01-d7a255fb-CHPZBC/build.log) and
[test log](../../artifacts/b01-d7a255fb-CHPZBC/tests.log).
