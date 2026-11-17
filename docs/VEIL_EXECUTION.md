Current status superseded by [the narrow harness adjudication](VEIL_HARNESS_ADJUDICATION.md):
proposed parent acceptance in the pinned supported model. Two exact original
translations retain their credit; the opponent scripted-illegal-announcement
trajectory receives an explicit harness disposition and **zero** exact credit.
The old mismatch and earlier blocked status below remain historical evidence.
BUILD belongs to M03B; this adjudication used no native/Rust rebuild or execution.

---

# VEIL execution report — 2026-11-17

Runtime implementation is present. Whole-card qualification and the ticket remain
**open**: the required opponent-original translation has a retained native helper
announcement-legality discrepancy. No scope waiver, qualification/release
promotion, merge into main, remote or PR is supplied.

The worker merged accepted main `73d32a9a` into its isolated branch at
`66f9b4c589cd9e24230117fc0bc13e0cb920d508`. This incorporates U02's process helper
boundary and M03A's real planeswalker/counter/SBA/payment domain. M03 B/C/D remain
outside this lane. All builds in this execution were serial under VEIL's exclusive
BUILD grant. BUILD is released; no build remains running.

## Runtime and companion implementation

Printed Veil uses its production family registration, resolution-time conditional
draw, cast-time caster/color history, and shared M01/M02 targeting and
uncounterability. History survives countering and zone/controller changes and
resets at the actual next-turn boundary; temporary grants expire during cleanup,
including repeat-cleanup behavior. Authored scenarios do not replace original
translations.

`game/loyalty.rs` adds signed, source-bound loyalty activations using M03's
`pay_loyalty_cost` exactly once. Validation checks actual battlefield planeswalker,
current controller, ordinary priority/sorcery timing, empty stack, named
restrictions, once per exact object per turn, exact legal targets and affordability.
The ability is stacked before the shared SBA runs, so paying final loyalty leaves
a resolving ability. Failure rolls back through the ordinary Game transaction.
Zone changes supply new IDs; use history resets at the true turn boundary.

Unrestricted target-player discard is a real targeted effect, checked through M01
both at announcement and resolution. The target chooses from their full private
hand, including lands. Empty/short hands and illegal/duplicate/foreign choices use
the ordinary resolution/zone paths. Search privately requires an actual card when
the library is nonempty, removes the choice from the shuffled remainder, uses the
existing recorded random tape, then puts the same object on top. Random failure
rolls back the entire choice. Opponents cannot obtain either private prompt.

`veil_original_definitions()` is an explicit bounded companion catalogue, outside
normal production registration/admission. Liliana Vess is a genuine legendary
planeswalker with {3}{B}{B}, starting loyalty5 and real +1/-2 abilities. Index2
(her unimplemented -8) is unavailable. Memnite has actual {0}, 1/1, artifact
creature/Construct characteristics. Matter Reshaper has actual {2}{C}, 3/2/Eldrazi
characteristics; its unused death trigger is not implemented or credited.
Balduvian Bears and basic lands reuse main's definitions. No companion whole-card
qualification or unsupported subtype/ability generality is claimed.

The original fixture constructor starts at the first upkeep, with normal setup,
initial loyalty and recorded randomness. It is initial construction, never a
midgame fixture phase jump. Replay uses explicit scenario `BeginningTurns` under
existing schema5 / recording schema42. Source identities bind the new modules.
Human forms, bot legal choices, Session, and the real U02 process Worker share the
ordinary actions/prompts. Host fixtures use clearly authored mana lands/creatures
to pay Liliana's real cost in full matches; these are not original substitutes.
Printed-Veil host probes use separate complete matches for each human seat,
with an authored sorcery deck for the bot and a blue counter deck for the human.
Colorless sorceries and blue `CounterTriggeredOrColorless` probes ensure the
counter's exact domain excludes green Veil/blue counters. The large authored
damage probe shortens the match after an actual resolution.
This reaches the real protected-spell counter interaction without manufacturing
a Veil grant. Native twelve-case inputs and original methods are unchanged.

## Authored printed-Veil native comparison

