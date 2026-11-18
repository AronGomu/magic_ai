# M05 bounded copy and back-face entry

This continuation starts from main `12ce14dda69eb3d9197d765d81973850d5f0b0e5`.
The [validation receipt](entry-copy-face-receipt.json) binds the implementation
commit, commands, executable hashes and recordings to the local
[2026-11-06 Comprehensive Rules](../../data/rules/MagicCompRules-20261106.txt).
The [entry and zone report](ENTRY_ZONE.md), [optional replacement report](OPTIONAL_REPLACEMENTS.md),
and prior M05/M06 receipts retain their original scope and results.

| Boundary | Supported behavior |
|---|---|
| Entry ordering | The shared planner selects the first applicable tier in CR 616.1b–f, in the order controller change, copy, back face, and ordinary replacements. It rebuilds applicability after each choice. The pending controller chooses on each pass, with the existing APNAP scheduling. Each external effect is used at most once per entrant. Intrinsic ability slots are scoped to the effective definition, so a newly gained ability can apply even when it occupies a previously used slot. |
| Copy selection | An entrant's `MayEnterAsCopy` or a pre-entry permanent's `MayCopyPermanentEntry` can supply a type-filtered, optional copy from the pre-entry battlefield. Ordering uses `ChooseReplacement`. A selected effect uses `ChooseEntryCopy` for a public object ID or decline. The candidate filter uses the template's current types. Copying captures its copiable definition, including an earlier copy, and excludes its current controller, tapped status, counters, attachments, added subtypes and other live modifications. Supported templates are creatures, creature fixtures, creature tokens, artifacts, enchantments and Equipment with supported definitions and without name choices. |
| Prospective and committed characteristics | The planner projects the effective face or copy into the pre-entry battlefield for type and printed-ability queries. Ordinary replacements can become applicable or cease to apply after a copy or face change. Permanent spells keep their stack identity throughout suspended entry and get a fresh identity on entry. Copied entry triggers use the new permanent’s identity and controller. Copying does not cause the entrant to acquire the template's token status. |
| Physical face and zone reset | `PermanentsEnterBackFaceUp` uses a physical Siege front's registered back face. It composes with a copy selected earlier, which still supplies the effective definition. `Object.card` is the effective definition, `uncopied_face` records the underlying face for copies, and the existing `transformed_fronts` map gives the original front for a back-face object. This preserves the existing Siege transformed-cast path. A fresh identity on departure clears the copy, restores the original front for a transformed card, and returns control to its owner. |
| Shared hosts and replay | The existing replacement journal binds the acting seat, selected effect, entrant and public candidates. Invalid choices and wrong-seat submissions leave the staged state intact. The development generalist declines copying. The desktop form offers the public templates and decline. The headless worker check exercises acceptance, stale revisions, invalid template IDs and the other player's frame. Replay schema 49 verifies serialized prompts, actions and both observations, including tampered candidate lists and physical faces. Schema 48 is rejected. |

## M03D handoff and limits

The [M03D ticket](../../tickets/parallel-implementation/m03d-close-successful-siege-original-companions.md)
can use its existing Siege registry and the three identity fields above for
supported permanent back faces. Both copy and back-face characteristics feed the
current M06 evaluator through the effective definition, including its registered
color indicator. The same journal and entry route handle normal and transformed
permanent spells. The project-original fixtures exercise accept and decline
from both seats, a copy of a copy, copied abilities, prospective ability
removal, and bounce to a fresh front-face card.

The existing Siege definition and casting restrictions still delimit the face
model. Object-aware DFC mana value, modal and spell or land faces, face-down
objects, transforming an existing permanent, linked copy exceptions, independently
installable copy effects, Class copy and level behavior, and copying unsupported
templates remain open. General effect-specific self-replacements, entry name
choices combined with control/copy/face changes, cost-dependent replacement
sources, and the remaining M05 damage, draw and zone obligations retain their
prior dispositions.

The fixture evidence provides no exact-native comparison, original-translation
credit, card qualification or deck qualification. M03D's original checkpoints
and the full M05/M06 acceptance matrices remain open.

## Validation

The tested commit passed 274 core, 18 replay, 24 runner/policy and 25 desktop
tests. The desktop command reported 16 intentional child-only fixtures as
ignored and skipped the long featured-match presentation case. Formatting and
strict workspace all-target Clippy passed, including the desktop GUI compile.
The receipt binds 24 fresh schema-49 recordings and the retained logs and
executables. The initial runner attempt rejected a damage-only setup fixture
and exited 101. Its source patch, binaries and output remain in the diagnostic
directory. The final run used an ordinary creature definition.

Runtime checks used headless processes and worker IPC. Display sockets were
unset, and GUI features were enabled only for Clippy. No host window, workspace
switch, pointer movement, focus change or global input was used. This follows
the [test focus policy](../TEST_FOCUS_POLICY.md). All owned build and test
processes exited before the serial BUILD lock was released and probed.
