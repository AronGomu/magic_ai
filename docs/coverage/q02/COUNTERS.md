# Q02 counterspell decision evidence

This slice starts at `687b31e3856b4dd793598f331e1399674fc748c9` and covers
[CARD07 Daze](../../../tickets/parallel-implementation/card07-qualify-daze-for-the-featured-izzet-matchup.md),
[CARD11 Force of Negation](../../../tickets/parallel-implementation/card11-qualify-force-of-negation-for-the-featured-izzet-matchup.md)
and [CARD12 Force of Will](../../../tickets/parallel-implementation/card12-qualify-force-of-will-for-the-featured-izzet-matchup.md).
The [Q01 ledger](../q01/CARDS.md) and [C03 backlog](../c03/backlog.json) retain the
pinned Oracle abilities, dependencies and exact original-case open dispositions.
Whole-card qualification and the production matchup campaign remain pending.

## Ordinary decisions

[Session fixtures](../../../crates/mtg-runner/src/session/q02_counter_tests.rs)
use the registered card definitions. They start at prepared game states before
the counter windows, submit through the ordinary human or bot host, replay the
result to a terminal checkpoint and compare both permitted observations. The
fixtures check rejected payments and targets against the full snapshot and both
Session frames. They also check that the nonacting player receives no decision
prompt and cannot query the counter prompt.

| Card | Decision and outcome checked |
| --- | --- |
| Daze | Both seats stage the printed cost. The return path uses tapped Volcanic Island or Thundering Falls, rejects Mountain, keeps floating mana and assigns the new hand identity to the land's owner. The target spell's controller can stage the tax from an untapped dual, with a human or the bot choosing the payment. The no-source bot declines. A stale target opens no tax prompt. A target protected by Veil remains legal and survives a declined tax. |
| Force of Negation | Both seats fund the printed cost through ordinary bot decisions on their own turn and reject the pitch on that turn. The other-turn path charges a blue card and zero life. The spell-only domain excludes Bauble's activated ability and the creature spell Gilded Drake while admitting Bolt. A project-original stack type effect proves both the pending-mana heuristic and the cast prompt read the current type. Removing that effect before resolution makes the target illegal and the cost stays paid. The lost-target and Veil branches leave the target outside exile. |
| Force of Will | Both seats stage the printed cost. The other-turn pitch path excludes the casting spell, a Mountain and a card in the opposing library, and pays one life once. An opposing ability is excluded, and a spell protected by Veil remains a legal target. At one life the bot takes the staged mana line when feasible, otherwise passes in the fixture. The same life payment remains a legal human choice and the SBA ends the game before either spell resolves. |

The [headless form checks](../../../crates/mtg-desktop/tests/decision_forms.rs)
use app-local AccessKit events for Daze's return and decline, Force of Negation's
pitch and pooled mana paths, and Force of Will's life plus pitch cost. The cost
labels identify the owner's hand for the return and the caster's hand for
the exile. Negation's label omits the zero-life amount.

[M02](../../m02-validation.json) retains the shared native evidence for
uncounterability. [M06 land subtype](../../m06-integration/LAND_SUBTYPE_NATIVE.md)
and [M06 consumer replay](../../../crates/mtg-replay/tests/m06_consumers.rs)
supply land-subtype and pitch-color layer evidence.
[M07](../../m07/targeted-bot-receipt.json) supplies staged allocation and
rollback evidence. The registered [replicate test](../../../crates/mtg-cards/tests/replicate.rs)
covers successful Negation of a spell copy and copy cessation in Rust. The
[Flute regressions](../../../crates/mtg-runner/tests/flute.rs) cover fixed
additional generic costs on the alternatives.

## Pinned comparisons and natural witness

Current Rust recordings were generated and verified with rules schema 59
and engine source hash
`637087b7bfdada85e3d862f268a968e3aa00856cd3e65c4faab8d377249a0c6b`.
The debug runner SHA-256 is
`9c47717b2dc045680b82fefd2c3615f205f27bd5ce061994ec7c884ed6a45ff9`.
The [rules snapshot](../../../data/rules/MagicCompRules-20261106.txt) SHA-256
is `524f5195a1e5f54bb13c735edf399ac717a4458e2713f398d1a3e6877186b829`.
The [Oracle snapshot](../../../data/oracle/oracle-cards-20261114220204.jsonl.gz)
SHA-256 is `1fa0d3e98e6b43c6de68c05cbc440a95a64b0ea7b36373b167c8793a97f85c00`.

