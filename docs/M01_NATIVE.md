# M01 authored shared native mechanic evidence

Parent acceptance pending. This closes the previously missing **shared native
mechanic evidence**, not whole-card/deck qualification. The former stop handoff
and every prior passed/failed receipt remain historical and unchanged.

## Contract and attribution

Two project-authored JSON inputs in `fixtures/m01-native/` are consumed byte for
byte by the Rust probe, XMage and Forge. Inputs declare physical source/target
names, costs, colors, types, subtypes, P/T, owners, zones and operations. Both
players start at 20 life with empty mana pools, two Forests in each library, and
only the declared hand/battlefield objects. Initial controllers equal owners;
setup permanents predate the fixture turn and start untapped. Native adapters
assert exact hand/battlefield cardinalities, preventing undeclared candidates.

The Rust fixtures are **explicit mechanic fixtures**, not implementations of all
printed abilities on the named sources. Predicate-only spell/ability bodies are
not executed. No source is registered in mtg-cards, and no Veil card, cast-history
or M02 uncounterability implementation was added. `any` means native any-target
predicates on this declared universe of players/creatures; no planeswalker/battle
coverage is claimed. A separate permanent-target context covers artifacts too.

| Source context, for each controller | Native validator | Rust rule-domain validator | Body execution |
| --- | --- | --- | --- |
| Psionic Blast, 2U, blue instant | Actual any-target spell ability | Existing Damage target domain | None |
| Soul Spike, 5BB, black instant | Actual any-target spell ability | Existing Damage target domain | None |
| Shock, R, red instant | Actual any-target spell ability | Existing Damage target domain | None |
| Boomerang, UU, blue instant | Actual permanent-target spell ability | Existing DestroyIfColor target domain (color condition is resolution-only) | None; no destruction/bounce equivalence claimed |
| Prodigal Sorcerer, 2U, blue 1/1 Human Sorcerer Wizard | Captured actual activated any-target ability | TargetedAbility source/controller plus Damage target domain | No activation/payment or damage execution |
| Mishra's Bauble, 0, colorless artifact | Captured actual activated player-target ability | TargetedAbility source/controller plus player target domain | No activation/payment, look or delayed draw execution |
| Pyrokinesis, 4RR, red instant | Actual divided-creature spell, native cast and stack resolution | DividedCreatureDamage through ordinary Game actions | Normal cost paid; real damage resolution compared |

Native target checks call the engines' **canTarget and complete candidate
enumeration APIs**, and assert their results agree. There is no adapter-coded
hexproof predicate. Current native object characteristics and original battlefield
identity are read from engine objects, not echoed from input. Rust uses the
production source-aware targeting functions; captured abilities take the source
card and original ability controller through `Source::stack`.

Blue/black grants invoke **only the actual native Veil targeting component**:
XMage's `VeilOfSummerEffect`, and Forge's actual DBPump subability. Draw and
uncounterability components are deliberately not invoked, and this is not a Veil
cast or original test translation. The separate red grant uses native
GainAbility/Pump components with red hexproof; it is authored and **not Veil's
printed text**. Rust invokes the same fixed-set grant primitive used by the
public targeting-grant instruction.

Control/zone operations are non-targeted fixture transitions through native
continuous control/zone machinery and the corresponding Rust rules functions;
they are not claims about an unsupported companion spell. Cleanup compares the
514.2 expiry/damage results, not complete next-turn scheduler equivalence. The
output is a **test-only mechanic trace**, not a production rules recording.
Existing schema-42 Session/Worker replay evidence stays separate; schema-41
original recordings and frozen verifiers remain unchanged.

## Exact shared cases

`blueBlackFixedObjects` has **nine checkpoints and 108 candidate sets**:

1. Initial source and target characteristics/candidates.
2. Player One and their current permanents gain blue/black hexproof until cleanup.
3. A Grizzly Bears enters later and remains targetable by opposing colored sources.
4. The protected Balduvian Bears changes controller to Two. Its grant survives;
   One's matching sources become opposing and Two's matching sources become own.
5. Prodigal Sorcerer changes controller, while its captured ability remains One's.
6. That source leaves the battlefield; the captured source context retains blue
   and its original controller.
7. The protected Bears leaves the battlefield.
8. It returns with a fresh object identity and does not inherit the old grant.
9. Native cleanup expires player/permanent grants; formerly restricted targets
   become candidates again.

Own blue/black sources stay permitted; opposing blue/black sources are excluded;
red and colorless exceptions remain available. Boomerang probes verify a
noncreature artifact's restriction, not just creature/player cases. All current
object/controller/zone/identity, cost/color/type/subtype/P/T/damage/tap fields,
life, mana, library counts, stack size and candidate lists compare exactly.

