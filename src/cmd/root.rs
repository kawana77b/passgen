use std::io::Write;

use clap::{ArgAction, Args, Parser, Subcommand, value_parser};

use super::{MAX_COUNT, Result, check, completion, list_rules, phrase, uid};
use crate::generator::{self, Config, Rule, SymbolSet};
use crate::{
    clipboard,
    strength::{self, Level},
};

/// Largest accepted password length.
const MAX_LENGTH: i64 = 1024;

const ABOUT: &str = "\
passgen generates cryptographically secure random passwords using
the OS-provided CSPRNG.
By default it produces 10 passwords of 16 characters using letters, digits, and common symbols (!@#$%^&*).";

const EXAMPLES: &str = "\
Examples:
  passgen                          # 10 passwords, rule=full, symbol-set=common
  passgen -l 24                    # 24-character passwords
  passgen -n 5                     # 5 passwords
  passgen -r alnum                 # letters and digits only
  passgen -r full -s safe          # symbols restricted to -_.
  passgen -r full -s full -l 32    # all symbols, 32 characters
  passgen --show-strength          # show entropy level next to each password

  passgen phrase                   # 10 passphrases of 7 words
  passgen phrase -w 8 --space      # 8 words separated by spaces

  passgen uid v4                   # 10 UUIDs v4
  passgen uid v7 -n 5              # 5 UUIDs v7 (time-sortable)
  passgen uid nanoid               # 10 NanoIDs";

/// Parsed command line of passgen: the root command's options and an optional subcommand.
#[derive(Parser)]
#[command(
    name = "passgen",
    about = ABOUT,
    after_help = EXAMPLES,
    // Rendered as "passgen version x.y.z".
    version = concat!("version ", env!("CARGO_PKG_VERSION")),
    disable_version_flag = true,
    args_conflicts_with_subcommands = true
)]
pub struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    #[command(flatten)]
    generate: GenerateArgs,

    /// Print version
    #[arg(short = 'v', long, action = ArgAction::Version)]
    version: (),
}

#[derive(Args)]
struct GenerateArgs {
    /// Password length (1-1024)
    #[arg(short, long, default_value_t = 16, value_parser = value_parser!(u32).range(1..=MAX_LENGTH))]
    length: u32,

    /// Generation rule
    #[arg(short, long, value_enum, default_value_t = Rule::Full)]
    rule: Rule,

    /// Symbol set when using rule=full: safe (-_.), common (!@#$%^&*), full (!@#$%^&*()-_=+[]{};:,./?')
    #[arg(
        short,
        long,
        value_enum,
        default_value_t = SymbolSet::Common,
        hide_possible_values = true
    )]
    symbol_set: SymbolSet,

    /// Number of passwords to generate (1-100000)
    #[arg(short = 'n', long, default_value_t = 10, value_parser = value_parser!(u32).range(1..=MAX_COUNT))]
    count: u32,

    /// Show entropy-based strength level next to each password
    #[arg(short = 'S', long)]
    show_strength: bool,

    /// Copy the strongest password to the clipboard
    #[arg(short, long)]
    clip: bool,
}

#[derive(Subcommand)]
enum Command {
    Check(check::CheckArgs),
    Completion(completion::CompletionArgs),
    /// List available generation rules and symbol sets
    ListRules,
    Phrase(phrase::PhraseArgs),
    Uid(uid::UidArgs),
}

impl Cli {
    /// Runs the selected subcommand, or generates passwords when there is none.
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        match self.command {
            None => generate(&self.generate, out)?,
            Some(Command::Check(args)) => check::run(&args, out)?,
            Some(Command::Completion(args)) => completion::run(&args, out)?,
            Some(Command::ListRules) => list_rules::run(out)?,
            Some(Command::Phrase(args)) => phrase::run(&args, out)?,
            Some(Command::Uid(args)) => uid::run(&args, out)?,
        }
        out.flush()?;
        Ok(())
    }
}

fn generate(args: &GenerateArgs, out: &mut impl Write) -> Result<()> {
    let cfg = Config {
        length: args.length as usize,
        rule: args.rule,
        symbol_set: args.symbol_set,
        count: args.count as usize,
    };
    let mut passwords = generator::generate_n(&cfg)?;
    passwords.sort_by(|a, b| strength::entropy(b).total_cmp(&strength::entropy(a)));
    // Same for all of them. `strength::check` would guess the character set and overrate it.
    let level = Level::from_entropy(cfg.entropy());

    for p in &passwords {
        if args.show_strength {
            writeln!(out, "{p}  [{level}]")?;
        } else {
            writeln!(out, "{p}")?;
        }
    }

    if args.clip {
        out.flush()?;
        clipboard::write(&passwords[0]).map_err(|e| format!("clipboard: {e}"))?;
        eprintln!("copied the strongest password to the clipboard");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::tests::run;
    use super::*;

    #[test]
    fn default_output_is_ten_passwords_of_sixteen_characters() {
        let out = run(&["passgen"]).unwrap();
        assert_eq!(out.lines().count(), 10);
        assert!(out.lines().all(|p| p.len() == 16));
    }

    #[test]
    fn passwords_are_sorted_strongest_first() {
        let out = run(&["passgen", "-n", "50"]).unwrap();
        let entropies: Vec<f64> = out.lines().map(strength::entropy).collect();
        assert!(entropies.is_sorted_by(|a, b| a >= b));
    }

    #[test]
    fn strength_is_based_on_the_generation_settings() {
        // With 70 characters, 13 give 79.1 bits and 14 give 85.3 bits.
        for (length, level) in [("13", "[strong]"), ("14", "[very strong]")] {
            let out = run(&["passgen", "-S", "-n", "50", "-l", length]).unwrap();
            assert!(out.lines().all(|p| p.ends_with(level)), "{out}");
        }
    }
}
