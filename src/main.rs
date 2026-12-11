//! Command line front end for the semver comparator.

use std::cmp::Ordering;
use std::env;
use std::process::ExitCode;

use semver_cmp::{greater, Version};

const USAGE: &str = "usage: semcmp <left> <right>";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => ExitCode::from(code),
    }
}

fn run(args: &[String]) -> Result<(), u8> {
    if args.len() == 1 && matches!(args[0].as_str(), "-h" | "--help") {
        println!("{USAGE}");
        println!("prints the greater of two semantic versions");
        return Ok(());
    }
    if args.len() != 2 {
        eprintln!("{USAGE}");
        return Err(2);
    }
    let left = parse_side("left", &args[0])?;
    let right = parse_side("right", &args[1])?;
    println!("{}", greater(&left, &right));
    if left.precedence(&right) == Ordering::Equal {
        eprintln!("note: both versions have equal precedence");
    }
    Ok(())
}

fn parse_side(side: &str, raw: &str) -> Result<Version, u8> {
    Version::parse(raw).map_err(|err| {
        eprintln!("semcmp: {side} version `{raw}`: {err}");
        2
    })
}
