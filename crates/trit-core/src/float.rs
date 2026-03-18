use crate::trit::Trit;
use crate::word::Word;

/// Balanced ternary floating point number.
///
/// Layout within a 27-trit word:
/// - Trits 0..20 (21 trits): mantissa
/// - Trits 21..26 (6 trits): exponent
///
/// Value = mantissa * 3^exponent
///
/// Normalized: the most significant trit of the mantissa (trit 20) is non-zero
/// (P or N) for normal numbers. This maximizes precision.
///
/// Special values:
/// - Zero: all trits Z
/// - Positive infinity: max exponent (364), mantissa all P
/// - Negative infinity: max exponent (364), mantissa all N
/// - NaN: max exponent (364), mantissa anything else
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TritFloat {
    word: Word,
}

/// Maximum value of a 21-trit balanced ternary integer: (3^21 - 1) / 2
const MANTISSA_MAX: i64 = 5_230_176_601;

/// Maximum value of a 6-trit balanced ternary integer: (3^6 - 1) / 2
const EXPONENT_MAX: i64 = 364;

/// Minimum exponent value
const EXPONENT_MIN: i64 = -364;

/// Power of 3 lookup table for exponents up to 42 (needed for multiply)
fn pow3(n: u32) -> i128 {
    let mut r: i128 = 1;
    for _ in 0..n {
        r *= 3;
    }
    r
}

/// Find the position of the most significant non-zero trit in balanced ternary
/// representation (0-based), or None if zero.
fn find_mst(val: i64) -> Option<usize> {
    if val == 0 {
        return None;
    }
    let mut pos = 0;
    let mut v = val as i128;
    for i in 0..42 {
        let r = ((v % 3) + 3) % 3;
        match r {
            0 => { v /= 3; }
            1 => { v = (v - 1) / 3; pos = i; }
            2 => { v = (v + 1) / 3; pos = i; }
            _ => unreachable!(),
        }
    }
    Some(pos)
}


impl TritFloat {
    /// Mantissa width in trits.
    pub const MANTISSA_WIDTH: usize = 21;
    /// Exponent width in trits.
    pub const EXPONENT_WIDTH: usize = 6;

    /// The zero value.
    pub const ZERO: TritFloat = TritFloat { word: Word::ZERO };

    /// Positive infinity: max exponent (all P), mantissa all P.
    pub const POSITIVE_INF: TritFloat = TritFloat {
        word: Word::MAX, // all 27 trits P => exp all P, mantissa all P
    };

    /// Negative infinity: max exponent (all P), mantissa all N.
    // Constructed: trits 0..20 = N, trits 21..26 = P
    // We'll compute this at runtime via a function since const Word construction is limited.
    // Actually, let's build it from raw bits.
    // N = 0b10, P = 0b01
    // Mantissa (trits 0..20): 21 N trits = 21 * 0b10 in positions 0..41 (bits)
    // Exponent (trits 21..26): 6 P trits = 6 * 0b01 in positions 42..53 (bits)
    // Mantissa bits: 0b10 repeated 21 times = 0xAAAAAAAAAAAA (truncated to 42 bits)
    //   = 0x2AAAAAAAAAA (21 trits * 2 bits = 42 bits, each 0b10)
    //   21 pairs of 10: 101010101010101010101010101010101010101010 (42 bits)
    //   = 0x2AAAAAAAAAA
    // Exponent bits: 0b01 repeated 6 times at bit position 42
    //   = 0b010101010101 << 42 = 0x555 << 42
    pub const NEGATIVE_INF: TritFloat = TritFloat {
        word: Word::from_raw(0x2AAAAAAAAAA | (0x555u64 << 42)),
    };

    /// NaN: max exponent (all P), mantissa = single P at trit 0, rest Z.
    pub const NAN: TritFloat = TritFloat {
        word: Word::from_raw(0x01 | (0x555u64 << 42)),
    };

    /// Create from a raw word.
    pub fn from_word(w: Word) -> TritFloat {
        TritFloat { word: w }
    }

    /// Get the underlying word.
    pub fn to_word(&self) -> Word {
        self.word
    }

    /// Check if the value is zero (all trits are Z).
    pub fn is_zero(&self) -> bool {
        self.word == Word::ZERO
    }

    /// Extract the 6-trit exponent field (trits 21..26), returned as a word
    /// with those trits shifted to position 0.
    pub fn exponent(&self) -> Word {
        self.word.extract_trits(Self::MANTISSA_WIDTH, Self::EXPONENT_WIDTH)
    }

    /// Extract the 21-trit mantissa field (trits 0..20), returned as a word
    /// with those trits at position 0.
    pub fn mantissa(&self) -> Word {
        self.word.extract_trits(0, Self::MANTISSA_WIDTH)
    }

    /// Exponent as a signed integer.
    pub fn exponent_value(&self) -> i64 {
        // In balanced ternary, extract_trits already yields a correctly-signed
        // value because zero-padding the upper trits does not change the numeric
        // value.  sign_extend would corrupt it when the MST is non-zero.
        self.exponent().to_i64()
    }

