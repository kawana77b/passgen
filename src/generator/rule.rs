use clap::ValueEnum;

use super::symbol_set::SymbolSetInfo;

pub(super) const LOWER_CHARS: &str = "abcdefghijklmnopqrstuvwxyz";
pub(super) const UPPER_CHARS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
pub(super) const DIGIT_CHARS: &str = "0123456789";

/// Selects which character groups a password is made of.
#[derive(Clone, Copy, ValueEnum)]
pub enum Rule {
    Lower,
    Mixed,
    Alnum,
    Full,
}

impl Rule {
    /// Returns the details of this rule.
    pub fn info(self) -> &'static RuleInfo {
        &RULES[self as usize]
    }
}

/// Describes a generation rule.
pub struct RuleInfo {
    /// Value accepted by `--rule`.
    pub name: &'static str,
    /// Display label shown in list-rules.
    pub charset: &'static str,
    /// Short explanation shown in list-rules.
    pub description: &'static str,
    /// Character groups guaranteed to appear in every password.
    base_groups: &'static [&'static str],
    /// Whether a symbol group is appended (requires a symbol set).
    use_symbols: bool,
}

impl RuleInfo {
    /// Returns the character groups for this rule.
    ///
    /// `symbols` is only used when the rule includes symbols.
    pub fn groups(&self, symbols: &SymbolSetInfo) -> Vec<&'static str> {
        let mut groups = self.base_groups.to_vec();
        if self.use_symbols {
            groups.push(symbols.charset);
        }
        groups
    }
}

/// All generation rules, indexed by `Rule`.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_matches_enum_order() {
        for variant in Rule::value_variants() {
            let value = variant.to_possible_value().unwrap();
            assert_eq!(variant.info().name, value.get_name());
        }
    }
}
