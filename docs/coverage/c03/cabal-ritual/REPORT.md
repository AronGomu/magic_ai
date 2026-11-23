# Cabal Ritual

The registered instant costs `{1}{B}`. It uses the shared conditional
resolution and fixed mana instructions. It adds three black mana if
the spell's controller has fewer than seven cards in their graveyard and
five otherwise. The condition reads the graveyard before the resolving
spell moves there. It counts cards regardless of card type.

The paired-seat Session scenarios exercise six and seven cards in the
controller's graveyard, a Bauble sacrifice that raises the count to
seven, and a Tormod's Crypt activation that removes threshold before
resolution. The opponent starts with seven cards to distinguish whose
graveyard counts. Both observers verify the resulting mana pools.

```sh
mkdir -p artifacts/cabal-ritual-replays
CABAL_RITUAL_EVIDENCE_DIR="$PWD/artifacts/cabal-ritual-replays" \
  flock "$(git rev-parse --git-common-dir)/magic-ai-serial-build.lock" \
  cargo test --locked --offline -p mtg-runner --lib ritual
```

Cabal Ritual is present in five frozen variants. The source audit counts
174 of 745 selected definitions and 360 of 1,595 definition-complete
variants. Frozen admission records zero accepted variants. The audit ran
under `artifacts/cabal-ritual-EbRS8e`, alongside the initial compiler
failure that identified the continuous evaluator's exhaustive condition
match. The corrected run is under `artifacts/cabal-ritual-OaHVxb`.

Native response-time comparisons, live desktop acceptance, independent
review, and production qualification remain open.

## Generalist sequencing

The Generalist recognizes the same-color threshold branches from the
registered instructions. It uses the controller's public graveyard
count to project output and considers a follow-up creature or
planeswalker in its own main phase. The engine still rechecks
threshold when the spell resolves.

Both seats held Cabal Ritual at six cards when the only follow-up
cost five mana. At seven, both staged the Ritual cast and spent
all five black mana on the fixture creature. The four sequencing
recordings and eight rules recordings verified. The validation
logs and recordings are under `artifacts/cabal-ritual-generalist-EfzCkw`.

This heuristic considers a single follow-up. It does not forecast a
response that changes the graveyard or plan chains of mana spells.

## Desktop staged payment

The in-memory desktop form opens Cabal Ritual from priority, stages
Swamp and Island, and confirms the fixed `{1}{B}` payment. The preview
leaves the game untouched. The committed pool is empty while the spell
is on the stack, then shows three or five black mana at the six- and
seven-card boundaries in both seats.

All 73 decision-form tests passed with display and compositor variables
unset and app-local AccessKit input. The full log is under
`artifacts/cabal-ritual-form-a9EexJ`. The same test helper continues to
exercise Dark Ritual.

## Native reproduction

```sh
tools/run-pinned-native-probe.sh cabal-ritual forge artifacts/cabal-ritual-forge
tools/run-pinned-native-probe.sh cabal-ritual xmage artifacts/cabal-ritual-xmage
python3 tools/cabal-ritual/compare.py \
  artifacts/cabal-ritual-generalist-EfzCkw artifacts/cabal-ritual-forge artifacts/cabal-ritual-xmage
```

Pinned Forge and XMage matched the four Rust outcomes. Both seats
produced three black mana at six graveyard cards and five at seven,
even with seven opposing graveyard cards in every case. Both suites
ran headlessly and verified their pinned sources afterward. Logs,
JUnit reports, and the comparison are under
`artifacts/cabal-ritual-native-9NVTKY`. The Bauble and Crypt response
cases remain verified only in Rust.
