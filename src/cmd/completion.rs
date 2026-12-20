use std::io::Write;

use clap::{Args, CommandFactory};
use clap_complete::Shell;

use super::{Cli, Result};

/// Generate the autocompletion script for the specified shell
#[derive(Args)]
pub struct CompletionArgs {
    shell: Shell,
}

/// Writes the autocompletion script for the requested shell.
pub fn run(args: &CompletionArgs, out: &mut impl Write) -> Result<()> {
    // clap_complete panics on write errors, so render into memory first.
    let mut script = Vec::new();
    clap_complete::generate(args.shell, &mut Cli::command(), "passgen", &mut script);
    out.write_all(&script)?;
    Ok(())
}
