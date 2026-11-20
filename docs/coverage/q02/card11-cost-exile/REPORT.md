# Force of Negation under Thalia and exile companions

The four prepared first-main windows use printed cards. Thalia, Guardian of
Thraben and Stonebinder's Familiar are opt-in Rust fixture definitions. Dauthi
Voidwalker, Rest in Peace and the spells use the existing controlled registry.
The Rust Session exercises both seat orders. The two native drivers use their
first seat as the active player. [Shared fixture](../../../../fixtures/card11-cost-exile/windows.json)
· [Rust Session test](../../../../crates/mtg-runner/src/session/q02_negation_cost_exile.rs)

| Window | Cast and resolution |
| --- | --- |
| Thalia and pitch | The active player casts Familiar for {W} and Bolt for {1}{R}, paying with two Mountains. Force's total is {2}{U}{U} on mana or exile Ponder plus {1} on pitch. The caster taps one Island for the generic tax and spends no life. The active Familiar triggers on the pitch and gets a +1/+1 counter before Force resolves. Force then exiles the same Bolt. Familiar stays at one counter and Force goes to its owner's graveyard. |
| Force with Dauthi | The caster spends {U}{U}{U} on Force's {1}{U}{U}. Bolt moves straight from stack to its owner's exile with no void counter. Force goes to its owner's graveyard and Ponder stays in hand. The active Familiar triggers from Bolt entering exile and grows to 2/2. The caster's Familiar stays 1/1. |
| Counterspell with Dauthi | The caster spends {U}{U}. Dauthi replaces Bolt's move to its owner's graveyard with a move to exile and one void counter. The active Familiar sees the exile and grows to 2/2. Counterspell goes to its owner's graveyard and the caster's Familiar stays 1/1. |
| Force with Dauthi and Rest in Peace | Force exiles Bolt directly, with no void counter or choice between replacement sources. Rest in Peace redirects the resolving Force to its owner's exile. The active Familiar triggers once across the two exile events. The caster's Familiar stays 1/1. |

CR 118.9d and 601.2f apply cost increases to the chosen alternative. CR
701.6a ordinarily sends a countered spell to its owner's graveyard. CR
614.15 and 616.1a give Force's self-replacement precedence, so this movement
has an exile destination before Dauthi or Rest in Peace can match a graveyard
destination. CR 603.2g and 603.10 govern the resulting exile event and
Familiar's post-event check. [Pinned Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)
· [Wizards' Familiar release notes](https://magic.wizards.com/en/news/feature/strixhaven-school-mages-and-commander-2021-edition-release-notes-2021-04-16)
· [Wizards' Dauthi release notes](https://magic.wizards.com/en/news/feature/marvel-super-heroes-release-notes)

The Rust cases query and commit the staged payment through Session. They reject
pitching unfunded, funding without allocating the resulting mana, pitching
Force itself or a Mountain, submitting from the wrong seat, and resubmitting a
stale choice. Each rejection preserves the snapshot, revision and both
observations. The Dauthi continuation in Rust activates and sacrifices
Voidwalker through ordinary decisions. Only the Counterspell control yields a
choice and grants permission to play the exiled Bolt. Both Force cases
with Dauthi resolve the ability with no eligible exiled card. Native comparisons
end before that activation.

## Evidence and reproduction

The [comparison](comparison.json) follows stack targets, payments, taps, life,
zone ownership, native card identities and the two kinds of counters.
Forge assigns distinct stack-instance IDs and retains the host-card
timestamp on hand-to-stack moves. XMage increases the backing card's
zone-change counter and Rust assigns a fresh object ID. The comparison retains
these values and checks the new exile or graveyard identities after resolution.
The raw packet keeps the original native observations and both Rust views for
each recorded decision. [Raw packet](raw.json.gz) · [Validation receipt](receipt.json)

```sh
out=$(mktemp -d)
tools/card11-cost-exile/run.sh rust "$out/rust"
tools/card11-cost-exile/run.sh forge "$out/forge"
tools/card11-cost-exile/run.sh xmage "$out/xmage"
python3 tools/card11-cost-exile/compare.py "$out/rust" "$out/forge" "$out/xmage" "$out/evidence"
```

Every build takes and releases the Git-common `magic-ai-serial-build.lock`.
The builds use isolated trees and offline dependencies. Display and Wayland
sockets, X authority, session bus and host runtime directory are unset. Java
uses headless AWT, and all decisions are in-process. [Test focus policy](../../../TEST_FOCUS_POLICY.md)

## Remaining CARD11 checks

- **Pitch colors and other cost effects.** This case uses a printed blue
  Ponder. The tax interaction still needs printed color-indicator and devoid
  controls, and a hand-zone color-changing source. Effect-specific increases,
  reductions and mandatory additional costs need separate comparisons. The
  Rust fixed generic modifier does not implement a minimum total cost such
  as Trinisphere.
- **Different events on the counter path.** Guile replaces the counter event
  itself. Multani's Presence listens for a spell being countered. These need
  a counter replacement and an occurrence trigger respectively, outside the
  supported direct-exile and graveyard-replacement routes. The printed Ranar
  the Ever-Watchful can watch cards entering exile from its controller's hand
  or its controller's effects exiling permanents from the battlefield. A
  countered Bolt leaves the stack. Ranar's applicable pitch trigger is a
  separate, unported interaction. [Wizards' Ranar Oracle update](https://magic.wizards.com/en/news/announcements/oracle-changes-2021-06-18)
- **Other moves and host evidence.** These cases cover actual cards entering
  exile, with one battlefield observer per seat. Flashback, Adventure and
  command-zone continuations were outside these comparisons. The earlier stack
  packet retains copy cessation and live stack type. Native illegal-action
  rollback and qualified manual host play remain open. [Stack gates](../CARD11_STACK_GATES.md)
  · [Counterspell ledger](../COUNTERS.md#remaining-gates)
