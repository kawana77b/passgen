//! Passphrase generation.

use std::sync::LazyLock;

use getrandom::Error;

use crate::random;

/// EFF large wordlist, one word per line, without the dice numbers of the original.
/// By the Electronic Frontier Foundation, CC BY 4.0: <https://www.eff.org/dice>
static WORDS: LazyLock<Vec<&str>> =
    LazyLock::new(|| include_str!("wordlist.txt").lines().collect());

/// Settings for passphrase generation.
pub struct Config {
    /// Number of words in each passphrase.
    pub words: usize,
    /// Text placed between words.
    pub separator: String,
    /// Whether to capitalize the first letter of each word.
    pub capitalize: bool,
    /// Whether to append a random digit to the passphrase.
    pub number: bool,
    /// Number of passphrases returned by `generate_n`.
    pub count: usize,
}

impl Config {
    /// Returns the exact entropy in bits of passphrases generated with these settings.
    ///
    /// Only random choices count, so the separator and capitalization add nothing.
    /// No word is a prefix of another, so different choices always give different
    /// passphrases, even with an empty separator.
    pub fn entropy(&self) -> f64 {
        let words = self.words as f64 * (WORDS.len() as f64).log2();
        let number = if self.number { 10f64.log2() } else { 0.0 };
        words + number
    }
}

/// Generates a single passphrase based on the provided configuration.
pub fn generate(cfg: &Config) -> Result<String, Error> {
    let words = (0..cfg.words)
        .map(|_| {
            let word = WORDS[random::below(WORDS.len())?];
            Ok(if cfg.capitalize {
                capitalize(word)
            } else {
                word.to_string()
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;

    let mut passphrase = words.join(&cfg.separator);
    if cfg.number {
        passphrase.push(random::pick("0123456789")?);
    }
    Ok(passphrase)
}

/// Generates `cfg.count` passphrases based on the provided configuration.
pub fn generate_n(cfg: &Config) -> Result<Vec<String>, Error> {
    (0..cfg.count).map(|_| generate(cfg)).collect()
}

/// Uppercases the first letter of `word`, which must be non-empty ASCII.
fn capitalize(word: &str) -> String {
    word[..1].to_ascii_uppercase() + &word[1..]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> Config {
        Config {
            words: 6,
            separator: " ".to_string(),
            capitalize: false,
            number: false,
            count: 1,
        }
    }

    #[test]
    fn wordlist_is_complete() {
        assert_eq!(WORDS.len(), 7776);
        assert!(WORDS.iter().all(|word| {
            !word.is_empty() && word.chars().all(|c| c.is_ascii_lowercase() || c == '-')
        }));
    }

    /// `Config::entropy` relies on this. It also implies that there are no duplicates.
    #[test]
    fn no_word_is_a_prefix_of_another() {
        // In sorted order, a prefix is directly followed by a word starting with it.
        let mut words = WORDS.clone();
        words.sort_unstable();
        for pair in words.windows(2) {
            assert!(!pair[1].starts_with(pair[0]), "{pair:?}");
        }
    }

    #[test]
    fn passphrase_consists_of_listed_words() {
        let passphrase = generate(&config()).unwrap();
        let words: Vec<&str> = passphrase.split(' ').collect();
        assert_eq!(words.len(), 6);
        assert!(words.iter().all(|word| WORDS.contains(word)));
    }

    #[test]
    fn capitalize_and_number_are_applied() {
        let cfg = Config {
            capitalize: true,
            number: true,
            ..config()
        };
        let passphrase = generate(&cfg).unwrap();
        assert!(passphrase.ends_with(|c: char| c.is_ascii_digit()));
        assert!(
            passphrase
                .split(' ')
                .all(|word| word.starts_with(|c: char| c.is_ascii_uppercase()))
        );
    }

    #[test]
    fn entropy_counts_random_choices_only() {
        // log2(7776) = 12.925 bits per word, log2(10) = 3.322 bits for the digit.
        let plain = config();
        assert!((plain.entropy() - 77.549).abs() < 0.001);
        let decorated = Config {
            separator: "!?".to_string(),
            capitalize: true,
            ..config()
        };
        assert_eq!(decorated.entropy(), plain.entropy());
        let numbered = Config {
            number: true,
            ..config()
        };
        assert!((numbered.entropy() - 80.871).abs() < 0.001);
    }

    #[test]
    fn generate_n_returns_requested_count() {
        let cfg = Config {
            count: 5,
            ..config()
        };
        assert_eq!(generate_n(&cfg).unwrap().len(), 5);
    }
}
