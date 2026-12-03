# Rust Ownership & Borrowing Clinic

A small educational Rust library investigating eight common ownership,
borrowing, lifetime, and type errors. Each case pairs an intentionally invalid
example with a minimal safe correction, a compiler diagnostic, a C comparison,
and tests for the corrected behavior.

The focus is on understanding why Rust rejects invalid ownership relationships,
not simply making the compiler accept the program. The corrected APIs use safe
Rust and the standard library, with no unnecessary cloning.

## Cases

| Case | Scenario | Verified error code | Corrected API |
| --- | --- | --- | --- |
| 01 | Use after move | `E0382` | `append_after_move` |
| 02 | Conflicting mutable borrows | `E0499` | `append_two` |
| 03 | Mutation while borrowed | `E0502` | `length_before_append` |
| 04 | Returning a reference to a local | `E0515` | `owned_message` |
| 05 | `String` versus `&str` mismatch | `E0308` | `byte_length` |
| 06 | Moving an element out of a `Vec` | `E0507` | `first_text` |
| 07 | Borrowing across a vector `push` | `E0502` | `push_and_first` |
| 08 | Missing lifetime annotation | `E0106` | `longer` |

See the [diagnostic casebook](docs/casebook.md) for ownership traces, minimal
fixes, C comparisons, and per-case verification commands.

## Architecture

```text
                 Ownership clinic
                        |
       +----------------+----------------+
       |                                 |
  Corrected APIs                    Invalid snippets
  src/cases/                        tests/ui/
       |                                 |
  Unit / behavior tests             Diagnostic tests
       |                                 |
       +--------------+------------------+
                      |
             Cargo verification
                      |
               GitHub Actions
```

Rustdoc examples exercise both successful and intentionally rejected code.
See [architecture](docs/architecture.md) for module responsibilities and
correctness invariants.

## Requirements

- Stable Rust and Cargo with Edition 2024 support (Rust 1.85 or later).
- Rustfmt and Clippy components.
- No external crate dependencies.

## Local verification

From the repository root:

```sh
rustup component add rustfmt clippy
rustc --version
cargo --version
cargo fmt --all -- --check &&
cargo clippy --locked --all-targets --all-features -- -D warnings &&
cargo test --locked --all-targets &&
cargo test --locked --doc &&
cargo build --locked &&
cargo build --locked --release
```

The project is a library, so there is no `cargo run` entry point. Invalid
snippets in `tests/ui/` are compiled separately by the diagnostic test suite.

## Verification results

The implementation milestone (commit `0c2efce`) passed all 44 tests on macOS
using rustc 1.98.1 (48a229cea 2026-09-01). Formatting, Clippy, and both builds
also passed. See [verification](docs/verification.md) for the breakdown and
limits of the recorded evidence. The final cleanup and CI require a fresh run.

The [Rust CI workflow](.github/workflows/ci.yml) runs the quality gates on
pushes to `main`, pull requests targeting `main`, and manual dispatches.

## Scope and limitations

This is a beginner learning project, not a production memory-safety framework.
It does not cover unsafe Rust, concurrency, async, or FFI. Compiler acceptance
and passing tests do not prove the absence of logical bugs. Diagnostics can
change across compiler versions; CI uses the current stable toolchain.
