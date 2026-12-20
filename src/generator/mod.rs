//! Password generation.

mod rule;
mod symbol_set;

use std::error::Error;

use crate::random;

pub use rule::{RULES, Rule};
pub use symbol_set::{SYMBOL_SETS, SymbolSet};

/// Settings for password generation.
pub struct Config {
    /// Number of characters in each password.
    pub length: usize,
    /// Character groups to use.
    pub rule: Rule,
    /// Symbols to use when the rule includes them.
    pub symbol_set: SymbolSet,
    /// Number of passwords returned by `generate_n`.
    pub count: usize,
}

/// Generates a single password based on the provided configuration.
///
/// Every character group of the rule appears at least once, and all passwords that
/// satisfy this are equally likely. Returns an error if
/// the length is too short for that, or if the OS random source fails.
pub fn generate(cfg: &Config) -> Result<String, Box<dyn Error>> {
    let groups = cfg.rule.info().groups(cfg.symbol_set.info());

    if cfg.length < groups.len() {
        return Err(format!(
            "length must be at least {} for the selected rule",
            groups.len()
        )
        .into());
    }

    // Draw every character from the full charset and start over if a group is missing.
    // Unlike placing one character per group first, this keeps every valid password
    // equally likely. The groups are disjoint, so a valid one always exists.
    let charset = groups.concat();
    loop {
        let password = (0..cfg.length)
            .map(|_| random::pick(&charset))
            .collect::<Result<String, _>>()?;
        if groups
            .iter()
            .all(|group| password.contains(|c| group.contains(c)))
        {
            return Ok(password);
        }
    }
}

/// Generates `cfg.count` passwords based on the provided configuration.
///
/// Fails under the same conditions as `generate`.
pub fn generate_n(cfg: &Config) -> Result<Vec<String>, Box<dyn Error>> {
    (0..cfg.count).map(|_| generate(cfg)).collect()
}

#[cfg(test)]
mod tests {
    use super::rule::{DIGIT_CHARS, LOWER_CHARS, UPPER_CHARS};
    use super::*;

    #[test]
    fn password_has_requested_length() {
        for length in [8, 16, 32] {
            let cfg = Config {
                length,
                rule: Rule::Alnum,
                symbol_set: SymbolSet::Common,
                count: 1,
            };
            assert_eq!(generate(&cfg).unwrap().len(), length);
        }
    }

    #[test]
    fn full_rule_contains_every_group() {
        let cfg = Config {
            length: 16,
            rule: Rule::Full,
            symbol_set: SymbolSet::Common,
            count: 1,
        };
        let got = generate(&cfg).unwrap();
        for group in [LOWER_CHARS, UPPER_CHARS, DIGIT_CHARS, "!@#$%^&*"] {
            assert!(
                got.contains(|c| group.contains(c)),
                "{got:?} is missing a character from {group:?}"
            );
        }
    }

    #[test]
    fn generate_n_returns_requested_count() {
        let cfg = Config {
            length: 16,
            rule: Rule::Full,
            symbol_set: SymbolSet::Common,
            count: 10,
        };
        assert_eq!(generate_n(&cfg).unwrap().len(), 10);
    }

    #[test]
    fn minimum_length_contains_every_group() {
        let cfg = Config {
            length: 4,
            rule: Rule::Full,
            symbol_set: SymbolSet::Safe,
            count: 100,
        };
        for got in generate_n(&cfg).unwrap() {
            for group in [LOWER_CHARS, UPPER_CHARS, DIGIT_CHARS, "-_."] {
                assert!(got.contains(|c| group.contains(c)), "{got:?}");
            }
        }
    }

    #[test]
    fn first_character_is_not_biased_toward_small_groups() {
        let cfg = Config {
            length: 16,
            rule: Rule::Full,
            symbol_set: SymbolSet::Common,
            count: 10_000,
        };
        let digits = generate_n(&cfg)
            .unwrap()
            .iter()
            .filter(|p| p.starts_with(|c: char| c.is_ascii_digit()))
            .count();
        // About 15% is expected. Reserving a leading position per group would give 25%.
        assert!((1_200..1_800).contains(&digits), "{digits}");
    }
}
