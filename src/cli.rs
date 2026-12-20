use std::error::Error;
use std::io::Write;

use clap::{ArgAction, Args, CommandFactory, Parser, Subcommand};
use clap_complete::Shell;

use crate::generator::{self, Config, RULES, Rule, SYMBOL_SETS, SymbolSet};
use crate::{clipboard, strength, uid};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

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

  passgen uid v4                   # 10 UUIDs v4
  passgen uid v7 -n 5              # 5 UUIDs v7 (time-sortable)
  passgen uid nanoid               # 10 NanoIDs";

const CHECK_EXAMPLES: &str = "\
Examples:
  passgen check \"myPassword123!\"
  passgen check \"correct-horse-battery\"";

const UID_EXAMPLES: &str = "\
Examples:
  passgen uid v4
  passgen uid v7 -n 5
  passgen uid nanoid";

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
    /// Password length
    #[arg(short, long, default_value_t = 16)]
    length: usize,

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

    /// Number of passwords to generate
    #[arg(short = 'n', long, default_value_t = 10)]
    count: usize,

    /// Show entropy-based strength level next to each password
    #[arg(short = 'S', long)]
    show_strength: bool,

    /// Copy the strongest password to the clipboard
    #[arg(short, long)]
    clip: bool,
}

#[derive(Subcommand)]
enum Command {
    /// Check the entropy and strength level of a password
    #[command(after_help = CHECK_EXAMPLES)]
    Check { password: String },

    /// Generate the autocompletion script for the specified shell
    Completion { shell: Shell },

    /// List available generation rules and symbol sets
    ListRules,

    /// Generate UUIDs or NanoIDs
    #[command(after_help = UID_EXAMPLES)]
    Uid {
        kind: uid::Kind,

        /// Number of IDs to generate
        #[arg(short = 'n', long, default_value_t = 10)]
        count: usize,
    },
}

impl Cli {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        match self.command {
            None => generate(&self.generate, out)?,
            Some(Command::Check { password }) => check(&password, out)?,
            Some(Command::Completion { shell }) => completion(shell, out)?,
            Some(Command::ListRules) => list_rules(out)?,
            Some(Command::Uid { kind, count }) => generate_ids(kind, count, out)?,
        }
        out.flush()?;
        Ok(())
    }
}

fn generate(args: &GenerateArgs, out: &mut impl Write) -> Result<()> {
    if args.length < 1 {
        return Err("length must be at least 1".into());
    }
    ensure_count(args.count)?;

    let mut passwords = generator::generate_n(&Config {
        length: args.length,
        rule: args.rule,
        symbol_set: args.symbol_set,
        count: args.count,
    })?;
    passwords.sort_by(|a, b| strength::entropy(b).total_cmp(&strength::entropy(a)));

    for p in &passwords {
        if args.show_strength {
            writeln!(out, "{p}  [{}]", strength::check(p))?;
        } else {
            writeln!(out, "{p}")?;
        }
    }

    if args.clip {
        out.flush()?;
        let strongest = &passwords[0];
        clipboard::write(strongest).map_err(|e| format!("clipboard: {e}"))?;
        eprintln!("copied to clipboard: {strongest}");
    }
    Ok(())
}

fn check(password: &str, out: &mut impl Write) -> Result<()> {
    let entropy = (strength::entropy(password) * 100.0).round() / 100.0;

    writeln!(out, "{{")?;
    writeln!(out, "  \"password\": {},", json_string(password))?;
    writeln!(out, "  \"length\": {},", password.len())?;
    writeln!(out, "  \"entropy_bits\": {entropy},")?;
    writeln!(out, "  \"level\": \"{}\"", strength::check(password))?;
    writeln!(out, "}}")?;
    Ok(())
}

fn completion(shell: Shell, out: &mut impl Write) -> Result<()> {
    // clap_complete panics on write errors, so render into memory first.
    let mut script = Vec::new();
    clap_complete::generate(shell, &mut Cli::command(), "passgen", &mut script);
    out.write_all(&script)?;
    Ok(())
}

fn list_rules(out: &mut impl Write) -> Result<()> {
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

fn generate_ids(kind: uid::Kind, count: usize, out: &mut impl Write) -> Result<()> {
    ensure_count(count)?;
    for id in uid::generate_n(kind, count)? {
        writeln!(out, "{id}")?;
    }
    Ok(())
}

fn ensure_count(count: usize) -> Result<()> {
    if count < 1 {
        return Err("count must be at least 1".into());
    }
    Ok(())
}

/// Encodes `s` as a JSON string literal, including the surrounding quotes.
fn json_string(s: &str) -> String {
    let mut buf = String::with_capacity(s.len() + 2);
    buf.push('"');
    for c in s.chars() {
        match c {
            '"' => buf.push_str("\\\""),
            '\\' => buf.push_str("\\\\"),
            '\u{8}' => buf.push_str("\\b"),
            '\u{c}' => buf.push_str("\\f"),
            '\n' => buf.push_str("\\n"),
            '\r' => buf.push_str("\\r"),
            '\t' => buf.push_str("\\t"),
            '\0'..='\u{1f}' | '\u{2028}' | '\u{2029}' => {
                buf.push_str(&format!("\\u{:04x}", c as u32));
            }
            _ => buf.push(c),
        }
    }
    buf.push('"');
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str]) -> Result<String> {
        let mut out = Vec::new();
        Cli::try_parse_from(args)?.run(&mut out)?;
        Ok(String::from_utf8(out)?)
    }

    #[test]
    fn command_definition_is_valid() {
        Cli::command().debug_assert();
    }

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
    fn check_prints_json() {
        let out = run(&["passgen", "check", "myPassword123!"]).unwrap();
        let want = r#"{
  "password": "myPassword123!",
  "length": 14,
  "entropy_bits": 88.49,
  "level": "very strong"
}
"#;
        assert_eq!(out, want);
    }

    #[test]
    fn json_string_escapes_special_characters() {
        assert_eq!(
            json_string("a\"\\\t\u{1}\u{2028}<é"),
            r#""a\"\\\t\u0001\u2028<é""#
        );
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
