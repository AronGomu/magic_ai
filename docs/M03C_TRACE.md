# M03C parent-review continuation: intermediate native evidence

This section retains the initial tooling-submission boundary. Executed follow-up
and corrected third-original observations are recorded in [M03C_NATIVE.md](M03C_NATIVE.md).
At that initial boundary: **No Cargo, rustc, Maven, Qt,
compiled binary or graphical test had been executed.** Native acceptance was
pending and M03B retained BUILD. Zero cards/decks remain qualified.
The original final-state comparator, native adapter/runner, validation receipt
and historical outputs are unchanged. This continuation adds separate V2 tools
and supplements the ordinary replay test with actual snapshot exports.

## Meaningful executed boundaries

The V2 Java observer subclasses the pinned `BattleDuelTest`, calls the original
first-two methods unchanged, and captures engine state at:

| Boundary | Native engine data | Rust execution data |
| --- | --- | --- |
| Before declaration | Actual `canAttack` predicate, permanent UUIDs, controller/protector | Actual attack prompt and initial public/snapshot state |
| After declaration | `CombatGroup` attacker UUID, exact defending UUID and defending player | Snapshot `AttackState` destination ID/defending player |
| Before blocks | `CombatGroup.canBlock` for all untapped creatures, including creatures controlled by the battle controller | Core `BlockPrompt.legal_pairs` and actor |
| After blocks | Real group blocker UUIDs | Accepted snapshot blocker sets |
| Before damage | `COMBAT_DAMAGE_STEP_PRE` watcher state | Both public views, snapshot and combat damage prompt |
| Assignments/damage | Actual combat `DamagedEvent` source/recipient UUID/amount | Accepted active assignment in `pending_damage`; defending seat's actual unique-recipient damage prompt |
| Applied damage, before SBA | `COMBAT_DAMAGE_STEP_PRIORITY`: marked damage on both bears, or removed defense | Rust applies damage and SBA within one transaction; no artificial intermediate Rust priority/snapshot is invented |
| After damage/SBA | First actual player priority callback after the above event | Snapshot/public observations immediately after the defending damage assignment commits |

Native `Phase.playStep` calls `beginStep` then priority. `CombatDamageStep` marks
and applies combat damage before firing its priority event; `GameImpl.playPriority`
checks SBAs before calling `TestPlayer.priority`. Their pinned source hashes are
included in `fixtures/m03c/trace-source-pins.json`. These hooks do not patch
native engine sources or infer a declaration from the scripted attack input.

The comparator requires these boundaries in order. It checks stable defending
identity across phases, correct controller/protector and blocker routing,
identity-bound accepted blocks, actual damage events, no player redirection,
both bears marked for lethal damage simultaneously before SBA, and both owners'
graveyards immediately after SBA. It checks both Rust observations against the
hash-bound actual snapshot for combat, life, public identities, control, tapped
state, counters, protector and marked creature damage. Exact assignments are
bounded to the single-recipient original branches; this is not a general
multiblocker assignment equivalence claim. The unchanged final comparator also
checks the real Knight's final controller and 2/2 stats.

`crates/mtg-replay/tests/m03c.rs` now records a snapshot string after every
successful real `Game::act`, plus the initial snapshot. It executes the ordinary
replay twice, verifies replay against the definitions/current compiled source,
and asserts each snapshot's SHA-256 equals the corresponding replay checkpoint.
Only then does it export the recording and `.trace.json` sidecar. The sidecar's
verification flag alone cannot pass the CLI acceptance gate.

## Third original: observed illegal-script silent-rejection discrepancy

The pinned `BattleDuelTest.testCantAttackBattleYouProtect` scripts Two's bear
attacking Belenon protected by Two on turn 2, prohibited by CR 310.9b. Actual
native execution corrected the initial source-only strict-failure hypothesis:
**the unchanged original completes its final assertions successfully**.

The observer records two separate actual predicates: the creature's
`PermanentImpl.canAttack` is true, while the destination UUID is absent from
`Combat.getDefenders`. `Combat.declareAttacker` rejects absent destinations before
adding a group/tapping the creature. `PlayerImpl.declareAttacker` exposes no
success return to its caller. `TestPlayer.selectAttackers` calls that void method
and marks its scripted action consumed without examining combat success. Thus
its strict-mode “no scripted action made” check is bypassed, even though no
attacker was declared. Pinned hashes cover all these sources. This is a
source-backed harness discrepancy, not evidence that the protected battle can
be legally attacked.

V2 now calls the third original unchanged with no expected exception override.
The gate requires original assertions passed, no unrelated strict failure,
actual turn-2 attacker predicate true/destination membership false, empty combat
groups, unchanged life/defense/permanent state, untapped bear and the expected
turn-2 final life/defense. The native source and output predicates are inspected,
not copied from a scripted input row. It records **no Rust full-turn translation
or original-comparison credit** for this third case. The authored Rust rejection
test retains authored credit only. Parent review decides this narrow disposition;
it does not silently translate the illegal script into a legal empty attack.

