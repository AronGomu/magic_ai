# R01 — Resolve retained cross-engine rule disagreements

## What to build

Make each retained disagreement actionable and resolve all required behavioral disagreements against pinned rules.

Execution lane: Reference. Status: proposed; implementation and qualification must be checked against the active checkpoint.

## Acceptance criteria

- [ ] Inventory the 15 discrepancy scenarios and separate XMage Dauthi chooser finding without assuming all share one cause.
- [ ] For each, distinguish adapter/setup errors, Rust defects and reference-engine differences using minimized reproductions.
- [ ] Preserve before/after evidence and add regressions for corrections.
- [ ] Explicitly justify nonapplicability where appropriate; merely documenting a required unresolved mismatch does not satisfy completion.

## Blocked by

- [P00 — Establish a reproducible baseline for isolated agent work](p00-establish-a-reproducible-baseline-for-isolated-agent-work.md)

## Integration result — 2026-11-16

Accepted for the bounded retained-disagreement scope after parent source review,
11 focused regression tests and an independent full native-evidence recheck.
Integrated implementation: `552f0aa3b89830c233ac9f5822c16ee5ebb77cc1`; merge
`557981f8`. See [implementation receipt](../../docs/r01/IMPLEMENTATION.md).
Eight live scenario defects plus the separate Dauthi chooser are corrected in
explicitly patched ticket-local reference copies. Seven terminal-container
dispositions retain the exact raw mismatches and full agreement predicates.
Pristine upstream outputs and the historical shared seal remain unchanged.
This does not certify whole cards, decks or release acceptance.

## Volatile Stormdrake same-controller exchange

The paired-seat comparison retains four disagreements when Ray of
Command leaves both creatures under one controller. Rust reports no
exchange or energy gain. Both reference engines grant energy, and Forge
also sacrifices the target after payment is declined. The report traces
the difference to the pinned exchange paths and records the CR 701.12b
interpretation. The isolated Forge correction returns before recording
an exchange between permanents with the same controller. The isolated
XMage correction stops Stormdrake’s follow-up before awarding energy or
offering payment. Forge passed 28 tests and XMage passed 31. Each corrected
engine matched all 28 archived Rust projections, and only the two
same-controller windows changed in either engine.

[Forge correction](../../tools/volatile-stormdrake/forge/same-controller-exchange.patch) ·
[XMage correction](../../tools/volatile-stormdrake/xmage/same-controller-exchange.patch) ·
[Comparison verifier](../../artifacts/r01-stormdrake-exchange-pPqtov/verify.py)
[Validation report](../../docs/coverage/c03/volatile-stormdrake/REPORT.md) ·
[Exact comparison](../../docs/coverage/c03/volatile-stormdrake/comparison.json)

## Murktide Regent under Sphere of Resistance

The paired-seat traces retain two XMage differences. Rust and Forge
allow the player to pay the taxed generic cost by delving six cards.
The pinned XMage build omits the legal cast from its ordinary action
menu. The comparison and reproduction are in the
[Murktide Regent report](../../docs/coverage/c03/murktide-regent/REPORT.md).

The isolated XMage correction computes special mana capacity from the
adjusted cost during the playability check. The corrected adapter requires
the ordinary action list to offer the taxed cast and submits payment using
two Islands and six graveyard cards. All 15 XMage tests passed. All 10
projections matched archived Rust and Forge, with changes confined to
the two generic-tax windows.

[Correction](../../tools/murktide-regent/xmage/delve-adjusted-cost.patch) ·
[Comparison verifier](../../artifacts/r01-delved-tax-ZbY2Ov/verify.py)

## Chain Lightning copy after payment

Rust offers a separate opportunity to decline the copy after paying
{R}{R}. Both pinned references create the copy automatically after
payment. The authored shared comparison covers paths where the player
makes the copy or declines payment. The additional Rust decline path
and the native difference remain open for whole-card review.
[Chain Lightning validation](../../docs/coverage/c03/chain-lightning/REPORT.md)

