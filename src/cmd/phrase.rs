use std::io::Write;

use clap::{Args, value_parser};

use super::{MAX_COUNT, Result};
use crate::passphrase::{self, Config};
use crate::{clipboard, strength::Level};

/// Largest accepted number of words.
const MAX_WORDS: i64 = 100;

const EXAMPLES: &str = "\
Examples:
  passgen phrase                         # 10 passphrases of 6 words
  passgen phrase -w 7                    # 7 words
  passgen phrase -s                      # separate words with spaces
  passgen phrase --sep _                 # separate words with underscores
  passgen phrase --capitalize --number   # for sites requiring uppercase and digits";

/// Generate passphrases from random words (EFF large wordlist)
#[derive(Args)]
#[command(after_help = EXAMPLES)]
pub struct PhraseArgs {
    /// Number of words (1-100)
    #[arg(short, long, default_value_t = 6, value_parser = value_parser!(u32).range(1..=MAX_WORDS))]
    words: u32,

    /// Text placed between words
    #[arg(long, default_value = "-")]
    sep: String,

    /// Separate words with spaces, same as --sep " "
    #[arg(short, long, conflicts_with = "sep")]
    space: bool,

    /// Capitalize the first letter of each word
    #[arg(long)]
    capitalize: bool,

    /// Append a random digit
    #[arg(long)]
    number: bool,

    /// Number of passphrases to generate (1-100000)
    #[arg(short = 'n', long, default_value_t = 10, value_parser = value_parser!(u32).range(1..=MAX_COUNT))]
    count: u32,

    /// Show entropy-based strength level next to each passphrase
    #[arg(short = 'S', long)]
    show_strength: bool,

    /// Copy the first passphrase to the clipboard
    #[arg(short, long)]
    clip: bool,
}

/// Generates passphrases and writes one per line.
pub fn run(args: &PhraseArgs, out: &mut impl Write) -> Result<()> {
    let cfg = Config {
        words: args.words as usize,
        separator: if args.space {
            " ".to_string()
        } else {
            args.sep.clone()
        },
        capitalize: args.capitalize,
        number: args.number,
        count: args.count as usize,
    };
    let passphrases = passphrase::generate_n(&cfg)?;
    // Same for all of them. `strength::check` would overrate dictionary words.
    let level = Level::from_entropy(cfg.entropy());

    for p in &passphrases {
        if args.show_strength {
            writeln!(out, "{p}  [{level}]")?;
        } else {
            writeln!(out, "{p}")?;
        }
    }

    if args.clip {
        out.flush()?;
        clipboard::write(&passphrases[0]).map_err(|e| format!("clipboard: {e}"))?;
        eprintln!("copied the first passphrase to the clipboard");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::tests::run;

    #[test]
    fn default_output_is_ten_passphrases() {
        let out = run(&["passgen", "phrase"]).unwrap();
        assert_eq!(out.lines().count(), 10);
        // A few words contain a hyphen themselves.
        assert!(out.lines().all(|p| p.split('-').count() >= 6));
    }

    #[test]
    fn separator_is_used() {
        for (args, sep) in [
            (&["--sep", "_"][..], '_'),
            (&["--sep", " "], ' '),
            (&["--space"], ' '),
            (&["-s"], ' '),
        ] {
            let out = run(&[&["passgen", "phrase", "-w", "4"], args].concat()).unwrap();
            assert!(out.lines().all(|p| p.split(sep).count() == 4), "{out}");
        }
    }

    #[test]
    fn strength_is_based_on_the_number_of_words() {
        for (words, level) in [
            ("3", "[weak]"),
            ("4", "[fair]"),
            ("6", "[strong]"),
            ("7", "[very strong]"),
        ] {
            let out = run(&["passgen", "phrase", "-S", "-w", words]).unwrap();
            assert!(out.lines().all(|p| p.ends_with(level)), "{out}");
        }
    }
}
