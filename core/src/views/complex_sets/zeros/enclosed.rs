//! 条件が囲む範囲の中の、方程式の解の全部（$\{z\in\mathbb C\mid e^z=1,\ \lvert\operatorname{Im}z\rvert\le10\}$・$\{z\mid e^z=z+2,\ |z|<20\}$）。
//!
//! 1. ほかの条件から、z の入る長方形を読む（$|z-c|\le R$・$a\le\operatorname{Re}z\le b$・$|\operatorname{Im}z|<c$。端の無い側は無限大）
//! 2. $w=e^{\alpha z}$ の分数式なら、解は 1 周期の解を周期だけずらしたもので全部（[`super::waves`]）。長方形に入る番号を全部並べる
//! 3. そうでない正則な式は、長方形が有限のとき、中を探し、縁を 1 周する偏角の変化から数えた個数と合えば全部とする

use super::waves::Wave;
use super::{Root, Unknown, C, ZERO};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};

/// 並べる解の数の上限（これより多ければ、見えている範囲の道へ）
const MOST: f64 = 20_000.0;

/// z の実部・虚部の範囲 `[x0, x1, y0, y1]`
pub(super) type Frame = [f64; 4];

impl Unknown {
    /// 条件が囲む範囲。条件を満たす z は、必ずこの中にある
    pub(super) fn frame(&self, conds: &[&Formula], params: &Params) -> Frame {
        let mut b = [f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY];
        for f in conds.iter().flat_map(|f| crate::logic::conjuncts(f)) {
            match f {
                Formula::Chain(Chain { exprs, rels, .. }) => {
                    for (w, r) in exprs.windows(2).zip(rels) {
                        let (low, high) = match r {
                            Rel::Le | Rel::Lt => (&w[0], &w[1]),
                            Rel::Ge | Rel::Gt => (&w[1], &w[0]),
                            Rel::Eq => {
                                self.narrow(&mut b, &w[1], &w[0], params);
                                (&w[0], &w[1])
                            }
                        };
                        self.narrow(&mut b, low, high, params);
                    }
                }
                Formula::In(p, SetE::Interval { lo, hi, .. }) => {
                    self.narrow(&mut b, lo, p, params);
                    self.narrow(&mut b, p, hi, params);
                }
                _ => {}
            }
        }
        b
    }

    /// `low ≤ high` の片方が数なら、範囲を狭める
    fn narrow(&self, b: &mut Frame, low: &Expr, high: &Expr, params: &Params) {
        let number = |e: &Expr| {
            let e = crate::expand::expand(e, params).ok()?;
            let v = (!self.uses(&e)).then(|| self.value(&e, ZERO, params)).flatten()?;
            (v.im == 0.0 && v.re.is_finite()).then_some(v.re)
        };
        if let Some(r) = number(high) {
            if let Ok(e) = crate::expand::expand(low, params) {
                self.below(b, &e, r, params);
            }
        } else if let Some(r) = number(low) {
            // −high ≤ −r
            if let Some([p, q, c]) = crate::expand::expand(high, params).ok().and_then(|e| self.linear(&e, params)) {
                self.half(b, [-p, -q, -c], -r);
            }
        }
    }

    /// `e ≤ r`
    fn below(&self, b: &mut Frame, e: &Expr, r: f64, params: &Params) {
        match e {
            Expr::Call(Func::Abs, v) if v.len() == 1 => {
                if let Some(l) = self.linear(&v[0], params) {
                    disc(b, l, r);
                }
            }
            // 2 乗の和 ≤ r は、どの項も r 以下
            Expr::Bin(BinOp::Add, p, q) if never_negative(p) && never_negative(q) => {
                self.below(b, p, r, params);
                self.below(b, q, r, params);
            }
            Expr::Bin(BinOp::Pow, a, n) if matches!(**n, Expr::Num(n) if n == 2.0) && r >= 0.0 => {
                if let Expr::Call(Func::Abs, _) = &**a {
                    self.below(b, a, r.sqrt(), params);
                } else if let Some(l) = self.linear(a, params).filter(|l| l.iter().all(|c| c.im == 0.0)) {
                    disc(b, l, r.sqrt());
                }
            }
            _ => {
                if let Some(l) = self.linear(e, params) {
                    self.half(b, l, r);
                }
            }
        }
    }

    /// $px+qy+c\le r$（p か q が 0 のときだけ）
    fn half(&self, b: &mut Frame, [p, q, c]: [C; 3], r: f64) {
        if [p, q, c].iter().any(|v| v.im != 0.0) {
            return;
        }
        let (k, at) = match (p.re == 0.0, q.re == 0.0) {
            (false, true) => (p.re, 0),
            (true, false) => (q.re, 2),
            _ => return,
        };
        let end = (r - c.re) / k;
        if k > 0.0 {
            b[at + 1] = b[at + 1].min(end);
        } else {
            b[at] = b[at].max(end);
        }
    }

    /// x・y の 1 次式 $px+qy+c$ の係数
    fn linear(&self, e: &Expr, params: &Params) -> Option<[C; 3]> {
        fn flat(z: &Unknown, e: &Expr) -> bool {
            match e {
                _ if !z.uses(e) => true,
                Expr::Var(_) => true,
                Expr::Neg(a) => flat(z, a),
                Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => flat(z, a) && flat(z, b),
                Expr::Bin(BinOp::Mul, a, b) => (!z.uses(a) || !z.uses(b)) && flat(z, a) && flat(z, b),
                Expr::Bin(BinOp::Div, a, b) => !z.uses(b) && flat(z, a),
                _ => false,
            }
        }
        if !flat(self, e) {
            return None;
        }
        let at = |v: C| self.value(e, v, params).filter(|v| v.re.is_finite() && v.im.is_finite());
        let c = at(ZERO)?;
        Some([at(C::new(1.0, 0.0))? - c, at(C::new(0.0, 1.0))? - c, c])
    }

