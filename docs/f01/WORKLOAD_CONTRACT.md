# F01 interactive workload compatibility audit

Source checkpoint `f6402f23a69a552e3741fa00f5724f1466fdd630` and the
[reference pins](../../data/reference-engines.json). This is an untimed audit.
The retained F01 plan requires two native, validated seat submissions during
combat damage, including the intermediate state. [The original probes](CROSS_ENGINE.md)
show both native engines bypass those submissions during unblocked combat.
A new contract can explicitly classify forced assignments as engine work. For
a contract that retains genuine damage allocation, the pinned headless Forge
controller interface also needs a native validation seam. The original probe
below demonstrates that gap at the pin. A [project-local Forge patch and
headless receipt](FORGE_DAMAGE_SPLIT.md) cover unordered attacker splits with
no defender overflow. A narrower game with exclusively forced damage is
plausible, with no complete three-engine preflight yet.

## Candidate contract `f01-interactive-v2`

This version names a proposed benchmark boundary. It needs its own game inputs,
policy identity, recording schema and independent qualification receipts.

- **Start and finish.** Start before opening draws with the same ordered decks
  of project-authored definitions, 20 life, seven-card opening hands, fixed
  starting seat and single-game two-player rules. Pin card instances by deck
  slot, including duplicates. Supply a common typed random input for every
  shuffle, with purpose, seat, bound and draw index checked at consumption.
  Record realized permutations and draws. End at the first rules winner;
  budget limits, disconnects, concessions and harness limits fail preflight.
- **Player decisions.** Keep mulligan/keep and bottoming, priority with an
  actionable option, attack and block declarations with alternatives,
  creature/instant casting, creature target choice, mana source/color/payment
  and cleanup discard if reached. Keep damage division wherever two
  observably distinct legal allocations exist. Expose the engine legal menu
  or a documented engine legality query with the same effect and the same
  actor-visible information. An empty attack or block is a decision when
  another declaration is legal. A pass counts as a decision when a rule
  action is available, even when the policy always passes in that position.
- **Forced transitions.** Pin the ordered step and reason for each automatic
  transition, including pass-only priority, empty declarations with no
  alternative and unique damage assignments. Record their effects and charge
  elapsed work to the engine. An explicit Rust forced submission may run
  through the Rust validator as engine work. Native engines may perform the
  same forced action at step entry. Use checkpoints surrounding the shared
  automatic transition, with neither an invented native prompt nor an invented
  intermediate native state. Verify that no actual choice occurs during the
  transition. An unrecognized callback or skipped branch fails the adapter.
- **Transactions.** A cast can be recorded as one transaction with ordered
  target and payment subchoices when the actor information, legal
  alternatives, cancellation behavior and committed result agree. Each
  source activation and color actually applied is retained. A multi-source
  damage batch can group per-source callbacks only when earlier callbacks
  expose no additional information or remove alternatives and the engine
  validates the batch before damage is applied. The workload must fail on
  a genuine choice that cannot be represented at either boundary.
- **Common policy.** Pin one implementation over normalized actor menus and
  observations. Specify canonical instance ordering, tie-breaks, fallback,
  units for candidate visits, funding queries and alternative evaluation,
  and reset points for decision or transaction budgets. Audit the ordered
  per-decision work vector and policy inputs, including nested calls. The
  Rust Generalist's 10,000-unit budget is meaningful with its Rust prompt
  generation and bounded funding search. Giving the Java engines 10,000
  nominal units with their own policies would compare different work.
- **Recording and replay.** At the initial state, each canonical decision
  and automatic transition, and termination, record both seat observations,
  the actor's legal prompt, result and state digests. The observations
  include life, mana, phase/priority, visible zones with identities, stack
  items and targets, combat, damage and result. Hash ordered libraries and
  other hidden state separately from policy inputs. Pin a canonical
  encoding and normalization for zone-change identities, marked damage,
  tapped status and turn readiness. Preserve a native state digest and
  provenance per engine in addition to the shared semantic digest.
  Replay the artifact from the start through each originating engine's
  validators, check every checkpoint and tape cursor, and verify the
  reread recording after a file and parent-directory sync. The live timed
  game selects answers anew. Playback of accepted answers is replay work.

## Boundary audit

