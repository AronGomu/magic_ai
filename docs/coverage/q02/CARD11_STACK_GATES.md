# CARD11 Force of Negation stack targeting and resolution

The [three authored cases](../../../fixtures/card11/negation-gates.json) extend
the [Rust replicate cessation fixture](../../../crates/mtg-cards/tests/replicate.rs)
and the Q02 Session target-domain and Stack Lens fixtures. Each starts in the
opponent's first main phase. The comparisons cover Negation's legal stack
targets, chosen target, committed cost, and the public objects at the next
priority checkpoints.

| Case | Choice and payment | Resolution |
| --- | --- | --- |
| Copy cessation | Negation can target the Bauble spell, the original Consign to Memory, or its separately identified replicate copy. The copy targets the Channeler trigger. The caster chooses the copy and exiles Hydroblast, paying zero mana and life. | The copy leaves the stack and has no public exile or graveyard object at the next priority. The same original Consign counters the same Bauble spell to its owner's graveyard. The Channeler trigger survives both counters. |
| Excluded targets | Of Gilded Drake, Mishra's Bauble's activated ability, and Lightning Bolt, only Bolt is offered. The caster pitches Ponder for Bolt. The Rust Session rejects both excluded targets without committing the attempted payment. | The same Drake spell and Bauble ability stay on the stack. Bauble's sacrificed card stays in its owner's graveyard, Bolt enters its owner's exile with a fresh zone identity, and Ponder stays exiled. |
| Live stack type | Stack Lens changes the committed Drake spell from creature to artifact. Negation targets that spell and pays {1}{U}{U} using three blue mana. | In response, Abrade destroys Stack Lens using its artifact mode. All three engines show the same Drake stack object regain the creature type. Forge and XMage's Negation target validators then reject that ID. Negation goes to its owner's graveyard, its cost stays paid, and Drake remains on the stack. |

The original and copied Consign have distinct stack identities and targets.
The comparator matches object roles at first sight and follows the raw IDs
across checkpoints. It compares stack order, targets, characteristics, payments,
life, mana pools, zone ownership and land taps. Native transfer checks also
follow the backing card's stable ID and its zone version. The
[raw projections](card11-gates-raw.json.gz) retain those IDs, including the
Forge stack-instance and ability IDs and the XMage stack UUIDs and zone-change
counters.

## Native layer behavior and raw differences

[Forge](../../../tools/card11-gates/forge/MagicAiNegationGatesTest.java)
registers the test artifact's native continuous script with
`AffectedZone$ Stack`, `RemoveType$ Creature` and `AddType$ Artifact`.
[XMage](../../../tools/card11-gates/xmage/MagicAiNegationGatesTest.java)
registers a battlefield static ability in layer 4. It changes the backing
card's game-scoped derived type attributes, which `Spell.getCardType(game)`
reads. The pinned engine clears the attributes before applying effects again.
Both engines recalculate after their ordinary Abrade resolution. The adapters
supply test cards and choices using pinned engine code.

The [comparison](card11-gates-comparison.json) retains Forge's host-card
timestamp differences. Forge's `GameAction.changeZone` keeps the host
timestamp for moves to the stack, while `MagicStack.add` creates a separate
`SpellAbilityStackInstance`. Rust uses a fresh object ID and XMage advances
the backing card's zone-change counter. The Forge trace uses the distinct
stack-instance IDs for targets and retains the original host timestamp in
the raw projection. In the retained live-type runs, Forge and XMage spend
one blue and one red to cast Drake, while the Rust fixture funds Drake with
two blue. The raw land-tap differences persist until Abrade is cast. All
three pay for Negation with three blue and agree on its targets and
resolution.

## Validation and reproduction

The [Rust Session fixtures](../../../crates/mtg-runner/src/session/q02_negation_gates.rs)
reverse the seats and verify both players' permitted observations for each
case. The six recordings replay deterministically through a terminal result.
Four pass the standalone runner's `rules-verify`. The two Stack Lens
recordings pass the [standalone fixture verifier](../../../crates/mtg-runner/examples/verify_card11_live_type.rs),
which loads the test-only definitions and invokes the same replay verifier.

The [receipt](card11-gates-receipt.json) binds the source inputs, toolchains,
compiled verifiers, native JUnit results, test logs, and each Rust recording.
The final run passed 64 Rust tests and three cases each in Forge
`75a77f431f84c32dda05c43a44980acbaef872f0` and XMage
`688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`. The shared project root retains
the sealed recordings, native projections, logs, and earlier adapter attempts
under `artifacts/q02-card11-stack-gates-3BEPAN`.

```sh
out=$(mktemp -d)
tools/card11-gates/run.sh rust "$out/rust"
tools/card11-gates/run.sh forge "$out/forge"
tools/card11-gates/run.sh xmage "$out/xmage"
python3 tools/card11-gates/compare.py "$out/rust" "$out/xmage" "$out/forge" "$out/comparison"
```

The comparator writes the full raw projection bundle and returns status 1 for
a retained difference. Builds run offline under the Git-common exclusive
`magic-ai-serial-build.lock`. Display sockets, X authority, the session bus,
and the host runtime directory are unset. Java uses headless AWT. Players
make scripted in-process choices without desktop input.
[Test focus policy](../../TEST_FOCUS_POLICY.md).

The [opponent-turn payment and Veil packet](CARD11.md) covers the prior cases.
Whole-card qualification, original-case dispositions, and the remaining
interaction checks stay open in the [counterspell ledger](COUNTERS.md#remaining-gates).
