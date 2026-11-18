# M08 bounded token creation replacements

This slice starts from main `aeda6908`. A permanent with its current printed
abilities can use `ReplaceTokenCreation` to double a homogeneous batch of
registered creature tokens, add a fixed number of the same token, or replace
creation with no tokens. The filter compares the affected creator with the
replacement source's current controller. Each source identity and ability
slot gets one application per creation event. Counts use checked `u16`
arithmetic, and a zero-count event allocates no objects and produces no entry.

When several effects apply, the creator uses the ordinary `ChooseReplacement`
action. The journal binds the current token definition, count, actor and
effect identities. The creation choices finish before the entry planner
considers control, copying or other entry changes. An entry control change
leaves the creator as owner and hands later entry choices to the pending
controller. The whole batch commits before entry-trigger detection. The
committed battlefield supplies both entry suppression and additive
multiplicity, and the existing trigger queue assigns each occurrence an
independent identity. The creation path is shared by both creation instructions
and Amass. Entry of a card continues through its own route. Relevant rules
include CR 111.2, 603.2d, 614.5, 614.16, 616.1 and 701.47.

A resolving single-token instruction with optional Equipment attachment can
offer any eligible creature from the resulting batch. One eligible creature
uses the existing yes/no prompt. Several offer a choice of creature or decline.
The attachment uses the existing legality check and occurs before priority and
trigger stacking. The project-original fixture covers selection of the second
creature, decline, and skipped creation. The generalist chooses the first
eligible result. The desktop form exposes each identity and decline.
[Wizards' Tarkir: Dragonstorm release notes](https://magic.wizards.com/en/news/feature/tarkir-dragonstorm-release-notes)

Rules recording schema 54 binds the new prompt and attachment choice. The
project-original recordings verify both observations, reject a modified creation
count and reject schema 53. The fixtures also cover used-effect and wrong-seat
rejection, independent abilities on the same source, a controlled entry with a
different chooser, suppression by a newly created token, and Amass choosing one
Army before the other ceases to exist during state-based actions.

## Remaining scope

Mixed token batches, changes to token kind or creator, optional and temporary
creation replacements, token-creation watchers, and producers for copied
permanent spells remain open. The earlier M08 gaps for other trigger families,
one-or-more and intervening-if watchers, broadly optional triggers, and extra
turns or skipped upkeeps remain open. Native comparison and desktop acceptance
remain pending. The project-original evidence leaves historical discrepancy
dispositions and whole-card and deck qualification unchanged.

## Validation

All 447 selected headless tests passed (386 core and replay, 18 card and 43
runner). Formatting and strict workspace all-target Clippy passed, including
compilation of the desktop GUI form. Six new project-original recordings
verified, and 48 baseline recordings matched in case schema, case, content hash
and every checkpoint across the recording schema and engine-source updates.
The current CLI rejected a schema-53 baseline recording. The receipt retains
the first core/replay attempt, which stopped at a legacy hard-coded schema
assertion, and the passing rerun after both affected assertions were updated.

Display-socket variables were unset for execution. The checks used headless
processes with no desktop workspace or global input. The serial BUILD release
probe passed.

[Exact validation receipt](token-creation-receipt.json)
