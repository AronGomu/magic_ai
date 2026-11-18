# Q02 modal spells

Scope covers Abrade (CARD01), Hydroblast (CARD14) and Pyroblast (CARD24) from
main at `92b6e970538818bf6e2754a7c02d6738079637e2`.
The [receipt](receipt.json) binds the source, toolchains, executable, replay
content, Oracle identities and comparison artifacts.

## Implementation and cases

Abrade's artifact mode in the controlled policy uses the current types in the
public view. Its earlier printed-type lookup caused it to pass when its only
opposing target had gained the artifact type. The regression uses the normal
generalist and engine payment paths with a red Mountain and a colorless
Wasteland. Missing funding, illegal actor, mode, target and allocation are
checked against the complete snapshot, both observations and the random tape.
Changing the other seat's hidden hand leaves the bot's decision and work equal.

Rules casting, targeting, funding, triggers and resolution use their existing
shared paths. Project-original cases check the following.

- Abrade hits a Monk with Cutter attached and two prowess boosts already
  resolved. The Monk survives with three damage at four toughness. In the artifact branch
  Abrade removes Cutter, detaches it and leaves the undamaged Monk with its
  prowess boost.
- Each blast checks the current color of an already committed spell or
  permanent as the fixed-color source stays or leaves in response. The
  targets are a colorless Bauble spell and a Forest. The Rust test fixture
  models the relevant color layer for those targets only. Native XMage uses
  its printed Painter's Servant and actual as-enters color choice.
- Each blast can target its own white Monk or blue-red Otter. The Monk
  survives and the Otter ceases to exist. Pyroblast can target its own red Bolt
  and generate flurry and prowess even though Bolt survives resolution.
- Losing a permanent or spell target leaves the selected mode and target
  committed. Other legal candidates remain untouched. A zone move produces
  a new identity for the card, and token removal leaves no graveyard object.
- Scripted rules cases regenerate byte-identical recordings, with both seats'
  observations checked at every action. An altered recorded mode is rejected.
  The seeded featured development Session probes human modal, target and
  funding queries on actual bot actions, checks rejected/stale input and
  prompt privacy, then verifies the complete export with original human/bot
  attribution.

Printed costs and timing are ordinary instant casting for all three cards.
Separate activated abilities, printed alternate costs and ongoing durations
are inapplicable to their text. Targets use the current zone and object
identity. Other effects can still affect the cast or target.

## Native applicability

A tracked-source search of the pinned Java test trees confirmed Q01's two
Pyroblast matches and found no literal-name original for Abrade or Hydroblast. Their
historical project-original native coverage remains in force. A mechanic-level
applicability sweep is open.

The XMage original `PaintersServantTest#testColorSpellEnds` is directly
applicable to Pyroblast. It tests removal of a color source before Pyroblast
resolves, followed by Green Sun's Zenith resolving. The unmodified original passed on
the pinned XMage revision. The new Bauble branches
compare the same color transition with a simpler spell and both blast colors.
An exact Rust translation of the original Painter choice and Zenith search
remains open. Forge's
`FlatMonteCarloComboTest#sideboardingBringsInAnswersToWhatTheOpponentPlays`
checks Forge's sideboard advisor ranking Ancient Grudge above Pyroblast
against artifacts. It belongs to policy/sideboarding applicability, outside
this modal rules comparison.

## Verification scope

- Eight project-original XMage projections agree exactly with Rust on the
  selected target and printed mode, target color at announcement and before
  resolution, life, target destination and the blast's graveyard placement.
  The native test also checks that the dedicated colored mana source tapped.
- Fresh schema-59 Rust executions of all eleven historical modal inputs match
  the sealed XMage and Forge projections. Historical fixtures, logs and
  receipts retain their original bytes and attribution.
