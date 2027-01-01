//! 番号 $n\to\infty$ での数列の大きさ: $\sum_ic_i\,r_i^n\,n^{p_i}(\ln n)^{q_i}$ と、捨てた項の大きさ。偶数番と奇数番を別に持つ。
//!
//! 反例の数列（$\frac{(-1)^n}{\sqrt n}$・$2^{-n}$ など）を入れた式の極限と、級数が収束するかを、値を追わずに決めるための計算。
//! 捨てた項が答えに効くときは None

use std::cmp::Ordering;

/// 大きさ $r^n\,n^p(\ln n)^q$（`r` は $\ln r$）
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Size {
    pub r: f64,
    pub p: f64,
    pub q: f64,
}

pub(super) const ONE: Size = Size { r: 0.0, p: 0.0, q: 0.0 };
const NEAR: f64 = 1e-9;
/// 残す項の数
const KEEP: usize = 7;

impl Size {
    pub fn cmp(&self, o: &Size) -> Ordering {
        for (a, b) in [(self.r, o.r), (self.p, o.p), (self.q, o.q)] {
            if (a - b).abs() > NEAR {
                return a.total_cmp(&b);
            }
        }
        Ordering::Equal
    }

    fn times(&self, o: &Size) -> Size {
        Size { r: self.r + o.r, p: self.p + o.p, q: self.q + o.q }
    }

    fn raised(&self, k: f64) -> Size {
        Size { r: self.r * k, p: self.p * k, q: self.q * k }
    }

