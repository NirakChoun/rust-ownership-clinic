use std::{env, fs, path::Path, process::Command};

// Compile invalid examples outside the normal Cargo target graph.
fn assert_compile_error(case: &str, expected_code: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = root.join("tests/ui").join(case);
    let out_dir = root.join("target/clinic-diagnostics");
    fs::create_dir_all(&out_dir).expect("create diagnostic output directory");

    let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let output = Command::new(rustc)
        .arg("--edition=2024")
        .arg("--color=never")
        .arg("--error-format=human")
        .arg("--emit=metadata")
        .arg("--out-dir")
        .arg(out_dir)
        .arg(&source)
        .output()
        .expect("run rustc for diagnostic test");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{case} unexpectedly compiled");

    let expected = format!("error[{expected_code}]:");
    let coded_errors: Vec<_> = stderr
        .lines()
        .filter(|line| line.starts_with("error["))
        .collect();
    assert_eq!(coded_errors.len(), 1, "{case}:\n{stderr}");
    assert!(
        coded_errors[0].starts_with(&expected),
        "{case}: expected {expected_code}, got:\n{stderr}"
    );
}

#[test]
fn case_01_rejects_use_after_move() {
    assert_compile_error("case_01_use_after_move.rs", "E0382");
}

#[test]
fn case_02_rejects_conflicting_mutable_borrows() {
    assert_compile_error("case_02_conflicting_mutable_borrows.rs", "E0499");
}

#[test]
fn case_03_rejects_mutation_while_borrowed() {
    assert_compile_error("case_03_mutation_while_borrowed.rs", "E0502");
}

#[test]
fn case_04_rejects_reference_to_local() {
    assert_compile_error("case_04_reference_to_local.rs", "E0515");
}

#[test]
fn case_05_rejects_string_slice_mismatch() {
    assert_compile_error("case_05_string_slice_mismatch.rs", "E0308");
}

#[test]
fn case_06_rejects_move_out_of_vec() {
    assert_compile_error("case_06_move_out_of_vec.rs", "E0507");
}

#[test]
fn case_07_rejects_borrow_across_push() {
    assert_compile_error("case_07_borrow_across_push.rs", "E0502");
}

#[test]
fn case_08_requires_lifetime_annotation() {
    assert_compile_error("case_08_missing_lifetime.rs", "E0106");
}