The [comparator](../../../tools/compare_q02_counters.py) validates the retained
native input, adapter, execution log, JUnit and projection hashes against the
[reference pins](../../../data/reference-engines.json). It uses XMage
`688ee53a9a2dc4646bf0588cd900f2ab91ca45e8` and Forge
`75a77f431f84c32dda05c43a44980acbaef872f0`. The native adapters were executed
for the retained receipt. This run generated new Rust recordings and compared
them to those native projections. It left the original files intact.

- Daze matched both engines for `dazePaidWithLandMana` and `dazeDeclined`,
  covering after-cast state, the payer and tax amount, and final state.
- Force of Negation matched both engines in all five retained cases,
  covering pitch, own-turn mana, the Bauble spell, a countered Negation,
  and a lost target.
- Force of Will matched XMage in all three retained cases and Forge in two.
  The raw `forcePaysLastLife` difference remains `/stack_size`, Rust 2 and
  Forge 1. Captured payment and winner agree. [R01 disposition](../../r01/REPORT.md).
- Fresh comparison SHA-256 is
  `6eb3bf39882317767e840d9f6a6a8c34851653724848fc73935447602af52857`.
  It includes every Rust recording hash and both retained native receipt
  hashes per family.

The [CARD07 Daze packet](CARD07.md) adds six fresh pinned comparisons for
tapped Volcanic Island and Thundering Falls, the payer's choice under Veil,
a lost target, and a countered Daze. XMage and Forge match the Rust Session
projections from both Rust seat orders. A separate comparison covers the
printed {1}{U} cast with {U} and {R}, and Consign's targeting of Torpor Orb
with a blue Daze also on the stack.

The [CARD11 Force of Negation packet](CARD11.md) covers printed {1}{U}{U}
on the opponent's turn with Ponder available to pitch, and the pitch cast
against a Lightning Bolt already protected by Veil of Summer. The Rust
Session verifies both seat orders. The pinned XMage and Forge projections
agree with Rust on the choices, committed payments and resolution checkpoints.

The [CARD11 stack targeting and resolution packet](CARD11_STACK_GATES.md)
compares replicate copy cessation, Drake and Bauble ability exclusions, and
a genuine live stack type change in both pinned engines and both Rust seat
orders. It retains Forge's host-card timestamp difference and the native
land-tap differences with the raw identities and standalone Rust replay
receipt.

The [CARD11 Mistrise Village originals](CARD11_MISTRISE_ORIGINALS.md) packet
records five unchanged XMage methods, including four direct Negation cases,
and the ten verified Rust Session ports. It also records the pinned Forge
Omniscience candidate's applicability.

The [CARD11 Mistrise Village Generalist packet](CARD11_MISTRISE_GENERALIST.md)
covers ordinary activation and follow-up casting from both seats. It checks
public-information selection, staged funding, and deterministic Session replay.

The [CARD11 Cutter and Talent packet](card11-abilities/REPORT.md) covers the
registered Cutter and Talent spell targets, the excluded abilities, and
survival of the independent cast triggers.

The [CARD11 printed cost and exile packet](card11-cost-exile/REPORT.md) compares
Thalia's pitch tax and Stonebinder's Familiar with direct Force exile and
Dauthi's redirection of a spell countered by Counterspell. It also separates
Rest in Peace's redirection of the resolving Force from Force's own exile of
its target.

The [CARD11 pitch-color packet](card11-pitch-color/REPORT.md) checks Ancestral
Vision's color indicator, Mist Intruder's devoid and Painter's Servant adding
blue to cards in hand. The Disenchant window checks that the same candidates
lose eligibility once Painter leaves.

The [CARD11 Adventure packet](card11-adventure/REPORT.md) compares the
permission to cast Foulmire Knight after Profane Insight resolves with its
unavailability after Force counters and exiles the Adventure.

The historical ordinary seed-17 match lives under
`artifacts/q02-alternate-seat-two-UfKVb9`. Its recording SHA-256 is
`97b25c5e4be854178ab6b4be9531f651dd41d0271a90f68825aef5e43bfa98fe`.
The current development runner independently reproduced and verified a
2–0 match using the same configuration SHA-256
`1ecc66ddd8e4be1e10eebc3f62c9cd7c822524970a997104e7b49ceed9ee2b76`.
The new recording SHA-256 is
`d9b5c2ede003555c3f00ca3c040669cb0d7e70dd878cb792b967da46d9c0aa19`.
Its match source hash is
`a01b19d39113d3366be5c72124464d32b918cb263102cf590e8d27ac77e52b11`.

