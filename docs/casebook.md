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

**Observed verification:** Rust 1.98.1 (48a229cea 2026-09-01); the
E0382 diagnostic test, unit test, both behavioral integration tests, and both
doctests passed on macOS. Formatting, Clippy, and development and release
builds also passed. The full diagnostic text was not captured.

**References:** [Rust Book: What Is Ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html),
[rustc E0382](https://doc.rust-lang.org/error_codes/E0382.html).

## Case 02 — Conflicting mutable borrows

**Intended operation:** append two suffixes to the same string in order,
without transferring ownership or copying the original contents.

**Invalid example:** [case_02_conflicting_mutable_borrows.rs](../tests/ui/case_02_conflicting_mutable_borrows.rs).

```rust
fn main() {
    let mut value = String::from("Rust");
    let first = &mut value;
    let second = &mut value;
    first.push_str(" ownership");
    second.push_str(" clinic");
}
```

**Expected diagnostic:** E0499 (conflicting mutable borrows). The first
borrow must remain valid for its later use, so the second borrow conflicts.

### Borrowing trace

```text
Owner: value (retains ownership throughout)
first:  [borrow begins -------- first.push_str]
second:          [attempt X ---------------- second.push_str]
                 ^ conflicting access

Corrected:
first:  [borrow begins -- first.push_str]
second:                                   [borrow -- second.push_str]
```

**Rule:** overlapping mutable access to the same data through independent
borrows is prohibited. Sequential reborrows are valid. Borrow checking uses
reference usage, not merely the enclosing lexical scope.

### Minimal correction

Move the declaration of `second` immediately after `first.push_str`.
The first reference is no longer used when the second borrow begins.
The final contents are `Rust ownership clinic`.

The corrected library API [`append_two`](../src/cases/borrows.rs) uses two
successive method calls, each with a temporary mutable reborrow. The caller
retains ownership and can use the string again after the call. Neither suffix
is consumed or cloned. Appending may grow the allocation.

### C comparison

Two writable pointers to a buffer can coexist in ordinary C. That alone is
not a bug, but writing or reallocating through one can invalidate assumptions
or pointers used by the other. Rust prevents the overlapping exclusive access
in this example. No concurrency is involved.

### Verification

- Unit test: empty suffixes leave the value unchanged.
- Integration test: both suffixes are appended in order; all caller-owned
  strings remain usable.
- Rustdoc: invalid and corrected examples.
- Diagnostic test: the invalid standalone program fails with E0499.

```sh
cargo test --test diagnostics case_02_rejects_conflicting_mutable_borrows
rustc --edition=2024 --emit=metadata --out-dir target tests/ui/case_02_conflicting_mutable_borrows.rs
```

The last command is intentionally expected to fail.

**Observed toolchain and diagnostic:** pending execution and recording.

**References:** [Rust Book: References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html),
[rustc E0499](https://doc.rust-lang.org/error_codes/E0499.html).

## Case 03 — Mutation while borrowed

**Intended operation:** obtain the original string's byte length, then append
a suffix while retaining the original length as an owned number.

**Invalid example:** [case_03_mutation_while_borrowed.rs](../tests/ui/case_03_mutation_while_borrowed.rs).

```rust
fn main() {
    let mut value = String::from("Rust");
    let view = value.as_str();
    value.push_str(" clinic");
    println!("{}", view.len());
}
```

**Expected diagnostic:** E0502 (mutable borrow conflicts with a shared
borrow). `push_str` needs mutable access while `view` is still needed later.

### Borrowing trace

```text
view:     [shared borrow ---------------- view.len()]
mutation:                [push_str X]
                          ^ conflicting access

Corrected:
view:     [shared borrow -- view.len()]
before:                    4 (owned number)
mutation:                              [push_str]
```

**Rule:** a shared reference to ordinary string data cannot overlap mutable
access to that data. `push_str` may grow or reallocate storage, but the rule
also applies when the existing allocation has enough capacity.

### Minimal correction

Compute `let before = view.len();` before the call to `push_str`, then print
`before` instead of using `view` afterward. The shared borrow ends at its last
use. The printed length is `4`; the updated string is `Rust clinic`.

The corrected API [`length_before_append`](../src/cases/borrows.rs) returns the
original byte count as a `usize`, not a borrowed view. This avoids both a
needless clone and an invalidated reference. If the caller needs the full
original contents after mutation, an independent owned copy may be justified.
If the caller instead needs a view of the updated contents, obtain a new view
after mutation. Byte length is not a Unicode character count.

### C comparison

A pointer into a dynamically allocated C string can become dangling after a
successful `realloc` invalidates the old allocation. Even without reallocation,
mutating a buffer can change what an aliased view observes. Rust rejects the
conflicting access statically rather than relying on a particular capacity.

### Verification

- Unit test: a multibyte UTF-8 character contributes its byte length.
- Integration tests: the original length and mutated contents are correct,
  including when the original string is empty.
- Rustdoc: invalid and corrected examples.
- Diagnostic test: the invalid standalone program fails with E0502.

```sh
cargo test --test diagnostics case_03_rejects_mutation_while_borrowed
rustc --edition=2024 --emit=metadata --out-dir target tests/ui/case_03_mutation_while_borrowed.rs
```

The last command is intentionally expected to fail.

**Observed toolchain and diagnostic:** pending execution and recording.

**References:** [Rust Book: References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html),
[rustc E0502](https://doc.rust-lang.org/error_codes/E0502.html).
