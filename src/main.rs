mod clipboard;
mod cmd;
mod generator;
mod passphrase;
mod random;
mod strength;
mod uid;

use std::io::{self, BufWriter, ErrorKind};
use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    let cli = match cmd::Cli::try_parse() {
        Ok(cli) => cli,
        Err(err) => {
            let _ = err.print();
            // --help and --version are also reported as errors, but print to stdout.
            return if err.use_stderr() {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            };
        }
    };

    let mut out = BufWriter::new(io::stdout().lock());
    match cli.run(&mut out) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            // Stay quiet when the reader goes away, e.g. `passgen -n 100000 | head`.
            let broken_pipe = err
                .downcast_ref::<io::Error>()
                .is_some_and(|e| e.kind() == ErrorKind::BrokenPipe);
            if !broken_pipe {
                eprintln!("error: {err}");
            }
            ExitCode::FAILURE
        }
    }
}
