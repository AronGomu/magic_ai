# Snow-Covered Mountain validation

The controlled turn registry now includes Snow-Covered Mountain under its
exact name and Oracle ID `ca9f660b-e07d-4f42-a46e-abd0ca72510c`. It uses the
shared basic-land definition and intrinsic red mana ability. Whole-card,
deck admission, and campaign qualification remain open.
[C03 card owner](../../../../tickets/parallel-implementation/selected/card-ca9f660b-e07d-4f42-a46e-abd0ca72510c.md)

## Printed characteristics and registry coverage

The captured Oracle object, frozen pool, and C03 row agree on a single
colorless Basic Snow Land — Mountain with no mana cost, mana value 0, and
red color identity. The only paragraph is reminder text for the intrinsic
`{T}: Add {R}` ability. The Basic supertype grants the ordinary constructed
copy-limit exception. Snow is a separate printed supertype that follows the
effective face. The face has no keywords, alternate faces, or generated
objects. CR 100.2a, 202.3a, 205.4a–c, 205.4g, 207.2a, and 305.6.
[Frozen pool](../../../../data/selected-pool/frozen/pool.json) · [Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt)

Snow-Covered Mountain occurs in 14 frozen variants. The historical A01 audit
found it was the sole definition gap for variant
`f696da12e07ee3ebf8ee15fbe9b2c46974d907f697ec92a0334fc1c30ab9c52a`, which runs
one copy in its main deck. A fresh source inventory confirmed that this
variant now has definitions for every main and sideboard identity. The same
inventory found 82 of 745 frozen playable identities and 16 of 1,595 variants
with complete registry membership. The added definition is the sole change
in that inventory. A01 uses separate legality, admission, and support gates.
[A01 checkpoint](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Ordinary play, fetch, and replay

| Window | Verified behavior |
| --- | --- |
| Land play and tap | The hand object is private until played. Entry is untapped with a new identity and uses the ordinary land play. The land taps immediately for one red mana without using the stack. The pool survives one priority pass and empties at beginning of combat. Wrong color, wrong controller, repeat tap, stale object, second land, and opposing-turn play are rejected atomically. |
| Fetch | Bloodstained Mire's controller pays one life, sacrifices it, and chooses from both Mountain names in their library. Flooded Strand offers Island and rejects Snow-Covered Mountain. Ineligible and opponent-library choices leave the state, both views, and random tape unchanged. The selected land enters untapped under a new identity without using a land play. |
| Current characteristics | A controlled subtype-setting effect changes Mountain to Island and red to blue while preserving Basic and Snow. Wasteland excludes the affected basic and still offers a nonbasic target. |
| Replay | Each role's land-play window and both fetch windows produce deterministic recordings and verify both perspectives. Removing Snow from either public observation or changing the shuffle tape causes verification to fail. |
| Bot and human sessions | A complete development match with the registered Snow basic and synthetic red spells is replayed with each seat human-controlled through the Session API. The accepted actions and both views match the bot recording, with human/bot provenance retained. The 44-copy land count exercises the Basic copy-limit exception. Production admission and qualified replay reject the unqualified fixture. |

Playing the land is a special action with no spell target or mana cost.
Its tap ability has no target or triggered, replacement, or simultaneous
effect of its own. Fetch activation and library choice belong to the fetch
land. CR 106.4, 116.2a, 305.1–.3, 305.6–.7, 400.7, 605.1a, 605.3, and 701.23.
[Ordinary-action tests](../../../../crates/mtg-runner/tests/basic_land_decisions/snow_covered_mountain.rs) · [Registration tests](../../../../crates/mtg-cards/tests/family_registration.rs)

## Pinned reference comparisons

All four authored windows match in Rust, Forge, and XMage. The windows
exercise both seats through ordinary land play, mana, and Bloodstained
Mire. The projection compares the two
supertypes, subtype, name, untapped entry, second-land and off-turn limits,
stackless red mana, and pool expiry. The fetch projection compares paid life
and sacrifice, the legal candidate names, entry, and the library count. Rust
also checks object identities, priority, privacy, shuffle replay, and the
negative Flooded Strand branch.
[Comparison](comparison.json) · [Native runner](../../../../tools/snow-covered-mountain/run-native.sh)

The pinned Forge test-source inventory has no Snow-Covered Mountain mention.
XMage has an incidental deck-list entry and a booster generation assertion.
Its `RimescaleDragonTest` exercises the `{2}{S}` activation and ice counters.
`ManaWasSpentToCastTest.testSnowMana2` spends mana from the Snow basic in an
activation before checking Snow-dependent life gain on the subsequent
spell. These four unchanged XMage tests passed. The deck and booster hits
are setup and card-generation evidence, respectively.

## Verification and preservation

The headless release build passed, and its runner verified all six prepared
rules replays. The release desktop diagnostic verified the public Basic Snow
Land — Mountain in both perspectives and kept opposing hand objects private.
All 640 Rust regression tests passed, along with formatting and workspace
Clippy with warnings denied. The repeated Snow run reproduced all 13
recordings and projections byte for byte.
The S02 freeze verifier passed. All 846 C03 publication files reproduced,
all 13 C03 tests passed, and all four registry audit tests passed. The
generated owner and A01 dependency block matched the base bytes.

The initial Rust test compile needed to borrow the optional turn views. The
initial C03 verifier needed the local A01 audit, copied verbatim from the
primary checkout. The release diagnostic's first invocation needed its
rules-timeline `--frame` selector. The receipt and raw archive retain source,
toolchain, test, and output pins. Rust and Java ran with display and session
sockets unset. The Java adapters used headless AWT and isolated test profiles.
All Cargo and native builds used the Git-common `magic-ai-serial-build.lock`.
[Receipt](receipt.json) · [Raw evidence](raw.tar.gz) · [Test focus policy](../../../TEST_FOCUS_POLICY.md)

## Remaining acceptance

The card and three residual mechanic owners still need independent review
and disposition of broader selected-pool interactions. The Rust mana pool
tracks amounts by color. `{S}` payments and effects that inspect a spent
mana's Snow source require shared provenance support. The native upstream
Snow-cost tests remain untranslated to Rust. Additional copy, entry
replacement, and mana-modification combinations still need applicability
review. The Session tests exercise the human API headlessly. An actual live
human session and release admission remain open with P03 and the deck owners.
Paired full-roster matches, sideboarding, worker-count parity, and resumed
campaign equivalence remain with A01.

## Reproduce

Run from a clean checkout with the pinned reference clones, offline Maven
cache, and Maven toolchain. `SNOW_MOUNTAIN_REFERENCE_DEPS` can point to their
location when it differs from the primary checkout's `.tmp`.

```bash
run=$(mktemp -d /tmp/snow-mountain-evidence.XXXXXX)
common=$(git rev-parse --path-format=absolute --git-common-dir)
lock="$common/magic-ai-serial-build.lock"
mkdir "$run/rust"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
MAGIC_BASIC_LAND_ARTIFACTS="$run/rust" flock -x "$lock" cargo test --locked --offline -j 2 \
  -p mtg-runner --test basic_land_decisions snow_covered_mountain
flock -x "$lock" cargo build --release --locked --offline -j 2 --workspace
for recording in "$run"/rust/snow-*.json; do
  "$run/target/release/mtg-runner" rules-verify "$recording"
done
tools/snow-covered-mountain/run-native.sh forge "$run/forge"
tools/snow-covered-mountain/run-native.sh xmage "$run/xmage"
for engine in forge xmage; do
  for window in play-One play-Two fetch-One fetch-Two; do
    diff -u <(jq -S . "$run/rust/projection-$window.json") \
      <(jq -S . "$run/$engine/projection/$window.json")
  done
done
```
