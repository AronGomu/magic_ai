# M09 permanent copy provenance

From main `a95b4e79`, a targeted ability can make its battlefield source
a copy of another supported permanent. The ordinary trigger and targeting
paths announce the template, bind the choice to the ability's stack identity,
and recheck target legality on resolution. The source must still be the same
battlefield object. The effect captures the template's current copiable
definition and back-face status when it resolves. Each capture survives
later changes to the template and its departure.

The same capture and application code serves entry replacements. A public
copy carries its immediate template ID and either the entry replacement ID
or the source and stack ability IDs. The physical card or token, owner,
controller, object identity, and its own counters and Class level survive an
in-place copy. An existing exchange of control continues to apply, including
to the other permanent after the copied source leaves. A copy does not inherit
the template's controller, token status, counters, Class level or effects
modifying its live characteristics. The copied definition can grant printed
abilities and Class level bars. Static effects from those abilities use the
copy timestamp when it is later than the object's own timestamp.

A copy made on the battlefield is not an entry event. A permanent entering
as a copy still uses the copied entry abilities. A zone move gives the card a
fresh identity, clears copy provenance and counters, resets its Class level,
and restores the original front and owner control. Both seats see public
provenance. Hidden-zone objects retain the ordinary visibility rules. A
supported physical back face keeps its front identity underneath the copy.
Copied back-face values include the registered color indicator and have mana
value zero.

These boundaries use CR 400.7, 608.2b, 611.2a, 613.7a–b, 707.2–5, 707.8
and 717.2b in the [local rules pin](../../data/rules/MagicCompRules-20261106.txt).
Rules recording schema 58 binds provenance and resulting observations for
both seats. The case schema stays at 5.

## Open scope

The supported templates are creatures, creature fixtures, creature tokens,
artifacts, enchantments, Equipment and Classes without a chosen-name entry
ability. The in-place ability is limited to sources in that same set.
Temporary copies, general copy-effect layering and dependencies, copy
exceptions and linked choices, unsupported permanent types and face forms,
ability copies, and permanent spells that become tokens remain open.

The project-original exchange case establishes control persistence through
a copy and its departure. The upstream-disabled Gilded Drake case remains
pending exact-original translation and native comparison. The original
divided multi-damage obligations, replicate raw-container discrepancy,
authoritative-zone diagnosis and historical seals retain their prior
dispositions. Interactive desktop acceptance and card or deck qualification
remain open. See the [stack-copy report](STACK_COPY.md), [card-copy
report](CARD_COPY.md), [entry-copy report](../m05/ENTRY_COPY_FACE.md) and
[face-identity report](../m03d/FACE_IDENTITY.md).

## Validation

Four project-original tests produce five rules recordings. They cover
exchange persistence, independently retained recipient counters and
continuous effects, static-effect timestamp ordering, Class levels, copy of
a copy, physical back-face recovery, and source or template departure in
response. Each recording verifies after serialization, and changing the
public template provenance in either seat's view causes verification to fail.
The frozen fixture executable reproduced all five recordings byte for byte.
The earlier M09 stack-copy and card-copy suites reproduced all 11 rules
recordings with changes limited to the schema and engine source hash. Both
card-copy Session traces matched byte for byte.

The [receipt](permanent-copy-receipt.json) binds the tested source, pins,
commands, executable and recordings. It retains the initial run that found
a missing static-effect slot before the first layer evaluation after a copy.
It also retains the first all-target Clippy run, which found an entry-copy
unit fixture still constructing the retired capture type. Headless validation used no display, desktop workspace or global input,
following the [test focus policy](../TEST_FOCUS_POLICY.md). The desktop
GUI was compile-checked with strict Clippy.
