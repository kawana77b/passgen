use std::collections::HashSet;
use std::fmt;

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

/// Character pools. Each pool's size is its number of characters.
const POOLS: [&str; 4] = [
    "abcdefghijklmnopqrstuvwxyz",
    "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
    "0123456789",
    "!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~", // printable ASCII symbols (RFC 4086)
];

/// Returns the estimated entropy of the password in bits.
///
/// Formula: `H = L_eff × log2(N)`
///
/// ```text
/// N     = pool size (sum of sizes of each character pool present in the password)
/// L_eff = effective length, which penalises repeated characters:
///         L_eff = unique_count + (total_length - unique_count) × 0.5
/// ```
///
/// Repeated characters reduce L_eff because each additional occurrence of the
/// same character contributes less unpredictability than a novel one. A password
/// consisting entirely of one character (e.g. "aaaa…") therefore scores much
/// lower than one with the same length but all distinct characters.
///
/// The base formula and pool sizes follow RFC 4086 "Randomness Requirements for
/// Security" (Section 8.1): <https://www.rfc-editor.org/rfc/rfc4086#section-8.1>
pub fn entropy(password: &str) -> f64 {
    let pool_size: usize = POOLS
        .iter()
        .filter(|pool| password.contains(|c| pool.contains(c)))
        .map(|pool| pool.len())
        .sum();
    if pool_size == 0 {
        return 0.0;
    }

    let total = password.chars().count();
    let unique = password.chars().collect::<HashSet<_>>().len();
    let effective_length = unique as f64 + (total - unique) as f64 * 0.5;

    effective_length * (pool_size as f64).log2()
}

/// Evaluates the strength of the given password.
///
/// Strength thresholds are based on entropy in bits, derived from the guidance in
/// NIST SP 800-63B (Section 5.1.1) and the general industry convention for
/// minimum acceptable entropy in authentication contexts:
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
pub fn check(password: &str) -> Level {
    match entropy(password) {
        e if e >= 80.0 => Level::VeryStrong,
        e if e >= 60.0 => Level::Strong,
        e if e >= 40.0 => Level::Fair,
        _ => Level::Weak,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entropy_matches_formula() {
        // (password, pool size, effective length = unique + (total - unique) * 0.5)
        let tests = [
            ("abcdef", 26, 6.0),
            ("abcDEF", 52, 6.0),
            ("abc123", 36, 6.0),
            ("abcDEF123", 62, 9.0),
            ("abcDEF123!", 94, 10.0),
            // unique=1, repeated=15
            ("aaaaaaaaaaaaaaaa", 26, 8.5),
            // unique=5, repeated=5
            ("aabbccddee", 26, 7.5),
        ];
        for (password, pool, effective) in tests {
            let want = effective * f64::from(pool).log2();
            let got = entropy(password);
            assert!(
                (got - want).abs() < 1e-9,
                "entropy({password:?}) = {got}, want {want}"
            );
        }
        assert_eq!(entropy(""), 0.0);
    }

    #[test]
    fn check_applies_thresholds() {
        let tests = [
            ("abc", Level::Weak),
            // 8 * 4.700 = 37.6
            ("abcdefgh", Level::Weak),
            // 8.5 * 4.700 = 39.9
            ("aaaaaaaaaaaaaaaa", Level::Weak),
            // 9 * 4.700 = 42.3
            ("abcdefghi", Level::Fair),
            // 8 * 5.954 = 47.6
            ("abcDEF12", Level::Fair),
            // 11 * 6.555 = 72.1
            ("abcDEF1234!", Level::Strong),
            // 12 * 5.954 = 71.4
            ("abcDEF123456", Level::Strong),
            // 13 * 6.555 = 85.2
            ("abcDEF123456!", Level::VeryStrong),
            // Long passphrase with repeats.
            ("correct-horse-battery", Level::VeryStrong),
        ];
        for (password, want) in tests {
            assert_eq!(
                check(password),
                want,
                "{password:?} has {:.2} bits",
                entropy(password)
            );
        }
    }

    #[test]
    fn level_display() {
        assert_eq!(Level::Weak.to_string(), "weak");
        assert_eq!(Level::Fair.to_string(), "fair");
        assert_eq!(Level::Strong.to_string(), "strong");
        assert_eq!(Level::VeryStrong.to_string(), "very strong");
    }
}
