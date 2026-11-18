# Diagnostic performance evidence

The first warm baseline covers all 127 shared scripted scenarios across 23
families in the pinned XMage and Forge revisions, plus the same Rust fixtures and
two seeded featured Izzet main-deck games. It uses three discarded warmup runs and
five measured runs for each workload. These are initial diagnostics, not a
numerical release gate, full-roster game throughput measurement or speedup claim.

The recorded host is an AMD Ryzen 7 7700 with 16 logical CPUs, approximately
31 GiB of reported memory, Linux 7.2.15 and the performance CPU governor. Native
receipts include the JVM version, VM arguments, heap limit, host description and
load averages. Rust records its compiler description, release binary/source
hashes and whether debug assertions were enabled. Benchmark engines were run
sequentially; correctness campaigns followed after timing completed.

## Measurement boundaries

The Java harness invokes the existing correctness adapters repeatedly inside one
JVM. A measured batch includes native test/framework setup, fixture parsing,
scripted game actions, assertions, projection encoding and filesystem writes.
Maven/JVM startup and the first warmup runs are excluded. Every fresh output must
equal the existing receipt-verified native projection. The seven documented
cross-engine differences remain present; repeated native output is not treated
as proof that a disagreement is correct. GC deltas and heap usage are captured
immediately after the timed batch. Heap usage is not process RSS or peak memory.

The Rust example reuses parsed cases and immutable definitions. It measures these
stages separately:

| Stage | Included work |
| --- | --- |
| Setup | Fresh game and, for self-play, policy bookkeeping |
| Decision selection | Actor lookup, actor-specific observation, incremental engine prompts and bounded policy selection |
| Engine actions | `Game::act`, including validation and atomic state transition |
| Online observation hash | Both actor observations and their canonical hash, as used by production self-play |
| Replay build | A separate rules re-execution, assertions, complete checkpoints and hashes |
| JSON encode/decode | Pretty canonical recording encoding and typed parsing |
| Replay verify | Ordinary full recording verification, including another rules execution |
| Production pipeline | A separate uninstrumented `execute` or `self_play_seeded` invocation plus JSON encoding |

The profiler's measured-pass wall time also includes correctness comparisons and
bookkeeping outside the stage timers. It excludes the separate production call.
Individual stage medians therefore must not be summed into a claimed pipeline
time. Filesystem output is outside Rust's timers. The production self-play path
still includes its normal observation checks and replay verification. JSON decode
is an additional diagnostic stage, not an extra cost attributed to generating a
new recording. Policy work budgets and decisions never depend on measured time.

`choose_decision` exposes the existing host routing without applying its chosen
action. `policy_step` calls it and then `Game::act`. A regression runs complete
main-deck and post-board games through both entry points, verifying unchanged
snapshots during selection, identical actions, work budgets and random outcomes.
The profiler additionally compares every scripted checkpoint, every seeded
observation/action/random outcome, and complete canonical recording bytes.

## Initial full-game observations

Both games use the exact featured main deck, starting player One and the same
compiled development policy. Values below are medians of five samples in
milliseconds; they are small-workload diagnostics without confidence intervals.

| Measurement | Seed 1: 614 decisions | Seed 2: 741 decisions |
| --- | ---: | ---: |
| Decision selection | 7.50 | 9.12 |
| Engine actions | 3.44 | 5.91 |
| Online observation hashes | 10.30 | 14.28 |
| Replay construction | 30.62 | 40.31 |
| Replay verification | 31.72 | 42.01 |
| JSON encoding | 13.96 | 20.94 |
| Production pipeline including JSON encoding | 104.28 | 140.20 |

The canonical uncompressed recordings contain 15,378,114 and 19,566,587 bytes.
Replay construction/verification and recording work warrant separate attention
from action execution. This does not justify removing required validation or
changing the recording contract. No Java/Rust ratio is reported because the
adapter and component boundaries differ. The three warmups also do not establish
that all JVM compilation or GC behavior has reached steady state.

## Reproduction and audit

Use new output directories; completed measurements are never overwritten. Run
the engine measurements sequentially on an otherwise quiet machine.

```sh
python3 tools/run_warm_reference.py xmage --output artifacts/performance/new/xmage
python3 tools/run_warm_reference.py forge --output artifacts/performance/new/forge
python3 tools/run_rust_profile.py --output artifacts/performance/new/rust --families damage combat counter fetch lands removal daze force surveil channeler heat bauble lessons cutter talent cantrips negation modals control price divided replicate karakas
python3 tools/verify_performance_evidence.py --directory artifacts/performance/new
```

The preserved complete baseline is under `artifacts/performance/warm-all`, with raw timing
samples and an `audit.json`. Receipts bind plans, code, native revisions, fixtures,
correctness receipts, logs, test reports and measured output. The audit checks
coverage/counts, positive timing values, per-decision totals, release build
identity, native final projections and exact Rust recording hashes against the
existing differential and seeded-game evidence. It cannot authenticate arbitrary
fabricated timings if both data and all receipts are maliciously replaced.

