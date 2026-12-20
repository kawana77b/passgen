use std::fmt;

/// Strength level of a password, from weakest to strongest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Weak,
    Fair,
    Strong,
    VeryStrong,
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Level::Weak => "weak",
            Level::Fair => "fair",
            Level::Strong => "strong",
            Level::VeryStrong => "very strong",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_display() {
        assert_eq!(Level::Weak.to_string(), "weak");
        assert_eq!(Level::Fair.to_string(), "fair");
        assert_eq!(Level::Strong.to_string(), "strong");
        assert_eq!(Level::VeryStrong.to_string(), "very strong");
    }
}
