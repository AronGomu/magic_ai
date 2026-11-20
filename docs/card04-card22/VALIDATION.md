# Brainstorm and Ponder qualification slice

CARD04 and CARD22 remain at bounded evidence. Both spells use their existing
cantrip registrations, cost, timing, resolution, and private library decisions.
Targeting, activation, alternate modes, and continuous duration are
nonapplicable to these spell definitions.

## Build and input pins

- Local main baseline `0d276b0c81fcdff28bd49af31a8f962bfa683bf4` includes
  Q02 readiness `0145631f`. The tested baseline `crates` tree was
  `b9d242de0ef2f1ead9a709e5b4316b3036de7384`. Implementation commit
  `377756247d9d80ae034d6ab80720efe4f55124ac` adds tests and fixture data.
- Rust 1.99.1, offline and locked. Rules recording schema 59,
  engine source `1dd2ca7fecd8a3da3b2c2aece072512659f1c5f87a7b792852e8f15e0b9d92b9`,
  definition content `524f2fd79c3dfb23fd2a4d1379b58694015f4b1e3f29e17b390607e63cdeda99`,
  match source `de2f9e1a7eb151b0cc7060924dee394a422f8bba2f21895c10b46e1e0121aef0`.
  `Cargo.lock` SHA-256 is `bf03abd458cbb0aa783a0857e77c0fa8edf2fe994c63efbe60485f850a56a82f`.
- The pinned rules snapshot SHA-256 is
  `524f5195a1e5f54bb13c735edf399ac717a4458e2713f398d1a3e6877186b829`.
  The pinned Oracle snapshot SHA-256 is
  `1fa0d3e98e6b43c6de68c05cbc440a95a64b0ea7b36373b167c8793a97f85c00`.
  Brainstorm is `36cd2364-d113-47d1-b2c4-b088d9eb88dd`.
  Ponder is `02090581-61aa-4348-ad57-451be8ee91c2`. The frozen definition
  bindings remain in the [CARD04 ticket](../../tickets/parallel-implementation/card04-qualify-brainstorm-for-the-featured-izzet-matchup.md)
  and [CARD22 ticket](../../tickets/parallel-implementation/card22-qualify-ponder-for-the-featured-izzet-matchup.md).
- [Featured fixture](../../fixtures/matches/featured-izzet-mirror.json)
  SHA-256 `ebd89fe57b7a2181aa68626935cdaed3545c78928281492382c2c85a86820690`.
  The Session test overrides seed to 7 and retains the full pools and stock plans.
  [Authored native input](../../fixtures/card04-card22/bauble-after-cantrips.json)
  SHA-256 `c2b291e12b31f2b691f4764b7c9604ced2d70e16d05e344aca6a1aa1bb7edcc5`.
  [XMage adapter](../../tools/card04-card22/MagicAiPrivateLibraryTest.java)
  SHA-256 `0b09044d469cbba26072588a1ce0dddfccffe26cf3ef8221608c0757f3a71492`.

| Rust test executable | SHA-256 |
| --- | --- |
| Session | `e85392c62089f8c7de0ae130f404704b8bb62f0fa35a56385472c6904ef73284` |
| Private library | `3d1005d5ec8931135ea18dd428a39f159b712ab584171eba41b1ca2d2763e466` |
| Desktop forms | `32e679806a5a86f0a66a56183110d8adadd64a5585aaeb9fc8dfab812e5e67bc` |
| Replay | `d806d3c1e985e20bdef811bf01804c1ec3e24adc742885fc9c106d5af22e3800` |

## Ordinary play, decisions and replay

The seeded development match reached three games with starters One, One, and
Two. Seat Two won 2–1. Each human seat submitted the actual typed responses
through public Session APIs while the other seat ran the normal Generalist.
Both permitted views matched the seeded replay at each decision. Only the
actor received the current prompt. The inspected runs rejected wrong actors,
stale revisions, priority passes during resolution, incorrect choice kinds,
wrong counts, and invalid IDs. All four Session exports had the same SHA-256,
`900208151e81902ff1bcd943d245c7cfd5708543511d6c58745a73e9cf1fc1ae`,
including their complete recorded random outcomes. The match replay verified
after deserialization.

| Human seat | Brainstorm put-back | Ponder order | Ponder keep | Bauble look |
| --- | ---: | ---: | ---: | ---: |
| One | 5 | 4 | 4 | 4 |
| Two | 2 | 2 | 2 | 3 |

