# R01 retained disagreement investigation

**Historical partial checkpoint — superseded by [the completed native implementation](IMPLEMENTATION.md).**
The earlier nine-live-case prose double-counted the separate Dauthi finding; the
actual inventory has eight live cases plus Dauthi. Based on integrated main
`094304f7`. No engine/catalogue, P03 decision contract, S02 pool, reference checkout
or shared seal changed. No native build ran. The frozen runner is historical
schema 41, SHA-256 `cb6cf578cc88a13aa145f1373d57be6e5b4c22e479f3c85e991d5430eb5b867c`;
this is not validation of the current integrated Rust executable.

The tracked contract is [retained.json](../../data/r01/retained.json). It inventories
each of the 15 cases independently, retains the entire sealed before row and
fixture digest, and keeps the Dauthi finding separate. Fresh results are in
`artifacts/r01/final/audit.json`. The historical store is
`/home/aron/Projects/Magic_AI/artifacts`; it was only read. No evidence symlinks
or reference-tree writes were needed.

## Per-case disposition

“Terminal” below is a rules applicability correction to the comparison contract,
not raw equality. Rule 104.1 ends the duel immediately. Rule 800.4 departure
cleanup is a multiplayer rule (800.1), not an instruction to alter a completed
duel. Every original discrepancy value, full fresh Rust trajectory, and every
other selected native field must still match exactly. The adapter rejects a new,
missing or changed difference, an active outcome, or a changed native outcome.
It does not remove fields from historical output. This cannot excuse a live
choice, timing, payment, damage, draw, or game-result mismatch.

| Scenario | Independent witness and rules decision | Status |
| --- | --- | --- |
| forcePaysLastLife | One pays the last life for Force; Forge removes the losing player's spell from the terminal stack (2 versus 1). Cast payment and winner agree. 104.1/704.3 do not prescribe a post-duel stack representation. | Terminal container nonapplicable; raw unequal |
| brainstormOne | With one drawable card, draw failure waits for SBAs (121.4/704.5b); resolution and put-back choices complete. XMage then clears the losing player's library (1 versus 0) and graveyard. | Terminal container nonapplicable; raw unequal |
| brainstormShort | Two drawable cards, independently checked full trajectory; XMage terminal library is 0 versus Rust 2 and clears Brainstorm. This is not early termination of drawing or skipping put-back. | Terminal container nonapplicable; raw unequal |
| ponderEmpty | Empty draw loses at SBAs; XMage clears Ponder from the terminal graveyard. No library-size discrepancy. | Terminal container nonapplicable; raw unequal |
| priceCasterLoses | Caster loses after both damage assignments; complete pre-loss projection and winner agree. XMage clears Price from the terminal graveyard. 704.5a/104.1. | Terminal container nonapplicable; raw unequal |
| priceDraw | Simultaneous lethal damage gives a draw (104.4a); complete pre-loss projection agrees. XMage clears Price after that. This is independently checked rather than inferred from the caster-loss case. | Terminal container nonapplicable; raw unequal |
| surgicalLastLife | Two-life cost ends the duel at the SBA check; no search occurs. XMage clears the preexisting Bolt from the losing player's graveyard; Forge clears Surgical from cast/final stack. Both differences are retained. | Terminal containers nonapplicable; raw unequal |
| surgicalPartial | Select hidden copies while leaving two public matching copies. Forge additionally exiles the target and all matching graveyard copies. Oracle instruction and 107.1c permit any number including zero from these zones. | Required Forge correction pending |
| surgicalSelf | Target own graveyard, choose zero; Forge moves both matching copies. Own graveyard is legal; hidden-zone fail-to-find is not the reason zero is legal. 101.1/107.1c. | Required Forge correction pending |
| surgicalSingleZero | Two-object witness: spell and target, zero selected; Forge moves the target anyway. Distinguishes forced primary movement from compulsory same-name secondary movement. | Required Forge correction pending |
| surgicalTargetGone | Full nested-resolution fixture preserved. The retained differences occur in the first legal search and propagate through the second resolution; they do not establish a stale-target legality defect. Full target/search/shuffle diagnostics still checked. | Required Forge correction pending |
| surgicalZero | Two matching graveyard copies, zero selected; catches compulsory secondary same-name exile as well as primary movement. | Required Forge correction pending |
| supplierNewControllerLeylineController | Supplier belongs to Two, controlled by One; Leyline belongs to One. Forge chooses Two for the battlefield departure. One is the affected permanent's controller (616.1). Single compulsory effect does not authorize mislabeling the actor. | Required Forge correction pending |
| supplierNewControllerRip | Same ownership transfer with symmetric Rest in Peace. Independently verifies this is not Leyline's opponent predicate. Forge chooses Two for Supplier; state agrees. | Required Forge correction pending |
| supplierNewControllerOverlap | Both RiP and Leyline are real alternatives. Forge chooses Two for Supplier; Rust/XMage choose One. The Bolt's separate stack-departure choice correctly belongs to Two. Identical exile destinations do not exempt the chooser. | Required Forge correction pending |
| Dauthi chooser (separate) | One eligible void-counter card; native XMage skip succeeds without granting permission, selection grants permission. TargetCardInExile(0,1) makes choosing optional, contrary to the printed imperative and 609.3. Playing later is optional. Frozen Rust rejects Pass; Forge saved ordinary callbacks have min=max=1. No GUI evidence claimed. | Required XMage correction pending |

