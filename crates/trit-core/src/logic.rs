use crate::word::Word;

/// Tritwise min (AND) of two words.
pub fn tmin(a: Word, b: Word) -> Word {
    tritwise_op(a, b, |ta, tb| ta.tmin(tb))
}

/// Tritwise max (OR) of two words.
pub fn tmax(a: Word, b: Word) -> Word {
    tritwise_op(a, b, |ta, tb| ta.tmax(tb))
}

/// Tritwise consensus of two words.
pub fn tcons(a: Word, b: Word) -> Word {
    tritwise_op(a, b, |ta, tb| ta.tcons(tb))
}

/// Tritwise any of two words.
pub fn tany(a: Word, b: Word) -> Word {
    tritwise_op(a, b, |ta, tb| ta.tany(tb))
}

/// Tritwise sum of two words (per-trit, no carry propagation).
pub fn tsum_word(a: Word, b: Word) -> Word {
    tritwise_op(a, b, |ta, tb| ta.tsum(tb))
}

/// Tritwise multiply of two words.
pub fn tmul_word(a: Word, b: Word) -> Word {
    tritwise_op(a, b, |ta, tb| ta.tmul(tb))
}

/// Tritwise NOT (negate each trit).
pub fn tnot(a: Word) -> Word {
    tritwise_unary(a, |t| t.tnot())
}

/// Tritwise shift cycle (N->Z->P->N) on each trit.
pub fn tshift(a: Word) -> Word {
    tritwise_unary(a, |t| t.tshift())
}

/// Tritwise inverse cycle (P->Z->N->P) on each trit.
pub fn tinv(a: Word) -> Word {
    tritwise_unary(a, |t| t.tinv())
}

/// Shift word left by `amount` trit positions. New trits are Z (zero).
pub fn shift_left(w: Word, amount: u32) -> Word {
    if amount >= 27 {
        return Word::ZERO;
    }
    let shift_bits = amount as usize * 2;
    let mask = (1u64 << (27 * 2)) - 1;
    Word::from_raw((w.raw() << shift_bits) & mask)
}

/// Arithmetic shift right by `amount` trit positions. Sign trit is replicated.
pub fn shift_right(w: Word, amount: u32) -> Word {
    if amount >= 27 {
        let sign = w.get_trit(26);
        let mut result = Word::ZERO;
        for i in 0..27 {
            result = result.set_trit(i, sign);
        }
        return result;
    }
    let shifted = Word::from_raw(w.raw() >> (amount as usize * 2));
    // Fill upper trits with sign trit
    let sign = w.get_trit(26);
    let mut result = shifted;
    for i in (27 - amount as usize)..27 {
        result = result.set_trit(i, sign);
    }
    result
}

/// Logical shift right by `amount` trit positions. New trits are Z (zero).
pub fn shift_right_logical(w: Word, amount: u32) -> Word {
    if amount >= 27 {
        return Word::ZERO;
    }
    Word::from_raw(w.raw() >> (amount as usize * 2))
}

/// Rotate left by `amount` trit positions.
pub fn rotate_left(w: Word, amount: u32) -> Word {
    let amount = (amount % 27) as usize;
    if amount == 0 {
        return w;
    }
    let bits = amount * 2;
    let total_bits = 27 * 2;
    let mask = (1u64 << total_bits) - 1;
    let left = (w.raw() << bits) & mask;
    let right = w.raw() >> (total_bits - bits);
    Word::from_raw(left | right)
}

/// Rotate right by `amount` trit positions.
pub fn rotate_right(w: Word, amount: u32) -> Word {
    let amount = (amount % 27) as usize;
    if amount == 0 {
        return w;
    }
    rotate_left(w, (27 - amount) as u32)
}

use crate::trit::Trit;

fn tritwise_op(a: Word, b: Word, f: impl Fn(Trit, Trit) -> Trit) -> Word {
    let mut result = Word::ZERO;
    for i in 0..27 {
        result = result.set_trit(i, f(a.get_trit(i), b.get_trit(i)));
    }
    result
}

