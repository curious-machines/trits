use crate::trit::Trit;
use crate::tryte::Tryte;
use std::fmt;

/// A 27-trit balanced ternary word, packed into a u64.
///
/// Each trit is stored as 2 bits: N=0b10, Z=0b00, P=0b01.
/// Trit 0 occupies bits 0..1 (LST), trit 26 occupies bits 52..53 (MST).
/// Total: 54 bits used out of 64.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Word(u64);

/// Number of trits in a Word.
pub const WORD_TRITS: usize = 27;

/// Mask for all 54 bits used (27 trits * 2 bits each).
const WORD_MASK: u64 = (1u64 << (WORD_TRITS * 2)) - 1;

impl Word {
    /// Number of trits in a word.
    pub const TRIT_COUNT: usize = WORD_TRITS;

    /// The zero word.
    pub const ZERO: Word = Word(0);

    /// Maximum positive value (all P trits).
    pub const MAX: Word = Word(0x15555555555555 & WORD_MASK);

    /// Minimum negative value (all N trits).
    pub const MIN: Word = Word(0x2AAAAAAAAAAAAA & WORD_MASK);

    /// Create a word from a raw u64 (only the low 54 bits are used).
    pub const fn from_raw(v: u64) -> Word {
        Word(v & WORD_MASK)
    }

    /// Get the raw u64 representation.
    pub fn raw(self) -> u64 {
        self.0
    }

    /// Create a word from a signed 64-bit integer.
    /// Values outside the 27-trit range are truncated.
    pub fn from_i64(mut val: i64) -> Word {
        let mut raw: u64 = 0;
        for i in 0..WORD_TRITS {
            let (trit_bits, carry) = balanced_digit(val);
            raw |= (trit_bits as u64) << (i * 2);
            val = carry;
        }
        Word(raw & WORD_MASK)
    }

    /// Convert to a signed 64-bit integer.
    pub fn to_i64(self) -> i64 {
        let mut result: i64 = 0;
        let mut power: i64 = 1;
        for i in 0..WORD_TRITS {
            let t = self.get_trit(i);
            result += t.to_i8() as i64 * power;
            power *= 3;
        }
        result
    }

    /// Get the trit at position `pos` (0 = LST, 26 = MST).
    pub fn get_trit(self, pos: usize) -> Trit {
        assert!(pos < WORD_TRITS, "trit position {pos} out of range");
        let bits = ((self.0 >> (pos * 2)) & 0b11) as u8;
        Trit::from_bits(bits)
    }

    /// Set the trit at position `pos` and return a new Word.
    pub fn set_trit(self, pos: usize, trit: Trit) -> Word {
        assert!(pos < WORD_TRITS, "trit position {pos} out of range");
        let shift = pos * 2;
        let mask = !(0b11u64 << shift);
        let bits = (trit.to_bits() as u64) << shift;
        Word((self.0 & mask) | bits)
    }

    /// Extract `count` trits starting at position `start`, returning them as a new Word
    /// with those trits placed at position 0..count-1. Upper trits are zero.
    pub fn extract_trits(self, start: usize, count: usize) -> Word {
        assert!(start + count <= WORD_TRITS, "extract out of range");
        if count == 0 {
            return Word::ZERO;
        }
        let shift = start * 2;
        let mask = if count == WORD_TRITS {
            WORD_MASK
        } else {
            (1u64 << (count * 2)) - 1
        };
        Word((self.0 >> shift) & mask)
    }

    /// Sign-extend a word from `from_width` trits to 27 trits.
    /// The trit at position `from_width - 1` is the sign trit and is replicated
    /// into all higher positions.
    pub fn sign_extend(self, from_width: usize) -> Word {
        assert!(from_width > 0 && from_width <= WORD_TRITS);
        if from_width == WORD_TRITS {
            return self;
        }
        let sign_trit = self.get_trit(from_width - 1);
        let mut w = self;
        for i in from_width..WORD_TRITS {
            w = w.set_trit(i, sign_trit);
        }
        w
    }

    /// Create a word from a slice of Trits (LST first). Pads with Z if fewer than 27.
    pub fn from_trits(trits: &[Trit]) -> Word {
        let mut raw = 0u64;
        let len = trits.len().min(WORD_TRITS);
        for i in 0..len {
            raw |= (trits[i].to_bits() as u64) << (i * 2);
        }
        Word(raw & WORD_MASK)
    }

    /// Convert to array of 27 Trits (index 0 = LST).
    pub fn to_trits(self) -> [Trit; 27] {
        let mut trits = [Trit::Z; 27];
        for i in 0..27 {
            trits[i] = self.get_trit(i);
        }
        trits
    }

    /// Extract a 3-trit group (tryte) at position `pos` (0..8).
    pub fn get_tryte(self, pos: usize) -> Tryte {
        Tryte::from_word(self, pos)
    }

    /// Return a new word with the tryte at `pos` set.
    pub fn set_tryte(self, pos: usize, tryte: Tryte) -> Word {
        assert!(pos < 9, "tryte position must be 0..8");
        let shift = pos * 3 * 2;
        let mask = !(0b111111u64 << shift);
        let bits = (tryte.raw() as u64) << shift;
        Word((self.0 & mask) | bits)
    }
}

