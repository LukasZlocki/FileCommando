# Delete Feature Plan

Delete (F8) removes files and folders that are marked with Insert in the active panel. If nothing is marked, it deletes the item under the cursor. A confirmation dialog appears before anything is deleted.

## Requirements

- **Insert** (existing) toggles the mark on the item under the cursor, then moves the cursor down one row.
- **F8 (delete):** operates on all marked items in the active panel. If nothing is marked, it operates on the item under the cursor. The `..` row is never deleted.
- **Confirmation dialog** appears before any deletion, unless `confirm_delete = false` in the config (see Decisions):
  - More than one item: title `Delete`, message `Delete selected items?`.
  - Exactly one item: title `Delete`, message `Delete selected item?`.
  - Key hints line: `Enter/Y: confirm   Esc/N: cancel`.
- **Folders** are deleted recursively, including their contents.
- **Symlinks** are removed as links. The link target is not deleted.
- **Background execution:** deletion runs on the worker thread, as copy and move do. Progress is shown in the status line.
- **Feedback:** the status line reports the result, for example `Deleted 3 items, 1 failed: ...`.
- **Blocked while busy:** F8 is ignored while a transfer or the new-folder prompt is open, matching F5/F6/F7.

## Existing code to reuse

| Area | File | What it provides |
| --- | --- | --- |
| Key mapping | `src/ui/input.rs` | `F8` → `Action::Delete` already exists. `map_dialog_key` handles Enter/Y and Esc/N |
| Marks | `src/domain/panel.rs` | `marked: BTreeSet<PathBuf>`, `toggle_mark()`, `selected_entry()` |
| Operation | `src/domain/operation.rs` | `FileOperation::Delete { path }` and `validate()` (rejects filesystem root) |
| Service | `src/service/file_service.rs` | `FileService::execute` already routes `Delete` to `fs.delete` |
| Filesystem | `src/infrastructure/fs.rs` | `delete` → `remove_path`, which uses `symlink_metadata` and `remove_dir_all` for directories |
| Batch runner | `src/service/job_service.rs` | `JobService::run` with progress callback; continues past failures |
| Dialog | `src/ui/widgets/dialog.rs` | `ConfirmDialog`, already used for Move |

`App::handle` in `src/ui/app.rs` (the `Action::Rename | Action::Delete` arm) currently shows `"Delete is not wired up yet"`.

## Gaps found in existing code

1. **Mark clearing will skip deletions.** `finish_transfer` clears marks using `FileOperation::source()`, which returns `None` for `Delete`. Deleted items would stay marked. Fix: add a `FileOperation::path()` accessor that returns the path for `Delete` and the source for copy and move, then use it in `finish_transfer`.
2. **No delete planner.** `plan_transfer` maps sources to a destination directory, which does not apply to delete. Add `plan_delete(paths) -> Vec<FileOperation>`.
3. **No delete kind for labels.** `TransferKind` covers only Copy and Move, and `progressing_label` / `past_label` match on it. See the design choice below.

## Design

### Layer responsibilities

- **Domain** (`src/domain/`): pure logic.
  - `plan_delete(paths: &[PathBuf]) -> Vec<FileOperation>`: one `Delete` per path.
  - `FileOperation::path()`: accessor used for mark clearing.
- **Infrastructure** (`src/infrastructure/fs.rs`): no change. `remove_path` already handles files, folders, and symlinks correctly.
- **Service** (`src/service/`): reuse `JobService` through `TransferService::run` or a thin `DeleteService`. Also count items for the dialog.
- **UI** (`src/ui/`): builds the dialog message, handles F8, and clears marks after completion. No `std::fs` calls.

### Design choice: job kind

Option A (recommended): add `Delete` to `TransferKind`, with labels `Deleting` / `Deleted`. It reuses `PendingTransfer`, `ActiveTransfer`, the worker thread, and `finish_transfer` with minimal change. The name `TransferKind` is slightly off for delete, so rename it to `JobKind` in the same change if that is acceptable.

Option B: add a separate `PendingDelete` state and a separate worker path. This duplicates the threading code. Not recommended.

### Source selection

Same as copy and move:

1. If the active panel has marks, sources are all marked paths.
2. Otherwise, sources are the selected entry, if any.
3. The `..` row is not a source (`selected_entry()` returns `None` there).

### Delete flow (F8)

