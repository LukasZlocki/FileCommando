# Type-Ahead Search Plan

Typing letters in the active panel moves the cursor to the nearest file or folder whose name starts with the typed letters. Each further letter narrows the prefix. The `q` key no longer quits; `Esc` quits from the panel view.

## Requirements

- **Typing a letter** (no Ctrl or Alt) in the active panel appends it to the search prefix and moves the cursor to the nearest entry whose name starts with that prefix.
- **Nearest match:** search starts at the current cursor row (inclusive) and wraps around the end of the list.
- **Case-insensitive:** `t` matches `Test` and `test`.
- **Extending the prefix:** `t` then `a` searches for `ta`. The cursor stays put if the current entry still matches.
- **No match:** the cursor and the prefix stay unchanged. The typed letter is discarded.
- **Reset on navigation:** any non-letter action clears the prefix of the active panel. This covers arrows, PageUp/PageDown, Enter, Backspace, Tab, Left/Right, Insert, and the file operation keys.
- **Feedback:** while a prefix is active, the status bar shows it as `Find: <prefix>`.
- **Per panel:** each panel keeps its own prefix. Only the active panel is searched.
- **Viewer and dialogs:** letters are ignored while the viewer is focused. Dialogs and the new-folder prompt keep their current letter handling.
- **Quit keys:** `q` no longer quits. `F10` still quits. `Esc` closes the viewer when it is open and quits otherwise.
- **Backspace** still goes to the parent directory and does not edit the prefix.
- The `..` row never matches.

## Existing code to reuse

| Area | File | What it provides |
| --- | --- | --- |
| Key mapping | `src/ui/input.rs` | `map_key` maps `q` to `Quit` and `Esc` to `CloseViewer`. `Ctrl+r` is the only Ctrl letter binding |
| Actions | `src/ui/input.rs` | `Action` enum (`Copy`), add `TypeAhead(char)` |
| Cursor | `src/domain/panel.rs` | `selected()`, `select_entry()`, `row_offset()`, `has_parent_row()`, `entries` |
| Dispatch | `src/ui/app.rs` | `App::handle` with the viewer-focused guard list and `active_panel()` helper |
| Close viewer | `src/ui/app.rs` | `Action::CloseViewer` takes `self.viewer` and restores focus |
| Status bar | `src/ui/widgets/status_bar.rs` | Draws the bottom line, where the prefix is shown |

## Design

### Domain: `Panel` (`src/domain/panel.rs`)

- New field `search: String` holding the active prefix. Empty when there is no search.
- `type_ahead(&mut self, c: char)`:
  - Candidate prefix = current prefix + `c`, compared case-insensitively.
  - Scan the entries from the current selection, wrapping around, and skip the `..` row. Select the first entry whose name starts with the candidate.
  - On a match: store the candidate as the prefix and select the entry.
  - On no match: return without changing the selection or the prefix.
- `clear_search(&mut self)`: empties the prefix.
- `search(&self) -> &str`: read access for the status bar.

### Input (`src/ui/input.rs`)

- Remove `KeyCode::Char('q')` from the `Quit` arm. Keep `F10`.
- `KeyCode::Char(c)` without `CONTROL` maps to `Action::TypeAhead(c)`. The `Ctrl+r` arm stays before it.
- `Esc` stays mapped to `Action::CloseViewer`.

### App (`src/ui/app.rs`)

- `Action::TypeAhead(c)` calls `active_panel(...).type_ahead(c)`. It is added to the viewer-focused guard list.
- At the start of `handle`, after the existing early returns, every action except `TypeAhead` clears the active panel's search. The panel is taken before the action runs, so the reset applies to the side that was active.
- `Action::CloseViewer`: if a viewer is open, close it as now. Otherwise set `running = false`.

### Status bar (`src/ui/widgets/status_bar.rs`)

- When the active panel's prefix is not empty, render `Find: <prefix>`. Otherwise render the status line as before.
- The existing status message and the search prefix share the line, so the prefix takes priority while it is active.

### Documentation

- `README.md`: add the feature to Features, add a short section, update the Keyboard Controls table (`q` removed, `Esc` quits from the panel, letters start a search).

## Tests

Focused cases in `tests/dual_pane.rs`:

- `t` selects the nearest entry starting with `t`, then `ta` narrows the match.
- Matching is case-insensitive and wraps past the end of the list.
- A letter with no match leaves the selection and prefix unchanged.
- A navigation action clears the prefix.
- `q` maps to a search letter, and `Esc` quits when no viewer is open.

## Validation

- `cargo fmt`, `cargo clippy`, `cargo test`.
- Manual run with `cargo run`: type letters in both panels, check the status bar, confirm the viewer and dialogs are unaffected, and confirm `q` no longer exits.

## Completion

- Once the implementation is done and validated, add this plan file to the repository with `git add`.
