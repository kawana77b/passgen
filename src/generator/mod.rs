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

impl Config {
    /// Returns the character groups that must appear in each password.
    fn groups(&self) -> Vec<&'static str> {
        self.rule.info().groups(self.symbol_set.info())
    }

    /// Returns the exact entropy in bits of passwords generated with these settings.
    ///
    /// All valid passwords are equally likely, so this is the binary logarithm of their
    /// number. The length must be large enough for `generate` to succeed.
    pub fn entropy(&self) -> f64 {
        let groups = self.groups();
        let charset_size = groups.concat().len() as f64;
        let length = self.length as f64;

        // Share of all strings over the charset that contain every group, by
        // inclusion-exclusion: each `missing` is a bit set of groups left out.
        let valid_share: f64 = (0..1u32 << groups.len())
            .map(|missing| {
                let missing_size: usize = groups
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| missing & (1 << i) != 0)
                    .map(|(_, group)| group.len())
                    .sum();
                let share = (1.0 - missing_size as f64 / charset_size).powf(length);
                if missing.count_ones() % 2 == 0 {
                    share
                } else {
                    -share
                }
            })
            .sum();

        length * charset_size.log2() + valid_share.log2()
    }
}

/// Generates a single password based on the provided configuration.
///
/// Every character group of the rule appears at least once, and all passwords that
/// satisfy this are equally likely. Returns an error if
/// the length is too short for that, or if the OS random source fails.
pub fn generate(cfg: &Config) -> Result<String, Box<dyn Error>> {
    let groups = cfg.groups();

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
    fn entropy_is_the_logarithm_of_the_number_of_valid_passwords() {
        // At the minimum length: orders of the groups * product of the group sizes.
        let tests = [
            (Rule::Lower, 16, 26f64.powi(16)),
            (Rule::Mixed, 3, 52f64.powi(3) - 2.0 * 26f64.powi(3)),
            (Rule::Alnum, 3, 6.0 * 26.0 * 26.0 * 10.0),
            (Rule::Full, 4, 24.0 * 26.0 * 26.0 * 10.0 * 3.0),
        ];
        for (rule, length, valid) in tests {
            let cfg = Config {
                length,
                rule,
                symbol_set: SymbolSet::Safe,
                count: 1,
            };
            let got = cfg.entropy();
            assert!((got - valid.log2()).abs() < 1e-9, "{got}");
        }
    }

    #[test]
    fn entropy_is_finite_for_the_longest_password() {
        let cfg = Config {
            length: 1024,
            rule: Rule::Full,
            symbol_set: SymbolSet::Full,
            count: 1,
        };
        // Practically every string of this length contains all groups.
        let want = 1024.0 * 87f64.log2();
        assert!((cfg.entropy() - want).abs() < 1e-6, "{}", cfg.entropy());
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
