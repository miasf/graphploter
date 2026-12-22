//! 数直線の集合（文書 26 の 2.4）: 点と区間の並び。図（線・点・○）・像の端・包含の主張・量化の範囲が、同じ値から答える。
//!
//! 今（SN1）は型だけ。条件から作る `solve` と、和・共通部分・補集合・像は SN4 が足す

/// 区間 1 つ（`lo == hi` で両端が閉じていれば点）。端は ±∞ でもよい（そのときは開いた端とする）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span {
    pub lo: f64,
    pub hi: f64,
    pub lo_open: bool,
    pub hi_open: bool,
}

impl Span {
    /// 区間。無限の端は開いた端にする
    pub fn new(lo: f64, hi: f64, lo_open: bool, hi_open: bool) -> Span {
        Span { lo, hi, lo_open: lo_open || lo.is_infinite(), hi_open: hi_open || hi.is_infinite() }
    }

    /// 閉区間 [lo, hi]
    pub fn closed(lo: f64, hi: f64) -> Span {
        Span::new(lo, hi, false, false)
    }

    /// 点 1 つ
    pub fn point(x: f64) -> Span {
        Span::closed(x, x)
    }

    /// 空か: 端が逆か、1 点でどちらかの端が開いている（端が数でないときも空）
    pub fn is_empty(&self) -> bool {
        !(self.lo < self.hi || (self.lo == self.hi && !self.lo_open && !self.hi_open))
    }

    /// 点 1 つか
    pub fn is_point(&self) -> bool {
        self.lo == self.hi && !self.is_empty()
    }

    /// x が入るか（端は開閉のとおり。丸めの許しは入れない）
    pub fn contains(&self, x: f64) -> bool {
        (self.lo < x || (self.lo == x && !self.lo_open)) && (x < self.hi || (x == self.hi && !self.hi_open))
    }
}

/// 数直線の集合。`spans` は小さい順で、重ならず、つながるもの（[0, 1) と [1, 2]）は 1 つにまとめてあり、空の区間は無い
#[derive(Debug, Clone, PartialEq)]
pub struct LineSet {
    pub spans: Vec<Span>,
    /// 全部を見つけたと言えるか。false は「ほかにもあるかもしれない」（時間で区切った・区間演算で無いと言えなかった）
    pub complete: bool,
}

impl LineSet {
    /// 空集合
    pub fn empty() -> LineSet {
        LineSet { spans: Vec::new(), complete: true }
    }

    pub fn contains(&self, x: f64) -> bool {
        self.spans.iter().any(|s| s.contains(x))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans() {
        let half = Span::new(0.0, 1.0, true, false);
        assert!(!half.contains(0.0) && half.contains(0.5) && half.contains(1.0) && !half.contains(1.5));
        assert!(Span::point(2.0).is_point() && Span::point(2.0).contains(2.0));
        assert!(Span::new(2.0, 2.0, true, false).is_empty() && Span::closed(1.0, 0.0).is_empty() && Span::closed(f64::NAN, 1.0).is_empty());
        let ray = Span::closed(0.0, f64::INFINITY);
        assert!(ray.hi_open && !ray.lo_open && !ray.is_empty() && ray.contains(1e300));
        let set = LineSet { spans: vec![half, Span::point(3.0)], complete: true };
        assert!(set.contains(3.0) && !set.contains(2.0) && !LineSet::empty().contains(0.0));
    }
}
