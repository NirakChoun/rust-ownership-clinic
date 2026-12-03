# Rust Ownership & Borrowing Clinic

An educational Rust library that investigates eight common ownership,
borrowing, lifetime, and type errors. Each case pairs a deliberately
invalid example with a minimal safe correction, an explanation of the
compiler diagnostic, a C comparison, and tests for the corrected behavior.

## Case roadmap

| Case | Scenario | Status |
| --- | --- | --- |
| 01 | Use after move | Implemented |
| 02 | Conflicting mutable borrows | Implemented |
| 03 | Mutation while borrowed | Implemented |
| 04 | Returning a reference to a local | Implemented |
| 05 | `String` versus `&str` mismatch | Implemented |
| 06 | Moving an element out of a `Vec` | Implemented |
| 07 | Borrowing across a vector `push` | Implemented |
| 08 | Missing lifetime annotation | Implemented |

## Requirements

- Stable Rust and Cargo with support for Rust Edition 2024 (Rust 1.85 or later).
- The rustfmt and Clippy components.
- No external crate dependencies.

## Local verification

```sh
rustc --version
cargo --version
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo test --doc
cargo build
cargo build --release
```

These commands are the quality gates for all eight implemented cases. See the
[diagnostic casebook](docs/casebook.md) for case explanations and verification
commands. Actual verification results must come from the toolchain.

## Design

See [architecture](docs/architecture.md) for the planned module boundaries,
verification approach, and correctness requirements.

## Scope and limitations

This is a beginner learning project, not a production memory-safety framework.
It focuses on safe Rust and standard-library facilities, avoids unnecessary
cloning, and does not introduce concurrency, async, FFI, or unsafe Rust.
Compilation and tests do not establish the absence of every logical bug.