`partialMultiTarget` has **five checkpoints and five candidate sets**. One pays
4RR using six Mountains to cast real Pyrokinesis, allocating two damage each to
Two's 2/2 Balduvian Bears and One's 6/4 Craw Wurm. Both are legal at selection.
Two then gains red hexproof along with current permanents. Native and Rust stack
objects are read back to verify the **committed** two/two allocations, rather than
merely echoing the scripted choice. At actual resolution Bears is illegal and
takes no damage; Wurm takes exactly two, with no redistribution. Cleanup removes
the marked damage and red grant. Mana is empty after normal payment, all six
Mountains are tapped, and the red alternative-cost card remains in hand.

## Reproduction and source integrity

Pinned pristine native archives and local Maven cache are retained under
`artifacts/m01/shared-native-01/`. Shared original `.tmp` and artifacts were only
read. Native source was extracted with `git archive` at:

- XMage `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`.
- Forge `75a77f431f84c32dda05c43a44980acbaef872f0`.

No engine/card patch is applied. The verifier checks every original source file
against archive bytes, the before/after source manifest, adapter snapshots, exact
input hashes, complete two-case JUnit with no skipped/failed tests, result/log
hashes and representative compiled native classes. Rust embeds compile-time core
source and probe hashes, definitions hashes and full snapshot hashes. Its source
fingerprint must equal the current core. Historical outputs are never relabeled.
Generated XMage H2/log files are explicitly excluded from *source* inventory, as
in R01 tooling; original archived source files remain mandatory and byte-exact.

Use nonexistent output/attempt directories. Builds run serially:

```sh
python3 tools/run_m01_native.py run artifacts/m01/shared-native-01 --engine forge --attempt NEW
python3 tools/run_m01_native.py run artifacts/m01/shared-native-01 --engine xmage --attempt NEW
MAGIC_M01_NATIVE_RUST=/absolute/new/results cargo test --locked --offline -j 1 -p mtg-core -p mtg-policy -p mtg-replay
python3 tools/verify_m01_native.py artifacts/m01/shared-native-01 /absolute/new/results /absolute/new/comparison --forge-attempt NEW --xmage-attempt NEW
python3 -m unittest discover -s tools -p test_m01_native.py
```

Current final native attempts are Forge `seventh` and XMage `sixth`; Rust output
is `artifacts/m01/shared-rust-03/results/`. The final comparison receipt is
`artifacts/m01/shared-comparison-03/comparison.json`. Both engines passed both
cases; all 14 checkpoints and 113 candidate sets are exact in all three engines.
The fixture goldens in `fixtures/m01-native-expected/` retain those native values
for negative checker tests; provenance binds their actual run outputs.

## Failed and superseded attempts

All remain in ticket-local artifacts, without overwriting logs/inputs/results:

- XMage `first`: Java 8 compilation rejected newer Optional/file APIs; fixed in
  the adapter only. Original failed adapter bytes are retained with matching hash.
- XMage `third`: both native cases passed, but the source gate rejected generated
  H2/log changes. The exact changed paths were recorded; the subsequent attempt
  excludes only the known generated files and preserves original source checks.
- Early passes were superseded to use the actual Veil targeting component, add
  independent black-player and noncreature-permanent probes, retain mana/library
  checkpoints, assert native complete enumeration and read committed allocations.
  They are not relabeled as final evidence.
- Rust `shared-rust-01/02` and `shared-comparison-01/02` remain earlier successful
  traces/comparisons. The final readback probe is `shared-rust-03`.

The native comparison checker rejects missing engines/checkpoints/contexts/fields,
changed initial characteristics even if forged identically in all three traces,
wrong protected/own target choices, control/identity/expiry differences, damage
redistribution, unpaid mana, changed allocations (including identical forgery in
all traces), and changed original archive/source bytes. Eight focused Python
regression tests exercise these boundaries using actual native fixture values.

## Original-method disposition and acceptance boundary

The [fourteen-method disposition table](M01.md#native-original-dispositions)
remains authoritative. These authored comparisons give **zero original translation
credit**. Into the Void/Ranger's Guile/Elder/Elf companions, the Knights/Murder
printed-ability closure, Liliana/Leyline/Veil player interactions and native AI
expectations are not silently replaced by these fixtures. Peace Talks is a
separate spells/activated-abilities/attack and next-turn rule, not this hexproof
primitive. No additional companion implementation was introduced to manufacture
an original translation.

The native gap identified in parent review now has substantive shared passes;
parent alone decides M01 acceptance and integration. No whole-card/deck admission,
new global seal, original rewrite, main merge or PR is claimed.

## Final integrated checks

[Validation receipt](m01-native-validation.json): integrated main `0a996439`,
628 workspace Rust tests pass. After the final test-only allocation readback
refinement, all 264 core/policy/replay tests pass, along with formatting and strict
workspace/all-target Clippy. The final full Python suite passes 426 tests using
read-only historical artifact/`.tmp` mounts, including eight native-checker
regression tests. There are no production runtime changes in this follow-up;
previous accepted host/GUI/replay checks remain separate preserved evidence.

Final source/input/output/binary bindings and handoff live under
`artifacts/m01/native-validated-2026-11-17/`. Preserve that directory and the
comparison receipts/native runs before retiring the checkout. BUILD slot is
released at the final committed handoff; parent acceptance is still pending.
