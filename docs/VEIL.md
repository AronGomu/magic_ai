# VEIL implementation handoff

Status: concrete implementation and validation preparation; executable validation
pending. Base `449a527d` is current accepted main M01/M02/schema42. U02 owns BUILD;
no Cargo, rustc, Maven or Qt compilation/execution was invoked in this lane.
No main merge, remote/PR, release admission, whole-card qualification or new seal.

## Implementation

`veil_family` registers the pinned {G} instant through deterministic families.
The public family accessor also lets host tests register the **same** definition.
Resolution orders conditional draw, M02 player-scoped uncounterability and two
M01 fixed-object grants (separate blue and black hexproof abilities). The latter
three instructions execute whether or not the draw condition holds. No duplicate
targeting or counter primitive is introduced. M01 exact object/current-controller
rules, future-entrant exclusions and cleanup expiry are unchanged; M02 covers
existing/future controlled spells, including copies, with its existing expiry.
Veil can itself be countered before resolution.

`Snapshot::cast_colors_this_turn` is the union of colors observed at each cast,
indexed by **caster**, not the object's later controller. All existing cast paths
already converge on `triggers::spell_cast`; copies created without casting do not.
This sufficient statistic answers the existential predicate; it is not a complete
cast-event log or a replacement for the existing spell counts. It survives counters,
resolution and zone/control changes without retaining object references. It resets
only when cleanup actually advances to the next turn, after any repeat-cleanup
priority. Cleanup expires grants earlier, as before. Both seats see identical
public history; hidden hands/libraries are not exposed. Snapshots/rollback include
history, and resolution evaluates the opponent's history at that moment.

The supported printed-cost/token color model is inherited from M01. Continuous
color changes, indicators/devoid and multiplayer remain outside the supported
engine model, not newly qualified by this card. Recording schema remains 42;
source identity now includes the new family. Default history fields deserialize
empty, but historical recordings still fail the existing source/content identity
checks. No historical recording is migrated or relabeled.

## Prepared validation

- Core: cast-time caster/color retention through counter/control/zone changes,
  public state serialization, own versus opponent condition, actual next-turn
  reset and repeat-cleanup retention with earlier grant expiry.
- Actual card integration: blue, black, multicolor, red, green and colorless
  history; both cast orders; real mana/payment; unconditional grants without a
  draw; failed-payment atomicity; actual Counterspell removing unresolved Veil.
- Ordinary schema-5 fixtures and schema-42 replay tests: actual registered Veil,
  no-draw resolution and responding above Counterspell; deterministic replay,
  draw/uncounterability observations and observation tampering rejection.
- Session for both seats and real headless Worker: dedicated files reuse the
  established M02 host test technique with the actual family, four-copy decks,
  authored draw-land/damage/counter companions and bounded 64-seed discovery.
  Only actual Veil supplies grants; the authored land only draws. Tests require
  protected opposing spell targets, staged queries, stale/invalid submissions,
  inspection neutrality and byte-identical verified exports. The seed search is
  **unexecuted**, so coverage and bot decisions are not claimed passed.
- Forge/XMage adapters cast the printed Veil using native costs/watchers/effects.
  Two authored contracts declare no-draw and blue-Counterspell draw outcomes,
  paid mana, actual stack/candidate/zone/library/life checkpoints. No native grant
  substitution is used. Native execution remains pending.

`run_veil_native.py` reuses M02's pinned-archive, fresh-attempt, headless receipt
runner through optional family/class arguments; old M02 defaults are preserved.
`verify_veil_projections.py` rejects missing engines and deviations from the input
oracle, including identical forgery in all engines. It deliberately returns
`execution_verified: false`: **Rust trace extraction and the full execution/source/
binary/JUnit provenance verifier still need completion** before a substantive
three-engine comparison can be accepted. Do not feed authored expected values as
executed Rust results. The ordinary Rust replay fixtures already have executable
commands below, but they are not a native projection exporter.

## Executed non-native evidence

