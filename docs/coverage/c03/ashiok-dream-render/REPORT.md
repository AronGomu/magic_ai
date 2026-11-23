# Ashiok, Dream Render

The registered planeswalker costs `{1}{U/B}{U/B}` and enters with five
loyalty counters. Ashiok's restriction blocks an opponent searching their
own library when that same opponent controls the resolving spell or
ability. Search decisions keep the separate identities of the library
owner, searcher, and resolving controller. The source must still be on
the battlefield with its printed ability active.

The −1 uses the ordinary targeted loyalty action. It mills the chosen
player, then exiles the opponent's graveyard. The Generalist can choose
the opponent when either their library or graveyard contains cards.

Both seats passed staged mixed hybrid payment and verified milling self
or opponent with a short library. The fetch case kept the activation
costs paid and exposed no search prompt. The Boseiju case let the
opponent search because the resolving channel ability was controlled
by Ashiok's controller. Eight strict Session recordings verified.

```sh
mkdir -p artifacts/ashiok-replays
ASHIOK_EVIDENCE_DIR="$PWD/artifacts/ashiok-replays" \
  flock "$(git rev-parse --git-common-dir)/magic-ai-serial-build.lock" \
  cargo test --locked --offline -p mtg-runner --lib ashiok_dream_render
```

The source audit counts 172 of 745 selected identities and 360 of 1,595
variants with complete definitions, up by three. Frozen production
admission still records zero accepted variants. The validation logs,
recordings, and roster audit are under `artifacts/ashiok-dream-render-hzO2sC`.

The [frozen-pool development run](FROZEN_DEVELOPMENT.md) records worker
startup for all three exact variants and a verified three-game match.

Pinned native comparisons, desktop acceptance, independent review,
production admission, and campaign qualification remain open.
