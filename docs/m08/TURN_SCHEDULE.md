# M08 extra and skipped turns and upkeeps

Resolving instructions can insert an extra turn for either seat immediately
after the current turn, or make either seat skip its next turn or upkeep.
Extra turns run newest first and preserve the next regular player. A skipped
turn consumes one skip and performs no turn actions. Actual turns advance the
turn number after cleanup and perform untap even when upkeep is skipped.
An additional upkeep can be added immediately after the resolving controller's
current upkeep. It can itself be skipped, and each skip applies to one
occurrence. The draw step follows the final upkeep opportunity and is still
omitted on the game's first turn (CR 103.8a, 500.7, 500.9, 500.11, 503.1,
514.3a and 614.10–614.10a).

A delayed next-turn upkeep trigger waits for the first upkeep that begins in a
later turn. An extra upkeep within the creation turn leaves it pending. An
extra turn can satisfy it, and a skipped turn or upkeep leaves it pending.
A real upkeep collects eligible delayed and battlefield triggers together
for APNAP and controller ordering before priority. The delayed trigger keeps
its source identity and original controller after the source changes zones
(CR 603.3b and 603.7a–e).

Project-original fixtures use ordinary casts, artifact activations, a private
look acknowledgement, cleanup discard and trigger ordering. They exercise
both starting seats and check untap, turn counters, cleanup, the regular turn
order, first-turn draw suppression, and APNAP with delayed draws from both
seats. Rules recording schema 55 binds both seats' public schedule and the
snapshot hash. The runtime changes are in the existing source identity
inputs `game.rs`, `game/turns.rs` and `game/resolution.rs`.

## Validation

All 476 selected headless tests passed, including the two scheduling tests
that generated four verified recordings. Formatting and strict workspace
all-target Clippy passed. Across 54 baseline recordings, the case, content hash
and all checkpoints matched. The current verifier rejected the old recording
schema. The receipt preserves the initial fixture compile failure and the
passing rerun, along with source, toolchain, rules and Oracle pins.

Display sockets were unset. Desktop GUI targets were compiled by Clippy.
Validation did not open a desktop workspace or send desktop input. The serial
BUILD release probe passed.

## Remaining scope

The scheduler is for two players and individual turn grants. Simultaneous
multi-player grants, effects tied to a specified future turn, additional
beginning phases or steps outside the current upkeep, permanent effects that
repeat skips or grant additional upkeeps, and skip-then-act effects are open.
[CARD18/M08 scheduling validation](../card18-m08/VALIDATION.md) adds the
bounded native comparison with printed Mishra's Bauble, plus Rust replay
in both seat orientations. It retains two native differences and the Rust
upkeep fixture limits. Desktop acceptance and whole-card qualification
including CARD18 remain open.

[Validation receipt](turn-schedule-receipt.json)
