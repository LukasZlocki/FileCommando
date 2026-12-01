# File Transfer Feature Plan

Copy (F5) and move (F6) files and folders from the active panel into the directory shown in the other panel. Items are marked with Insert. Move asks for confirmation first.

## Requirements

- **Insert** toggles the mark on the item under the cursor in the active panel, then moves the cursor down one row.
- **F5 (copy):** operates on all marked items in the active panel. If nothing is marked, it operates on the item under the cursor. Runs immediately, with no confirmation.
- **F6 (move):** same sources as F5. Shows a confirmation dialog before anything is moved.
- **Destination:** the current directory of the inactive panel.
- **Name clashes:** the existing destination item is replaced. Directories are replaced whole.
- **Background execution:** transfers run on a worker thread so the UI stays responsive. Progress is shown in the status line.
- **Feedback:** the status line reports the result, for example `Copied 3 items, 1 failed: ...`.

## Existing code to reuse

| Area | File | What it provides |
| --- | --- | --- |
| Key mapping | `src/ui/input.rs` | `Insert` → `ToggleMark`, `F5` → `Copy`, `F6` → `Move` already exist |
| Marks | `src/domain/panel.rs` | `marked: BTreeSet<PathBuf>`, `toggle_mark()` |
| Operations | `src/domain/operation.rs` | `FileOperation::{Copy, Move}` and `validate()` |
| Batch runner | `src/service/job_service.rs` | `JobService::run` with progress callback and `JobReport` |
| Filesystem | `src/infrastructure/fs.rs` | recursive `copy`, `move_path` |
| Confirmation widget | `src/ui/widgets/dialog.rs` | `ConfirmDialog` (currently unused) |

`App::handle` in `src/ui/app.rs` currently stubs Copy and Move with `"... is not wired up yet"`.

## Design

### Layer responsibilities

- **Domain** (`src/domain/`): pure logic, no I/O.
  - `plan_transfer(sources, dest_dir, kind) -> Vec<FileOperation>`. Each source maps to `dest_dir.join(file_name)`.
- **Infrastructure** (`src/infrastructure/fs.rs`): real filesystem access.
  - `move_path` falls back to recursive copy then delete when `rename` fails with `EXDEV` (cross-device).
  - Overwrite: remove an existing destination before copy or move.
- **Service** (`src/service/`): `TransferService`.
  - Builds the plan from sources and destination.
  - Checks which destinations already exist, through the `FileSystem` port. Used for the move confirmation summary.
  - Runs the plan through `JobService`.
- **UI** (`src/ui/`): renders state and forwards input. No `std::fs` calls.

### Source selection

1. If the active panel has marks, sources are all marked paths.
2. Otherwise, sources are the selected entry, if any.
3. The `..` parent entry is never a source (it is not a real entry).

### Insert behaviour

`Action::ToggleMark` toggles the mark on the selected entry, then calls `move_selection(1)`. The cursor stops at the last row.

### Copy flow (F5)

1. Build sources and destination.
2. `TransferService` plans the operations.
3. Start the job on a worker thread.
4. Main loop receives progress over a channel and redraws the status line.
5. On completion: reload both panels, clear marks for successful sources in the source panel, show the result.

### Move flow (F6)

1. Build sources and destination, as for copy.
2. `TransferService` plans the operations and counts destinations that already exist.
3. Store a `PendingTransfer { operations, kind, summary }` in `App`. Do not run anything yet.
4. Draw `ConfirmDialog` over the panels. Message example: `Move 3 items to /home/x/backup? 2 existing items will be replaced.`
5. Input while the dialog is open (separate mapping in `src/ui/input.rs`):
   - `Enter` or `Y`: confirm. Clear `pending`, start the job as in the copy flow.
   - `Esc` or `N`: cancel. Clear `pending`, status shows `Move cancelled`.
   - Any other key is ignored.
6. `App::run` chooses the key mapping based on `pending.is_some()`.

### Status and progress

- While running: `Copying 4/10...` or `Moving 4/10...`.
- On finish: `Copied 3 items, 1 failed: <first error>`. Include the full failure list in a later iteration if needed.

## Implementation steps

1. **Domain:** add `plan_transfer` and its unit tests.
2. **Infrastructure:** add the `EXDEV` fallback to `move_path`. Make overwrite remove the existing destination first.
3. **Service:** add `TransferService` with `plan`, `count_existing`, and `run`. Wire it to `JobService`.
4. **UI input:** add a modal key mapping in `src/ui/input.rs`.
5. **UI app:** add `pending` state, handle `ToggleMark` cursor advance, handle Copy and Move, handle the worker thread and progress channel.
6. **UI rendering:** draw `ConfirmDialog` when `pending` is set. Grow the dialog height if the message needs more lines.
7. **Docs:** update the function-key and help text in `src/ui/widgets/menu.rs` if needed.

## Tests

Add focused cases only, in existing test files.

- `tests/dual_pane.rs`:
  - F5 with marks runs copies to the inactive panel's directory.
  - F5 with no marks copies the item under the cursor.
  - Insert moves the cursor down by one row.
  - F6 opens a pending confirmation and performs no filesystem operations.
  - Confirm runs the moves and clears `pending`.
  - Cancel runs nothing and clears `pending`.
  - Ignored keys while the dialog is open do not change the active panel or cursor.
- `tests/file_service.rs`:
  - Move falls back to copy and delete when `rename` fails with `EXDEV`.
  - Overwrite replaces an existing destination file.
  - Source equal to destination is rejected.
- Domain unit tests for `plan_transfer` (maps each source to `dest_dir.join(name)`).

## Risks and notes

- **Overwriting directories** discards the destination's previous contents. The confirmation message counts top-level replacements only.
- **Cross-device moves** of large trees are slow. A failure midway leaves a partial result. The job continues past failures, so this is reported rather than aborting.
- **Worker thread** requires the filesystem adapter to be `Send + 'static`. `StdFileSystem` is a unit struct, so this should hold.
- **Symlinks** are copied by `fs::copy`, which follows them. Decide whether symlinks should be recreated instead. Not part of this iteration.

## Out of scope

- Undo.
- Per-conflict prompts (overwrite is always on).
- Progress bars with byte counts.
- Copy or move to a remote or non-local destination.