    /// Mantissa as a signed integer.
    pub fn mantissa_value(&self) -> i64 {
        self.mantissa().to_i64()
    }

    /// Check if this is NaN.
    pub fn is_nan(&self) -> bool {
        let exp = self.exponent_value();
        if exp != EXPONENT_MAX {
            return false;
        }
        let m = self.mantissa_value();
        // NaN: max exponent, mantissa is not all-P, not all-N, not all-Z
        m != MANTISSA_MAX && m != -MANTISSA_MAX && m != 0
    }

    /// Check if this is infinite (positive or negative).
    pub fn is_infinite(&self) -> bool {
        self.is_positive_inf() || self.is_negative_inf()
    }

    /// Check if this is positive infinity.
    pub fn is_positive_inf(&self) -> bool {
        self.exponent_value() == EXPONENT_MAX && self.mantissa_value() == MANTISSA_MAX
    }

    /// Check if this is negative infinity.
    pub fn is_negative_inf(&self) -> bool {
        self.exponent_value() == EXPONENT_MAX && self.mantissa_value() == -MANTISSA_MAX
    }

    /// Check if this is a normal number (not zero, not inf, not nan).
    pub fn is_normal(&self) -> bool {
        !self.is_zero() && !self.is_infinite() && !self.is_nan()
    }

    /// Sign of the float: N if negative, Z if zero, P if positive.
    pub fn sign(&self) -> Trit {
        if self.is_nan() {
            return Trit::Z;
        }
        if self.is_zero() {
            return Trit::Z;
        }
        let m = self.mantissa_value();
        if m > 0 {
            Trit::P
        } else if m < 0 {
            Trit::N
        } else {
            Trit::Z
        }
    }

    /// Build a TritFloat from exponent and mantissa integer values, then normalize.
    pub fn new(exponent: i64, mantissa: i64) -> TritFloat {
        if mantissa == 0 {
            return TritFloat::ZERO;
        }
        Self::normalize(exponent, mantissa as i128)
    }

    /// Convert an integer to a TritFloat (mantissa = val, exponent = 0, then normalize).
    pub fn from_i64(val: i64) -> TritFloat {
        if val == 0 {
            return TritFloat::ZERO;
        }
        Self::normalize(0, val as i128)
    }

    /// Approximate conversion from f64.
    pub fn from_f64(val: f64) -> TritFloat {
        if val.is_nan() {
            return TritFloat::NAN;
        }
        if val.is_infinite() {
            return if val > 0.0 {
                TritFloat::POSITIVE_INF
            } else {
                TritFloat::NEGATIVE_INF
            };
        }
        if val == 0.0 {
            return TritFloat::ZERO;
        }

        // Find the right exponent so that mantissa fits in 21 trits
        // We want: val = mantissa * 3^exponent, with |mantissa| <= MANTISSA_MAX
        let mut exponent: i64 = 0;
        let mut v = val.abs();

        // Scale down if too large
        while v > MANTISSA_MAX as f64 && exponent < EXPONENT_MAX {
            v /= 3.0;
            exponent += 1;
        }
        // Scale up if too small (to maximize precision)
        while v < (MANTISSA_MAX as f64 / 3.0) && exponent > EXPONENT_MIN {
            v *= 3.0;
            exponent -= 1;
        }

        let mantissa = if val < 0.0 {
            -(v.round() as i64)
        } else {
            v.round() as i64
        };

        Self::normalize(exponent, mantissa as i128)
    }

    /// Convert to i64, truncating toward zero.
    pub fn to_i64(&self) -> i64 {
        if self.is_zero() {
            return 0;
        }
        if self.is_nan() || self.is_infinite() {
            return 0; // undefined for special values
        }
        let exp = self.exponent_value();
        let mant = self.mantissa_value();

        if exp >= 0 {
            // Multiply mantissa by 3^exp
            let mut result = mant as i128;
            for _ in 0..exp {
                result *= 3;
                // Overflow check
                if result > i64::MAX as i128 || result < i64::MIN as i128 {
                    return if mant > 0 { i64::MAX } else { i64::MIN };
                }
            }
            result as i64
        } else {
            // Divide mantissa by 3^(-exp), truncating toward zero
            let mut result = mant;
            for _ in 0..(-exp) {
                result /= 3;
            }
            result
        }
    }

    /// Approximate conversion to f64.
    pub fn to_f64(&self) -> f64 {
        if self.is_zero() {
            return 0.0;
        }
        if self.is_nan() {
            return f64::NAN;
        }
        if self.is_positive_inf() {
            return f64::INFINITY;
        }
        if self.is_negative_inf() {
            return f64::NEG_INFINITY;
        }

        let exp = self.exponent_value();
        let mant = self.mantissa_value() as f64;
        mant * 3.0f64.powi(exp as i32)
    }

