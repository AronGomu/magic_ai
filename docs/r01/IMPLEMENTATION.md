# R01 completed bounded corrections — native handoff

R01's bounded implementation and acceptance checks are complete, pending parent
review. This supersedes the earlier partial [REPORT.md](REPORT.md). It does not
promote a shared seal, reduce card/deck acceptance, certify whole cards, or claim
that pristine upstream engines were fixed. The corrected reference copies retain
explicit upstream revision **and** patch identities.

The inventory is exactly **15 scenarios: seven terminal-container cases and eight
live defects (five Surgical, three Supplier)**, plus the separate Dauthi chooser.
The earlier prose saying nine live scenarios plus Dauthi was a counting error;
the per-case inventory itself always contained the correct 15 distinct rows.
The old audit's pending count of nine now explicitly means eight scenario fixes
plus the separate chooser. Historical outputs and failed attempts are retained.

## Corrections and independent regression results

| Defect/cases | Concrete correction | Native before/after proof |
| --- | --- | --- |
| Surgical Partial, Self, SingleZero, TargetGone, Zero | Replace compulsory target movement and graveyard bulk exile with StoreSVar (legal target/name remembering and bounded selection count), then native optional ChangeZone over Graveyard/Hand/Library, caster chooser, TargetedOwner, and owner shuffle. No generic engine implementation changed. | Five distinct state mismatches become exact to fresh integrated Rust. All nine original Surgical scenarios retained, plus graveyard-only partial selection and multiple copies in each hidden zone. Search candidate zones, duplicate names, actor, optionality, private reveals, selected zones, shuffle, targets, payment and full state checked. LastLife retains only its original terminal-container differences. |
| Supplier LeylineController, RiP, Overlap | ReplacementHandler uses CardLKI controller for battlefield-origin Moved events, keeping the prior affected-object controller for stack/other origins. | All five original control cases and three reduced cases pass exact state and actor diagnostics. In the overlap, Bolt's stack-origin replacement still belongs to Two; Supplier's battlefield departure changes from Two to One. All alternatives are real. |
| Separate Dauthi chooser | TargetCardInExile minimum changes from zero to one. | Native upstream/patched zero-, one-, and two-eligible cases; skip with one/two eligible cards rejected only by patched native TestPlayer. Zero candidates resolves without permission, successful selection grants only the chosen card permission and leaves the other card/counters intact. An opponent-owned non-void card is excluded. Three ordinary Dauthi fixtures also match fresh Rust in each patched engine, with corrected range diagnostics. |

All seven terminal cases remain individually checked by the complete selected
comparison and exact saved difference values: Force last-life; Brainstorm one
and short; Ponder empty; Price caster-loss and draw; Surgical last-life. The
adjudicator **recomputes** full native differences instead of trusting its caller's
signature. Cast/payment/choice/pre-loss fields available in the projection and
outcomes cannot change unnoticed. A new, missing or altered discrepancy fails.
The complete new Rust trajectories are recorded/replayed under the new identity;
no historical recording was verified as if it belonged to that new engine.
Rule 104.1 ends a duel immediately; 800.4 multiplayer departure cleanup does not
require post-duel container equality. No live behavioral exemption is claimed.

The corrected Surgical script uses a count of all cards in the three zones as a
finite upper bound, not a demand to select that many. Forge's native selection
API remains optional at each selection and supports both its ordinary multi-
selection path and the adapter's AI-controller single-selection path. Matching
name/owner filters limit candidates. Actual cancellation, movement, replacement,
private reveal, shuffle and spell resolution stay in the native engine. The
script preserves Oracle text, mana cost, legal graveyard targeting and native
fizzle handling. The adapter does not patch zones or invent a result.

## Source and executable identities

- Implementation branch started at `094304f7`; no engine/catalogue or P03/S02
  shared paths were edited and no rebase/reset was performed.
- XMage upstream `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`.
- Forge upstream `75a77f431f84c32dda05c43a44980acbaef872f0`.
- Exact patch identities, pinned source SHA-256 and resulting source SHA-256 are
  in `artifacts/r01-native/first/preparation.json`. Patches are tracked in
  [tools/r01-patches](../../tools/r01-patches). Every receipt labels its variant;
  pristine upstream and patched results are never substituted for one another.
- Integrated main HEAD at build: `3082279714d4ca680d218b3261cb2ead2d587a72`.
  All Rust/Cargo source fingerprints and HEAD were equal before/after the build.
  New runner SHA-256:
  `28c227b954da3272d6cc6ad336174b30f92caa528a512050535ead4b202f6308`.
  Engine source identity:
  `b36af26ee8c4e5a74ff87023a1b1f24b789b669e20741f7e54f234d0ec2434bc`;
  content identity:
  `c41a79d689af229b521e21555cb23c16ae1d8c1fc7f57c91639282fd791a02f3`.
  The executable was built from main with an absolute ticket-local target and
  frozen in `artifacts/r01-integrated/first/mtg-runner`, alongside its receipt.
  The vanished worker's runner and main's historical target were not relabeled.

Source snapshots come from read-only `git archive` of pinned revisions. Their
complete source inventories are checked before/after native execution. Maven
used a ticket-local **copy** of the cache. Shared historical `.tmp` and artifacts
were only read. Native builds were strictly serial; the integrated Cargo build
ran after Java builds finished. A second serial Java phase ran the ordinary
Dauthi regressions after Cargo finished. No subagents or shell worktrees.

