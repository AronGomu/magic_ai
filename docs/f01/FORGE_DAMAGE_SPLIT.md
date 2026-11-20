# F01 native Forge damage split receipt

The [project-local patch](../../tools/f01-probes/forge/native-attacker-damage-split.patch)
applies to Forge revision `75a77f431f84c32dda05c43a44980acbaef872f0`
(tree `02ff06455c0accb4109bfac43cf344a95d6d877b`) from the
[reference pins](../../data/reference-engines.json).

`PhaseHandler` enters the damage step and calls `Combat.assignCombatDamage`.
For an attacker controlled by the assigning player, with multiple unordered
blockers and no trample or alternative division in effect, `Combat` checks
the returned allocation against the exact live blocker instances, nonnegative
amounts and the full damage total. An omitted blocker receives zero. This
branch excludes any amount assigned to the defender. Forge validates the whole
proposal before writing to the card assignment ledgers or damage table.
`PlayerController.onInvalidCombatDamageAssignment` can return to request the
same choice again in the same phase entry. Its default throws on invalid
input. Forge's existing null deferral remains available when another attacker
is pending.

The [validated probe](../../tools/f01-probes/forge/MagicAiF01ValidatedAllocationTest.java)
runs native damage-step entry with an authored 3/5 attacker and two 1/5
blockers. Declarations are fixture setup. The controller returns test
proposals, then Forge validates, queues and applies combat damage. At the
rejection callback and at the retry prompt, the probe compares phase,
priority, both life totals, marked and assigned damage, waiting triggers,
stack and damage event count with the first prompt. After the accepted
answer, exactly four native card damage events occur and both blockers deal
their forced damage to the attacker.

| Initial proposal | Native rejections | Final marks on left and right blockers |
| --- | ---: | --- |
| `[2,1]` | 0 | `[2,1]` |
| `[1,2]` | 0 | `[1,2]` |
| `[1,1]` with total 2 | 1 | `[2,1]` after retry |
| 1 to the left blocker, 2 to the attacker | 1 | `[2,1]` after retry |
| `[-1,4]` with total 3 | 1 | `[2,1]` after retry |
| 1 to the left blocker, 2 to the defender | 1 | `[2,1]` after retry |

The atomicity check is relative to the prompt inside native phase entry.
It covers rejection of one source proposal. The two-seat pending checkpoint,
visibility across multiple genuine source prompts, legacy damage order,
trample, special assignment effects and blocker division remain outside this
receipt. The next native check for this fixture is XMage's production
`HumanPlayer` response path through `MultiAmountType.isGoodValues`. The
[full contract](WORKLOAD_CONTRACT.md) still has independent fixture, adapter
and recording gates. This run generated zero comparative timing samples
and no qualification receipt.

## Reproduction

Run [the headless runner](../../tools/f01-probes/run-forge-validated-allocation.sh)
from the project root.

```sh
tools/f01-probes/run-forge-validated-allocation.sh
```

On 2026-11-20, JDK 27 and Maven 3.9.11 ran offline while holding the common
Git serial BUILD lock. The runner disabled desktop display and session
variables, used a private copy of the cached Maven dependencies and built
separate archives of the pin with isolated home directories. Pinned Forge
reproduced all three original cases, including application of the underfill.
Patched Forge passed all six cases. Both suites had zero failures, errors
and skips.

| Retained artifact | SHA-256 |
| --- | --- |
| [Pinned Forge log](/home/aron/Projects/Magic_AI/artifacts/f01-validated-allocation-0FP5s6/pinned.log) | `b92455beb1c172b929c039a105f08e74abcb826a404fcf527e08475aaf4128da` |
| [Pinned Forge Surefire](/home/aron/Projects/Magic_AI/artifacts/f01-validated-allocation-0FP5s6/pinned.xml) | `3c20b208ac054d01c19c4f60c8576658005c464068590afba6a675e3410cb16d` |
| [Patched Forge log](/home/aron/Projects/Magic_AI/artifacts/f01-validated-allocation-0FP5s6/patched.log) | `c2a32233fae311fc00d8c8e58cc498780d096af971e5035f0c4de5f19e78a3d7` |
| [Patched Forge Surefire](/home/aron/Projects/Magic_AI/artifacts/f01-validated-allocation-0FP5s6/patched.xml) | `47985a1e878f10738563829aa7364870914778d5d6fdfd84fe170eafdda2cf1d` |
| [Original probe](../../tools/f01-probes/forge/MagicAiF01AllocationBoundaryTest.java) | `d95bec14cd368f1281d07ee082b35fed2705a7702f3a6a2d8329c0b0ebaa945e` |
| [Validated probe](../../tools/f01-probes/forge/MagicAiF01ValidatedAllocationTest.java) | `d84b1a0add5201baf8ccf6eef641c37e897688cdaac47ac9c7daf243ab9a8640` |
| [Native patch](../../tools/f01-probes/forge/native-attacker-damage-split.patch) | `e4756006e69be648abb887b5cd0808d377131982804eaf86525b5781553ff97f` |
| [Runner](../../tools/f01-probes/run-forge-validated-allocation.sh) | `9f4a59b476b4423da84c1e1b95c1aaa3e02977bb465ce45202ea9809629d5711` |
