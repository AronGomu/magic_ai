# M05 bounded source-aware prevention batch

Base: `fda13febd7fa860b77c62436528968ba31565dc6`. This is a bounded batch,
not full M05 closure. Parent review is pending; original translation credit,
whole-card qualification and deck qualification remain zero. No historical seal,
accepted discrepancy, catalogue entry, policy or other owner's work is rewritten.

The runtime now passes damage source colors through Bolt/Heat-style targeted
spells, Pyrokinesis-style divided damage, Price-style simultaneous player damage,
instruction damage, combat and mana-ability damage. Current continuous source
colors are read while the source exists; departed ability sources have only a
printed-color fallback. Full LKI continuous characteristics remain a gap.

`Instruction::PreventDamageToSourceUntilEndOfTurn` installs prevention for the
ability's actual source identity through ordinary resolving instructions. It is
stored in Snapshot, visible to both observers, and expires with cleanup. It
survives ability removal after resolution and cannot follow a fresh zone identity.
There is no administrative installation action. Static
`PreventDamageFromColor` applies to its own permanent and respects M06 ability
removal. `DamageCantBePrevented` is a global battlefield prohibition that also
respects source departure/ability removal. The supported prevent-all effects
commute in their damage results and are automatically applied in this batch.
The runtime does not yet expose the CR 616 choice when several damage prevention
effects apply, even when their resulting damage is identical. General affected-player
ordering compliance remains open and must extend the existing journal.

Damage application returns damage actually dealt. Combat uses that value for
lifelink, deathtouch and combat-damage triggers. All damage portions still finish
before SBAs. Existing indestructible/destruction and simultaneous graveyard move
machinery is retained. **Regeneration is not implemented by this batch.**
Life payments/life loss, sacrifice and non-damage counter costs remain outside
this damage boundary. The new loss-timing regression exercises an effect that
recovers from nonpositive life before resolution finishes and Price causing a
simultaneous draw; it is not a comprehensive cost/replacement matrix.

No new decision variant is introduced: ordinary activation, priority, casts,
targets, payments and combat decisions feed existing shared host contracts.
Rules recording schema is **44**, explicitly rejecting schema 43; decode defaults
allow old shapes to reach version rejection. `engine_source_hash` includes the
new prevention module. There is no historical record migration or resealing.

## Evidence and limits

The Rust fixture uses a real planeswalker definition and loyalty activation to
animate Gideon into a 6/6 Human Soldier while retaining planeswalker type. It
installs prevention from that activation, pays for Bolt with a Mountain, casts
at postcombat main, records both views, verifies ordinary replay, and advances
through cleanup. Both seats and both Leyline/no-Leyline branches execute. The
fixture implements only Gideon's zero ability; it does not qualify all Gideon
abilities or every Leyline opening-hand branch. Leyline is a real red enchantment
with the prevention bypass and life-gain prohibition, not a fake empty permanent.

The pinned native companion executes the real XMage cards at revision
`688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`. It follows
`GideonTest::testGideonJuraNoPrevention`'s setup, zero activation and postcombat
paid Bolt timing, plus an authored no-Leyline branch. Priority callbacks capture
actual initial and animated states, and post-Bolt capture reads marked damage,
loyalty and P/T. These selected public projections are compared to both Rust
observations for both seats. This is a **bounded companion**, not an exact full
original translation or two full native observations. Native seat Two and
cleanup comparisons, combat original, complete Gideon abilities, Belenon and DFC
face/mana-value semantics remain M03D obligations.

Fresh Oracle rows and archive/rules identities are in [pins.json](pins.json).
Local sources were used directly; no latest-Oracle claim is made. Rules reviewed:
101.2 (cannot), 120.3 (damage results), 615 (prevention), 616 (ordering), 704
(SBAs), 701.8/701.19 (destroy/regenerate). Exact fresh build commands, source
inventories, failures, logs and executables are preserved under `artifacts/m05`.
The machine-readable receipt indexes the final attempts; earlier failures remain.

Additional authored ordinary-action/replay regressions cover current stack
source colors, static prevention ability removal, prevented combat suppressing
lifelink/deathtouch, loss timing and simultaneous Price damage. Tampering either
observer's active prevention, prior recording schema and native/Rust compared
fields is rejected. Native projection comparisons and byte-integrity negatives
are separately recorded; primitive assertions do not qualify consuming cards.

## Explicit remaining matrix

