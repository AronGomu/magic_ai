# Native match client

`mtg-play` is a Linux human-versus-bot client using the same
`mtg_runner::session::Session`, compiled policy and match configuration as headless
play. Start without arguments to open Home.

```sh
cargo build -p mtg-desktop --features gui --bins
cargo run -p mtg-desktop --features gui --bin mtg-play
```

The client requires the matching headless `mtg-desktop-worker` beside its GUI
executables. Build/package them together. Missing or incompatible workers fail
technically rather than falling back to unkillable in-process engine work.

## Navigate the client

Choose **Set up a match** to select decks for each role. **Decks** opens
the [local library](DECK_DOCUMENTS.md#using-the-library).
**Open replay** opens the verified viewer. **Settings** opens the layout,
motion and keyboard preferences. Returning from a detail screen restores the
originating control. Use Tab and Shift+Tab to move between controls and Enter
on a focused button to activate it.

**Back** or Escape returns to the previous screen. An unsaved deck offers
Save, Discard and Stay. Escape on a dialog dismisses that dialog. Leaving setup
drops pending validation results. No game starts while navigating these screens.

## Settings and table preview

Choose **Live layout** or **Replay layout**. Each has its own preset,
decision text size, phase labels, card name emphasis, hand height, region
order and proportions. The short labels still describe the engine's actual
steps. Display scale applies to this session. Motion and shortcut settings
are shared. Reduced motion makes transitions instant. Live decisions and
pending commands always use instant transitions.

In **Arrange**, select the area to move. Select its destination or use
the arrows to cycle through positions. The diagram shows the proposed swap.
Choose **Place here** to update the draft, or **Put back** or Escape to
cancel the move. Move whole columns, swap the hand and battlefield, or
reorder the player rail. The sizing controls use percentages. Each pane
keeps space for readable content. When necessary, the log and phases move
into the toolbar. Undo restores the previous edit. Reset layout restores
the selected table's defaults.

**Preview table** uses sample cards. Switch between Priority and Two
choices. Click checkboxes or press 1, 2 and 3 to try choosing two effects.
Nothing is submitted. The preview has no access to the match or library.

**Shortcuts** changes Z for zones, L for the log and D for the replay
decision list. Use distinct letters. Numbers, navigation keys, modifiers
and text editing stay available to the focused control. **Import / export**
lets you copy both layouts as text or paste a replacement into the draft.
Import checks the version, area membership, sizes and bindings first.

**Apply settings** saves these values locally and returns to Home. Cancel
or Back from the editor leaves the installed settings unchanged. The native
clients read `$XDG_CONFIG_HOME/magic-ai/preferences.json`, with
`~/.config/magic-ai` as the default directory. A damaged or incompatible
file falls back to the previous valid settings or defaults. Applying over
an unreadable document preserves its bytes in a separate recovery file if
they can be read safely. A write failure keeps the draft open for retry.

## Phase stops and optional passing

**Pass priority** remains manual. **Settings → Phase stops** lets you
require manual passing at any of the twelve steps, independently on your
turn and your opponent’s turn. Each occurrence uses the actual active
player and step from the engine, including extra turns and repeated phases.
There is no extra Untap prompt. A stop cannot create a decision.

Choose **Pass in 3 s** to schedule a single pass on the priority you see.
It requires an empty stack, no stop and an unambiguous human choice. The
countdown appears beside **Cancel pass**. Press Escape or choose Cancel
pass to keep priority. You can still make a normal play during the countdown.
A new update, a staged action or query, private inspection, a drawer,
a leave dialog, lost focus, a long stall or a failed command cancels it.
Questions about targets, payment, trigger order, combat, cleanup discard
and sideboarding always need a human answer. Variable loyalty choices
stay manual because the form can contain a draft on the priority screen.

Only the two stop lists are saved. An older settings file starts with no
stops, and every match starts with no timer. The worker may combine
observations. Without a complete ordered event stream, the client cannot
reliably pass until an opponent acts or yield through a stack.

## Select and review inputs

**Validated decks** pairs you with Generalist for an untimed Legacy match,
first to two wins. Choose each deck from the library or supply a text file.
Under **Advanced inputs**, provide a play-admission catalog and optionally a
bot sideboard plan. Choose your seat and a
reproducible unsigned 64-bit seed. Relative paths use the process's working
directory. Text import supports MTGO/Goldfish quantity/name rows, `SB:` rows,
`Sideboard` sections and a blank separator after main-deck cards. Deck files are
left unchanged when imported. A library revision takes precedence over that seat's
file until you choose **Use file**. **Inspect** shows the list. **Edit** opens the
saved revision or makes a new local copy from a file. Save to update just that
seat and clear the previous review.

**Load and validate** reads files on a worker, parses both decks, checks catalog
admission, validates every bot sideboard exchange against the registered pool,
and checks that the engine has a playable definition for every card. Errors name
the input and blocking cards or line. Unknown cards, unverified/illegal Legacy
legality, unvalidated implementations, excessive copies, invalid deck sizes,
unsupported definitions and bad plans all prevent Start. A raw Oracle metadata
archive such as `data/oracle/catalog.json` is not a play-admission catalog.

No qualified release catalog is shipped yet and no full deck is certified. The
admission format is the existing `mtg_cards::Catalog` JSON, also consumed by
`mtg-runner validate`. Its `cards` map stores each published name's `oracle_id`,
`legacy_legal`, `copy_limit` and `implementation` (`unsupported`, `implemented`, or
`validated`). These fields must come from completed qualification evidence;
setting a flag does not itself qualify a card. The importer does not manufacture
or promote support flags. Successful-admission tests use synthetic test catalogs
only, without changing the project card matrix or release evidence.

A bot plan uses the existing `mtg_policy::match_play::Plan` schema. For example,
`{"play_first":true,"rules":[]}` keeps the registered deck between games. Optional
rules use `when_seen_any`, `bring_in` and `take_out`; each exchange must fit the
opponent's registered pool. Without a file the default plan keeps the deck and
chooses to play first. The human gets the initial play/draw choice. Imported
matches currently use limits of 10 games, 10,000 decisions per game and 10,000
work units per bot decision. Limits produce technical failures, never invented
Magic draws.

Before **Start match**, check the seat, first choice, seed and plan. Expand
each list to check counts, card identities and the canonical list digest.
**Loaded files and revisions** shows file paths, document IDs, revisions and
SHA-256 hashes. Start consumes the reviewed snapshot once. Reload files or
reselect a library revision to include later changes. Changing an input or seat
invalidates the review. Hashes identify the inputs without granting qualification. Match recordings
retain the final deck/configuration and engine/policy compatibility fingerprints;
they do not archive the external catalog or its qualification provenance.

**Development fixture** is a separate, explicitly labeled mode. It accepts an
existing match-config JSON containing both decks, plans, seed and budgets and
checks its registered pool and engine definitions without certifying legality.
The existing direct launch remains available:

```sh
cargo run -p mtg-desktop --features gui --bin mtg-play -- --development fixtures/matches/featured-izzet-mirror.json one
cargo run -p mtg-desktop --features gui --bin mtg-play -- --development fixtures/matches/forest-creatures.json two
```

The last argument selects the human seat. The other seat runs the configured
compiled bot. **Choose another match** asks before leaving. **End session**
cancels the child session, immediately clears old
choices and waits for the worker to exit before returning to selection.
Closing the window has a separate bounded grace period. Save a completed match
before returning. The client drops the old session when you leave.

## Playing a match

During play the left column holds both players' life, mana, library and hand
counts around the current choice. The center separates the two battlefields and
keeps your hand below. Move through cards with Tab, then Enter to inspect.
Scroll each half vertically and each row horizontally to reach crowded piles.
Use **Stack**, **Zones** or **Log** for detail. Escape or **Return to battlefield**
closes the drawer without submitting a move. **Phases** opens the turn and score
summary when there is too little space for the right column. Setup and results
keep their separate scrollable forms.

Replay uses the same visible cards, with a recorded answer and transport instead
of a live form. The other player's decision payload stays private. The activity
panel summarizes the current observation. The board uses local text and state
markers. Full Oracle text and art remain separate from this presentation.

Choose play/draw, keep or mulligan, then select and order cards to bottom. During
priority, buttons show the engine's available lands, mana sources, spells and
abilities. Selecting a source opens its typed target/payment controls. **Back to
actions** cancels the form without applying an action. Mana abilities commit when
chosen; casting and paid activations commit only when confirmed. Mana payment
starts with a payable allocation and can be edited. Alternative costs explicitly
select the returned land or exiled card and show any life cost. Replicate updates
the total payment; divided damage uses per-target amounts.

Turn controls select attackers, blockers, combat damage and cleanup discards.
Resolution controls support ordered library/hand selections, surveil, searches,
shuffle decisions, copy targets, attachment choices and payment while resolving.
Legend choices and trigger ordering/targets use their dedicated engine prompts.
Invalid choices report the engine error and retain the form for correction.

## Between games

Follow the current prompt to sideboard or choose who plays first. The score,
draws and completed game count come from the match. A draw can extend the series.

Sideboarding starts from the deck you last played. Set **Copies per move** and
use **To main** or **To sideboard**, or change a main count directly. **Details**
opens the local card text. You can try incomplete swaps, undo individual moves
or reset to the last deck. The review shows changes for each card. The main deck
needs at least 60 cards, the sideboard can hold up to 15 and the registered
quantity of each name is fixed.

**Submit sideboard** sends the reviewed counts. **Keep current** lets you
confirm the last deck or return to your edits. If the session rejects a
submission at the same revision, your draft stays available. Acceptance is
final for this game. The library and original files stay unchanged.

**Private inspection** can show the opposing hand and committed decks. The
worker pauses inspection while proposals are pending. Replay hides both lists
at those checkpoints even if you switch seats. Inspection never changes the
bot's observations or prompts. Turning it off immediately hides private cards
and clears their selection. The session checks each action's revision before
applying it.

## Worker, cancellation and saving

The [development checks](ui16/DEVELOPMENT.md) cover both seats, interrupted
commands, saving and replay. The [installed Linux checks](ui16/U03.md) ran in
isolated Wayland windows. [U02](U02.md) records the process recovery evidence
and pending parent review.

A headless child owns Session and all engine/bot work. The parent coalesces owned
snapshots and keeps transport acknowledgements separate from canonical revisions.
Commands remain revision/actor validated by Session. Framed IPC rejects stale
process generations, incompatible shared-source/engine identities and regressing
updates. Private inspection still affects display only.

To leave an unfinished match, select **Choose another match** and confirm
**End session**. **Stay** returns to the table. Cancelling immediately
clears choices, private inspection and forms. The
supervisor terminates/reaps the child without waiting for cooperative engine or
verification return. A progress watchdog reports stuck work as technical failure,
never a Magic draw/concession. Normal root-window shutdown reaps children after
the UI event loop exits. Fresh match/replay work is not blocked by old quarantine.
Uninterruptible kernel I/O can still delay process reaping/filesystem cleanup;
there is no unconditional real-time kernel guarantee.

After a completed match, **Save verified replay** verifies and writes in the
child. The supervisor owns a private staging directory beside the destination;
publication hard-links only the complete verified file and never overwrites an
existing file. On acknowledgement or after child termination/reaping, cleanup
removes only that owned staging file/directory and checks directory identity.
It never removes a published destination, even if publication won a race with
cancellation. Cleanup failures are technical errors. A save/admission error can
be retried with another filename. No universal cleanup under broken filesystem
or abrupt parent-death conditions is claimed.

**Open replay** reads and deterministically verifies in its own killable child.
**Cancel replay load**, replacement and view Drop stop that load; a nonreturning
load no longer prevents fresh replay work. **Back to finished match** returns to
the completed session. Normal rules/match recording schemas are unchanged; match
source identity changes with the additive IPC deserialization derives. Old
receipts are preserved, not evidence for the new process path.

## Results, history and rematches

The completed result shows both win counts, draws and games played. The
winner comes from the match summary. Cancellation and technical failure
produce no result. Focus a deck or sideboard heading and press Space to expand
it. Page Up and Page Down scroll through its cards.

**Rematch** returns to setup with the original registered
decks, seat and bot plan. It discards between-game changes. If you have not
saved the result, choose Stay to save it or Continue without saving. Enter
a seed or select **Use previous seed**, then **Load and validate** to check
the frozen registration again. Review it and press Start for a fresh match.
Choose new inputs to load any edits you made to the original files.

**Open replay** from Home lists saved matches. Each successfully acknowledged
export gets a local versioned entry in `$XDG_DATA_HOME/magic-ai/replays`
(default `~/.local/share/magic-ai/replays`). Each entry contains the absolute
path you chose, the file digest and summary. Another export of the same bytes
updates that reference. A history write error leaves the recording usable.
Opening a saved match checks the exact file bytes before replay verification.
If the file moved, enter the new path and choose **Locate**. **Remove index
entry** leaves the recording on disk. A manually entered file or dropped JSON
is verified independently and does not create an entry.

Use Left and Right for frames, Shift+Left and Shift+Right for the previous
and next matching decision, and [ and ] for games. **D** opens the decision
list by default. Choose a player, hide passes visible to the selected perspective or
jump to a turn. Filters leave the frame numbers unchanged. Playback speed
is measured in steps per second. It does not reflect time spent thinking.
Back returns to history or to the finished session that opened the viewer.

Use Page Up and Page Down to scroll a match summary or recorded answer
without stepping the replay. The answer still scrolls with Phases, Stack or
Zones open, or while a zone is pinned. When the log is open, those keys scroll
its entries. Move focus out of the recording path or search field first.

## Verified scope

Historical live worker tests drive complete controlled matches, toggle inspection while
preserving complete recording bytes, reject stale inputs and incomplete saves,
verify cancellation and technical failures, and reject export overwrite attempts.
Native UI tests use accessibility clicks and numeric input through `PlayApp` to
complete a two-game controlled match, including a mulligan, mana and casting,
combat, a sideboard exchange, verified export and narrow-window inspection/cancel.
The historical recorded run has 606 UI choices, three creature casts and 15 combat-damage
choices. Separate UI tests reproduce engine-validated alternative costs, divided
damage, replicate payment, surveil and ordered library choices.

```sh
cargo test -p mtg-desktop --test live --test selection
MAGIC_LIVE_GUI_ARTIFACTS=artifacts/my-live-ui cargo test -p mtg-desktop --features gui-tests --test play_gui --test decision_forms --test client_gui
cargo run -p mtg-desktop --features gui-tests --example play_window_smoke -- MATCH_CONFIG.json /tmp/magic-live-window.png
```

The real-window smoke command above must run only on an explicitly isolated
empty nested/virtual display with display-local input, as required by
[the test focus policy](TEST_FOCUS_POLICY.md). Never inherit the host desktop
session for it. If isolation cannot be guaranteed, keep the smoke check pending.
The egui Harness test targets use offscreen rendering and application-local
input; remove host session endpoints and provide a private empty runtime before
execution. See [U02](U02.md) for the validated headless environment and limits.

The smoke probe saves a real native viewport at a human choice and closes only
that window. Use a fresh screenshot path. The recorded X11/WGPU check runs in a
private Xvfb display; its fixture lets the bot choose the starter before the human
opening-hand prompt. Use `--selection` instead of a match configuration to capture the startup screen.
Current evidence is indexed in `artifacts/import-client-evidence.json`; the prior
complete-match UI checkpoint remains in `artifacts/live-client-evidence.json`.

These automated interaction tests do not establish full M6 acceptance. A complete
featured Legacy match through every relevant UI choice, an actual manual acceptance
session, release-catalog qualification, runtime Wayland and screen-reader acceptance,
stronger interruption handling, polish and Linux packaging remain open. All other
M1–M7 requirements, full roster qualification and unresolved reference differences
remain part of the original goal.

## Graphical test isolation

For an offline survey of the selector and forms, use the
[UI01 screen inventory and baseline runner](UI01.md). It exercises the
presentation with synthetic inputs and never starts a match.

Before running GUI tests or interactive acceptance checks, follow
[the test focus policy](TEST_FOCUS_POLICY.md). Test windows and graphical input
belong in an empty isolated workspace; the user’s current workspace and focus
must remain unchanged during setup, execution and cleanup.
