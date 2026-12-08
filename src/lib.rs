//! Parse and compare semantic versions with nothing but the standard library.
//!
//! [`Version::parse`] reads a string, [`Version::precedence`] orders two
//! parsed versions, and [`greater`] picks the winner for the CLI.

pub mod error;

use std::cmp::Ordering;
use std::fmt;

use error::VersionError;

/// A parsed semantic version such as `1.10.0-rc.1+build.7`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    /// Incremented for incompatible changes.
    pub major: u64,
    /// Incremented for backwards compatible additions.
    pub minor: u64,
    /// Incremented for backwards compatible fixes.
    pub patch: u64,
    /// Dot separated pre-release identifiers, empty for a release.
    pub prerelease: Vec<Identifier>,
    /// Dot separated build identifiers, ignored when comparing.
    pub build: Vec<String>,
}

/// One dot separated pre-release identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Identifier {
    /// All digit identifier, compared as a number.
    Numeric(u64),
    /// Identifier with a letter or hyphen, compared as text.
    Text(String),
}

impl fmt::Display for Identifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Identifier::Numeric(value) => write!(f, "{value}"),
            Identifier::Text(text) => f.write_str(text),
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if !self.prerelease.is_empty() {
            let joined: Vec<String> = self.prerelease.iter().map(|id| id.to_string()).collect();
            write!(f, "-{}", joined.join("."))?;
        }
        if !self.build.is_empty() {
            write!(f, "+{}", self.build.join("."))?;
        }
        Ok(())
    }
}

impl Version {
    /// Parse `input` into a [`Version`].
    ///
    /// Surrounding whitespace is trimmed first; everything else has to follow
    /// the `major.minor.patch` shape with optional `-prerelease` and `+build`.
    pub fn parse(input: &str) -> Result<Version, VersionError> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Err(VersionError::Empty);
        }
        let (rest, build) = match trimmed.split_once('+') {
            Some((head, tail)) => (head, parse_build(tail)?),
            None => (trimmed, Vec::new()),
        };
        let (core, prerelease) = match rest.split_once('-') {
            Some((head, tail)) => (head, parse_prerelease(tail)?),
            None => (rest, Vec::new()),
        };
        let parts: Vec<&str> = core.split('.').collect();
        if parts.len() != 3 {
            return Err(VersionError::WrongPartCount { found: parts.len() });
        }
        Ok(Version {
            major: parse_number(parts[0])?,
            minor: parse_number(parts[1])?,
            patch: parse_number(parts[2])?,
            prerelease,
            build,
        })
    }

    /// Order two versions by semver precedence, ignoring build metadata.
    pub fn precedence(&self, other: &Version) -> Ordering {
        self.major
            .cmp(&other.major)
            .then_with(|| self.minor.cmp(&other.minor))
            .then_with(|| self.patch.cmp(&other.patch))
            .then_with(|| compare_prerelease(&self.prerelease, &other.prerelease))
    }
}

/// Return whichever of `left` and `right` has the higher precedence.
///
/// A tie keeps the left hand side so callers get a stable answer.
pub fn greater<'a>(left: &'a Version, right: &'a Version) -> &'a Version {
    match left.precedence(right) {
        Ordering::Less => right,
        _ => left,
    }
}

fn parse_number(part: &str) -> Result<u64, VersionError> {
    if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(VersionError::NotANumber { part: part.to_string() });
    }
    if part.len() > 1 && part.starts_with('0') {
        return Err(VersionError::LeadingZero { part: part.to_string() });
    }
    part.parse::<u64>()
        .map_err(|_| VersionError::NotANumber { part: part.to_string() })
}

fn parse_prerelease(raw: &str) -> Result<Vec<Identifier>, VersionError> {
    if raw.is_empty() {
        return Err(VersionError::BadPrerelease { ident: raw.to_string() });
    }
    let mut idents = Vec::new();
    for ident in raw.split('.') {
        let allowed = ident.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if ident.is_empty() || !allowed {
            return Err(VersionError::BadPrerelease { ident: ident.to_string() });
        }
        if ident.bytes().all(|b| b.is_ascii_digit()) {
            idents.push(Identifier::Numeric(parse_number(ident)?));
        } else {
            idents.push(Identifier::Text(ident.to_string()));
        }
    }
    Ok(idents)
}

fn parse_build(raw: &str) -> Result<Vec<String>, VersionError> {
    if raw.is_empty() {
        return Err(VersionError::BadBuild { ident: raw.to_string() });
    }
    let mut parts = Vec::new();
    for ident in raw.split('.') {
        let allowed = ident.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if ident.is_empty() || !allowed {
            return Err(VersionError::BadBuild { ident: ident.to_string() });
        }
        parts.push(ident.to_string());
    }
    Ok(parts)
}

fn compare_prerelease(left: &[Identifier], right: &[Identifier]) -> Ordering {
    match (left.is_empty(), right.is_empty()) {
        (true, true) => return Ordering::Equal,
        (true, false) => return Ordering::Greater,
        (false, true) => return Ordering::Less,
        (false, false) => {}
    }
    for (a, b) in left.iter().zip(right.iter()) {
        let ordering = match (a, b) {
            (Identifier::Numeric(x), Identifier::Numeric(y)) => x.cmp(y),
            (Identifier::Text(x), Identifier::Text(y)) => x.cmp(y),
            (Identifier::Numeric(_), Identifier::Text(_)) => Ordering::Less,
            (Identifier::Text(_), Identifier::Numeric(_)) => Ordering::Greater,
        };
        if ordering != Ordering::Equal {
            return ordering;
        }
    }
    left.len().cmp(&right.len())
}
