//! Unique ID generation.

mod nanoid;

use clap::ValueEnum;
use getrandom::Error;
use uuid::Uuid;

/// Selects the type of ID to generate.
#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Kind {
    V4,
    V7,
    Nanoid,
}

/// Generates a single ID of the given kind.
///
/// UUIDs are formatted as lowercase hyphenated strings.
pub fn generate(kind: Kind) -> Result<String, Error> {
    match kind {
        Kind::V4 => Ok(Uuid::new_v4().to_string()),
        Kind::V7 => Ok(Uuid::now_v7().to_string()),
        Kind::Nanoid => nanoid::generate(),
    }
}

/// Generates `count` IDs of the given kind.
pub fn generate_n(kind: Kind, count: usize) -> Result<Vec<String>, Error> {
    (0..count).map(|_| generate(kind)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuids_are_valid() {
        for (kind, version) in [(Kind::V4, 4), (Kind::V7, 7)] {
            let got = generate(kind).unwrap();
            assert_eq!(got.len(), 36);
            assert_eq!(got, got.to_lowercase());
            let parsed = Uuid::parse_str(&got).unwrap();
            assert_eq!(parsed.get_version_num(), version);
        }
    }

    #[test]
    fn uuid_v7_is_sorted() {
        let ids = generate_n(Kind::V7, 1000).unwrap();
        assert!(ids.is_sorted());
    }

    #[test]
    fn generate_n_returns_requested_count() {
        for kind in [Kind::V4, Kind::V7, Kind::Nanoid] {
            assert_eq!(generate_n(kind, 10).unwrap().len(), 10);
        }
    }
}