/// Compute balanced ternary digit: given a value, return (2-bit trit encoding, carry).
fn balanced_digit(val: i64) -> (u8, i64) {
    let r = ((val % 3) + 3) % 3;
    match r {
        0 => (Trit::Z as u8, val / 3),
        1 => (Trit::P as u8, (val - 1) / 3),
        2 => (Trit::N as u8, (val + 1) / 3),
        _ => unreachable!(),
    }
}

impl fmt::Debug for Word {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Word({})", self.to_i64())
    }
}

impl fmt::Display for Word {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Display MST first
        for i in (0..WORD_TRITS).rev() {
            write!(f, "{}", self.get_trit(i))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero() {
        assert_eq!(Word::ZERO.to_i64(), 0);
        assert_eq!(Word::ZERO.raw(), 0);
    }

    #[test]
    fn test_from_to_i64_roundtrip() {
        for v in -1000..=1000 {
            let w = Word::from_i64(v);
            assert_eq!(w.to_i64(), v, "roundtrip failed for {v}");
        }
    }

    #[test]
    fn test_get_set_trit() {
        let w = Word::ZERO.set_trit(0, Trit::P).set_trit(1, Trit::N);
        assert_eq!(w.get_trit(0), Trit::P);
        assert_eq!(w.get_trit(1), Trit::N);
        assert_eq!(w.get_trit(2), Trit::Z);
        // 1 + (-1)*3 = -2
        assert_eq!(w.to_i64(), -2);
    }

    #[test]
    fn test_extract_trits() {
        let w = Word::from_i64(100);
        let low3 = w.extract_trits(0, 3);
        for i in 0..3 {
            assert_eq!(low3.get_trit(i), w.get_trit(i));
        }
        for i in 3..WORD_TRITS {
            assert_eq!(low3.get_trit(i), Trit::Z);
        }
    }

    #[test]
    fn test_sign_extend() {
        let w = Word::ZERO.set_trit(0, Trit::N);
        let ext = w.sign_extend(3);
        assert_eq!(ext.to_i64(), -1);

        let w = Word::ZERO.set_trit(2, Trit::N);
        let ext = w.sign_extend(3);
        for i in 2..WORD_TRITS {
            assert_eq!(ext.get_trit(i), Trit::N);
        }
    }

    #[test]
    fn test_max_value() {
        let mut w = Word::ZERO;
        for i in 0..WORD_TRITS {
            w = w.set_trit(i, Trit::P);
        }
        let max_val = (3i64.pow(27) - 1) / 2;
        assert_eq!(w.to_i64(), max_val);
        assert_eq!(Word::MAX.to_i64(), max_val);
        for i in 0..WORD_TRITS {
            assert_eq!(Word::MAX.get_trit(i), Trit::P);
        }
    }

    #[test]
    fn test_min_value() {
        let max_val = (3i64.pow(27) - 1) / 2;
        assert_eq!(Word::MIN.to_i64(), -max_val);
        for i in 0..WORD_TRITS {
            assert_eq!(Word::MIN.get_trit(i), Trit::N);
        }
    }

    #[test]
    fn test_from_trits() {
        let trits = [Trit::P, Trit::N, Trit::P]; // 1 - 3 + 9 = 7
        let w = Word::from_trits(&trits);
        assert_eq!(w.to_i64(), 7);

        let w = Word::from_trits(&[]);
        assert_eq!(w.to_i64(), 0);
    }

    #[test]
    fn test_to_trits() {
        let w = Word::from_i64(7);
        let trits = w.to_trits();
        assert_eq!(trits[0], Trit::P);
        assert_eq!(trits[1], Trit::N);
        assert_eq!(trits[2], Trit::P);
        for i in 3..27 {
            assert_eq!(trits[i], Trit::Z);
        }
    }

    #[test]
    fn test_tryte_roundtrip() {
        let w = Word::from_i64(12345);
        for pos in 0..9 {
            let t = w.get_tryte(pos);
            let w2 = Word::ZERO.set_tryte(pos, t);
            assert_eq!(w2.get_tryte(pos), t);
        }
    }

    #[test]
    fn test_default_is_zero() {
        assert_eq!(Word::default(), Word::ZERO);
    }

    #[test]
    fn test_from_raw_masks() {
        let w = Word::from_raw(u64::MAX);
        assert_eq!(w.raw(), WORD_MASK);
    }

    #[test]
    fn test_from_i64_max_min_roundtrip() {
        let max_val = Word::MAX.to_i64();
        let min_val = Word::MIN.to_i64();
        assert_eq!(Word::from_i64(max_val).to_i64(), max_val);
        assert_eq!(Word::from_i64(min_val).to_i64(), min_val);
    }

    #[test]
    fn test_display() {
        let w = Word::from_i64(1);
        let s = format!("{w}");
        assert_eq!(s.len(), 27);
        assert_eq!(s.chars().last().unwrap(), 'P');
        assert!(s[..26].chars().all(|c| c == 'Z'));
    }
}
