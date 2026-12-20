use std::io::Write;

use clap::{Args, value_parser};

use super::{MAX_COUNT, Result};
use crate::uid::{self, Kind};

const EXAMPLES: &str = "\
Examples:
  passgen uid v4
  passgen uid v7 -n 5
  passgen uid nanoid";

/// Generate UUIDs or NanoIDs
#[derive(Args)]
#[command(after_help = EXAMPLES)]
pub struct UidArgs {
    kind: Kind,

    /// Number of IDs to generate (1-100000)
    #[arg(short = 'n', long, default_value_t = 10, value_parser = value_parser!(u32).range(1..=MAX_COUNT))]
    count: u32,
}

/// Generates unique IDs of the requested kind and writes one per line.
pub fn run(args: &UidArgs, out: &mut impl Write) -> Result<()> {
    for id in uid::generate_n(args.kind, args.count as usize)? {
        writeln!(out, "{id}")?;
    }
    Ok(())
}
