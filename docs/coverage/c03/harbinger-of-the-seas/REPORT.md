# Harbinger of the Seas C03 and A01 validation

Harbinger of the Seas supplies the final registered definition for two frozen
Dimir Tempo variants. Each variant has one sideboard copy. On base
`89295ce5`, the compiled registry grows from 136 to **137 of 745 selected
identities**. The number of variants with complete definitions rises from
200 to **202 of 1,595**. Across the frozen roster, 17 variants contain
7 main-deck and 19 sideboard copies. The compiled registry has 183 total
definitions and the literal scanner has 180 names. Both find the same two
newly definition-complete variants.
[Compiled audit and exact variant IDs](identity-a01.json) ·
[Dimir Tempo deck gate](../../../../tickets/parallel-implementation/selected/deck-06.md)

## Frozen card and shared rules

Oracle identity `84910453-e5dc-4bff-8554-86a5f4ab2746` is a blue 2/2
Merfolk Wizard costing {1}{U}{U}. Its one static clause sets the land subtype of
nonbasic lands to Island in layer 4. Its ordinary creature cast uses no targets, extra
costs, or choices. The clause has no keywords, deck-limit exception, or
generated objects.
[Definition](../../../../crates/mtg-cards/src/interaction_family.rs) ·
[Frozen Oracle and rules hashes](identity-a01.json) ·
[C03 card gate](../../../../tickets/parallel-implementation/selected/card-84910453-e5dc-4bff-8554-86a5f4ab2746.md)

The shared M06 layer applies to nonbasic lands controlled by either seat.
CR 305.6–7 grants intrinsic blue mana and removes the old land subtypes and
applicable printed abilities. Names, card types, and supertypes persist.
Harbinger and Blood Moon affect the same nonbasic set without changing
membership or each other's static abilities, so the later timestamp
controls the subtype under CR 613.7–8. CR 614.12 evaluates a land's
replacement effects using the continuous effects already on the
battlefield.
[Shared land layer](../../../m06-integration/LAND_SUBTYPE_SETTING.md) ·
[Pinned comprehensive rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Paired Session and native windows

Each window casts the named permanents from hand using ordinary mana
payment. Basic Forest stays a Forest. Tropical Island and the other
seat's Wasteland both change subtype on resolution, and Wasteland's
destruction ability is suppressed. The Rust Session reads Wasteland's
current mana and priority actions from its controller's seat. Each
removal passes through the stack and preserves the first Steam Vents'
battlefield identity and tap status. Lightning Bolt removes Harbinger.
Disenchant uses red mana from the converted Tropical Island to remove
Blood Moon.
[Shared windows](../../../../fixtures/harbinger-of-the-seas/windows.json) ·
[Session tests](../../../../crates/mtg-runner/src/session/harbinger_of_the_seas_tests.rs)

| Source resolution order | First Steam Vents in Rust and Forge | Subtype after each removal |
| --- | --- | --- |
| Harbinger | Untapped Island, blue mana, no life choice | Island Mountain |
| Blood Moon, then Harbinger | Untapped Island, blue mana, no life choice | Mountain, then Island Mountain |
| Harbinger, then Blood Moon | Untapped Mountain, red mana, no life choice | Island, then Island Mountain |

The other seat plays the second Steam Vents after the effects end. All
engines offer the normal 2-life payment and the accepted land enters
untapped as an Island Mountain with blue and red mana available. Rust and
XMage advance through the turn boundary. Forge sets the other seat's
second-turn main phase directly.
[Native adapters](../../../../tools/harbinger-of-the-seas) ·
[Checkpoint comparison](comparison.json)

Pinned Forge matches Rust in all six windows. Pinned XMage matches the
timestamp order, subtype restoration, and second entry. It still offers a
2-life choice on the first entry in all six windows. Declining leaves the
land tapped and unavailable for immediate mana activation through the
subsequent removals. The two Harbinger-winning windows in each seat extend the
existing Blood Moon entry finding to the Island setter. The discrepancy
is retained for R01.
[Exact deltas and projection hashes](comparison.json) ·
[Existing Blood Moon comparison](../blood-moon/REPORT.md) ·
[R01 gate](../../../../tickets/parallel-implementation/r01-resolve-retained-cross-engine-rule-disagreements.md)

A pinned test-source search found zero direct Harbinger matches in
either engine. The native adapters, runner, pins, and fixture match across
the native runs at `c663e77c` and the final Rust run. Two related Forge
originals and nine related XMage
originals passed. XMage's `testBloodMoonMadblindMountain` keeps its
upstream ignore. The archive preserves the searches, source hashes,
JUnit reports, and draft harness failures. The Forge harness uses zone
membership for hand-to-stack and a new battlefield timestamp on
resolution. XMage uses its zone change counter.
[Raw validation archive](raw.tar.gz) ·
[Engine pins](../../../../data/reference-engines.json)

## Strict replay and isolation

The Session rejects wrong actors, stale revisions, and insufficient or
wrong-color payment atomically. Harbinger is unavailable through the
creature cast query while Blood Moon is pending. The development bot
funds and casts Harbinger from either seat. Both seat observations
preserve opposing hand privacy.
[Session assertions](../../../../crates/mtg-runner/src/session/harbinger_of_the_seas_tests.rs)

Two runs reproduced eight strict Session recordings and six projected
traces byte for byte. The runner verified all eight recordings and
194 checkpoints. The headless desktop reader checked
388 seat perspectives and eight inspector frames. Both readers
rejected a changed Harbinger payment and a changed second-seat
observation.
[Validation receipt](receipt.json) · [Recordings and logs](raw.tar.gz)

Rust and Maven used the exclusive Git-common `magic-ai-serial-build.lock`.
The runners cleared host display and session variables and used private
runtime paths. Native tests ran in disposable pinned source trees and
headless JVMs. Desktop form tests used in-memory egui and application-local
AccessKit input. The isolated runs used no host desktop workspace or input.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

The workspace library suites passed 696 tests with 8 ignored. The
card, policy, and replay suites passed 273 tests. The desktop form
and replay suites passed 65, and the historical runner suite passed
27. Formatting, strict all-target and all-feature Clippy, and all
35 coverage tests passed. The frozen pool, generated C03 output, and
historical coverage receipts verified against their preserved inputs.
[Validation counts and commands](receipt.json)

## Remaining qualification

C03 still needs independent whole-card review and a disposition for
XMage's Steam Vents entry. Live desktop acceptance and production play
admission for both Dimir Tempo variants remain open. A01 still needs
complete paired matches, exact sideboarding, worker-count parity, and
resumed-trace equivalence.
[C03 card gate](../../../../tickets/parallel-implementation/selected/card-84910453-e5dc-4bff-8554-86a5f4ab2746.md) ·
[Dimir Tempo deck gate](../../../../tickets/parallel-implementation/selected/deck-06.md) ·
[A01 campaign gate](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Use source commit `0122b2e9`. The historical verifier needs the preserved
`artifacts/` inputs and pinned XMage sources at `.tmp/references/xmage`.
The native runner uses the primary checkout's reference clones and Maven
cache. Set `HARBINGER_REFERENCE_DEPS` for a different cache location.

```bash
run=$(mktemp -d /var/tmp/harbinger-validation.XXXXXX)
tools/harbinger-of-the-seas/run-rust.sh "$run/rust" target
tools/harbinger-of-the-seas/run-native.sh forge "$run/forge"
tools/harbinger-of-the-seas/run-native.sh xmage "$run/xmage"
python3 tools/harbinger-of-the-seas/audit.py compare \
  "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