    /// Core normalization routine.
    /// Takes an exponent and mantissa, normalizes so the MST of mantissa is
    /// at position 20, and packs into a TritFloat.
    fn normalize(exponent: i64, mantissa: i128) -> TritFloat {
        if mantissa == 0 {
            return TritFloat::ZERO;
        }

        let mut exp = exponent;
        let mut mant = mantissa;

        // First, if mantissa is too large for 21 trits, shift right (divide by 3)
        while mant > MANTISSA_MAX as i128 || mant < -(MANTISSA_MAX as i128) {
            // Round: balanced ternary "shift right" is divide by 3 with rounding
            mant = div3_round(mant);
            exp += 1;
        }

        // If exponent overflow, return infinity
        if exp > EXPONENT_MAX {
            return if mant > 0 {
                TritFloat::POSITIVE_INF
            } else {
                TritFloat::NEGATIVE_INF
            };
        }

        // Now shift mantissa left to normalize (MST at position 20)
        // Find the MST position
        if let Some(mst) = find_mst(mant as i64) {
            let target = 20; // position 20 is MST of 21-trit mantissa
            if mst < target {
                let shift = target - mst;
                // Check if we can shift (exponent must not underflow)
                let new_exp = exp - shift as i64;
                if new_exp >= EXPONENT_MIN {
                    // Shift left by multiplying by 3^shift
                    for _ in 0..shift {
                        mant *= 3;
                    }
                    exp = new_exp;
                } else {
                    // Can only partially shift
                    let max_shift = (exp - EXPONENT_MIN) as usize;
                    for _ in 0..max_shift {
                        mant *= 3;
                    }
                    exp = EXPONENT_MIN;
                }
            }
        }

        // Final check: if mantissa became zero somehow
        if mant == 0 {
            return TritFloat::ZERO;
        }

        // If exponent underflow after all adjustments, denormalize
        if exp < EXPONENT_MIN {
            while exp < EXPONENT_MIN && mant != 0 {
                mant = div3_round(mant);
                exp += 1;
            }
            if mant == 0 {
                return TritFloat::ZERO;
            }
        }

        // Pack into word
        Self::pack(exp, mant as i64)
    }

    /// Pack exponent and mantissa into a TritFloat word.
    fn pack(exponent: i64, mantissa: i64) -> TritFloat {
        // Build mantissa word (21 trits)
        let mant_word = Word::from_i64(mantissa);
        // Build exponent word (6 trits)
        let exp_word = Word::from_i64(exponent);

        // Combine: mantissa at trits 0..20, exponent at trits 21..26
        let mut w = Word::ZERO;
        for i in 0..21 {
            w = w.set_trit(i, mant_word.get_trit(i));
        }
        for i in 0..6 {
            w = w.set_trit(21 + i, exp_word.get_trit(i));
        }
        TritFloat { word: w }
    }
}

/// Divide by 3 with balanced ternary rounding (round to nearest).
fn div3_round(val: i128) -> i128 {
    if val >= 0 {
        (val + 1) / 3
    } else {
        (val - 1) / 3
    }
}

/// Negate a TritFloat.
pub fn fneg(a: TritFloat) -> TritFloat {
    if a.is_zero() {
        return TritFloat::ZERO;
    }
    if a.is_nan() {
        return TritFloat::NAN;
    }
    if a.is_positive_inf() {
        return TritFloat::NEGATIVE_INF;
    }
    if a.is_negative_inf() {
        return TritFloat::POSITIVE_INF;
    }
    // Negate mantissa, keep exponent
    let exp = a.exponent_value();
    let mant = -a.mantissa_value();
    TritFloat::pack(exp, mant)
}

/// Add two TritFloats.
pub fn fadd(a: TritFloat, b: TritFloat) -> TritFloat {
    // Handle NaN
    if a.is_nan() || b.is_nan() {
        return TritFloat::NAN;
    }

    // Handle infinity
    if a.is_infinite() && b.is_infinite() {
        if a.is_positive_inf() && b.is_positive_inf() {
            return TritFloat::POSITIVE_INF;
        }
        if a.is_negative_inf() && b.is_negative_inf() {
            return TritFloat::NEGATIVE_INF;
        }
        // inf + (-inf) = NaN
        return TritFloat::NAN;
    }
    if a.is_infinite() {
        return a;
    }
    if b.is_infinite() {
        return b;
    }

    // Handle zero
    if a.is_zero() {
        return b;
    }
    if b.is_zero() {
        return a;
    }

    let exp_a = a.exponent_value();
    let exp_b = b.exponent_value();
    let mant_a = a.mantissa_value() as i128;
    let mant_b = b.mantissa_value() as i128;

    // Align exponents: shift the smaller one right
    let (aligned_a, aligned_b, result_exp) = if exp_a >= exp_b {
        let diff = (exp_a - exp_b) as u32;
        if diff > 40 {
            // b is negligible
            return a;
        }
        // Shift a left by diff to align, or shift b right
        // Better: shift a up by diff, keep b, use exp_b as base
        // Actually: scale a's mantissa up by 3^diff
        let scaled_a = mant_a * pow3(diff);
        (scaled_a, mant_b, exp_b)
    } else {
        let diff = (exp_b - exp_a) as u32;
        if diff > 40 {
            return b;
        }
        let scaled_b = mant_b * pow3(diff);
        (mant_a, scaled_b, exp_a)
    };

    let sum = aligned_a + aligned_b;
    if sum == 0 {
        return TritFloat::ZERO;
    }

    TritFloat::normalize(result_exp, sum)
}

