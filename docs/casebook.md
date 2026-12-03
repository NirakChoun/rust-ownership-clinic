# Diagnostic casebook

Each case documents the intended operation, invalid ownership state, expected
compiler error, minimal correction, tests, and a comparable C programming risk.
Expected diagnostic codes are checked by `tests/diagnostics.rs`; exact messages
may vary by toolchain. Record observed toolchain versions and results separately
from expected behavior.

## Case 01 — Use after move

**Intended operation:** append a suffix to an owned string and read its updated
contents after transferring ownership to a new binding.

**Invalid example:** [case_01_use_after_move.rs](../tests/ui/case_01_use_after_move.rs).

```rust
fn main() {
    let original = String::from("Rust");
    let mut owner = original;
    owner.push_str(" clinic");
    println!("{original}");
}
```

**Expected diagnostic:** E0382 (use of a moved value). The final statement
attempts to borrow `original` for formatting after its value was moved.

### Ownership trace

```text
Before move:  original ---- owns ----> String contents
After move:   original (unavailable)
              owner ------- owns ----> String contents
After append: owner ------- owns ----> "Rust clinic"
Invalid read: original (unavailable)  X
```

This is a conceptual ownership diagram, not a guarantee about physical stack
layout or machine instructions. Moving the `String` does not clone its contents.
Appending may allocate additional storage.

**Rule:** a move of a non-`Copy` value transfers ownership and prevents use of
the moved-from binding until it is validly reinitialized. `String` is not `Copy`.
When the owner is dropped, its allocation is released. The moved-from binding
must not independently destroy that resource.

### Minimal correction

Replace the final statement with `println!("{owner}");`. The operation now reads
the current owner rather than the moved-from binding. The expected printed line
is `Rust clinic`.

The library version, [`append_after_move`](../src/cases/moves.rs), consumes a
`String`, borrows a suffix, and returns the updated owner. The caller receives
ownership of the result. No clone is necessary. If the caller instead needed
only temporary access, a borrowed API would be more appropriate. Cloning is
appropriate only if independently owned contents are genuinely needed.

### C comparison

Copying a C pointer copies an address, not an ownership contract. If both pointer
bindings are treated as owners of the same allocation, incorrectly freeing or
reallocating through one may leave the other dangling or cause a double free.
Pointer copying alone is not a bug; the problem is incorrect resource management.
Rust rejects reuse of the moved-from `String` binding statically.

### Verification

- Unit test: an empty suffix preserves contents.
- Integration tests: appending works, including when the suffix is borrowed from
  another owned string that remains usable afterward.
- Rustdoc: the invalid example must fail and the corrected example must pass.
- Diagnostic test: the standalone invalid example must fail with E0382.

```sh
rustc --version
cargo test --test diagnostics case_01_rejects_use_after_move
cargo test --doc
rustc --edition=2024 --emit=metadata --out-dir target tests/ui/case_01_use_after_move.rs
```

The last command is intentionally expected to fail; inspect its diagnostic.
These commands verify different properties: compile-fail doctests check
rejection, while the diagnostic test checks the expected error code. Behavioral
tests check the corrected result, not physical allocation or execution cost.

**Observed toolchain and diagnostic:** pending execution and recording.

**References:** [Rust Book: What Is Ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html),
[rustc E0382](https://doc.rust-lang.org/error_codes/E0382.html).