That baseline predates the desktop game/match replay dependencies. Its saved source
and binary hashes remain the measurement identity; the strict verifier rejects
it against the newer desktop/lockfile sources. No new performance measurement is
claimed for the desktop build. Its separate correctness evidence is in
`artifacts/desktop-replay/verification.json`.

The smaller `warm-initial` run is retained as a pilot. Its initial XMage compile
failure used Java APIs newer than XMage's compilation target; the failed source,
log and receipt are preserved separately. Successful runs use byte-based UTF-8
file access supported by that target. No tracked upstream files were changed.

M2/M7 still require representative complete interactive, graveyard, permanent and
combo games/matches across the release roster, comparable reference timing
boundaries, repeated process runs, decision latency distributions under those
workloads, resident/peak memory, durable recording I/O and full-gauntlet wall time.
The numerical acceptance gate remains unset until that evidence exists.

## F01 complete-game benchmark

The retained F01 baseline exercises a project-authored opening game with
asymmetric decks, its own definitions and a seeded shuffle. Both players cast
creatures, combat includes blocks, and a spell targets a creature. The workload
ends with a rules winner. This is a development fixture with custom deck
composition. F02 owns release deck qualification and numerical performance gates.

The [workload plan](../fixtures/performance/f01/plan.json) pins the ordered decks,
definitions, seed, initial seat and budgets by SHA-256. It also pins the semantic
trace and per-decision policy work. The trace binds the schema, content,
decisions, random tape and every replay checkpoint, including both observations,
prompts and state hashes. It omits the engine-source field so a new source build
can pass the same work gate. Complete recording bytes still bind the engine
fingerprint and must match within each invocation.

Use a Linux checkout with a cached locked Cargo dependency set, an available
logical CPU and a new output directory. Use the recorded CPU and filesystem for
repeat measurements on the same host. The driver holds the repository's serial
BUILD lock and measures one process at a time with one pinned logical CPU.
Display and input services are absent from the profiler environment. The driver
records the source tree, compiler, binary, host, CPU affinity, governor, SMT
siblings, filesystem and per-process load averages. Affinity does not reserve
the CPU or its SMT sibling, and caches are left warm.

```sh
python3 tools/run_complete_profile.py --output artifacts/performance/f01-run --cpu 4
python3 tools/run_complete_profile.py --verify --output artifacts/performance/f01-run
```

The driver first validates an untimed preflight against the plan. Each of three
fresh processes repeats the preflight, runs three discarded warmups and then
measures five games by default. All iterations use the same policy budget and
required recording. Each measured file is reread, hash-checked and replayed
before its sample is accepted. The offline audit checks the archived binary,
inputs, reports, logs, all measured recording bytes and the compact receipt.
Keep the entire output directory for that audit.

| Boundary | Work included |
| --- | --- |
| Production wall | Seeded self-play with normal observation journaling, replay build and replay verification, followed by canonical JSON encoding and durable output |
| Production sub-stages | Self-play with required replay work, encoding, and the file create/write plus file and directory sync |
| Diagnostic selection | The actor's observation, engine prompts and bounded policy selection |
| Diagnostic action | The validated engine action and state transition |
| Diagnostic recording | Both actor observations and hash, replay build and replay verification, reported separately |
| Decision latency | Paired selection and action timers summed per decision, with median, nearest-rank p95, p99 and max. Observation journaling and audit comparisons are outside this latency |
| Process memory | Linux `VmRSS` and `VmHWM` in KiB after warmup, immediately after each timed durable write, and after the final sample's audit. The high-water mark includes the process's preflight, warmup and diagnostic work |
| Durable volume | Exact uncompressed bytes in each canonical recording and total retained measured recording bytes. Warmup files, logs and reports are excluded |

The diagnostic pass checks every selected action, the policy work vector, both
observations at each checkpoint, the random tape and exact replay. It runs
separately from the production timer. Process wall includes startup and audit
work. Compare production wall directly across equivalent runs.

The pinned Forge and XMage controller seams cannot reproduce F01's required
combat damage decisions. At the first unblocked attack, Rust accepts an
attacking-seat assignment, records pending damage, then accepts the defending
seat's empty assignment before applying damage. Both native engines apply the
damage on step entry without either assignment callback. The
[boundary probes](f01/CROSS_ENGINE.md) reproduce this on the pinned revisions.
Adapting this step requires a native decision and validation seam that preserves
the checkpoint between the two assignments. The driver keeps both references
ineligible for F01 timings. The historical `warm-initial` and `warm-all` evidence
retains its original sources, workloads and measurement boundaries.