/// Subtract two TritFloats.
pub fn fsub(a: TritFloat, b: TritFloat) -> TritFloat {
    fadd(a, fneg(b))
}

/// Multiply two TritFloats.
pub fn fmul(a: TritFloat, b: TritFloat) -> TritFloat {
    // Handle NaN
    if a.is_nan() || b.is_nan() {
        return TritFloat::NAN;
    }

    // Handle infinity * zero = NaN
    if (a.is_infinite() && b.is_zero()) || (b.is_infinite() && a.is_zero()) {
        return TritFloat::NAN;
    }

    // Handle infinity
    if a.is_infinite() || b.is_infinite() {
        let sign_a = if a.is_positive_inf() || (!a.is_infinite() && a.mantissa_value() > 0) {
            1
        } else {
            -1
        };
        let sign_b = if b.is_positive_inf() || (!b.is_infinite() && b.mantissa_value() > 0) {
            1
        } else {
            -1
        };
        return if sign_a * sign_b > 0 {
            TritFloat::POSITIVE_INF
        } else {
            TritFloat::NEGATIVE_INF
        };
    }

    // Handle zero
    if a.is_zero() || b.is_zero() {
        return TritFloat::ZERO;
    }

    let exp_a = a.exponent_value();
    let exp_b = b.exponent_value();
    let mant_a = a.mantissa_value() as i128;
    let mant_b = b.mantissa_value() as i128;

    let product = mant_a * mant_b;
    let result_exp = exp_a + exp_b;

    TritFloat::normalize(result_exp, product)
}

/// Divide two TritFloats.
pub fn fdiv(a: TritFloat, b: TritFloat) -> TritFloat {
    // Handle NaN
    if a.is_nan() || b.is_nan() {
        return TritFloat::NAN;
    }

    // 0/0 = NaN, inf/inf = NaN
    if (a.is_zero() && b.is_zero()) || (a.is_infinite() && b.is_infinite()) {
        return TritFloat::NAN;
    }

    // x/0 = inf (with appropriate sign)
    if b.is_zero() {
        let sign = a.sign();
        return match sign {
            Trit::P => TritFloat::POSITIVE_INF,
            Trit::N => TritFloat::NEGATIVE_INF,
            Trit::Z => TritFloat::NAN,
        };
    }

    // 0/x = 0
    if a.is_zero() {
        return TritFloat::ZERO;
    }

    // inf/x = inf
    if a.is_infinite() {
        let sign_b = b.sign();
        if sign_b == Trit::P {
            return a;
        } else {
            return fneg(a);
        }
    }

    // x/inf = 0
    if b.is_infinite() {
        return TritFloat::ZERO;
    }

    let exp_a = a.exponent_value();
    let exp_b = b.exponent_value();
    let mant_a = a.mantissa_value() as i128;
    let mant_b = b.mantissa_value() as i128;

    // Scale dividend up by 3^21 for precision, then divide
    let scaled = mant_a * pow3(21);
    let quotient = scaled / mant_b;
    let result_exp = exp_a - exp_b - 21;

    TritFloat::normalize(result_exp, quotient)
}

/// Compare two TritFloats: N if a < b, Z if a == b, P if a > b.
/// NaN comparisons return Z (unordered).
pub fn fcmp(a: TritFloat, b: TritFloat) -> Trit {
    if a.is_nan() || b.is_nan() {
        return Trit::Z;
    }

    // Handle infinities
    if a.is_positive_inf() && b.is_positive_inf() {
        return Trit::Z;
    }
    if a.is_negative_inf() && b.is_negative_inf() {
        return Trit::Z;
    }
    if a.is_positive_inf() {
        return Trit::P;
    }
    if a.is_negative_inf() {
        return Trit::N;
    }
    if b.is_positive_inf() {
        return Trit::N;
    }
    if b.is_negative_inf() {
        return Trit::P;
    }

    // Convert both to f64 for comparison (simple and correct for our range)
    // Actually, let's be more precise: compute a - b and check sign
    let diff = fsub(a, b);
    if diff.is_zero() {
        Trit::Z
    } else {
        diff.sign()
    }
}

