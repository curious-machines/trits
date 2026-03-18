use trit_core::Word;

/// Convert a 6-trit balanced ternary channel value to a u8 [0, 255].
/// 6 trits have range [-364, +364] = 729 levels.
pub fn trit_channel_to_u8(channel_value: i64) -> u8 {
    let clamped = channel_value.clamp(-364, 364);
    ((clamped + 364) * 255 / 728) as u8
}

/// Extract RGBA channels from a pixel word.
/// Layout: [6R (trits 21-26)][6G (trits 15-20)][6B (trits 9-14)][6A (trits 3-8)][3 unused (trits 0-2)]
/// Returns [r, g, b, a] as u8 values.
pub fn pixel_to_rgba(word: Word) -> [u8; 4] {
    let r_word = word.extract_trits(21, 6);
    let g_word = word.extract_trits(15, 6);
    let b_word = word.extract_trits(9, 6);
    let a_word = word.extract_trits(3, 6);

    [
        trit_channel_to_u8(r_word.to_i64()),
        trit_channel_to_u8(g_word.to_i64()),
        trit_channel_to_u8(b_word.to_i64()),
        trit_channel_to_u8(a_word.to_i64()),
    ]
}

/// Create a pixel word from RGBA u8 values (for convenience/testing).
/// Converts u8 [0, 255] back to 6-trit balanced ternary.
pub fn rgba_to_pixel(r: u8, g: u8, b: u8, a: u8) -> Word {
    fn u8_to_trit_channel(v: u8) -> i64 {
        (v as i64) * 728 / 255 - 364
    }

    let mut word = Word::ZERO;
    let r_val = Word::from_i64(u8_to_trit_channel(r));
    let g_val = Word::from_i64(u8_to_trit_channel(g));
    let b_val = Word::from_i64(u8_to_trit_channel(b));
    let a_val = Word::from_i64(u8_to_trit_channel(a));

    // Place channels at correct trit positions
    for i in 0..6 {
        word = word.set_trit(21 + i, r_val.get_trit(i));
        word = word.set_trit(15 + i, g_val.get_trit(i));
        word = word.set_trit(9 + i, b_val.get_trit(i));
        word = word.set_trit(3 + i, a_val.get_trit(i));
    }
    word
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_round_trip_rgba() {
        // Round-trip: rgba_to_pixel then pixel_to_rgba should approximately match.
        // There is quantization error from i64->trit->i64 conversion, so allow +-1.
        for &(r, g, b, a) in &[
            (0u8, 0u8, 0u8, 0u8),
            (255, 255, 255, 255),
            (128, 64, 32, 200),
            (1, 1, 1, 1),
        ] {
            let word = rgba_to_pixel(r, g, b, a);
            let [rr, gg, bb, aa] = pixel_to_rgba(word);
            assert!(
                (rr as i16 - r as i16).unsigned_abs() <= 1,
                "red mismatch: expected {r}, got {rr}"
            );
            assert!(
                (gg as i16 - g as i16).unsigned_abs() <= 1,
                "green mismatch: expected {g}, got {gg}"
            );
            assert!(
                (bb as i16 - b as i16).unsigned_abs() <= 1,
                "blue mismatch: expected {b}, got {bb}"
            );
            assert!(
                (aa as i16 - a as i16).unsigned_abs() <= 1,
                "alpha mismatch: expected {a}, got {aa}"
            );
        }
    }

    #[test]
    fn test_zero_word_gives_middle_value() {
        // Zero word has all trits = Z, so each 6-trit channel = 0.
        // trit_channel_to_u8(0) = (0 + 364) * 255 / 728 = 127
        let [r, g, b, a] = pixel_to_rgba(Word::ZERO);
        assert_eq!(r, 127);
        assert_eq!(g, 127);
        assert_eq!(b, 127);
        assert_eq!(a, 127);
    }

    #[test]
    fn test_max_word_gives_high_value() {
        // All-P word: every trit is P(+1), so each 6-trit channel = 364.
        // trit_channel_to_u8(364) = (364 + 364) * 255 / 728 = 255
        let [r, g, b, a] = pixel_to_rgba(Word::MAX);
        assert_eq!(r, 255);
        assert_eq!(g, 255);
        assert_eq!(b, 255);
        assert_eq!(a, 255);
    }

    #[test]
    fn test_min_word_gives_low_value() {
        // All-N word: every trit is N(-1), so each 6-trit channel = -364.
        // trit_channel_to_u8(-364) = (-364 + 364) * 255 / 728 = 0
        let [r, g, b, a] = pixel_to_rgba(Word::MIN);
        assert_eq!(r, 0);
        assert_eq!(g, 0);
        assert_eq!(b, 0);
        assert_eq!(a, 0);
    }

    #[test]
    fn test_channel_clamping() {
        // Values outside [-364, +364] should be clamped.
        assert_eq!(trit_channel_to_u8(1000), 255);
        assert_eq!(trit_channel_to_u8(-1000), 0);
    }
}