The two authored Rust branches ran from both seat orientations. Perturbing
the other seat's hidden hand and library preserved the decision actor's view,
prompt, Generalist choice, and remaining work budget at all four private
boundaries. Perturbing the caster's old hand and drawn cards left the opponent's
permitted view equal through the last checkpoint. Same-length duplicates and
an actual opponent hand ID were rejected without state or tape changes. A
shuffle with a truncated tape failed after two swaps and preserved the pending
choice, state and tape. Changing the recorded private order prompt failed
strict replay verification.

A Rust-only optional draw replacement fixture exercised Brainstorm's three
individual draw instructions, including a substituted draw on an exhausted
library followed by the mandatory put-back. Ponder shuffled and then
offered replacement of its mandatory draw, exiling the post-shuffle top with
the rest of the library preserved. The existing cantrip suites also checked
off-turn Brainstorm, countered Brainstorm, Ponder sorcery timing, short and empty
libraries, and completion of put-backs before draw-loss SBAs.

The desktop tests rendered the normal form in an offscreen egui harness and
sent AccessKit events within that harness. Brainstorm required the correct
number of selections and submitted top-first order. Ponder submitted the
reordered list and both explicit shuffle outcomes. The replay presentation
hid the prompt and previous/next raw decision payload from the other seat and
kept serialized ordinary frames stable with inspection enabled. There was no
display socket, host workspace, native window, or global input.

## Native comparison

XMage `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8` was extracted via
`git archive` into a dedicated artifact directory with a separate offline
Maven cache. Archive SHA-256 was
`f0b5b20347efafac1d92ead3274e32fd0d72c0d12f4b4675f5a103887379e53d`.
The post-run content check compared all 42,479 archived regular files with
zero changed paths. Apache Maven 3.9.11 and OpenJDK 27 ran with
`-Djava.awt.headless=true`. The adapter adds test setup, choices, and
observations. The native implementations performed the spells, activated
ability, and shuffle. The fixed swap tape binds equivalent bounded shuffle
outcomes across engines. Cross-engine seed equivalence is outside this check.

- [Keep](../../fixtures/card04-card22/xmage/keep.json) matched all six
  named Rust entries. Brainstorm drew into a five-card hand and put an old
  Daze above a drawn Unholy Heat. Ponder saw that order, moved Volcanic Island
  to the top and drew it. Bauble looked at Daze.
- [Shuffle](../../fixtures/card04-card22/xmage/shuffle.json) matched all
  seven entries, including post-shuffle order before the draw. Ponder drew
  Daze. Bauble looked at Unholy Heat.
- Both comparisons include the actual decision callbacks, hand candidates,
  ordered library, and graveyard at the named boundaries. Rust verifies Bauble's
  pending delayed draw. XMage delayed draw firing and timing were outside this
  authored comparison.
- Unmodified XMage originals `MiracleTest#testMiracleWillWorkFromHand`
  (Brainstorm causes a draw that triggers miracle) and
  `GiftTest#testLongRiversPull` (gifted counter counters Ponder) each passed
  natively. They still need Rust translations or reviewed dispositions.
- JUnit totals were four tests, zero failures, zero errors and zero skips.
  The Maven execution log SHA-256 is
  `63992a2881a586bc8942a070cdfdbf2d7751b3b53fa88fcff52bef15abffc6d2`.
  Raw reports, native traces, Rust traces, the initial Rust test failure
  (missing end assertion in the authoring harness), and Session exports are
  in the ignored worktree directory `artifacts/card04-card22-63snAg`.

The historical [R01 disposition](../r01/REPORT.md) remains in force.
`brainstormOne` and `brainstormShort` complete their ordered put-back
before terminal loss. XMage then clears the losing seat's library and graveyard.
In `ponderEmpty` the terminal graveyard differs. The historical comparison and
terminal diagnosis remain byte-preserved at SHA-256
`707d429252fca6c13a08bac55263d09e5ac9026b1fe749b3770c42c20d451f19` and
`d4b34a9f04cb6a22a7509201b0aba8e1813d8027d4c4b5c8335de055a15877e5`.

## Outstanding gates at the initial checkpoint

