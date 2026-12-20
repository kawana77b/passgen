use std::error::Error;

use clap::ValueEnum;

use crate::random;

const LOWER_CHARS: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPER_CHARS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGIT_CHARS: &str = "0123456789";

#[derive(Clone, Copy, ValueEnum)]
pub enum Rule {
    Lower,
    Mixed,
    Alnum,
    Full,
}

pub struct RuleInfo {
    pub name: &'static str,
    /// Display label shown in list-rules.
    pub charset: &'static str,
    pub description: &'static str,
    /// Character groups guaranteed to appear in every password.
    base_groups: &'static [&'static str],
    /// Whether a symbol group is appended (requires a symbol set).
    use_symbols: bool,
}

/// Indexed by `Rule`.
pub static RULES: [RuleInfo; 4] = [
    RuleInfo {
        name: "lower",
        charset: "a-z",
        description: "Lowercase letters only",
        base_groups: &[LOWER_CHARS],
        use_symbols: false,
    },
    RuleInfo {
        name: "mixed",
        charset: "a-z, A-Z",
        description: "Upper and lowercase letters",
        base_groups: &[LOWER_CHARS, UPPER_CHARS],
        use_symbols: false,
    },
    RuleInfo {
        name: "alnum",
        charset: "a-z, A-Z, 0-9",
        description: "Letters and digits",
        base_groups: &[LOWER_CHARS, UPPER_CHARS, DIGIT_CHARS],
        use_symbols: false,
    },
    RuleInfo {
        name: "full",
        charset: "a-z, A-Z, 0-9, symbols",
        description: "Letters, digits, and symbols (default)",
        base_groups: &[LOWER_CHARS, UPPER_CHARS, DIGIT_CHARS],
        use_symbols: true,
    },
];

#[derive(Clone, Copy, ValueEnum)]
pub enum SymbolSet {
    Safe,
    Common,
    Full,
}

pub struct SymbolSetInfo {
    pub name: &'static str,
    /// Display label and actual character pool.
    pub charset: &'static str,
    pub description: &'static str,
}

/// Indexed by `SymbolSet`.
pub static SYMBOL_SETS: [SymbolSetInfo; 3] = [
    SymbolSetInfo {
        name: "safe",
        charset: "-_.",
        description: "Safe — unlikely to be rejected by websites",
    },
    SymbolSetInfo {
        name: "common",
        charset: "!@#$%^&*",
        description: "Common (default)",
    },
    SymbolSetInfo {
        name: "full",
        charset: "!@#$%^&*()-_=+[]{};:,./?'",
        description: "Full — all supported symbols",
    },
];

pub struct Config {
    pub length: usize,
    pub rule: Rule,
    pub symbol_set: SymbolSet,
    pub count: usize,
}

/// Generates a single password based on the provided configuration.
pub fn generate(cfg: &Config) -> Result<String, Box<dyn Error>> {
    let rule = &RULES[cfg.rule as usize];
    let mut groups = rule.base_groups.to_vec();
    if rule.use_symbols {
        groups.push(SYMBOL_SETS[cfg.symbol_set as usize].charset);
    }

    if cfg.length < groups.len() {
        return Err(format!(
            "length must be at least {} for the selected rule",
            groups.len()
        )
        .into());
    }

    let charset = groups.concat();

    // Shuffle the groups over the first positions so each one is guaranteed to appear.
    for i in (1..groups.len()).rev() {
        groups.swap(i, random::below(i + 1)?);
    }

    let mut password = String::with_capacity(cfg.length);
    for group in &groups {
        password.push(random::pick(group)?);
    }
    // Fill the remaining positions from the full charset.
    for _ in groups.len()..cfg.length {
        password.push(random::pick(&charset)?);
    }
    Ok(password)
}

/// Generates `cfg.count` passwords based on the provided configuration.
pub fn generate_n(cfg: &Config) -> Result<Vec<String>, Box<dyn Error>> {
    (0..cfg.count).map(|_| generate(cfg)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_match_enum_order() {
        for rule in Rule::value_variants() {
            let value = rule.to_possible_value().unwrap();
            assert_eq!(RULES[*rule as usize].name, value.get_name());
        }
        for set in SymbolSet::value_variants() {
            let value = set.to_possible_value().unwrap();
            assert_eq!(SYMBOL_SETS[*set as usize].name, value.get_name());
        }
    }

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
}