/// Square root of a TritFloat.
/// Uses f64 as intermediate for the initial implementation.
pub fn fsqrt(a: TritFloat) -> TritFloat {
    if a.is_nan() {
        return TritFloat::NAN;
    }
    if a.is_zero() {
        return TritFloat::ZERO;
    }
    // Negative -> NaN
    if a.sign() == Trit::N {
        return TritFloat::NAN;
    }
    if a.is_positive_inf() {
        return TritFloat::POSITIVE_INF;
    }

    // Use f64 intermediate for initial estimate, then refine with Newton's method
    let val = a.to_f64();
    let est = val.sqrt();
    let mut result = TritFloat::from_f64(est);

    // Newton's method refinement: x_{n+1} = (x_n + a/x_n) / 2
    // We'll do a few iterations for better precision
    // Division by 2 in balanced ternary: multiply by inverse of 2
    // Since we don't have exact /2, we use: (x + a/x) / 2
    // Approximate /2 as multiply by 0.5 via f64, or we can do:
    // new_x = fdiv(fadd(x, fdiv(a, x)), from_i64(2))
    for _ in 0..4 {
        if result.is_zero() || result.is_nan() {
            break;
        }
        let div_result = fdiv(a, result);
        if div_result.is_nan() {
            break;
        }
        let sum = fadd(result, div_result);
        result = fdiv(sum, TritFloat::from_i64(2));
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---- Construction tests ----

    #[test]
    fn test_zero() {
        let f = TritFloat::from_word(Word::ZERO);
        assert!(f.is_zero());
        assert_eq!(f.to_word(), Word::ZERO);
        assert_eq!(f.exponent(), Word::ZERO);
        assert_eq!(f.mantissa(), Word::ZERO);
    }

    #[test]
    fn test_roundtrip() {
        let w = Word::from_i64(12345);
        let f = TritFloat::from_word(w);
        assert_eq!(f.to_word(), w);
    }

    #[test]
    fn test_exponent_mantissa_partition() {
        let w = Word::from_i64(100);
        let f = TritFloat::from_word(w);
        let m = f.mantissa();
        let e = f.exponent();

        for i in 0..21 {
            assert_eq!(m.get_trit(i), w.get_trit(i));
        }
        for i in 0..6 {
            assert_eq!(e.get_trit(i), w.get_trit(i + 21));
        }
    }

    // ---- from_i64 / to_i64 roundtrip tests ----

    #[test]
    fn test_from_i64_zero() {
        let f = TritFloat::from_i64(0);
        assert!(f.is_zero());
        assert_eq!(f.to_i64(), 0);
    }

    #[test]
    fn test_from_i64_one() {
        let f = TritFloat::from_i64(1);
        assert_eq!(f.to_i64(), 1);
        assert!(!f.is_zero());
        assert!(f.is_normal());
    }

    #[test]
    fn test_from_i64_negative_one() {
        let f = TritFloat::from_i64(-1);
        assert_eq!(f.to_i64(), -1);
    }

    #[test]
    fn test_from_i64_various() {
        for v in &[0i64, 1, -1, 3, -3, 9, -9, 27, 100, -100, 1000, -1000, 12345, -12345] {
            let f = TritFloat::from_i64(*v);
            assert_eq!(f.to_i64(), *v, "roundtrip failed for {v}");
        }
    }

    #[test]
    fn test_from_i64_large() {
        let v = 1_000_000i64;
        let f = TritFloat::from_i64(v);
        assert_eq!(f.to_i64(), v);
    }

    #[test]
    fn test_from_i64_powers_of_3() {
        let mut p: i64 = 1;
        for _ in 0..20 {
            let f = TritFloat::from_i64(p);
            assert_eq!(f.to_i64(), p, "failed for power of 3: {p}");
            p *= 3;
        }
    }

    // ---- Special value tests ----

    #[test]
    fn test_special_zero() {
        assert!(TritFloat::ZERO.is_zero());
        assert!(!TritFloat::ZERO.is_nan());
        assert!(!TritFloat::ZERO.is_infinite());
        assert!(!TritFloat::ZERO.is_normal());
    }

    #[test]
    fn test_special_positive_inf() {
        assert!(TritFloat::POSITIVE_INF.is_positive_inf());
        assert!(TritFloat::POSITIVE_INF.is_infinite());
        assert!(!TritFloat::POSITIVE_INF.is_nan());
        assert!(!TritFloat::POSITIVE_INF.is_zero());
        assert!(!TritFloat::POSITIVE_INF.is_normal());
    }

    #[test]
    fn test_special_negative_inf() {
        assert!(TritFloat::NEGATIVE_INF.is_negative_inf());
        assert!(TritFloat::NEGATIVE_INF.is_infinite());
        assert!(!TritFloat::NEGATIVE_INF.is_nan());
        assert!(!TritFloat::NEGATIVE_INF.is_zero());
    }

    #[test]
    fn test_special_nan() {
        assert!(TritFloat::NAN.is_nan());
        assert!(!TritFloat::NAN.is_infinite());
        assert!(!TritFloat::NAN.is_zero());
        assert!(!TritFloat::NAN.is_normal());
    }

    #[test]
    fn test_sign() {
        assert_eq!(TritFloat::ZERO.sign(), Trit::Z);
        assert_eq!(TritFloat::from_i64(5).sign(), Trit::P);
        assert_eq!(TritFloat::from_i64(-5).sign(), Trit::N);
        assert_eq!(TritFloat::POSITIVE_INF.sign(), Trit::P);
        assert_eq!(TritFloat::NEGATIVE_INF.sign(), Trit::N);
    }

    // ---- Addition tests ----

    #[test]
    fn test_add_simple() {
        let a = TritFloat::from_i64(1);
        let b = TritFloat::from_i64(2);
        let r = fadd(a, b);
        assert_eq!(r.to_i64(), 3);
    }

    #[test]
    fn test_add_different_magnitudes() {
        let a = TritFloat::from_i64(100);
        let b = TritFloat::from_i64(1);
        let r = fadd(a, b);
        assert_eq!(r.to_i64(), 101);
    }

    #[test]
    fn test_add_cancellation() {
        let a = TritFloat::from_i64(5);
        let b = TritFloat::from_i64(-5);
        let r = fadd(a, b);
        assert!(r.is_zero(), "5 + (-5) should be zero, got {}", r.to_i64());
    }

    #[test]
    fn test_add_with_zero() {
        let a = TritFloat::from_i64(42);
        assert_eq!(fadd(a, TritFloat::ZERO).to_i64(), 42);
        assert_eq!(fadd(TritFloat::ZERO, a).to_i64(), 42);
    }

    #[test]
    fn test_add_inf_finite() {
        let inf = TritFloat::POSITIVE_INF;
        let fin = TritFloat::from_i64(42);
        assert!(fadd(inf, fin).is_positive_inf());
        assert!(fadd(fin, inf).is_positive_inf());
    }

    #[test]
    fn test_add_inf_neginf() {
        assert!(fadd(TritFloat::POSITIVE_INF, TritFloat::NEGATIVE_INF).is_nan());
    }

    #[test]
    fn test_add_nan() {
        let nan = TritFloat::NAN;
        let fin = TritFloat::from_i64(1);
        assert!(fadd(nan, fin).is_nan());
        assert!(fadd(fin, nan).is_nan());
    }

    #[test]
    fn test_add_negative() {
        let a = TritFloat::from_i64(-100);
        let b = TritFloat::from_i64(-200);
        assert_eq!(fadd(a, b).to_i64(), -300);
    }

    // ---- Subtraction tests ----

    #[test]
    fn test_sub_simple() {
        let a = TritFloat::from_i64(5);
        let b = TritFloat::from_i64(3);
        assert_eq!(fsub(a, b).to_i64(), 2);
    }

    #[test]
    fn test_sub_negative_result() {
        let a = TritFloat::from_i64(3);
        let b = TritFloat::from_i64(5);
        assert_eq!(fsub(a, b).to_i64(), -2);
    }

    #[test]
    fn test_sub_self() {
        let a = TritFloat::from_i64(42);
        assert!(fsub(a, a).is_zero());
    }

    // ---- Multiplication tests ----

    #[test]
    fn test_mul_simple() {
        let a = TritFloat::from_i64(3);
        let b = TritFloat::from_i64(7);
        assert_eq!(fmul(a, b).to_i64(), 21);
    }

    #[test]
    fn test_mul_by_zero() {
        let a = TritFloat::from_i64(42);
        assert!(fmul(a, TritFloat::ZERO).is_zero());
        assert!(fmul(TritFloat::ZERO, a).is_zero());
    }

    #[test]
    fn test_mul_by_one() {
        let a = TritFloat::from_i64(42);
        let one = TritFloat::from_i64(1);
        assert_eq!(fmul(a, one).to_i64(), 42);
    }

    #[test]
    fn test_mul_negative() {
        let a = TritFloat::from_i64(-5);
        let b = TritFloat::from_i64(6);
        assert_eq!(fmul(a, b).to_i64(), -30);
    }

    #[test]
    fn test_mul_both_negative() {
        let a = TritFloat::from_i64(-5);
        let b = TritFloat::from_i64(-6);
        assert_eq!(fmul(a, b).to_i64(), 30);
    }

    #[test]
    fn test_mul_large() {
        let a = TritFloat::from_i64(1000);
        let b = TritFloat::from_i64(1000);
        assert_eq!(fmul(a, b).to_i64(), 1_000_000);
    }

    #[test]
    fn test_mul_inf_zero_is_nan() {
        assert!(fmul(TritFloat::POSITIVE_INF, TritFloat::ZERO).is_nan());
    }

    #[test]
    fn test_mul_inf_finite() {
        let inf = TritFloat::POSITIVE_INF;
        let fin = TritFloat::from_i64(5);
        assert!(fmul(inf, fin).is_positive_inf());
        assert!(fmul(inf, TritFloat::from_i64(-5)).is_negative_inf());
    }

    // ---- Division tests ----

    #[test]
    fn test_div_exact() {
        let a = TritFloat::from_i64(10);
        let b = TritFloat::from_i64(2);
        assert_eq!(fdiv(a, b).to_i64(), 5);
    }

    #[test]
    fn test_div_exact_larger() {
        let a = TritFloat::from_i64(21);
        let b = TritFloat::from_i64(7);
        assert_eq!(fdiv(a, b).to_i64(), 3);
    }

    #[test]
    fn test_div_by_zero() {
        let a = TritFloat::from_i64(5);
        assert!(fdiv(a, TritFloat::ZERO).is_positive_inf());
        let b = TritFloat::from_i64(-5);
        assert!(fdiv(b, TritFloat::ZERO).is_negative_inf());
    }

    #[test]
    fn test_div_zero_by_zero() {
        assert!(fdiv(TritFloat::ZERO, TritFloat::ZERO).is_nan());
    }

    #[test]
    fn test_div_by_one() {
        let a = TritFloat::from_i64(42);
        assert_eq!(fdiv(a, TritFloat::from_i64(1)).to_i64(), 42);
    }

    #[test]
    fn test_div_self() {
        let a = TritFloat::from_i64(42);
        assert_eq!(fdiv(a, a).to_i64(), 1);
    }

    // ---- Negation tests ----

    #[test]
    fn test_neg_positive() {
        let a = TritFloat::from_i64(5);
        assert_eq!(fneg(a).to_i64(), -5);
    }

    #[test]
    fn test_neg_negative() {
        let a = TritFloat::from_i64(-5);
        assert_eq!(fneg(a).to_i64(), 5);
    }

    #[test]
    fn test_neg_zero() {
        assert!(fneg(TritFloat::ZERO).is_zero());
    }

    #[test]
    fn test_neg_double() {
        let a = TritFloat::from_i64(42);
        assert_eq!(fneg(fneg(a)).to_i64(), 42);
    }

    #[test]
    fn test_neg_inf() {
        assert!(fneg(TritFloat::POSITIVE_INF).is_negative_inf());
        assert!(fneg(TritFloat::NEGATIVE_INF).is_positive_inf());
    }

    #[test]
    fn test_neg_nan() {
        assert!(fneg(TritFloat::NAN).is_nan());
    }

    // ---- Comparison tests ----

    #[test]
    fn test_cmp_equal() {
        let a = TritFloat::from_i64(5);
        let b = TritFloat::from_i64(5);
        assert_eq!(fcmp(a, b), Trit::Z);
    }

    #[test]
    fn test_cmp_less() {
        let a = TritFloat::from_i64(3);
        let b = TritFloat::from_i64(5);
        assert_eq!(fcmp(a, b), Trit::N);
    }

    #[test]
    fn test_cmp_greater() {
        let a = TritFloat::from_i64(7);
        let b = TritFloat::from_i64(3);
        assert_eq!(fcmp(a, b), Trit::P);
    }

    #[test]
    fn test_cmp_negative() {
        let a = TritFloat::from_i64(-10);
        let b = TritFloat::from_i64(-5);
        assert_eq!(fcmp(a, b), Trit::N);
    }

    #[test]
    fn test_cmp_nan() {
        // NaN comparisons return Z (unordered)
        assert_eq!(fcmp(TritFloat::NAN, TritFloat::from_i64(1)), Trit::Z);
        assert_eq!(fcmp(TritFloat::from_i64(1), TritFloat::NAN), Trit::Z);
    }

    #[test]
    fn test_cmp_inf() {
        let fin = TritFloat::from_i64(1000);
        assert_eq!(fcmp(TritFloat::POSITIVE_INF, fin), Trit::P);
        assert_eq!(fcmp(fin, TritFloat::POSITIVE_INF), Trit::N);
        assert_eq!(fcmp(TritFloat::NEGATIVE_INF, fin), Trit::N);
        assert_eq!(fcmp(TritFloat::POSITIVE_INF, TritFloat::POSITIVE_INF), Trit::Z);
    }

    // ---- Sqrt tests ----

    #[test]
    fn test_sqrt_perfect_square() {
        let a = TritFloat::from_i64(9);
        let r = fsqrt(a);
        assert_eq!(r.to_i64(), 3, "sqrt(9) should be 3, got {}", r.to_i64());
    }

    #[test]
    fn test_sqrt_100() {
        let a = TritFloat::from_i64(100);
        let r = fsqrt(a);
        assert_eq!(r.to_i64(), 10, "sqrt(100) should be 10, got {}", r.to_i64());
    }

    #[test]
    fn test_sqrt_one() {
        let a = TritFloat::from_i64(1);
        assert_eq!(fsqrt(a).to_i64(), 1);
    }

    #[test]
    fn test_sqrt_zero() {
        assert!(fsqrt(TritFloat::ZERO).is_zero());
    }

    #[test]
    fn test_sqrt_negative() {
        assert!(fsqrt(TritFloat::from_i64(-4)).is_nan());
    }

    #[test]
    fn test_sqrt_nan() {
        assert!(fsqrt(TritFloat::NAN).is_nan());
    }

    #[test]
    fn test_sqrt_inf() {
        assert!(fsqrt(TritFloat::POSITIVE_INF).is_positive_inf());
    }

    // ---- f64 conversion tests ----

    #[test]
    fn test_from_f64_basic() {
        let f = TritFloat::from_f64(1.0);
        assert_eq!(f.to_i64(), 1);

        let f = TritFloat::from_f64(-1.0);
        assert_eq!(f.to_i64(), -1);

        let f = TritFloat::from_f64(0.0);
        assert!(f.is_zero());
    }

    #[test]
    fn test_from_f64_special() {
        assert!(TritFloat::from_f64(f64::NAN).is_nan());
        assert!(TritFloat::from_f64(f64::INFINITY).is_positive_inf());
        assert!(TritFloat::from_f64(f64::NEG_INFINITY).is_negative_inf());
    }

    #[test]
    fn test_to_f64_basic() {
        let f = TritFloat::from_i64(42);
        assert!((f.to_f64() - 42.0).abs() < 0.001);
    }

    #[test]
    fn test_to_f64_special() {
        assert!(TritFloat::NAN.to_f64().is_nan());
        assert_eq!(TritFloat::POSITIVE_INF.to_f64(), f64::INFINITY);
        assert_eq!(TritFloat::NEGATIVE_INF.to_f64(), f64::NEG_INFINITY);
        assert_eq!(TritFloat::ZERO.to_f64(), 0.0);
    }

    // ---- Normalization edge cases ----

    #[test]
    fn test_new_basic() {
        // exponent=0, mantissa=1 should work
        let f = TritFloat::new(0, 1);
        assert_eq!(f.to_i64(), 1);
    }

    #[test]
    fn test_new_with_exponent() {
        // 1 * 3^2 = 9
        let f = TritFloat::new(2, 1);
        assert_eq!(f.to_i64(), 9);
    }

    #[test]
    fn test_new_zero_mantissa() {
        let f = TritFloat::new(5, 0);
        assert!(f.is_zero());
    }

    // ---- Stress / property tests ----

    #[test]
    fn test_add_commutative() {
        for a_val in &[1i64, -1, 3, -7, 100, -999, 12345] {
            for b_val in &[1i64, -1, 3, -7, 100, -999, 12345] {
                let a = TritFloat::from_i64(*a_val);
                let b = TritFloat::from_i64(*b_val);
                assert_eq!(
                    fadd(a, b).to_i64(),
                    fadd(b, a).to_i64(),
                    "commutativity failed for {} + {}",
                    a_val,
                    b_val
                );
            }
        }
    }

    #[test]
    fn test_mul_commutative() {
        for a_val in &[1i64, -1, 3, -7, 100] {
            for b_val in &[1i64, -1, 3, -7, 100] {
                let a = TritFloat::from_i64(*a_val);
                let b = TritFloat::from_i64(*b_val);
                assert_eq!(
                    fmul(a, b).to_i64(),
                    fmul(b, a).to_i64(),
                    "commutativity failed for {} * {}",
                    a_val,
                    b_val
                );
            }
        }
    }

    #[test]
    fn test_add_then_sub() {
        let a = TritFloat::from_i64(12345);
        let b = TritFloat::from_i64(6789);
        let sum = fadd(a, b);
        let back = fsub(sum, b);
        assert_eq!(back.to_i64(), 12345);
    }

    #[test]
    fn test_mul_then_div() {
        let a = TritFloat::from_i64(42);
        let b = TritFloat::from_i64(7);
        let product = fmul(a, b);
        let back = fdiv(product, b);
        assert_eq!(back.to_i64(), 42);
    }

    #[test]
    fn test_is_normal() {
        assert!(TritFloat::from_i64(1).is_normal());
        assert!(TritFloat::from_i64(-100).is_normal());
        assert!(!TritFloat::ZERO.is_normal());
        assert!(!TritFloat::NAN.is_normal());
        assert!(!TritFloat::POSITIVE_INF.is_normal());
    }

    #[test]
    fn test_exponent_mantissa_values() {
        let f = TritFloat::from_i64(1);
        // After normalization, mantissa should be shifted left so MST is at position 20
        // For value 1, mantissa should be 3^20, exponent should be -20
        let m = f.mantissa_value();
        let e = f.exponent_value();
        // Value should be m * 3^e = 1
        let reconstructed = m as f64 * 3.0f64.powi(e as i32);
        assert!(
            (reconstructed - 1.0).abs() < 0.001,
            "reconstructed value {} != 1.0 (m={}, e={})",
            reconstructed,
            m,
            e
        );
    }
}