## Source and original evidence

`audit_r01.py` checks the reference pin bytes through read-only `git show`, then
validates native receipt/input/adapter/JUnit/log/result hashes through the existing
family verifiers. Surgical payment, search visibility, shuffle count and selection
callbacks remain separate checks. Supplier callbacks are checked separately from
identical state projections; the existing engine-specific automatic-callback
shape is preserved. Full fresh checkpoints must equal the sealed historical Rust
recordings, rather than just their final projection.

Pinned rules: `data/rules/MagicCompRules-20261106.txt`, SHA-256
`524f5195a1e5f54bb13c735edf399ac717a4458e2713f398d1a3e6877186b829`.
Pinned source revisions are in `data/reference-engines.json`.

- XMage `PlayerImpl.leave` and `GameImpl.leave` explain post-loss container cleanup;
  saved diagnoses: `artifacts/differential/cantrips-terminal-diagnosis.json` and
  `price-terminal-diagnosis.json`. These do not establish a Rust defect.
- Forge `forge-gui/res/cardsfolder/s/surgical_extraction.txt` first moves the target
  unconditionally, then uses `ChangeZoneAll` for matching graveyard copies.
  Optional hidden selection cannot undo either movement. The saved original
  verifier independently passes **29 originals and seven diagnostics**, preserving
  **three expected red diagnostics**. Passing unrelated originals does not
  override the minimized zero-choice counterexample.
- Forge `GameAction.java` builds `copied`, supplies it as `Affected`, and supplies
  `CardLKI` separately. `ReplacementHandler.run` chooses `Affected.getController()`;
  the new copy defaults to its owner. This explains the callback error, including
  the two-option overlap. It is not an adapter instruction to the wrong actor.
- XMage `DauthiVoidwalker.java` uses `TargetCardInExile(0, 1, filter)`. The separate
  two-case saved native probe binds candidate count, skip, selected count and
  resulting permission. Its source snapshots and receipt are verified, and the
  skip is freshly rejected by the schema-41 frozen Rust runner.

No Rust defect requiring an integrator engine patch was found in these bounded
witnesses. This is not a general correctness claim about the integrated engine.

## Implemented tooling and minimized fixtures

[Audit tool](../../tools/audit_r01.py) writes only to a new directory; existing
paths fail. It performs 15 frozen executions and replays, four reduced executions
and replays, and a separately rejected Dauthi Pass. All 15 original full
trajectories agree with their historical recordings. Native results are retained
saved executions, not newly run engines.

