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

**Observed verification:** Rust 1.98.1 (48a229cea 2026-09-01); the
E0499 diagnostic test and the associated unit, behavioral, and documentation
tests passed on macOS. Formatting, Clippy, and development and release
builds also passed. The full diagnostic text was not captured.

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

**Observed verification:** Rust 1.98.1 (48a229cea 2026-09-01); the
E0502 diagnostic test and the associated unit, behavioral, and documentation
tests passed on macOS. Formatting, Clippy, and development and release
builds also passed. The full diagnostic text was not captured.

**References:** [Rust Book: References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html),
[rustc E0502](https://doc.rust-lang.org/error_codes/E0502.html).

## Case 04 — Returning a reference to a local variable

**Intended operation:** construct a string inside a function and make its
contents available to the caller after the function returns.

**Invalid example:** [case_04_reference_to_local.rs](../tests/ui/case_04_reference_to_local.rs).

```rust
fn local_message() -> &'static str {
    let message = String::from("Rust clinic");
    message.as_str()
}
```

**Expected diagnostic:** E0515 (returning a reference to a local value).
The explicit `'static` annotation isolates the invalid reference escape from
an unrelated missing lifetime annotation. It does not make the local live
for the duration of the program.

### Lifetime trace

```text
Function entry: no local message
Construct:      message ---- owns ----> String contents
Borrow:         returned reference ---> String contents
Function exit:  message drops; its allocation is released
Caller:         returned reference X (would be dangling)

Corrected:
Construct:      local owner ----------> String contents
Return:         ownership transfers --> caller
Function exit:  no local owner remains to drop the contents
Caller:         owns the String and eventually drops it
```

**Rule:** a reference must not outlive the data it refers to. Returning an
owned value transfers responsibility for destruction to the receiving owner;
returning a reference does not transfer that responsibility.

### Minimal correction

Change the return type to `String` and return `message` itself rather than
`message.as_str()`. The caller now owns the string and can read or modify it.
The expected printed line is `Rust clinic`. The corrected library function
[`owned_message`](../src/cases/lifetimes.rs) directly returns the constructed
value. No cloning is needed. A string literal could instead be returned as
`&'static str` if the API only needed fixed static data, but that would not
preserve the exercise's owned-string construction and mutable ownership.

### C comparison

Returning a pointer to a local automatic array can leave a dangling pointer.
For a heap allocation, returning a pointer is valid if the allocation is not
freed prematurely and the caller knows its cleanup responsibility. Rust's
owned return type makes this responsibility explicit; a reference into a
local `String` that will be dropped is rejected.

### Verification

- Unit test: the returned owner can be mutated.
- Integration test: the returned owner is usable and can be moved again.
- Rustdoc: rejected reference escape and valid owned return.
- Diagnostic test: the standalone example fails with E0515.

```sh
cargo test --test diagnostics case_04_rejects_reference_to_local
rustc --edition=2024 --emit=metadata --out-dir target tests/ui/case_04_reference_to_local.rs
```

The last command is intentionally expected to fail.

**Observed verification:** Rust 1.98.1 (48a229cea 2026-09-01) on macOS;
E0515 diagnostic test and the associated unit, integration, and rustdoc tests
passed. Formatting, Clippy, and development and release builds also passed
at the lifetime milestone. The full diagnostic text was not captured.

**References:** [Rust Book: References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html),
[rustc E0515](https://doc.rust-lang.org/error_codes/E0515.html).

## Case 05 — `String` versus `&str` mismatch

**Intended operation:** measure a string's UTF-8 byte length without consuming
its owner.

**Invalid example:** [case_05_string_slice_mismatch.rs](../tests/ui/case_05_string_slice_mismatch.rs).

```rust
fn byte_length(value: &str) -> usize {
    value.len()
}

fn main() {
    let value = String::from("Rust");
    println!("{}", byte_length(value));
}
```

**Expected diagnostic:** E0308 (mismatched types). The function expects a
borrowed string slice, but the argument is an owned `String`.

### Ownership trace

```text
caller: value ---- owns ----> UTF-8 bytes
invalid argument: String supplied where &str is required
fixed argument:   &value --> borrowed view of UTF-8 bytes
return:           usize (4); caller still owns the string
```

**Rule:** Rust does not implicitly borrow an owned argument for an ordinary
function call. Given `&String` and an expected `&str`, deref coercion supplies
an appropriate shared string slice. `String::as_str` also makes the view explicit.

### Minimal correction

Use `byte_length(&value)` in the final statement. It prints `4` and leaves
`value` available. The library API [`byte_length`](../src/cases/strings.rs)
accepts borrowed string slices from owned strings and string literals alike.
There is no new allocation or copy of the contents. The result counts bytes,
not Unicode scalar values or grapheme clusters.

### C comparison

A C API can accept a pointer and length to borrow text without taking ownership,
but the caller must maintain its validity. Passing incompatible types is also
subject to C's type rules; E0308 is a type error, not itself a memory-safety bug.
Rust's `&str` additionally represents a valid UTF-8 slice with checked borrowing.

### Verification

- Unit test: empty text and multibyte UTF-8 byte length.
- Integration test: the owner is still usable and mutable after the call.
- Rustdoc: mismatched argument fails; borrowed argument succeeds.
- Diagnostic test: E0308.

```sh
cargo test --test diagnostics case_05_rejects_string_slice_mismatch
rustc --edition=2024 --emit=metadata --out-dir target tests/ui/case_05_string_slice_mismatch.rs
```

The last command is intentionally expected to fail.

**Observed verification:** Rust 1.98.1 (48a229cea 2026-09-01) on macOS;
E0308 diagnostic test and associated unit, integration, and rustdoc tests
passed. Formatting, Clippy, and development and release builds passed
at the strings and vectors milestone. The full diagnostic text was not
captured.

**References:** [Rust Book: The Slice Type](https://doc.rust-lang.org/book/ch04-03-slices.html),
[rustc E0308](https://doc.rust-lang.org/error_codes/E0308.html).

## Case 06 — Moving an element out of a vector

**Intended operation:** read the first string without removing it from its vector.

**Invalid example:** [case_06_move_out_of_vec.rs](../tests/ui/case_06_move_out_of_vec.rs).

```rust
fn main() {
    let values = vec![String::from("Rust")];
    let first = values[0];
    println!("{first}");
}
```

**Expected diagnostic:** E0507 (cannot move out of borrowed content). Indexing
provides access to an element but cannot move a non-`Copy` string out of the
vector and leave its slot uninitialized.

### Ownership trace

```text
values (Vec) ---- owns ----> [String at index 0]
                                  |
                                  +---- owns ----> UTF-8 bytes
invalid: move String out through indexing; slot left without a value
fixed:   first ---- borrows ----> String at index 0
```

**Rule:** safe indexing does not transfer ownership of a non-`Copy` element.
The vector must continue to contain initialized elements throughout its length.

### Minimal correction

Use `let first = &values[0];`. It prints `Rust`, and the vector still owns its
first element. The library API [`first_text`](../src/cases/vectors.rs) accepts a
slice and uses `first().map(String::as_str)` to return `Option<&str>`, safely
handling empty input without indexing or allocating. If removal is intended,
`remove(0)` on a nonempty vector transfers ownership and shifts later elements;
`pop()` transfers the last element if present. Neither is needed for a read.

### C comparison

Copying a C struct containing a heap pointer does not establish who owns its
allocation. Treating both copies as independent owners can cause double free.
A read-only view preserves the original ownership arrangement; Rust checks its
validity, rather than relying solely on a programmer's convention.

### Verification

- Unit test: an empty slice returns `None`.
- Integration test: the view refers to the first element's bytes and the
  vector retains both elements.
- Rustdoc: move through indexing fails; borrowing succeeds.
- Diagnostic test: E0507.

```sh
cargo test --test diagnostics case_06_rejects_move_out_of_vec
rustc --edition=2024 --emit=metadata --out-dir target tests/ui/case_06_move_out_of_vec.rs
```

The last command is intentionally expected to fail.

**Observed verification:** Rust 1.98.1 (48a229cea 2026-09-01) on macOS;
E0507 diagnostic test and associated unit, integration, and rustdoc tests
passed. Formatting, Clippy, and development and release builds passed
at the strings and vectors milestone. The full diagnostic text was not
captured.

**References:** [Rust Book: Storing Lists of Values with Vectors](https://doc.rust-lang.org/book/ch08-01-vectors.html),
[rustc E0507](https://doc.rust-lang.org/error_codes/E0507.html).

## Case 07 — Borrowing across a vector push

**Intended operation:** append a string, then read the first element.

**Invalid example:** [case_07_borrow_across_push.rs](../tests/ui/case_07_borrow_across_push.rs).

```rust
fn main() {
    let mut values = vec![String::from("Rust")];
    let first = &values[0];
    values.push(String::from("clinic"));
    println!("{first}");
}
```

**Expected diagnostic:** E0502 (mutable borrow while shared borrow is active).
The shared element reference is used after `push`, which requires exclusive
mutable access to the vector.

### Borrowing trace

```text
invalid:
shared borrow:  [first ------------------- print]
mutable borrow:           [push]
                          ^ conflict

fixed:
mutable borrow: [push]
shared borrow:          [first ----------- print]
```

**Rule:** shared element access must not overlap conflicting mutable access to
its container. Vector growth can reallocate the buffer holding its elements;
a reference to a `String` element could then point into old storage. A push
can be rejected even with spare capacity, because the mutable borrow conflicts
with the still-active shared borrow. Capacity is not a borrow-checker exception.

### Minimal correction

Move `let first = &values[0];` below `values.push(...)`. The printed line is
`Rust`, and the vector contains `Rust` followed by `clinic`. The library API
[`push_and_first`](../src/cases/vectors.rs) takes a mutable vector reference
and an owned string, pushes first, then returns a shared slice of the first
string. Successful push guarantees that index zero exists, even for initially
empty vectors. The returned view keeps the vector borrowed while it is used.
The string is moved, not cloned; vector growth may allocate.

If only a scalar property is needed, compute it before pushing and retain that
owned scalar instead. If a later reference is needed, reborrow after mutation.

### C comparison

An expanding C dynamic array may call `realloc`. A pointer into its old buffer
cannot be relied on after successful reallocation. Reading through an invalid
pointer can cause undefined behavior. Rust rejects the conflicting borrow before
execution, without needing to know whether the allocation will move.

### Verification

- Unit test: appending preserves the first element and order.
- Integration tests: push at full capacity increases capacity, and push into
  an empty vector returns its new first element. Capacity growth does not
  prove that the allocator moved the buffer to a different address.
- Rustdoc: overlapping accesses fail; push before borrowing succeeds.
- Diagnostic test: E0502.

```sh
cargo test --test diagnostics case_07_rejects_borrow_across_push
rustc --edition=2024 --emit=metadata --out-dir target tests/ui/case_07_borrow_across_push.rs
```

The last command is intentionally expected to fail.

**Observed verification:** Rust 1.98.1 (48a229cea 2026-09-01) on macOS;
E0502 diagnostic test and associated unit, integration, and rustdoc tests
passed. Formatting, Clippy, and development and release builds passed
at the strings and vectors milestone. The full diagnostic text was not
captured.

**References:** [Rust Book: Storing Lists of Values with Vectors](https://doc.rust-lang.org/book/ch08-01-vectors.html),
[rustc E0502](https://doc.rust-lang.org/error_codes/E0502.html).

## Case 08 — Missing required lifetime annotation

**Intended operation:** return a borrowed view of the longer of two strings
by UTF-8 byte length, choosing the left input on ties.

**Invalid example:** [case_08_missing_lifetime.rs](../tests/ui/case_08_missing_lifetime.rs).

```rust
fn longer(left: &str, right: &str) -> &str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}
```

**Expected diagnostic:** E0106 (missing lifetime specifier). Each input has
an elided lifetime, but the output cannot be assigned one unambiguously by
Rust's lifetime elision rules when there are two independent input references.

### Lifetime trace

```text
left owner:   [---------------------------------]
right owner:        [------------------]
common region:      [------------------]
result use:             [---------]
```

The output may borrow either input. Its usable lifetime must fit inside a
region valid for both, not necessarily their entire overlapping duration.
The actual owners need not have equal lifetimes. The annotation relates the
references; it does not extend the lifetime of either owner.

**Rule:** the returned reference's validity must be related to its possible
referents. Lifetime elision supplies this relationship automatically in
certain signatures (such as a single input reference), but not in this
ambiguous two-input signature.

### Minimal correction

Declare the shared lifetime parameter and use it for both inputs and the
output: `fn longer<'a>(left: &'a str, right: &'a str) -> &'a str`.
The body is unchanged. Calling it with `Rust` and `clinic` returns `clinic`.
The corrected library API [`longer`](../src/cases/lifetimes.rs) borrows the
selected input without allocating or consuming either owner. If the result
must outlive both input owners, an independently owned value would instead
be necessary. Byte length is not a Unicode character count.

### C comparison

A C function returning one of two input pointers leaves its caller to track
which allocations remain valid. A pointer to a freed buffer becomes dangling.
Rust expresses the reference validity requirement in the function signature
and checks it at call sites. It does not need to predict which branch runs.

### Verification

- Unit test: ties prefer the left input, including empty and multibyte strings.
- Integration tests: either input can be selected; caller ownership remains
  intact; the returned view refers to the selected input's storage.
- Rustdoc: ambiguous signature fails and explicit signature passes.
- Diagnostic test: the standalone example fails with E0106.

```sh
cargo test --test diagnostics case_08_requires_lifetime_annotation
rustc --edition=2024 --emit=metadata --out-dir target tests/ui/case_08_missing_lifetime.rs
```

The last command is intentionally expected to fail.

**Observed verification:** Rust 1.98.1 (48a229cea 2026-09-01) on macOS;
E0106 diagnostic test and the associated unit, integration, and rustdoc tests
passed. Formatting, Clippy, and development and release builds also passed
at the lifetime milestone. The full diagnostic text was not captured.

**References:** [Rust Book: Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html),
[rustc E0106](https://doc.rust-lang.org/error_codes/E0106.html).
