# P03 — Verify shared decision contracts across headless and live play

## What to build

Exercise one existing choice through the engine, bot, live client and replay so workers have an executable shared contract and explicit integration ownership.

Execution lane: Integration. Status: accepted for the bounded contract after parent source review and integrated native checks. No qualification promotion.

## Acceptance criteria

- [x] Document prompt/observation/recording compatibility and ownership of shared schemas and registration. See [P03 contract](../../docs/P03.md).
- [x] A representative legal choice works through bot and human inputs and reproduces in replay.
- [x] Invalid or stale input leaves state unchanged and inspector visibility does not alter bot observations.
- [x] Record migration rules for future prompt/schema changes and ticket-local evidence publication. See [P03 contract](../../docs/P03.md#migration-and-evidence-publication).

## Blocked by

- [P00 — Establish a reproducible baseline for isolated agent work](p00-establish-a-reproducible-baseline-for-isolated-agent-work.md)

## P03 implementation handoff — 2026-11-16

Added the focused engine/bot/human opening-choice test in
`crates/mtg-runner/tests/decision_contract.rs`, extended the live-worker tests with
invalid/stale-input and inspection equivalence through complete verified replay,
and added `tools/verify_p03_decision_contract.py`. Runtime schemas, semantics,
card data, catalogue registration and global evidence indexes are unchanged.

The two behavioral acceptance boxes remain unchecked pending parent compilation
and execution of the new Rust assertions. Native compilation was explicitly
reserved for P02A; no Cargo/rustc/Maven/Qt compilation ran here. Parent commands
are in [P03](../../docs/P03.md#validation-without-a-build).

Validation receipt: [p03-validation.json](../../docs/p03-validation.json).
Fresh worker-local evidence root:
`/home/aron/.t3/worktrees/Magic_AI/t3-d76bc4cb-372dc73d9a304f6c/artifacts/p03-decision-contract/`.
It is ignored by Git and must be retained separately from the committed source.

- `attempt-02/receipt.json`: passed; exact argv, binary/input hashes and output
  hashes. Frozen runner matches `devour-verified-binaries/manifest.json`; match
  schema 1, game schema 41 and sealed engine/content identity are preserved.
- `attempt-02/bot-match.json`, `bot-match.log`, `match-verify.log`: a three-game
  development bot match, winner One, wins [2, 1], successfully verified.
- `attempt-02/rejected-*.json` and `reject-*.log`: eight replay rejections
  (schema, match/engine/content hashes, actor, illegal action, observation, seed)
  and overwrite refusal preserving the original recording.
- `attempt-02/baseline-session.log`: four existing P00 binary tests passed;
  `baseline-session-recordings/` retains both controlled human seats and the
  featured One seat with inspection enabled/disabled. Legal actions were
  submitted through human APIs and replay-verified; this was not manual UI play.
- `attempt-02/baseline-live.log`: two existing P00 live-worker tests passed,
  including complete match export/verification, inspection equivalence, stale
  input, overwrite rejection and cancellation. The old test removes successful
  temporary exports; its log is retained. It does not execute the new P03 test.
- `attempt-01/receipt.json`: retained failed tooling attempt (`KeyError: life`);
  the checker mutation path was corrected to `observations[0].state.life`.
- `guard-checks/result.json`, `existing-output.log`, `hash-mismatch.log` and
  `hash-mismatch/receipt.json`: existing evidence directories are refused and a
  mismatched runner hash is rejected before any executable check runs.

Python syntax, focused Rust formatting and whitespace checks passed. Self-review
found no additional blocking issue; no independent review was run per the user's
no-subagent instruction. No GUI/manual acceptance, full suite, new qualification
seal, card/deck certification or M1–M7 acceptance is claimed. Main-project
`artifacts/` and `.tmp/` were read-only. Parent owns integration; local commit only,
no remote, PR or merge.

## Integrated native acceptance — P02B wave

P03 commit `9641a8dde88cf1096b090eb4ec4ccf1defad7d8a` was preserved as the
separate cherry-pick `4019e93c` after P02B implementation commit `68a91a3`.
The P02B worker exclusively held the native build slot and executed the requested
runner suites serially: decision_contract (1), session (4), policy_routing (1),
then desktop live (3). **Nine passed, zero failed/ignored.** Both newly retained
live recordings replay-verify and match byte-for-byte after rejected input and
inspection. No test fixes were needed. Formatting and strict workspace Clippy
also passed on the combined source. The parent reported source review.

The two behavioral criteria are now checked on demonstrated pass. Exact argv,
environment, input/test/executable hashes and retained recording/log hashes are
in the separate [integrated receipt](../../docs/p03-integrated-validation.json).
The original receipt and worker failures above remain historical evidence.
P02B acceptance and its known historical Python invariant failure are documented
separately; this is not a full-workspace rerun after P03, manual GUI acceptance,
card/deck qualification or release gate promotion.
