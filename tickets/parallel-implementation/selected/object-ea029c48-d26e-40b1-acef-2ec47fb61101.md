# C03 object — Insect

Status: proposed; implementation and whole-card qualification remain unproven.

Nonplayable semantic dependency definition; never admit as a deck entry on this ticket.

Oracle identity: `ea029c48-d26e-40b1-acef-2ec47fb61101`. Definition hash: `745eca628affd7bc0aa20a5a34fddecdddc1da933b206401b853d69a1a5bdc5c`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../../docs/coverage/c03/backlog.json), key `identities.ea029c48-d26e-40b1-acef-2ec47fb61101`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Pinned faces and abilities

```json
[
  {
    "cmc": 0.0,
    "color_identity": [
      "B",
      "G"
    ],
    "colors": [
      "B",
      "G"
    ],
    "keywords": [],
    "layout": "token",
    "mana_cost": "",
    "name": "Insect",
    "oracle_text": "",
    "power": "1",
    "toughness": "1",
    "type_line": "Token Creature — Insect"
  }
]
```

## Existing evidence and missing work

```json
{
  "bounded_evidence": {
    "mechanic_review": null,
    "mechanics": null,
    "remaining_interactions": null,
    "tests": null,
    "validation": null
  },
  "existing_test_bindings": {},
  "implementation": "required_definition_not_implemented_or_audited",
  "missing_implementation_and_tests": {
    "per_ability_tests": [],
    "status": "downstream C03/A01 work, not an S02 freeze blocker",
    "whole_card_qualification": "not established; all abilities and integration require downstream validation"
  }
}
```

## Acceptance criteria

- [ ] Audit every exact face/paragraph, keyword rule and exception in the linked row against the active checkpoint; reuse bounded evidence without broadening its scope. Disposition all upstream original cases and remaining interactions.
- [ ] Implement only demonstrated gaps after shared owners land; cover exact costs/targets/permissions/timing, zone identity, replacements, continuous effects, simultaneous events and generated objects. Explicitly justify nonapplicable cases.
- [ ] Compare authored and applicable original native intermediate states and decisions; verify ordinary bot/human choices, illegal-choice atomicity, both permitted observations, hidden data and deterministic replay.
- [ ] Publish fresh ticket-local source/build/rules/Oracle/reference pins, test dispositions, preserved failures and reviewed integration evidence before any promotion. No definition/family test alone grants whole-card qualification.
- [ ] Verify characteristics/lifecycle using admitted test fixtures; producer/back references do not create new playable cards. Consumer tickets own complete linked gameplay qualification.

## Blocked by

- [p01-reconcile-card-implementation-and-qualification-coverage](../p01-reconcile-card-implementation-and-qualification-coverage.md)
- [p02a-expand-deterministic-family-registration-alongside-current-registration](../p02a-expand-deterministic-family-registration-alongside-current-registration.md)
- [p03-verify-shared-decision-contracts-across-headless-and-live-play](../p03-verify-shared-decision-contracts-across-headless-and-live-play.md)
- [r01-resolve-retained-cross-engine-rule-disagreements](../r01-resolve-retained-cross-engine-rule-disagreements.md)
- [mechanic-definitions-and-characteristics](mechanic-definitions-and-characteristics.md)
