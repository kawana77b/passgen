use getrandom::Error;

use crate::random;

const ALPHABET: &str = "_-0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
const LENGTH: usize = 21;

/// Generates a NanoID with the default alphabet and length.
pub fn generate() -> Result<String, Error> {
    (0..LENGTH).map(|_| random::pick(ALPHABET)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_default_length_and_alphabet() {
        let got = generate().unwrap();
        assert_eq!(got.len(), 21);
        assert!(got.chars().all(|c| ALPHABET.contains(c)));
    }
}
