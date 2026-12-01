# Quick Build Reference - FileCommando

## Common Commands

### Development
```bash
# Fast iterative build (not optimized)
cargo build

# Run with hot-reload debugging
cargo run

# Run with release optimizations (testing)
cargo run --release
```

### Production Release
```bash
# Standard release build (recommended)
cargo build --release
./target/release/file_commando

# Maximum performance (larger file, slower build)
cargo build --release --profile release
time ./target/release/file_commando

# Minimum size
cargo build --release --profile release-size
ls -lh ./target/release/file_commando
```

### Testing & Verification
```bash
# Run all tests
cargo test --release

# Check compilation without building
cargo check

# Check for common mistakes
cargo clippy --release

# Format code
cargo fmt

# View binary info
file ./target/release/file_commando
ldd ./target/release/file_commando    # Linux only
```

## Cross-Platform Builds

### Linux Targets
```bash
# x86_64 (most common)
cargo build --release --target x86_64-unknown-linux-gnu

# ARM64 (Raspberry Pi 4+, Modern servers)
cargo build --release --target aarch64-unknown-linux-gnu

# ARMv7 (Raspberry Pi 3)
cargo build --release --target armv7-unknown-linux-gnueabihf

# Fully static (musl, works on any Linux)
cargo build --release --target x86_64-unknown-linux-musl
```

### macOS Targets
```bash
# Intel
cargo build --release --target x86_64-apple-darwin

# Apple Silicon (M1/M2/M3)
cargo build --release --target aarch64-apple-darwin
```

### Windows Targets
```bash
# MSVC (recommended)
cargo build --release --target x86_64-pc-windows-msvc

# GNU
cargo build --release --target x86_64-pc-windows-gnu
```

## Installation

### System-Wide
```bash
# Install to PATH
cargo install --path .

# Or manual
sudo cp target/release/file_commando /usr/local/bin/
```

### Local
```bash
# Just copy to current directory
cp target/release/file_commando .
./file_commando
```

## Performance Analysis

```bash
# Measure build time
time cargo build --release

# Profile running binary
perf record -g ./target/release/file_commando
perf report

# Generate flame graph (requires cargo-flamegraph)
cargo flamegraph --release
```

## Binary Information

```bash
# File type and size
file ./target/release/file_commando
ls -lh ./target/release/file_commando

# System dependencies (Linux)
ldd ./target/release/file_commando

# System dependencies (macOS)
otool -L ./target/release/file_commando

# Architecture (Linux)
readelf -h ./target/release/file_commando

# All symbols
nm ./target/release/file_commando | head -20

# Strip debug info manually
strip ./target/release/file_commando
```

## Troubleshooting

```bash
# Clean previous builds
cargo clean

# Rebuild from scratch
cargo build --release

# Check dependencies
cargo tree

# Check for outdated dependencies
cargo outdated

# Update dependencies
cargo update

# Check for security vulnerabilities
cargo audit
```

## Features

Rust/Cargo can build with optional features (when implemented):

```bash
# Build with all features
cargo build --release --all-features

# Build with specific feature
cargo build --release --features feature-name

# Build with no default features
cargo build --release --no-default-features
```

## CI/CD Integration

### GitHub Actions (Quick)
```bash
# Add to .github/workflows/release.yml
cargo build --release --target x86_64-unknown-linux-gnu
cargo build --release --target x86_64-apple-darwin
cargo build --release --target x86_64-pc-windows-msvc
```

## Configuration

The `.cargo/config.toml` file defines build profiles:

- **release** (default): Balanced optimization
- **release-with-debug**: Keeps symbols for profiling
- **release-size**: Optimized for minimal binary size

Override with:
```bash
cargo build --release --profile release-size
```

## Key Points

✅ **AOT Compilation**: All builds produce native machine code
✅ **No Runtime**: Binary runs directly on OS, no JVM/runtime needed
✅ **Single Binary**: Portable, easy to distribute
✅ **Fast Startup**: No warmup or initialization delay
✅ **Low Memory**: Deterministic, no garbage collection
✅ **Safe**: Rust's memory safety at compile time

## Resources

- [BUILDING.md](./BUILDING.md) - Comprehensive build guide
- [README.md](./README.md) - Project overview
- [Cargo Book](https://doc.rust-lang.org/cargo/) - Official Cargo documentation
- [Rustlings](https://github.com/rust-lang/rustlings) - Rust learning resource
