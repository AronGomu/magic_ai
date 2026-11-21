# Unlicensed Hearse validation

Unlicensed Hearse uses shared Vehicle and Crew 2 rules and can exile zero,
one, or two target cards from the same graveyard. Its power and toughness
track cards still in exile linked to that object. A new battlefield object
starts with a fresh link.

The source registry audit finds 111 of 745 selected identities and
123 of 1,595 frozen variants with all main-deck and sideboard definitions.
This addition closes the last definition gap in two variants.
[Identity and roster audit](identity-a01.json)

After the delegate's storage failure, the integration run passed three core
Vehicle tests, four Hearse runner tests, all 37 offscreen decision forms,
and strict runner and desktop Clippy. The retry uses castable Worker
fixtures and imports the AccessKit test trait. The owned Session prompt keeps
its existing representation and explicitly allows the large enum variant.
[Integration log](../../../../artifacts/hearse-recovered-65ikeH/integration.log)

The recovered validation evidence includes the passing XMage suite, repeated
Rust projections and recordings, and the earlier failed checks.
[Recovered evidence](../../../../artifacts/hearse-recovered-65ikeH)

The Forge rerun passed. The comparison matched Rust against pinned Forge
and XMage for all 24 comparisons across 12 authored windows.
[Exact comparison](comparison.json) ·
[Forge adapter log](../../../../artifacts/hearse-recovered-65ikeH/forge-retry/adapter.log)

Independent whole-card review, live desktop acceptance, production admission,
and A01 campaign qualification remain open.
