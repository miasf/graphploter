//! 大きさの決まった文字の、大きさの不等式: 円 $\lvert z\rvert=\rho$・円板 $\lvert z\rvert<\rho$ の上の $\lvert z^5+1\rvert<\lvert3z\rvert$（ルーシェの定理）、
//! $\lvert z\rvert=\lvert w\rvert=1$ の下の $\lvert z+w\rvert\le2$、$\lvert z\rvert,\lvert w\rvert<1$ の下の $\lvert zw\rvert<1$。
//!
//! 多項式 $p=\sum_kc_km_k$（$m_k$ は単項式）は、三角不等式で $2\max_k\lvert c_km_k\rvert-\sum_k\lvert c_km_k\rvert\le\lvert p\rvert\le\sum_k\lvert c_km_k\rvert$。
//! 端が等しいときは、計算が整数だけで済んだもの（丸めが無い）だけを使う

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::{Ask, Sign};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use num_complex::Complex64 as C;

/// 文字の大きさの上の端と、円の上か（偽なら、端を含まない円板 `open` か、含む円板）
struct Size {
    top: f64,
    edge: bool,
    open: bool,
    /// 円の外 $\lvert z\rvert>\rho$・$\ge\rho$ か（`top` は下の端）
    far: bool,
}

struct Sizes(BTreeMap<String, Size>);

/// 単項式（文字と指数。$\bar z$ も $z$ と同じ大きさなので、`z~` と分けて数える）ごとの係数
type Terms = BTreeMap<BTreeMap<String, u32>, C>;

/// 値の範囲。`open` は、上の端の値を取らないとき
#[derive(Clone, Copy)]
struct Range {
    lo: f64,
    hi: f64,
    open: bool,
    /// 下の端の値を取らないとき
    above: bool,
}

impl Range {
    fn point(v: f64) -> Range {
        Range { lo: v, hi: v, open: false, above: false }
    }
}

impl Sizes {
    fn read(ask: &Ask) -> Option<Sizes> {
        let mut out = BTreeMap::new();
        // |z| = |w| = 1 は、|z| = |w| と |w| = 1
        for _ in 0..3 {
            for a in &ask.given {
                let turned = match a.sign {
                    Sign::Gt => Sign::Lt,
                    Sign::Ge => Sign::Le,
                    Sign::Eq => Sign::Eq,
                    Sign::Lt => Sign::Gt,
                    Sign::Le => Sign::Ge,
                    Sign::Ne => Sign::Ne,
                };
                for (l, r, sign) in [(&a.l, &a.r, a.sign), (&a.r, &a.l, turned)] {
                    let Expr::Call(Func::Abs, u) = l else { continue };
                    let Expr::Var(n) = &u[0] else { continue };
                    let top = match r {
                        Expr::Num(v) if *v > 0.0 => *v,
                        Expr::Call(Func::Abs, w) => match &w[0] {
                            Expr::Var(m) if sign == Sign::Eq => match out.get(m) {
                                Some(Size { top, edge: true, .. }) => *top,
                                _ => continue,
                            },
                            _ => continue,
                        },
                        _ => continue,
                    };
                    if matches!(sign, Sign::Eq | Sign::Lt | Sign::Le) {
                        out.entry(n.clone()).or_insert(Size { top, edge: sign == Sign::Eq, open: sign == Sign::Lt, far: false });
                    } else if matches!(sign, Sign::Gt | Sign::Ge) && !out.contains_key(n) {
                        out.insert(n.clone(), Size { top, edge: false, open: sign == Sign::Gt, far: true });
                    }
                }
            }
        }
        (!out.is_empty()).then_some(Sizes(out))
    }

