#![forbid(unsafe_code)]

use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let Some(path) = args.next() else {
        eprintln!("usage: agents-lint PATH");
        return ExitCode::from(2);
    };
    if args.next().is_some() {
        eprintln!("usage: agents-lint PATH");
        return ExitCode::from(2);
    }

    let report = agents_lint::check_dir(&path);
    if report.passed {
        println!("passed: true");
        ExitCode::SUCCESS
    } else {
        println!("passed: false");
        for finding in &report.findings {
            println!("{}", finding.detail);
        }
        ExitCode::from(1)
    }
}
