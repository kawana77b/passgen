//! Command-line interface: the root command and one module per subcommand.

mod check;
mod completion;
mod list_rules;
mod phrase;
mod root;
mod uid;

use std::error::Error;

pub use root::Cli;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Largest value accepted by the `--count` options, to keep memory use reasonable.
const MAX_COUNT: i64 = 100_000;

#[cfg(test)]
mod tests {
    use clap::{CommandFactory, Parser};

    use super::*;

    /// Runs passgen with the given arguments and returns what it printed.
    pub fn run(args: &[&str]) -> Result<String> {
        let mut out = Vec::new();
        Cli::try_parse_from(args)?.run(&mut out)?;
        Ok(String::from_utf8(out)?)
    }

    #[test]
    fn command_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn invalid_arguments_are_rejected() {
        for args in [
            &["passgen", "-l", "0"][..],
            &["passgen", "-l", "3"],
            &["passgen", "-n", "0"],
            &["passgen", "-l", "1025"],
            &["passgen", "-l", "18446744073709551615"],
            &["passgen", "-n", "100001"],
            &["passgen", "-r", "foo"],
            &["passgen", "-s", "foo"],
            &["passgen", "phrase", "-w", "0"],
            &["passgen", "phrase", "-w", "101"],
            &["passgen", "phrase", "-n", "0"],
            &["passgen", "phrase", "--space", "--sep", "_"],
            &["passgen", "uid", "foo"],
            &["passgen", "uid", "v4", "-n", "0"],
            &["passgen", "uid", "v4", "-n", "100001"],
            &["passgen", "-n", "5", "uid", "v4"],
        ] {
            assert!(run(args).is_err(), "{args:?} should fail");
        }
    }
}