| Boundary | Rust at the checkpoint | Forge pin | XMage pin | Qualification requirement |
| --- | --- | --- | --- | --- |
| Start, draw and shuffle | `Game::start_with_random` shuffles in starting-seat order from a bounded tape, draws seven, then exposes mulligan. | `Match.prepareAllZones` shuffles via `Player.shuffle` and `MyRandom`. `GameAction.startGame` selects the starting player and draws. `MyRandom.setRandom` can inject draws; distinguish seat shuffles from other calls and disable filtered hands. | `GameImpl` accepts a starting player and has `skipInitShuffling`. Initial and later `PlayerImpl.shuffleLibrary` use `Library.shuffle` and the process-wide seeded `RandomUtil`. A seed alone does not address draws by seat, event and bound. | Demonstrate identical deck order and actual random consumption. An ordered-library setup can be an explicit new input boundary if the same setup is used on all three; later shuffles still need a verified deterministic path. An event-scoped random hook is needed for a shared native shuffle tape where the public API cannot inject and attest it. |
| Keep, redraw and bottom | `opening::apply_choice` gathers both declarations, redraws, then visits bottom choices. | `MulliganService.runPlayerMulligans` redraws and tucks immediately after a seat declines to keep, before visiting the other seat. | `Mulligan.executeMulliganPhase` gathers declarations before redraws. `LondonMulligan.mulligan` redraws and bottoms within each seat's call, using individual card selections. | Exercise take/keep alternatives, including a round where both seats take. If the contract retains the same interleaved checkpoints, the Forge scheduler must change and XMage must expose or align the ordered bottom transaction. Grouping the round requires an explicit common observation/ordering rule and evidence that no information leaks into selection. The old opening adapters use scripted answers and stop before normal turns. |
| Priority, mana, targets and cast | `choose_decision` dispatches engine prompts. `funding::priority_plan` can return a single validated `PayWithManaAbilities` action with ordered activations, target and payment. | `PhaseHandler.mainLoopStep` calls `chooseSpellAbilityToPlay` then delegates play to the controller. Target choice and payment are separate controller paths. | `GameImpl.playPriority` calls the player; `PlayerImpl.getPlayable` and `activateAbility` expose engine enumeration and execution. Production `HumanPlayer.playMana` requests payment within casting. | Trace normal priority and resolution with a real cast/cancel/pass choice and red/green alternatives. Use native activation/cast and cost validation. Equal menus must include legal targets and sources; neither recorded actions nor a shadow rules implementation can supply them. The recent [basic-land probe](../basic-lands/REPORT.md) verifies land play, immediate mana and step expiration for two basics only. |
| Attack, block and cleanup | `combat::declare_attacks`, `declare_blockers` and `turns` validate submissions and expose explicit empty declarations and discards. | `PhaseHandler` calls controllers with mutable `Combat`. Attacks go through `CombatUtil.validateAttackers`. The normal two-player block input uses `CombatUtil.validateBlocks` in `InputBlock`; a headless controller must ensure it goes through that native validator. | `DeclareAttackersStep` and `DeclareBlockersStep` enter `Combat.selectAttackers` / `selectBlockers`; the combat loop has restriction/requirement checks. | Show equivalent menus, native rejection of an illegal declaration, no bypass of normal restrictions, and matching post-declaration priority and cleanup/discard. Label absent or forced callbacks explicitly. |
| Combat damage | `combat::assign_damage` validates exact sums, sources and recipients, then queues the attacking seat until the defending seat submits. | `Combat.assignAttackersDamage` takes the unblocked path automatically. With multiple blockers it consumes a per-source controller map. Forge's desktop allocation dialog gates submission; direct combat-map consumption applies the underfilled answer in the probe below. | `CombatDamageStep.beginStep` runs assignment and application before priority. `CombatGroup.blockerDamage` skips single-recipient division without trample and calls `getMultiAmountWithIndividualConstraints` for multiple blockers. The production server `HumanPlayer` checks responses via `MultiAmountType.isGoodValues`; directly overriding the callback skips that check. | For genuine splits, promote or reuse native validation at the callable headless commit boundary and prove legal alternatives and atomic invalid-answer rejection. XMage's native response-validation route is a candidate for per-source choices and needs a headless negative test. It does not implement the original per-seat pending state. |
| Observations, replay and durability | `GameLog` journals both observations, re-executes to build and verify the recording, and the profiler includes encoding and durable write. | Engine snapshots and game events exist. The warm test adapter retains per-fixture projections, without the complete live two-seat journal or native replay verifier. | Bookmarks and game state saving exist. The warm test adapter similarly retains fixture projections. | Implement the shared recording schema and fresh, engine-driven replay verification. Demonstrate stable identities, equivalent hidden-information exposure, strict rejection of modified prompts/actions/random inputs and equivalent file durability. |

Source anchors on the Rust side are [opening](../../crates/mtg-core/src/game/opening.rs),
[turn scheduling](../../crates/mtg-core/src/game/turns.rs),
[combat](../../crates/mtg-core/src/game/combat.rs), [policy dispatch](../../crates/mtg-runner/src/lib.rs),
[funding](../../crates/mtg-runner/src/funding.rs),
[live journal](../../crates/mtg-runner/src/recording.rs) and
[replay validator](../../crates/mtg-replay/src/rules.rs). The Java names in the
table refer to the pinned sources, not to local changes in reference worktrees.

## Native allocation probe

The [Forge prototype](../../tools/f01-probes/forge/MagicAiF01AllocationBoundaryTest.java)
uses native combat damage phase entry with an authored 3/5 attacker and two
authored 1/5 blockers, modern unordered damage allocation and no trample.
Combat declarations are setup for the probe. One headless controller callback
for the attacker supplies each proposal, and the test reads actual marked
damage from the native cards after the phase action. The return proposals are
test vectors for validation, with no benchmark policy running.

