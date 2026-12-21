# Local deck documents

The Linux desktop keeps JSON documents in `$XDG_DATA_HOME/magic-ai/decks`, with `$HOME/.local/share/magic-ai/decks` as the fallback. The path must be absolute. Tests pass an empty temporary directory to `DeckStore::open`. A document's file name is a random 128-bit identifier in lowercase hex followed by `.json`. Titles and folder names can repeat and never select a path.

## Version 1

Each record contains `version`, `id`, `revision`, `title`, an optional `folder` with its own ID and display name, `format_hint`, `deck`, optional `unresolved` input, `printings`, `order` and `modified_ms` since the Unix epoch. Revision zero means unsaved. The first save creates revision one. Duplication resets the revision and modification time and assigns a new ID.

The main and sideboard sections keep exact names with positive 32-bit quantities. Zero rows are invalid. An empty main is valid in a draft. Failed import keeps the complete original input, including line endings, alongside the previous parsed deck. A successful replacement clears obsolete printing allocations and ordering. Allocations map each exact name to the number of copies assigned to each printing across both sections.

`list()` blocks empty and unresolved drafts. It does not evaluate format legality, identity-wide counts, plans or engine coverage. Match setup runs those checks against the selected local inputs. No ready flag is stored.

## Text and recovery

- Import uses `Deck::parse` for MTGO or Goldfish plain text. An unsupported URL or printing suffix produces a line-specific error. The parser accepts unknown names for later correction. No network request is made.
- Confirm the loss of presentation data before exporting. `Deck::text` writes only the canonical quantities, names and sections. Choose a new path for each export.
- Save takes an exclusive directory lock, compares the stored ID and revision, syncs a temporary file in the same directory, publishes atomically, then syncs the directory. A stale writer can reload or save a copy. If the final directory sync fails, the new file is already visible and the error reports uncertain durability.
- Scanning skips damaged files, symlinks, unknown schemas and leftover temporary files. File errors are listed individually. Keep the originals when recovering a deck. A damaged or newer document cannot be replaced by an ordinary save.

## Search

`CardIndex::spawn` builds suggestions off the UI thread from the naming list and the pinned offline Oracle archive. It excludes the same layouts as `tools/build_card_names.py` and adds whole multi-face names for deck entry. The display retains original spelling. A whole card name takes precedence over a face alias. If multiple Oracle IDs share a name, only a catalog identity disambiguates it. Missing metadata leaves exact names searchable. Metadata, catalog verdict and executable definition are separate observations. Art, network lookup and printing selection are outside this codec.

Run `cargo test --locked --offline -p mtg-desktop --lib deck_document` to exercise the codec, failed writes, concurrency, export and lookup. Follow [the focus policy](TEST_FOCUS_POLICY.md) for all graphical checks.

## Using the library

Open **Decks** to search by title, folder, format tag or card name. Duplicate titles are allowed. The short identifier and revision distinguish saved lists. Choose **Flat list** and **Manual** with no active filter to move a row up or down. The local `.manual-order` preference is independent of document contents and revisions.

- **New deck** starts an empty draft. Edit its title, folder and format tag. Reusing the same folder name groups the decks together. Clear the name to move a deck to Unfiled.
- **Import deck** starts with a preview. Paste text or enter a regular UTF-8 file path and use **Read file**. **Apply** replaces the working list. **Save** commits it. Cancel leaves the working copy unchanged. **Apply as unresolved draft** keeps the exact input for later correction.
- **Edit** opens the selected revision. **Import or edit text** stages a replacement. **Export text** asks for a new file path and explicit confirmation. Duplicate creates a new saved ID. A stale editor offers **Reload saved deck** or **Save a copy**.
- **Delete** asks before clearing affected seats and moving a deck to **Trash**. Version 1 defaults a missing `trashed` field to false. **Restore** preserves the ID, quantities and folder. There is no permanent delete action.
- Match setup has an independent picker per role. Untagged and Legacy decks appear first. **Show all formats** reveals other tags and explains the mismatch. Back returns without changing the prior choice. Choose **Load and validate** to check both roles together against the specified catalog. Editing from a seat updates that seat on save. The other seat keeps its chosen revision even for a mirror match.

## Building a deck

Choose **Main** or **Sideboard** as the destination, then type a name or a positive quantity followed by a name. For example, `4 Lightning Bolt` suggests four copies. The offline index may need a moment on first use. Select a result with the pointer or the arrow keys and Enter. Enter accepts only a highlighted result. Escape clears a query or unpins a detail before leaving the editor.

- **+** and **−** change one copy. Drag a card name onto the other destination or use **To Sideboard** or **To Main**. **Move all** transfers the complete row. A failed transfer changes neither count.
- **Undo list edit** reverses one quantity edit, transfer, printing label, order change or applied paste. The editor keeps up to 64 list edits before leaving. Undo preserves the title, folder and format tag.
- **List**, **Stacks** and **Gallery** use the same quantities. Toggle **Each copy** for a paged view. **Custom** order with **None** grouping enables **Earlier** and **Later**. Changing group, view or scale never changes the play list. On narrow screens the two destinations double as section tabs.
- Focus or hover a name to inspect it. Activate it to pin the full text, including both faces where available. The optional local printing label applies to all current copies of that exact name and has no effect on deck admission.
- Size checks use the Legacy limits. **Check a local catalog** reads a separate catalog snapshot and links copy-limit problems to the affected rows in either section. A tag or metadata entry cannot grant admission.
- **Save** submits one versioned write and returns after the result. A disk error leaves the editor open for retry. A catalog error never prevents saving.
