//! 限られた区間の上の、1 変数の不等式 $\forall x\in(0,\frac\pi2)\ \sin x<x<\tan x$ を、区間を分けて。
//!
//! 両辺の差を $\frac ND$ の形にそろえ（$\tan$ は $\frac{\sin}{\cos}$ に）、$N$ と $D$ の符号を別々に示す。
//! 区間を半分ずつに分け、丸めの幅を入れた区間の計算（[`crate::interval::DecInterval`]）で、どの小さい区間でも符号が決まれば終わり。
//! 端で値が 0 になるとき（$\cos x$ の $\pm\frac\pi2$ など）は、端での導関数が $n-1$ 階まで**厳密に** 0 で、$n$ 階の導関数の符号が
//! 端の小さい区間の全部で決まれば、テイラーの定理からその区間の符号が決まる。示せたときだけ真と言う（示せなければ答えない）

use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::interval::{Dec, Interval};
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

/// 分ける小さい区間の数の上限
const MOST: usize = 6000;
/// 端で 0 になるとき、何階の導関数まで見るか
const ORDERS: usize = 6;

/// 示せたら真
pub(super) fn holds(f: &Formula, params: &Params) -> bool {
    let Formula::Quant { exists: false, var, range: Some(range), body } = f else { return false };
    let SetE::Interval { lo, hi, lo_open, hi_open } = &**range else { return false };
    let mut rows = Vec::new();
    if gaps(body, &mut rows).is_none() || rows.is_empty() {
        return false;
    }
    let ends = [(lo, *lo_open), (hi, *hi_open)];
    let Some(enclosed) = ends.iter().map(|e| number(e.0, params)).collect::<Option<Vec<_>>>() else { return false };
    if !(enclosed[0].hi < enclosed[1].lo) {
        return false;
    }
    rows.iter().all(|(gap, strict)| {
        let Some(e) = opened(gap, var, params) else { return false };
        let place = Place { var, ends, enclosed: [enclosed[0], enclosed[1]], params };
        let (n, d) = fraction(&e);
        // 端で 0 になってよいのは、端が入らないか、≦ のとき
        match (place.sign(&n, !strict), d.as_ref().map(|d| place.sign(d, false))) {
            (Some(up), None) => up,
            (Some(up), Some(Some(below))) => up == below,
            _ => false,
        }
    })
}

/// 両辺の差（正のとき成り立つ向き）と、狭い不等式か
fn gaps(f: &Formula, out: &mut Vec<(Expr, bool)>) -> Option<()> {
    match f {
        Formula::And(v) => v.iter().try_for_each(|g| gaps(g, out)),
        Formula::Chain(Chain { exprs, rels, .. }) => {
            for (k, r) in rels.iter().enumerate() {
                let (a, b) = (exprs[k].clone(), exprs[k + 1].clone());
                let (large, small) = match r {
                    Rel::Eq => return None,
                    Rel::Lt | Rel::Le => (b, a),
                    Rel::Gt | Rel::Ge => (a, b),
                };
                out.push((bin(BinOp::Sub, large, small), matches!(r, Rel::Lt | Rel::Gt)));
            }
            Some(())
        }
        _ => None,
    }
}

fn bin(o: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(o, Box::new(a), Box::new(b))
}

/// 端の値を囲う幅
fn number(e: &Expr, params: &Params) -> Option<Interval> {
    let e = crate::expand::isolated(|| crate::expand::expand(e, params)).ok()?;
    if !super::literal::faithful(&e) {
        return None;
    }
    let v = Program::compile_with(&e, &[], params).ok().filter(Program::supports_interval)?.eval_interval_dec(&[]);
    (v.dec >= Dec::Def && !v.is_empty() && v.lo.is_finite() && v.hi.is_finite()).then_some(Interval { lo: v.lo, hi: v.hi })
}

fn opened(e: &Expr, var: &str, params: &Params) -> Option<Expr> {
    let mut near = params.clone();
    near.remove(var);
    let e = crate::expand::isolated(|| crate::expand::expand(e, &near)).ok()?;
    let mut used = Vec::new();
    e.collect_vars(&mut used);
    (used.iter().all(|v| v == var || near.contains_key(v)) && super::literal::faithful(&e)).then(|| super::monotone::exponentials(&e))
}

