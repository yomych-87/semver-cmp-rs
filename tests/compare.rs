use std::cmp::Ordering;

use semver_cmp::error::VersionError;
use semver_cmp::{greater, Version};

fn precedence(left: &str, right: &str) -> Ordering {
    let a = Version::parse(left).expect("left side parses");
    let b = Version::parse(right).expect("right side parses");
    a.precedence(&b)
}

#[test]
fn numeric_parts_compare_as_numbers() {
    assert_eq!(precedence("1.10.0", "1.9.0"), Ordering::Greater);
    assert_eq!(precedence("2.0.0", "10.0.0"), Ordering::Less);
    assert_eq!(precedence("1.2.3", "1.2.3"), Ordering::Equal);
}

#[test]
fn release_beats_prerelease() {
    assert_eq!(precedence("1.0.0", "1.0.0-rc.1"), Ordering::Greater);
    assert_eq!(precedence("1.0.0-alpha", "1.0.0"), Ordering::Less);
}

#[test]
fn numeric_identifiers_sort_before_text() {
    assert_eq!(precedence("1.0.0-2", "1.0.0-alpha"), Ordering::Less);
    assert_eq!(precedence("1.0.0-alpha.1", "1.0.0-alpha"), Ordering::Greater);
}

#[test]
fn build_metadata_is_ignored() {
    assert_eq!(precedence("1.0.0+build.5", "1.0.0+build.9"), Ordering::Equal);
    let a = Version::parse("1.0.0+a").unwrap();
    let b = Version::parse("1.0.0+b").unwrap();
    assert_eq!(greater(&a, &b).to_string(), "1.0.0+a");
}

#[test]
fn parser_rejects_leading_zeros() {
    let err = Version::parse("01.2.3").unwrap_err();
    assert_eq!(err, VersionError::LeadingZero { part: "01".to_string() });
}

#[test]
fn parser_rejects_wrong_part_count() {
    assert_eq!(
        Version::parse("1.2").unwrap_err(),
        VersionError::WrongPartCount { found: 2 }
    );
}

#[test]
fn display_round_trips() {
    let text = "1.10.0-rc.1+build.7";
    assert_eq!(Version::parse(text).unwrap().to_string(), text);
}
