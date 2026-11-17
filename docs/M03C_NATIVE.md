# M03C executed validation and BUILD release

Implemented and executable validation passed; parent acceptance/independent review
remain pending. Zero cards or decks qualified. No M03D successful-defeat/anthem
or whole-card credit. BUILD was granted after the initial tooling submission and
is released with the final handoff. No agents, worktrees, merge into main,
remote push or PR were performed.

## Integrated source and behavior

Accepted main `ca5f60d4` was merged into this branch as `0e6b4a2a`, including
accepted Veil and M03B `273c006075c09a7fdf31888b5f63560d45b6d22f`.
There were no merge conflicts. The final desktop delta remains the combat form
state/selector hunks; Siege routing, optional casting/payment forms, loyalty and
Liliana discard/search, U02 helper/versioning/export packaging are preserved.

Runtime/API seams are described in [M03C.md](M03C.md). The intermediate
comparison contract, source-backed third-original disposition and receipt gates
are described in [M03C_TRACE.md](M03C_TRACE.md). Final receipt:
[m03c-native-validation.json](m03c-native-validation.json).

## Executed checks and precise source boundaries

| Check | Result and boundary |
| --- | --- |
| Full default workspace | 744 passed, 48 child-only helper entrypoints ignored at their direct entrypoints and exercised indirectly by supervisor tests; no failed tests. This run precedes the equivalent Clippy let-chain correction and subsequent GUI accessible-label fix. It is not represented as a full-workspace run after those corrections. |
| Final core/policy/replay packages | 311 passed after the let-chain correction, including five focused combat tests, bot destination/damage, M01/M02, actual Veil replay and the existing pinned Kaladesh/Stifle replay with both views/defense lifetime. The subsequent GUI label change does not alter these packages. |
| Final ordinary M03C replay probe | Both pinned attack/blocked cases execute twice, verify normally and bind every captured snapshot to its replay state hash. Source-bound frozen test executable, probe, inputs and receipts retained. |
| Native XMage V2 | Three wrapper tests passed with zero failures/errors/skips. First two call the unchanged attack originals and compare actual intermediate execution to Rust. Third calls the unchanged protector original and records the documented silent-rejection behavior; no Rust original-translation credit. All pinned archive source files and 16 actual compiled observer/engine/companion classes are bound and classes frozen. |
| Intermediate comparison | Passed: actual permanent attack candidates, identity-bound declarations, protector/defender, legal blocker sets, accepted blocks, accepted Rust damage/unique defender prompt, actual native damage events, before/after damage/SBA and original stopping boundaries. Both Rust public observations are checked against actual replay-bound snapshots. |
| Mutations of executed evidence | 16 rejected, including wrong identities/routes/blockers/damage, missing pre-damage state, snapshot hashes, second-view protector, third-original predicate, failed receipts, wrong JUnit method, changed input/result bytes and frozen binary corruption. Independent copies only. |
| Final GUI package | 28 matched client/helper/test binaries built and frozen with unchanged source inventory. |
| Focus-isolated GUI targets | 34 passed across eight targets, with eight child-only U02 entrypoints exercised indirectly; no failed targets. Includes new human battle selection/submission with accessibility checking enabled, Siege forms, Veil private choices, full play/export, replay cancellation and U02 supervisors. |
| Non-native tooling | 37 M03C tests passed; five existing host/parser adversaries and six existing focus-safety tests passed. Synthetic parser/provenance tests grant no native runtime credit. |
| Quality | Default and GUI-feature workspace/all-target Clippy with warnings denied pass. Workspace fmt check, Python byte-compilation and diff whitespace checks pass. |

The final core change after the broad run is only collapsing nested `if` into an
equivalent let-chain. Native/Rust probes and the full 311-test affected-package
set were rerun on that source. The human destination ComboBox subsequently gained
an explicit visible/accessibility label; a fresh paired GUI package and all eight
selected GUI targets passed on that final desktop source. Exact file matrices in
the receipt distinguish these boundaries; no prior log was resealed as a later
run. Current GUI-feature Clippy compiles all workspace targets on final source.

## Actual intermediate evidence

The first original removes Belenon's defense 5→3 while leaving the defending
player at 20. The blocked original routes Two's bear to the attacker despite
One controlling the attacked battle, marks both bears for 2 damage before SBA,
then puts each in its owner's graveyard and leaves defense at 5. Both preserve
the actual entry-created Knight. Destination UUID/ObjectId stability is checked
within each execution, not inferred from equal card names or scripted actions.

The final comparison requires each native phase to occur in its real step,
including post-SBA priority in Combat Damage and the final End Turn stopping
boundary. Rust's damage/SBA commit is atomic; no invented intermediate Rust
priority is compared. The native pre-SBA marks supplement the actual accepted
Rust pending assignment, unique-recipient defending prompt and immediate
post-commit public state.

