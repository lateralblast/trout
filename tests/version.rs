//! Checks that the version agrees in Cargo.toml, README.md and CHANGELOG.md.

const README: &str = include_str!("../README.md");
const CHANGELOG: &str = include_str!("../CHANGELOG.md");

/// Versions are MAJOR.MINOR.PATCH with no component above 9.
#[test]
fn package_version_follows_the_version_rules() {
    let version = env!("CARGO_PKG_VERSION");
    let parts: Vec<&str> = version.split('.').collect();
    assert_eq!(parts.len(), 3, "version `{version}` must be MAJOR.MINOR.PATCH");
    for part in parts {
        assert!(
            !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()),
            "component `{part}` of `{version}` must be a plain number"
        );
        assert!(
            part == "0" || !part.starts_with('0'),
            "component `{part}` of `{version}` must not have leading zeros"
        );
        let value: u32 = part.parse().unwrap();
        assert!(value <= 9, "component `{part}` of `{version}` must not exceed 9");
    }
}

#[test]
fn readme_version_matches_package() {
    let expected = format!("Version: {}", env!("CARGO_PKG_VERSION"));
    assert!(
        README.lines().any(|line| line.trim() == expected),
        "README.md must contain the line `{expected}`"
    );
}

#[test]
fn newest_changelog_heading_matches_package() {
    let newest = CHANGELOG
        .lines()
        .find(|line| line.starts_with("## [") && !line.starts_with("## [Unreleased]"))
        .expect("CHANGELOG.md must have a versioned heading");
    let expected = format!("## [{}] - ", env!("CARGO_PKG_VERSION"));
    assert!(
        newest.starts_with(&expected),
        "newest CHANGELOG.md heading `{newest}` must start with `{expected}`"
    );
}
