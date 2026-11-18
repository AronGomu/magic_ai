# F01 cross-engine boundary check

The Forge and XMage revisions in [the reference pins](../../data/reference-engines.json)
cannot execute the pinned F01 trace through their existing controller interfaces.
The first unblocked attack in the retained trace demonstrates the missing seam
even with the attacker and defender already supplied to each engine.

## Required checkpoint

On turn 3, the project-authored Ridgeglass Runner attacks seat Two unblocked.
Indices refer to the zero-based decision and checkpoint arrays in the retained
recording. Checkpoint `n` is the state before decision `n`.

| Checkpoint | Rust decision pending | Seat Two life | Pending damage |
| --- | --- | ---: | --- |
| 58 | One assigns 3 to Two | 19 | Empty |
| 59 | Two submits an empty assignment | 19 | 3 from Ridgeglass Runner to Two |
| 60 | One receives priority | 16 | Empty |

The Rust [damage action](../../crates/mtg-core/src/game/combat.rs) validates each
seat's submission and keeps damage pending until the second submission. The
[policy](../../crates/mtg-policy/src/decisions.rs) spends one work unit for the
attacking source and visits a separate empty prompt for the defender. This
intermediate state is required in both actor observations, the state hash and
replay verification. Matching life at the next priority window establishes
agreement on the damage outcome only.

## What the pinned engines expose

- **Forge** runs `Combat.assignCombatDamage(false)` and
  `Combat.dealAssignedDamage()` together in `PhaseHandler.onPhaseBegin`.
  `Combat.assignAttackersDamage` puts unblocked damage directly in the damage
  map. Its per-creature `PlayerController.assignCombatDamage` callback is on the
  branch for an attacker with blockers. Stepping to the phase with both test
  controllers set to reject any assignment for the original probe creature
  still reduces life from 19 to 16.
- **XMage** calls `CombatDamageStep.beginStep` before priority in the phase
  scheduler. `CombatGroup.assignDamageToBlockers` takes the
  `unblockedDamage` branch and calls `defenderDamage` directly.
  `assignDamageToAttackers` skips an empty blocker list. Running the native step
  entry reduces life from 19 to 16 without a damage-selection callback or
  player-query event.

An adapter needs a native turn-action boundary that accepts and validates a
seat's entire assignment, including an empty submission, exposes pending
damage in between, and applies it after the second submission. Reconstructing
those decisions and checkpoints in the adapter would move rules validation
and state transitions outside the native engine. Feeding recorded answers or
collapsing the two decisions into phase entry would change the policy work and
recording contract. Either approach would measure a different workload even if
the authored decks and shuffle were portable. The alternative of adopting a
shared coarser contract would require a new workload plan and baseline.

## Reproduce

From the project root, with the pinned reference checkouts and cached Maven
toolchain and dependencies under the primary checkout's `.tmp` directory:

```sh
bash tools/f01-probes/run.sh
```

Pass the path to the retained Rust measurement directory as the first argument
if it was moved. The runner takes the shared serial BUILD lock, compiles and
runs both tests headlessly in disposable checkouts with a private Maven cache.
The receipt identifies the earlier runner used for the retained execution. The tests use only the project-authored Ridgeglass Runner
characteristics relevant to the damage step. They construct a minimal combat
state and exercise the native damage path. The same command verifies the
archived Rust sample integrity and checks both observations around decisions
58 and 59. It writes logs and reports into a fresh artifact directory.

The [receipt](cross-engine-receipt.json) records the results. The native probes
test correctness only. The Rust measurement receipt, plan and historical pilot
evidence retain their original identities.

An untimed Rust release preflight from `41b7d8ce` also failed the workload
requirement. The game ended with a winner, with creature casts `[4, 0]`, one
targeted cast and zero nonempty blocks. The retained baseline had creature
casts `[5, 2]`, two targeted casts and three nonempty blocks. The preflight
rejected the current game before it could establish a trace identity.

An exploratory seed sweep used the same release binary and copied fixture
inputs with only the seed changed. Seeds 2 through 10 all failed the untimed
preflight. Seat Two cast no creatures and no game registered a nonempty
block. The original workload plan and timing receipt were left intact.
A second exploratory variant gave seat Two a green-only land while keeping the
same mana amount and life cost. Seeds 2 through 5 still produced zero creature
casts for seat Two and zero nonempty blocks. These untimed runs establish no
replacement baseline.
