# semver-cmp-rs

Comparing versions by hand is easy to get wrong: `1.10.0` is newer than
`1.9.0`, but a plain string compare claims the opposite. This tool parses both
sides into numbers and pre-release identifiers, then prints the one that wins.

## What it does

- Reads exactly two versions: `semcmp 1.2.3 1.10.0`
- Splits each version into major, minor, patch, pre-release and build parts
- Compares the numeric parts as numbers, so `1.10.0` beats `1.9.0`
- Treats a pre-release as older than the matching release: `1.0.0-rc.1 < 1.0.0`
- Ignores build metadata, so `1.0.0+build.7` ties with `1.0.0+build.9`
- Prints the greater version, or the left one when the two are equal

## Edge cases worth knowing

- A numeric pre-release identifier sorts below a text one: `1.0.0-2 < 1.0.0-alpha`
- When the shared identifiers match, the shorter list loses
- Leading zeros in major, minor or patch are rejected: `01.2.3` is an error
- Exactly three numeric parts are required, so `1.2` and `1.2.3.4` both fail
- Parse failures exit with code 2 and name the side that broke on stderr

## Usage

```console
$ cargo run --quiet -- 1.2.3 1.10.0
1.10.0
$ cargo run --quiet -- 2.0.0-rc.1 2.0.0
2.0.0
$ cargo run --quiet -- 1.0.0+build.5 1.0.0+build.9
1.0.0+build.5
```

## Tests

```console
$ cargo test
```

The suite covers numeric ordering, pre-release rules, build metadata and the
parser errors.

The crate is plain Rust with no dependencies, so `cargo build` works offline.
