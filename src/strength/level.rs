use std::fmt;

/// Strength level of a password, from weakest to strongest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Weak,
    Fair,
    Strong,
    VeryStrong,
}

impl Level {
    /// Returns the level for the given entropy in bits.
    ///
    /// Thresholds are derived from the guidance in NIST SP 800-63B (Section 5.1.1) and
    /// the general industry convention for minimum acceptable entropy in
    /// authentication contexts:
    ///
    /// ```text
    /// < 40 bits  → Weak        (insufficient for most uses)
    /// 40–59 bits → Fair        (acceptable for low-risk contexts)
    /// 60–79 bits → Strong      (recommended for general use)
    /// ≥ 80 bits  → Very Strong (suitable for high-security contexts)
    /// ```
    ///
    /// See:
    ///   - NIST SP 800-63B: <https://pages.nist.gov/800-63-3/sp800-63b.html>
    ///   - RFC 4086:        <https://www.rfc-editor.org/rfc/rfc4086>
    pub fn from_entropy(bits: f64) -> Self {
        match bits {
            e if e >= 80.0 => Level::VeryStrong,
            e if e >= 60.0 => Level::Strong,
            e if e >= 40.0 => Level::Fair,
            _ => Level::Weak,
        }
    }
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
