# Sheoldred's Edict A01 and C03 validation

Sheoldred's Edict supplies the final definition for **ten frozen Dimir Tempo
variants**. At base `b99c940b`, the definition-complete roster rises from
162 to 172 of 1,595 variants. The compiled catalogue adds one selected
identity, from 129 to 130 of 745. The literal source scanner counts 128
to 129 because it misses the existing Veil of Summer registration. Both
audits identify the same ten newly complete variants. Across the frozen roster
there are eight main-deck copies and 37 sideboard copies in 33 variants.
[Oracle binding and exact roster delta](identity-a01.json) ·
[Dimir Tempo gate](../../../../tickets/parallel-implementation/selected/deck-06.md)

## Frozen clauses

The audited Oracle identity is `217062f5-96f1-454c-9507-17f34ef37070`. Its
single face is a black instant with cost {1}{B}, mana value two, black color
identity, and no printed keywords or generated-object dependencies.
[Selected card owner](../../../../tickets/parallel-implementation/selected/card-217062f5-96f1-454c-9507-17f34ef37070.md) ·
[Definition](../../../../crates/mtg-cards/src/spells_tokens_family.rs)

| Clause | Observed behavior |
| --- | --- |
| Choose one | The caster announces exactly one of three untargeted modes with instant timing. A mode remains legal when the opponent has no eligible permanent. The copy keeps the original mode and uses the copy controller's opponent. |
| Nontoken creature | The opponent chooses among their current nontoken creatures. The tests exercised an indestructible creature and a planeswalker that is currently a creature. |
| Creature token | The opponent chooses among creature tokens they control. The tests exercised token cleanup, an empty choice set, and an eligible token created in response while its controller gained hexproof. |
| Planeswalker | The opponent chooses among permanents they currently control with the planeswalker type. |

The affected player makes the mandatory choice during resolution. Either seat
can receive the prompt, even on the caster's turn. The prompt offers current
battlefield identities and no priority actions. A nontoken goes to its owner's
graveyard unless a replacement changes the destination. A stolen Stitcher's
Supplier demonstrates that the last controller receives the death trigger and
the owner receives the card. Leyline of the Void exercises exile in place of a
graveyard move. Each mode requests one sacrifice from one opponent in this
two-seat game. Simultaneous sacrifices by multiple opponents and card-created
tokens, faces, or emblems are outside these clauses.
[Shared resolution](../../../../crates/mtg-core/src/game/resolution.rs) ·
[Session cases](../../../../crates/mtg-runner/src/session/sheoldreds_edict_tests.rs)

## Pinned native comparisons

All 24 native comparisons agree across six windows, both seat orders, and
the pinned Forge and XMage sources. The shared projection captures available
modes and target counts before casting, the announced mode and paid lands on
the stack, the sacrifice chooser and eligible permanents during resolution,
and public battlefield, graveyard, and exile contents at the end. The adapters
use the printed spells and check native zone identities within each engine.
[Shared windows](../../../../fixtures/sheoldreds-edict/windows.json) ·
[Comparison](comparison.json) · [Engine pins](../../../../data/reference-engines.json)

| Window | Result |
| --- | --- |
| Nontoken choice | The opponent sacrifices Darksteel Gargoyle while keeping a second eligible creature. Their token and planeswalker stay in play. |
| Token choice | The opponent sacrifices the Soldier token. Their Fish token and the caster's Fish token stay in play. |
| Planeswalker choice | The opponent sacrifices Kaito while preserving Chandra. Creatures and tokens stay in play. |
| Empty mode | The caster may announce creature-token mode. The opponent has no eligible choice and Edict resolves. |
| Graveyard replacement | Leyline of the Void sends the opponent's sacrificed Delver to exile. |
| Off-turn Kaito | Kaito is an eligible nontoken creature during his controller's turn despite hexproof. |

The pinned test-source name census found no original case naming Edict in either
engine. The authored windows supply the direct printed-clause comparisons.
The archive retains draft adapter failures from a Forge timestamp assertion
that assumed hand-to-stack restamping and an XMage mode API signature mismatch.
Both adapters also needed explicit JSON null serialization for the empty mode.
The clean-commit run includes those corrections.
[Native input copies, provenance, JUnit output and logs](raw.tar.gz)

## Strict replay and test isolation

Rust produced 24 byte-identical recordings and 12 byte-identical
projections over two runs. The stock runner verified 22 recordings and
136 checkpoints. The two copy-window recordings used a test-local Twincast
definition and passed the same strict verifier in process, covering 24
additional checkpoints. The headless desktop reader matched 84 seat
perspectives. At sacrifice frames, only the chooser received the prompt and choice
payload. Both readers rejected a wrong sacrifice, a wrong actor, an altered
candidate list, and a tampered second-seat observation. Invalid mode, target,
payment, stale revision, and illegal sacrifice submissions preserved the game
snapshot and Session revision. The development bot chooses a usable mode
from public information and sacrifices the lowest-mana-value candidate,
breaking ties by object identity.
[Recordings and reader output](raw.tar.gz)

The workspace library suite passed 664 tests with 8 child-only
fixtures ignored. The card, replay, and selected Session integration suites
passed 287 tests, and the desktop decision-form suite passed 50.
Formatting, all-target all-feature Clippy with warnings denied, and 35
Python tests passed. Clippy prompted a test-only assertion cleanup. The focused
rerun after that commit produced the same replay and projection bytes. The
frozen pool, 846 generated C03 files, and archived historical inputs
verified against their recorded bytes. The form harness rendered in an
in-memory egui context and submitted application-local AccessKit input. All
processes used private runtime paths with host display and compositor
connections removed. The first workspace run exceeded the Unix socket path
limit for desktop workers. A shorter private runtime directory cleared those
failures. The broader integration sweep passed B01 and live export parity
before it was stopped to release the shared build lock. The test counts use
the completed library and targeted integration suites.
Rust and Java builds used the common Git
`magic-ai-serial-build.lock`.
[Validation counts, source tree and hashes](receipt.json) ·
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

## Remaining qualification

Whole-card qualification still requires independent review and manual live
desktop acceptance. Production admission for the ten variants remains pending
their frozen deck gates. A01 still requires paired full matches, sideboarding,
worker-count parity, and resumed-trace equivalence. The replay and native
comparisons cover the authored windows. Additional interactions exercised by
the full campaigns require their own evidence.
[A01 acceptance criteria](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

A read-only merge preview against Toxic Deluge at `fefd9fd8` found one
text conflict in the live coverage test. The combined catalogue guard needs
177 compiled definitions. The combined scanner projects 174 names and 182
definition-complete frozen variants. The archive records the projected
membership hash. Combined runtime validation remains an integration check.
[Live coverage test](../../../../tools/test_coverage_index.py) ·
[Merge preview](raw.tar.gz)