    /// 文字の多項式
    fn terms(&self, e: &Expr, turned: bool) -> Option<Terms> {
        let go = |e: &Expr| self.terms(e, turned);
        let number = |c: C| Terms::from([(BTreeMap::new(), if turned { c.conj() } else { c })]);
        let times = |a: &Terms, b: &Terms| {
            let mut out = Terms::new();
            for (p, x) in a {
                for (q, y) in b {
                    let mut key = p.clone();
                    q.iter().for_each(|(n, k)| *key.entry(n.clone()).or_insert(0) += k);
                    *out.entry(key).or_default() += x * y;
                }
            }
            out
        };
        let out = match e {
            Expr::Num(v) => number(C::new(*v, 0.0)),
            Expr::Const(Constant::I) => number(C::new(0.0, 1.0)),
            Expr::Const(Constant::Pi) => number(C::new(std::f64::consts::PI, 0.0)),
            Expr::Const(Constant::E) => number(C::new(std::f64::consts::E, 0.0)),
            Expr::Var(n) => {
                self.0.get(n)?;
                Terms::from([(BTreeMap::from([(if turned { format!("{n}~") } else { n.clone() }, 1)]), C::new(1.0, 0.0))])
            }
            Expr::Call(Func::Conj, a) => self.terms(&a[0], !turned)?,
            Expr::Neg(a) => go(a)?.into_iter().map(|(k, c)| (k, -c)).collect_tree(),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let mut out = go(a)?;
                let sign = if *op == BinOp::Add { 1.0 } else { -1.0 };
                go(b)?.into_iter().for_each(|(k, c)| *out.entry(k).or_default() += c * sign);
                out
            }
            Expr::Bin(BinOp::Mul, a, b) => times(&go(a)?, &go(b)?),
            Expr::Bin(BinOp::Div, a, b) => {
                let b = go(b)?;
                let (Some(c), 1) = (b.get(&BTreeMap::new()), b.len()) else { return None };
                go(a)?.into_iter().map(|(k, x)| (k, x / c)).collect_tree()
            }
            Expr::Bin(BinOp::Pow, a, k) => {
                let Expr::Num(k) = **k else { return None };
                if k < 0.0 || k.fract() != 0.0 || k > 60.0 {
                    return None;
                }
                let a = go(a)?;
                (0..k as usize).fold(Terms::from([(BTreeMap::new(), C::new(1.0, 0.0))]), |p, _| times(&p, &a))
            }
            _ => return None,
        };
        (out.len() <= 200).then(|| out.into_iter().filter(|(_, c)| *c != C::new(0.0, 0.0)).collect_tree())
    }

    /// $\lvert u\rvert$ の範囲
    fn size(&self, u: &Expr) -> Option<Range> {
        if let Some(all) = self.terms(u, false) {
            if all.keys().flat_map(|k| k.keys()).any(|n| self.0.get(n.trim_end_matches('~')).is_some_and(|s| s.far)) {
                return self.outside(&all);
            }
            let (mut sum, mut top, mut open) = (0.0, 0.0f64, false);
            for (key, c) in &all {
                let of = |n: &String| self.0.get(n.trim_end_matches('~'));
                // 実数・虚数の係数の大きさは、丸めない
                let size = if c.im == 0.0 { c.re.abs() } else if c.re == 0.0 { c.im.abs() } else { c.norm() };
                let v = key.iter().try_fold(size, |v, (n, k)| Some(v * of(n)?.top.powi(*k as i32)))?;
                sum += v;
                open = open || key.keys().any(|n| of(n).is_some_and(|s| s.open));
                // 円板の中では、下から押さえられるのは定数の項だけ
                if key.keys().all(|n| of(n).is_some_and(|s| s.edge)) {
                    top = top.max(v);
                }
            }
            return Some(Range { lo: (2.0 * top - sum).max(0.0), hi: sum, open, above: false });
        }
        match u {
            Expr::Neg(a) => self.size(a),
            Expr::Call(Func::Conj | Func::Abs, a) => self.size(&a[0]),
            Expr::Bin(BinOp::Mul, a, b) => {
                let (a, b) = (self.size(a)?, self.size(b)?);
                Some(Range { lo: a.lo * b.lo, hi: a.hi * b.hi, open: false, above: false })
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let (a, b) = (self.size(a)?, self.size(b)?);
                (b.lo > 0.0).then(|| Range { lo: a.lo / b.hi, hi: a.hi / b.lo, open: b.above && a.hi > 0.0, above: false })
            }
            Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => {
                let (a, b) = (self.size(a)?, self.size(b)?);
                Some(Range { lo: (a.lo - b.hi).max(b.lo - a.hi).max(0.0), hi: a.hi + b.hi, open: false, above: false })
            }
            // |e^u| = e^{Re u}
            Expr::Bin(BinOp::Pow, e, k) if matches!(**e, Expr::Const(Constant::E)) => {
                let k = self.size(k)?;
                Some(Range { lo: (-k.hi).exp(), hi: k.hi.exp(), open: false, above: false })
            }
            _ => None,
        }
    }

    /// 円の外の多項式（文字 1 つ）: $\lvert z\rvert^{-n}\lvert p(z)\rvert\ge\lvert c_n\rvert-\sum_{k<n}\lvert c_k\rvert\lvert z\rvert^{k-n}$ は、$\lvert z\rvert$ とともに増える
    fn outside(&self, all: &Terms) -> Option<Range> {
        let mut parts: Vec<(u32, f64)> = Vec::new();
        let mut name: Option<&str> = None;
        for (key, c) in all {
            let mut degree = 0;
            for (n, k) in key {
                let n = n.trim_end_matches('~');
                if name.is_some_and(|m| m != n) {
                    return None;
                }
                name = Some(n);
                degree += k;
            }
            parts.push((degree, if c.im == 0.0 { c.re.abs() } else if c.re == 0.0 { c.im.abs() } else { c.norm() }));
        }
        let s = self.0.get(name?)?;
        let n = parts.iter().map(|p| p.0).max()?;
        let lead: Vec<&(u32, f64)> = parts.iter().filter(|p| p.0 == n).collect();
        let [(_, c)] = lead.as_slice() else { return None };
        let rest: f64 = parts.iter().filter(|p| p.0 < n).map(|(k, c)| c * s.top.powi(*k as i32)).sum();
        let lo = c * s.top.powi(n as i32) - rest;
        Some(Range { lo: lo.max(0.0), hi: f64::INFINITY, open: false, above: s.open && lo >= 0.0 })
    }

    /// 実数の式の範囲
    fn range(&self, e: &Expr) -> Option<Range> {
        let go = |e: &Expr| self.range(e);
        let closed = |lo: f64, hi: f64| Range { lo, hi, open: false, above: false };
        Some(match e {
            Expr::Num(v) => Range::point(*v),
            Expr::Const(Constant::Pi) => Range::point(std::f64::consts::PI),
            Expr::Const(Constant::E) => Range::point(std::f64::consts::E),
            Expr::Neg(a) => {
                let a = go(a)?;
                closed(-a.hi, -a.lo)
            }
            Expr::Call(Func::Abs, a) => self.size(&a[0])?,
            Expr::Call(Func::Re | Func::Im, a) => {
                let a = self.size(&a[0])?;
                Range { lo: -a.hi, above: false, ..a }
            }
            Expr::Bin(BinOp::Add, a, b) => {
                let (a, b) = (go(a)?, go(b)?);
                Range { lo: a.lo + b.lo, hi: a.hi + b.hi, open: a.open || b.open, above: a.above || b.above }
            }
            Expr::Bin(BinOp::Sub, a, b) => {
                let (a, b) = (go(a)?, go(b)?);
                closed(a.lo - b.hi, a.hi - b.lo)
            }
            Expr::Bin(BinOp::Mul | BinOp::Div, a, b) => {
                let (a, mut b) = (go(a)?, go(b)?);
                if matches!(e, Expr::Bin(BinOp::Div, ..)) {
                    if b.lo <= 0.0 {
                        return None;
                    }
                    b = closed(1.0 / b.hi, 1.0 / b.lo);
                }
                let all = [a.lo * b.lo, a.lo * b.hi, a.hi * b.lo, a.hi * b.hi];
                closed(all.iter().copied().fold(f64::INFINITY, f64::min), all.iter().copied().fold(f64::NEG_INFINITY, f64::max))
            }
            Expr::Bin(BinOp::Pow, a, k) => {
                let Expr::Num(k) = **k else { return None };
                let a = go(a)?;
                if a.lo < 0.0 || k < 1.0 || k.fract() != 0.0 || k > 60.0 {
                    return None;
                }
                Range { lo: a.lo.powi(k as i32), hi: a.hi.powi(k as i32), open: a.open, above: a.above }
            }
            _ => return None,
        })
    }
}

