# M09 activated and triggered ability copies

Starting from main `d5b73dec`, `CopyAbility` targets a live object-sourced
activated or triggered ability through the ordinary announcement and
resolution paths. The same resolution instruction can copy that stack
identity from an instruction sequence. If the template leaves before the
producer resolves, the producer creates zero copies. An existing copy can
serve as the template for a further copy.

Each copy receives a fresh stack identity under the producer's controller.
It retains the template's activated or triggered kind, instructions or
targeted effect, and original source object ID and source card. Targeting and
damage use that object's current qualities while it is present and its
recorded last-known qualities after it leaves the battlefield. The copy's
controller governs its target choices and resolution decisions. The original
source remains the object that deals any source-attributed damage.

The shared `CopyTarget` prompt offers optional retargeting for each copy of
an ability that already has a single target. Keeping the original target is
valid even after it becomes illegal. Choosing a new target uses the shared
targeting and protection checks and the supported ability-specific target
restrictions. Ward attaches to the copy's stack identity. Untargeted copies
go directly onto the stack. A copy can resolve after the template is
countered, or be countered independently. Both abilities cease when they
leave the stack. Copy placement spends no activation or casting costs and
dispatches no activation, cast or original trigger event. Effects that
occur when the copy resolves still follow the ordinary rules.

This slice uses CR 113.7a, 608.2b/h/n, 702.21a and 707.10/707.10b/707.10c
from the [local rules pin](../../data/rules/MagicCompRules-20261106.txt).
Rules recording schema 59 captures the stack identities, inherited source,
choices and observations. The case schema stays at 5.

## Open scope

Player-source triggers, mana abilities, adding targets to zero-target
announcements, multi-target and modal ability retargeting, unmodeled
activation-cost choices and linked abilities remain outside this slice.
Permanent spell copies that become tokens, granted replicate and broader
face, characteristic and copy-layer interactions remain open. See the
[spell stack-copy](STACK_COPY.md), [card-copy casting](CARD_COPY.md) and
[permanent-copy provenance](PERMANENT_COPY.md) reports for earlier scope.

The new fixtures are project originals. Fresh native copies of those
fixtures, the exact upstream-disabled Gilded Drake case, the seven
divided multi-lifelink cases and interactive desktop acceptance remain
pending. The retained raw replicate discrepancy and authoritative-zone
diagnosis keep their historical dispositions. Card and deck qualification
remain separate.

## Validation

The four project-original tests produce six rules recordings. They cover
cross-controller loyalty copies using live or last-known color, payment of
the original loyalty cost, a countered original, illegal inherited targets,
Ward against a copy, a copy of a copy, a template countered before copying,
and separate library search choices after a single fetch activation.
The frozen fixture executable reproduced all six recordings byte for byte.
The earlier M09 suites reproduced all sixteen recordings with changes
limited to the schema and engine source hash. Both card-copy Session
traces matched byte for byte. The run passed 350 core, replay and runner
tests, formatting, strict workspace all-target Clippy with the desktop
GUI feature, and the runner build.

See the [validation receipt](ability-copy-receipt.json) for tested source,
rule and Oracle pins, command outcomes and preserved recordings. Headless
execution unset the display and runtime environment variables and used
no desktop workspace changes, focus changes or global input, following the
[test focus policy](../TEST_FOCUS_POLICY.md).
