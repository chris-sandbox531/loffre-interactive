//! Latence simulée : parsing des plages `"min-max"` et endormissement aléatoire.

use std::time::Duration;

use rand::Rng;

/// Plage de latence par défaut si une variable d'env est absente ou invalide.
const FALLBACK_RANGE: (u64, u64) = (500, 1500);

/// Parse une plage de la forme `"min-max"` (en millisecondes) vers `(min, max)`.
///
/// Tolérant : une valeur unique `"1200"` donne `(1200, 1200)` ; une entrée invalide
/// retombe sur [`FALLBACK_RANGE`] ; si `min > max`, les bornes sont échangées.
pub fn parse_range(raw: &str) -> (u64, u64) {
    let raw = raw.trim();
    let parsed = match raw.split_once('-') {
        Some((min, max)) => match (min.trim().parse::<u64>(), max.trim().parse::<u64>()) {
            (Ok(min), Ok(max)) => Some((min, max)),
            _ => None,
        },
        None => raw.parse::<u64>().ok().map(|v| (v, v)),
    };

    match parsed {
        Some((min, max)) if min <= max => (min, max),
        Some((min, max)) => (max, min),
        None => FALLBACK_RANGE,
    }
}

/// Endort la tâche courante d'une durée aléatoire uniforme dans `range` (en ms).
pub async fn sleep_in(range: (u64, u64)) {
    let (min, max) = range;
    let ms = if min >= max {
        min
    } else {
        rand::thread_rng().gen_range(min..=max)
    };
    tokio::time::sleep(Duration::from_millis(ms)).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_range_min_max() {
        assert_eq!(parse_range("800-2500"), (800, 2500));
    }

    #[test]
    fn test_parse_range_single_value() {
        assert_eq!(parse_range("1200"), (1200, 1200));
    }

    #[test]
    fn test_parse_range_swaps_inverted_bounds() {
        assert_eq!(parse_range("2000-500"), (500, 2000));
    }

    #[test]
    fn test_parse_range_invalid_falls_back() {
        assert_eq!(parse_range("abc"), FALLBACK_RANGE);
        assert_eq!(parse_range("10-xyz"), FALLBACK_RANGE);
    }

    #[test]
    fn test_parse_range_tolerates_whitespace() {
        assert_eq!(parse_range("  300 - 900 "), (300, 900));
    }
}