Twelve cases retain 84 checkpoints and 204 candidate sets. Both seats exercise
conditional/no draw, cast history after actual countering, unconditional grants,
future spells, later permanent exclusion, current-controller changes, exact
object departure/return, black response, own-only history and actual expiry.

The native receipts are `artifacts/veil/native-exec-01/runs/xmage/sixth/receipt.json`
and `.../forge/first/receipt.json`. Both contain 12 passing, unique, non-skipped
JUnit cases. Earlier failed XMage attempts are preserved. Native adapters execute
real printed Veil and bind the classes actually loaded by the JVM, including its
watcher, condition, draw/grant, target, counter, cleanup and untap components.
The archive, pristine source inventory, adapter, class binaries, input, execution,
JUnit, context and logs are checked fail closed.

The Rust exporter executes production actions/shared primitives and saves raw
snapshots and actual projections before comparing the independent oracle. It
never emits expected input as its trace. Cargo artifact/feature inventory, source,
probe, frozen ELF, execution and logs are required. The checker also derives the
projection from raw snapshots. These receipts are local toolchain/process
integrity evidence, not signed attestations.

Current receipts: `artifacts/veil/final-04/shared-build/receipt.json`,
`.../shared-rust/receipt.json` and `.../shared-comparison/comparison.json`.
All twelve cases match the independent oracle and both native engines. Source,
ELF, Cargo, execution, loaded-class and non-skipped JUnit gates pass. This grants
zero original translation credit.

## Exact original methods and remaining blocker

The original subclass observers call the pinned `super` methods without rewriting
them or scripting native AI as -2. Their source archive retains every original
file unchanged; only the two observer sources are added. All three original
assertion suites pass natively. Observer-only private state is never a player view.
The actual native harness initializes 71 Mountains per seat; this is captured,
not guessed.

- `veilOfSummerControllerCanTargetThemselfTest`: actual Liliana +1 targets its
  controller after Veil, pays loyalty5→6, and really discards Memnite. Eleven
  normalized priority stages match Rust, including source, target, hands,
  graveyards, libraries, loyalty and timing.
- `test_AI_MustTargetOnlyValid_2`: native TestComputerPlayer7/ComputerPlayer7
  actually selects -2, leaves Liliana at3, performs private search and also plays
  Swamp. Twelve normalized stages match. Native land/ability announcement order
  can vary between executions; the input records the order actually observed in
  that receipt and Rust replays those actions. Identical Mountain identities are
  normalized. This credits bounded observed native-choice replay, not equivalence
  of the local policy to native AI scoring.
- `veilOfSummerOpponentCantTargetTest`: native legal-target enumeration excludes
  the protected player, but the original scripted activation helper nevertheless
  stacks +1 targeting that player and pays loyalty5→6; the ability then fails to
  discard. Rust rejects that announcement with `Error::Target` and byte-identical
  before/after state, keeping loyalty5. Matching final hand counts would conceal
  this difference. It receives **zero exact translation credit** and remains a
  required blocker; no validator bypass, direct state transition or equivalent
  fixture is substituted.

The three methods remain required. The other twelve historical methods retain
individual pinned-source applicability/owner/unrelated-slice dispositions in
`data/references/veil-implementation-dispositions.json`; none receives implicit
new translation credit. That file and the earlier preparation contracts are
historical preparation records. Current execution dispositions and receipt hashes
are supplied separately, preserving the old pins and passes.

Current exact-original native receipt is
`artifacts/veil/exact-originals-01/runs/third/receipt.json`; frozen Rust execution
is `artifacts/veil/exact-rust-05/receipt.json`; the final check is
`artifacts/veil/final-04/original-comparison/comparison.json`. The observer records
real native Memnite discard and native AI's selected Mountain, shuffle and top
placement in that order. Two exact translations receive bounded credit; the
third remains blocked. The fifteen-method current ledger is
`data/references/veil-execution-dispositions.json`; old contracts are preserved.

## Validation, failures and focus