fn tritwise_unary(a: Word, f: impl Fn(Trit) -> Trit) -> Word {
    let mut result = Word::ZERO;
    for i in 0..27 {
        result = result.set_trit(i, f(a.get_trit(i)));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tnot_roundtrip() {
        let w = Word::from_i64(42);
        assert_eq!(tnot(tnot(w)), w);
    }

    #[test]
    fn test_tnot_values() {
        assert_eq!(tnot(Word::ZERO), Word::ZERO);
        assert_eq!(tnot(Word::MAX), Word::MIN);
        assert_eq!(tnot(Word::MIN), Word::MAX);
        let w = Word::from_i64(42);
        assert_eq!(tnot(w).to_i64(), -42);
    }

    #[test]
    fn test_tmin() {
        assert_eq!(tmin(Word::MAX, Word::MAX), Word::MAX);
        assert_eq!(tmin(Word::MIN, Word::MIN), Word::MIN);
        assert_eq!(tmin(Word::MAX, Word::ZERO), Word::ZERO);
        assert_eq!(tmin(Word::MIN, Word::ZERO), Word::MIN);
        assert_eq!(tmin(Word::MAX, Word::MIN), Word::MIN);

        let a = Word::from_trits(&[Trit::P, Trit::N, Trit::Z]);
        let b = Word::from_trits(&[Trit::N, Trit::P, Trit::Z]);
        let r = tmin(a, b);
        assert_eq!(r.get_trit(0), Trit::N);
        assert_eq!(r.get_trit(1), Trit::N);
        assert_eq!(r.get_trit(2), Trit::Z);
    }

    #[test]
    fn test_tmax() {
        assert_eq!(tmax(Word::MAX, Word::MAX), Word::MAX);
        assert_eq!(tmax(Word::MIN, Word::ZERO), Word::ZERO);
        assert_eq!(tmax(Word::MAX, Word::MIN), Word::MAX);

        let a = Word::from_trits(&[Trit::P, Trit::N, Trit::Z]);
        let b = Word::from_trits(&[Trit::N, Trit::P, Trit::Z]);
        let r = tmax(a, b);
        assert_eq!(r.get_trit(0), Trit::P);
        assert_eq!(r.get_trit(1), Trit::P);
        assert_eq!(r.get_trit(2), Trit::Z);
    }

    #[test]
    fn test_tcons() {
        assert_eq!(tcons(Word::MAX, Word::MAX), Word::MAX);
        assert_eq!(tcons(Word::MIN, Word::MIN), Word::MIN);
        assert_eq!(tcons(Word::MAX, Word::MIN), Word::ZERO);

        let a = Word::from_trits(&[Trit::P, Trit::N, Trit::Z]);
        let b = Word::from_trits(&[Trit::P, Trit::P, Trit::Z]);
        let r = tcons(a, b);
        assert_eq!(r.get_trit(0), Trit::P);
        assert_eq!(r.get_trit(1), Trit::Z);
        assert_eq!(r.get_trit(2), Trit::Z);
    }

    #[test]
    fn test_tany() {
        assert_eq!(tany(Word::ZERO, Word::ZERO), Word::ZERO);
        assert_eq!(tany(Word::MAX, Word::MAX), Word::ZERO);

        let a = Word::from_trits(&[Trit::P, Trit::Z, Trit::N]);
        let b = Word::from_trits(&[Trit::Z, Trit::P, Trit::N]);
        let r = tany(a, b);
        assert_eq!(r.get_trit(0), Trit::P);
        assert_eq!(r.get_trit(1), Trit::P);
        assert_eq!(r.get_trit(2), Trit::Z); // same -> Z
    }

    #[test]
    fn test_tsum_word() {
        let a = Word::from_trits(&[Trit::P, Trit::N, Trit::P]);
        let b = Word::from_trits(&[Trit::P, Trit::P, Trit::N]);
        let r = tsum_word(a, b);
        assert_eq!(r.get_trit(0), Trit::N); // P+P = N (mod 3)
        assert_eq!(r.get_trit(1), Trit::Z); // N+P = Z
        assert_eq!(r.get_trit(2), Trit::Z); // P+N = Z
    }

    #[test]
    fn test_tmul_word() {
        assert_eq!(tmul_word(Word::ZERO, Word::MAX), Word::ZERO);
        assert_eq!(tmul_word(Word::MAX, Word::MAX), Word::MAX);

        let a = Word::from_trits(&[Trit::P, Trit::N, Trit::Z]);
        let b = Word::from_trits(&[Trit::N, Trit::N, Trit::P]);
        let r = tmul_word(a, b);
        assert_eq!(r.get_trit(0), Trit::N); // P*N
        assert_eq!(r.get_trit(1), Trit::P); // N*N
        assert_eq!(r.get_trit(2), Trit::Z); // Z*P
    }

    #[test]
    fn test_tshift_word() {
        let a = Word::from_trits(&[Trit::N, Trit::Z, Trit::P]);
        let r = tshift(a);
        assert_eq!(r.get_trit(0), Trit::Z); // N -> Z
        assert_eq!(r.get_trit(1), Trit::P); // Z -> P
        assert_eq!(r.get_trit(2), Trit::N); // P -> N
    }

    #[test]
    fn test_tinv_word() {
        let a = Word::from_trits(&[Trit::N, Trit::Z, Trit::P]);
        let r = tinv(a);
        assert_eq!(r.get_trit(0), Trit::P); // N -> P
        assert_eq!(r.get_trit(1), Trit::N); // Z -> N
        assert_eq!(r.get_trit(2), Trit::Z); // P -> Z
    }

    #[test]
    fn test_shift_left_basic() {
        let w = Word::from_i64(1);
        let shifted = shift_left(w, 3);
        assert_eq!(shifted.to_i64(), 27);

        assert_eq!(shift_left(w, 27), Word::ZERO);
        assert_eq!(shift_left(w, 100), Word::ZERO);
    }

    #[test]
    fn test_shift_right_logical() {
        let w = Word::from_i64(3); // trit 1 = P
        let shifted = shift_right_logical(w, 1);
        assert_eq!(shifted.to_i64(), 1);
        assert_eq!(shift_right_logical(w, 27), Word::ZERO);
    }

    #[test]
    fn test_shift_right_arithmetic() {
        let w = Word::from_i64(9);
        let shifted = shift_right(w, 1);
        assert_eq!(shifted.to_i64(), 3);

        // Negative: all N shifts to all N
        assert_eq!(shift_right(Word::MIN, 1), Word::MIN);
    }

    #[test]
    fn test_rotate_roundtrip() {
        let w = Word::from_i64(42);
        let r = rotate_left(rotate_right(w, 5), 5);
        assert_eq!(r, w);
        assert_eq!(rotate_left(w, 27), w);
        assert_eq!(rotate_right(w, 27), w);
    }

    #[test]
    fn test_tnot_is_neg() {
        let w = Word::from_i64(12345);
        assert_eq!(tnot(w), crate::arithmetic::neg(w));
    }
}
