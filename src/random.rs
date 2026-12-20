//! Helpers on top of the OS-provided CSPRNG.

use getrandom::Error;

/// Returns a uniformly distributed integer in `0..max`. `max` must not be zero.
pub fn below(max: usize) -> Result<usize, Error> {
    let max = max as u64;
    // Reject values past the largest multiple of `max` to avoid modulo bias.
    let limit = u64::MAX - u64::MAX % max;
    loop {
        let n = getrandom::u64()?;
        if n < limit {
            return Ok((n % max) as usize);
        }
    }
}

/// Returns a random character of `chars`, which must be non-empty ASCII.
pub fn pick(chars: &str) -> Result<char, Error> {
    Ok(chars.as_bytes()[below(chars.len())?] as char)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn below_covers_the_whole_range() {
        let mut seen = [false; 5];
        for _ in 0..1000 {
            seen[below(5).unwrap()] = true;
        }
        assert_eq!(seen, [true; 5]);
    }
}
