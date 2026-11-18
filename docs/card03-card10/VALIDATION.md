# Q02 — Boomerang Basics and Flow State

CARD03 and CARD10 retain bounded evidence status. This slice starts at local
main `e170cb98`, using the existing spell and decision implementations.
The [receipt](receipt.json) identifies the source, build, Oracle rows, and
comparison inputs.

## Authored comparison scope

The [fixture](../../fixtures/card03-card10/zones.json) scripts ordinary
announcements, payments, priority, and resolutions. The external companion
Notion Thief uses the battlefield draw replacement in Rust. Delver of Secrets
uses a front-face creature fixture for this main phase. The planeswalker and
Siege reuse the existing M03A companion definitions. XMage supplies its
original native abilities in all companion cases.

| Case | Boundaries |
| --- | --- |
| `borrowedDelver` | An actual Drake exchange leaves the caster controlling the other seat's Delver. Boomerang returns Delver to its owner's hand under a new identity and the caster draws. |
| `borrowedDrake` | The caster exchanges their Drake for the other seat's Drake. Boomerang selects the now-controlled opposing copy, returns it to its owner, and draws for the caster. |
| `lostDrake` | The same exchange leaves the other seat controlling the caster's Drake. Boomerang returns Drake to its owner's hand with a fresh identity and the caster's library does not change. |
| `bounceWalker`, `bounceBattle` | The target set includes a planeswalker, Siege, and Class. It excludes Island. The caster draws after bouncing their own walker and keeps the same library after bouncing the opposing Siege. |
| `bounceClass` | A paid level activation and graveyard return precede the bounce. The Class returns to hand, and paid recast starts at level one and creates an Otter. |
| `orderedPutThenDraw` | Flow State has only a previous instant in its graveyard while on the stack and asks for one card. Bottom order is preserved beneath the unseen fourth card. A hostile Notion Thief leaves the put intact, then redirects the actual Boomerang draw after the caster bounces their own Bauble. |
| `shortEnhanced`, `emptyEnhanced`, `enhancedThree` | With a previous instant and sorcery, Flow State keeps one from a one-card library, finishes without a prompt on empty, and asks for exactly two from three. The short and empty libraries cause no draw loss. |

Rust compares both seat orientations against the same role-normalized native
projections. The comparison uses both seats' life, tapped battlefield
objects, hands, graveyards, and full library order at named checkpoints. Stack
depth accompanies each projection. Boomerang records the eligible permanents,
the actual selected target, its controller and owner at announcement, and
freshness on return. Flow State records the actual native callback actor,
ordered candidates, and both endpoints of the mandatory selection count.
The hidden zones in these audit projections are inspector data.

Rust applies wrong actor, target, mana, ID, count, and duplicate partition
tests to the ordinary decisions and checks complete snapshots, both permitted
views, and random tape after rejection. Private prompt perturbations vary
the other seat's hidden hand and library without changing the Generalist's choice or
work. Changing the chooser's library preserves the other seat's view while
changing the chooser's prompt. Rules recordings check both views at every
action, verify after deserialization, reproduce byte for byte, and reject an
altered Keep count or Boomerang target.

## Verification results

- Ten fresh XMage cases passed against the pinned archive and matched
  20 schema-59 Rust rules recordings. The [raw native projections](../../fixtures/card03-card10/xmage)
  include the cast, decision and final boundaries. Both runs verified all
  42,479 archived source files. The initial adapter found two false failures
  from looking up double-faced permanents by their battlefield face ID in
  hand. The successful run follows the physical main-card ID and compares
  the zone generation. The initial Rust fixture lacked a registered Delver
  of Secrets definition. The fixed test uses the scoped companion above.
- The six historical lesson cases each verified on current Rust and matched
  both sealed native projections, including Boomerang target loss and Flow
  State after Channeler surveil. The baseline check validates the original
  receipts and writes the new results to a separate directory.
- A stock-pool, three-game development Session at seed 17 used the human
  response API for each seat in turn, with the Generalist playing the other.
  Seat One submitted two Boomerang casts and four Flow State partitions.
  Seat Two submitted one cast and four partitions. Both permitted views
  checked against the reference at every action. Malformed resolutions,
  wrong seats and stale revisions were rejected atomically. The two exports
  were identical and verified after deserialization.
- Twenty-four card regressions, two private-library tests, nine offscreen
  form tests and nine replay presentation tests passed. The form exercised
  Boomerang's target and Flow State's one- and two-card partitions, including
  bottom order and disabling incomplete submission. Formatting, whitespace
  checks and Clippy with warnings denied on the runner tests passed.

## Retained evidence and remaining gates

