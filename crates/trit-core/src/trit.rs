use std::fmt;

/// Single balanced ternary digit.
///
/// Encoded as 2 bits: N=0b10, Z=0b00, P=0b01.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Trit {
    N = 2, // 0b10 - negative (-1)
    Z = 0, // 0b00 - zero (0)
    P = 1, // 0b01 - positive (+1)
}

impl Trit {
    /// Convert to signed integer value.
    pub fn to_i8(self) -> i8 {
        match self {
            Trit::N => -1,
            Trit::Z => 0,
            Trit::P => 1,
        }
    }

    /// Create from signed integer. Values are clamped: negative -> N, zero -> Z, positive -> P.
    pub fn from_i8(v: i8) -> Trit {
        match v.signum() {
            -1 => Trit::N,
            0 => Trit::Z,
            1 => Trit::P,
            _ => unreachable!(),
        }
    }

    /// Ternary AND: min(a, b)
    pub fn tmin(self, other: Trit) -> Trit {
        let a = self.to_i8();
        let b = other.to_i8();
        Trit::from_i8(a.min(b))
    }

    /// Ternary OR: max(a, b)
    pub fn tmax(self, other: Trit) -> Trit {
        let a = self.to_i8();
        let b = other.to_i8();
        Trit::from_i8(a.max(b))
    }

    /// Consensus: if a == b then a, else Z
    pub fn tcons(self, other: Trit) -> Trit {
        if self == other { self } else { Trit::Z }
    }

    /// Any: if a != b then the non-zero one (or Z if both zero), if same then Z
    pub fn tany(self, other: Trit) -> Trit {
        if self == other {
            Trit::Z
        } else {
            // Return the one with greater absolute value, or the non-zero one
            let a = self.to_i8();
            let b = other.to_i8();
            if a.abs() >= b.abs() {
                self
            } else {
                other
            }
        }
    }

    /// Half-adder sum: (a + b) mod 3 balanced.
    /// -1+-1 = -2 -> +1 (carry -1)
    /// -1+0 = -1 -> -1
    /// -1+1 = 0 -> 0
    /// 0+0 = 0 -> 0
    /// 0+1 = 1 -> 1
    /// 1+1 = 2 -> -1 (carry +1)
    pub fn tsum(self, other: Trit) -> Trit {
        let s = self.to_i8() as i16 + other.to_i8() as i16;
        // Balanced mod 3: map -2->1, -1->-1, 0->0, 1->1, 2->-1
        let r = match s {
            -2 => 1,
            -1 => -1,
            0 => 0,
            1 => 1,
            2 => -1,
            _ => unreachable!(),
        };
        Trit::from_i8(r as i8)
    }

    /// Tritwise multiply: a * b
    pub fn tmul(self, other: Trit) -> Trit {
        let r = self.to_i8() as i16 * other.to_i8() as i16;
        Trit::from_i8(r as i8)
    }

    /// NOT: flip N<->P, Z stays. Same as negation.
    pub fn tnot(self) -> Trit {
        match self {
            Trit::N => Trit::P,
            Trit::Z => Trit::Z,
            Trit::P => Trit::N,
        }
    }

    /// Shift cycle: N -> Z -> P -> N
    pub fn tshift(self) -> Trit {
        match self {
            Trit::N => Trit::Z,
            Trit::Z => Trit::P,
            Trit::P => Trit::N,
        }
    }

    /// Inverse cycle: P -> Z -> N -> P
    pub fn tinv(self) -> Trit {
        match self {
            Trit::P => Trit::Z,
            Trit::Z => Trit::N,
            Trit::N => Trit::P,
        }
    }

    /// Decode from 2-bit encoding (0b00=Z, 0b01=P, 0b10=N). Panics on 0b11.
    pub(crate) fn from_bits(bits: u8) -> Trit {
        match bits & 0b11 {
            0b00 => Trit::Z,
            0b01 => Trit::P,
            0b10 => Trit::N,
            _ => panic!("invalid trit encoding: 0b11"),
        }
    }

    /// Encode to 2-bit representation.
    pub(crate) fn to_bits(self) -> u8 {
        self as u8
    }
}

impl std::ops::Neg for Trit {
    type Output = Trit;

    fn neg(self) -> Trit {
        self.tnot()
    }
}