The frozen Oracle text makes copying optional after the player pays.
Pinned rule 118.12 treats the mana payment as a resolution cost. Rule
608.2d places the subsequent choice during application of the effect.
The player can therefore decline to copy after paying, with the paid
mana still spent. The Rust pay-and-decline branch follows this reading.

Pinned Forge routes the cost through the copy effect's unless payment
without enabling the effect's optional confirmation. Pinned XMage
calls stack-copy creation directly after successful payment. Both
references needed a separate post-payment choice.

Isolated corrected Forge and XMage copies now match all eight Rust
projections each. In both paid-decline seat orders, the payer taps two
Mountains, no copy appears, and the original resolves. Keeping and
changing targets still match the archived traces. Four Rust tests passed
with the corrected comparison inputs. The local evidence is under
`artifacts/r01-chain-optional-copy-OZCWtA/`.

## Soporific Springs under Blood Moon

Rust and pinned Forge apply Blood Moon to the prospective entrant:
Soporific Springs enters untapped and produces red mana. Pinned XMage
offers the three-life choice and enters tapped if the player declines.
The two seat-specific differences remain open for disposition.
[Validation and comparison](../../docs/coverage/c03/sink-into-stupor/REPORT.md)

## Counterbalance reveal and linked-spell handling

The paired-seat comparisons retain ten differences involving empty-library
prompts, Forge countering without a reveal, and XMage skipping a second
reveal after the linked spell leaves the stack. The isolated Forge
correction checks for a library card before offering its optional
reveal at resolution, which also prevents the zero-mana counter without
a reveal. XMage now checks whether a card can be revealed and offers the
choice independently of whether the linked spell is still on the stack.
It checks for the spell only when applying the counter.

All 32 Forge and 34 XMage tests passed. All 60 corrected projections
match archived Rust. Compared with pristine references, changes are
confined to the ten previously retained cases.

[Forge correction](../../tools/counterbalance/forge/reveal-resolution.patch) ·
[XMage correction](../../tools/counterbalance/xmage/reveal-resolution.patch) ·
[Comparison verifier](../../artifacts/r01-counterbalance-reveal-5qO25K/verify.py)
[Validation and comparison](../../docs/coverage/c03/counterbalance/REPORT.md)

## Mystic Sanctuary under Root Maze

Both pinned engines offer a replacement-order prompt even when three other
Islands make Sanctuary's own tapped-entry effect inapplicable. Rust applies
Root Maze directly. All three enter Sanctuary tapped and omit its trigger.
The isolated references now check the Island threshold when collecting
applicable replacements, before offering a choice. Forge moves the
condition from the tap action to the replacement definition. XMage
checks it on the replacement rather than in its one-shot effect.

All 14 tests passed in each engine. All 28 resulting projections match
both Rust and the original reference states. The two redundant prompts
per engine are absent. XMage’s first corrected run retained the
obsolete scripted Root Maze answer and failed on that unused input.

[Forge correction](../../tools/mystic-sanctuary/forge/conditional-entry.patch) ·
[XMage correction](../../tools/mystic-sanctuary/xmage/conditional-entry.patch) ·
[Comparison verifier](../../artifacts/r01-sanctuary-entry-URkJLs/verify.py)
[Validation and comparison](../../docs/coverage/c03/mystic-sanctuary/REPORT.md)

## Bilbo and Adventure eligibility

Six authored comparisons differ because pinned XMage filters Brazen
Borrower by its graveyard card types before offering Petty Theft.
Rust and pinned Forge offer the Adventure. The discrepancy remains
open for disposition.
[Validation and comparison](../../docs/coverage/c03/bilbo/REPORT.md)

The isolated XMage eligibility probe includes a card whose Adventure face
is an instant or sorcery and registers Bilbo’s exile effect for that cast.
The adapter exercised the Petty Theft cast and the Counterspell response in
both seats. All 58 tests passed, and 20 of 22 projections matched Rust.
The two remaining cases differ only in exile permission. XMage moves the
successfully resolving Adventure directly to its dedicated exile zone, so
Bilbo’s graveyard replacement never gets a competing choice. This probe
also leaves native filtering of the ineligible creature face to verify.