The third original intentionally scripts an illegal protected-battle attack.
Actual execution shows the creature-level predicate true, the destination absent
from the engine's defender set, no declared group/tapping/state change, and the
original's assertions passing. The helper consumes a void declaration call whose
engine rejection is not returned to it. The disposition is a narrowly documented
harness behavior difference, **not a rule disagreement or passing Rust original
translation**. Parent review decides whether to accept this permitted disposition.

## Failure preservation

All outputs are fresh under `artifacts/m03c/`; historical artifact/.tmp sources
were read only. Old comparator/adapter/runner, old input descriptors and initial
validation receipts remain byte-identical. Failures retained include:

- Rust attempt 01: the prepared replay omitted its mandatory result assertion.
- Rust attempt 02: the direct game used no random tape, whereas ordinary replay
  initializes an empty tape. Assertions and the constructor were corrected;
  final probe matches every actual snapshot hash.
- Native `trace-01`: the observer incorrectly expected a strict-mode assertion
  from the third original. The actual original assertions passed, disproving that
  hypothesis. Its failed wrapper/JUnit, traces, source copy and compiled classes
  remain intact. Fresh `trace-03` is the final expanded-class receipt.
- Comparison 01: an empty battle vector is omitted by serde before entry; the
  checker now handles that representation while still requiring actual battle
  state when a battle exists. The failed JSON receipt remains intact.
- Clippy default 01: nested conditional; corrected without changing behavior.
- GUI package/run 01: the new ComboBox lacked an accessible name. The test kept
  accessibility checking enabled. The control was labelled, not the check
  disabled; fresh package/run 02 passed.
- Initial fmt check on the updated test required a line wrap; its diff is kept.
- Synthetic native gate fixtures initially lacked Maven module pom metadata,
  including when companion classes were added. The stricter inventory correctly
  rejected their fake class files as extra sources. Logs and corrected reruns
  remain separate. The real native source package `mage/target` is fully checked.

Frozen artifacts include 115 broad-workspace executables, final affected-package
executables and their source/input snapshots, failed and final replay probes,
28-binary GUI packages for both failed and passing runs, and native classes for
failed/final runs. Negative-test copies contain deliberately corrupted bytes and
are labelled by their rejecting outer receipts; they must not be used as passes.

## Focus isolation and reproduction

Ordinary/native tests were headless. GUI build/run used
`tools/run_m03c_hosts.py`, wrapping the existing paired U02 package runner with
an allowlisted environment, empty private HOME/config/cache/data/runtime,
mode-0700 runtime directories, no DISPLAY/WAYLAND_DISPLAY/Xauthority/D-Bus or
compositor/global-input endpoint. Rendering was application-local egui/WGPU
Harness surfaces, and input was local AccessKit/egui events only. No host window,
workspace, focus, pointer, keybinding or configuration operation occurred.
These automated tests do not claim a manual human session. The final process
audit records no surviving owned test/helper/compiler process.

Representative reproduction (choose new absolute paths; native tests/builds serial):

```sh
python3 tools/run_m03c_originals.py prepare /absolute/new/native
python3 tools/run_m03c_trace_native.py /absolute/new/native --attempt trace-01
python3 tools/run_m03c_trace_rust.py /absolute/new/rust
python3 tools/compare_m03c_trace.py /absolute/new/rust /absolute/new/native/runs/xmage/trace-01 /absolute/new/comparison.json
python3 tools/check_m03c_executed_negatives.py /absolute/new/rust /absolute/new/native/runs/xmage/trace-01 /absolute/new/negative-checks
python3 tools/run_m03c_hosts.py build /absolute/new/gui-package
python3 tools/run_m03c_hosts.py run /absolute/new/gui-package /absolute/new/gui-run --target test-test-m03c_forms --target test-test-m03b --target test-test-decision_forms --target test-test-m01_forms --target test-test-veil_forms --target test-test-play_gui --target test-test-replay_process_gui --target test-lib-mtg_desktop
cargo test --locked --offline -j 1 -p mtg-core -p mtg-policy -p mtg-replay
cargo clippy --locked --offline -j 1 --workspace --all-targets --features mtg-desktop/gui-tests -- -D warnings
cargo fmt --all -- --check
python3 -m unittest discover -s tools -p 'test_m03c*.py'
```

Use the command receipt wrapper and remove host display variables for ordinary
Cargo checks, as in the retained receipts. All graphical checks must continue to
follow [TEST_FOCUS_POLICY.md](TEST_FOCUS_POLICY.md). No native command remains
pending for this implementation; parent/independent review and full-M03/M03D
qualification obligations remain separate. Unapplied retrospective proposals:
none. No old acceptance, discrepancy or historical failure was promoted.
