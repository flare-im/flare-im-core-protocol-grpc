//! Core contracts stay generic: no business word in any tracked file.

use std::path::Path;

/// Plugin-protocol names renamed in a later wave.
const ALLOWED_TOKENS: [&str; 4] = [
    "FLARE_PLUGIN_RESOURCE_SOCIAL_GROUP_URL",
    "social_group_authority",
    "social.group.member.read",
    "SocialGroupMemberRead",
];
/// This gate, and the pinned snapshot vendored from flare-im-protocol (fixed upstream, then
/// re-synced with scripts/sync-common-proto.py).
const ALLOWED_FILES: [&str; 3] = [
    "tests/business_vocabulary.rs",
    "crates/flare-proto/proto/data.proto",
    "crates/flare-proto/proto/message_content.proto",
];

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
            let stripped = ALLOWED_TOKENS
                .iter()
                .fold(line.to_string(), |text, token| text.replace(token, ""));
            if stripped.to_lowercase().contains("social") {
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