[Eligibility patch](../../tools/bilbo/xmage/adventure-eligibility.patch) ·
[Exact comparison](../../artifacts/r01-bilbo-adventure-CHqCXM/comparison.json)

The follow-up correction casts the Adventure face directly when the
permanent face is ineligible. Successful resolution registers Adventure
exile with XMage’s ordinary zone replacement chooser. The adapter verifies
that both effects are offered in each seat, exercises both answers, and
checks that countering the spell offers neither choice. Choosing Bilbo
exiles without Adventure permission. Choosing Adventure grants it.

All 58 XMage tests passed, including 36 unchanged originals. All 22
projections matched archived Rust and Forge exactly. Only the six Adventure
windows changed relative to the pristine XMage archive. The earlier attempts
preserve the adapter failures when it did not recognize the chooser labels.

[Resolution patch](../../tools/bilbo/xmage/adventure-eligibility-resolution.patch) ·
[Final comparison verifier](../../artifacts/r01-bilbo-chooser-QWyScq/verify.py)

## Steam Vents under Blood Moon

The Steam Vents comparison reproduces the Soporific Springs discrepancy
in both seats. Pinned XMage still offers the two-life payment. Rust and
pinned Forge enter Steam Vents untapped as a Mountain without that choice.
The shared correction is recorded under Registered Blood Moon entry and restoration below.
[Validation and comparison](../../docs/coverage/c03/steam-vents/REPORT.md)

## Ethereal Forager after source departure

Pinned XMage offers no linked cards after Forager leaves the battlefield
in response to its attack trigger. Rust and pinned Forge retain the
choice in both seats. The isolated XMage correction looks up the linked
delve cards using the source’s zone-change counter captured when the
trigger went onto the stack. All 17 adapter tests passed. The 12 corrected
projections exactly match the archived Rust and Forge projections, with
changes confined to the two source-departure windows.

[Correction](../../tools/ethereal-forager/xmage/linked-delve-source.patch) ·
[Comparison verifier](../../artifacts/r01-forager-source-nrj0OY/verify.py)
[Validation and comparison](../../docs/coverage/c03/ethereal-forager/REPORT.md)

## Registered Blood Moon entry and restoration

Casting the registered Blood Moon reproduces both prior life-choice
differences. In each seat, pinned XMage offers 2 life for Steam Vents
and 3 life for Soporific Springs. Declining preserves life and leaves the
entrant tapped. The paired below-threshold Mystic Sanctuary windows
also enter tapped in XMage, with no life choice. Rust and pinned Forge
enter all three untapped as Mountains, skip their printed entry text
and offer red mana. With three other Islands, all three engines enter
Sanctuary untapped under Blood Moon and omit its trigger.

The six XMage differences are confined to the first entry checkpoints.
Subtypes, ability restoration and fresh entry after removal agree in
the authored comparisons. The isolated XMage correction projects the
entering land through the existing type-changing effects before checking
whether it still has the printed entry replacement under CR 305.7 and
614.12. All eight authored projections now match Rust and Forge, with
changes confined to the six entry differences. The upstream regression
suite passed nine cases after two obsolete tapped-entry assertions were
updated in the isolated copy. Its pre-existing Madblind Mountain skip
remains. The first run and its setup crash are preserved separately.

[Correction](../../tools/blood-moon/xmage/prospective-land-entry.patch) ·
[Comparison verifier](../../artifacts/r01-moon-entry-SFvbCQ/verify.py)

The Harbinger runner uses the same correction. All six paired-seat
projections now match Rust and Forge, including both timestamp orders
with Blood Moon. All 15 executed XMage tests passed, with the same
Madblind Mountain skip. [Harbinger comparison verifier](../../artifacts/r01-harbinger-entry-tVitrk/verify.py)
[Validation](../../docs/coverage/c03/blood-moon/REPORT.md) ·
[Exact differences](../../docs/coverage/c03/blood-moon/comparison.json)

## Barrowgoyf optional mill with one card left