    /// 和が収束する大きさか
    pub fn summable(&self) -> bool {
        self.r < -NEAR || self.r.abs() <= NEAR && (self.p < -1.0 - NEAR || (self.p + 1.0).abs() <= NEAR && self.q < -1.0 - NEAR)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Germ {
    /// 大きい順
    terms: Vec<(Size, f64)>,
    /// 捨てた項の大きさの上限
    rest: Option<Size>,
}

/// 近づく先
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum End {
    At(f64),
    Up,
    Down,
}

impl Germ {
    pub fn num(c: f64) -> Germ {
        Germ::term(ONE, c)
    }

    pub fn term(s: Size, c: f64) -> Germ {
        Germ { terms: if c == 0.0 { vec![] } else { vec![(s, c)] }, rest: None }
    }

    /// 番号 n
    pub fn index() -> Germ {
        Germ::term(Size { p: 1.0, ..ONE }, 1.0)
    }

    fn unknown(s: Size) -> Germ {
        Germ { terms: vec![], rest: Some(s) }
    }

    /// 大きさ `s` 以下の、分からない式
    pub fn bounded_by(s: Size) -> Germ {
        Germ::unknown(s)
    }

    /// いちばん大きい項
    pub fn leading(&self) -> Option<(Size, f64)> {
        self.terms.first().copied()
    }

    /// 2 番目の項（無ければ、捨てた項の上限）の大きさ
    pub fn second(&self) -> Option<Size> {
        self.terms.get(1).map(|t| t.0).or(self.rest)
    }

    fn neat(mut terms: Vec<(Size, f64)>, mut rest: Option<Size>) -> Germ {
        terms.sort_by(|a, b| b.0.cmp(&a.0));
        let mut out: Vec<(Size, f64)> = Vec::new();
        for (s, c) in terms {
            match out.last_mut() {
                Some(l) if l.0.cmp(&s) == Ordering::Equal => {
                    let size = l.1.abs().max(c.abs());
                    l.1 += c;
                    if l.1.abs() < 1e-11 * size {
                        l.1 = 0.0;
                    }
                }
                _ => out.push((s, c)),
            }
        }
        out.retain(|t| t.1 != 0.0);
        if out.len() > KEEP {
            let cut = out[KEEP].0;
            rest = Some(rest.filter(|r| r.cmp(&cut) == Ordering::Greater).unwrap_or(cut));
            out.truncate(KEEP);
        }
        if let Some(r) = rest {
            out.retain(|t| t.0.cmp(&r) == Ordering::Greater);
        }
        Germ { terms: out, rest }
    }

    pub fn add(&self, o: &Germ) -> Germ {
        let rest = match (self.rest, o.rest) {
            (Some(a), Some(b)) => Some(if a.cmp(&b) == Ordering::Less { b } else { a }),
            (a, b) => a.or(b),
        };
        Germ::neat(self.terms.iter().chain(&o.terms).copied().collect(), rest)
    }

    pub fn scale(&self, k: f64) -> Germ {
        if k == 0.0 {
            return Germ::num(0.0);
        }
        Germ { terms: self.terms.iter().map(|t| (t.0, t.1 * k)).collect(), rest: self.rest }
    }

    /// いちばん大きい項の大きさ（捨てた項だけなら、その上限）
    fn top(&self) -> Option<Size> {
        self.terms.first().map(|t| t.0).or(self.rest)
    }

    pub fn mul(&self, o: &Germ) -> Germ {
        let terms = self.terms.iter().flat_map(|a| o.terms.iter().map(move |b| (a.0.times(&b.0), a.1 * b.1))).collect();
        let mut rest: Option<Size> = None;
        let mut more = |s: Option<Size>| {
            if let Some(s) = s {
                rest = Some(rest.filter(|r| r.cmp(&s) == Ordering::Greater).unwrap_or(s));
            }
        };
        more(self.rest.zip(o.top()).map(|(a, b)| a.times(&b)));
        more(o.rest.zip(self.top()).map(|(a, b)| a.times(&b)));
        Germ::neat(terms, rest)
    }

    /// $f(1+\varepsilon)$ の形の級数 $\sum_kc_k\varepsilon^k$（$\varepsilon\to0$）
    fn series(eps: &Germ, c: &[f64]) -> Option<Germ> {
        let Some(top) = eps.top() else { return Some(Germ::num(c[0])) };
        if top.cmp(&ONE) != Ordering::Less {
            return None;
        }
        let (mut out, mut power) = (Germ::num(c[0]), Germ::num(1.0));
        for k in &c[1..] {
            power = power.mul(eps);
            out = out.add(&power.scale(*k));
        }
        Some(out.add(&Germ::unknown(top.raised(c.len() as f64))))
    }

    /// 実数のべき。底が 0 に近い形で定まらないときは None
    pub fn pow(&self, k: f64) -> Option<Germ> {
        if k == 0.0 {
            return Some(Germ::num(1.0));
        }
        if self.terms.is_empty() {
            return match self.rest {
                None if k > 0.0 => Some(Germ::num(0.0)),
                Some(r) if k > 0.0 => Some(Germ::unknown(r.raised(k))),
                _ => None,
            };
        }
        let (s, c) = self.terms[0];
        if c < 0.0 && k.fract() != 0.0 {
            return None;
        }
        let eps = Germ { terms: self.terms[1..].to_vec(), rest: self.rest }.mul(&Germ::term(s.raised(-1.0), 1.0 / c));
        let mut b = vec![1.0];
        for j in 1..6 {
            b.push(b[j - 1] * (k - j as f64 + 1.0) / j as f64);
        }
        Some(Germ::series(&eps, &b)?.mul(&Germ::term(s.raised(k), c.abs().powf(k) * if c < 0.0 && k.rem_euclid(2.0) == 1.0 { -1.0 } else { 1.0 })))
    }

    pub fn ln(&self) -> Option<Germ> {
        let (s, c) = *self.terms.first()?;
        if c <= 0.0 || s.q != 0.0 {
            return None;
        }
        let eps = Germ { terms: self.terms[1..].to_vec(), rest: self.rest }.mul(&Germ::term(s.raised(-1.0), 1.0 / c));
        let one = Germ::series(&eps, &[0.0, 1.0, -0.5, 1.0 / 3.0, -0.25, 0.2])?;
        Some(one.add(&Germ::num(c.ln())).add(&Germ::term(Size { q: 1.0, ..ONE }, s.p)).add(&Germ::term(Size { p: 1.0, ..ONE }, s.r)))
    }

    pub fn exp(&self) -> Option<Germ> {
        // a n + p ln n + c + ε
        let (mut r, mut p, mut c) = (0.0, 0.0, 0.0);
        let mut eps = Germ { terms: vec![], rest: self.rest };
        for (s, v) in &self.terms {
            if s.cmp(&Size { p: 1.0, ..ONE }) == Ordering::Equal {
                r = *v;
            } else if s.cmp(&Size { q: 1.0, ..ONE }) == Ordering::Equal {
                p = *v;
            } else if s.cmp(&ONE) == Ordering::Equal {
                c = *v;
            } else if s.cmp(&ONE) == Ordering::Less {
                eps.terms.push((*s, *v));
            } else {
                return None;
            }
        }
        Some(Germ::series(&eps, &[1.0, 1.0, 0.5, 1.0 / 6.0, 1.0 / 24.0, 1.0 / 120.0])?.mul(&Germ::term(Size { r, p, q: 0.0 }, c.exp())))
    }

    /// 近づく先 $L$ のまわりの値 $f(L),f'(L),\dots$ から
    pub fn smooth(&self, f: impl Fn(f64) -> [f64; 5]) -> Option<Germ> {
        let End::At(l) = self.end()? else { return None };
        let d = f(l);
        d.iter().all(|v| v.is_finite()).then_some(())?;
        Germ::series(&self.add(&Germ::num(-l)), &[d[0], d[1], d[2] / 2.0, d[3] / 6.0, d[4] / 24.0])
    }

    /// 番号を $\lambda n+c$ にした式（$\lambda>0$）
    pub fn at(&self, l: f64, c: f64) -> Option<Germ> {
        let n = Germ { terms: vec![(Size { p: 1.0, ..ONE }, l), (ONE, c)], rest: None };
        let n = Germ::neat(n.terms, None);
        if l == 1.0 && c == 0.0 {
            return Some(self.clone());
        }
        let one = |s: &Size| -> Option<Germ> {
            let mut out = Germ::term(Size { r: s.r * l, ..ONE }, (s.r * c).exp()).mul(&n.pow(s.p)?);
            if s.q != 0.0 {
                out = out.mul(&n.ln()?.pow(s.q)?);
            }
            Some(out)
        };
        let mut out = Germ::num(0.0);
        for (s, v) in &self.terms {
            out = out.add(&one(s)?.scale(*v));
        }
        if let Some(r) = &self.rest {
            out = out.add(&Germ::unknown(Size { r: r.r * l, ..*r }));
        }
        Some(out)
    }

    pub fn end(&self) -> Option<End> {
        let hidden = self.rest.is_some_and(|r| r.cmp(&ONE) != Ordering::Less);
        match self.terms.first() {
            Some((s, c)) if s.cmp(&ONE) == Ordering::Greater => Some(if *c > 0.0 { End::Up } else { End::Down }),
            _ if hidden => None,
            Some((s, c)) if s.cmp(&ONE) == Ordering::Equal => Some(End::At(*c)),
            _ => Some(End::At(0.0)),
        }
    }

    /// 十分先での符号（0 なら 0）。捨てた項しか無ければ None
    pub fn sign(&self) -> Option<i8> {
        match self.terms.first() {
            Some((_, c)) => Some(if *c > 0.0 { 1 } else { -1 }),
            None => self.rest.is_none().then_some(0),
        }
    }

    /// 項の大きさの和が収束するか
    fn summable(&self) -> Option<bool> {
        match (self.terms.first(), self.rest) {
            (Some((s, _)), _) => Some(s.summable()),
            (None, Some(r)) => r.summable().then_some(true),
            (None, None) => Some(true),
        }
    }
}

/// 偶数番と奇数番
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Turns(pub Germ, pub Germ);

impl Turns {
    pub fn both(g: Germ) -> Turns {
        Turns(g.clone(), g)
    }

    pub fn two(&self, o: &Turns, f: impl Fn(&Germ, &Germ) -> Option<Germ>) -> Option<Turns> {
        Some(Turns(f(&self.0, &o.0)?, f(&self.1, &o.1)?))
    }

    pub fn one(&self, f: impl Fn(&Germ) -> Option<Germ>) -> Option<Turns> {
        Some(Turns(f(&self.0)?, f(&self.1)?))
    }

    /// 番号を $\lambda n+c$ に（整数）
    pub fn at(&self, l: i64, c: i64) -> Option<Turns> {
        let pick = |odd: i64| {
            let g = if (l * odd + c).rem_euclid(2) == 0 { &self.0 } else { &self.1 };
            g.at(l as f64, c as f64)
        };
        (l > 0).then_some(())?;
        Some(Turns(pick(0)?, pick(1)?))
    }

    /// 上極限と下極限
    pub fn ends(&self) -> Option<(End, End)> {
        let (a, b) = (self.0.end()?, self.1.end()?);
        let size = |e: End| match e {
            End::Up => f64::INFINITY,
            End::Down => f64::NEG_INFINITY,
            End::At(v) => v,
        };
        Some(if size(a) >= size(b) { (a, b) } else { (b, a) })
    }

    pub fn limit(&self) -> Option<Option<End>> {
        let (hi, lo) = self.ends()?;
        Some(match (hi, lo) {
            (End::At(a), End::At(b)) => ((a - b).abs() < 1e-9).then_some(hi),
            (a, b) => (a == b).then_some(hi),
        })
    }

    pub fn absolutely(&self) -> Option<bool> {
        match (self.0.summable(), self.1.summable()) {
            (Some(true), Some(true)) => Some(true),
            (Some(false), _) | (_, Some(false)) => Some(false),
            _ => None,
        }
    }

    /// 級数の行き先: 収束なら Ok、$\pm\infty$・振動
    pub fn converges(&self) -> Option<bool> {
        match self.limit()? {
            Some(End::At(v)) if v.abs() < 1e-12 => {}
            _ => return Some(false),
        }
        if self.absolutely() == Some(true) {
            return Some(true);
        }
        // となりの 2 つずつの和（項は 0 に近づく）
        self.0.add(&self.1.at(1.0, 1.0)?).summable()
    }

    /// 発散する級数の和が +∞ か −∞ か
    pub fn sum_sign(&self) -> Option<i8> {
        let (a, b) = (self.0.sign()?, self.1.sign()?);
        if a >= 0 && b >= 0 {
            return Some(1);
        }
        if a <= 0 && b <= 0 {
            return Some(-1);
        }
        let pair = self.0.add(&self.1.at(1.0, 1.0)?);
        // 交互の大きな項があれば、行き先は無い
        match self.limit()? {
            Some(End::At(v)) if v.abs() < 1e-12 => pair.sign(),
            _ => Some(0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn size(p: f64) -> Size {
        Size { p, ..ONE }
    }

    #[test]
    fn known_ends() {
        let n = Germ::index();
        // (1+1/n)^n → e
        let base = Germ::num(1.0).add(&Germ::term(size(-1.0), 1.0));
        let e = base.ln().unwrap().mul(&n).exp().unwrap();
        let Some(End::At(v)) = e.end() else { panic!("{e:?}") };
        assert!((v - std::f64::consts::E).abs() < 1e-9);
        // √(n+1) − √n は n^(−1/2)/2 の大きさ
        let d = n.at(1.0, 1.0).unwrap().pow(0.5).unwrap().add(&n.pow(0.5).unwrap().scale(-1.0));
        assert!(d.top().unwrap().cmp(&size(-0.5)) == Ordering::Equal && (d.terms[0].1 - 0.5).abs() < 1e-12);
    }

    #[test]
    fn alternating_series() {
        let t = |p: f64| Turns(Germ::term(size(p), 1.0), Germ::term(size(p), -1.0));
        assert_eq!((t(-0.5).converges(), t(-0.5).absolutely()), (Some(true), Some(false)));
        assert_eq!(t(0.0).converges(), Some(false));
        assert_eq!((t(-2.0).converges(), t(-2.0).absolutely()), (Some(true), Some(true)));
        // (−1)ⁿ/√n + 1/n は発散
        let sum = t(-0.5).two(&Turns::both(Germ::term(size(-1.0), 1.0)), |a, b| Some(a.add(b))).unwrap();
        assert_eq!(sum.converges(), Some(false));
    }
}
