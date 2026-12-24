//! Checks that commits carry a Developer Certificate of Origin sign-off.

use crate::{Error, run as run_command};
use std::process::Command;

/// Fails when a commit in `base..head` has no `Signed-off-by` trailer.
pub fn run(base: &str, head: &str) -> Result<String, Error> {
    let range = format!("{base}..{head}");
    let log = run_command(Command::new("git").args([
        "log",
        "--format=%h%x1f%s%x1f%(trailers:key=Signed-off-by,valueonly,separator=%x2C)",
        "--end-of-options",
        &range,
    ]))?;
    let missing = unsigned(&log);
    if missing.is_empty() {
        Ok(format!("dco: {} commits signed off", log.lines().count()))
    } else {
        Err(format!(
            "dco: not signed off:\n  {}\nOwn commits: git commit --amend -s, or git rebase --signoff.",
            missing.join("\n  ")
        ))
    }
}

/// Returns the commits in the log that have no sign-off.
fn unsigned(log: &str) -> Vec<String> {
    log.lines()
        .filter_map(|line| {
            let mut fields = line.split('\u{1f}');
            let commit = fields.next()?;
            let subject = fields.next().unwrap_or_default();
            let sign_off = fields.next().unwrap_or_default();
            (!sign_off.contains('@')).then(|| format!("{commit} {subject}"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::unsigned;

    #[test]
    fn finds_commits_without_a_sign_off() {
        let log = "a1\u{1f}One\u{1f}A Person <a@example.org>\nb2\u{1f}Two\u{1f}\n";
        assert_eq!(unsigned(log), ["b2 Two"]);
    }

    #[test]
    fn accepts_an_empty_range() {
        assert_eq!(unsigned("").len(), 0);
    }
}
