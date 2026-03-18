use crate::trit::Trit;
use crate::word::Word;

/// Add two words, returning (result, overflow).
pub fn add(a: Word, b: Word) -> (Word, bool) {
    let va = a.to_i64();
    let vb = b.to_i64();
    let sum = va + vb;
    let max = (3i64.pow(27) - 1) / 2;
    let min = -max;
    let overflow = sum > max || sum < min;
    (Word::from_i64(sum), overflow)
}

/// Subtract two words (a - b), returning (result, overflow).
pub fn sub(a: Word, b: Word) -> (Word, bool) {
    add(a, neg(b))
}

/// Negate a word (flip all trits).
pub fn neg(a: Word) -> Word {
    let mut w = Word::ZERO;
    for i in 0..27 {
        w = w.set_trit(i, a.get_trit(i).tnot());
    }
    w
}

/// Multiply two words, returning (result, overflow).
pub fn mul(a: Word, b: Word) -> (Word, bool) {
    let va = a.to_i64();
    let vb = b.to_i64();
    let product = va as i128 * vb as i128;
    let max = (3i64.pow(27) - 1) / 2;
    let min = -max;
    let overflow = product > max as i128 || product < min as i128;
    (Word::from_i64(product as i64), overflow)
}

/// Divide two words, returning Some((quotient, remainder)) or None if divisor is zero.
pub fn div(a: Word, b: Word) -> Option<(Word, Word)> {
    let va = a.to_i64();
    let vb = b.to_i64();
    if vb == 0 {
        return None;
    }
    // Use truncated division toward zero
    let quot = va / vb;
    let rem = va % vb;
    Some((Word::from_i64(quot), Word::from_i64(rem)))
}

/// Compare two words, returning N (a < b), Z (a == b), or P (a > b).
pub fn compare(a: Word, b: Word) -> Trit {
    let va = a.to_i64();
    let vb = b.to_i64();
    if va < vb {
        Trit::N
    } else if va == vb {
        Trit::Z
    } else {
        Trit::P
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_basic() {
        let (r, ov) = add(Word::from_i64(5), Word::from_i64(3));
        assert_eq!(r.to_i64(), 8);
        assert!(!ov);
    }

    #[test]
    fn test_sub_basic() {
        let (r, _) = sub(Word::from_i64(10), Word::from_i64(3));
        assert_eq!(r.to_i64(), 7);
    }

    #[test]
    fn test_neg() {
        let w = neg(Word::from_i64(42));
        assert_eq!(w.to_i64(), -42);
        assert_eq!(neg(Word::ZERO).to_i64(), 0);
    }

    #[test]
    fn test_mul_basic() {
        let (r, ov) = mul(Word::from_i64(6), Word::from_i64(7));
        assert_eq!(r.to_i64(), 42);
        assert!(!ov);
    }

    #[test]
    fn test_div_basic() {
        let (q, r) = div(Word::from_i64(10), Word::from_i64(3)).unwrap();
        assert_eq!(q.to_i64(), 3);
        assert_eq!(r.to_i64(), 1);
    }

    #[test]
    fn test_div_by_zero() {
        assert!(div(Word::from_i64(5), Word::ZERO).is_none());
    }

    #[test]
    fn test_compare() {
        assert_eq!(compare(Word::from_i64(5), Word::from_i64(3)), Trit::P);
        assert_eq!(compare(Word::from_i64(3), Word::from_i64(5)), Trit::N);
        assert_eq!(compare(Word::from_i64(5), Word::from_i64(5)), Trit::Z);
        assert_eq!(compare(Word::MAX, Word::MIN), Trit::P);
        assert_eq!(compare(Word::MIN, Word::MAX), Trit::N);
        assert_eq!(compare(Word::ZERO, Word::ZERO), Trit::Z);
    }

    #[test]
    fn test_add_negative() {
        let (r, ov) = add(Word::from_i64(-100), Word::from_i64(-200));
        assert_eq!(r.to_i64(), -300);
        assert!(!ov);
    }

    #[test]
    fn test_add_cancel() {
        let (r, ov) = add(Word::from_i64(100), Word::from_i64(-100));
        assert_eq!(r.to_i64(), 0);
        assert!(!ov);
    }

    #[test]
    fn test_add_overflow() {
        let (_, ov) = add(Word::MAX, Word::from_i64(1));
        assert!(ov);
        let (_, ov) = add(Word::MIN, Word::from_i64(-1));
        assert!(ov);
    }

    #[test]
    fn test_sub_negative() {
        let (r, _) = sub(Word::from_i64(3), Word::from_i64(10));
        assert_eq!(r.to_i64(), -7);
    }

    #[test]
    fn test_add_sub_inverse() {
        let a = Word::from_i64(12345);
        let b = Word::from_i64(6789);
        let (sum, _) = add(a, b);
        let (back, _) = sub(sum, b);
        assert_eq!(back, a);
    }

    #[test]
    fn test_neg_double() {
        let w = Word::from_i64(42);
        assert_eq!(neg(neg(w)), w);
    }

    #[test]
    fn test_neg_max_min() {
        assert_eq!(neg(Word::MAX), Word::MIN);
        assert_eq!(neg(Word::MIN), Word::MAX);
    }

    #[test]
    fn test_mul_negative() {
        let (r, _) = mul(Word::from_i64(-5), Word::from_i64(-6));
        assert_eq!(r.to_i64(), 30);
        let (r, _) = mul(Word::from_i64(-1), Word::from_i64(42));
        assert_eq!(r.to_i64(), -42);
    }

    #[test]
    fn test_mul_by_zero() {
        let (r, _) = mul(Word::from_i64(999), Word::ZERO);
        assert_eq!(r, Word::ZERO);
    }

    #[test]
    fn test_mul_by_one() {
        let (r, _) = mul(Word::from_i64(42), Word::from_i64(1));
        assert_eq!(r.to_i64(), 42);
    }

    #[test]
    fn test_mul_overflow() {
        let (_, ov) = mul(Word::MAX, Word::from_i64(2));
        assert!(ov);
    }

    #[test]
    fn test_div_negative() {
        let (q, r) = div(Word::from_i64(-10), Word::from_i64(3)).unwrap();
        assert_eq!(q.to_i64(), -3);
        assert_eq!(r.to_i64(), -1);
    }

    #[test]
    fn test_div_exact() {
        let (q, r) = div(Word::from_i64(21), Word::from_i64(7)).unwrap();
        assert_eq!(q.to_i64(), 3);
        assert_eq!(r.to_i64(), 0);
    }

    #[test]
    fn test_div_by_one() {
        let (q, r) = div(Word::from_i64(42), Word::from_i64(1)).unwrap();
        assert_eq!(q.to_i64(), 42);
        assert_eq!(r.to_i64(), 0);
    }

    #[test]
    fn test_div_max() {
        let (q, r) = div(Word::MAX, Word::from_i64(1)).unwrap();
        assert_eq!(q, Word::MAX);
        assert_eq!(r, Word::ZERO);
    }
}
