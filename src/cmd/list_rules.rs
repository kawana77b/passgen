use std::io::Write;

use super::Result;
use crate::generator::{RULES, SYMBOL_SETS};

/// Writes the available generation rules and symbol sets as aligned text.
pub fn run(out: &mut impl Write) -> Result<()> {
    writeln!(out, "Rules (-r / --rule):")?;
    for r in &RULES {
        writeln!(out, "  {:<8}  {:<24}  {}", r.name, r.charset, r.description)?;
    }

    writeln!(out)?;
    writeln!(
        out,
        "Symbol sets (-s / --symbol-set, used with --rule=full):"
    )?;
    for s in &SYMBOL_SETS {
        writeln!(out, "  {}  {:<28}  {}", s.name, s.charset, s.description)?;
    }
    Ok(())
}