[Reduced fixtures](../../fixtures/r01) remove all eight unused library cards from
each Supplier witness, adjust allocated trigger/replacement identifiers, and keep
the ordinary exchange, mana payment, lethal damage, actual replacement sources
and final assertions. The resulting setups have seven, seven and eight objects.
The overlap check specifically verifies Supplier (not the Bolt) has actor One
and two alternatives. The two-object Surgical zero witness is retained alongside
them. The other original cases remain distinct reproductions; no claim of global
minimality or fresh native equivalence of reduced fixtures is made.

The focused tests exercise fail-closed signature checks, outcome applicability,
mandatory pending status for live defects, inventory separation, and reduced
fixture structure. A successful audit deliberately returns
`acceptance_complete: false`; it must not be used as a discrepancy-clearance seal.

## Pending corrections and build dependency

Two **unapplied, uncompiled** native source patch candidates are in
[tools/r01-patches](../../tools/r01-patches), with exact pinned source hashes:

- `dauthi-mandatory-choice.patch`: XMage Dauthi chooser range from zero-to-one to
  one-to-one. Must run eligible choose/skip plus no-eligible and multiple-eligible
  cases; ensure no-candidate resolution still handles the impossible instruction.
- `supplier-battlefield-decider.patch`: Forge replacement decider uses `CardLKI`
  controller only for a battlefield-origin move; other origins use current
  affected controller. Must run all five original control fixtures and reduced
  three witnesses, then entry/stack-origin/multi-replacement regression cases.
  This is a source-level candidate, not an accepted fix for all replacement layers.

Both pass `git apply --check` against their pinned trees, without applying them.
They are review material for a **ticket-local patched reference copy**, never
permission to modify the shared reference source. Corrected receipts must label
both upstream revision and patch hash; they must not be presented as pristine
upstream original evidence.

Surgical requires a further native card-script correction: replace both the
unconditional target exile and `ExileYard` bulk exile with legal-target/name
capture followed by optional caster-selected same-name movement from the owner's
graveyard, hand and library, then owner shuffle. Merely adding Optional to
ChangeZoneAll, fixing only the first movement, making the spell itself optional,
or replacing actual output with Rust output is insufficient. Keep native
payment/target legality, private selection visibility, self-target ownership,
removed-target handling, shuffle and cleanup checks. The exact API/script design
and adapter callback update remain **unimplemented**; no speculative script is
claimed to fix this.

P02B owns the native BUILD slot. When released, the parent must assign a serial
native validation worker to implement/test Surgical, execute both patch candidates
in fresh ticket-local source copies, attach before/after receipts and run focused
regressions against the newly integrated Rust build. The raw baseline still has
15 unequal scenarios plus Dauthi. Nine live cases and Dauthi remain native-red;
R01's corrections/regressions acceptance criteria remain unchecked. Seven terminal
comparison dispositions are ready for parent review, not shared-seal promotion.

## Validation and artifacts

```sh
python3 tools/audit_r01.py --output /absolute/fresh/r01-directory
python3 -m unittest discover -s tools -p test_r01.py
```

Exact output root in this checkout: `artifacts/r01/`:

- `final/audit.json`, all 19 successful recordings, per-fixture logs, and the
  Dauthi rejection log; `final.log` has the audit summary.
- `tests.log`: six focused Python tests pass; no full-suite claim.
- `surgical-original-verification.json`: retained original/diagnostic counts.
- `first/`, `second/`, `third/`: preserved attempts. First exposed the distinct
  Surgical wrapper/projection format; second caught a too-broad reduced-fixture
  assertion confusing Bolt's actor with Supplier's. Third succeeds. Neither
  error changed historical evidence. Final adds source pin and chooser checks.
- `manifest.json`: final local output/source hashes, generated after validation.

Artifacts are ignored by Git. Preserve this entire directory separately with the
source commit, without overwriting any prior evidence. No Cargo, rustc, Maven,
Qt build, shared source write, native reference rerun, independent review,
subagent, shell worktree, remote PR or main merge occurred. Self-review only.