`artifacts/veil/non-native-02/receipt.json`: four Veil contract tests, three runtime
source-manifest tests and seven M02 tooling regressions passed (14 total), along
with standalone rustfmt and `git diff --check`. The four Veil tests were repeated
after extracting projection checking into its tool; `contracts-extracted.log`
passed. Native CLI help parsed successfully. Formatting is syntax preparation,
not a Rust typecheck. No workspace suite, Rust replay, Session/Worker, native
adapter or graphical acceptance was executed.

`original-revalidation.log` confirms all fifteen historical original passes by
read-only verifier execution against `/home/aron/Projects/Magic_AI`; the verifier
root/default argument were redirected in memory only. No original runner/build
was rerun or evidence rewritten. `pins.json` binds reference sources, frozen C03
record, rules and revalidation output. Earlier `non-native-01` is retained.
An initial investigation lookup incorrectly used `data/coverage/c03/backlog.json`
and failed with FileNotFoundError; the correct `docs/coverage/c03/backlog.json`
was then read. No missing-source result received acceptance credit.

## Original methods and companion closure

`data/references/veil-implementation-dispositions.json` explicitly dispositions all
15 historical methods. The two HexproofPlayerTest Veil originals require exact
Liliana Vess +1 loyalty/discard, Memnite, Forest, choices and scripted turn timing.
`HexproofTest.test_AI_MustTargetOnlyValid_2` additionally needs Liliana's -2 search,
Balduvian Bears, Matter Reshaper, lands and native AI scoring/decision behavior.
These are **deferred companion closures**, not implemented companions or waived
requirements. The other twelve retain M01/M02's per-method obligations. All Rust
original translations/shared-original comparisons remain pending; authored
fixtures receive zero original-method credit. Whole-card qualification remains
open separately from unchanged provisional release membership and C03 status.

## Pending commands after U02 grants BUILD

Use fresh absolute paths and serial commands. All tests obey AGENTS.md and
`docs/TEST_FOCUS_POLICY.md`: no host windows, global input, workspace/focus changes.
Session/Worker tests use engine/transport operations only; native JVMs are headless.
No graphical/manual check should run without a separate empty isolated display.

```sh
env -u DISPLAY -u WAYLAND_DISPLAY cargo test --locked --offline -j 1 -p mtg-core veil
env -u DISPLAY -u WAYLAND_DISPLAY cargo test --locked --offline -j 1 -p mtg-cards --test veil
env -u DISPLAY -u WAYLAND_DISPLAY cargo test --locked --offline -j 1 -p mtg-replay --test veil
mkdir -p /absolute/NEW/session
MAGIC_VEIL_SESSION_ARTIFACTS=/absolute/NEW/session env -u DISPLAY -u WAYLAND_DISPLAY cargo test --locked --offline -j 1 -p mtg-runner --test veil_session
MAGIC_VEIL_LIVE_ARTIFACTS=/absolute/NEW/live env -u DISPLAY -u WAYLAND_DISPLAY cargo test --locked --offline -j 1 -p mtg-desktop --test veil_live
python3 tools/run_veil_native.py prepare /absolute/NEW/native
python3 tools/run_veil_native.py run /absolute/NEW/native --engine xmage --attempt first
python3 tools/run_veil_native.py run /absolute/NEW/native --engine forge --attempt first
cargo test --locked --offline -j 1 -p mtg-core -p mtg-cards -p mtg-policy -p mtg-replay
cargo fmt --all -- --check
cargo clippy --locked --offline -j 1 --workspace --all-targets -- -D warnings
```

Then finish the Rust native projection exporter and provenance checker, compare
all three executed engines, and run the complete headless host/workspace and
read-only-mounted historical Python regressions. Preserve each failure in a
fresh attempt. Test commands can expose uncompiled fixture/API errors; none is
represented as already passing. Parent retains review/acceptance authority.

## Unapplied retrospective proposals

1. Add an explicit comparison-tool preparation/qualification distinction to the
   shared evidence format, so projection equality cannot imply executed provenance.
2. Parameterize shared host fixture plumbing while keeping per-ticket real card
   definitions/coverage assertions independent, reducing copied test harness code.
3. Add a BUILD ownership preflight to native wrappers, with retained denial receipts.

These are proposals only; no orchestration policy, CI or unrelated fixture system
was changed. Preserve ticket-local ignored artifacts before retiring this checkout.
