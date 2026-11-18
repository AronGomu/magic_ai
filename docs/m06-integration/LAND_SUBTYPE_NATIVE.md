# M06 pinned land subtype comparisons

This follow-up starts at local main `0d1e50a2`, which contains `a1ab293`. It uses the [project-authored checkpoint fixture](../../fixtures/m06-land-native/checkpoints.json), [XMage adapter](../../tools/m06-land-native/xmage/MagicAiLandSubtypeSettingTest.java), [Forge adapter](../../tools/m06-land-native/forge/MagicAiLandSubtypeSettingTest.java) and [Rust replay cases](../../crates/mtg-replay/tests/common/m06_land_native.rs). The native adapters use pinned printed cards as rules drivers. Rust uses zero-cost, project-original drivers and registered land and consumer definitions. Its targeted static drivers select a fixed fixture object, the same object the native Aura enchants. The comparison covers shared state and decision boundaries. Driver costs, spell text, turn sequences and priority handling differ across harnesses.

| Case | Comparable boundary |
| --- | --- |
| Timestamps | Lush Growth sets Wasteland to Forest, Mountain and Plains. The newer Blood Moon overwrites it, then the newer Spreading Seas sets it to Island. Prismatic Omen adds five types and corresponding mana choices. Removing the four effects in reverse order re-exposes each earlier state and restores Wasteland's colorless mana and destruction ability. Basic Island and Mountain retain Basic throughout. Three checkpoints compare the actual Daze alternate return-cost candidates. |
| Dependencies | Older Urborg affects the basic Island until Blood Moon removes Urborg's static ability before it starts. Song of the Dryads then makes Sol Ring a nonbasic land, changing the set Blood Moon applies to. Removing Blood Moon restores Urborg. Song also changes the set the restored Urborg applies to. |
| Consumers | The already-paid Tarn ability survives Blood Moon, searches the unmodified library and accepts Falls from Island, Mountain, Falls and Volcanic. The new permanent has a fresh zone identity, enters untapped and skips surveil. One shuffle occurs. The spare Tarn loses fetch and produces red for Price. Price counts current nonbasics and leaves the players at 11 and 18. Removing Blood Moon restores both Tarn and Wasteland text and the two duals' blue and red options. Wasteland's printed target predicate excludes basics and its paid ability destroys the opposing Volcanic Island. |

The [previous Scalding Tarn comparison](../featured-fetch/VALIDATION.md) supplies the no-setter entry control. Both pins observed Thundering Falls enter tapped and produce a surveil decision in that fixture. The new fixture places the setter on the stack above an already-paid Tarn ability and captures the entry boundary with the setter active.

## Native differences

In pinned XMage, Falls enters tapped and suppresses its surveil trigger. The adapter observes the new battlefield identity immediately at priority after search resolution, before any mana activation. CR 614.12 reads the entering permanent’s applicable abilities under continuous effects already in play. CR 305.7 removes Falls' own tapped-entry text under the setter. The native result is consistent with XMage’s retained original `testBloodMoonDoesNotPreventETBReplacementButPreventsTriggeredEffects`, which asserts tapped entry and suppressed triggers. The same original file marks its untapped-entry `testBloodMoonMadblindMountain` case ignored. That disposition belongs to the pinned original; this fixture executes independently. [Pinned rules](../../data/rules/MagicCompRules-20261106.txt)

The pinned Forge reports `Forest|G|-` for the converted Sol Ring at both affected-set checkpoints. With Blood Moon active, CR 613.8a makes Blood Moon depend on Song changing what it applies to. Song applies first and the Sol Ring becomes a Mountain that produces red. After Blood Moon leaves, Urborg depends on Song for the same reason. The expected land is Forest and Swamp with green and black mana. The checkpoints for removing and restoring Urborg's source ability agree on the other lands. The retained Forge outputs distinguish the affected-set difference from the source-ability dependency. [Pinned rules](../../data/rules/MagicCompRules-20261106.txt)

## Executed validation

All six Rust tests passed, including the three new rules replays and the three existing subtype-setting regressions. Both native suites executed three methods with zero failures or skips. Rust matched all 25 rules-based checkpoints. XMage matched 24, and Forge matched 23. The three reference differences are checked against their exact observed values. [Comparison](land-subtype-native/comparison.json) · [Validation receipt](land-subtype-native/receipt.json)

## Reproduction

Run the [native runner](../../tools/m06-land-native/run.sh) with a fresh output directory and the engine names `xmage forge`. It reads the [reference pins](../../data/reference-engines.json), exports those commit trees into disposable directories, copies the local Maven cache, and installs only the authored adapters in the copies. It uses offline Maven with an isolated Java home for each engine and headless AWT. The original working copies and earlier evidence are outside the build directories. The runner and the Rust command take the same exclusive lock in the common Git directory. No host display, input device or desktop workspace is used.

```sh
scratch=$(mktemp -d)
tools/m06-land-native/run.sh "$scratch/native" xmage forge
mkdir "$scratch/rust"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
env -u DISPLAY -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XAUTHORITY \
    -u DBUS_SESSION_BUS_ADDRESS -u XDG_RUNTIME_DIR \
    CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 \
    MAGIC_AI_M06_OUTPUT="$scratch/rust" \
    flock -x "$lock" cargo test --locked --offline -p mtg-replay --test m06_land_subtypes
python3 tools/m06-land-native/compare.py "$scratch/rust" "$scratch/native/xmage" "$scratch/native/forge"
```

## Outstanding gates

- M06 still needs the subtype-setting development Session and live form round trips, simultaneous timestamp choice and APNAP, and the [wider layer/runtime matrix](REPORT.md#remaining-matrix--not-full-closure). The paired fixture covers source-removal restoration. Timed cleanup with layer 6 removal and a later independent grant remains in the Rust-only case. Full native priority, payment prompts, input rejection and private replay views are outside these projections.
- Fresh paired CARD15/CARD20 evidence now covers basic-land play limits and the main-to-combat pool boundary. Exact basic-fetch selection and both in-payment colors remain open. The subtype checkpoints cover Basic exclusion, live subtype candidates and mana characteristics. [Basic lands qualification](../basic-lands/REPORT.md)
- CARD31 and CARD32 still need the card-specific gaps in the [featured land qualification](../featured-lands/VALIDATION.md), including the direct Volcanic-selecting fetch and full payment windows, remaining original-case dispositions and card-specific live acceptance. This packet exercises both cards under shared subtype changes and the restored Wasteland destruction path.
- Whole-card, deck and release qualification and production Oracle registration remain separate gates.