1. If a job is running or the new-folder prompt is open, show a status message and return.
2. Build sources from the active panel.
3. `plan_delete` builds the operations.
4. If `settings.confirm_delete` is `false`, start the job on the worker thread immediately and skip steps 5 to 8.
5. Otherwise, store `PendingTransfer { kind: Delete, source_side, operations, message }`. Do not run anything yet.
6. Message: `Delete selected items?` when `operations.len() > 1`, otherwise `Delete selected item?`. Append the key hints line.
7. `App::draw` shows `ConfirmDialog` with title `Delete`. The existing dialog code handles the message.
8. Input while the dialog is open uses the existing `map_dialog_key`:
   - `Enter` or `Y`: confirm. Start the job on the worker thread.
   - `Esc` or `N`: cancel. Status shows `Delete cancelled`.
   - Any other key is ignored.

### Completion

- Clear marks for each successfully deleted path in the source panel, using `FileOperation::path()`.
- Reload both panels. `Panel::set_listing` already keeps the cursor in range and drops marks for vanished paths.
- Status: `Deleted 3 items` or `Deleted 2 items, 1 failed: <first error>`.

### Status while running

`Deleting 4/10...`

## Implementation steps

1. **Domain:** add `FileOperation::path()` and `plan_delete` in `src/domain/operation.rs`. Add `Delete` to `TransferKind` (or rename it, see the design choice above).
2. **Service:** route delete through `JobService`. Add a count helper if needed for the dialog message.
3. **UI app** (`src/ui/app.rs`):
   - Split the `Action::Rename | Action::Delete` arm. Keep Rename as a stub.
   - Add `Action::Delete` → `request_transfer(TransferKind::Delete)` or a dedicated `request_delete()`.
   - Make the dialog message depend on `kind` and item count.
   - Use `FileOperation::path()` in `finish_transfer` to clear marks.
   - Update `progressing_label` and `past_label` for the new kind.
   - In `request_transfer`, for delete: skip the pending dialog when `settings.confirm_delete` is `false`, otherwise always confirm. Copy still runs immediately.
4. **Docs:**
   - `README.md` lines 20 (Delete shows "not wired up yet") and the key table: F8 deletes marked items with confirmation.
   - `src/ui/widgets/menu.rs`: the F8 label stays `Delete`.
   - `FILE_TRANSFER_PLAN.md` is unaffected.

## Tests

Add focused cases only, in existing test files.

- `tests/dual_pane.rs`:
  - F8 with marks opens a pending confirmation and runs no filesystem operations.
  - Confirm deletes all marked items and clears their marks.
  - F8 with no marks targets the item under the cursor.
  - F8 on the `..` row does nothing.
  - Cancel deletes nothing and clears `pending`.
  - Keys other than Enter/Y/Esc/N are ignored while the dialog is open.
  - F8 is ignored while a transfer is running.
  - With `confirm_delete = false`, F8 runs the delete without opening a dialog.
- `tests/file_service.rs`:
  - Deleting a non-empty folder removes its contents.
  - Deleting a symlink removes only the link, not its target.
- Domain unit tests:
  - `plan_delete` produces one `Delete` per path.
  - `FileOperation::path()` returns the path for `Delete`.
- Dialog text: one item gives `Delete selected item?`, two or more give `Delete selected items?`.

## Risks and notes

- **Irreversible.** Deleted files cannot be recovered. The confirmation dialog is the only safeguard.
- **Partial failure.** `JobService` continues past failures, so a folder can be partly deleted. The status line reports the first error.
- **Marks across directories.** Verified: `Panel::set_entries` drops marks for paths that are not in the new listing, so marks from another folder cannot be deleted by mistake.
- **Enter confirms.** Enter accepts the delete, as decided. It is easy to press by accident, so the dialog must show the item count clearly.
- **`confirm_delete = false`** removes the only safeguard. The user chose this explicitly in the config.

## Decisions

1. **Keys:** `Enter` accepts and `Esc` cancels. The existing `map_dialog_key` mapping (`Y` and `N` as aliases) is kept unchanged, so Move behaves the same.
2. **`confirm_delete` setting:** honored. When `false`, F8 deletes without a dialog. `src/domain/settings.rs` already loads the field.
3. **Dialog wording:** `Delete selected items?` and `Delete selected item?`, matching the Move dialog's question mark.

## Out of scope

- Undo or a trash folder.
- Deleting across panels or from a search result.
- Per-item confirmation.
