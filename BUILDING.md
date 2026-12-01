# FileCommando - AOT Native Binary Compilation Guide

## Overview

FileCommando is a Rust application that compiles to **Ahead-Of-Time (AOT) native machine code**. This means the application is fully compiled to native binaries before execution, with no runtime overhead, JVM, or garbage collection.

## Why AOT Compilation Matters

Traditional interpreted or JIT-compiled languages require a runtime environment. FileCommando, being written in Rust and compiled to AOT native binaries, provides:

| Feature | AOT Native (FileCommando) | JIT/Interpreted |
|---------|--------------------------|-----------------|
| Startup Time | <10ms | Seconds (with warmup) |
| Memory Usage | Minimal | 50-500MB+ |
| Performance | Native peak | Gradually optimizes |
| Deployment | Single binary | Runtime + code |
| Security | Difficult to reverse | Easier to analyze |
| Responsiveness | Instant | Jitter from GC |

## Compilation Process

```
Rust Source Code
        ↓
   rustc (Rust Compiler)
        ↓
   LLVM Backend
        ↓
  Native Machine Code
        ↓
  Executable Binary
        ↓
   Direct Execution (No Runtime!)
```

## Building for Different Scenarios

### 1. Standard Release Build (Recommended for Most Users)

```bash
cargo build --release
```

**Output**: `target/release/file_commando`

**Characteristics**:
- Fully optimized native code
- Symbols stripped (smaller size)
- Ready for immediate use
- ~5-15 seconds compilation time (depends on hardware)

### 2. Maximum Performance Build

For when you want the absolute fastest binary:

```bash
cargo build --release --profile release
```

This uses the configuration from `.cargo/config.toml` with:
- `opt-level = 3`: Highest LLVM optimizations
- `lto = "fat"`: Full link-time optimization
- `codegen-units = 1`: Maximum cross-unit optimization
- `target-cpu = native`: CPU-specific optimizations

**Result**: Largest binary, fastest execution on the target CPU

**Build time**: 30-60 seconds (much slower due to LTO)

### 3. Size-Optimized Build

For minimal binary size (e.g., embedded systems, distribution):

```bash
cargo build --release --profile release-size
```

**Characteristics**:
- Minimal file size
- Still extremely fast (Rust's size optimization doesn't sacrifice speed like C)
- Same security and performance benefits

**Result**: 20-40% smaller binary than standard release

### 4. Debug/Profiling Build

For development with performance tools:

```bash
cargo build --release --profile release-with-debug
```

**Characteristics**:
- Keeps debug symbols for profiling tools
- Full optimizations applied
- Larger file size (~2-3x)
- Can use `perf`, `flamegraph`, etc.

### 5. Fast Debug Build

For rapid development iteration:

```bash
cargo build  # or cargo build --debug
```

**Output**: `target/debug/file_commando`

**Characteristics**:
- Minimal compilation time (<2 seconds)
- No optimizations (slower execution)
- Full debug symbols
- Useful during development only

## Cross-Compilation

FileCommando can be compiled for different platforms from a single source tree.

### Supported Targets

```bash
# Linux x86_64 (most common)
rustup target add x86_64-unknown-linux-gnu
cargo build --release --target x86_64-unknown-linux-gnu

# Linux ARM64 (Raspberry Pi 4+, Modern ARM servers)
rustup target add aarch64-unknown-linux-gnu
cargo build --release --target aarch64-unknown-linux-gnu

# Linux ARMv7 (Raspberry Pi 3)
rustup target add armv7-unknown-linux-gnueabihf
cargo build --release --target armv7-unknown-linux-gnueabihf

# macOS Intel
rustup target add x86_64-apple-darwin
cargo build --release --target x86_64-apple-darwin

# macOS Apple Silicon
rustup target add aarch64-apple-darwin
cargo build --release --target aarch64-apple-darwin

# Windows
rustup target add x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc

# Windows (GNU)
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu

# FreeBSD
rustup target add x86_64-unknown-freebsd
cargo build --release --target x86_64-unknown-freebsd
```

**Result**: Each produces a fully native binary for that platform

## Installation

### System-Wide Installation

```bash
# Using cargo (adds to ~/.cargo/bin)
cargo install --path .

# Or manual installation
sudo cp target/release/file_commando /usr/local/bin/

# Verify installation
which file_commando
file_commando --version  # (if implemented)
```

### Local Installation

```bash
# Copy to current directory
cp target/release/file_commando ./file_commando

# Run directly
./file_commando
```

## Runtime Requirements

The AOT-compiled binary has **minimal runtime requirements**:

### Linux
- **glibc 2.17+** (most distributions from 2012+)
- Or **musl libc** (statically linked, works anywhere)
- Standard system libraries (libc, standard POSIX)

### macOS
- **10.7+** for Intel builds
- **11.0+** for Apple Silicon
- No additional runtime needed

### Windows
- **Windows 7+**
- No .NET Framework or redistributables needed
- Just the OS and standard Windows libraries

### Verifying Requirements

Check what libraries your binary needs:

```bash
# Linux
ldd ./target/release/file_commando
nm -D ./target/release/file_commando

# macOS
otool -L ./target/release/file_commando

# Windows
dumpbin /imports file_commando.exe
```

