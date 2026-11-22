# Strategic Betrayal C03 and A01 validation

Strategic Betrayal supplies the final missing definition for three frozen
Dimir Tempo variants on base `534bec4a`. Two use a main-deck copy and one
uses a sideboard copy. The roster rises from **192 to 195 of 1,595 variants**
with every main-deck and sideboard definition registered. The card appears
in seven frozen variants, with three main-deck and four sideboard copies.
[Compiled catalogue audit and exact variant IDs](identity-a01.json) ·
[Dimir Tempo deck gate](../../../../tickets/parallel-implementation/selected/deck-06.md)

The compiled catalogue covers 134 of 745 frozen identities, up from 133.
The literal source scanner reports 133, up from 132, because it misses the
existing Veil of Summer registration. Both methods yield the same
three-variant delta. The live guards pin 180 compiled definitions and
177 literal names across the entire catalogue.
[Compiled and literal audits](identity-a01.json) ·
[Compiled guard](../../../../crates/mtg-cards/tests/family_registration.rs) ·
[Literal guard](../../../../tools/test_coverage_index.py)

## Frozen rules and shared decisions

The frozen identity `0127c13f-7b0f-44c3-8b35-97f306c5f239` is a single black
sorcery with cost {1}{B} and mana value two. Its complete Oracle text is
“Target opponent exiles a creature they control and their graveyard.” The
frozen face has no keywords, deck-limit exceptions, or semantic object
references.
[Card ticket](../../../../tickets/parallel-implementation/selected/card-0127c13f-7b0f-44c3-8b35-97f306c5f239.md) ·
[Oracle and rules hashes](identity-a01.json) ·
[Definition](../../../../crates/mtg-cards/src/spells_tokens_family.rs)

| Clause | Observed behavior |
| --- | --- |
| Target opponent | The caster announces one opponent and pays through the shared sorcery path. The shared target check runs again on resolution. Hexproof from black granted by Veil of Summer invalidates the only target and prevents both parts of the effect. |
| Exiles a creature they control | The targeted opponent must choose a current creature they control, including a token or a creature owned by the caster. The choice itself is untargeted, so creature hexproof and indestructible allow the creature to be chosen and exiled. |
| And their graveyard | The targeted opponent's graveyard is exiled even when they control no creature. A player with an empty graveyard still exiles their chosen creature. When both sets contain objects, the single exile instruction moves them in one event, so departure triggers see the pre-event battlefield. |

