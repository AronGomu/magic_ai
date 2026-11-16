# Development match play

`mtg-runner::matches` runs untimed, two-player matches until one player wins two
games. Drawn games add no win and may require more than three games. This is a
development path: the full Legacy corpus, complete card interactions and production
admission remain unfinished. The [persistent gauntlet](GAUNTLET.md) schedules
complete matches with atomic receipts and verified resume; unfinished matches
restart deterministically from their registered decks and root seed.

```sh
cargo run -p mtg-runner -- controlled-match fixtures/matches/forest-creatures.json /tmp/magic-match.json
cargo run -p mtg-runner -- match-verify /tmp/magic-match.json
```

The output must not exist. The first command completes and verifies the match
before creating its output. Exhausted game, decision or policy-work budgets return
an error, with no completed recording. They never assign a game draw or match
winner. Output I/O errors may leave an incomplete file; this command does not offer
the gauntlet's atomic receipts or recovery protocol.

## Match decisions and card pools

The configuration supplies each registered main deck and sideboard, the initial
play/draw chooser, a root seed, between-game plans and deterministic budgets.
The initial chooser selects the starting player before any opening hand is drawn.
After a decisive game, its loser chooses for the next game. After a draw, the
previous chooser retains that decision. Later choices follow both sideboard
submissions. A fresh match always starts from the registered partitions.

`Deck::sideboarded` partitions the registered pool without adding cards. The main
deck must contain at least 60 cards and the sideboard at most 15; exchanges need
not be one-for-one. Zero quantities, unavailable cards and excessive counts are
rejected. Initial pool legality and support require separate validation.
`Match::new` uses catalog admission. The explicitly named `Match::development`
path checks pool structure, ordinary combined copy limits and available runtime
definitions, but establishes neither Legacy legality nor deck certification.
Unsupported sideboard cards are rejected even if a plan would never bring them in.

Each policy receives its own current and registered partitions, match score,
counts of both last-presented decks and sideboards, and opponent cards observed
in public game zones. Opponent hand, library and sideboard identities are excluded.
Private looked-at cards are not currently remembered by these simple match plans.
The first matching plan uses the registered main deck as its baseline, preventing
exchanges from accumulating across games. Plans can choose to play or draw.

Each player can submit once per sideboarding phase. Their proposed partition is
visible only to themselves. Both partitions are committed together, after which
their new sizes become public; opponent card identities remain hidden. Invalid
actions and rejected game recordings leave the match state unchanged. The
privileged inspector and game request contain private data and are not policy
inputs.

## Randomness and replay

### Incremental live sessions

`mtg_runner::session::Session` hosts the same match one step at a time. Its two
seats are fixed as `Human` or `Bot` when constructed. `Session::new` uses strict
catalog admission; `Session::development` is explicitly for development fixtures.
`matches::play_development` now drives this controller with two bot seats.

`observe(actor)` returns an owned frame containing the revision, public host
status, actor-specific match/game views and a prompt only for the decision actor.
The root prompt covers opening/mulligan/bottom decisions, priority, turn/combat,
resolution, trigger ordering/targets and legend choices. `query(revision, actor,
Query)` obtains a staged source/mode/target/payment prompt without changing state.
The engine supplies legal candidates and validates timing and ownership. Queries
do not build a Cartesian product of complete actions. Resolution payment choices
already include their permitted mana sources inside the resolution prompt.

The client submits a typed `Response::Game` or `Response::Match` with the exact
frame revision. Stale responses, wrong actors, bot-seat submissions, incorrect
response kinds and engine-illegal choices are rejected. Successful submissions
advance the revision. The controller serializes simultaneous sideboard submissions
in player order, keeping the first proposal private until both are committed.

`advance()` performs at most one bot decision or one game transition, or waits
without mutation at a human choice. Bots call the same compiled `policy_step`
and between-game plan implementation as headless play, with the configured work
budget and only their actor observations/prompts. The explicit `inspect()` method
returns both player frames but never changes inputs passed to either policy.
There is no UI clock or filesystem operation in the controller. Native callers
should own it on a worker thread: finishing a game re-executes and verifies its
complete recording, so a transition can take more work than one ordinary choice.

A shared game log records observed hashes after each accepted action. At game
completion it exports the consumed random tape, re-executes every decision,
compares all observations and verifies the replay before the match accepts the
game. `recording()` becomes available only after the complete match. Human-seat
recordings carry explicit human/bot provenance; rules verification replays their
choices without pretending they came from a policy. Limits or bot/verification
errors latch `Status::Failed`, preserve the last state for diagnosis, and publish
no completed match recording. Dropping an unfinished session does not manufacture
a game result. Durable mid-game resume and a native worker/cancellation flow are
not implemented here.

Controller tests submit recorded legal choices through each human seat, compare
every observation with the reference trajectory, and replay the resulting complete
matches. A featured three-game match repeats with and without inspection, with
identical bot decisions. These are automated interface tests, not manual UI
acceptance. To retain their recordings and response/query counts, use a fresh
directory:

