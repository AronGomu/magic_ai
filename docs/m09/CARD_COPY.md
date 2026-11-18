# M09 card copies cast during resolution

From main `f7995ec4`, the generic `CopyCardAndMayCast` effect copies one
supported instant or sorcery card in the specified public graveyard or exile
zone. The instruction form takes the same zone and identity. The copy starts
in that zone, with a fresh identity owned by the resolving controller. If the
original leaves before the targeted effect resolves, the effect creates
nothing.

The resolving controller can decline or announce a cast of the offered
identity. The window supplies origin and timing permission to the ordinary
cast paths. It supports targeted, modal, divided-damage, replicate and
untargeted announcements. It can waive the printed mana cost. Taxes and
replicate costs still apply, and the engine enforces the ordinary rules for
alternative and Phyrexian costs where those choices are supported. Modal
and untargeted announcements use their ordinary mana-only payment shapes.
The staged mana payment contract previews a
locked cost and commits its mana abilities with the cast. Declining or
abandoning a draft leaves the proposed mana abilities uncommitted.

A cast moves the temporary card to a fresh stack identity and records the
ordinary cast counters, colors, cost choices and triggers. Ward uses that
stack identity. The producer continues resolving. Trigger placement and
state-based actions wait for the resolution to finish. Declined copies and
copies leaving the stack cease at the state-based-action check. The original
physical card retains its own identity. A spell copy placed directly on the
stack through the prior M09 path retains its separate identity and skips
casting.

The rules recording schema is 57 and the case schema is 5. The actor receives
the typed resolution prompt through the shared host. The desktop form uses
the existing cast and staged funding controls. The generalist declines the
optional cast.

This slice uses CR 112.1b, 112.2a, 400.7, 601.2, 608.2g, 704.4, 704.5e and
707.12 from the [local rules pin](../../data/rules/MagicCompRules-20261106.txt).

## Scope still open

Private-zone templates, multiple copies in one offer, copy-of-a-card
templates, permanent cards and spells that become tokens, ability copies,
unsupported face forms, and interactions beyond the current characteristics
and ordinary spell model remain open. The earlier M09 native comparisons and
skipped-copy dispositions remain in the [stack-copy report](STACK_COPY.md).
Fresh native copies of these project-original fixtures, interactive desktop
acceptance, and card or deck qualification remain separate obligations.

## Validation

Seven project-original tests cover six rules recordings and host prompts
for both seats. The frozen test executable reproduced all recordings and
host observations byte for byte. The five earlier stack-copy recordings
matched every field except the recording schema and engine source hash.
The older `m04_session` Ward assertion expects a standalone mana
activation and fails at the same line on the base and tested source.
The validation retained that result and scoped the Session run to the
atomicity check after stopping the broader B01 run.

The [receipt](card-copy-receipt.json) records the headless core, replay and
host runs, formatting, strict Clippy and serial BUILD release. The desktop
form was compile-checked. Runtime checks used no display, desktop workspace
or global input, following the [test focus policy](../TEST_FOCUS_POLICY.md).
