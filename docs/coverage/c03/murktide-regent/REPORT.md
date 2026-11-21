# Murktide Regent validation

Murktide Regent is registered for controlled play as a blue 3/3 Dragon
with mana cost `{5}{U}{U}` and mana value 7. At the `d7a255fb` base,
it raises frozen registry coverage from 88 to 89 of 745 identities and
brings 12 Izzet Delver variants from three missing definitions to two.
The 23 definition-complete variants are measured across both main decks and
sideboards. Whole-card qualification, production admission, and A01 campaign
qualification remain open.
[Oracle and variant audit](identity-a01.json) · [C03 card ticket](../../../../tickets/parallel-implementation/selected/card-7f993ac7-c2cd-413c-a106-2c051a77ebf6.md) · [A01](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Pinned Oracle clauses

| Clause | Implemented behavior and tested scope |
| --- | --- |
| Delve | The caster can spend one card from their graveyard per generic mana in the locked total. Increases and reductions apply before payment, and the two blue symbols require mana. Staged mana abilities can contribute newly sacrificed cards. The payment tests cover zero, partial and full delve, a paid generic tax, a discount, and the generic tax on a cast granted without its printed mana cost. |
| Flying | The ordinary combat prompt excludes a ground blocker and accepts Gilded Drake as a flying blocker. The paired native windows inspect flying among the entrant’s current abilities. |
| Counters as this creature enters | The entry replacement counts linked exile identities of instants and sorceries once per card. It excludes unrelated exile, cards that left exile and returned with another identity, and a later reentry of the same Regent. A countered Regent never enters and the paid cards stay exiled. Torpor Orb does not suppress the replacement. |
| When an instant or sorcery leaves your graveyard | Each matching card queues one ability on each eligible Regent, using the Regent’s controller and the card’s types before the move. Native windows cover another Regent paying delve and both targets of Tormod’s Crypt. The Rust rules tests also cover a move to hand during the controller’s opponent’s turn, control changes, simultaneous removal of the source, and the old trigger’s inability to add counters to a new Regent identity. |

The frozen card has one face, no targets, no deck-limit exception, and no
linked token definition. The generic cost changes for Sphere of Resistance and
Helm of Awakening are fixture definitions in Rust and printed cards in the
native engines. Other abilities of those cards are outside the comparison.
The relevant rules include CR 400.7d/j, 406.6, 601.2f–h, 603.2c, 603.10a,
607.2q, 614.1c/614.12, 702.9, and 702.66.
[Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt) · [Wizards release notes](https://magic.wizards.com/en/news/feature/modern-horizons-2-release-notes-2021-06-04)

## Session, desktop, and replay

Both seats use the normal creature announcement and payment query. The queries
leave the Session revision and game state intact. Tests reject repeated IDs,
cards outside the caster’s graveyard, excessive delve, shortage of blue mana,
overpayment, stale revisions, and wrong actors. A guessed hidden ID and a
nonexistent ID get the same rejection. The bot chooses instants and sorceries
first, then uses other cards only when necessary for the available pool. Its
existing search policy leaves damaging and sacrifice mana sources to the human.
The desktop AccessKit test selects delves and stages both Islands, preserves the
selection across payment previews, and submits through the existing action.
Both observers agree on public state and stack identity, and replay rejects a
changed delve payment.
[Rust Session windows](../../../../crates/mtg-runner/src/session/murktide_regent_tests.rs) · [Desktop form test](../../../../crates/mtg-desktop/tests/decision_forms.rs) · [Rules edge cases](../../../../crates/mtg-core/src/game/delve/tests.rs)

Two independent processes produced byte-identical output for all 10 Rust
projections and all 16 Session recordings. The rules, card, policy and replay
suites passed 619 tests. All 87 runner Session tests and 32 host and self-play
regressions passed. The historical P02B catalogue projection retained its
accepted bytes. All 20 desktop decision forms and nine staged desktop
regressions passed. The latter suite reported eight ignored cases.
Formatting and workspace Clippy passed. The selected-pool
freeze, the C03 generator’s 846 files, and 17 coverage tests verified after
the worktree received byte-identical copies of the two referenced local A01
audits.

## Pinned native comparison

The five authored windows each run with both casting seats. The projection
compares public graveyards and exile, mana spent, mana value, the number of
waiting Regent abilities on the stack, counters and flying at entry, and the
post-Crypt state where applicable. Forge matched Rust in all 10 windows.
XMage matched in eight. The remaining two are the same discrepancy in
opposite seats.

At the pinned XMage revision, Sphere of Resistance prevents the ordinary
playable list from offering the cast with two blue mana and six graveyard
cards. Rust and Forge both allow the six delves. XMage computes delve capacity
using the printed cost before the generic increase is applied to the
payability check. The first XMage attempt also undercounted native triggers
because the observer compared stack display text to the source name. The
revised observer reads the triggered ability and source card from the stack.
The first run and the refusal are preserved.
[Fixture](../../../../fixtures/murktide-regent/windows.json) · [Pinned engines](../../../../data/reference-engines.json) · [Comparison](comparison.json) · [Raw evidence](raw.tar.gz)

The pinned Forge originals mention the card in Monte Carlo deck rosters.
They supply no direct Murktide or delve assertions. XMage has no direct
Murktide original at its pin. Its upstream `DelveTest` manual payment,
automatic payment, AI play and cancellation cases exercise other cards and
its `PayDelveFromCommandZoneTest` covers a different casting permission.
The runner executes both original classes without source edits and preserves
their five passing tests as mechanic evidence.

## Remaining qualification

- R01 and C03 need independent adjudication of the XMage tax discrepancy
  before using that window as qualified cross-engine evidence. Broader
  applicability review across the upstream suites remains open.
- The supported casting path is a physical creature. Permanent spell-copy
  resolution, broader graveyard casting permissions, and unsupported cost
  setting effects remain separate engine work. The linked-exile departure
  boundary was exercised in Rust only.
- Packaged desktop play, manual accessibility acceptance, deck admission,
  and full-roster paired campaigns with sideboarding and resume remain open.
  No production qualification flags were promoted.

## Reproduce

Run from a checkout with the reference archives, offline Maven dependencies,
and Maven toolchain under the project root’s `.tmp`. Set
`MURKTIDE_REFERENCE_DEPS` if they are stored elsewhere.

```bash
run=$(mktemp -d /tmp/murktide.XXXXXX)
mkdir "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
MURKTIDE_PROJECTIONS="$run/rust" MURKTIDE_RECORDINGS="$run/recordings" \
  flock "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib murktide
flock "$lock" cargo test --locked --offline -j 2 -p mtg-desktop \
  --features gui-tests --test decision_forms murktide
tools/murktide-regent/run-native.sh forge "$run/forge"
tools/murktide-regent/run-native.sh xmage "$run/xmage"
python3 tools/murktide-regent/compare.py fixtures/murktide-regent/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
```

Native builds use isolated source copies and JVM homes. Graphical input stays in
the in-memory egui harness. The project’s Git-common lock serializes Cargo and
Maven. The comparison returns nonzero while any native discrepancy remains.
[Validation receipt](receipt.json) · [Test focus policy](../../../TEST_FOCUS_POLICY.md)
