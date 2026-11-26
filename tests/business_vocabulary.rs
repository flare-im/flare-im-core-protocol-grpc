//! Core contracts stay generic: no business word in any tracked file.

use std::path::Path;

/// This gate.
const ALLOWED_FILES: [&str; 1] = ["tests/business_vocabulary.rs"];

#[test]
fn tracked_files_carry_no_business_vocabulary() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let listed = std::process::Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(root)
        .output()
        .expect("git ls-files");
    assert!(listed.status.success(), "git ls-files failed");
    let mut violations = Vec::new();
    for file in String::from_utf8(listed.stdout).unwrap().split('\0') {
        if file.is_empty() || ALLOWED_FILES.contains(&file) {
            continue;
        }
        if file.to_lowercase().contains("social") {
            violations.push(format!("{file}: file name"));
        }
        let Ok(bytes) = std::fs::read(root.join(file)) else {
            continue;
        };
        for (index, line) in String::from_utf8_lossy(&bytes).lines().enumerate() {
            if line.to_lowercase().contains("social") {
                violations.push(format!("{file}:{}: {}", index + 1, line.trim()));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "Core carries no business vocabulary (use IM Server, IM SDK or business layer):\n{}",
        violations.join("\n")
    );
}
