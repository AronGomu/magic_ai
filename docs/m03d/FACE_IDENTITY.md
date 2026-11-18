# M03D supported face identity and mana value

This increment starts from main `86aa4a9d` and implements the face identity and
mana value portion of the [M03D ticket](../../tickets/parallel-implementation/m03d-close-successful-siege-original-companions.md)
for the nonmodal permanent faces already supported by the Siege registry and
the [M05 entry planner](../m05/ENTRY_COPY_FACE.md).
The [validation receipt](face-identity-receipt.json) binds the tested commit,
commands, logs, executables and new recordings. The context rules below use
CR 202.3b, 707.8 and 712.6–712.11 in the pinned
[Comprehensive Rules](../../data/rules/MagicCompRules-20261106.txt).

| Context | Effective characteristics and mana value |
| --- | --- |
| Front face and cards outside the stack and battlefield | The represented front supplies name, types, colors, printed mana cost and mana value. |
| Back-face spell and permanent | The back supplies name, types, color indicator and other face characteristics. It has no mana cost. Its mana value uses the front's printed cost. |
| Permanent copying an ordinary template | The copied definition supplies copiable values and mana value, even with a physical back face underneath. |
| Permanent copying a back face | The copied back's characteristics include its color indicator and absence of mana cost. Mana value is zero, including when copying a previous copy or overlaying another physical back face. |
| Zone change | Stack-to-battlefield carries the physical face to the new permanent. Other departures restore the front and clear copy provenance on the new identity, under its owner's control. |

`Game::object_faces` exposes the original, underlying and effective identities
for a rules object. The engine reuses the effective definition, the underlying
face and the original-front map. The map now lives in object state alongside the identities
that own it. Entry projection and commit install the same face and copy values.
The copy decision captures whether the effective template is a back face when
the choice occurs. A standalone object using the same definition takes its
own printed cost. This distinction matters for copies and their successors
even after the template leaves.

Cast history, live color and type evaluation, mana-value cast triggers and
mana-value removal consult the effective object. The transformed cast retains
its momentary permission and additional name-based taxes. Both observation
perspectives carry mana values for their normally visible objects. The controlled
policy uses those values and the observed colors. Rules recordings use schema
50 and verify both perspectives, including the new mana values and copy
provenance. Older recordings remain historical evidence.

## Remaining M03D scope

- Exact-original Belenon `testDefeated` and Gideon Jura/Leyline of Punishment
  `testGideonJuraNoPrevention` translations, native companion dispositions and
  checkpoint comparisons remain open. M03D and whole-card/deck qualification
  retain their prior status.
- Modal DFCs, spell and land back faces, face-down objects, transforming an
  existing permanent, meld, copied double-faced permanent spells, double-faced
  token copies, unsupported copy templates, Class copy/levels and linked copy
  exceptions remain outside this implementation. The setup and casting paths
  retain their existing fail-closed boundaries.
- Existing M03, M05 and M06 receipts retain their original results and scopes.

## Validation surface

Runtime tests used headless engine, policy, replay and desktop worker IPC
with `DISPLAY`, `WAYLAND_DISPLAY` and `WAYLAND_SOCKET` unset. GUI support was
compiled for strict Clippy. Test execution used no graphical surface, host
focus or workspace changes, pointer movement or global input, in accordance
with the [test focus policy](../TEST_FOCUS_POLICY.md).

The tested implementation passed 276 core tests, 19 focused replay tests,
42 runner and policy tests, and 36 desktop tests. The desktop run reported
24 intentional child-only test entrypoints as ignored and skipped the long
featured-match presentation case. Formatting and strict workspace all-target
Clippy passed. The receipt includes 25 fresh schema-50 recordings and the
successful serial BUILD release probe.
