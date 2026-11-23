# Sudden Edict validation

Base revision `e9f2dc59`. Frozen Oracle identity
`b95f704d-96b9-437e-8c49-aba874139e12`.

The registered instant costs `{1}{B}`. Shared split-second metadata applies
while any spell with the keyword is on the stack. The existing cast and
nonmana-activation checks enforce the restriction in prompts and submissions.
Mana abilities and triggered abilities keep their normal paths. The targeted
player chooses a creature through the shared sacrifice prompt.

The Session fixture exercises self-targeting and opponent targeting in both
seat orders. It checks that a Channeler trigger can stack above Edict and
resolve, that mana is available while Edict remains on the stack, that Bolt
and Bauble are rejected atomically, and that the chosen creature token is
sacrificed. Bolt can be cast once Edict has left the stack.

Run `cargo test --locked --offline -p mtg-runner --lib sudden_edict` under the
shared build lock. Set `SUDDEN_EDICT_EVIDENCE_DIR` to an existing directory to
export strict replay recordings.

The live audit counts **162 of 745 selected identities** and **350 of 1,595
variants with complete definitions**. The newly complete variant is
`9d99994e115415a3fcb44db7a80dcce22fdde0404827e55f7f39dee124f16be7`.

The literal name search of pinned Forge and XMage test trees found no direct
matches. Authored native comparisons, indirect upstream applicability,
independent whole-card review, live desktop acceptance, production admission,
and A01 campaign qualification remain open.
