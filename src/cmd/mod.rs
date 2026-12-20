//! Command-line interface: the root command and one module per subcommand.

mod check;
mod completion;
mod list_rules;
mod root;
mod uid;

use std::error::Error;

pub use root::Cli;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn ensure_count(count: usize) -> Result<()> {
    if count < 1 {
        return Err("count must be at least 1".into());
    }
    Ok(())
}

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
            &["passgen", "-r", "foo"],
            &["passgen", "-s", "foo"],
            &["passgen", "uid", "foo"],
            &["passgen", "uid", "v4", "-n", "0"],
            &["passgen", "check"],
            &["passgen", "-n", "5", "uid", "v4"],
        ] {
            assert!(run(args).is_err(), "{args:?} should fail");
        }
    }
}