impl fmt::Display for Trit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Trit::N => write!(f, "N"),
            Trit::Z => write!(f, "Z"),
            Trit::P => write!(f, "P"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_i8() {
        assert_eq!(Trit::N.to_i8(), -1);
        assert_eq!(Trit::Z.to_i8(), 0);
        assert_eq!(Trit::P.to_i8(), 1);
    }

    #[test]
    fn test_from_i8() {
        assert_eq!(Trit::from_i8(-5), Trit::N);
        assert_eq!(Trit::from_i8(-1), Trit::N);
        assert_eq!(Trit::from_i8(0), Trit::Z);
        assert_eq!(Trit::from_i8(1), Trit::P);
        assert_eq!(Trit::from_i8(100), Trit::P);
    }

    #[test]
    fn test_display() {
        assert_eq!(format!("{}", Trit::N), "N");
        assert_eq!(format!("{}", Trit::Z), "Z");
        assert_eq!(format!("{}", Trit::P), "P");
    }

    #[test]
    fn test_negation() {
        assert_eq!(-Trit::N, Trit::P);
        assert_eq!(-Trit::Z, Trit::Z);
        assert_eq!(-Trit::P, Trit::N);
    }

    #[test]
    fn test_tmin_full_truth_table() {
        use Trit::*;
        // min(a, b) truth table
        assert_eq!(N.tmin(N), N);
        assert_eq!(N.tmin(Z), N);
        assert_eq!(N.tmin(P), N);
        assert_eq!(Z.tmin(N), N);
        assert_eq!(Z.tmin(Z), Z);
        assert_eq!(Z.tmin(P), Z);
        assert_eq!(P.tmin(N), N);
        assert_eq!(P.tmin(Z), Z);
        assert_eq!(P.tmin(P), P);
    }

    #[test]
    fn test_tmax_full_truth_table() {
        use Trit::*;
        assert_eq!(N.tmax(N), N);
        assert_eq!(N.tmax(Z), Z);
        assert_eq!(N.tmax(P), P);
        assert_eq!(Z.tmax(N), Z);
        assert_eq!(Z.tmax(Z), Z);
        assert_eq!(Z.tmax(P), P);
        assert_eq!(P.tmax(N), P);
        assert_eq!(P.tmax(Z), P);
        assert_eq!(P.tmax(P), P);
    }

    #[test]
    fn test_tcons_full_truth_table() {
        use Trit::*;
        assert_eq!(N.tcons(N), N);
        assert_eq!(N.tcons(Z), Z);
        assert_eq!(N.tcons(P), Z);
        assert_eq!(Z.tcons(N), Z);
        assert_eq!(Z.tcons(Z), Z);
        assert_eq!(Z.tcons(P), Z);
        assert_eq!(P.tcons(N), Z);
        assert_eq!(P.tcons(Z), Z);
        assert_eq!(P.tcons(P), P);
    }

    #[test]
    fn test_tany_full_truth_table() {
        use Trit::*;
        // same -> Z, different -> non-zero one (or one with greater abs)
        assert_eq!(N.tany(N), Z);
        assert_eq!(N.tany(Z), N);
        assert_eq!(N.tany(P), N); // both nonzero, different => a (first)
        assert_eq!(Z.tany(N), N);
        assert_eq!(Z.tany(Z), Z);
        assert_eq!(Z.tany(P), P);
        assert_eq!(P.tany(N), P); // both nonzero, different => a (first)
        assert_eq!(P.tany(Z), P);
        assert_eq!(P.tany(P), Z);
    }

    #[test]
    fn test_tsum_full_truth_table() {
        use Trit::*;
        // (a + b) mod 3 balanced
        assert_eq!(N.tsum(N), P);  // -1+-1 = -2 => +1
        assert_eq!(N.tsum(Z), N);  // -1+0 = -1 => -1
        assert_eq!(N.tsum(P), Z);  // -1+1 = 0 => 0
        assert_eq!(Z.tsum(N), N);  // 0+-1 = -1 => -1
        assert_eq!(Z.tsum(Z), Z);  // 0+0 = 0 => 0
        assert_eq!(Z.tsum(P), P);  // 0+1 = 1 => 1
        assert_eq!(P.tsum(N), Z);  // 1+-1 = 0 => 0
        assert_eq!(P.tsum(Z), P);  // 1+0 = 1 => 1
        assert_eq!(P.tsum(P), N);  // 1+1 = 2 => -1
    }

    #[test]
    fn test_tmul_full_truth_table() {
        use Trit::*;
        assert_eq!(N.tmul(N), P);
        assert_eq!(N.tmul(Z), Z);
        assert_eq!(N.tmul(P), N);
        assert_eq!(Z.tmul(N), Z);
        assert_eq!(Z.tmul(Z), Z);
        assert_eq!(Z.tmul(P), Z);
        assert_eq!(P.tmul(N), N);
        assert_eq!(P.tmul(Z), Z);
        assert_eq!(P.tmul(P), P);
    }

    #[test]
    fn test_tnot() {
        assert_eq!(Trit::N.tnot(), Trit::P);
        assert_eq!(Trit::Z.tnot(), Trit::Z);
        assert_eq!(Trit::P.tnot(), Trit::N);
    }

    #[test]
    fn test_tshift() {
        assert_eq!(Trit::N.tshift(), Trit::Z);
        assert_eq!(Trit::Z.tshift(), Trit::P);
        assert_eq!(Trit::P.tshift(), Trit::N);
    }

    #[test]
    fn test_tinv() {
        assert_eq!(Trit::P.tinv(), Trit::Z);
        assert_eq!(Trit::Z.tinv(), Trit::N);
        assert_eq!(Trit::N.tinv(), Trit::P);
    }

    #[test]
    fn test_bits_roundtrip() {
        for t in [Trit::N, Trit::Z, Trit::P] {
            assert_eq!(Trit::from_bits(t.to_bits()), t);
        }
    }
}
