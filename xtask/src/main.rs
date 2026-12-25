use std::{env, process::Command};

const MIN_LINES: &str = "70";
const IGNORE: &str = r"[/\\]main\.rs$";

type Result = std::result::Result<(), String>;

fn main() {
    let task = env::args().nth(1).unwrap_or_default();
    let result = match task.as_str() {
        "check" => check(),
        "test" => test(),
        "coverage" => coverage(false),
        "coverage-open" => coverage(true),
        "deny" => deny(),
        "ci" => check()
            .and_then(|()| deny())
            .and_then(|()| doctest())
            .and_then(|()| coverage(false)),
        _ => Err("usage: cargo xtask <check|test|coverage|coverage-open|deny|ci>".into()),
    };

    if let Err(message) = result {
        eprintln!("error: {message}");
        std::process::exit(1);
    }
}

fn deny() -> Result {
    cargo(&["deny", "--all-features", "check"])
}

fn check() -> Result {
    cargo(&["fmt", "--all", "--check"])?;
    cargo(&[
        "clippy",
        "--workspace",
        "--all-targets",
        "--all-features",
        "--",
        "-D",
        "warnings",
    ])
}

fn test() -> Result {
    cargo(&[
        "nextest",
        "run",
        "--workspace",
        "--exclude",
        "xtask",
        "--all-features",
    ])?;
    doctest()
}

/// Nextest does not run doctests so we do our own step
fn doctest() -> Result {
    cargo(&[
        "test",
        "--doc",
        "--workspace",
        "--exclude",
        "xtask",
        "--all-features",
    ])
}

fn coverage(open: bool) -> Result {
    cargo(&["llvm-cov", "clean", "--workspace"])?;

    // Run the coverage tests and keep the raw data.
    cargo(&[
        "llvm-cov",
        "nextest",
        "--no-report",
        "--workspace",
        "--exclude",
        "xtask",
        "--all-features",
    ])?;

    // Then build the reports.
    report(&["--lcov", "--output-path", "target/lcov.info"])?;
    report(if open {
        &["--open"]
    } else {
        &["--html"]
    })?;
    report(&["--show-missing-lines", "--fail-under-lines", MIN_LINES])
}

fn report(args: &[&str]) -> Result {
    let mut all = vec!["llvm-cov", "report", "--ignore-filename-regex", IGNORE];
    all.extend(args);
    cargo(&all)
}

fn cargo(args: &[&str]) -> Result {
    println!("\n> cargo {}", args.join(" "));
    // Cargo tests CARGO to its own path when it runs us.
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let status = Command::new(cargo)
        .args(args)
        .status()
        .map_err(|e| format!("could not start cargo: {e}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("`cargo {}` failed", args.join(" ")))
    }
}