```sh
MAGIC_SESSION_ARTIFACTS=artifacts/my-live-session cargo test -p mtg-runner --test session
```

The [native client](LIVE_CLIENT.md) connects live board/decision controls to this
controller through a background worker, with strict text-deck admission and input
review. Release-catalog qualification and complete manual-match acceptance remain
open. This controller does not complete M6 or qualify the selected Legacy roster.

### Recording contract

Each game's seed is the first eight bytes, interpreted as little-endian `u64`, of
SHA-256 over `Magic_AI match game seed v1\0`, the root seed as little-endian `u64`,
and the one-based game number as little-endian `u32`. The expanded main deck uses
sorted card names. The game engine then owns shuffles, mulligans and all subsequent
random outcomes. Seed changes do not imply matching trajectories after different
decisions.

A schema-1 match recording contains the configuration, ordered match decisions,
complete ordinary game recordings, final score, and match/engine/content hashes.
Verification reconstructs match decisions, checks the submitted games against
the issued decks, starting player and derived seed, and verifies every game
checkpoint and consumed random outcome. It rejects incomplete matches, extra
events after the winner, incorrect scores and exceeded game/decision limits.
It replays recorded legal choices; it does not rerun policy selection or prove
that a supplied plan generated those choices. Repeated self-play trials separately
check policy determinism with complete byte comparisons and source/binary hashes.
Recordings contain privileged information and must not be handed to bots.

## Evidence and limits

The controlled fixture uses Forest, Grizzly Bears and Craw Wurm, with two creatures
of each kind in its sideboard. It is an integration fixture, not a replacement
for the selected Legacy roster. Tests cover multi-game results, loser and draw
chooser rules, unequal exchanges, public counts, private proposals, observed-card
plans, pool preservation, invalid-action atomicity, deterministic repetition,
seed/replay tampering, technical failures and CLI verification. All names in the
featured Izzet registration now have development definitions. A complete-match
integration test checks the exact registration, public evidence for sideboarding,
private first submissions, conserved 60/15 partitions and game request/replay
agreement. Unknown cards still fail admission.

## Featured Izzet match trials

`fixtures/matches/featured-izzet-mirror.json` uses both exact copies of the source
60-card main deck and 15-card sideboard. Both players choose to play first when
allowed. After observing an opposing Dragon's Rage Channeler, Cori-Steel Cutter
or Stormchaser's Talent in a public zone, they bring in two Pyroblasts, one
Hydroblast, one Abrade, two Unholy Heats, two Consign to Memory and one Gilded Drake.
They remove four Force of Will, three Daze and two Boomerang Basics. This fixed
mirror plan exercises relevant answers and the exchange creature; it is not an
optimized competitive plan. It leaves the other sideboard cards registered and
available without claiming that these trials exercise them.

```sh
python3 tools/run_featured_matches.py
python3 tools/run_featured_matches.py --verify
python3 tools/run_featured_match_jobs.py --output artifacts/gauntlet-featured-matches-new
```

The standalone driver defaults to seeds 1–4 and both initial choosers. It verifies
the registered list against the original text import, runs whole matches, checks
each match replay, and separately repeats self-play with byte-for-byte comparison.
Its manifest in `artifacts/featured-matches/manifest.json` pins Rust sources,
the driver, exact fixture, source deck, binary, inputs, logs and compressed full
recordings. Summaries report the public cards seen before each exchange and the
cards actually cast in each game. Technical failures carry no match result.

The campaign driver requires those standalone trials and a new output directory.
It runs one worker, two workers, a completed-campaign resume with three workers,
and a separate campaign cancelled after its first committed match then resumed
with three workers. The final audit requires identical complete match bytes across
all paths and preserves committed receipt hashes. Canonical recordings include
all embedded game decisions, observations, random outcomes and state hashes;
matching final scores alone cannot pass this audit.

The last full campaign checkpoint is `artifacts/gauntlet-profile-featured-matches`.
Recheck its artifacts with
`python3 tools/verify_featured_match_jobs.py --directory artifacts/gauntlet-profile-featured-matches`;
Its verifier requires the recorded source/binary checkpoint; newer builds reject
stale evidence. Add `--replay` to also
repeat standalone policy execution and replay verification. These integration
trials do not supply an independent reference-engine match oracle, full featured
card qualification, a win-rate estimate or a completed M3/M5 acceptance gate.

The tournament source is the official WPN-linked February 27, 2026 MTR snapshot,
archived in `data/rules/MTG_MTR_2026_Feb27_EN.{pdf,txt}` with hashes and retrieval
metadata in `data/rules/tournament-manifest.json`. Relevant sections are 2.1–2.3,
3.16 and 6.1; the pinned Comprehensive Rules also cover 100.6 and 103.1.
Clocks, penalties, intentional draws, concessions, companions, outside-game card
access, and in-game restart effects are not implemented by this match layer.
Full sideboard mechanics, archetype plans, reference-engine match validation,
full-roster match qualification and complete manual-client acceptance remain required
work. The live development client now connects the shared human decision flow.