Later evidence is recorded in the [short-library continuations](CONTINUATIONS.md),
the [Flooded Strand comparisons](FETCH_INTERFERENCE.md), and the
[joined Bauble comparison](#joined-brainstorm-ponder-and-bauble-through-upkeep).

- **CARD04** still needs fresh native short/empty and replacement
  continuation, a reviewed Miracle translation or disposition, and a
  controlled featured fetch/Bauble intervention before or around resolution.
  The optional replacement witness is Rust-only and the authored native Bauble
  resolves after both cantrips.
- **CARD22** still needs fresh native short/empty and replacement
  continuations, the Gift original's Rust translation or a reviewed
  disposition, a controlled fetch interference case, and an accepted shuffle
  through a complete seeded Session. The accepted shuffle here uses the
  rules replay and app-local form.
- **Both** still need applicability decisions for the other literal-name
  original candidates in Q01, fresh Forge evidence for the new interaction,
  production-admitted featured Session and worker/reopen evidence, actual
  human client acceptance under the focus policy, and independent review.
  The historical seals, ticket checklists, card matrix, and admission stay
  at their existing checkpoints.

## Final verification

- The focused featured Session test passed. Both private-library tests passed
  against the tracked traces and the fresh XMage output.
- Seventeen existing Rust cantrip, shared-decision and M05 tests passed.
  Eight app-local form tests and nine replay tests passed.
- Workspace check, formatting, whitespace, 18 Q01/C03 audit tests and C03
  generated-file verification passed.
- The common Git `magic-ai-serial-build.lock` was acquired before each
  test or build batch. A concurrent nonblocking probe returned 1 while held.
  The final post-release reacquisition probe returned 0.

## Reproduction

Use the common Git lock for all compilation and tests. Use fresh absolute
artifact paths. Set `MTG_PRIVATE_LIBRARY_XMAGE` to a fresh XMage result
directory to compare it directly as well as verifying the tracked projections.
Set `MAGIC_SESSION_ARTIFACTS` to a fresh absolute directory to retain Session
exports.

```sh
build_lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XDG_RUNTIME_DIR
flock "$build_lock" cargo test --locked --offline -j 1 -p mtg-runner --test private_library
flock "$build_lock" cargo test --locked --offline -j 1 -p mtg-runner --test session \
  featured_private_library_choices_round_trip_for_each_human_seat -- --exact --nocapture
flock "$build_lock" cargo test --locked --offline -j 1 -p mtg-desktop --features gui-tests \
  --test decision_forms --test replay -- --test-threads=1
```

For a native rerun, extract the pinned commit into a fresh directory, copy only
the adapter to `Mage.Tests/src/test/java/org/mage/test/magicai/`, and use a
separate copy of the offline Maven cache. Run the following from that extraction.
Here `xm_` variables point to absolute tool and evidence paths, and
`build_lock` is the absolute common Git lock resolved above.

```sh
flock "$build_lock" "$xm_maven" -B -ntp -o "-Dmaven.repo.local=$xm_cache" -pl Mage.Tests -am \
  '-Dtest=MagicAiPrivateLibraryTest,MiracleTest#testMiracleWillWorkFromHand,GiftTest#testLongRiversPull' \
  -Dsurefire.failIfNoSpecifiedTests=false -Djava.awt.headless=true \
  "-Dmagicai.privateLibrary.input=$xm_fixture" "-Dmagicai.privateLibrary.output=$xm_output" test
```

## Joined Brainstorm, Ponder and Bauble through upkeep

The [existing setup](../../fixtures/card04-card22/bauble-after-cantrips.json)
now runs through the start of turn two and resolution of the delayed draw.
It starts with an untapped Bauble and two Islands in play. Brainstorm puts
an old Daze above a drawn Unholy Heat. Ponder orders Volcanic Island first,
then keeps or accepts the fixture's three bounded shuffle swaps. The caster
activates Bauble targeting their own library.

| Ponder choice | Ponder draws | Bauble looks at | Bauble draws in the opponent's upkeep |
| --- | --- | --- | --- |
| Keep | Volcanic Island | Daze | Daze |
| Shuffle | Daze | Unholy Heat | Unholy Heat |

Fresh pinned Forge and XMage runs matched the six earlier keep entries and
seven earlier shuffle entries. Each branch adds five compared checkpoints:
activation after the sacrifice, completed look, caster's end step, next
upkeep with the trigger on the stack, and resolution in that same upkeep.
All 23 named entries agree with both Rust seat orientations. The native
traces label the caster One and the opponent Two. Rust uses those role
labels in the comparison and preserves the physical seats in its four
rules recordings. [Original XMage projections](../../fixtures/card04-card22/xmage).
[Upkeep projections](../../fixtures/card04-card22/bauble-upkeep.json).

The new checkpoints include both hands, ordered libraries, graveyards,
battlefields with tapped state, life, turn, active seat, phase and stack.
Bauble is in the graveyard while its activated look is on the stack. The
look changes no cards in either player's zones. In XMage and Rust one draw
is scheduled after the look and remains pending through the caster's end
step. At the opponent's first upkeep, all three engines show a single
untargeted trigger controlled by the caster. The caster draws one card while
the opponent's hand and library stay the same. This compares the upkeep
trigger before the ordinary draw step under rules 503.1a and 603.7a–e.
[Pinned rules](../../data/rules/MagicCompRules-20261106.txt).

XMage samples the native priority loop using the observer pattern from the
[Channeler and Bauble harness](../../tools/card08-card18/MagicAiChannelerBaubleTest.java).
Forge supplies native controller choices, then uses native phase hooks to
advance to the upkeep and resolves the actual stack entry. The Forge phase
helper skips priority passes. Rust executes the turn decisions and priority
passes, checks both permitted observations against the replay at each action,
and verifies all four recordings after JSON round-trip and with `rules-verify`.
Both native look adapters reject a callback to the opponent. Rust also
perturbs hidden information in each seat and exercises rejected responses.
Each repeat Rust trace and recording is byte-identical to its first run.

The [upkeep receipt](bauble-upkeep-receipt.json) records the source pins,
tests, and location of the native traces, Rust recordings, test reports,
raw byte diffs and JSON diffs. The JSON diffs are empty. The raw diffs retain
formatting and key-order differences. The earlier fixture and projections,
R01 raw comparison and terminal diagnosis, and separate Flooded Strand and
Channeler receipts retain their evidence. The original XMage adapter source
is available at `377756247d9d80ae034d6ab80720efe4f55124ac`.

### Remaining requirements at this checkpoint

- **CARD04 and CARD22.** Review applicability and Rust translation of the
  pinned Miracle and Gift originals named above and the other Q01 candidates.
  The existing [replacement continuations](CONTINUATIONS.md) use the
  authored Blind Archive source. Applicable registered replacement and draw
  observer interactions still require evidence. The
  [Flooded Strand comparison](FETCH_INTERFERENCE.md) supplies before- and
  after-resolution fetch evidence. The joined Bauble case covers a
  post-resolution self-look. The complete seed-7 acceptance of Ponder's
  shuffle is development Session evidence.
- **CARD18.** Compare changed target legality and player protection, changed
  control, animation and tap readiness, applicable sacrifice and draw
  replacements and draw observers, terminal empty draws, and simultaneous
  delayed draws. Native extra and skipped turn or upkeep comparisons remain
  open. The zero-cost cast, opponent and empty looks, and countered ability
  cases retain their separate [Q01](../coverage/q01/CARDS.md#card18--mishras-bauble)
  and [Channeler](../card08-card18/VALIDATION.md) evidence. The joined cantrip
  runs cover the ordinary unopposed upkeep. The Channeler, Bauble and Consign
  branches still need their own fresh Forge comparison. Review CARD18's
  literal-name Forge candidates in Q01 for applicability.
- **All three cards.** Complete independent rules and legal-choice review,
  actual human acceptance in the installed client under the
  [focus policy](../TEST_FOCUS_POLICY.md), and evidence-backed production
  admission of the exact featured 60+15 pools. Verify qualified games and
  matches across both starting seats and sideboard plans, catalog-gated
  export and reopen, worker parity, and interrupted and resumed campaign
  parity. The three cards remain at bounded evidence and Q02 M3 is pending.

### Reproduce the joined comparison

Run from the repository root with pinned reference clones and the offline
Maven cache in the common checkout's `.tmp`. The native driver uses fresh
archives and a separate Maven cache and JVM home for each engine. All builds
use the Git common `magic-ai-serial-build.lock`. The JVMs run in AWT headless
mode. No display, host workspace, window or desktop input is used.

```sh
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/card04-card22-bauble-upkeep-XXXXXX")
tools/card04-card22/run-bauble-upkeep.sh "$run/native" forge xmage
mkdir "$run/cargo-home" "$run/rust"
cp -a --reflink=auto "${CARGO_HOME:-$HOME/.cargo}/registry" "$run/cargo-home/"
build_lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_HOME="$run/cargo-home" CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
export MTG_PRIVATE_LIBRARY_UPKEEP="$run/rust"
flock "$build_lock" cargo test --locked --offline -j 1 -p mtg-runner \
  --test private_library --test cantrip_fetch --test cantrips --test channeler_bauble --test m08_turn_schedule
flock "$build_lock" cargo test --locked --offline -j 1 -p mtg-cards --test bauble --test cantrips
flock "$build_lock" cargo build --locked --offline -j 1 -p mtg-runner
for replay in "$run"/rust/*.rules.json; do
  "$run/target/debug/mtg-runner" rules-verify "$replay"
done
python3 tools/card04-card22/compare-bauble-upkeep.py "$run/native" "$run/rust" "$run/comparison"
tools/card08-card18/run-xmage.sh "$run/channeler-bauble-xmage"
```
