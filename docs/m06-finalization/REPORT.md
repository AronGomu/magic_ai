# M06 bounded integration — resumed finalization

Explicitly resumed on 2026-11-18 from clean checkpoint
`7247ee660c621107ac68b29a3771f1d48ccb126e`. This handoff supplements, and does
not reseal, [the runtime integration packet](../m06-integration/REPORT.md).
The production implementation remains `2db55440a772632262186a6ac8528ec07f6b6811`.
Parent's seven current-schema test corrections are in
`ae662d3c019cf9650f2031037954a25204bfbb15`; the checkpoint adds one M06 test
assertion correction and schema/source-manifest Python tooling WIP.

## Review and source scope

Parent independently passed the prior packet hashes, ten runtime/native
intermediate checkpoints, all 23 mirror comparisons and all 14 integrity tests
**before** the test-only corrections. The unchanged `parent-review-01.json` is
retained with its exact hash. Those executions retain their original compilation
inventories. No Java comparison, successful long M01/M02/R02 Session case, or
historical schema-41/42 recording was rerun, relabeled or resealed here.

The final receipt enumerates the eight changed Rust integration-test files
against the prior runtime source manifest. Every inventoried production Rust
source, Cargo manifest/lockfile and fixture remains byte-identical. Prior strict
comparators bind the full original input tree, including tests; this test-only
delta is an explicit scope distinction, not permission to weaken their guards
or claim a fresh final-tree native comparison.

## Schema audit

- Fresh Rust recording assertions use `rules::SCHEMA_VERSION`. Historical
  recordings and intentional rejection mutations retain their actual versions.
- The source-manifest test reads the public Rust schema constant and requires
  advancement past the historical schema-42 boundary; case input schema stays 5.
- The R02 completion report derives its schema label from the uniformly verified
  input recordings instead of hardcoding 42. Its narrow tests cover historical,
  current and future uniform versions, plus mixed/empty/invalid headers. This
  does not execute or newly qualify the full R02 completion gate.
- The retained M03C trace contract/synthetic fixtures, exact-original Veil gate,
  M02 native probe metadata and bounded schema-28-to-42 revolt audit remain
  historical schema-specific tooling. No claim is made that these frozen
  pipelines can be rerun against schema 43 without separately scoped work.

## Interrupted checks

The parent's combined Cargo command completed replay M01 targeting (1), M02
countering (2), Veil (1), runner M01 Session (1), M02 Session (1; 313.96 seconds)
and R02 (1). Its final Veil Session was deliberately terminated for handoff.
The whole command exited **101/SIGTERM**, not a complete pass. The original log
and stop receipt are retained unchanged; no exact parent command receipt or
pre-attempt inventory was supplied, so none is reconstructed as measured evidence.

The later `post-review-veil-session` worker attempt was stopped at the user's
explicit stop request. Its partial log/source inventory remain intact and no
machine completion receipt exists. It is **interrupted, not passed**; its exact
exit code is unknown. Parent executable copies were captured after execution
in `post-review-parent-capture`, with that timing limitation retained.

## Resumed checks and handoff

Exact commands, pre-attempt source inventories, logs, statuses and executable
hashes are in [receipt.json](receipt.json). Each new check uses a fresh directory
under the ticket-local evidence root; frozen binaries stay there. The final
receipt records completed outcomes and the process audit without rewriting the
older packet's receipts or stopped handoff.

All checks are headless. The attempt wrapper removes DISPLAY, WAYLAND_DISPLAY
and WAYLAND_SOCKET and sets QT_QPA_PLATFORM=offscreen. Rust default features do
not open native windows. No host workspace/focus, global input or pointer state
was used or changed. No GUI/manual acceptance is claimed. BUILD remains serial.

Bounded parent integration review is favorable; final receipt review remains
with the parent. Full M06/M03D, whole-card/deck qualification, complex native
layer/dependency coverage, Class copy/bounce, broader Cutter/control lifecycle,
multiple mana-ability/timestamp-choice contracts and the other open matrix rows
in the original report remain open.

Unapplied retro: expand those mechanics and native matrices in separately
scoped follow-ups; preserve frozen historical validators and add new receipts
for new schemas rather than weakening or relabeling old gates. No runtime
expansion, agents, shell worktrees, main merge or remote/PR operation occurred.

## Completed resumed validation

| Fresh attempt | Result |
|---|---|
| `resume-20261118-veil-session` — exact requested locked/offline single-job command | 1 passed, 0 failed/ignored; 585.52 seconds |
| `resume-20261118-schema-tooling` | 3 source-manifest tests passed |
| `resume-20261118-r02-schema` | 2 schema-reporting tests passed |
| `resume-20261118-m06-runtime` — locked/offline, one test thread | 1 passed, both seats/observations and ordinary replay; no old output directory resealed |
| `resume-20261118-fmt` | `cargo fmt --all -- --check` passed |
| `resume-20261118-clippy` | Locked/offline single-job strict Clippy for M06 runtime and Veil Session test targets passed |

The validation gap is closed for this bounded integration batch. No successful
long Session case was repeated except the explicitly unfinished Veil Session.
The earlier parent's whole-command failure and worker interruption remain
failures/interruption in their own right. They are not converted into passes
by the new successful standalone Veil run.

[Source delta](source-delta.json) and the preserved source snapshots establish
scope. Final executable copies have read-only executable permissions and hashes
in the fresh receipts. BUILD is released after the [process audit](handoff.json),
with no owned build/test/native/worker/helper process remaining. The working
branch is handed back for the parent's final receipt review; no merge is made.