The first native observer run incorrectly demanded a strict assertion; its
wrapper failed after the actual original assertions passed. Its logs/results,
compiled observer/core classes and receipt are retained under `trace-01`. The
corrected observer uses a fresh `trace-02` attempt. This corrects the prior
handoff's source-only hypothesis rather than relabelling that failed run.

## Receipt and evidence gates

Use `tools/compare_m03c_trace.py`, not a direct call to the projection helper,
for acceptance. It first requires:

- Exact pinned native archive SHA and revision, every archived source file's
  bytes in the execution manifest, only the approved observer source overlay,
  source unchanged after execution and still unchanged at comparison time.
  The V2 inventory distinguishes the real `mage/target` source package from
  Maven build directories (a directory named `target` whose parent has a pom).
- Native exit zero, complete hashed JUnit XML with exactly the three named V2
  wrapper cases and correct class, zero failures/errors/skips, actual output
  set, full input inventories, log/adapter/runner hashes and compiled observer,
  original TestPlayer/BattleDuelTest and combat class hashes. The third case is
  independently gated as an illegal-script silent-rejection discrepancy.
- Rust build and execution exit zero, unchanged current source/definition tree,
  exact test artifact emitted by successful Cargo build JSON, frozen binary
  hash, exact test/filter command, hashed log showing one test passed with no
  ignores/filters, exact fixture and result inventories, probe/runner hashes.
- Ordinary replay schema/source/content binding, both complete replay outputs
  and sidecars, every actual snapshot hash matching its replay checkpoint,
  ordinary replay verification completed in the frozen source-bound test, and
  independent semantic expectations for each combat phase. Echoed input actions
  are not used to establish attacks, blocks or damage.

The comparator reserves a fresh output path before validation and retains an
`accepted: false` receipt on a failure. The native runners preserve failed
logs/results rather than deleting or replacing them. Input/result inventories
reject extra files, including files hidden inside a directory named `target`.

## Reproduction commands (requires exclusive BUILD)

Choose new absolute directories; never reuse any old evidence directory.
All runner subprocesses remove host DISPLAY/WAYLAND_DISPLAY. These are headless
processes only; no UI/input/workspace/focus changes are authorized.

```sh
# Original preparation only; read-only pinned historical source + dependency cache.
python3 tools/run_m03c_originals.py prepare /absolute/new/native
# Serial native executions; do not overlap another worker's BUILD slot.
python3 tools/run_m03c_trace_native.py /absolute/new/native --attempt trace-01
python3 tools/run_m03c_trace_rust.py /absolute/new/rust
# Mandatory receipt gates + both intermediate comparisons + third discrepancy gate.
python3 tools/compare_m03c_trace.py /absolute/new/rust /absolute/new/native/runs/xmage/trace-01 /absolute/new/comparison.json
```

Do not substitute old direct recordings or raw JSON for either run receipt.
If the third original behaves differently from the observed disposition, the gate fails and its
logs/checkpoints must be preserved for a newly reviewed disposition.
M03D's transformed anthem/successful-defeat companion closure remains excluded.

## Initial non-native checks (historical)

At tooling submission, 34 Python tests passed: six preserved legacy final-comparator tests and 28 new V2
checks. New tests include destination/defender/protector routing, blocker legal
sets and actual assignments, damage events, pre-SBA marks, immediate post-SBA
deaths, missing/reordered phases, replay hashes/verification, second-perspective
objects/counters, unrelated strict failures and unexpectedly allowed protector
attacks. Synthetic complete receipt bundles exercise positive gate structure;
mutations cover native source pins/classes, receipt outcomes, wrong/duplicate/
skipped JUnit cases, input inventories, Cargo artifacts, frozen binary bytes and
replay sidecars. These synthetic bundles provide **no native runtime credit**.
Standalone rustfmt parsing/check, Python byte-compilation and diff whitespace
checks also pass. Fresh logs are in `artifacts/m03c/review-01/`.

The fourth V2 test attempt failed because the synthetic Maven fixture omitted
module pom files, so the stricter source inventory correctly treated its fake
class files as untracked sources. Its log is preserved as `tests-fourth.log`.
Adding realistic module metadata corrected that fixture; no native failure was
run or hidden. Original comparator/adapter/runner and prior receipt hashes are
bound as unchanged in `m03c-trace-validation.json`.

At tooling submission native/Rust execution, actual trace equality, GUI
acceptance and regressions were pending. Executed outcomes are now in
[M03C_NATIVE.md](M03C_NATIVE.md); independent review remains pending. No agents, new worktree, main merge, remote
push or PR. No unapplied retrospective proposals. All historical artifact/.tmp
reads were read only; test focus policy was read and no graphical process or
host input/focus/workspace action occurred.