| Proposal | Marks on the two blockers | Evidence |
| --- | --- | --- |
| `[2, 1]` | `[2, 1]` | A real division takes effect. |
| `[1, 2]` | `[1, 2]` | Another legal division changes the resulting state. |
| `[1, 1]` | `[1, 1]` | Invalid under-assignment is applied. |

All three assertions passed on Forge `75a77f431f84c32dda05c43a44980acbaef872f0`
(tree `02ff06455c0accb4109bfac43cf344a95d6d877b`). The third case is a
reproduction of the bypass. A qualification test should require rejection
before marks, life, triggers or replay checkpoints change, then allow a legal
retry. A project-side validator cannot count as native rules execution.

Retained [Surefire report](/home/aron/Projects/Magic_AI/artifacts/f01-allocation-dyVHrU/forge.xml)
SHA-256 `49870f6defc9807908b03e483ff662e41c807ed6fa837702c2d620f314ee8942`.
[Test log](/home/aron/Projects/Magic_AI/artifacts/f01-allocation-dyVHrU/forge.log)
SHA-256 `e5cb6817bafec456de6ac12402398888d538b86c1e8bfcf345496354577bfd65`.
Probe SHA-256 `d95bec14cd368f1281d07ee082b35fed2705a7702f3a6a2d8329c0b0ebaa945e`.
Execution used JDK 27, Maven 3.9.11, no display or desktop input, a disposable
source tree and dependency cache, and the common Git serial BUILD lock, held
from `20:31:00Z` to `20:31:36Z` on 2026-11-18 after the workspace suite
released it. The checkout under `.tmp/references` supplied pinned Git objects.

Reproduce from the project root with the cached toolchain and dependencies:

```sh
(
    set -euo pipefail
    shared=$(git rev-parse --path-format=absolute --git-common-dir)
    deps="$(dirname "$shared")/.tmp"
    pin=$(jq -er .forge.revision data/reference-engines.json)
    name=MagicAiF01AllocationBoundaryTest
    module=forge-gui-desktop
    probe="tools/f01-probes/forge/$name.java"
    exec 9>>"$shared/magic-ai-serial-build.lock"
    flock -x 9
    unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
    export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
    scratch=$(mktemp -d)
    trap 'rm -rf -- "$scratch"' EXIT
    mkdir "$scratch/forge" "$scratch/home"
    cp -a --reflink=auto "$deps/m2" "$scratch/m2"
    git -C "$deps/references/forge" archive "$pin" | tar -x -C "$scratch/forge"
    cp "$probe" "$scratch/forge/$module/src/test/java/forge/ai/simulation/"
    cd "$scratch/forge"
    "$deps/toolchains/apache-maven-3.9.11/bin/mvn" -B -ntp -o \
        -Dmaven.repo.local="$scratch/m2" -pl "$module" -am \
        -Dtest="forge.ai.simulation.$name" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true -Duser.home="$scratch/home" test
)
```

## Open timing gates

1. Choose and pin the new boundary and fixture. The local Forge patch covers
   unordered attacker splits among multiple blockers. Keeping genuine divided
   damage requires an XMage response-path check and native validation for any
   additional allocation shapes reached by the fixture. Preserving the
   original pending seat submissions requires changes in both engines. A
   narrower contract must explicitly specify forced damage and reject any
   state in which damage allocation has alternatives, including states
   reached after a real multi-block choice. Use original card definitions
   compiled from common inputs and align opening order and random consumption
   before starting the full-game adapters.
2. Run untimed live self-play on both seats in all three with the shared policy.
   Require a rules winner, creature casts by both seats, a genuine target
   choice and a nonempty block chosen from alternatives. Match the full
   ordered semantic trace, both observations, legal menus, selected answers,
   automatic actions, random tape and work vector. Use branch/negative probes
   for choices the canonical trajectory misses. Quietglass's retained Rust
   preflight has 459 decisions, 18 staged payments and 29,287 work units.
   Its earlier release binary reproduced the receipt during this audit.
   This is Rust interaction evidence and carries no native qualification.
3. Qualify all three recording writers and native replay verifiers. Then pin
   host, CPU affinity, filesystem, binary and runtime configurations. In each
   of at least three fresh processes, run an untimed preflight, equal discarded
   warmups and equal measured iterations. Count live game, live journal,
   replay build and verification, encoding and synced write in production
   wall, with the reread audit before sample acceptance. In a separate
   diagnostic pass, attribute observation/menu generation and validated
   execution to engine work, shared policy evaluation to policy, and
   journaling, replay, encoding and durable write to recording. Report decision
   latency, RSS/peak RSS and durable bytes alongside production wall. Any
   mismatch aborts the sample set.

The archive's offline audit reverified three Rust warm processes and 15 durable
recordings. This audit produced zero timing samples.

## Interrupted validation attempt

A later run retained a [pinned baseline report](../../artifacts/f01-validated-allocation-0FP5s6/pinned.xml)
with three passing observations. Its [patched build log](../../artifacts/f01-validated-allocation-0FP5s6/patched.log)
ends during desktop-module checks, before a patched allocation test report.
The baseline verifies the earlier probe. Patched validation and benchmark
eligibility remain open.