The shared zone path assigns fresh identities and exiles cards face up.
State-based actions remove an exiled token and put an unattached Aura into
its owner's graveyard after the spell has finished. Direct exile produces
no death trigger or Dauthi Voidwalker void counter. The spell creates no
objects. A retained permanent or graveyard card remains with its original
identity when the spell loses its player target.
[Targeting and resolution](../../../../crates/mtg-core/src/game.rs) ·
[Zone moves](../../../../crates/mtg-core/src/game/zones.rs) ·
[Paired Session checks](../../../../crates/mtg-runner/src/session/strategic_betrayal_tests.rs) ·
[Tarkir: Dragonstorm release notes](https://magic.wizards.com/en/news/feature/tarkir-dragonstorm-release-notes)

## Pinned native comparisons

The adapters cast the printed card in eight authored windows in each seat.
The comparison records the public zones and allowed target at announcement,
the paid cost and stack target, any response, the opponent's choice before
exile, and the resulting zones. The adapters check native zone identities
before and after each move. At the choice frame, the stack count includes
the resolving spell across all three engines. Forge matches all 16
seat-specific traces. XMage matches 14, with the Murktide trigger difference
in both seats.
[Shared windows](../../../../fixtures/strategic-betrayal/windows.json) ·
[Engine pins](../../../../data/reference-engines.json) ·
[Checkpoint comparisons](comparison.json)

| Window | Result |
| --- | --- |
| Creature and graveyard | The opponent chooses Darksteel Gargoyle over Grizzly Bears. The selected creature and both graveyard cards go to exile. |
| Graveyard only | The opponent controls a noncreature artifact. Their graveyard is exiled with no choice. |
| Creature only | The opponent chooses Stitcher's Supplier from an empty-graveyard board. It goes straight to exile. |
| Both empty | The opponent is a legal target. The spell resolves without an exile or choice. |
| Token and graveyard | The Fish token is chosen and ceases to exist after exile. The graveyard card is exiled and Grizzly Bears stays on the battlefield. |
| Simultaneous graveyard departure | All three engines exile Murktide Regent, Ponder, and Island. Rust and Forge put one Regent ability on the stack for Ponder. XMage records an empty stack. |
| Last creature removed | Lightning Bolt removes the opponent's last creature in response. Betrayal exiles the creature card, Bolt, and the previous graveyard card without a creature choice. |
| Opponent gains hexproof | Veil of Summer leaves the sole player target illegal. The creature and the graveyard remain. |

The original-case census found three Forge test-source hits in two
Flat Monte Carlo Standard files. Each hit is a decklist entry. Those suites
do not assert a Strategic Betrayal cast or effect, so they remain outside this
card comparison. The XMage census found zero test-source hits naming the card.
The archive retains the searches, pinned source hashes, native traces,
adapter inputs, and the build and JUnit output.
[Raw evidence](raw.tar.gz)

## Strict replay and test isolation

Two executions produced **28 byte-identical recordings and 16 byte-identical
projections**. The stock runner verified 26 recordings and 182 checkpoints.
The two copy cases use a test-local Twincast definition and passed the same
strict verifier in process across 26 checkpoints. The headless desktop reader
matched 364 seat perspectives and 26 inspection frames. Only the deciding
seat saw the exile prompt and its choice payload. Both readers rejected an
altered target, actor, creature choice, candidate list, and second-seat
observation.
[Recordings, frame checksums, and rejection logs](raw.tar.gz) ·
[Machine-readable receipt](receipt.json)

The Session cases reject invalid timing, self and creature targets, incomplete
funding, stale revisions, and ineligible choices while comparing the
pre-submission snapshot and Session revision. The ordinary development bot
funds the spell and the affected bot selects the eligible creature with the
lowest mana value, breaking ties by object identity. The copy case retargets
to the copy controller's opponent and exiles a current Kaito creature with
hexproof. The other side still resolves the original.
[Session checks](../../../../crates/mtg-runner/src/session/strategic_betrayal_tests.rs)

The 53 desktop form tests and 11 desktop replay tests passed. The form
harness used in-memory egui with application-local AccessKit interaction in
both seats. All builds used the common Git
`magic-ai-serial-build.lock`. Tests used private runtime paths with X11,
Wayland, and compositor connections removed. Native tests ran in headless
JVMs against private pinned source archives and a private copy of the Maven
dependency cache.
[Desktop form](../../../../crates/mtg-desktop/tests/decision_forms.rs) ·
[Test focus policy](../../../TEST_FOCUS_POLICY.md) ·
[Rust runner](../../../../tools/strategic-betrayal/run-rust.sh) ·
[Native runner](../../../../tools/strategic-betrayal/run-native.sh) ·
[Build and test logs](raw.tar.gz)

The workspace library suite passed 691 tests with eight subprocess-only
fixtures ignored. The card, policy, and replay suites passed 273 tests,
and 27 historical replay tests passed. The frozen pool, 846 generated C03
files, and 94 archived runtime sources verified. Formatting, all-target
all-feature Clippy, and 35 Python tests passed after a test-only assertion
cleanup. The focused rerun produced the same recording and projection bytes.
The archive retains the draft fixture errors and native adapter corrections.
[Validation counts and commands](receipt.json) · [Draft and final logs](raw.tar.gz)

## Remaining qualification

The two XMage Murktide checkpoints remain open for R01. The shared exile
event follows the single action in the Oracle text, and the graveyard
departure ability looks back at the pre-event battlefield under CR 603.10a.
The final zones agree across all engines. The earlier Regent comparison
observed XMage's departure triggers with the Regent still on the battlefield.
[Comparison](comparison.json) ·
[Earlier Regent comparison](../murktide-regent/REPORT.md) ·
[Pinned comprehensive rules](../../../../data/rules/MagicCompRules-20261106.txt) ·
[R01](../../../../tickets/parallel-implementation/r01-resolve-retained-cross-engine-rule-disagreements.md)

Whole-card review and manual live desktop acceptance remain open. The three
variants still require the Dimir Tempo gate and production admission.
A01 requires full paired matches, exact sideboarding, worker-count parity,
and resumed-trace equivalence.
[Card gate](../../../../tickets/parallel-implementation/selected/card-0127c13f-7b0f-44c3-8b35-97f306c5f239.md) ·
[Dimir Tempo gate](../../../../tickets/parallel-implementation/selected/deck-06.md) ·
[A01 campaign gate](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Integration preview

Local main reached `37eaccf5` with Snow-Covered Swamp during validation.
A read-only merge preview found a conflict in the literal catalogue guard.
The compiled count assertion auto-merges with the old count of 180. The
projected combined catalogue needs guards for 181 compiled definitions and
178 literal names. The combined roster projects 198 definition-complete
variants. Combined runtime validation remains an integration check.
[Guard values and merge output](receipt.json)