pub(super) fn proved(ask: &Ask) -> Option<String> {
    if ask.claim.iter().any(|a| matches!(a.sign, Sign::Eq | Sign::Ne)) {
        return None;
    }
    let sizes = Sizes::read(ask)?;
    let mut said = Vec::new();
    for a in &ask.claim {
        let (small, large) = match a.sign {
            Sign::Lt | Sign::Le => (&a.l, &a.r),
            _ => (&a.r, &a.l),
        };
        let strict = matches!(a.sign, Sign::Lt | Sign::Gt);
        let (up, large) = (sizes.range(small)?, sizes.range(large)?);
        let low = large.lo;
        let margin = 1e-9 * (1.0 + up.hi.abs() + low.abs());
        // 端の等しい不等式は、整数どうしのときだけ
        let touching = up.hi == low && low.fract() == 0.0 && low.abs() < 1e15 && (!strict || up.open || large.above);
        if !(up.hi < low - margin || touching) {
            return None;
        }
        let n = |v: f64| crate::critical::num_text((v * 1e4).round() / 1e4);
        said.push(format!("小さい側は {} {}、大きい側は {} 以上", n(up.hi), if up.open { "より小さく" } else { "以下" }, n(low)));
    }
    Some(format!("三角不等式で、{}", said.join("。")))
}
