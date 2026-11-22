# Massacre validation

Massacre is playable in the ordinary development Session as a black sorcery
with printed cost `{2}{B}{B}` and mana value 4. The registered definition binds
to the two exact frozen Oracle paragraphs for identity
`ce1866e9-28de-4bcc-9999-11958e6c13a6`. The frozen face has no keyword,
alternate face, deck-limit exception, or generated-object dependency.
[Definition](../../../../crates/mtg-cards/src/spells_tokens_family.rs) ·
[Frozen owner](../../../../tickets/parallel-implementation/selected/card-ce1866e9-28de-4bcc-9999-11958e6c13a6.md) ·
[Identity and rules audit](identity-a01.json)

The untargeted cast flow exposes both costs when legal. The alternative
uses the same current-subtype and controller check as Submerge. Tapped
typed lands qualify. Blood Moon can remove the relevant subtypes. Sorcery
timing and cast-origin rules apply before the cost choice. The chosen
alternative substitutes zero for the printed mana cost and retains applicable
cost modifiers. The total locks before staged mana abilities apply. The
stack spell keeps its printed characteristics and the cast records the
selected cost. CR 118.9a–d, 305.7, 307.1 and 601.2b–h cover these boundaries.
[Casting and funding](../../../../crates/mtg-core/src/game/casting.rs) ·
[Untargeted cast](../../../../crates/mtg-core/src/game/resolution.rs) ·
[Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt)

Resolution installs a layer 7c modifier on the creature identities present
at that moment. Both players' creatures are included, and creatures with
zero or negative toughness go to their owners' graveyards in the same
state-based event. Marked damage remains zero. Creatures that enter after
resolution have their normal stats. Cleanup removes the modifier from
survivors. Massacre has no targets or resolution choice. CR 400.7, 514.2,
608.2n, 611.2a/c, 613.4c, 704.3 and 704.5f govern the effect and its lifetime.
[Continuous effects](../../../../crates/mtg-core/src/game/continuous.rs) ·
[Session cases](../../../../crates/mtg-runner/src/session/massacre_tests.rs)

## Pinned comparisons

Forge and XMage each matched all 18 Rust projections. The nine authored
windows ran with both caster seats. The compare script checks the offered
alternative, cast characteristics, mana spent, target count, stack and
graveyard checkpoints, creature stats, marked damage and noncreature
retention.
[Shared windows](../../../../fixtures/massacre/windows.json) ·
[Comparison](comparison.json) · [Reference pins](../../../../data/reference-engines.json)

| Window | Result |
| --- | --- |
| Ordinary and ordinary with waiver | Both pay four mana. The second offers the waiver and selects the printed cost. |
| Tapped dual lands | Underground Sea and Tundra qualify even while tapped. The caster spends zero mana. |
| Missing Swamp, missing Plains, reversed controllers | Each lacks a required subtype under the required controller. The printed cost is unfunded. |
| Overwritten land subtypes | Blood Moon changes both nonbasic lands to Mountains. The alternative is absent. |
| Off-turn | Both required subtypes and four mana sources are present, and sorcery timing blocks the cast. |
| Fixed creatures and cleanup | Raise the Alarm resolves over Massacre. Both Soldiers and both original 2/2s die. Both Craw Wurms become 4/2. A subsequent Grizzly Bears enters at 2/2. Both Wurms return to 6/4 at cleanup. |

Forge casts from the native main-phase model, resolves through the native
stack and enters real cleanup through its phase handler. XMage drives its
ordinary priority loop with strict choices, uses a native mana ability to
tap the caster's dual after first untap, and observes cleanup at the following
upkeep. Both use the printed Massacre implementations at the pinned commits.
[Adapters and runner](../../../../tools/massacre)

The pinned inventories found no direct Massacre rules assertion. Forge's
Snuff Out AI case evaluates a policy decision under Roiling Vortex. The four
nearest XMage originals passed. Infest checks the fixed creature set,
Toxic Deluge checks a related toughness reduction, and two Invigorate
cases check a land-conditioned alternative and the independent cast-origin
requirement. Those originals retain their own scopes.
[Native reports and source census](raw.tar.gz)

## Strict replay and roster

