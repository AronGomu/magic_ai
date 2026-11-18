# M09 instant and sorcery stack copies

The [card-copy casting slice](CARD_COPY.md) records the later bounded CR
707.12 continuation. The obligations and evidence below describe this
stack-copy slice.

This slice starts from main `4b4dddd4`. A targeted `CopyInstantOrSorcery` effect
puts the requested number of copies of a live instant or sorcery spell onto the
stack under the resolving controller. It can copy a spell that is itself a
copy. If the target leaves before resolution, the effect produces no copy.
Replicate keeps its existing captured announcement and uses it if the original
leaves before the replicate trigger resolves. Both paths use the same stack
placement and cleanup.

Each copy inherits the original spell kind, including the chosen mode, effect,
instructions, targets, damage assignments and replicate count. The stack also
records the supported nondefault cost choices. Copies inherit the identity of
the object paid for an alternative cost, any life paid for that alternative,
Phyrexian life-symbol choices, and the choice to cast without paying the mana
cost when applicable. The copy spends no resources. The cast counter, cast colors and
cast-trigger dispatch are updated only by a cast. The project-original divided
case checks that the next actual cast is still the second spell of the turn.

When the effect permits retargeting, each copy starts with the original
announcement. The chooser can keep an illegal original target by leaving it
unchanged. New targets use the copied spell's qualities and the copy's
controller. Divided damage accepts one optional replacement per original
allocation. The result must have distinct targets, and each amount stays with
its original slot. Resolution deals damage only to legal targets in one batch
with the copy as the source. Ward binds to the copy's identity through the
ordinary targeting path. The generalist keeps generic targets and preserves
its existing replicate strategy. The desktop form exposes the same typed
choice per slot.

The resolving producer stays on the stack while these choices are pending.
Each copy has a fresh identity and can resolve or be countered independently
after the original leaves. A copy outside the stack ceases to exist at the
ordinary state-based-action check, including after counter-to-exile. Rules
recording schema 56 binds the prompts, choices, cost history and stack
identities in both observations. The underlying case schema stays at 5.

These boundaries use CR 601.2b/d/f/i, 608.2b/n, 700.2g, 702.21a, 702.56a,
704.5e and 707.10/707.10a/707.10c from the [local rules pin](../../data/rules/MagicCompRules-20261106.txt).

## Open obligations

- Casting a copy of a card under CR 707.12 needs its own producer, casting
  permission and copied-card lifecycle. Coverage of cast triggers from such
  a cast remains open. Ability copies, permanent spell copies that enter as
  tokens, missing face forms, granted replicate and broader copy or
  characteristic-layer interactions also remain open.
- The upstream-disabled `ExchangeControlTest.testGildedDrakeCopyExchange`
  (XMage issue 8742) still needs permanent-copy and control-layer evidence.
  The skipped case concerns persistence of the exchanged creature's
  controller after the copied Drake leaves. Copied Class levels and source
  provenance for permanent copies also remain pending. The existing M03D and
  M05 face and entry-copy scope is recorded in their original reports.
- The seven upstream-disabled `DamageMultiLifelinkTriggerTest` cases still
  need source-dependent damage, lifelink and life-gain-trigger translation
  and comparison. The new divided case establishes allocation preservation
  and partial target loss for this stack-copy path.
- Fresh native implementations of the project-original copy fixtures and
  interactive desktop acceptance remain open. This slice grants no
  original-case, card or deck qualification credit.

## Historical comparisons

The raw XMage replicate comparison retains its `consignOriginalGone`
discrepancy. Its raw exile container includes the copy while the native zone
map reports STACK and later OUTSIDE. The separately versioned
authoritative-zone projection retains only EXILED entries, including the
physical original and the Hydroblast payment card. The diagnosis, reports, adapters and skipped-case
dispositions are preserved. The receipt identifies the sealed native inputs
and compares fresh Rust projections against those stored inputs. The raw
replicate report matched 7 of 8 scenarios, the authoritative-zone report
matched 8 of 8, and the divided report matched 11 of 11. Six schema-55
replicate cases matched every checkpoint exactly. In the other two, only the
new alternative-cost metadata and the associated state hashes changed.

## Validation

The [validation receipt](stack-copy-receipt.json) binds the exact tested
source, command logs, fixture executables, schema-56 recordings and pinned
rules and Oracle inputs. The fixtures use project-original card definitions.
The scoped run passed 497 tests, including five new recordings that reproduced
byte for byte using the frozen fixture executable. Formatting, strict
workspace all-target Clippy and the runner build passed. The final BUILD
release probe passed. The receipt retains the initial four-fixture run and
the corrected pin-extraction attempt.

Runtime checks unset `DISPLAY`, `WAYLAND_DISPLAY`, `WAYLAND_SOCKET` and
`XDG_RUNTIME_DIR`. The desktop form was compiled by strict Clippy. Test
execution used headless processes and no desktop input, focus or workspace
changes, following the [test focus policy](../TEST_FOCUS_POLICY.md).
