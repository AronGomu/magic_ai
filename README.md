# Magic_AI

Temporary project name for the deterministic Rust Legacy engine described in
[the implementation plan](docs/PLAN_2026_11_14_rust_mtg.md).

**In development. No deck is currently certified playable.** The workspace includes scoped card mechanics, deterministic replay, and
development self-play. The full selected Legacy pool remains unfinished. An optional
native Linux client displays verified recordings and supports human-versus-bot
play with explicit development match fixtures and a strict text-deck admission
screen. Release catalog qualification and full client acceptance remain unfinished.

## Run

For the packaged x86-64 development client, see [Linux installation](docs/INSTALL_LINUX.md).

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p mtg-runner -- import docs/GRILL_2026_11_14_rust_mtg/legacy-scope/featured-decks/legacy-aluren.txt
cargo run -p mtg-runner -- scenario fixtures/scenarios/zone-identity.json /tmp/magic-zone-recording.json
cargo run -p mtg-runner -- verify /tmp/magic-zone-recording.json
```

The scenario output must not already exist. `import` parses syntax only;
`validate DECK CATALOG` separately rejects unknown, illegal, unverified, and
unsupported cards. No qualified release catalog is shipped yet.

Controlled best-of-three play and private between-game decisions are available
through `controlled-match CONFIG OUTPUT` and `match-verify RECORDING`.
See [the match contract](docs/MATCHES.md) for the fixture, decision interfaces,
replay checks and remaining admission and qualification work.
`match-gauntlet CONFIG DIRECTORY WORKERS WATCHDOG_MS` runs whole matches through
the [persistent worker and recovery system](docs/GAUNTLET.md).

The runner also exposes an [incremental human/bot session](docs/MATCHES.md#incremental-live-sessions)
with actor-specific prompts, staged target/payment queries and revision-checked
responses. Headless matches and native live controls use the same controller.
Open input selection, or start an explicit development match as Player 1:

```sh
cargo run -p mtg-desktop --features gui --bin mtg-play
cargo run -p mtg-desktop --features gui --bin mtg-play -- --development fixtures/matches/featured-izzet-mirror.json one
```

Without arguments, choose and validate deck/catalog files or select an explicitly
labeled development fixture. No qualified release catalog is shipped yet. Use
`two` in the direct fixture command for Player 2. The live window supports opening choices, staged
target/payment controls, combat, sideboarding, private-hand inspection and
verified replay export. This fixture command does not certify deck legality or
complete card coverage. See [live client](docs/LIVE_CLIENT.md) for controls,
validation evidence and remaining work.

See [scenario contracts](docs/SCENARIOS.md) for the rules slice and the XMage/Forge
differential commands.

To inspect a newly generated rules recording or complete development match:

```sh
cargo run -p mtg-runner -- controlled-match fixtures/matches/featured-izzet-mirror.json /tmp/magic-featured-match.json
cargo run -p mtg-desktop -- /tmp/magic-featured-match.json --game 1 --checkpoint 0 --player one
cargo run -p mtg-desktop --features gui --bin mtg-replay-viewer -- /tmp/magic-featured-match.json
```

The diagnostic command re-executes the recording before producing a JSON frame.
Use `--frame N` to navigate the complete match timeline, or `--game N --checkpoint N`
for a game checkpoint. `--inspect` explicitly includes privileged information;
ordinary frames retain the chosen player's view. See
[replay presentation](docs/SCENARIOS.md#verified-replay-presentation) for compatibility,
privacy and the remaining human-play work.

The native viewer opens files asynchronously, supports drag-and-drop, timeline
seeking, game selection, stepping and playback. Click cards or public zones to
inspect them. Opponent hands stay hidden unless **Private inspection** is enabled.
Arrow keys step; Home/End jump; Space plays or pauses. The `gui` feature is optional,
so ordinary headless builds do not require the windowing stack.

## Corpus acquisition

See [the corpus workflow](docs/CORPUS.md) for primary-source roster and public-widget
acquisition, exact archetype identities and the remaining freeze gates.

Development tools use Python 3, requests, and beautifulsoup4:

```sh
python3 tools/collect_deckscout.py
python3 tools/collect_mtgtop8.py
python3 tools/build_oracle_catalog.py
python3 tools/fetch_oracle_references.py
python3 tools/build_oracle_catalog.py
python3 tools/build_corpus.py
python3 -m unittest discover -s tools -p 'test_*.py'
```

Tools archive source responses and reuse caches. The Oracle builder uses the pinned
Scryfall bulk index in `data/oracle/bulk-index.json`, downloads its snapshot once,
and resolves names offline. `fetch_oracle_references.py` fetches only unresolved
explicit dependency URIs and stops on any HTTP error. The MTGO collector freezes
October 16–November 14, 2026 inclusive, and validates published list counts per
event. It retains separate event submissions and computes a canonical variant
hash. This is coverage of published Deck Scout lists, not all tournament entrants.
Paper acquisition is also complete for the declared MTGTop8 dataset. Event identity
review, archetype reconciliation and release-scope freeze remain.

Oracle normalization preserves full API responses and retrieval dates. Current
metadata must not be mistaken for independently verified historical legality.
Scryfall `all_parts` closure does not establish all semantic rules dependencies.

## Boundaries

- `mtg-core`: deterministic state primitives and actor-specific observations.
- `mtg-cards`: text import and catalog validation.
- `mtg-policy`: typed decision contract and fixed work budgets.
- `mtg-replay`: versioned zone scenarios, checkpoints, deterministic verification.
- `mtg-runner`: scenario execution and persistent, resumable development workers.
- `mtg-desktop`: verified replay model, diagnostic command, native viewer and live development client.

See [status](docs/STATUS.md) for release gates. Original research is preserved
under `docs/GRILL_2026_11_14_rust_mtg`; its hashes are in
`data/source-manifest.json`. Archived third-party material retains its original
rights. Original Java baseline results, six shared damage comparisons, and one shared
first-strike combat comparison are archived; full card and rules coverage remains unfinished.

### Controlled development self-play

Run a supported turn/opening fixture through the staged development policy:

```sh
cargo run -p mtg-runner -- controlled-self-play fixtures/combat/firstStrikeBoth.json artifacts/my-self-play.json
cargo run -p mtg-runner -- rules-verify artifacts/my-self-play.json
```

The command replaces scripted decisions and assertions, caps games at 10,000
choices with 10,000 deterministic work units per choice, and refuses to overwrite
existing evidence. It records only a completed game and verifies its replay.
Opening fixtures must provide enough explicit shuffle outcomes for the policy's
mulligans. This exercises controlled fixtures, not validated Legacy deck imports.
Generated assertions describe observed results; they are not reference-engine
comparisons. The policy remains a simple deterministic development strategy.


### Seeded featured-deck integration trials

```sh
cargo run -p mtg-runner -- seeded-self-play fixtures/self-play/featured-izzet-mirror.json 1 /tmp/izzet-seed-1.json
cargo run -p mtg-runner -- rules-verify /tmp/izzet-seed-1.json
python3 tools/run_featured_self_play.py --seeds 1,2,3,4,5,6,7,8
python3 tools/run_featured_self_play.py --verify
```

These development trials use both exact featured Izzet 60-card main decks, with
each seed played from both starting seats. Sideboarding and match play remain
unfinished. The game stream generates bounded shuffle choices and exports every
consumed outcome into an ordinary replay. Policy decisions use only observations
and fixed work budgets. The verifier reruns each seed and requires byte-identical
recordings in addition to ordinary replay verification.

`artifacts/featured-self-play/manifest.json` binds inputs, compiled runner, source
hashes, seeds, work limits, logs, summaries and compressed complete recordings.
Technical failures have no game result. Archived before-fix traces and a diagnosis
record document the policy defect that spent sorcery mana during upkeep. These
runs establish integration/reproducibility evidence; deck qualification and the
full M1–M7 acceptance gates remain open.


### Resumable development campaigns

```sh
cargo build -p mtg-runner
target/debug/mtg-runner gauntlet fixtures/gauntlet/featured-izzet-mirror.json /tmp/izzet-campaign 2 60000
# Repeat to verify completed receipts and resume unfinished jobs.
target/debug/mtg-runner cancel-gauntlet /tmp/izzet-campaign
```

See [the gauntlet contract](docs/GAUNTLET.md) for worker limits, cancellation,
seed-bound replay verification, durable receipts and technical-failure accounting.
This is single-game fixture execution; best-of-three and sideboarding remain open.