The historical six lesson comparisons, M05 draw-watcher/replacement evidence,
[M06's Cutter token bounce](../m06-integration/mirrors/cutter/results/cutterBounceToken.json)
and M06/M09's Class and control evidence retain their recorded pins.
The [private-library slice](../card04-card22/VALIDATION.md)
covers the shared authenticated views and post-cantrip Bauble interference.
It does not supply a Flow State draw-replacement comparison. The lesson
baseline contains Boomerang target loss and Flow State after Channeler surveil.
The Rust card tests cover sorcery timing, empty-library bounce draw loss, and
Flow State's graveyard owner/type matrix.

Literal-name searches of the pinned test trees found no XMage original for
these two cards. Forge's `StormGoldfishTest#goldfish` contains Boomerang in a
decklist. Forge's `FlatMonteCarloVintageMetaTest` uses both names in deck
lists for combo-plan classification and key-card discovery. These locations
provide workload and policy inputs. They do not assert either named spell's
target, choice, or zone effect. The wider mechanic-level applicability review
and relevant original translations stay open.

XMage's `DrawEffectsTest#testNotionThief` is the companion original for
opponent draw redirection during upkeep. It uses Opportunity and four draws.
The new main-phase fixture isolates one draw and one put, leaving the exact
original outside this slice. `ExchangeControlTest#testExchangeAnCopyEffect`
continues from exchange into copying, while
`ExchangeControlTest#testDrakeSacrificedIfNoExchangeHappens` interrupts
the trigger before exchange. Both are upstream control cases. Preserve the
disabled `ExchangeControlTest#testGildedDrakeCopyExchange` disposition.

- **CARD03** still needs paired source-aware targeting restrictions and
  response-time type/control changes, registered zone-change replacement and
  simultaneous/SBA cases where reachable. Existing token cessation,
  timing, and target-loss evidence carries its own scope and still needs review
  at final qualification.
- **CARD10** still needs graveyard type changes beyond the printed-type
  matrix, a library-to-hand replacement or a reviewed nonapplicability
  disposition, and broader fetch/Bauble and response-time graveyard
  interference beyond the existing Channeler sequence. The shared thief
  case exercises draw redirection. Other replacement effects retain their
  existing M05 scope.
- **Both** still need fresh Forge comparisons on the new cases, relevant
  originals or reviewed dispositions, independent rules review, admitted
  featured match and worker/reopen parity, and actual installed-client play
  under the focus policy. Separate activation, printed alternative costs,
  modal branches, and ongoing spell duration are inapplicable to these
  sorceries. Flow State has no target. The ticket checklists, card matrix,
  featured catalog, and Q02 milestone retain their existing qualification
  status.

## Reproduction

Follow the [test focus policy](../TEST_FOCUS_POLICY.md). Shell commands use
the common Git BUILD lock. XMage runs with AWT headless and no display or
desktop session endpoints. Rust rules and Session tests use in-process APIs.
The desktop form tests render in an app-local egui harness and send AccessKit
events within that harness. Rendering and input stay inside the harness.

Use a fresh absolute output directory and supply precreated recording and
Session subdirectories when using the optional exports. Point
`historical_checkout` to the main checkout holding the original lesson artifacts.

```sh
build_lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
tools/card03-card10/run-xmage.sh "$zone_output/xmage"
export MTG_BOUNCE_FLOW_XMAGE="$zone_output/xmage/traces"
export MTG_BOUNCE_FLOW_RECORDINGS="$zone_output/rules"
export MAGIC_SESSION_ARTIFACTS="$zone_output/sessions"
export CARGO_PROFILE_TEST_DEBUG=0
CARGO_PROFILE_TEST_OPT_LEVEL=1 flock -x "$build_lock" cargo test --locked --offline -j 2 \
  -p mtg-runner --test bounce_and_flow --test private_library
CARGO_PROFILE_TEST_OPT_LEVEL=1 flock -x "$build_lock" cargo test --locked --offline -j 2 \
  -p mtg-runner --test session featured_bounce_and_flow_choices_round_trip_for_each_human_seat \
  -- --exact --nocapture
CARGO_PROFILE_TEST_DEBUG=0 flock -x "$build_lock" cargo test --locked --offline -j 2 \
  -p mtg-cards --test boomerang_basics --test flow_state --test control --test talent
CARGO_PROFILE_TEST_DEBUG=0 flock -x "$build_lock" cargo test --locked --offline -j 2 \
  -p mtg-desktop --features gui-tests --test decision_forms --test replay -- --test-threads=1
CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_DEV_OPT_LEVEL=1 flock -x "$build_lock" cargo build --locked --offline -j 2 -p mtg-runner
flock -x "$build_lock" python3 tools/card03-card10/check-lesson-baseline.py \
  target/debug/mtg-runner "$zone_output/lesson-baseline" --evidence-root "$historical_checkout"
```
