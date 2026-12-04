# Implementation Plan: File Creation Date and Size

## Goal

Show each file's creation date and human-readable size in both file panels.
Both columns are enabled by default and can be configured independently in the
TOML configuration file. This plan covers implementation only; no application
code is changed by the plan itself.

## Agreed behavior

- **Date:** creation date in UTC, formatted `dd.MM.YYYY`, for example
  `04.12.2026`. UTC can differ from the local calendar date near midnight.
- **Size:** human-readable values such as `4.2 KB`, `5 MB`, and `6 GB`, using
  decimal units (1 KB = 1,000 bytes). Show bytes below 1 KB, one decimal place
  when needed, and no trailing `.0`; for example `512 B`, `4.2 KB`, `5 MB`.
- **Configuration:** `show_created_date` and `show_size` are independent
  booleans, both defaulting to `true`. Configuration is file-only; no runtime
  toggle or new keyboard shortcut.
- **Unavailable creation date:** display a blank date cell, never a modified
  date labeled as creation time. Some filesystems and platforms do not expose
  creation time.
- **Non-files:** show `<DIR>` for directories and a placeholder such as `-`
  for symlinks and other entries rather than presenting their current `0` size
  as a file size. Do not calculate directory sizes or follow symlinks.

## Current implementation

- [FileEntry](src/domain/entry.rs) already stores file size, but has no creation
  timestamp. Non-file entries currently receive size `0`.
- [StdFileSystem::list_dir](src/infrastructure/fs.rs) uses
  `symlink_metadata`; its existing metadata can provide a creation timestamp
  when supported.
- [PanelWidget](src/ui/widgets/panel.rs) renders a mark, icon, and name.
  [App::draw](src/ui/app.rs) constructs a widget for each visible file panel.
- [Settings](src/domain/settings.rs) already uses `#[serde(default)]`, and
  [main.rs](src/main.rs) loads settings at startup via the existing config
  service. There is currently no settings UI.

## Implementation

1. **Extend entry metadata**
   - Add `created: Option<SystemTime>` to `FileEntry`.
   - Populate it from `Metadata::created()` in `StdFileSystem::list_dir`.
     Treat unsupported creation timestamps as unavailable; propagate other
     metadata errors through the existing `DomainError` mapping instead of
     silently hiding them.
   - Retain `symlink_metadata` semantics and existing file-size and sorting
     behavior. Update `FileEntry` constructors in
     [tests/dual_pane.rs](tests/dual_pane.rs) and any other affected fixtures.

2. **Add configuration**
   - Add `show_created_date: bool` and `show_size: bool` to `Settings`, both
     `true` in `Default`. Existing TOML files remain valid and inherit the new
     defaults through `#[serde(default)]`.
   - Pass the relevant settings from `App::draw` to both `PanelWidget` instances.
     No settings screen, config-writing action, or shortcut is required; edits
     take effect when the application is restarted.
   - Example configuration:

     ```toml
     show_created_date = true
     show_size = true
     ```

3. **Format and render**
   - Implement small, testable formatting helpers for UTC dates and decimal
     sizes. Use an existing suitable date library or add a direct dependency if
     needed, checking its compatibility with the project's Rust version; do not
     hand-roll calendar conversion. Handle pre-epoch and out-of-range timestamps
     explicitly.
   - Use `B`, `KB`, `MB`, `GB`, and larger units as needed. Round to one
     decimal place, omit a trailing `.0`, and promote a rounded `1000` to the
     next unit. Cover zero, boundaries, and large values without overflow.
   - Compute available width inside panel borders. Keep the mark, icon, name,
     selection highlighting, scrolling, parent row, and existing colors intact.
     Right-align the size and show the date in a 10-cell column; hidden columns
     consume no space.
   - Reserve at least 12 display cells for the mark, icon, and name where space
     allows. If both enabled columns do not fit, omit size first, then date;
     do not change the stored settings. At smaller widths safely clip the name
     area. Use terminal display width rather than character count for Unicode
     names and icons; declare a direct dependency if a suitable helper is not
     exposed by existing direct dependencies.
   - Render missing or unrepresentable creation dates as blank cells. Ensure
     truncation and padding never cause metadata to overlap neighboring columns
     or panels.

4. **Update documentation**
   - Update [README.md](README.md) with the feature, the two configuration
     options and defaults, config path, restart requirement, UTC date behavior,
     decimal units, and unavailable-date behavior. Update any related
     limitations. Keyboard controls remain unchanged.

## Tests and verification

- **Formatting:** deterministic UTC dates including a leap day and a
  pre-epoch instant; size zero, values around unit boundaries, rounding,
  promotion, and large values. Do not depend on the machine's timezone.
- **Filesystem:** compare the listed creation timestamp with the same file's
  `Metadata::created()` result; cover unsupported creation times where
  practical, without assuming the test filesystem supports birth time.
- **Configuration:** load an old configuration without the new keys; test
  each option disabled independently and both disabled. Verify omitted keys
  still default to enabled.
- **Panel rendering:** render to a Ratatui buffer and verify all four setting
  combinations, file/directory/symlink rows, missing date, both panels, narrow
  widths, and wide or long Unicode names. Verify selection and parent row
  behavior remain intact.
- Run focused tests for the changed modules and integration tests, then
  `cargo fmt --check` and `cargo clippy --all-targets`. Manually check the
  default display and both individual configuration switches in the running
  application.

## Expected files

- [src/domain/entry.rs](src/domain/entry.rs) and
  [src/domain/settings.rs](src/domain/settings.rs)
- [src/infrastructure/fs.rs](src/infrastructure/fs.rs)
- [src/ui/widgets/panel.rs](src/ui/widgets/panel.rs) and
  [src/ui/app.rs](src/ui/app.rs)
- [tests/dual_pane.rs](tests/dual_pane.rs),
  [tests/infrastructure.rs](tests/infrastructure.rs), and relevant widget or
  formatter tests
- [README.md](README.md), and [Cargo.toml](Cargo.toml) /
  [Cargo.lock](Cargo.lock) if direct dependencies are needed
