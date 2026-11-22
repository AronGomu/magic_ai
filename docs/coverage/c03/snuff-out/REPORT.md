# Snuff Out validation

Snuff Out is a black instant with printed cost `{3}{B}` and mana value 4.
The caster may pay four life as the alternative base cost if they control
a land with the current Swamp subtype. Tapped lands and nonbasic lands
qualify. The ordinary cast path locks that choice before mana abilities,
applies any mana taxes, and checks that the caster can pay the life when
collecting payment. The spell still has its printed mana value on the stack.
[Frozen card owner](../../../../tickets/parallel-implementation/selected/card-324824cb-f938-401c-b9b5-d8908b431ef0.md) ·
[Definition](../../../../crates/mtg-cards/src/spells_tokens_family.rs) ·
[Shared casting and payment](../../../../crates/mtg-core/src/game/casting.rs)

The same target predicate runs at announcement and resolution. A battlefield
creature with black among its current colors is ineligible, including
multicolored black creatures. The caster can target their own creature.
Destruction bypasses regeneration shields and uses the shared handling for
indestructible and graveyard replacement. The frozen identity has one face,
two spell clauses, and no modes, printed keywords, deck-limit exception,
generated objects, library instructions or multi-object destruction.
[Frozen Oracle and rules audit](identity-a01.json) ·
[Targeting](../../../../crates/mtg-core/src/game.rs) ·
[Destruction](../../../../crates/mtg-core/src/game/destruction.rs)

## Paired scenarios

All 52 comparisons matched Rust across 13 windows, two caster seats, and
the two pinned engines. The authored projections observe candidate sets
before and after any setup spell, the chosen cast and its payment, the state
after a response, and final life, zones and target identity.
Forge and XMage use their complete card definitions. The Rust Session
uses opt-in Thalia and bounded fixtures for the color-change instants,
Mending Touch, Angel of Jubilation and Putrid Leech.
[Scenario inputs](../../../../fixtures/snuff-out/windows.json) ·
[Session tests](../../../../crates/mtg-runner/src/session/snuff_out_tests.rs) ·
[Native comparison](comparison.json)

| Window | Result |
| --- | --- |
| Printed cost | With both costs offered, spend one black and three green and destroy the caster's Grizzly Bears. A mono-black creature is excluded and a colorless creature is eligible. |
| Off-turn with a tapped dual | Underground Sea qualifies and the caster spends four life on the opponent's turn. |
| No controlled Swamp | An opposing Swamp and the caster's Swamp card in the graveyard give no alternative. |
| Current land type | Blood Moon removes Underground Sea's Swamp subtype, so the alternative is absent. |
| Life gates | Three life and Angel of Jubilation each prevent the alternative. |
| Color changes | Moonlace makes Child of Night eligible. Putrid Leech stays ineligible. Deathlace makes the announced Bears ineligible at resolution. |
| Missing target | Swords to Plowshares exiles the Bears in response. Snuff Out leaves the stack and the caster's payment stands. |
| Regeneration and indestructible | Mending Touch creates a shield that Snuff Out bypasses. Darksteel Gargoyle is a legal target and survives. |
| Graveyard replacement | An opposing Dauthi Voidwalker exiles the caster's destroyed Bears and Snuff Out with one void counter each. |
| Additional mana | Thalia imposes a one-mana tax alongside the four life. |

The Rust-only cases also check that staged funding can sacrifice the sole
qualifying Swamp without reopening the announced cost. If the funding
ability leaves three life, the whole submission is rejected. A human
starting with four life may pay all four and loses before the spell resolves.
The regular bot can make the off-turn cast and passes in the bounded lethal
payment or all-black-target cases. In-memory desktop tests select the target
and the four-life alternative through both pooled and staged forms.
[Desktop decision form](../../../../crates/mtg-desktop/tests/decision_forms.rs) ·
[Validation receipt](receipt.json)

The pinned Forge source has one direct upstream case, AI report #5879.
It passed unchanged and checks the decision to avoid casting into Roiling
Vortex. Rust coverage of that policy interaction remains open. The XMage test
census found no direct Snuff Out test. Its unchanged
`AlternativeCostRuleTest#test_PayLife` passed as a related life-alternative
control using Contagion. The native runs compile disposable archives from
the repository's reference pins.
[Reference pins](../../../../data/reference-engines.json) ·
[Source census, original results and logs](raw.tar.gz)

## Replay and preservation

