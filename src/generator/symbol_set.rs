use clap::ValueEnum;

/// Selects which symbols may appear in a password.
#[derive(Clone, Copy, ValueEnum)]
pub enum SymbolSet {
    Safe,
    Common,
    Full,
}

impl SymbolSet {
    /// Returns the details of this symbol set.
    pub fn info(self) -> &'static SymbolSetInfo {
        &SYMBOL_SETS[self as usize]
    }
}

/// Describes a symbol set.
pub struct SymbolSetInfo {
    /// Value accepted by `--symbol-set`.
    pub name: &'static str,
    /// Display label and actual character pool.
    pub charset: &'static str,
    /// Short explanation shown in list-rules.
    pub description: &'static str,
}

/// All symbol sets, indexed by `SymbolSet`.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_matches_enum_order() {
        for variant in SymbolSet::value_variants() {
            let value = variant.to_possible_value().unwrap();
            assert_eq!(variant.info().name, value.get_name());
        }
    }
}
