use std::io::{self, BufRead, IsTerminal, Write};

use clap::Args;

use super::Result;
use crate::strength;

const EXAMPLES: &str = "\
Examples:
  passgen check \"myPassword123!\"
  passgen check \"correct-horse-battery\"
  passgen check < password.txt     # keeps the password out of the shell history";

/// Check the entropy and strength level of a password
#[derive(Args)]
#[command(after_help = EXAMPLES)]
pub struct CheckArgs {
    /// Password to check; read from the first line of standard input if omitted
    password: Option<String>,
}

/// Evaluates the given password and writes its length, entropy and strength level as JSON.
pub fn run(args: &CheckArgs, out: &mut impl Write) -> Result<()> {
    let password = match &args.password {
        Some(password) => password.clone(),
        None => {
            let stdin = io::stdin();
            if stdin.is_terminal() {
                eprint!("Password (input is visible): ");
            }
            read_password(&mut stdin.lock())?
        }
    };
    let password = password.as_str();
    let entropy = (strength::entropy(password) * 100.0).round() / 100.0;

    writeln!(out, "{{")?;
    writeln!(out, "  \"password\": {},", json_string(password))?;
    writeln!(out, "  \"length\": {},", password.chars().count())?;
    writeln!(out, "  \"entropy_bits\": {entropy},")?;
    writeln!(out, "  \"level\": \"{}\"", strength::check(password))?;
    writeln!(out, "}}")?;
    Ok(())
}

/// Reads the first line of `input`, without its line ending.
fn read_password(input: &mut impl BufRead) -> Result<String> {
    let mut line = String::new();
    if input.read_line(&mut line)? == 0 {
        return Err("no password given on standard input".into());
    }
    let line = line.strip_suffix('\n').unwrap_or(&line);
    Ok(line.strip_suffix('\r').unwrap_or(line).to_string())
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
    use super::super::tests::run;
    use super::*;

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
    fn check_counts_characters_instead_of_bytes() {
        let out = run(&["passgen", "check", "日本語"]).unwrap();
        assert!(out.contains("\"length\": 3,"), "{out}");
    }

    #[test]
    fn read_password_takes_the_first_line() {
        for (input, want) in [
            ("secret", "secret"),
            ("secret\n", "secret"),
            ("secret\r\nnext\n", "secret"),
            (" a b \n", " a b "),
            ("\n", ""),
        ] {
            assert_eq!(read_password(&mut input.as_bytes()).unwrap(), want);
        }
        assert!(read_password(&mut "".as_bytes()).is_err());
    }

    #[test]
    fn json_string_escapes_special_characters() {
        assert_eq!(
            json_string("a\"\\\t\u{1}\u{2028}<é"),
            r#""a\"\\\t\u0001\u2028<é""#
        );
    }
}
