# Mockingbird validation

Mockingbird supplies the last definition for one frozen Izzet Delver variant
with one main-deck copy and two sideboard copies. From `6b161bff`, the
registry rises from 109 to 110 of 745 selected identities. Complete main-deck
and sideboard definitions rise from 120 to 121 of 1,595 variants.
Mockingbird appears in the main decks of 113 frozen variants. One of those
also has two sideboard copies. [Frozen card ticket](../../../../tickets/parallel-implementation/selected/card-b9df2cdf-397c-458d-89cf-911568737ffa.md) ·
[Identity and roster audit](identity-a01.json)

## Frozen face and clauses

The frozen definition is a blue 1/1 Creature — Bird Bard with mana cost
`{X}{U}` and mana value 1 outside the stack. It has one face and no deck-limit
exception. The two paragraphs below are quoted from the frozen card ticket.
[Frozen Oracle object and paragraph hashes](identity-a01.json)

> Flying
>
> You may have this creature enter as a copy of any creature on the battlefield with mana value less than or equal to the amount of mana spent to cast this creature, except it's a Bird in addition to its other types and it has flying.

- **Casting.** Choose X before funding at ordinary creature timing. The
  shared payment path locks the total, including increases and reductions,
  and consumes the exact allocation. Public stack mana value is `1 + X`.
  The entry replacement reads the amount the spell actually spent. A free
  cast forces X to zero and may still spend mana on a tax. An uncast entry
  uses a zero limit. The ordinary bounded bot uses X = 0 and declines the
  optional copy.
- **Entry choice.** The entering controller may decline or choose a
  battlefield creature within the paid limit, regardless of the template's
  controller. The controller sees the choice during entry. With an empty
  candidate list, the permanent enters directly. The ability creates no
  target and no triggered ability. A template can leave or change before
  the spell resolves. Other entrants in the same entry batch are outside the
  candidate list. Copied entry triggers are handled by the ordinary trigger
  rules.
- **Copiable values.** The choice captures the effective definition and its
  own copy additions. Bird and flying become part of the new object's
  copiable values. Its physical card, owner, and controller are independent of
  the template and its token status. The capture excludes temporary effects
  and counters. A copied transformed back face has mana value zero. When
  Mockingbird changes zones, its new identity has the printed Bird Bard face
  and no previous copy provenance.

Rule pins include CR 107.3a–b, 115.10a, 202.3b, 202.3e, 400.7d, 601.2b,
601.2f–h, 603.6a, 614.1c, 614.5, 614.12, 616.1c, 616.1f, 702.9b,
707.2–3, 707.5, and 707.9a–b.
[Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Paired native windows

| Window | Announced X | Mana paid | Result |
| --- | ---: | ---: | --- |
| Exact blue | 0 | 1 | Copy the opponent's Delver of Secrets, adding Bird and flying |
| Sphere of Resistance | 0 | 2 | Copy the opponent's Dauthi Voidwalker, retaining shadow |
| Sapphire Medallion | 1 | 1 | Copy Delver of Secrets. Dauthi Voidwalker is outside the range |
| Optional decline | 1 | 2 | Enter as the printed 1/1 flying Bird Bard |
| Artifact creature | 0 | 1 | Copy Ornithopter, retaining its Artifact type and Thopter subtype |

Forge and XMage each ran all ten authored windows. All 20 native projections
matched Rust. The shared fields include the on-stack X, mana value, mana paid
and target count, the available templates when copying is accepted, and the
entrant's name, owner, controller, stats, subtypes, flying, shadow, artifact
type, token and tap status, mana value, and counters. For the decline, both
native engines record the optional decision and final state. The Rust test
also asserts the candidate set before declining. Rust models the two native
cost modifiers with fixture-only definitions scoped to the blue creature
cast. [Paired fixture](../../../../fixtures/mockingbird/windows.json) ·
[Reference pins](../../../../data/reference-engines.json) · [Comparison](comparison.json)

The exact-name search found a Forge Vintage simulation deck list and zero
XMage tests. Broader upstream applicability review remains open. The retained
attempts include a Forge adapter assertion about its hand-to-stack timestamp
and an XMage adapter compile failure under Java 8.
[Raw evidence](raw.tar.gz)

## Rust replay and headless forms

Session tests cover both seats with ordinary staged decisions, paid and
unpaid mana, free casts with and without a tax, actor-only prompts, invalid
choices that leave the game unchanged, response-time changes to the template
list, optional decline, and Stifle's target restriction. They also cover
copied entry triggers, ward and Torpor Orb, Ghost Vacuum's simultaneous
uncast entry, transformed Delver, copying an existing copy through the shared
entry path, and restoring the physical face on bounce and recast. A token
template produces a physical nontoken copy, whose added flying is checked by
the legal blockers prompt. Two runs at `abccc496` produced ten byte-identical
projections and 26 byte-identical recordings. The runner CLI verified both
observers at 498 checkpoints in the ordinary-registry recordings. Six
additional runs with fixture definitions verified both observers in process.
[Session tests](../../../../crates/mtg-runner/src/session/mockingbird_tests.rs)

The desktop test uses local AccessKit events in an in-memory egui
harness. It opens the creature announcement, chooses X, drafts both mana
sources, enables payment only when funded, and submits a legal copy or a
decline in each seat. An expensive creature and a hidden card have no copy
control. Cargo and pinned native builds use the Git-common build lock. The
Java adapters run with headless AWT and isolated Java homes. Display and
session endpoints were unset, and no host desktop input, focus, or workspace
was used. [Headless forms](../../../../crates/mtg-desktop/tests/decision_forms.rs) ·
[Test focus policy](../../../TEST_FOCUS_POLICY.md) · [Validation receipt](receipt.json)

The S02 freeze, all 846 generated C03 files, the A01 generated block, both
earlier A01 gap audits, and 94 archived runtime source hashes verified.
The workspace libraries and focused runner and replay suites passed 630
tests. All 36 headless decision form tests and strict Clippy passed.
[Identity audit](identity-a01.json) · [Validation receipt](receipt.json)

## Remaining qualification gates

Independent C03 card and shared-mechanic review, broader original-case
applicability, and P03 live desktop acceptance remain open. Shared copy work
still owns face-down values, copied permanent spells, and templates that need
a fresh name or attachment choice. A paid-cast receipt currently belongs
to the variable creature path. An unrelated fixed-cost spell that gains this
ability from an external entry copy still needs shared support for that
interaction. Production admission of the newly definition-complete variant
requires card, deck and sideboard review. A01 still requires paired full
matches, sideboarding, worker-count parity, and resumed campaign equivalence.
[A01 acceptance](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

```bash
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/mockingbird.XXXXXX")
mkdir "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
MOCKINGBIRD_PROJECTIONS="$run/rust" MOCKINGBIRD_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -j 3 -p mtg-runner --lib mockingbird
flock -x "$lock" cargo test --locked --offline -j 3 -p mtg-desktop --features gui-tests --test decision_forms
tools/mockingbird/run-native.sh forge "$run/forge"
tools/mockingbird/run-native.sh xmage "$run/xmage"
python3 tools/delver/compare.py fixtures/mockingbird/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/mockingbird/audit.py "$run/identity-a01.json"
python3 tools/freeze_selected_pool.py --verify data/selected-pool/frozen
python3 tools/generate_c03_backlog.py --verify
python3 tools/verify_coverage_reconcile.py --mode historical
```

The historical verifier reads the archival evidence from the primary
checkout. The Rust tests with extra fixture definitions verify replay
in process using those definitions. The ordinary-registry recordings also
support the runner's `rules-verify` command.