    /// 範囲の中の解の全部。言い切れなければ None
    pub(super) fn enclosed(&self, d: &Expr, frame: Frame, params: &Params) -> Option<Vec<Root>> {
        let slack = |v: f64| 1e-6 * (1.0 + v.abs());
        let wide = [frame[0] - slack(frame[0]), frame[1] + slack(frame[1]), frame[2] - slack(frame[2]), frame[3] + slack(frame[3])];
        if wide[0] > wide[1] || wide[2] > wide[3] {
            return Some(Vec::new());
        }
        let found = if let Some(v) = self.repeated(d, wide, params) {
            v
        } else {
            if !self.holomorphic(d, false) || !frame.iter().all(|v| v.is_finite()) {
                return None;
            }
            let (v, whole) = self.hunt(d, wide, params)?;
            if !whole {
                return None;
            }
            crate::expand::add_note("個数は、範囲の縁を 1 周する偏角の変化から数えた数と合う（数値）");
            v
        };
        Some(found.into_iter().map(|z| self.exact(d, z, params).unwrap_or(Root { at: super::tidy(z), text: None, exact: None })).collect())
    }

    /// 周期で並ぶ解のうち、範囲に入るもの
    fn repeated(&self, d: &Expr, b: Frame, params: &Params) -> Option<Vec<C>> {
        if !self.holomorphic(d, true) {
            return None;
        }
        // 正則な式は x + iy だけで決まるので、y = 0 と置いた式の x を z と読む
        let d = d.substitute(&|n: &str| (n == self.im).then_some(Expr::Num(0.0)));
        let (roots, period) = Wave::of(&self.re, d, params)?;
        let mut out: Vec<C> = Vec::new();
        for z in roots {
            let (mut low, mut high) = (f64::NEG_INFINITY, f64::INFINITY);
            let mut never = false;
            for (at, step, x0, x1) in [(z.re, period.re, b[0], b[1]), (z.im, period.im, b[2], b[3])] {
                if step.abs() <= 1e-12 * period.norm() {
                    never |= at < x0 || at > x1;
                    continue;
                }
                let (p, q) = ((x0 - at) / step, (x1 - at) / step);
                (low, high) = (low.max(p.min(q)), high.min(p.max(q)));
            }
            if never || low > high {
                continue;
            }
            if !(high - low <= MOST) {
                return None;
            }
            let mut m = low.ceil();
            while m <= high {
                let v = z + period * m;
                if out.iter().all(|w| (w - v).norm() > 1e-9 * (1.0 + v.norm())) {
                    out.push(v);
                }
                m += 1.0;
            }
        }
        Some(out)
    }

    /// z = x + iy だけで書いた、正則な式か。`poles` なら、分母・tan も
    fn holomorphic(&self, e: &Expr, poles: bool) -> bool {
        use Func::*;
        let go = |e: &Expr| self.holomorphic(e, poles);
        if self.is_z(e) || !self.uses(e) {
            return true;
        }
        match e {
            Expr::Neg(a) => go(a),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => go(a) && go(b),
            Expr::Bin(BinOp::Div, a, b) => go(a) && (poles || !self.uses(b)) && go(b),
            Expr::Bin(BinOp::Pow, a, b) if matches!(**a, Expr::Const(Constant::E)) => go(b),
            Expr::Bin(BinOp::Pow, a, b) => go(a) && matches!(**b, Expr::Num(n) if n.fract() == 0.0 && n >= 0.0),
            Expr::Call(Exp | Sin | Cos | Sinh | Cosh, v) => v.iter().all(go),
            Expr::Call(Tan | Tanh, v) => poles && v.iter().all(go),
            _ => false,
        }
    }
}

fn never_negative(e: &Expr) -> bool {
    match e {
        Expr::Call(Func::Abs, _) => true,
        Expr::Bin(BinOp::Pow, _, n) => matches!(**n, Expr::Num(n) if n == 2.0),
        Expr::Bin(BinOp::Add, a, b) => never_negative(a) && never_negative(b),
        _ => false,
    }
}

/// $|px+qy+c|\le r$（p・q・c は複素数）を囲む長方形で狭める
fn disc(b: &mut Frame, [p, q, c]: [C; 3], r: f64) {
    let mut cut = |at: usize, middle: f64, half: f64| {
        if middle.is_finite() && half.is_finite() {
            b[at] = b[at].max(middle - half);
            b[at + 1] = b[at + 1].min(middle + half);
        }
    };
    let size = p.norm().max(q.norm());
    if size == 0.0 {
        return;
    }
    if q.norm() <= 1e-12 * size {
        cut(0, -(c / p).re, r / p.norm());
    } else if p.norm() <= 1e-12 * size {
        cut(2, -(c / q).re, r / q.norm());
    } else {
        let det = p.re * q.im - p.im * q.re;
        if det.abs() > 1e-9 * p.norm() * q.norm() {
            cut(0, (-c.re * q.im + c.im * q.re) / det, r * q.norm() / det.abs());
            cut(2, (c.re * p.im - c.im * p.re) / det, r * p.norm() / det.abs());
        }
    }
}