| Obligation | Disposition |
|---|---|
| Competing replacement/prevention order chosen by actual affected player; APNAP across simultaneous affected players | Existing graveyard journal retained; general damage/draw/entry ordering pending |
| Numeric shields, finite uses, optional prevention, doubling, redirection, per-source unpreventable flags | Pending; only prevent-all and global bypass in this batch |
| LKI source colors/other source predicates, mixed continuous removal/timestamp effects | Printed fallback only for departed sources; full LKI pending |
| Destruction, indestructible, regeneration, simultaneous damage/SBAs | Existing indestructible/SBAs retained; regeneration shields/replacements and cannot-regenerate pending |
| Draw replacements, draw-vs-put, hand/library/battlefield/exile event interception | Existing zone routing retained, generalized replacements pending; Flow State remains puts, never draw notification |
| Fetch failure-to-find, mandatory shuffle, tapped entry | Existing search/shuffle/entry paths retained; no rewrite or full new native qualification |
| Costs vs effects, replacement choices during payment, loss timing under replacements | Existing staged journal and costs preserved; authored loss checks added; comprehensive native matrix pending |
| Gideon/Leyline, Belenon, DFC and M03D originals | Real zero-animation/bypass seam installed; complete originals and companions remain open |
| Bolt/Heat/Pyrokinesis/Price/card consumers | All damage call sites source-routed; full per-card/per-deck qualification remains open |
| Shared human/bot decisions and U02/generalist | Existing contracts retained; headless host regression only; GUI/manual acceptance not claimed |

## Isolation and unapplied retrospective

All execution is headless with DISPLAY, WAYLAND_DISPLAY and WAYLAND_SOCKET
removed. Native uses `-Djava.awt.headless=true`; no graphical surface, host input,
workspace switching or pointer/focus operation is used. Desktop worker tests are
process/IPC checks with GUI features disabled. This follows
[TEST_FOCUS_POLICY.md](../TEST_FOCUS_POLICY.md). No manual session is claimed.

Unapplied retrospective: keep future numeric damage replacements in the shared
journal rather than introducing another evaluator; capture complete source LKI
before departure; add native seat/cleanup/combat checkpoints; consolidate evidence
helpers only in a separately authorized cleanup. No policy, catalogue or historical
evidence refactor from those suggestions is applied here.

## Preserved attempts

`core-01` failed to compile a non-Copy payload in the existing Copy static enum;
`core-02` exposed an exhaustive static match and partial-move source borrowing.
Both were corrected before `core-03` passed. `replay-01` exercised the actions but
failed replay's mandatory-result-assertion requirement; the scenario was corrected
before `replay-02` passed. `native` failed compiling the adapter's game reference;
`native-02` corrected it and passed. `native-03` subsequently passed a clean source build with no inherited compiled
classes, preserving and hashing all resulting classes/JARs. This removes inherited
runtime-class provenance as an evidence limitation for the final comparison.

`host-02` completed desktop library (7 pass, 8 intentional child fixtures ignored)
and B01 (1 pass, 318.16 seconds), then its enclosing shell ended with signal exit
143 during M01. Its partial logs/source freeze and exact built test/worker binaries
are retained, with a separate interruption receipt. No test assertion failure is
inferred from that signal and the incomplete host checks are not counted as passed.
The already-passed B01 suite is not rerun. `b01-observed-in-progress` is explicitly
a read-only snapshot of outputs taken while B01 was still running; it is not a
complete final export bundle. Fresh completed targeted checks are indexed in the
final receipt.

[card-obligations.json](card-obligations.json) retains every M05-blocked Q01
card obligation verbatim, including historical audit wording. It is an input
obligation inventory, not a fresh diagnosis that supersedes accepted M01–M06 work.

Final M01 and M02 scoped worker runs passed (65.27 and 289.53 seconds), without
rerunning the successful B01 case. Siege and Veil loyalty are covered in the
final shared-session checks; their full multi-export worker/GUI matrices are
not newly certified here. The initial broad worker interruption remains in the
receipt rather than being overwritten by these narrower passes.

The clean native build compiled the pinned runtime and tests, retained **52,569**
class/JAR outputs with hashes, and passed both companion branches. Final
[comparison.json](comparison.json) contains 24 selected public intermediate
comparisons and four rejected mutations. Both observers' prevention tampering and
schema-43 rejection additionally execute inside the ordinary Rust replay test.
[receipt.json](receipt.json) indexes all attempts, including failures, the source
freeze, commands/log hashes and retained binaries. Native manifests and receipts
are also committed compressed beside this report; executable/source archives
remain preserved at the absolute evidence root recorded in that receipt.

Final checks: 508 core/cards/replay regressions, four focused M05 action/replay
tests, runner library checks, the completed desktop library/B01/M01/M02 checks,
Siege and loyalty shared sessions, and the shared opening/rejection contract all
passed. Workspace all-target Clippy with warnings denied and Rust formatting
passed. The initial worker interruption is retained, not treated as a passing
aggregate. Remaining redundant M01/M02/Veil full session suites were not rerun
after their applicable worker/core/replay boundaries passed. No GUI or manual
acceptance is claimed. All owned build/test processes have exited.
