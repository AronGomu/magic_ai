# Plague Engineer validation

The compiled roster gains Plague Engineer, rising from 151 to 152 of
745 frozen selected identities on base `631a1715`. The card accounts for 10
sideboard copies across seven variants. The total with complete
definitions stays at 334 of 1,595 on this branch. Three Hogaak Tempo
variants now lack only Once Upon a Time. The frozen dependency audit
projects 339 definition-complete variants when both cards are present,
including two additional variants that already needed only Once Upon
a Time.
[Frozen roster and variant IDs](identity-a01.json)

## Oracle and rules

Plague Engineer is a black 2/2 Phyrexian Carrier with mana cost
`{2}{B}`, mana value 3, and frozen Oracle identity
`df130616-8efe-42ed-a7f0-b58bef3f11c4`. It uses ordinary creature
casting. Its three clauses have no spell target, alternate cost,
activated ability, trigger, or generated object.
[Frozen ticket](../../../../tickets/parallel-implementation/selected/card-df130616-8efe-42ed-a7f0-b58bef3f11c4.md) ·
[Oracle bindings and rules hashes](identity-a01.json)

| Clause | Implemented behavior and evidence |
| --- | --- |
| As this creature enters, choose a creature type. | The prospective controller makes one required choice in the entry replacement planner. The 367 choices come from CR 205.3m, including types absent from the game and the two-word Time Lord. The choice happens before a battlefield identity exists or priority resumes. Control-changing and copy replacements apply first. The core tests cover APNAP ordering, an entry-control replacement, and suppression of the prospective ability. Torpor Orb leaves the choice available. |
| Creatures of the chosen type your opponents control get -1/-1. | Layer 7c uses current controllers and creature subtypes after earlier layers. The modifier stacks across independent sources and applies to new entrants. The normal state-based actions handle zero toughness. The test windows cover opposing and friendly creatures of the same type, negative power, ward, subtype gain and loss, suppression and restoration of the source's abilities, exchange of the source's control, and departure. A copy entering the battlefield chooses for itself. A zone change drops the choice and a subsequent entry chooses again. |
| Deathtouch | The normal combat and damage engine uses the printed keyword on the current source. In paired play the 2/2 Engineer and a blocked 6/4 Craw Wurm both die after simultaneous damage. Applying and removing Unable to Scream also removes and restores the Engineer's keyword. |

The Session rejects stale revisions, the wrong seat, invalid types,
passes during the choice, and responses meant for other replacement
prompts without mutating the game or its recording. The development
bot chooses the most frequent legal type among opposing battlefield
creatures and resolves ties alphabetically. The desktop form accepts a
typed or browsed type and sends the same action. Only the chooser
receives the prompt. Both seats can see the chosen type on the new
permanent.
[Session tests](../../../../crates/mtg-runner/src/session/plague_engineer_tests.rs) ·
[Entry tests](../../../../crates/mtg-core/src/game/entries/tests.rs) ·
[Desktop form test](../../../../crates/mtg-desktop/tests/decision_forms.rs) ·
[Shared native inputs](../../../../fixtures/plague-engineer/windows.json)

## Reference comparisons

Pinned Forge and XMage each matched all eight authored projections, four
windows in both seats. They compared the untargeted cast and payment,
stack characteristics, the chosen type, state-based deaths, cumulative
modifiers, cancellation by Counterspell, and restoration after Lightning
Bolt removes Engineer. XMage also passed the unchanged
`PlagueEngineerTest#test_Standard` and
`DeathtouchTest#simpleDeathtouchDuringCombat`. The pinned Forge inventory
found no direct Plague Engineer original.
[Comparison](comparison.json) · [Reference revisions](../../../../data/reference-engines.json)

The retained XMage attempts show the missing Delver upkeep response and
the removal spell scheduled before its target entered. The final adapter
declines the reveal during setup and waits for the previous spell to
resolve before the removal cast. The comparison verified identical
tracked Rust sources, data, and fixtures across the two project revisions.
[Raw attempts and passing runs](raw.tar.gz)

## Replay and isolation

Two Rust runs produced byte-identical recordings and projections.
The runner strictly verified 12 stock recordings with 308 checkpoints.
The desktop replay reader checked all 616 seat perspectives and 12
full inspection frames. Two companion recordings covering the
original Elf setup passed strict replay in process with the fixture
definition of Defiant Elf. Both stock readers rejected an illegal
creature type, a changed chosen type in Player Two's observation, and
changed restored stats in that seat's observation.
[Replay receipt](replays.json) · [Raw recordings and rejection logs](raw.tar.gz)

Rust and Maven used the common Git `magic-ai-serial-build.lock`. The
tests ran with private runtime directories and host display and session
endpoints cleared. The desktop test used an in-memory egui context and
application-local AccessKit events. Reference tests used private pinned
source archives, private offline Maven dependencies, and headless JVMs.
No host desktop, workspace, or input was used.
[Focus policy](../../../TEST_FOCUS_POLICY.md) · [Validation receipt](receipt.json)

Regression checks passed 771 workspace library tests, 273 card, policy,
and replay tests, 76 offscreen desktop tests, 27 historical replay
tests, and 35 Python tests. The library count excludes eight worker-only
fixtures exercised by the supervisor tests. Formatting and Clippy with
warnings denied passed.
The audits verified the frozen pool, 846 generated C03 files, and 94
sealed historical source bindings.
[Validation receipt](receipt.json)

## Qualification still open

- Independent whole-card review and live desktop acceptance remain open.
- The three projected Hogaak Tempo variants still need an integrated
  development check with Once Upon a Time and production play admission.
  A01 campaign qualification requires paired full matches, sideboarding,
  worker-count parity, and resume equivalence.
- The separate source-manifest guard reports the same 11 omissions at
  `631a1715`. The new creature-type source is included in the replay
  fingerprint. The raw archive contains the guard output and base
  comparison.

## Reproduce

Start at the handoff source commit in the receipt. For the historical
audit, the linked worktree needs read access to the primary checkout's
existing archives at `artifacts/` and pinned XMage originals at
`.tmp/references/xmage`. The native script uses the primary checkout's
pinned reference clones, Maven toolchain, and offline dependency cache.
`PLAGUE_REFERENCE_DEPS` can point to an alternate copy of those inputs.

```bash
run=$(mktemp -d /var/tmp/plague-validation.XXXXXX)
tools/plague-engineer/run-rust.sh "$run/rust" target
tools/plague-engineer/run-native.sh forge "$run/forge"
tools/plague-engineer/run-native.sh xmage "$run/xmage"
python3 tools/plague-engineer/audit.py compare "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
