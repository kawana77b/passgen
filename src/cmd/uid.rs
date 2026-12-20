use std::io::Write;

use clap::Args;

use super::{Result, ensure_count};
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

    /// Number of IDs to generate
    #[arg(short = 'n', long, default_value_t = 10)]
    count: usize,
}

/// Generates unique IDs of the requested kind and writes one per line.
///
/// Returns an error if the count is zero.
pub fn run(args: &UidArgs, out: &mut impl Write) -> Result<()> {
    ensure_count(args.count)?;
    for id in uid::generate_n(args.kind, args.count)? {
        writeln!(out, "{id}")?;
    }
    Ok(())
}