/// 分子と分母（分母が無ければ `None`）
fn fraction(e: &Expr) -> (Expr, Option<Expr>) {
    let times = |a: Expr, b: &Option<Expr>| b.as_ref().map_or(a.clone(), |b| bin(BinOp::Mul, a, b.clone()));
    let both = |a: &Option<Expr>, b: &Option<Expr>| match (a, b) {
        (Some(a), Some(b)) => Some(if a == b { a.clone() } else { bin(BinOp::Mul, a.clone(), b.clone()) }),
        (a, b) => a.clone().or(b.clone()),
    };
    match e {
        Expr::Neg(a) => {
            let (n, d) = fraction(a);
            (Expr::Neg(Box::new(n)), d)
        }
        Expr::Bin(o @ (BinOp::Add | BinOp::Sub), a, b) => {
            let ((n, d), (m, c)) = (fraction(a), fraction(b));
            if d == c {
                return (bin(*o, n, m), d);
            }
            (bin(*o, times(n, &c), times(m, &d)), both(&d, &c))
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let ((n, d), (m, c)) = (fraction(a), fraction(b));
            (bin(BinOp::Mul, n, m), if d.is_some() && d == c { d.map(|d| bin(BinOp::Mul, d.clone(), d)) } else { both(&d, &c) })
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let ((n, d), (m, c)) = (fraction(a), fraction(b));
            (times(n, &c), Some(times(m, &d)))
        }
        Expr::Call(Func::Tan, a) => (Expr::Call(Func::Sin, a.clone()), Some(Expr::Call(Func::Cos, a.clone()))),
        e => (e.clone(), None),
    }
}

struct Place<'a> {
    var: &'a str,
    /// 端の式と、入らない端か
    ends: [(&'a Expr, bool); 2],
    enclosed: [Interval; 2],
    params: &'a Params,
}

impl Place<'_> {
    fn program(&self, e: &Expr) -> Option<Program> {
        let mut near = self.params.clone();
        near.remove(self.var);
        Program::compile_with(e, &[self.var], &near).ok().filter(Program::supports_interval)
    }

    /// 範囲の全部で符号が 1 つに決まれば、正か。`touch` なら、入っている端で 0 になってもよい
    fn sign(&self, e: &Expr, touch: bool) -> Option<bool> {
        let p = self.program(e)?;
        let of = |p: &Program, a: f64, b: f64| {
            let v = p.eval_interval_dec(&[Interval { lo: a, hi: b }]);
            if v.dec < Dec::Def || v.is_empty() {
                None
            } else if v.lo > 0.0 {
                Some(true)
            } else if v.hi < 0.0 {
                Some(false)
            } else {
                None
            }
        };
        let (from, to) = (self.enclosed[0].lo, self.enclosed[1].hi);
        let middle = 0.5 * (from + to);
        let up = of(&p, middle, middle)?;
        // 端の近くの、端から決まる区間（n 階の導関数の符号から）
        let near = [0, 1].map(|k| self.near_end(e, k, touch, up, &of));
        let (from, to) = (near[0].unwrap_or(from), near[1].unwrap_or(to));
        let mut rest = vec![(from, to)];
        let mut seen = 0;
        while let Some((a, b)) = rest.pop() {
            seen += 1;
            if seen > MOST {
                return None;
            }
            match of(&p, a, b) {
                Some(s) if s == up => {}
                Some(_) => return None,
                None => {
                    let m = 0.5 * (a + b);
                    if b - a <= 1e-9 * (to - from).abs() || m <= a || m >= b {
                        return None;
                    }
                    rest.extend([(m, b), (a, m)]);
                }
            }
        }
        Some(up)
    }

    /// `k` 番目の端で値が 0 のとき、端の近くで符号が `up` と決まる区間の、内側の端
    fn near_end(&self, e: &Expr, k: usize, touch: bool, up: bool, of: &dyn Fn(&Program, f64, f64) -> Option<bool>) -> Option<f64> {
        let (end, open) = self.ends[k];
        if !open && !touch {
            return None;
        }
        let mut d = e.clone();
        for n in 1..=ORDERS {
            if !self.vanishes(&d, end) {
                return None;
            }
            d = crate::diff::diff(&d, self.var).ok()?;
            let p = self.program(&d)?;
            let width = self.enclosed[1].hi - self.enclosed[0].lo;
            // 右の端では、奇数階の導関数の符号が逆に効く
            let want = if k == 1 && n % 2 == 1 { !up } else { up };
            let found = (2..=20).find_map(|j| {
                let step = width * 0.5f64.powi(j);
                let (a, b) = if k == 0 { (self.enclosed[0].lo, self.enclosed[0].hi + step) } else { (self.enclosed[1].lo - step, self.enclosed[1].hi) };
                (of(&p, a, b) == Some(want)).then_some(if k == 0 { b } else { a })
            });
            if found.is_some() {
                return found;
            }
        }
        None
    }

    /// 端での値が、厳密に 0 か
    fn vanishes(&self, e: &Expr, end: &Expr) -> bool {
        let at = e.substitute(&|n: &str| (n == self.var).then(|| end.clone()));
        crate::exact::with_work_limit(100_000, || {
            let defs = crate::expand::current_defs();
            let t = crate::exact::convert::Converter::new(&defs, self.params).term_with(Vec::new(), &at).ok()?;
            crate::exact::ball::is_zero(&t, &mut Vec::new())
        })
        .0
            == Some(true)
    }
}