| Game | Decision | Negation seat | Opponent's spell | Blue pitch | After resolution |
| --- | --- | --- | --- | --- | --- |
| 2 | 129 | One | Brainstorm | Stormchaser's Talent | Both cards in exile at checkpoint 132 |
| 2 | 321 | Two | Brainstorm | Boomerang Basics | Both cards in exile at checkpoint 324 |

Each pitch occurs on the opponent's turn, leaves both life totals unchanged
and spends no staged mana. Cast action and object identities come from the
actor's preceding observation. Natural match evidence applies to this
development configuration.

## Validation and isolation

Fresh outputs are under `artifacts/q02-counter-decisions-CBcB28` in the
shared project root. `ordinary-final` contains 21 sealed Session/Rust replays.
`native-comparison` contains the ten current Rust replays with the comparison
receipt. `natural` contains the match configuration, recording, independent
verification log and witnesses. The new and historical outputs are in separate
directories.

The Rust build and runtime commands ran serially with
`--locked --offline -j 1` and the exclusive
`$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock`.
The validation log records acquisition and release. Display and Wayland
sockets, X authority, the host runtime directory and the session bus were
unset. The form tests instantiate the app-local egui harness without a window,
workspace, compositor or desktop input.

The final run passed 131 tests across the runner library (15), registered
card and copy tests (27), replay checks (9), runner integration tests (56),
policy tests (15), and app-local form tests (9). The exclusive BUILD lock
was released at 17:44:49 UTC on 2026-11-18.

```sh
cargo build --locked --offline -j 1 -p mtg-runner
cargo test --locked --offline -j 1 -p mtg-runner --lib
cargo test --locked --offline -j 1 -p mtg-cards --test daze --test force_of_negation --test force_of_will --test replicate
cargo test --locked --offline -j 1 -p mtg-replay --test m02_countering --test m06_consumers --test m06_land_subtypes
cargo test --locked --offline -j 1 -p mtg-runner --test basic_land_decisions --test featured_lands --test flute --test m02_session --test negation --test self_play
cargo test --locked --offline -j 1 -p mtg-policy
cargo test --locked --offline -j 1 -p mtg-desktop --features gui-tests --test decision_forms
```

Set `Q02_COUNTER_EVIDENCE_DIR` to a fresh directory to export the authored
recordings from the runner library tests. With the same shared lock held,
run `python3 tools/compare_q02_counters.py RUNNER NATIVE_ROOT FRESH_OUTPUT`.
For the development match, run
`RUNNER controlled-match HISTORICAL_CONFIG FRESH_RECORDING` followed by
`RUNNER match-verify FRESH_RECORDING`.

## Remaining gates

- **CARD07.** Complete the applicable Forge strategy case and record the disposition
  of the opening-hand candidate originals. Verify controller/owner
  divergence, relevant return or mana triggers and replacement
  continuations through ordinary decisions.
- **CARD11.** Effect-specific costs and counter-event interactions remain
  open. The [pitch-color packet](card11-pitch-color/REPORT.md#remaining-checks)
  records the scope of the color evidence and the open gates inherited from
  the printed cost and exile packet. The [Adventure comparison](card11-adventure/REPORT.md)
  covers the printed resolution permission. Flashback and commander routing remain open.
  Review the retained native identity and resource differences from the stack
  targeting packet. Broader decision parity and production qualification are
  pending.
- **CARD12.** Native current-source comparisons still need staged
  {3}{U}{U}, rejected blue-pitch or life payment, protected and
  copied/colorless spell targets, and relevant replacement/trigger
  continuations. Finish the applicable XMage blue/red, Lavinia, Boromir and
  flashback originals, the Forge strategy originals, and the dispositions
  of the remaining Q01 candidates. Preserve the terminal-stack ruling.
- **Shared.** P03 qualified manual host play, broader native legal-choice
  parity, and independent review of applicable M05/M06/M07/M09 interactions
  and remaining gate dispositions are open. Modes, activated abilities,
  printed duration and intrinsic triggers are absent from these three
  printed cards. Relevant interactions with other cards still apply.