The archived Forge, XMage and Rust projections agree before damage and
through trigger placement in both seat orders. The choice is optional and
requires milling two cards. The pinned comprehensive rule 701.17b bars
choosing to mill more cards than remain in the library. Its partial-mill
instruction applies to mandatory milling.

Rust leaves Swamp in the library and the creature at 2/3. Both pinned
references mill Swamp, leaving an empty library and a 3/4. An exact check
against the archived raw projections confirmed those are the only
post-resolution differences in all four comparisons. The Rust result is
the rules expectation for these windows.

At Forge pin `75a77f431f`, the card script puts the choice on the
damage trigger. Its mill effect therefore runs without the `Optional`
parameter that enables the library-size check. At XMage pin
`688ee53a9a`, the triggered effect calls `millCards` unconditionally
after trigger confirmation. Its `optional` field controls the later
recovery choice. Both paths reach milling without checking the optional
mill's full amount against the remaining library.

The ticket-local corrected runs check the full amount before offering
the trigger choice. Forge and XMage each passed 14 paired-seat adapter
windows and four unchanged upstream tests. Both matched all current Rust
projections. Only the two short-library projections changed from each
pristine reference. The corrected adapters check that no optional mill
prompt appears in those windows. The pinned trees and archived raw
evidence were preserved.

[Corrected runner and patches](../../tools/barrowgoyf/) ·
Local comparison and failed attempts under
`artifacts/r01-corrected-optional-mill-P81iRF/`.

