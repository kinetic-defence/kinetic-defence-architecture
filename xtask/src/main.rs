//! Checks for the KINETIC Defence architecture repository.
//!
//! Run `cargo xtask` for the list of commands.

mod check;
mod dco;
mod markdown;
mod model;
mod site;

use std::path::PathBuf;
use std::process::{Command, ExitCode};

/// The error type of every command: a message for the person who ran it.
type Error = String;

const USAGE: &str = "\
Usage: cargo xtask <command>

  check              Check notes, links, requirements, ADRs, logos and workflows
  model              Validate workspace.dsl and update the diagrams in arc42/
  model --check      The same, but fail when a diagram is out of date
  site               Build the website in target/site, and check its links
  dco <base> <head>  Check that every commit in the range is signed off

`model` and `site` need Docker or Podman. `site` also needs curl, tar and sha512sum.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["check"] => root().and_then(|root| check::run(&root)),
        ["model"] => root().and_then(|root| model::run(&root, false)),
        ["model", "--check"] => root().and_then(|root| model::run(&root, true)),
        ["site"] => root().and_then(|root| site::run(&root)),
        ["dco", base, head] => dco::run(base, head),
        _ => Err(USAGE.to_owned()),
    };
    match result {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

/// Returns the root of the Git repository.
fn root() -> Result<PathBuf, Error> {
    let output = run(Command::new("git").args(["rev-parse", "--show-toplevel"]))?;
    Ok(PathBuf::from(output.trim_end()))
}

/// Runs a command and returns its standard output.
fn run(command: &mut Command) -> Result<String, Error> {
    let name = command.get_program().to_string_lossy().into_owned();
    let output = command
        .output()
        .map_err(|error| format!("cannot run {name}: {error}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    if output.status.success() {
        Ok(stdout)
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!(
            "{name} failed: {}\n{stdout}{stderr}",
            output.status
        ))
    }
}
