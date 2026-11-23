# Opposition Agent and Surgical Extraction native comparison

The caster paid one black mana from Swamp and targeted their own Lightning
Bolt. They also had one Bolt in hand and one in a three-card library. The
script kept the hand copy and exiled the graveyard and library copies. The
Rust Session ran with each seat as caster and verified both recordings.
The two pinned native harnesses ran the same case with one seat assignment.

| Boundary | Rust | Pinned Forge | Pinned XMage |
| --- | --- | --- | --- |
| Graveyard and hand | Caster receives a combined optional prompt | Graveyard copy exiled without a chooser, caster receives hand prompt | Caster receives two prompts |
| Library choice | Agent's controller | Agent's controller, followed by an empty callback | Caster |
| Final Bolt zones | Two exiled, one in hand | Same | Same |
| Agent play permission | Library copy only | Neither copy reported permission by `Card.mayPlay` after resolution | Outside this probe's assertions |

In Rust, Agent's controller saw the caster's hand only during the library
search, and the shuffle used one recorded random outcome after the library
choice. The native probes did not audit shuffle randomness or verify which
information the controllers could see.

The first Forge probe let Forge construct its default controller for the
transferred search. It captured the hand choice and final state. The second
probe traced the temporary controller Forge installed, distinguishing its
receiver from the searching player passed as the callback's `decider`.
Both Forge runs and the XMage run passed their asserted final-zone checks.
The chooser and permission differences remain open for reference review.

## Reproduction

Run each command with a fresh output directory. The script archives the
pinned checkout and keeps the Maven log, test report, adapter, and source
digests. Native and Rust builds use the shared Git build lock.

```sh
tools/opposition-agent/run-named-search-native.sh xmage artifacts/agent-xmage
tools/opposition-agent/run-named-search-native.sh forge artifacts/agent-forge
mkdir -p artifacts/agent-rust
SEARCH_EXILE_EVIDENCE_DIR="$PWD/artifacts/agent-rust" \
  flock "$(git rev-parse --git-common-dir)/magic-ai-serial-build.lock" \
  cargo test --locked --offline -p mtg-runner --lib \
  opposition_agent_controls_only_the_library_stage
```

This run's logs and recordings are under
`artifacts/opposition-agent-native-combined-UYTtTQ`. Whole-card review, live
client acceptance, production admission, and A01 campaign qualification
remain open.
