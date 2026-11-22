# Dryad Arbor C03 and A01 validation

Dryad Arbor removes one of the three definition gaps shared by **71 frozen
Hogaak Tempo variants**. The other two definitions on base `dcc083ca` are
Dark Matter Manipulator and Hogaak, Arisen Necropolis. Dryad Arbor appears in
195 frozen variants with 258 main-deck copies. Its registration alone leaves
205 of 1,595 variants definition-complete. The compiled registry grows from
184 to 185 definitions and covers 139 of 745 selected identities. The source
scanner counts 138 selected identities because it misses Veil of Summer's
nonliteral registration.
[Frozen roster audit](identity-a01.json) ·
[A01 campaign gate](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Frozen definition

Oracle identity `e996cd67-739c-40f4-b276-0042acf26c71` has one face and one
reminder paragraph. It is a nonbasic 1/1 Land Creature with the Forest land
subtype, the Dryad creature subtype, a green color indicator, and no mana
cost. The definition has no keywords, deck-limit exception, or generated
objects. The registry uses the same color-indicator metadata as other
printed faces. CR 305.6 supplies its tap ability through Forest.
[Frozen Oracle and rules hashes](identity-a01.json) ·
[Registration](../../../../crates/mtg-cards/src/graveyard_lands_family.rs) ·
[C03 card gate](../../../../tickets/parallel-implementation/selected/card-e996cd67-739c-40f4-b276-0042acf26c71.md)

CR 305.1–2 and 305.9 govern the main-phase land play, land allowance, and
spell exclusion. CR 302.6 governs mana tap and attack readiness. CR 509.1a
allows an untapped Dryad Arbor to block while it has summoning sickness.
Blood Moon and Harbinger of the Seas change its land subtype and intrinsic
mana ability. The creature type, Dryad subtype, green indicator, and 1/1
stats persist across those effects under CR 204.2 and 305.7. CR 400.7 applies
to land play, fetch entry, and combat death.
[Pinned comprehensive rules](../../../../data/rules/MagicCompRules-20261106.txt) ·
[Land subtype effects](../../../m06-integration/LAND_SUBTYPE_SETTING.md)

## Both-seat decisions

| Window | Actions and checkpoint assertions |
| --- | --- |
| Land play | Dryad Arbor appears as a land choice and has no cast prompt. Playing it from hand uses the land drop, leaves the stack empty, and enters untapped. It is absent from the first-turn mana and attack menus. The next own turn offers attack and green mana. Tapping produces one green immediately. |
| Fetch and combat | Misty Rainforest costs one life and sacrifices itself before the search. The choice includes Dryad Arbor and Forest. Dryad Arbor enters untapped with the land drop still available. It blocks Dragon’s Rage Channeler on the next turn and both die in the damage step. Dryad Arbor is a green Forest Dryad with both card types in the graveyard. Nethergoyf grows to 2/3. |
| Land layers | Blood Moon changes Forest to Mountain. The later Harbinger of the Seas changes Mountain to Island. Lightning Bolt removes Harbinger and exposes Mountain again. Disenchant removes Blood Moon and restores Forest. Each transition preserves the battlefield object and changes the available mana color. |

Rust runs the shared windows through Session with registered definitions. The
development bot selects Dryad Arbor for the land drop in either seat, and the
opening policy counts it as a land. Session rejects wrong actors, a stale
revision, a cast attempt, a second land play, a wrong-color or premature tap,
a premature attack, and an ineligible search choice atomically. The opposing
seat cannot see the private hand or fetch choices.
[Shared fixture](../../../../fixtures/dryad-arbor/windows.json) ·
[Session assertions](../../../../crates/mtg-runner/src/session/dryad_arbor_tests.rs) ·
[Pinned native adapters](../../../../tools/dryad-arbor)

## Pinned native comparison

Forge and XMage matched Rust in all six windows. The comparison uses
states from the engines' land play, mana activation, library chooser,
combat damage, and spell resolution. Forge uses its native combat legality
checks and installs the tested declarations before advancing into damage.
XMage executes the scripted declarations in its normal turn sequence.
[Checkpoint comparison](comparison.json) ·
[Reference engine pins](../../../../data/reference-engines.json)

Five Forge originals and nine XMage originals passed. The archive retains
the pinned test-source searches, JUnit reports, and draft harness failures.
The final Forge layering setup goes through the controller's untap. The
final XMage fetch script supplies the single selection requested by Misty
Rainforest.
[Validation receipt](receipt.json) · [Raw native evidence](raw.tar.gz)

## Replay and isolation

Two runs reproduced all six strict Session recordings and projections byte
for byte. The stock runner verified 346 checkpoints. The headless desktop
reader checked 36 player frames and six inspector frames. Both readers
rejected a recording that changed the green tap to red and a recording that
changed only the second seat's final observation.
[Replay receipt](replays.json) · [Recordings and logs](raw.tar.gz)

Cargo and Maven acquired the exclusive Git-common
`magic-ai-serial-build.lock`. The runners removed host display and session
variables and used private runtime directories. Native tests used pinned
source archives in headless JVMs. The desktop form suite uses in-memory egui
and application-local AccessKit input. These runs used no host workspace,
focus, or input.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

The workspace library suites passed 705 tests with eight ignored. The
card, policy, and replay suites passed 273 tests, the historical runner
suite passed 27, and the offscreen desktop form and replay suites passed
66. Formatting and strict all-target, all-feature Clippy passed. The
coverage rerun passed 35 tests, verified all 846 generated C03 files
and the frozen pool, and checked 94 historical sources. It resolved the
worktree's missing archive paths through temporary links to the primary
checkout's preserved inputs.
[Validation receipt](receipt.json) · [Raw logs](raw.tar.gz)

## Scope of qualification

The authored windows exercise ordinary land play, typed search and entry,
intrinsic mana, combat, type-sensitive graveyard stats, and the two registered
land setters. Dryad Arbor has no self-generated trigger, replacement effect,
additional cost, target choice, or token. Native originals using Muldrotha or
Grist need separate graveyard land-play permissions. Dryad Arbor's own
definition supplies no such permission. Other upstream originals exercise
separate consumers such as manifest, attachment and combat restrictions,
library cast permissions, or simultaneous death triggers.

The 71 Hogaak Tempo variants depend on the two other definitions and
independent whole-card and deck review. The combined branch still needs to
exercise Dryad Arbor as a convoke creature with Hogaak. Live desktop
acceptance, production play admission, and A01 complete paired games,
exact sideboarding, worker-count parity, and resumed-campaign equivalence
remain open.
[C03 card gate](../../../../tickets/parallel-implementation/selected/card-e996cd67-739c-40f4-b276-0042acf26c71.md) ·
[A01 campaign gate](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Run with the validation harness at `fb6aaef0`. The native runner uses the
primary checkout's reference clones and Maven cache. Set
`DRYAD_REFERENCE_DEPS` to use a different reference cache. The historical
verifier reads the preserved artifacts from the primary checkout when
available.

```bash
run=$(mktemp -d /var/tmp/dryad-arbor-validation.XXXXXX)
tools/dryad-arbor/run-rust.sh "$run/rust" target
tools/dryad-arbor/run-native.sh forge "$run/forge"
tools/dryad-arbor/run-native.sh xmage "$run/xmage"
python3 tools/dryad-arbor/audit.py compare \
    "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
