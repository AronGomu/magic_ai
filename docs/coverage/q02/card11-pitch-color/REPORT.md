# Force of Negation and live hand colors

The five opponent-turn windows use the registered Force of Negation. Each
targets a Lightning Bolt in the final casting window. The Rust Session runs
both seat orders and records both observations through a terminal result.
The pinned Forge and XMage drivers run the same windows with their first
seat active. [Shared fixture](../../../../fixtures/card11-pitch-color/windows.json)
· [Session cases](../../../../crates/mtg-runner/src/session/q02_negation_pitch_color.rs)

| Window | Force of Negation payment |
| --- | --- |
| Ancestral Vision | The blue color indicator makes Vision the sole pitch candidate. Vision has no mana cost and goes from the caster's hand to exile. Mist Intruder and Unholy Heat stay in hand. |
| Mist Intruder | Devoid leaves Mist Intruder colorless despite its {1}{U} cost. The pitch choice is unavailable. Force spends three blue mana on {1}{U}{U}. |
| Painter and Unholy Heat | Painter names blue. Heat is red and blue in hand and pays the pitch cost. Bolt is also red and blue on the stack. |
| Painter and Mist Intruder | Painter names blue. Mist Intruder gains blue after devoid applies, then pays the pitch cost. |
| Painter leaves | While Disenchant targets Painter, Force can pitch either Mist Intruder or Heat. Disenchant puts Painter in the graveyard and their hand colors return to colorless and red. Each former candidate is rejected on the next Bolt, which Force counters for {1}{U}{U}. |

All successful answers exile Bolt to its owner's exile and put Force in its
owner's graveyard. Both players stay at 20 life. Rust rejects the casting
card, cards of the wrong color, the targeted stack object, an opponent's
blue hand card and a blue card in the caster's graveyard. Each of the 52
illegal pitches returns a payment error and preserves the full snapshot, both
Session observations, the revision and the recorded decision count. Wrong-seat and
stale-revision submissions are also exercised. The raw packet includes the
rejected actions alongside the accepted replays.

## Characteristic rules

CR 204.2 gives Vision its indicated color. CR 604.3 and 702.114a apply
Devoid as a characteristic-defining ability in all zones. CR 613.1e and
613.3 apply the CDA before ordinary color effects in layer 5. The additive
operation implements the “in addition” case of CR 105.3. Painter's
battlefield static effect selects objects afresh as they move between zones
and ends when the source leaves, per CR 611.3a–b. Force's shared pitch path
already checks current color, hand ownership and exclusion of the card being
cast. [Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt)
· [Layer evaluator](../../../../crates/mtg-core/src/game/layers.rs)
· [Live characteristics](../../../../crates/mtg-core/src/game/continuous.rs)
· [Pitch validation](../../../../crates/mtg-core/src/game/casting.rs)

The Rust companion registry uses Vision's printed sorcery type and color
indicator, Mist Intruder's cost, types, stats, flying and devoid, and a
Painter with blue fixed by the fixture. Both native adapters cast the printed
Painter and make the blue choice through the engine's own entry callback.
[Opt-in definitions](../../../../crates/mtg-cards/src/negation_companions.rs)

## Verification and reproduction

Both pinned engines agree with both Rust seat orders at all 25 shared
checkpoints on live colors, payable pitch candidates, legal spell targets,
payments, zone changes, life and mana. XMage also passes the unchanged
`PaintersServantTest.testColorSet` and `testColorReset` originals, which check
Painter's addition and its reversal in both players' zones. The five
Force windows are project-authored cases.

Forge generates a distinct stack-instance ID and retains the card's
timestamp on the hand-to-stack move. XMage's pre-announcement hand filter
in the Disenchant window also sees Force itself while it is still in hand.
The comparison excludes that source for the payable set, as casting moves
Force to the stack before payment under CR 601.2a. XMage's actual casting
callbacks omit Force from the hand candidates. The raw packet keeps both
identities and the unfiltered probe.

The Rust run passes 394 tests and Clippy with warnings denied. The standalone
verifier checks all ten complete recordings. The optimized and unoptimized
Rust builds produced byte-identical recordings and decision traces. The receipt
binds the Oracle identities, compiler versions, source revisions and build hashes. Prior
CARD11 packets retain their recorded source and verifier fingerprints.
Uncompressed logs and recordings are under `artifacts/q02-card11-pitch-color`.
[Comparison](comparison.json) · [Raw packet](raw.json.gz)
· [Validation receipt](receipt.json)

```sh
out=$(mktemp -d)
tools/card11-pitch-color/run.sh rust "$out/rust"
tools/card11-pitch-color/run.sh forge "$out/forge"
tools/card11-pitch-color/run.sh xmage "$out/xmage"
python3 tools/card11-pitch-color/compare.py "$out/rust" "$out/forge" "$out/xmage" "$out/evidence"
```

The runners use the exclusive Git-common `magic-ai-serial-build.lock` and
isolated offline build trees. Desktop and Wayland sockets, X authority,
session bus and host runtime directory are unset. Java uses headless AWT.
The adapters use in-process decisions and run without a graphical workspace
or desktop input. [Test focus policy](../../../TEST_FOCUS_POLICY.md)

The definition audit returns the same 113 registered names on baseline
`6232647a` and this branch. Its separate coverage-index test expects 104
and fails on both revisions. [Coverage-index test](../../../../tools/test_coverage_index.py)

## Remaining checks

Whole-card qualification for CARD11 remains open.

- Vision's suspend and draw, Intruder's ingest and Painter's as-enters
  decision in Rust are outside the opt-in companion definitions. The shared
  comparison covers one chosen color and Painter leaving the battlefield.
- Native illegal-action rollback, desktop forms for these windows and
  qualified manual host play remain open. Rust covers invalid payments and
  the native drivers check the payable choice set and committed costs.
- Effect-specific cost increases and reductions, mandatory additional
  costs, Trinisphere, counter-event replacement and observation, flashback,
  Adventure and commander routing are tracked in the prior evidence.
  [Printed cost and exile](../card11-cost-exile/REPORT.md#remaining-card11-checks)
  · [Counterspell ledger](../COUNTERS.md#remaining-gates)
