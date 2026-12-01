# FileCommando

A high-performance terminal file manager built in Rust with a beautiful TUI interface.

## Features

- Dual-pane file navigation
- Real-time search
- Batch file operations
- Configuration via TOML
- Cross-platform support
- **Fully compiled to native AOT binaries** for direct execution without runtime dependencies

## Building and Compilation

### Prerequisites

- Rust 1.70+ ([install from rustup.rs](https://rustup.rs/))
- Standard build tools (gcc/clang on Linux, Xcode on macOS, MSVC on Windows)

### Quick Start

```bash
# Build and run directly
cargo run --release

# Or build a release binary
cargo build --release
```

The resulting binary will be located at `target/release/file_commando`.

### AOT Native Binary Compilation

FileCommando is compiled to **Ahead-Of-Time (AOT) native machine code** that runs directly on your system without requiring a runtime or JVM. This provides:

- **Zero cold-start overhead** - runs instantly
- **Minimal memory footprint** - no garbage collector
- **Maximum performance** - fully optimized native code
- **Self-contained** - no external Rust runtime dependencies
- **Cross-platform** - compile once per target platform

#### Production Release Build

For the most optimized native binary:

```bash
cargo build --release
```

This creates an optimized AOT native binary at `target/release/file_commando` with:
- Full LLVM optimizations (`opt-level = 3`)
- Link-time optimization (LTO)
- Stripped debug symbols for minimal size
- Native platform-specific optimizations

#### Building with Maximum Optimization

Create or modify `.cargo/config.toml` for even more aggressive optimizations:

```toml
[build]
# Use all CPU cores for linking
jobs = 0

[profile.release]
# Level 3 optimization (most aggressive)
opt-level = 3
# Enable Link-Time Optimization
lto = "fat"
# Enable Code Generation Units = 1 for maximum optimization
codegen-units = 1
# Strip all symbols for smallest binary
strip = true
# Optimize for speed
prefer-dynamic = false
```

Build with this configuration:

```bash
cargo build --release
```

This results in a fully optimized native binary with minimal size and maximum performance.

#### Size-Optimized Build

If you prefer a smaller binary:

```toml
[profile.release]
opt-level = "z"           # Optimize for size
lto = "fat"               # Full LTO
codegen-units = 1         # Maximum optimization
strip = true              # Strip debug symbols
```

#### Cross-compilation

Compile for other platforms:

```bash
# Linux x86_64 (most common)
cargo build --release --target x86_64-unknown-linux-gnu

# macOS (Intel)
cargo build --release --target x86_64-apple-darwin

# macOS (Apple Silicon)
cargo build --release --target aarch64-apple-darwin

# Windows
cargo build --release --target x86_64-pc-windows-msvc

# Linux ARM64
cargo build --release --target aarch64-unknown-linux-gnu

# Linux ARMv7
cargo build --release --target armv7-unknown-linux-gnueabihf
```

First install the target toolchain:

```bash
rustup target add <target-name>
```

### Installation

After building, you can install the binary to your system:

```bash
# Install to ~/.cargo/bin/ (must be in PATH)
cargo install --path .

# Or manually copy the binary
cp target/release/file_commando /usr/local/bin/
# or
sudo cp target/release/file_commando /usr/local/bin/
```

## Runtime Requirements

No runtime is required. The AOT-compiled binary runs directly on:

- **Linux**: glibc 2.17+ or musl libc (depending on build)
- **macOS**: 10.7+ (Intel) or 11.0+ (Apple Silicon)
- **Windows**: Windows 7+

## Development

### Running with Debug Symbols

For debugging or profiling:

```bash
cargo build --release  # Keeps debug info by default
```

### Running Tests

```bash
cargo test --release
```

### Benchmarking

```bash
cargo build --release
./target/release/file_commando
```

## Performance Characteristics

As a natively compiled Rust application:

- **Startup**: <10ms on modern hardware
- **Memory**: Minimal footprint, no GC pauses
- **Responsiveness**: Native performance, no VM overhead
- **Portability**: Binary runs on target platform immediately after compilation

## Troubleshooting

### Binary won't run

Ensure the binary has execute permissions:

```bash
chmod +x ./target/release/file_commando
```

### "File not found" error when running

Use the absolute path or ensure the binary is in your PATH:

```bash
./target/release/file_commando
# or
file_commando  # if installed to /usr/local/bin
```

### Large binary size

The debug build is significantly larger. Use `cargo build --release` for production.

## Architecture

FileCommando uses a layered architecture:

```
┌─────────────────────────────────────┐
│          UI Layer (TUI)             │  Built with ratatui
├─────────────────────────────────────┤
│        Service Layer               │  Business logic
├─────────────────────────────────────┤
│        Domain Layer                │  Core models
├─────────────────────────────────────┤
│    Infrastructure Layer            │  File system, config
└─────────────────────────────────────┘
```

All code is compiled to native machine code for maximum performance.

## License

[Specify your license here]

## Contributing

[Contribution guidelines here]