## Performance Characteristics

### Startup
- **Cold start**: <10ms on modern hardware
- **No warmup period**: Runs at full speed immediately
- **No runtime initialization**: Binary is ready instantly

### Memory
- **Base footprint**: 10-50MB depending on feature set
- **No garbage collection**: Deterministic memory usage
- **No pauses**: Rust's ownership model prevents GC jitter

### Runtime
- **Native performance**: CPU executes compiled machine code
- **Rust's zero-cost abstractions**: No overhead from language features
- **LLVM optimizations**: State-of-the-art compiler backend

## Binary Analysis

### Inspect the Compiled Binary

```bash
# File type
file ./target/release/file_commando

# Size
ls -lh ./target/release/file_commando

# Symbols
nm ./target/release/file_commando | head -20

# Sections
objdump -h ./target/release/file_commando

# Architecture
readelf -h ./target/release/file_commando  # Linux
file -b ./target/release/file_commando      # Cross-platform
```

### Understanding the Output

Example output:
```
./target/release/file_commando: ELF 64-bit LSB executable, x86-64, 
version 1 (GNU/Linux), statically linked, stripped
```

This tells us:
- **ELF 64-bit LSB**: Linux x86-64 executable
- **statically linked**: No dynamic dependencies (if configured)
- **stripped**: Debug symbols removed (smaller size)

## Troubleshooting

### "File not found" when running binary

The binary needs execute permissions:
```bash
chmod +x ./target/release/file_commando
./target/release/file_commando
```

### Binary is too large

Use the size-optimized profile:
```bash
cargo build --release --profile release-size
```

### Compilation takes too long

The `codegen-units = 1` setting slows compilation for better optimization. To speed up development:
```bash
cargo build  # Use debug build during development
cargo build --release --profile release  # Full optimization before release
```

### Binary won't run on another machine

Ensure you're compiling for the right target:
```bash
# Check target architecture
uname -m

# Compile for that architecture
cargo build --release --target x86_64-unknown-linux-gnu
```

### "GLIBC_X.XX not found" error

Your system's glibc is too old. Either:
1. Update your system
2. Use musl libc (statically linked)
3. Compile on the target system

## Advanced Topics

### Static Linking

To create a fully self-contained binary (no system library dependencies):

```bash
# Linux with musl (fully static)
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl

# Result: Single binary with no external dependencies
```

### Strip Debug Info Further

```bash
# Already done by default, but can be explicit:
strip --strip-all ./target/release/file_commando

# Or during build:
cargo build --release

# Check result
strip ./target/release/file_commando
```

### Profile-Guided Optimization (PGO)

For even more performance (advanced):

```bash
# Instrument the binary
RUSTFLAGS="-C llvm-args=-pgo-warn-missing-function" cargo build --release

# Run with real workloads
./target/release/file_commando < workload.txt

# Use profiling data to optimize
RUSTFLAGS="-C llvm-args=-use-sample-profile=file.prof" cargo build --release
```

### Time Compilation

```bash
# Measure build time
time cargo build --release

# See which dependencies are slow
cargo build --release -v | grep Compiling
```

## CI/CD Integration

### GitHub Actions Example

```yaml
name: Build Release Binaries

on:
  push:
    tags:
      - 'v*'

jobs:
  build:
    name: Build for ${{ matrix.target }}
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        include:
          - os: ubuntu-latest
            target: x86_64-unknown-linux-gnu
          - os: ubuntu-latest
            target: aarch64-unknown-linux-gnu
          - os: macos-latest
            target: x86_64-apple-darwin
          - os: macos-latest
            target: aarch64-apple-darwin
          - os: windows-latest
            target: x86_64-pc-windows-msvc

    steps:
      - uses: actions/checkout@v3
      - uses: dtolnay/rust-toolchain@stable
        with:
          targets: ${{ matrix.target }}
      
      - name: Build
        run: cargo build --release --target ${{ matrix.target }}
      
      - name: Upload artifact
        uses: actions/upload-artifact@v3
        with:
          name: file_commando-${{ matrix.target }}
          path: target/${{ matrix.target }}/release/file_commando*
```

## Performance Tuning

### Profile-Directed Benchmarking

```bash
# Build with optimizations
cargo build --release

# Profile the binary
perf record -g ./target/release/file_commando
perf report

# Generate flame graph
cargo install flamegraph
cargo flamegraph --release
```

### Common Optimizations Already Applied

The `.cargo/config.toml` already includes:
- ✅ Level 3 optimizations (`opt-level = 3`)
- ✅ Link-time optimization (`lto = "fat"`)
- ✅ Single codegen unit (`codegen-units = 1`)
- ✅ Native CPU targeting (`target-cpu = native`)
- ✅ Panic abort mode (`panic = "abort"`)

## Summary

FileCommando is compiled to native machine code that:

1. **Runs immediately** - no startup delay or warmup
2. **Requires no runtime** - just the OS and standard libraries
3. **Performs optimally** - full LLVM optimizations applied
4. **Deploys as a single binary** - copy and run
5. **Works across platforms** - build for your target once

The AOT compilation model provides security, reliability, and performance unmatched by interpreted or JIT-compiled languages.
