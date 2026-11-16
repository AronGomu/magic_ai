# Resumable development gauntlet

The Rust runner executes game and whole-match jobs through the same persistent
worker processes and recovery implementation. These are development campaigns
over controlled fixtures. Production constructed-deck admission, full sideboard
mechanics and the complete Legacy roster remain unfinished requirements.

```sh
cargo build -p mtg-runner
target/debug/mtg-runner gauntlet fixtures/gauntlet/featured-izzet-mirror.json /tmp/izzet-campaign 2 60000
target/debug/mtg-runner match-gauntlet fixtures/gauntlet/featured-izzet-matches.json /tmp/match-campaign 2 120000
```

The last arguments are worker count (1–64) and a per-job external watchdog in
milliseconds. The sample has four seeds and both starting seats, making eight
jobs over the exact featured 60-card main decks. Configured `max_decisions` and
`work_per_decision` are deterministic game limits. Elapsed time never enters the
policy or canonical recording.

`match-gauntlet` instead schedules a complete first-to-two-wins match for every
root seed and initial play/draw chooser. The match configuration supplies two
registered decks, two fixed sideboard plans, unique seeds, a maximum number of
games and per-game decision/work limits. The actual starting player follows the
designated chooser's plan. Pairing choosers does not guarantee opposite starting
players when their play/draw preferences differ. The featured match sample has
four seeds and both choosers, making eight match jobs with the exact 60+15
registration and a fixed observed-card sideboard plan. The smaller
`forest-creature-matches.json` fixture retains two seeds and four match jobs.
[Match rules and private decisions](MATCHES.md)
use the same implementation as the standalone `controlled-match` command.

Run the same command and directory again to resume, optionally changing worker
count or watchdog. Completed jobs undergo ordinary replay verification and a
second execution of their submitted decisions using the issued seed. The latter
checks every actor observation and the complete generated random-outcome tape.
Verification runs in a watchdog-protected worker as well. These checks do not
rerun policy search. Missing completion receipts remain unfinished jobs, even if
a partially published recording is present.

For match jobs, verification additionally binds the complete recorded match
configuration to the issued job, including both plans, decks, root seed, chooser
and budgets. It reconstructs the sideboard and play/draw decisions, verifies every
game with its derived seed and checks the final score. A whole match is the unit
of completion: interrupting it retries that match from its original registered
decks and seed. There are no per-game completion receipts inside a match, and
completed games from an unfinished attempt are not counted as separate results.

To cancel a running campaign from another terminal:

```sh
target/debug/mtg-runner cancel-gauntlet /tmp/izzet-campaign
```

Cancellation stops workers and records active attempts without assigning a Magic
result. A later explicit `gauntlet` invocation clears the old cancellation request
and resumes (`match-gauntlet` does the same for match campaigns). Killing the
supervisor also closes its workers' control pipes;
workers exit immediately on EOF, including while a game is running. The next run
classifies abandoned attempts as interrupted. An OS-held file lock prevents
concurrent schedulers in the same directory and releases automatically on death.

## Stored contract

- Schema-2 `campaign.json` pins the explicit `Game` or `Match` configuration, unique seeds,
  deterministic budgets, compiled executable hash and engine/content hashes.
  Changed inputs or binary require a new directory. Worker count and watchdog are
  intentionally not part of that identity.
- `recordings/SEED-SEAT.json` contains the ordinary schema-22 canonical recording.
  It has no worker PID, elapsed time, wall-clock timestamp or scheduling order.
- Match campaigns use `recordings/SEED-CHOOSER.json` containing a schema-1 complete
  match recording, with all ordinary game traces and private sideboard decisions.
- `receipts/SEED-SEAT.json` binds the campaign and issued job hashes to the complete
  recording digest, explicitly typed `Game` or `Match` outcome and decision count.
  Match receipts use the same seed/chooser filename as their recordings. Their
  decision count includes all game decisions plus the between-game match choices.
  Only this receipt
  establishes completion. Unknown, corrupt, stale or mismatched receipts fail
  closed; they are not silently replaced or accepted.
- `attempts/SEED-SEAT-N.json` records worker PID, start time and attempt status.
  These operational records are outside canonical game hashes. Technical failures,
  watchdogs and cancellation never carry a Magic result. A later invocation retries
  jobs without completion receipts and preserves earlier incident records.
- `staging` and `.pending` files are uncommitted work, never completion evidence.

Workers link engine and policy directly and reuse immutable card definitions;
individual decisions remain in-process. Worker communication carries job inputs
and a small response referring to a file digest. The worker verifies deterministic
self-play before reporting success. The scheduler checks the response's input
binding, file digest and engine/content identity, publishes the recording, then
atomically publishes the receipt using file and directory synchronization. A crash
between these publications leaves a retryable job, not a false completion.
The executable is checked again before returning, including a resume-only run
that publishes nothing. Replacement during verification is an error. Schema-1
campaigns remain historical evidence and require their original executable;
start a new directory when upgrading to this scheduler.

The JSON summary counts completed jobs (including verified resume hits), remaining
jobs, failures in this invocation and cancellation. Exit status is nonzero for
cancellation, technical failures or rejected evidence. All historical incidents
remain in `attempts`, even when a later run finishes every job.

## Verification

```sh
cargo test -p mtg-runner --test gauntlet
cargo test -p mtg-runner --test match_gauntlet
```

The process-level tests compare canonical bytes across worker counts, check process
reuse, exercise resume without duplicate completion, recover a publication-window
interruption, reject altered input/receipt/recording data and a valid recording
bound to the wrong seed, distinguish budgets/watchdogs from game outcomes, verify
cancellation and locking, and kill a real supervisor to check worker exit and
recovery. Resume verification itself is covered by a watchdog test.
Six match process tests cover the same recovery contract for whole matches,
different-chooser record substitution, tampered constituent game history,
game/match outcome confusion, complete-config changes, executable replacement
during resume, and preservation of a committed match after killing the supervisor
while the next match is running.

The last full schema-22 worker campaign checkpoint is under
`artifacts/gauntlet-profile-games`; controlled complete-match evidence is under
`artifacts/gauntlet-profile-matches`. Featured registered-75 match evidence is
under `artifacts/gauntlet-profile-featured-matches`, bound to the standalone trials in
`artifacts/featured-matches`. Earlier executable-bound campaigns are preserved
under their original directories. This establishes runner reproducibility for
those jobs; it does not certify the cards, policy quality, full Legacy roster
or the M7 performance gate. These campaigns retain their recorded executable
bindings. The subsequent desktop dependency/lockfile change requires fresh
campaigns before claiming worker equivalence for that newer executable.
