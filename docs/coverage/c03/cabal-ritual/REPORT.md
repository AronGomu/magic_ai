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

Pinned native comparisons, desktop acceptance,
independent review, and production qualification remain open.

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
