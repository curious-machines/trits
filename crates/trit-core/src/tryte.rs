use crate::trit::Trit;
use crate::word::Word;

/// A tryte: 3 balanced ternary trits, stored in the low 6 bits of a u8.
/// Same 2-bit-per-trit encoding as Word: N=0b10, Z=0b00, P=0b01.
/// Bit layout: [trit2_hi, trit2_lo, trit1_hi, trit1_lo, trit0_hi, trit0_lo]
/// Represents values from -13 to +13.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Tryte(u8);

impl Tryte {
    const MASK: u8 = 0b00_111111;

    /// Create a tryte from a raw 6-bit value.
    pub fn from_raw(v: u8) -> Tryte {
        Tryte(v & Self::MASK)
    }

    /// Get the raw 6-bit value.
    pub fn raw(self) -> u8 {
        self.0
    }

    /// Zero tryte.
    pub const ZERO: Tryte = Tryte(0);

    /// Convert to an i8 value (-13..+13).
    pub fn to_i8(self) -> i8 {
        let t0 = Trit::from_bits(self.0 & 0b11);
        let t1 = Trit::from_bits((self.0 >> 2) & 0b11);
        let t2 = Trit::from_bits((self.0 >> 4) & 0b11);
        t0.to_i8() + t1.to_i8() * 3 + t2.to_i8() * 9
    }

    /// Create from an i8 value. Values outside -13..+13 are truncated to 3 trits.
    pub fn from_i8(mut val: i8) -> Tryte {
        let mut raw: u8 = 0;
        for i in 0..3 {
            let (trit, carry) = balanced_digit(val as i16);
            raw |= (trit as u8) << (i * 2);
            val = carry as i8;
        }
        Tryte(raw & Self::MASK)
    }

    /// Convert to array of 3 Trits, index 0 = least significant.
    pub fn to_trits(self) -> [Trit; 3] {
        [
            Trit::from_bits(self.0 & 0b11),
            Trit::from_bits((self.0 >> 2) & 0b11),
            Trit::from_bits((self.0 >> 4) & 0b11),
        ]
    }

    /// Create from array of 3 Trits, index 0 = least significant.
    pub fn from_trits(trits: [Trit; 3]) -> Tryte {
        let raw = trits[0].to_bits() | (trits[1].to_bits() << 2) | (trits[2].to_bits() << 4);
        Tryte(raw)
    }

    /// Extract a tryte from a Word at the given tryte position (0..8).
    /// Tryte 0 = trits 0..2, tryte 1 = trits 3..5, etc.
    pub fn from_word(w: Word, pos: usize) -> Tryte {
        assert!(pos < 9, "tryte position must be 0..8");
        let trit_start = pos * 3;
        let bits = (w.raw() >> (trit_start * 2)) as u8 & Self::MASK;
        Tryte(bits)
    }
}

/// Compute balanced ternary digit: given a value, return (trit_encoding, carry).
fn balanced_digit(val: i16) -> (u8, i16) {
    // Normalize to 0..2 range
    let r = ((val % 3) + 3) % 3;
    match r {
        0 => (Trit::Z as u8, val / 3),
        1 => (Trit::P as u8, (val - 1) / 3),
        2 => (Trit::N as u8, (val + 1) / 3),
        _ => unreachable!(),
    }
}

impl std::fmt::Display for Tryte {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let trits = self.to_trits();
        // Display MST first
        write!(f, "{}{}{}", trits[2], trits[1], trits[0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero() {
        let t = Tryte::ZERO;
        assert_eq!(t.to_i8(), 0);
    }

    #[test]
    fn test_from_to_i8_roundtrip() {
        for v in -13i8..=13 {
            let t = Tryte::from_i8(v);
            assert_eq!(t.to_i8(), v, "roundtrip failed for {v}");
        }
    }

    #[test]
    fn test_from_to_trits_roundtrip() {
        for v in -13i8..=13 {
            let t = Tryte::from_i8(v);
            let trits = t.to_trits();
            let t2 = Tryte::from_trits(trits);
            assert_eq!(t, t2);
        }
    }

    #[test]
    fn test_max_min_values() {
        // Max: PPP = 9 + 3 + 1 = 13
        let max = Tryte::from_trits([Trit::P, Trit::P, Trit::P]);
        assert_eq!(max.to_i8(), 13);

        // Min: NNN = -9 - 3 - 1 = -13
        let min = Tryte::from_trits([Trit::N, Trit::N, Trit::N]);
        assert_eq!(min.to_i8(), -13);
    }

    #[test]
    fn test_from_word() {
        // Build a word with known trytes
        let w = Word::from_i64(100);
        let tryte0 = Tryte::from_word(w, 0);
        let tryte1 = Tryte::from_word(w, 1);
        // Reconstruct the low 9 trits from two trytes
        let low_val = tryte0.to_i8() as i64 + tryte1.to_i8() as i64 * 27;
        // 100 in balanced ternary: check the low portion
        // 100 = 1*81 + 1*27 - 1*9 + 1*3 - 1*1 => various decomposition
        // Just verify via word conversion roundtrip
        let w2 = Word::from_i64(low_val);
        // The low 6 trits of w and w2 should match
        for i in 0..6 {
            assert_eq!(w.get_trit(i), w2.get_trit(i));
        }
    }

    #[test]
    fn test_display() {
        let t = Tryte::from_i8(1); // trit0=P, trit1=Z, trit2=Z -> "ZZP"
        assert_eq!(format!("{t}"), "ZZP");

        let t = Tryte::from_i8(-1); // trit0=N, trit1=Z, trit2=Z -> "ZZN"
        assert_eq!(format!("{t}"), "ZZN");
    }
}