Two Rust runs produced 38 byte-identical recordings with 176 checkpoints
and 26 byte-identical projections. Strict replay compares both seats'
observations, keeps hand and library identities private, and reconstructs
each submitted decision with an empty random tape. Illegal submissions
test incorrect actors, stale revisions, illegal targets, invalid alternate
cost, missing mana and insufficient life. The checks compare canonical
state and both observations before and after each rejection.
[Recordings and diagnostics](raw.tar.gz)

The headless runner verified all 24 stock-catalogue recordings. The
desktop reader matched 204 player perspectives and 24 final inspector
frames. Both readers rejected corrupted payment, target and second-seat
observation records.
[Headless reader results](raw.tar.gz)

The workspace library suite passed 652 tests with eight ignored. The card
and replay suites passed 258 tests. The historical catalogue and headless
desktop replay suites passed 27 and 11 tests, respectively. All 47 in-memory
decision form tests passed. Formatting and all-target, all-feature
workspace Clippy with warnings denied passed.
[Regression logs](raw.tar.gz)

The S02 freeze, 846 generated C03 files and 94 historical source bindings
verified. The two ignored historical A01 gap audits and archived coverage
inputs were staged byte-for-byte in the isolated worktree. The tracked
generated and historical publications remain at their frozen bytes.
[Preservation logs](raw.tar.gz)

The archive preserves the preliminary Forge adapter compile failure from
a List method outside the pinned Java release, the first Rust fixture's
selection of a land controlled by the wrong seat, and the missing local
archive input errors. The successful runs used the corrected fixture and
adapter and verified the recovered historical inputs by hash.
[Preliminary and final logs](raw.tar.gz)

## Frozen roster and remaining acceptance

Against `fdd69a93`, the compiled catalogue rises from 127 to 128 of 745
selected identities and from 131 to 134 of 1,595 definition-complete
main-deck and sideboard variants. Snuff Out appears 224 times across 142
variants, with 77 main-deck and 147 sideboard copies. Its registration is the
final definition for three variants and leaves 24 other Snuff Out variants
with Nihil Spellbomb as their sole remaining definition gap. Projecting both
registrations gives 162 definition-complete variants, including four that
need Nihil Spellbomb alone.
[Compiled catalogue and exact variant IDs](identity-a01.json) ·
[Nihil Spellbomb owner](../../../../tickets/parallel-implementation/selected/card-b713e49f-1b13-42d1-91f2-cc7a579e7614.md)

Independent whole-card review, the live human desktop session, and the
Roiling Vortex AI interaction in Rust remain open. A01 still requires
production deck admission, paired full matches with sideboard decisions,
worker-count parity, and resumed-trace equivalence.
[C03 card acceptance](../../../../tickets/parallel-implementation/selected/card-324824cb-f938-401c-b9b5-d8908b431ef0.md) ·
[A01 campaign acceptance](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Use the source commit in the receipt. Every build used the Git-common
serial lock. Native JVMs use private homes and XDG directories with host
display and D-Bus endpoints cleared. The Rust CLI and in-memory egui form
tests use private XDG directories and application-local input.
[Build and source receipt](receipt.json) · [Test focus policy](../../../TEST_FOCUS_POLICY.md)

```bash
run=$(mktemp -d /var/tmp/snuff-out.XXXXXX)
mkdir "$run"/{recordings,fixture-recordings,rust,config,cache,data,tmp}
mkdir -m 700 "$run/runtime"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export XDG_RUNTIME_DIR="$run/runtime" XDG_CONFIG_HOME="$run/config"
export XDG_CACHE_HOME="$run/cache" XDG_DATA_HOME="$run/data" TMPDIR="$run/tmp"
export CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
SNUFF_OUT_RECORDINGS="$run/recordings" SNUFF_OUT_FIXTURE_RECORDINGS="$run/fixture-recordings" \
  SNUFF_OUT_PROJECTIONS="$run/rust" SNUFF_OUT_CATALOGUE="$run/catalogue.json" \
  flock -x "$lock" cargo test --locked --offline -p mtg-runner --lib snuff_out
flock -x "$lock" cargo build --locked --offline -p mtg-runner -p mtg-desktop \
  --bin mtg-runner --bin mtg-desktop
python3 tools/snuff-out/verify-replays.py "$run"
tools/snuff-out/run-native.sh forge "$run/forge"
tools/snuff-out/run-native.sh xmage "$run/xmage"
python3 tools/delver/compare.py fixtures/snuff-out/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/snuff-out/audit.py "$run/catalogue.json" "$run/identity-a01.json"
```