XMage's first receipts report `source_unchanged_after: false` because the initial
inventory counted its newly generated H2 databases and test logs as source
additions. Independent final validation verifies **every prepared source byte**
and permits only the exact four known runtime outputs; no source changed or
was removed. The original false receipts remain untouched. Later wrapper checks
use that bounded distinction and record generated runtime files separately.

## Evidence and validation

All paths below are relative to this isolated checkout; preserve these ignored
artifact directories separately with the commits. Do not overwrite prior stores.

- `artifacts/r01-native/first/`: full upstream/patched source snapshots and
  archives, copied Maven cache, input manifests, native logs/JUnit/results/receipts.
  Selected Surgical attempts are `runs/surgical/{upstream,patched}/second/`;
  Supplier, overlap and chooser use `first/` for both variants.
- `artifacts/r01-native/standard/`: fresh source copies and ordinary Dauthi
  native receipts, `runs/dauthi-{forge,xmage}/patched/first/`.
- `artifacts/r01-integrated/first/`: source fingerprints, HEAD, Cargo log,
  fresh build receipt, frozen executable, identity probe and isolated target.
- `artifacts/r01-recordings/final/`: **30** fresh successful integrated recordings
  with individual replay verification logs, input/output hashes and commands;
  separate mandatory Dauthi Pass rejection log. Includes the two Rust zero-/two-
  candidate witnesses. Native two-candidate boundary uses Balduvian/Grizzly Bears;
  Rust uses two Balduvian Bears; no exact shared projection is claimed for these
  differently attributed boundary setups. The three ordinary shared Dauthi
  fixtures do have exact native/Rust comparisons.
- `artifacts/r01-historical-recheck/first/audit.json`: all original native receipt
  chains/source pins rechecked and 15 historical frozen trajectories reproduced.
  Its `acceptance_complete: false` describes the **uncorrected historical audit**;
  the new corrected-reference validation is separate.
- `artifacts/r01-validation/accepted/validation.json`: final fail-closed comparison,
  all 15 raw signatures retained separately, explicit terminal agreement
  predicates, corrected states/callbacks, source/patch/adapter identities and
  native/input/evidence hashes. `acceptance_complete: true` is bounded to R01.
- `artifacts/r01-native-tests.log`: 11 focused Python regressions pass. Mutations
  include forged full-agreement signatures, wrong chooser/outcome, missing or
  extra callbacks, wrong optionality/private reveals/shuffle, and indistinguishable
  names chosen from the wrong zone. No full Python-suite claim.
- `artifacts/r01-final-manifest.json`: final source and evidence hashes.

The selected final native runs contain **54 passing cases**: 22 paired Surgical,
12 paired Supplier, four paired overlap, ten paired chooser boundaries, and six
ordinary Dauthi cases across both corrected engines. First Surgical attempts
(additional 22 passes) are preserved but superseded after fixing a Rust fixture's
shuffle tape. The first reduced-graveyard Rust attempt exhausted that tape;
`artifacts/r01-static-choices*/` and the failure receipt preserve it. No effect
code was changed to bypass the failure. Additional first/second validation outputs
remain retained; only the accepted report is the handoff gate.

## Reproduction and exact commands

Preparation and native run tooling fail on existing output paths. Use a fresh
absolute base instead of the recorded example paths when reproducing. Inspect
`context.json` for each expanded Maven argv/cwd; it contains no shell expansion.

```sh
python3 tools/prepare_r01_native.py prepare /absolute/fresh/native
# Run sequentially, never concurrently:
python3 tools/prepare_r01_native.py run-one /absolute/fresh/native surgical upstream second --input-dir "$PWD/fixtures/r01-native/surgical"
python3 tools/prepare_r01_native.py run-one /absolute/fresh/native surgical patched second --input-dir "$PWD/fixtures/r01-native/surgical"
python3 tools/prepare_r01_native.py run-one /absolute/fresh/native supplier upstream first
python3 tools/prepare_r01_native.py run-one /absolute/fresh/native supplier patched first
python3 tools/prepare_r01_native.py run-one /absolute/fresh/native supplier-overlap upstream first
python3 tools/prepare_r01_native.py run-one /absolute/fresh/native supplier-overlap patched first
python3 tools/prepare_r01_native.py run-one /absolute/fresh/native dauthi upstream first
python3 tools/prepare_r01_native.py run-one /absolute/fresh/native dauthi patched first
python3 tools/build_r01_integrated.py /absolute/fresh/integrated
python3 tools/prepare_r01_native.py extend-standard /absolute/fresh/native /absolute/fresh/standard
python3 tools/prepare_r01_native.py run-one /absolute/fresh/standard dauthi-forge patched first
python3 tools/prepare_r01_native.py run-one /absolute/fresh/standard dauthi-xmage patched first
python3 tools/verify_r01_native.py record /absolute/fresh/integrated/mtg-runner /absolute/fresh/recordings
python3 tools/audit_r01.py --output /absolute/fresh/historical-audit
python3 tools/verify_r01_native.py validate /absolute/fresh/native /absolute/fresh/recordings /absolute/fresh/validation --standard /absolute/fresh/standard --historical-audit /absolute/fresh/historical-audit/audit.json
python3 -m unittest discover -s tools -p 'test_r01*.py'
```

No native command remains pending for this bounded R01 slice. Parent integration
and review remain pending. The patches fix only the ticket-local reference forks;
upstream submission, shared evidence promotion, whole-card/deck qualification and
native GUI coverage are outside this handoff. No main merge or remote PR.
