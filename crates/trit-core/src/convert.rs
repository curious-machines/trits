use crate::trit::Trit;
use crate::word::{Word, WORD_TRITS};

/// Convert a signed 64-bit integer to a vector of balanced ternary trits (LST first).
/// The vector length is the minimum needed to represent the value (at least 1).
pub fn i64_to_trits(mut val: i64) -> Vec<Trit> {
    if val == 0 {
        return vec![Trit::Z];
    }

    let mut trits = Vec::new();
    while val != 0 {
        let r = ((val % 3) + 3) % 3;
        match r {
            0 => {
                trits.push(Trit::Z);
                val /= 3;
            }
            1 => {
                trits.push(Trit::P);
                val = (val - 1) / 3;
            }
            2 => {
                trits.push(Trit::N);
                val = (val + 1) / 3;
            }
            _ => unreachable!(),
        }
    }
    trits
}

/// Convert a slice of balanced ternary trits (LST first) to a signed 64-bit integer.
pub fn trits_to_i64(trits: &[Trit]) -> i64 {
    let mut result: i64 = 0;
    let mut power: i64 = 1;
    for (i, &trit) in trits.iter().enumerate() {
        result += trit.to_i8() as i64 * power;
        if i < trits.len() - 1 {
            power *= 3;
        }
    }
    result
}

/// Format a word as a string of N/Z/P characters, MST first.
pub fn word_to_string(w: Word) -> String {
    let mut s = String::with_capacity(WORD_TRITS);
    for i in (0..WORD_TRITS).rev() {
        s.push(match w.get_trit(i) {
            Trit::N => 'N',
            Trit::Z => 'Z',
            Trit::P => 'P',
        });
    }
    s
}

/// Parse a string of N/Z/P characters (MST first) into a Word.
/// Returns Err if the string contains invalid characters or is too long.
pub fn string_to_word(s: &str) -> Result<Word, String> {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() > WORD_TRITS {
        return Err(format!(
            "string too long: {} characters, max {}",
            chars.len(),
            WORD_TRITS
        ));
    }

    let mut trits = vec![Trit::Z; WORD_TRITS];

    // String is MST first, so the first character is the highest trit
    for (i, &ch) in chars.iter().enumerate() {
        let trit_pos = chars.len() - 1 - i;
        let trit = match ch {
            'N' | 'n' => Trit::N,
            'Z' | 'z' => Trit::Z,
            'P' | 'p' => Trit::P,
            _ => return Err(format!("invalid character '{ch}' at position {i}")),
        };
        trits[trit_pos] = trit;
    }

    Ok(Word::from_trits(&trits))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_i64_to_trits_zero() {
        let trits = i64_to_trits(0);
        assert_eq!(trits, vec![Trit::Z]);
    }

    #[test]
    fn test_i64_to_trits_positive() {
        let trits = i64_to_trits(1);
        assert_eq!(trits, vec![Trit::P]);

        let trits = i64_to_trits(5);
        // 5 = 9 - 3 - 1 = P N N
        assert_eq!(trits_to_i64(&trits), 5);
    }

    #[test]
    fn test_i64_to_trits_negative() {
        let trits = i64_to_trits(-1);
        assert_eq!(trits, vec![Trit::N]);

        let trits = i64_to_trits(-5);
        assert_eq!(trits_to_i64(&trits), -5);
    }

    #[test]
    fn test_trits_to_i64_roundtrip() {
        for v in [-1000, -100, -13, -1, 0, 1, 13, 100, 1000] {
            let trits = i64_to_trits(v);
            assert_eq!(trits_to_i64(&trits), v, "roundtrip failed for {v}");
        }
    }

    #[test]
    fn test_word_to_string() {
        let w = Word::ZERO;
        let s = word_to_string(w);
        assert_eq!(s.len(), 27);
        assert!(s.chars().all(|c| c == 'Z'));

        let w = Word::from_i64(1);
        let s = word_to_string(w);
        assert_eq!(s.chars().last().unwrap(), 'P');
    }

    #[test]
    fn test_string_to_word_roundtrip() {
        let values = [0, 1, -1, 42, -42, 12345, -12345];
        for v in values {
            let w = Word::from_i64(v);
            let s = word_to_string(w);
            let w2 = string_to_word(&s).unwrap();
            assert_eq!(w, w2, "roundtrip failed for value {v}");
        }
    }

    #[test]
    fn test_string_to_word_short() {
        // Short strings get padded with Z
        let w = string_to_word("P").unwrap();
        assert_eq!(w.to_i64(), 1);

        let w = string_to_word("PN").unwrap();
        // MST first: P is trit 1 (value 3), N is trit 0 (value -1) => 2
        assert_eq!(w.to_i64(), 2);
    }

    #[test]
    fn test_string_to_word_case_insensitive() {
        let w1 = string_to_word("PNZ").unwrap();
        let w2 = string_to_word("pnz").unwrap();
        assert_eq!(w1, w2);
    }

    #[test]
    fn test_string_to_word_invalid() {
        assert!(string_to_word("X").is_err());
        assert!(string_to_word("PNA").is_err());
    }

    #[test]
    fn test_string_to_word_too_long() {
        let s = "P".repeat(28);
        assert!(string_to_word(&s).is_err());
    }

    #[test]
    fn test_word_to_string_max_min() {
        let s = word_to_string(Word::MAX);
        assert!(s.chars().all(|c| c == 'P'));

        let s = word_to_string(Word::MIN);
        assert!(s.chars().all(|c| c == 'N'));
    }
}
