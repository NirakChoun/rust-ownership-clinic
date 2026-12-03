# Architecture

## Goal

Keep each ownership failure independently understandable while allowing all
corrected implementations to build together in a small library crate.

## Planned layout

```text
rust-ownership-clinic/
  Cargo.toml
  Cargo.lock
  README.md
  docs/
    architecture.md
    casebook.md
  src/
    lib.rs
    cases/
      mod.rs
      moves.rs
      borrows.rs
      lifetimes.rs
      strings.rs
      vectors.rs
  tests/
    behavior.rs
    diagnostics.rs
    ui/
      (eight standalone invalid snippets)
  .github/
    workflows/
      ci.yml
```

Only the initial scaffold is present in the first commit. The remaining paths
are planned. A separate vector module keeps container cases distinct from
string ownership. Invalid snippets under `tests/ui/` are not standalone Cargo
integration-test targets; a diagnostic test will compile them explicitly.

## Case responsibilities

| Module | Cases |
| --- | --- |
| `moves` | 01: use after move |
| `borrows` | 02: conflicting mutable borrows; 03: mutation while borrowed |
| `lifetimes` | 04: reference to a local; 08: missing lifetime annotation |
| `strings` | 05: owned/borrowed string mismatch |
| `vectors` | 06: moving out of a vector; 07: borrowing across push |

Expose only the corrected APIs needed for external behavioral tests. Avoid
abstractions that obscure ownership relationships.

## Verification strategy

- Unit tests check local behavior where appropriate.
- Integration tests exercise the public corrected APIs.
- Rustdoc `compile_fail` examples demonstrate rejected operations.
- Standalone invalid snippets are compiled separately to confirm failure and
  the expected rustc error code. A failing doctest alone is insufficient to
  establish which rule was violated.
- Record the actual toolchain version and diagnostics in the casebook.
- CI will run formatting, Clippy, tests (including doctests), and debug and
  release builds. No successful verification is claimed before execution.

## Correctness invariants

1. Every invalid case demonstrates its intended rule violation.
2. Corrected code preserves the intended operation and compiles together.
3. Avoid needless cloning and unjustified panics.
4. No unsafe Rust is required or permitted in the library.
5. Ownership and borrowing contracts remain explicit and understandable.
6. Tests are deterministic and documented diagnostics match observed behavior.

## Development sequence

1. Initialize the Cargo library and document its design.
2. Implement and test ownership moves (case 01).
3. Implement and test borrowing conflicts (cases 02 and 03).
4. Implement and test lifetime validity (cases 04 and 08).
5. Implement and test strings and vectors (cases 05, 06 and 07).
6. Complete the casebook, diagnostic verification, CI, and final review.
