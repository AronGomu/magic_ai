# Force of Negation against Cutter and Talent

These four prepared main-phase windows use the featured registration and the
registered card definitions. The Rust Session test checks each setup against
a legal postboard partition of the stock 60+15 pool. Each seat boards in its
required Force of Negation or Gilded Drake for a Force of Will. The prepared
boards then use the ordinary Session query and submit paths with both seat
orientations. [Featured registration](../../../../fixtures/matches/featured-izzet-mirror.json)
· [Setup objects](../../../../fixtures/card11-abilities/windows.json)
· [Session test](../../../../crates/mtg-runner/src/session/q02_negation_abilities.rs)

| Window | Cost, target and resolution |
| --- | --- |
| Cutter spell and flurry | Mishra’s Bauble is the first cast. The active player spends {U}{R} on Cutter’s {1}{R} cost as the second cast. The Cutter already on the battlefield queues flurry above the new Cutter spell. The opponent can target the spell and pitches Ponder for zero mana and life. The spell goes to its owner’s exile. The same flurry stays on the stack and creates the Monk on resolution. The active player accepts attachment to the original Cutter, so the newly created white Monk is 2/2. |
| Talent spell | The active player spends {U}. The opponent has Ponder available and instead pays {U}{U}{U} for Force’s {1}{U}{U}. Talent goes to its owner’s exile. There is no Class permanent, entry trigger or Otter. Ponder remains in hand. |
| Cutter Equip | The active player spends {U}{R} on the {1}{R} activation targeting their Gilded Drake. Force’s spell-target list is empty while Equip is on the stack. The Drake remains unattached and 3/3 until Equip resolves, then becomes 4/4. |
| Talent entry and levels | The {U} spell resolves as a level-1 Class. Its entry ability creates the first 1/1 blue-red Otter on resolution. Level 2 costs {3}{U}, paid as {U}{R}{C}{C}. The Class reaches level 2 before the separate return trigger targets Daze in its controller’s graveyard. The opponent’s Bolt and the controller’s Bauble are excluded. Level 3 costs {5}{U}, paid as {U}{U}{U}{U}{C}{C}, and takes effect on resolution. At the entry trigger, both level activations and the return trigger, Force’s spell-target list is empty. |
| Talent’s level-3 cast trigger | The opponent casts Lightning Bolt for {R}. The active player returns their tapped Island to cast the recovered Daze for zero mana and life. They order the original Otter’s prowess below Talent’s cast trigger. The opponent can target Bolt or Daze with Force and pitches Ponder for Daze. Daze goes to its owner’s exile. Both triggers keep their stack identities and resolve, yielding a new 1/1 Otter and a 2/2 original. The original Bolt then resolves and takes the active player from 20 to 17. |

Force itself resolves to its owner’s graveyard in each of the three cast
windows. Rust checks the occupied target lists, rejects attempts to pitch
for an ability target atomically, and verifies the pitch and returned-card
visibility across both seat orientations. Each recording includes every
decision checkpoint and both permitted views. The strict verifier
re-executes each recording, and the test rejects tampering with the other
seat’s final observation.

## Native differences retained

The comparison matches stack order, stable stack identities, targets,
life, mana paid, land taps, cast counts, Class levels, attachments and
token outcomes at 28 shared checkpoints. Forge uses scripted choices with
its normal casting and stack-resolution functions. XMage uses its
scripted test players in the native priority loop. The adapters use the
unmodified pinned card scripts. [Forge adapter](../../../../tools/card11-abilities/forge/MagicAiNegationAbilitiesTest.java)
· [XMage adapter](../../../../tools/card11-abilities/xmage/MagicAiNegationAbilitiesTest.java)

- At the eight prepared XMage probes, the alternative cost’s hand filter
  includes both Force and Ponder because Force is still in hand. Rust and
  Forge list only Ponder. At XMage’s three actual Force payment callbacks
  the spell has moved onto the stack, and the remaining pitch candidate
  is Ponder. The spell-target list agrees at every probe.
- Forge keeps the backing card’s zone timestamp when it moves to the
  stack. The seven hand-to-stack transfers have distinct stack-instance
  identities and unchanged host-card timestamps. Rust and XMage give each
  of these cards a fresh zone identity. The comparison records both IDs
  for each transfer. The native stable card IDs follow the intended
  objects through exile, graveyard, battlefield and hand.
- During adapter setup, XMage put a prepared Thundering Falls on the
  nonactive player’s battlefield tapped. The scripted {1}{U}{U} payment
  had only two blue mana. The final fixture uses a second registered
  Volcanic Island for that payer. The active player’s Falls remains in
  the Class progression where the native first untap makes it available.
  A separate XMage adapter retry supplied the Island as a cost choice
  after the engine distinguished that choice from Daze’s spell target.

The [comparison](comparison.json) keeps the exact differing fields and
raw transfer IDs. The [raw packet](raw.json.gz) contains the eight rules
replays, their checkpoint indices and prompts, both native projections
and the build and test reports. The [receipt](receipt.json) binds the
shared fixture, registered pool, Oracle identities, toolchains, reference
archives, adapters and captured files by SHA-256.

## Reproduction

From the checkout root, run the suites sequentially in fresh output
directories. The script takes the common Git `magic-ai-serial-build.lock`
for each build, unsets display and session sockets and runs Java in
headless AWT mode. All inputs are in-process game actions and callbacks.
The reference source and offline Maven cache are read from the shared
dependency directory and copied into isolated run trees. The focused Rust
run passed 49 tests and the standalone CLI verified all eight recordings
at schema 59. The runner library and tests also passed strict Clippy
under the same lock. Forge and XMage each passed four scenarios.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

```sh
out=$(mktemp -d)
tools/card11-abilities/run.sh rust "$out/rust"
tools/card11-abilities/run.sh forge "$out/forge"
tools/card11-abilities/run.sh xmage "$out/xmage"
python3 tools/card11-abilities/compare.py "$out/rust" "$out/forge" "$out/xmage" "$out/evidence"
```

The comparator exits 1 when it writes retained differences. An individual
recording from the committed packet can be extracted byte for byte and
passed to the same `mtg-runner rules-verify` command.

```sh
gzip -dc docs/coverage/q02/card11-abilities/raw.json.gz |
  jq -j '.cases["talent-levels"].rust.Two.recording_json' > "$out/talent-levels-Two.json"
```

The receipts end at the prepared first-main checkpoints, with both Rust
seat orientations and one scripted seat orientation per native engine.
Whole-card qualification remains open.