[Archived comparison](../../docs/coverage/c03/barrowgoyf/comparison.json) ·
[Pinned rules](../../data/rules/MagicCompRules-20261106.txt#L3420)

## Powder Keg upkeep trigger after sacrifice

In both seat orders the source leaves before its upkeep trigger
resolves. Under pinned rule 608.2d the player cannot choose to place a
counter on the absent permanent. Rust resolves without a choice. Forge
and XMage record a decline for the scripted response to the extra prompt.

The archived raw projections match exactly after accounting for the
single `upkeep.0.choice` field in each of the four comparisons. Cast,
activation, and final state all agree. This supports gameplay-state
parity for the tested decline path.

The headless `accept-absent` probe also accepted the extra prompt in both
seat orders on each pristine reference. All 40 native projections
matched the archived decline runs after changing only the recorded
answer in the four affected projections. Accepting therefore has no
observable game-state effect in these windows. Local logs and projections are under
`artifacts/r01-keg-accept-absent-MrkGn3/`.

The corrected reference copies skip the choice when a sole optional
counter effect requires its original battlefield source and that object
is gone. Forge and XMage matched all 20 archived Rust projections each,
including the absence of the prompt in both seat orders. Forge passed 20
tests and XMage passed 22, including its two unchanged upstream tests.
Local logs and the exact comparison are under
`artifacts/r01-keg-corrected-9UrWp0/`.

[Archived comparison](../../docs/coverage/c03/powder-keg/comparison.json) ·
[Pinned rules](../../data/rules/MagicCompRules-20261106.txt#L2805)

### Combined optional trigger corrections

The optional mill and absent-source counter corrections share a
trigger-resolution block in each reference. Use the merged patches
through the native runners' `combined` mode to exercise both changes
against the same source. All 78 test executions passed across four
suites. The 68 authored projections matched the individually corrected
runs exactly, including both mirrored prompt exclusions. Local logs,
patch hashes and the comparison are under
`artifacts/r01-combined-prompts-Ygzrou/`.

## Wail of the Forgotten private keep

The pristine Forge dig script reveals the kept card to the opponent
when its unrestricted card filter is present. The private-keep run
enables the dig effect's existing no-reveal option in an isolated
archive. It uses the same authored inputs and adapter as the pristine
run. The corrected Forge build passed all 18 tests, and all 18
projections match the archived Rust and XMage outputs. Compared with
pristine Forge, the only changes were the ten kept-card reveal
callbacks. No other decision or game-state field changed.

[Pristine comparison](../../docs/coverage/c03/wail-of-the-forgotten/comparison.json) ·
[Corrected runner](../../tools/wail-of-the-forgotten/run-native.sh).
Local comparison and build evidence are under
`artifacts/r01-private-dig-aSMqAR/`.

## Bitter Triumph preliminary cast offer

At two life with no other card in hand, neither additional payment is
available. In both seat orders XMage lists the cast, then rejects the
attempt. The archived native projections contain zero payment options
and identical initial and settled states. Rust and Forge omit the cast
from the outset.

An exact archive comparison confirmed that `cast_offered` is the only
difference in either seat order. The tested commit path agrees on
rejecting the action without mutation.

The corrected XMage preflight excludes the card being cast from its own
discard-cost candidates. All 22 native tests passed and matched the
archived Rust and Forge projections. The only differences from pristine
XMage were the two false cast offers. Local evidence is under
`artifacts/r01-discard-source-preview-0lgxsD/`.

[Archived comparison](../../docs/coverage/c03/bitter-triumph/comparison.json)

## Strategic Betrayal and Murktide Regent’s graveyard departure trigger

The pinned XMage build misses Regent’s trigger when Strategic Betrayal
exiles Regent and Ponder in the same move. The first isolated probe
enabled Regent’s lookback flag and reproduced the omission. The shared
event classifier also needed to recognize graveyard departures as
lookback events under rule 603.10a.

With both changes, XMage stacks one Regent trigger for Ponder in each
seat. All 16 headless tests and projections matched archived Rust and
Forge. Only the two simultaneous-departure projections changed from
pristine XMage. This comparison covers Strategic Betrayal’s authored
windows.

[Correction](../../tools/strategic-betrayal/xmage/graveyard-departure-lookback.patch) ·
[Comparison verifier](../../artifacts/r01-betrayal-trigger-MUfp4E/verify.py)

## Urza’s Bauble private random hand look

Forge’s generic random reveal sent the chosen card to both seats. XMage
showed it to the activator and separately told the hand owner which card
was seen. Rule 701.20e limits the look to the specified player.

The isolated corrections send the selected card only to the activator.
All six paired-seat windows matched archived Rust on game state and
verified card membership, observer cardinality, and the delayed draw.
Corrected-mode verification rejected each pristine delivery path. The
control comparison preserved the original four differing windows. Each
native engine samples independently in the multi-card case.

[Forge correction](../../tools/urzas-bauble/forge/private-look.patch) ·
[XMage correction](../../tools/urzas-bauble/xmage/private-look.patch) ·
[Corrected comparison](../../artifacts/r01-bauble-private-HOdNtm/corrected.json)

## Feed the Swarm destruction and life-loss order

Pinned XMage took the caster’s life before attempting destruction.
The isolated correction reads the permanent’s mana value, attempts
destruction, and then applies life loss. Indestructibility and
regeneration still allow the life loss, and an illegal target prevents it.

An event watcher captured the target’s zone at life loss. It changed
from battlefield to graveyard or exile in six seat-specific cases.
All 16 state projections in each run still match archived Rust exactly.
Both runs passed all 16 authored tests and retained the upstream
Ink-Treader skip.

[Correction](../../tools/feed-the-swarm/xmage/destroy-before-life-loss.patch) ·
[Event comparison](../../artifacts/r01-swarm-order-1KSLUb/comparison.json)

## Silent Gravestone graveyard target offers

XMage previously listed protected graveyard cards in its preliminary
menus, then rejected them at submission. The corrected reference checks
the graveyard targeting restriction while constructing the candidate
list, even before the relevant spell or ability is on the stack.
Non-targeting choices still bypass the targeting check.

All 12 authored XMage projections and both unchanged Relic originals
passed. The 12 state projections match pristine XMage, Rust, and Forge.
The raw candidate lists now match Rust throughout, closing the ten
differences in both seat orders while preserving the empty cases.

[Correction](../../tools/silent-gravestone/xmage/graveyard-target-offers.patch) ·
[Comparison verifier](../../artifacts/r01-gravestone-targets-KGGU1V/verify.py)
