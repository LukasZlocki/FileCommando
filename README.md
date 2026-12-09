# FileCommando

A terminal file manager written in Rust, with a Norton Commander style dual-pane interface built on [ratatui](https://ratatui.rs/).

![FileCommando dual-pane interface](docs/screenshot.png)

## Features

- **Dual-pane navigation** - two independent panels, each with its own directory and selection
- **File information** - creation dates and human-readable sizes in both panels, configurable independently
- **Copy and move** - F5 / F6 copy or move marked items (or the item under the cursor) to the other panel, with a confirmation dialog and live progress
- **Delete** - F8 deletes marked items (or the item under the cursor), recursively for folders, after a confirmation dialog. The dialog can be turned off with `confirm_delete = false`
- **Multi-select** - mark several entries with `Insert` and act on them together
- **Type-ahead search** - type letters in the active panel to jump to the nearest file or folder whose name starts with them, see [Type-ahead search](#type-ahead-search)
- **Text preview** - press `Enter` on a `.md`, `.markdown` or `.txt` file to read it in the other panel, with Markdown syntax highlighting, see [Text preview](#text-preview)
- **Background transfers** - copy and move run on a worker thread, so the UI stays responsive
- **Configuration via TOML** - settings are read from a simple config file
- **Single native binary** - built with `cargo build --release`, no runtime needed

### Current limitations

FileCommando is in early development. The following are visible in the UI but not implemented yet:

- **Rename (F2)** shows a "not wired up yet" message in the status bar
- The `show_hidden` setting is loaded but does not change behavior yet

## File information

Both panels show creation dates and sizes by default. Dates use UTC and the
`dd.MM.YYYY` format, so the displayed date may differ from the local date near
midnight. A date is blank when the filesystem does not provide a creation time.

File sizes use decimal units (1 KB = 1,000 bytes), for example `512 B`,
`4.2 KB`, or `5 MB`. Directories show `<DIR>` instead of a size; symlinks and
other non-file entries show `-`. On narrow panels, the size column is hidden
first, followed by the date column if needed, to preserve space for names.

Either column can be turned off in the [configuration](#configuration).

## Text preview

Pressing `Enter` on a `.md`, `.markdown` or `.txt` file (extensions are matched case-insensitively) opens it in the inactive panel. The file list in the other panel is hidden while the preview is open.

- The active panel does not change, so you can keep browsing and press `Enter` on another text file to replace the preview
- Press `Tab`, `←` or `→` to move focus into the preview, then scroll with `↑` / `↓` (one line) or `PageUp` / `PageDown` (one page)
- Press `Tab`, `←` or `→` again to return to the file list
- Press `Esc` to close the preview and return focus to the file pane
- Long lines wrap to the width of the panel
- Files larger than 1 MiB show only their first 1 MiB, with a `(truncated)` marker in the title
- Files containing NUL bytes are treated as binary and are not previewed; the status bar reports "is not a text file"
- Tabs are shown as four spaces, and CRLF line endings are handled

### Markdown highlighting

In `.md` and `.markdown` files the preview colours Markdown syntax. Text size cannot change in a terminal, so headings are shown with colour and weight only; `.txt` files are not styled.

- Headings: `#` blue bold, `##` light blue bold, `###` light blue. Levels 4 to 6 are plain text
- Fenced code blocks (```` ``` ```` or `~~~`) are yellow, so `# comment` lines inside them are not headings
- Front matter (a `---` block at the top of the file), block quotes, list markers, task boxes (`- [ ]`), horizontal rules and table rows are coloured
- Inline bold, italic, strikethrough, `code`, links and images are styled; escape a marker with `\` to show it literally

## Type-ahead search

Typing a letter in the active panel moves the selection to the nearest file or folder whose name starts with the typed letters. Each further letter narrows the search, for example `t` finds the first name starting with "t", and `ta` the first name starting with "ta".

- Matching is case-insensitive, and the search starts at the selected row and wraps around the end of the list
- The status bar shows the search as `Find: <letters>` while it is active
- A letter with no match is ignored: the selection and the search stay as they were
- Any other key (arrows, `Enter`, `Backspace`, `Tab`, `Insert`, `F5`-`F8`, and so on) ends the search
- Each panel keeps its own search, and letters are not used for search while the preview is focused

## Keyboard Controls

| Key | Action |
| --- | --- |
| `↑` / `↓` | Move the selection |
| `PageUp` / `PageDown` | Move the selection by one page |
| `Enter` | Open the selected directory, or preview a `.md` / `.markdown` / `.txt` file in the other panel |
| `Backspace` | Go to the parent directory |
| `Tab` / `←` / `→` | Switch the active panel (into the preview, when one is open) |
| `↑` / `↓` / `PageUp` / `PageDown` (preview focused) | Scroll the preview |
| `Esc` | Close the preview, or quit when no preview is open |
| `Insert` | Mark or unmark the item under the cursor |
| `F5` | Copy marked items (or the selected item) to the other panel |
| `F6` | Move marked items (or the selected item) to the other panel |
| `F7` | Create a new folder in the active panel (type a name, `Enter` to create, `Esc` to cancel) |
| `F8` | Delete marked items (or the selected item), after a confirmation dialog unless `confirm_delete = false` |
| `Ctrl+R` | Refresh the active panel |
| `y` / `Enter` | Confirm a dialog |
| `n` / `Esc` | Cancel a dialog |
| Letters (`a`-`z`, and other characters) | Type-ahead search in the active panel, see [Type-ahead search](#type-ahead-search) |
| `F10` | Quit |

The bottom bar shows the most important keys. The status bar shows the active panel and the position of the selection in each panel.

## Getting Started

### Prerequisites

- Rust 1.70+ with Cargo ([install via rustup](https://rustup.rs/))
- A C linker toolchain for your platform (gcc or clang on Linux, Xcode Command Line Tools on macOS, MSVC on Windows)

### Run from source

```bash
cargo run --release
```

FileCommando opens both panels in the directory it was started from.

### Build a release binary

```bash
cargo build --release
./target/release/file_commando
```

### Install

```bash
# Installs to ~/.cargo/bin (make sure it is in your PATH)
cargo install --path .
```

Or copy the binary manually:

```bash
cp target/release/file_commando ~/.local/bin/
```

## Configuration

FileCommando reads its settings from a TOML file at:

- `$XDG_CONFIG_HOME/file_commando/config.toml`, if `XDG_CONFIG_HOME` is set
- otherwise `~/.config/file_commando/config.toml`

If the file does not exist, defaults are used. Example:

```toml
show_hidden = false
confirm_delete = true
show_created_date = true
show_size = true
```

| Key | Default | Status |
| --- | --- | --- |
| `show_hidden` | `false` | Loaded, not applied yet |
| `confirm_delete` | `true` | Applied: when `true`, F8 asks for confirmation before deleting |
| `show_created_date` | `true` | Show creation dates in file panels |
| `show_size` | `true` | Show file sizes in file panels |

Set either option to `false` to hide its column. For example, to hide sizes but
keep creation dates:

```toml
show_size = false
show_created_date = true
```

Missing settings use their defaults, including in existing configuration files.
Restart FileCommando after changing the configuration.

## Development

### Project layout

```
src/
├── main.rs              # Entry point: loads config, starts the TUI
├── lib.rs
├── domain/              # Core models: entries, panels, operations, settings, ports
├── service/             # Use cases: navigation, transfers, jobs, search, config
├── infrastructure/      # Adapters: filesystem access, TOML config file
└── ui/                  # ratatui application, key mapping, widgets, theme
tests/                   # Integration tests (dual panel, file service, infrastructure)
```

The code is organized in layers: the UI depends on services, services depend on domain ports, and infrastructure implements those ports.

### Running tests

```bash
cargo test
```

### Documentation

Additional build and setup notes live in the repository root: [BUILDING.md](BUILDING.md), [BUILD_QUICK_REFERENCE.md](BUILD_QUICK_REFERENCE.md), [AOT_NATIVE_SETUP.md](AOT_NATIVE_SETUP.md), [SETUP_GUIDE.md](SETUP_GUIDE.md), and the planning notes in [FILE_TRANSFER_PLAN.md](FILE_TRANSFER_PLAN.md).

## Troubleshooting

**Binary won't run** - make sure it is executable:

```bash
chmod +x ./target/release/file_commando
```

**Command not found** - run it with the full path (`./target/release/file_commando`) or install it into a directory on your `PATH`.

## License

Licensed under either of [MIT](https://opensource.org/licenses/MIT) or [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0), at your option, as declared in `Cargo.toml`.
