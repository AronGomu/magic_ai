# End of the Hunt validation

End of the Hunt adds one compiled definition from base `83116a8c`, bringing
registry coverage to 155 of 745 frozen identities. The roster still has 340
of 1,595 variants with complete definitions. Two Hogaak Tempo variants each
run two copies in the sideboard and now need only one sideboard copy of
Shredder's Technique. Both exact 60/15 lists reached that missing definition
in the headless development preflight. The compiled catalogue and frozen
lists project 343 complete variants once both definitions are present, two
that need both cards and one that needs only Shredder's Technique.
[Compiled roster and exact variant IDs](identity-a01.json) · [Preflight results and commands](receipt.json)

## Frozen face and rules

The frozen identity is `74b8182e-54be-444a-97b1-84fc5fd3c290`. It has one
face and one rules paragraph. The normal casting path enforces the printed
`{1}{B}` and sorcery timing. The caster targets one opponent, even when
that player controls zero creatures or planeswalkers. The engine rechecks
that target on resolution. The ranked choice belongs to the targeted player
and uses the current controller, types and mana values of their battlefield
objects. A tie offers every tied creature and planeswalker. During the
choice, neither seat has priority.
[Frozen owner ticket](../../../../tickets/parallel-implementation/selected/card-74b8182e-54be-444a-97b1-84fc5fd3c290.md) · [Rule and Oracle pins](identity-a01.json)

Ranking reuses the query that Flare of Malice uses. The choice routes
one permanent through the shared exile event. A card receives a new zone
identity and a token ceases to exist after leaving the battlefield. Direct
exile leaves the graveyards intact and skips the dies trigger of Guardian
Automaton. The spell itself follows the usual zone-move rules, including
Leyline of the Void's graveyard replacement. The spell has no additional
or alternative cost, generated objects, private reveal, or instructions
that move multiple permanents together.
[Card registration](../../../../crates/mtg-cards/src/spells_tokens_family.rs) · [Shared resolution](../../../../crates/mtg-core/src/game/resolution.rs)

## Both-seat comparisons

| Window | Verified outcome |
| --- | --- |
| Planeswalker over creature | Only Kaito qualifies over the lower-value creature. |
| Creature and planeswalker tie | Both candidates are offered. The two windows submit each candidate in turn. |
| Direct exile and indestructible | The highest-value Guardian Automaton or Darksteel Gargoyle goes to exile. Life totals and seeded graveyard objects stay put. |
| Token and creature land | A Fish token is eligible at mana value zero and ceases to exist after exile. Dryad Arbor ties with it and can be chosen. |
| No eligible permanent | The legal opponent stays targeted and the spell finishes without an exile choice. |
| Removal in response | Lightning Bolt removes the initial maximum. The remaining creature is chosen when End of the Hunt resolves. |
| Player hexproof in response | Veil of Summer makes the sole target illegal and the spell leaves the stack without an exile choice. |
| Higher enchantment and replacement | The higher-value Leyline stays outside the creature and planeswalker set. The chosen permanent and the spell go to exile in their respective zone events. |

Forge and XMage each matched Rust in all 22 authored comparisons across
the 11 windows.
The normalised public projections capture cast legality and payment, the
response boundary, the affected player's available choice, both players'
public zones and life, and the final stack. Each native adapter also
checks zone-change identity in the engine's own representation.
[Comparison projections](comparison.json) · [Window inputs](../../../../fixtures/end-of-the-hunt/windows.json)

The pinned test trees contain zero direct originals for End of the Hunt.
The unchanged Forge original exercises rejecting an unavailable target
before paying for a spell. The unchanged XMage original exercises Veil of
Summer protecting a player from a black planeswalker ability. The authored
windows cover the printed sorcery and the in-response interaction specifically.
[Original case names and revisions](comparison.json) · [Native XML and discovery logs](raw.tar.gz)

## Session, replay, and isolation

Both seats exercised staged human and bot casts and the affected player's
mandatory choice. The Rust-only recordings also cover a Gilded Drake
control exchange, rejection during the opponent's turn and on an occupied
stack, and a Counterspell response. Invalid mana, wrong actors, stale
submissions, wrong zones, and below-maximum selections left the snapshots
and both Session frames intact.
[Session test cases](../../../../crates/mtg-runner/src/session/end_of_the_hunt_tests.rs)

Two runs produced byte-identical recordings, projections, and tamper
fixtures. Both stock readers verified all 30 recordings. The desktop reader
compared 352 permitted perspectives across 176 checkpoints, including
actor-only resolution prompts and raw actions. Both readers rejected all
eight mutations of selected IDs, actors, candidate sets, and observations.
The in-memory desktop form tests verified the two-seat radio selection
and required an eligible choice before enabling Exile.
[Strict replay summary](replays.json) · [Desktop form test](../../../../crates/mtg-desktop/tests/decision_forms.rs)

All Cargo and Maven builds used the exclusive Git-common
`magic-ai-serial-build.lock`. The replay readers, development preflight,
and native engines ran headlessly with display and session endpoints cleared
and private runtime paths. The egui forms used application-local AccessKit
input in memory. The archive retains the Forge timestamp assertion and the
XMage Java 8 compilation failure from the draft harnesses, plus the corrected
runs.
[Test focus policy](../../../TEST_FOCUS_POLICY.md) · [Run receipt](receipt.json) · [Raw evidence](raw.tar.gz)

Workspace library tests, targeted integration suites, formatting, and
all-feature Clippy passed. The coverage checks verified 846 generated C03
files, the frozen selection, and 94 historical source bindings. The frozen
input files, previous evidence and the generated A01 dependency section
match the base commit.
[Preservation and regression results](receipt.json)

## Open qualification

- The C03 owner still needs independent whole-card and integration review.
  Current-control exchange, sorcery timing and Counterspell were exercised in
  Rust. The paired native comparisons cover the windows listed above.
- P03 and desktop acceptance still require a live human session.
- The Hogaak Tempo deck owner still needs the combined catalogue and deck
  review. Production admission and A01/B02 paired campaigns, including
  exact sideboarding, worker-count parity and resumed-trace equivalence,
  remain open.

[C03 owner](../../../../tickets/parallel-implementation/selected/card-74b8182e-54be-444a-97b1-84fc5fd3c290.md) · [Hogaak Tempo deck gate](../../../../tickets/parallel-implementation/selected/deck-10.md) · [A01 campaign gate](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

The merge preview with Shredder's Technique at `0dc75a3e` found a conflict
in the live literal catalogue guard. The combined guard needs 199 literal
registrations and the compiled size assertion needs 202 definitions.
Combined build and runtime verification remains with integration.
[Merge preview and catalogue hash](receipt.json)

## Reproduce

Use the source commits and pins in the receipt. The native runner defaults
to the pinned reference clones and offline Maven cache in the primary
checkout's `.tmp`. Historical guard inputs in `artifacts/` and
`.tmp/references/xmage` are read-only inputs.

```bash
run=$(mktemp -d /var/tmp/hunt-validation.XXXXXX)
tools/end-of-the-hunt/run-rust.sh "$run/rust"
tools/end-of-the-hunt/run-native.sh forge "$run/forge"
tools/end-of-the-hunt/run-native.sh xmage "$run/xmage"
python3 tools/end-of-the-hunt/validate.py compare "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
