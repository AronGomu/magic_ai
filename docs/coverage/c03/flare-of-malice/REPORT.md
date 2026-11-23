# Flare of Malice validation

Flare of Malice supplies the last missing definition for two frozen Hogaak
Tempo variants on base `eabe9115`. Each list has 60 main-deck cards, 15
sideboard cards, and two main-deck copies of Flare. The compiled registry
covers 150 of 745 selected identities. The number of variants with complete
main-deck and sideboard definitions rises from 330 to 332 of 1,595.
Both exact lists opened in both development deck slots and the
headless worker was reaped.
[Compiled roster audit and exact variant IDs](identity-a01.json)

## Frozen Oracle

The frozen identity `4ce156f8-6b0b-41ce-9e8f-b2735c757406` is a black
instant with mana cost `{2}{B}{B}` and mana value 4. The identity audit
binds both clauses to the frozen Oracle object and relevant rules
paragraphs.
[Frozen identity audit](identity-a01.json) ·
[C03 card gate](../../../../tickets/parallel-implementation/selected/card-4ce156f8-6b0b-41ce-9e8f-b2735c757406.md)

The untargeted cast prompt offers the printed mana payment and the
alternative when the caster controls an eligible creature. Eligibility
uses current creature type, black color, and token status. The sacrifice
replaces the printed mana component and the casting pipeline still
locks and funds any mana increase. The selected permanent is paid
through the shared zone movement before players receive priority.
[Casting and costs](../../../../crates/mtg-core/src/game/casting.rs)

On resolution the opponent chooses one permanent from the creatures and
planeswalkers they currently control with the greatest mana value. All
ties are offered and an empty set resolves without a decision. The
effect uses current types and copiable mana value. The untargeted
choice includes eligible permanents with hexproof. Replacement effects
apply to the shared zone move, and state-based actions remove tokens
after they change zones.
[Resolution](../../../../crates/mtg-core/src/game/resolution.rs) ·
[Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Paired comparison

| Window | Checked outcome |
| --- | --- |
| Printed mana | Pay four mana and sacrifice Chandra over the lower-value creature. Blood Moon shares Chandra's mana value and is ineligible. |
| Alternative with a tie | Sacrifice Orcish Bowmasters to cast, then offer Brazen Borrower and Chandra to the opponent. |
| Countered alternative | Counterspell stops resolution while the caster's payment remains spent. |
| Off-turn alternative | Karakas returns Hogaak in response. The opponent then sacrifices their hexproof Kaito. |
| Empty board for the effect | The paid spell resolves without a legal sacrifice choice. |
| Token sacrifice | A zero-mana-value Fish is eligible and ceases to exist after leaving the battlefield. |
| Graveyard replacement | The opponent's Dauthi Voidwalker exiles the caster's sacrificed creature and then Flare. |
| Blocked cast | With insufficient mana and no eligible creature, the spell stays in hand. |

Each engine runs the eight windows in both seats. The projections cover
the initial cost candidates, payment and public zones before priority,
the opponent's resolution choices, and the final public zones. Native
tests also check zone-change identities and confirm that the response
resolves before the opponent chooses for Flare.
[Shared windows](../../../../fixtures/flare-of-malice/windows.json) ·
[Pinned comparison](comparison.json)

Forge and XMage matched all 16 projections each. Forge called its
chooser with an empty list in both seats of the empty-board window.
All engines reached the same game state. A source search found no
direct Flare test in either pin.
Three related Forge originals and six related XMage originals passed
unchanged.
[Comparison details](comparison.json) · [Raw evidence](raw.tar.gz)

## Session and replay

The Rust cases reject off-seat, stale, and ineligible submissions and
check that failed payments leave the game snapshot intact. Additional
windows cover a taxed sacrifice funded with Lotus Petal, an ineligible
black Army token, exile replacing the opponent's sacrifice, a permanent
copy with a higher current mana value, and the development bot's cast
and resolution choices in both seats.
[Session tests](../../../../crates/mtg-runner/src/session/flare_of_malice_tests.rs)

Two runs reproduced 26 recordings and 16 projections byte for byte.
The stock runner verified 152 checkpoints. The desktop reader verified
304 seat perspectives and 26 inspector frames. Both rejected an
ineligible cost substitution, a below-maximum sacrifice, and an altered
second-seat observation.
[Replay checks](replays.json)

The offscreen form checks that the caster must choose an eligible
creature before submitting the alternative, and that the opponent sees
both tied maxima during resolution. It uses in-memory egui and
application-local AccessKit events. The replay readers and development
worker run headlessly. Rust and Maven builds acquire the Git-common
`magic-ai-serial-build.lock`, clear host display and session variables,
and use private runtime directories.
[Form test](../../../../crates/mtg-desktop/tests/decision_forms.rs) ·
[Test focus policy](../../../TEST_FOCUS_POLICY.md) ·
[Validation receipt](receipt.json)

The desktop form and replay suites passed 74 tests. The workspace
libraries passed 761 with eight ignored. Card, policy, and replay
suites passed 273, and the historical runner suite passed 27.
Formatting, all-target and all-feature Clippy, 35 coverage tests,
the frozen-pool check, and all 846 generated C03 checks passed.
The historical coverage check verified all 94 archived source bindings.
[Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz)

## Remaining qualification

Whole-card review, live desktop acceptance, and production admission
remain open. A01 still requires paired complete matches, exact
sideboarding, worker-count parity, and resumed-trace equivalence.
[C03 card gate](../../../../tickets/parallel-implementation/selected/card-4ce156f8-6b0b-41ce-9e8f-b2735c757406.md) ·
[A01 campaign gate](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Use the regression commit in the receipt. The comparison and recordings
were captured at `55d2e2fe`. The following commit changed only the live
catalogue size assertion. In a linked worktree,
make the primary checkout's historical inputs readable under
`artifacts/` and `.tmp/references/xmage`. The native runner defaults
to the pinned clones, toolchain, and Maven cache under the primary
checkout's `.tmp`. Set `FLARE_REFERENCE_DEPS` to use a different cache.

```bash
run=$(mktemp -d /var/tmp/flare-validation.XXXXXX)
tools/flare-of-malice/run-rust.sh "$run/rust"
tools/flare-of-malice/run-native.sh forge "$run/forge"
tools/flare-of-malice/run-native.sh xmage "$run/xmage"
python3 tools/flare-of-malice/validate.py compare "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
