# Verification

## Recorded implementation baseline

The local terminal results for commit `0c2efce` (Implement string and vector
ownership clinic) establish the following baseline before the final cleanup.

- Platform: macOS.
- Compiler: `rustc 1.98.1 (48a229cea 2026-09-01)`.
- Rust edition: 2024.
- Git branch: `main`; pushed to `origin/main` with a clean working tree.

| Check | Observed result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed |
| `cargo clippy --all-targets --all-features -- -D warnings` | Passed |
| Unit tests | 8 passed |
| Behavioral integration tests | 12 passed |
| Compiler diagnostic integration tests | 8 passed |
| Successful Rustdoc examples | 8 passed |
| Compile-fail Rustdoc examples | 8 passed |
| Total tests | 44 passed, 0 failed |
| `cargo build` | Passed |
| `cargo build --release` | Passed |
| `git diff --cached --check` | Passed |

All eight standalone diagnostic tests passed. They require the compiler to
return a failure status and emit exactly one coded error with the expected
code. Full diagnostic messages were not captured in the terminal record.

## Final revision and continuous integration

The final revision keeps the implementation and test bodies unchanged while
shortening source documentation, preserving all executable doctests, and adding
CI. The first CI run (Rust CI #1, commit `826a542`) passed on Ubuntu with
stable Rust: formatting, Clippy, all tests, doctests and both builds.

CI also runs the test suite on Rust 1.85, the minimum supported version
declared in `Cargo.toml` (`rust-version`). That job checks the README's
"Rust 1.85 or later" claim instead of assuming it.

To inspect the most recent workflow result after pushing:

```sh
gh run list --workflow ci.yml --branch main --limit 1
```

Use `gh run watch` with the run ID to follow a specific run and
`gh run view` with the run ID to inspect its result.

## Limits of verification

- A compile-fail doctest alone does not establish the intended error code;
  the standalone diagnostic tests provide that additional check.
- Diagnostic wording and the set of reported errors may change on new compiler
  releases. Record the compiler version when investigating a failure.
- Formatting and lint checks enforce conventions and detect selected issues;
  they are not correctness proofs.
- Tests cover the specified behavior and selected edge cases, not every
  possible input or all memory-allocation failures.
- No timing or performance measurements were collected.
