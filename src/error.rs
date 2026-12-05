//! Errors produced while reading a semantic version string.

use std::fmt;

/// Everything that can go wrong when parsing a version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersionError {
    /// The input was empty or only whitespace.
    Empty,
    /// A part was not made of decimal digits.
    NotANumber { part: String },
    /// A numeric part started with a zero, which semver forbids.
    LeadingZero { part: String },
    /// The version did not have exactly three dot separated parts.
    WrongPartCount { found: usize },
    /// A pre-release identifier was empty or used a disallowed character.
    BadPrerelease { ident: String },
    /// A build metadata identifier was empty or malformed.
    BadBuild { ident: String },
}

impl fmt::Display for VersionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VersionError::Empty => write!(f, "version string is empty"),
            VersionError::NotANumber { part } => write!(f, "`{part}` is not a number"),
            VersionError::LeadingZero { part } => write!(f, "`{part}` starts with a zero"),
            VersionError::WrongPartCount { found } => {
                write!(f, "expected 3 numeric parts, found {found}")
            }
            VersionError::BadPrerelease { ident } => {
                write!(f, "bad pre-release identifier `{ident}`")
            }
            VersionError::BadBuild { ident } => write!(f, "bad build identifier `{ident}`"),
        }
    }
}

impl std::error::Error for VersionError {}
