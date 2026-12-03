# Rust Ownership & Borrowing Clinic

[![Rust CI](https://github.com/NirakChoun/rust-ownership-clinic/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/NirakChoun/rust-ownership-clinic/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
![Rust 1.85+](https://img.shields.io/badge/Rust-1.85%2B-orange.svg)

A small Rust library that walks through eight common ownership, borrowing and lifetime errors. Each case pairs code the compiler rejects with a minimal safe fix, explains the diagnostic, compares it with what C would allow, and tests both sides.

I built it to learn Rust the way I learned C: by understanding *why* the compiler rejects a program, not just how to make the error go away. Coming from C, most of these errors are bugs C would let you ship.

## The eight cases

| # | Mistake | Error | Safe fix |
|---|---|---|---|
| 01 | Using a value after it was moved | `E0382` | `append_after_move` |
| 02 | Two mutable borrows at once | `E0499` | `append_two` |
| 03 | Mutating while something is borrowed | `E0502` | `length_before_append` |
| 04 | Returning a reference to a local | `E0515` | `owned_message` |
| 05 | Passing `String` where `&str` is expected | `E0308` | `byte_length` |
| 06 | Moving an element out of a `Vec` | `E0507` | `first_text` |
| 07 | Holding a reference across `Vec::push` | `E0502` | `push_and_first` |
| 08 | Returning a reference without a lifetime | `E0106` | `longer` |

Example: case 04, the classic dangling pointer. C compiles this (at most with a warning) and returns a pointer to dead stack memory; Rust refuses:

```rust
fn local_message() -> &'static str {
    let message = String::from("Rust clinic");
    message.as_str() // error[E0515]: cannot return value referencing local variable
}
```

The fix returns an owned `String`, so the caller owns the data instead of borrowing something that's about to disappear.

For every case, the [casebook](docs/casebook.md) traces ownership step by step, shows the minimal fix and the C comparison, and gives the command to reproduce the error.

## How it's tested

Each case is checked from both sides:

- **The fix works:** unit tests, behavior tests and runnable doc examples check the corrected API, including edge cases.
- **The mistake is rejected:** each broken snippet in `tests/ui/` is compiled with `rustc`, and the test requires it to fail with exactly one error, carrying the expected code (e.g. `E0382`). Matching `compile_fail` doc examples are also included.

That's 44 tests in total. CI also runs formatting and Clippy with warnings as errors, plus debug and release builds. A separate job runs the tests on Rust 1.85, the oldest version the project claims to support.

## Getting started

**Requirements:** Rust 1.85 or later (Edition 2024), with `rustfmt` and `clippy`. No external crates.

```sh
git clone https://github.com/NirakChoun/rust-ownership-clinic.git
cd rust-ownership-clinic
cargo test
```

Full check, the same one CI runs:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets
cargo test --locked --doc
cargo build --locked --release
```

It's a library, so there's no `cargo run`.

## Project structure

```text
src/cases/   Safe fixes, grouped by topic: moves, borrows, lifetimes, strings, vectors
tests/ui/    The eight broken programs the compiler must reject
tests/       Behavior tests and the diagnostic test harness
docs/        Casebook, architecture notes and verification record
```

## Limitations

- A learning project, not a memory-safety framework
- Doesn't cover `unsafe`, concurrency, async or FFI
- Compiler messages can change between Rust versions; the tests check error codes, not wording
- Passing tests show the fixes behave as specified, not that they're free of every logic bug

See [architecture](docs/architecture.md) for module design and [verification](docs/verification.md) for the recorded results.

## License

[MIT](LICENSE)
