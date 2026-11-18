# M07 fixed generic spell cost modifiers

Battlefield permanents with `StaticAbility::ModifySpellCost` can add or subtract
a fixed amount of generic mana from spells cast by any player, their controller,
or their opponent. The engine uses the source's current controller and effective
printed abilities. A source in another zone or one that has lost its abilities
contributes nothing. Multiple sources can contribute to the same cast.

The engine starts with the chosen mana or alternative cost, adds replicate
repetitions and applicable increases (including name taxes), then applies
reductions to the generic component down to zero. Fixed colored and colorless
requirements and hybrid and Phyrexian symbols keep their existing payment rules.
The final generic component must fit the existing `u16` cost model. The total
locks before any staged mana abilities run as specified by the pinned rules
118.7a and 601.2f–h.

An alternative that requires a nonmana payment starts with a zero mana base.
Any generic amount left after modifiers is paid in addition to the announced
nonmana cost. The same calculation applies to existing cast-without-paying
permissions. A cast whose locked mana cost is zero uses ordinary submission.
Replicate prompts report the affordable repetition limit and compute the exact
cost for a chosen count. The shared engine, desktop form and controlled policy
use that result.

Project-original fixtures exercise pooled and staged casts, including an
alternative that sacrifices its discount source during funding. They check that
rejected funding leaves the full snapshot intact. The Session fixture compares
the revision-bound query and submission with direct engine calls. Rules
recordings retain the announced payment, funding sources and order. The engine
fingerprint includes the modifier implementation and is checked by the rules
and match verifiers and included in the desktop worker protocol identity.

## Remaining M07 scope

Mana paid to activate an ability or to satisfy a resolving effect keeps its
existing cost rules. A spell cast during resolution uses the spell calculation.
Colored or colorless reductions, spell-quality and variable modifiers,
minimum-cost effects, dynamic additional costs and distinct pre-funding hybrid
announcements remain open. The [funding replacement continuation](FUNDING_REPLACEMENTS.md)
covers one bounded interactive sacrifice replacement and describes the remaining
funding cases.
The [staged payment report](STAGED_MANA_PAYMENT.md) records the existing live and
bot funding windows. Native desktop acceptance and the affected whole-card
qualification remain open. Earlier recordings and discrepancy dispositions are
retained against their original source.

[Validation receipt](cost-modifiers-receipt.json)

## Required colored and colorless increases

A public spell-cost source can now add a fixed required color or colorless
symbol in addition to generic changes. Cost calculation locks those increases
with the other spell modifiers. Generic reductions leave the required symbols
intact. Replicate applies required increases once to the combined announcement
and preserves the unmodified base for later repetition calculations.

The replicate regression compares the pooled and staged prompts for zero
through three repetitions, checks the maximum affordable count and verifies
that a two-repetition cast produces the same committed state and replay.
The headless validation log is in `artifacts/m07-required-cost-lcwwxu/test.log`.
Colored and colorless reductions, variable and spell-quality modifiers, and
minimum-cost effects remain open.

The alternative-cost regression confirms that returning a land still requires
the fixed colored and colorless increases when the source of both increases
is sacrificed during funding. It rejects an equal-size red-only allocation,
preserves the returned land's owner and the unspent pool, and verifies the
recorded funding sequence. Both complete replay files and their definitions
reproduced byte for byte. The logs, including the initial fixture failures,
are in `artifacts/m07-alternative-required-A5nhXE/`.

The Generalist Session fixture also funds required red mana alongside
land-return alternatives for a single-target spell and a divided-damage
spell. The Siege fixture compares its normal offer with the staged payment
query, then pays the named generic tax and two required red symbols through a
sacrifice replacement. The 11 focused tests and strict Clippy passed
headlessly. Logs and bot replay recordings are in
`artifacts/m07-required-hosts-tq9cCz/`.
