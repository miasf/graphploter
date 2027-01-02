//! 判定に使う小さな分数。あふれたら None（判定をやめる）

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Q(i128, i128);

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl Q {
    pub const ZERO: Q = Q(0, 1);
    pub const ONE: Q = Q(1, 1);

    pub fn new(a: i128, b: i128) -> Option<Q> {
        let g = gcd(a, b);
        (b != 0).then(|| if b < 0 { Q(-a / g, -b / g) } else { Q(a / g, b / g) })
    }

    /// 2 進の分数で書ける数だけ（0.1 は読まない）
    pub fn of(v: f64) -> Option<Q> {
        (0..20).find_map(|k| {
            let m = v * f64::from(1 << k);
            (m.fract() == 0.0 && m.abs() < 1e15).then(|| Q::new(m as i128, 1 << k))?
        })
    }

    pub fn add(self, o: Q) -> Option<Q> {
        Q::new(self.0.checked_mul(o.1)?.checked_add(o.0.checked_mul(self.1)?)?, self.1.checked_mul(o.1)?)
    }

    pub fn mul(self, o: Q) -> Option<Q> {
        Q::new(self.0.checked_mul(o.0)?, self.1.checked_mul(o.1)?)
    }

    pub fn over(self, o: Q) -> Option<Q> {
        Q::new(self.0.checked_mul(o.1)?, self.1.checked_mul(o.0)?)
    }

    pub fn neg(self) -> Q {
        Q(-self.0, self.1)
    }

    pub fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// 正・0・負
    pub fn sign(self) -> i128 {
        self.0.signum()
    }

    /// これより大きい、いちばん小さい正の整数
    pub fn past(self) -> i128 {
        (self.0.div_euclid(self.1) + 1).max(1)
    }
}

impl std::fmt::Display for Q {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let sign = if self.0 < 0 { "−" } else { "" };
        if self.1 == 1 { write!(f, "{sign}{}", self.0.abs()) } else { write!(f, "{sign}{}/{}", self.0.abs(), self.1) }
    }
}
