# C03 card — Ocelot Pride

Status: proposed; implementation and whole-card qualification remain unproven.

Selected playable identity.

Oracle identity: `b4ce2c8f-a19c-461e-8a2e-0ec2bd3ebca3`. Definition hash: `430fcd97b0252895c3b555615443d5b84525df1daf16ec8212f9796caca122c6`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../../docs/coverage/c03/backlog.json), key `identities.b4ce2c8f-a19c-461e-8a2e-0ec2bd3ebca3`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Pinned faces and abilities

```json
[
  {
    "cmc": 1.0,
    "color_identity": [
      "W"
    ],
    "colors": [
      "W"
    ],
    "keywords": [
      "Lifelink",
      "Ascend",
      "First strike"
    ],
    "layout": "normal",
    "mana_cost": "{W}",
    "name": "Ocelot Pride",
    "oracle_text": "First strike, lifelink\nAscend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)\nAt the beginning of your end step, if you gained life this turn, create a 1/1 white Cat creature token. Then if you have the city's blessing, for each token you control that entered this turn, create a token that's a copy of it.",
    "power": "1",
    "toughness": "1",
    "type_line": "Creature — Cat"
  }
]
```

## Existing evidence and missing work

```json
{
  "bounded_evidence": {
    "mechanic_review": "pending",
    "mechanics": [],
    "remaining_interactions": [],
    "tests": [],
    "validation": "unverified"
  },
  "existing_test_bindings": {},
  "implementation": "unsupported",
  "missing_implementation_and_tests": {
    "per_ability_tests": [
      {
        "families": [
          "continuous-replacement-and-prohibition",
          "definitions-and-characteristics",
          "generated-copy-faces-and-outside"
        ],
        "paragraph_id": "93d03bd2ecb5a7fc9ceca5ee682dbffc243514d53196f822dce5f42a5acdb6b1",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      },
      {
        "families": [
          "combat-life-damage-and-counters",
          "continuous-replacement-and-prohibition",
          "definitions-and-characteristics",
          "generated-copy-faces-and-outside",
          "triggers-activation-and-linkage",
          "turn-control-random-and-game-end"
        ],
        "paragraph_id": "84defbd1f077ad92f85f0195758205694f814d4def3981d54544d128d4254b4d",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      },
      {
        "families": [
          "combat-life-damage-and-counters",
          "definitions-and-characteristics"
        ],
        "paragraph_id": "49224cfb4945bbde2c7bebb6130c619b65ff3a67bdc5b6519a2175227e536e6e",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      }
    ],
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

## Blocked by

- [p01-reconcile-card-implementation-and-qualification-coverage](../p01-reconcile-card-implementation-and-qualification-coverage.md)
- [p02a-expand-deterministic-family-registration-alongside-current-registration](../p02a-expand-deterministic-family-registration-alongside-current-registration.md)
- [p03-verify-shared-decision-contracts-across-headless-and-live-play](../p03-verify-shared-decision-contracts-across-headless-and-live-play.md)
- [r01-resolve-retained-cross-engine-rule-disagreements](../r01-resolve-retained-cross-engine-rule-disagreements.md)
- [mechanic-combat-life-damage-and-counters](mechanic-combat-life-damage-and-counters.md)
- [mechanic-continuous-replacement-and-prohibition](mechanic-continuous-replacement-and-prohibition.md)
- [mechanic-definitions-and-characteristics](mechanic-definitions-and-characteristics.md)
- [mechanic-generated-copy-faces-and-outside](mechanic-generated-copy-faces-and-outside.md)
- [mechanic-triggers-activation-and-linkage](mechanic-triggers-activation-and-linkage.md)
- [mechanic-turn-control-random-and-game-end](mechanic-turn-control-random-and-game-end.md)
- [object-5ae6251d-cef9-4fb7-bdcd-e870a062f042](object-5ae6251d-cef9-4fb7-bdcd-e870a062f042.md)
- [object-73d60ab9-1c38-4592-a5b5-ab84788bcc84](object-73d60ab9-1c38-4592-a5b5-ab84788bcc84.md)