Two Rust runs reproduced 22 paired-seat Session recordings and 18 projections
byte for byte. The focus cases check wrong-seat and stale actions, invalid
and insufficient payment, fresh zone identities, both views and hidden hands.
The tapped-dual window uses the ordinary bot decision. The two Rust-only
pairs cover a staged Damping Sphere tax funded by sacrificing the sole
qualifying Swamp and the empty-stack gate followed by an opposing
Counterspell. The tax pair uses a test-local land definition and verifies with
the same fixture definitions.
[Validation receipt](receipt.json) · [Recordings and replay diagnostics](raw.tar.gz)

The runner and headless desktop readers verified 20 standard-catalogue
recordings. The desktop reader matched all 220 seat perspectives and 20
final inspector frames. Both readers rejected an altered payment and an
altered second-seat observation.

The compiled registration advances the selected roster from 120 to 121 of
745 identities. Massacre supplies 360 sideboard copies across 205 variants.
It reduces two four-gap variants to three missing definitions and reduces
the group of 42 six-gap variants to five. That group still lacks Dark Matter
Manipulator, Dryad Arbor, Hogaak, Arisen Necropolis, Kaito, Bane of
Nightmares and Moonshadow. The resulting roster has 128 definition-complete variants of 1,595. The separate live source-scanner guard tracks 164 names and the
runtime guard tracks 167. The source scanner excludes the two split faces
and Veil of Summer. The A01 totals come from the compiled catalogue and
frozen identity mapping.
[Per-variant counts and remaining identities](identity-a01.json)

The frozen S02 outputs, all 846 generated C03 files, the two archived A01
audits, 94 historical source bindings and the accepted P02B catalogue
bytes verified. The Rust workspace library run passed
615 tests with eight ignored. The card and replay suites passed 258, the
historical runner regressions passed 27, the cast, copy and Session
regressions passed 29, and the in-memory desktop forms passed 43.
All 23 focused Python tests, formatting and workspace Clippy with warnings
denied passed.
[Build and verification logs](raw.tar.gz)

## Remaining gates

Independent C03 owner review, broader upstream applicability review, live
graphical acceptance and production admission remain open. The A01 roster
gate also needs paired full matches, sideboarding, worker-count parity and
resumable campaign validation. The implementation and receipt are pinned to
`4c4309d4`. Local main advanced with Cursed Totem during the run, so the
combined catalogue count, source-scanner digest and branch integration need
fresh verification on the integration base.
[C03 acceptance](../../../../tickets/parallel-implementation/selected/card-ce1866e9-28de-4bcc-9999-11958e6c13a6.md) ·
[A01 acceptance](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Run from the implementation commit in the receipt. The first Rust fixture
run treated the Session spell query as pooled. The corrected case checks
the engine's explicit pooled prompt. The first XMage adapter used newer
Java type inference. The next run exposed the native first-untap and
wait-for-empty-stack boundaries. The final adapter uses Java 8 syntax and
drives both steps through native scripted decisions. The raw archive retains
those failures.

Cargo and Maven use the exclusive Git-common
`magic-ai-serial-build.lock`. The native JVMs are headless and use
disposable source, Maven caches, Java homes and private XDG paths. Cargo
runs with host display, compositor and session endpoints cleared. The
desktop decision-form suite uses in-memory egui and application-local
AccessKit. The replay reader runs as a headless CLI.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

```bash
run=$(mktemp -d /var/tmp/massacre.XXXXXX)
mkdir "$run"/{recordings,rust,runtime,config,cache,data,tmp}
chmod 700 "$run/runtime"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export XDG_RUNTIME_DIR="$run/runtime" XDG_CONFIG_HOME="$run/config"
export XDG_CACHE_HOME="$run/cache" XDG_DATA_HOME="$run/data"
export TMPDIR="$run/tmp" CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
MASSACRE_RECORDINGS="$run/recordings" MASSACRE_PROJECTIONS="$run/rust" \
MASSACRE_CATALOGUE="$run/catalogue.json" \
  flock -x "$lock" cargo test --locked --offline -p mtg-runner --lib massacre
tools/massacre/run-native.sh forge "$run/forge"
tools/massacre/run-native.sh xmage "$run/xmage"
python3 tools/massacre/compare.py fixtures/massacre/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/massacre/audit.py "$run/catalogue.json" "$run/identity-a01.json"
```