- The authored suite covers 21 rules recordings and three complete featured
  development Session recordings. The scripted Session checks both human
  seats against bot-driven reference matches. The actual human-path witnesses
  were both Abrade modes and the destruction modes of both blasts. The first
  run completed and verified the three replays but failed its coverage
  assertion for a Pyroblast counter in this seed set. Both counter modes have
  separate scripted rules/native evidence. A later shared-target retry failed
  the Abrade policy witness without recompiling its policy dependency. Final
  verification uses a fresh worktree-local Cargo target with the same serial
  BUILD lock. The initial fixture compile error and both retries are retained
  in the logs. The fresh build passed seven authored tests and eleven existing
  card and runner modal tests, plus Clippy with warnings denied. All three
  complete Session exports reproduced byte for byte.

Logs, native JUnit reports, and rules and Session recordings are in the
ignored worktree directory `artifacts/featured-modals-validation`.

## Remaining qualification

- **CARD01** needs native comparisons for Cutter detach and modified toughness,
  source-aware restrictions and type loss during the response window, and
  focused prevention/replacement/regeneration interactions.
- **CARD14** needs a paired native own-target and token matrix, native spell and
  permanent target loss, any-color targeting versus Red Elemental Blast, and
  actual color-matched uncounterable targets and copied spells. A naturally
  played Hydroblast counter mode is still needed in a full Session.
- **CARD24** needs a paired native own-Bolt/flurry/prowess and token matrix,
  native spell and permanent target loss, actual color-matched uncounterable
  targets and copied spells, and disposition of the exact XMage original. A
  naturally played Pyroblast counter mode is still needed in a full Session.
- **All three** still need fresh Forge comparison of the authored cases,
  gain-of-color and broader color/type dependency interactions where applicable,
  source-aware restriction and changed-cost parity, plus independent upstream
  applicability and rules review. Production admission, complete qualified
  featured campaign/worker parity, and actual installed-client acceptance
  remain open. Q02 and whole-card card admission remain closed.

## Reproduction

All compilation uses the common Git serial BUILD lock. The
[focus policy](../TEST_FOCUS_POLICY.md) applies. Test processes are
headless with host display and session endpoints removed. The adapter uses
scripted native priority and mode choices, and Session calls use the headless
Rust API. No graphical surface or desktop input is needed.

From the branch root, set `modal_output` to a fresh absolute directory and
create its `rust` and `xmage` subdirectories. Use the project Maven toolchain
and cache with the pinned XMage checkout. Install
[the test adapter](../../tools/adapters/xmage/MagicAiFeaturedModalColorTest.java)
as a test-only file in `Mage.Tests/src/test/java/org/mage/test/magicai/`.
Remove that file after execution. The checkout's tracked sources should match
the pinned revision before and after the run.

```sh
shared="$(git rev-parse --path-format=absolute --git-common-dir)"
build_lock="$shared/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_TEST_OPT_LEVEL=1 \
MAGIC_AI_FEATURED_MODAL_RECORDINGS="$modal_output/rust" \
  flock -x "$build_lock" cargo test --locked --offline \
  --target-dir "$PWD/target/featured-modal-validation" \
  -p mtg-runner --test featured_modals --test modals
```

Run this command from the XMage checkout with `xm_maven`, `xm_cache` and
`modal_output` set to absolute paths.

```sh
MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true" \
  flock -x "$build_lock" "$xm_maven" -B -ntp -o "-Dmaven.repo.local=$xm_cache" \
  -pl Mage.Tests -am \
  '-Dtest=MagicAiFeaturedModalColorTest,PaintersServantTest#testColorSpellEnds' \
  -Dsurefire.failIfNoSpecifiedTests=false -Djava.awt.headless=true \
  "-Dmagicai.output=$modal_output/xmage" test
```

Compare the JSON objects in each pair of equal-named `*.projection.json`
files. For the historical baseline, validate the original receipts with
`reference_results` from
[the existing comparator](../../tools/compare_damage_scenarios.py). Use
`rules-scenario` and `rules-verify` on the eleven historical files, then
compare `normalize(recording, "modals")` against the sealed results on both
reference engines. Use a fresh output directory for those recordings.