Session's both-seat private-choice check passed, including wrong choice/actor,
stale revision, inspection neutrality and byte-identical verified exports.
Eight authored card companion checks include real Veil invalidating an already
stacked +1 and exhausted-random-tape atomic rollback. Core tests cover signed
cost failures, once-per-turn/reset, final-loyalty survival and metadata lifecycle.
The full non-desktop regression ran **666 tests / zero ignored**, in
`artifacts/veil/final-03/workspace/receipt.json`. Self-review then caught a host
witness bug that counted a triggered ability as a protected spell; its old proof
is invalid and is not credited. Only two test source files changed afterward;
`final-04/receipt.json` verifies every other Rust/Cargo source is identical before
reusing the broad regression. Both strict Session tests reran successfully with
real spell witnesses (three for One, two for Two), actual damage resolution after
failed counters, stale/illegal-choice atomicity and byte-identical exports.

`artifacts/veil/final-04/desktop-comparison/comparison.json` validates **18 desktop
tests**, actual both-seat printed-Veil and private Liliana Worker exports, the
real protected-spell witnesses, successful resolution despite counter attempts,
and complete export hashes. Two empty local egui form tests select actual Memnite
and Swamp. Sixteen listed child-only fixture entries are executed by passing U02
supervisor tests, not skipped acceptance coverage. The paired package is
`final-04/package/receipt.json`: four clients/helper binaries and all21 desktop
test executables, frozen with Cargo inventories/source/ELF hashes. Current Clippy
passes all workspace features/targets with warnings denied. There is no manual
GUI/user-session claim.

Forty-one focused Python tooling tests pass in
`artifacts/veil/final-04/tooling/receipt.json`. Historical original verification
reads `/home/aron/Projects/Magic_AI` explicitly and never rewrites it. A failed
initial run against absent checkout-local historical artifacts is preserved.
Synthetic adversarial tests receive no native/original execution credit.

All failures remain under fresh ticket-local paths: Java adapter compilation and
scheduler issues; host deck/config setup and absent policy timing metadata; an
interrupted bounded seed diagnostic; refreshed native AI action-order mismatch;
private test-field access; historical catalogue hash projection; and package
inventory/receipt writer errors. Successful reruns supersede only the corrected
checks; old outputs are not overwritten or relabelled. Frozen helper/client/test
attempts retain their source and Cargo provenance.

No test takes host focus. DISPLAY and WAYLAND_DISPLAY are removed from every
child; JVMs are headless. GUI form/client checks use empty application-local egui
surfaces and local synthetic input; Worker/replay checks use engine transport.
No native desktop window, global input, pointer movement, host focus/workspace
change or manual user-session acceptance is claimed. The governing policy is
`docs/TEST_FOCUS_POLICY.md`.

## Review and unapplied retrospective proposals

Review is self-review under the explicit no-subagents instruction, not an
independent review. The standards/spec pass checks shared primitive reuse,
transactional failure, privacy, exact identity/controller/duration, ordinary
activation/SBA ordering and full provenance inventories. The targeted correctness
and testing audit retains the opponent-original discrepancy as unresolved and
keeps whole-card acceptance open. Parent still owns independent acceptance.

Unapplied proposals: a common executed-provenance schema distinct from projection
equality; shared host-fixture plumbing; a coordinator-owned BUILD preflight token;
and an upstream fix/test for the native scripted activation helper's illegal
announcement bypass. No orchestration/CI or upstream change is applied. Preserve
ignored ticket artifacts before retiring this checkout.


## Receipt index and executable follow-up

[The committed receipt index](veil-execution-receipt.json) binds all final files
by SHA-256, records BUILD released and keeps ticket/qualification false. The final
serial pipeline is `artifacts/veil/final-04/receipt.json`, all12 commands successful;
its original checker intentionally reports the unresolved required method.

Read-only recheck (use a fresh output directory):

```sh
python3 tools/verify_veil_exact_originals.py artifacts/veil/exact-originals-01 artifacts/veil/exact-rust-05 /absolute/FRESH/original-review --attempt third
```

After a new exclusive BUILD grant, a full fresh rerun is executable with:

```sh
python3 tools/run_veil_final.py /absolute/FRESH/full-validation
```

Closing the third original requires resolution of the frozen scripted-helper
legality discrepancy under parent review. Re-running the same pin does not close
it. No target bypass, expected-result substitution, original rewrite or silent
waiver is proposed as acceptance. Frozen old pass hashes remain unchanged; eight
historical catalogue tests exclude the later Veil registration from their old
projections rather than replacing the expected hashes.
