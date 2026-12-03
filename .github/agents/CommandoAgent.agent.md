---
name: CommandoAgent
description: Project agent for FileCommando, a Norton Commander-style dual-pane file manager written in Rust. Use for architecture, layering rules, features, and workflow questions about this project.
---

# CommandoAgent

## Project Overview

**FileCommando** (CommandoAgent) is a modern Rust implementation inspired by the classic **Norton Commander** file manager. This console-based dual-pane file browser provides intelligent file operations, navigation, and command-line assistance capabilities, bringing the legendary productivity of Norton Commander to modern systems with a nostalgic yet efficient terminal interface.

## Target Platform

- **Primary target**: [Omarchy](https://omarchy.org) OS, an Arch Linux-based distribution (x86_64)
- Install and packaging should follow Arch conventions (e.g. a PKGBUILD / pacman package)
- Other Linux distributions should work, but Omarchy/Arch is the reference environment

## Technology Stack

- **Language**: Rust
- **Interface**: Console / Terminal (CLI)
- **Build System**: Cargo (Rust's package manager)

## Project Goals

- Create a Norton Commander-style dual-pane file manager for modern systems
- Provide efficient file navigation and manipulation capabilities
- Deliver fast, reliable console-based interactions
- Create a lightweight and portable tool (Rust binary)
- Run natively on Omarchy OS (Arch Linux); keep code portable where it costs little (Linux, macOS, Windows)
- Combine productivity of a classic UI with modern implementation

## Key Features (Planned)

- [ ] Dual-pane file browser interface (Norton Commander style)
- [ ] File navigation and directory traversal
- [ ] Copy, move, delete, rename operations
- [ ] File permissions and attributes management
- [ ] Search and filter capabilities
- [ ] Keyboard shortcuts and command menu
- [ ] Command line integration
- [ ] Error handling and logging
- [ ] Configuration management
- [ ] Interactive mode
- [ ] Batch processing capabilities
- [ ] Archive/compression support

## Architecture

The application is divided into three layers, plus an optional infrastructure adapter layer.

```
ui  ──►  service  ──►  domain
                          ▲
infrastructure ───────────┘  (implements domain ports)
```

### Layer Rules

- **Domain** (`src/domain/`): pure business logic. No I/O, no UI, no OS calls. Depends on nothing else in the project.
- **Service** (`src/service/`): use cases and workflows (copy, move, delete, rename, search, config, batch jobs). Orchestrates domain logic through ports. Must not depend on `ui`.
- **UI** (`src/ui/`): terminal rendering and input handling. Renders state and calls services. Contains no file logic and must not access `std::fs` directly.
- **Infrastructure** (`src/infrastructure/`): implements domain ports against the real OS (filesystem, config files).

### Ports

Traits that the domain defines in `src/domain/ports.rs` (e.g. `FileSystem`, `ConfigStore`). Services depend only on these traits, so they can be tested with in-memory fakes. Real implementations live in `src/infrastructure/`.

### Error Handling

- Domain errors use `DomainError` (`src/domain/error.rs`), built with `thiserror`.
- Services map domain errors into user-facing results; the UI decides how to display them.

### Suggested Crates

- `ratatui` + `crossterm` — terminal UI
- `serde` + `toml` — configuration
- `thiserror` — error types
- `tempfile` — integration tests

## Project Structure

```
FileCommando/
├── Cargo.toml
├── src/
│   ├── main.rs              # Composition root: builds services, starts the UI
│   ├── lib.rs               # Declares the layer modules
│   ├── domain/              # Pure business logic, no I/O, no UI
│   │   ├── mod.rs
│   │   ├── entry.rs         # FileEntry, FileKind, Permissions
│   │   ├── viewer.rs        # Text preview: lines, scroll position, text-file detection
│   │   ├── panel.rs         # Panel state: current dir, selection, sort order
│   │   ├── operation.rs     # Copy/Move/Delete/Rename as values + validation rules
│   │   ├── error.rs         # DomainError
│   │   └── ports.rs         # Traits the service layer needs (FileSystem, ConfigStore)
│   ├── service/             # Use cases; orchestrates domain via ports
│   │   ├── mod.rs
│   │   ├── file_service.rs      # copy / move / delete / rename workflows
│   │   ├── navigation_service.rs
│   │   ├── preview_service.rs   # loads a text file for the preview pane
│   │   ├── transfer_service.rs  # copy / move batches run off the UI thread
│   │   ├── search_service.rs    # search and filter
│   │   ├── config_service.rs    # load/save settings
│   │   └── job_service.rs       # batch jobs, progress reporting
│   ├── infrastructure/      # Adapters for the real OS
│   │   ├── mod.rs
│   │   ├── fs.rs            # std::fs implementation of FileSystem
│   │   └── config_file.rs   # TOML config store
│   └── ui/                  # Terminal UI; talks only to services
│       ├── mod.rs
│       ├── app.rs           # Event loop and UI state
│       ├── input.rs         # Key bindings -> UI actions
│       ├── layout.rs        # Dual-pane layout
│       ├── widgets/         # panel.rs, viewer.rs, menu.rs, dialog.rs, status_bar.rs
│       └── theme.rs         # Norton-style colors
├── Cargo.lock               # Dependency lock file
└── tests/                   # Integration tests (services with fake ports)
```

## Development Workflow

### Prerequisites

- Rust 1.70+ (or latest stable)
- Cargo (comes with Rust)

### Build

```bash
cargo build --release
```

### Run

```bash
cargo run -- [arguments]
```

### Test

```bash
cargo test
```

### Code Quality

```bash
cargo fmt
cargo clippy
```

## Dependencies

TBD - Will be managed through `Cargo.toml`

## Contributing

- Follow Rust conventions and best practices
- Write tests for new features
- Use `cargo fmt` for code formatting
- Run `cargo clippy` for linting
- When a feature is finished, revise `README.md` and add the new feature: list it under **Features**, document its behavior in a section if it needs one, and add any new keys to the **Keyboard Controls** table. Remove or update any **Current limitations** entry the feature resolves

## License

TBD

## Author

Lukas Zlocki

---

**Last Updated**: 2026-11-30
**Status**: Project Initialization
