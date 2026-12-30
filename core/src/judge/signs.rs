//! 1 変数の不等式 $\forall x\in I\ F(x)\ge0$（$>0$）を、$F$ の零点を漏れなく出して決める。
//!
//! 連続な $F$ の符号は、隣り合う零点の間で変わらない。[`super::real_zeros`] で零点の全部を出し、間ごとに 1 点の符号を
//! 丸めを入れた計算で見れば、範囲の全部で決まる。$x-\frac{x^3}6\le\sin x$（$x\ge0$）のように、端で高い次数まで接するものも
//!
//! - $|A|\le B$ は $-B\le A\le B$ に開く
//! - $|x|$ は、$x\ge0$ の側と $x\le0$ の側（$x$ を $-x$ に替えて $x\ge0$ へ）に分ける
//! - 零点を数えられないとき（$1-x\ln(1+\frac1x)$ は $x\to\infty$ で 0 に近づく）は、$F$ が端へ向かって減っていき、その端での極限が
//!   0 以上なら $F>0$（増えていくなら、もう一方の端で）。$F'$ の符号も、同じ方法で決める
//! - $A^B<C$ で A が動くときは、両辺が正なら対数で比べる
//! - $\forall n\in\mathbb N$ の文は、実数の $x\ge1$ で真なら真。実数で偽でも、何も言わない
//! - $F$ が範囲のどこでも微分できると形から分かるときだけ使う（飛びや切れ目では、零点が無くても符号が変わる）

use super::calculus::toward;
use super::crossing::{ends, opened};
use super::monotone::{exponentials, quant, smooth, told};
use crate::eval::{Params, Program};
use crate::exact::limit::Lim;
use crate::functions::Func;
use crate::interval::{Dec, Interval};
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

/// 答えと、偽のときの反例
pub(super) type Found = (bool, Option<f64>);

pub(super) const LEVEL: &str = "両辺の差の微分がどこでも 0 で、1 点での差が 0 であることを確かめました";
const COUNTED: &str = "両辺の差が 0 になる点を漏れなく求め、その間の符号を、丸めを入れた区間の計算で確かめました";
const SETTLED: &str = "両辺の差（累乗なら対数の差）が範囲全体で単調で、端での極限が 0 以上であることを確かめました";

/// 導関数の符号を、端での極限で決めるときの、くり返しの深さ
const DEEP: usize = 3;

/// 小さい側 ≤ 大きい側（`strict` なら <）
struct Row {
    low: Expr,
    high: Expr,
    strict: bool,
}

impl Row {
    fn gap(&self) -> Expr {
        bin(BinOp::Sub, self.high.clone(), self.low.clone())
    }
}

/// 逆三角関数を含む等式だけ、反例を探す長い道より先に見る
pub(super) fn constant(f: &Formula, params: &Params) -> bool {
    let Formula::Quant { exists: false, var, range, body } = f else { return false };
    let Formula::Chain(Chain { exprs, .. }) = &**body else { return false };
    let turned = std::cell::Cell::new(false);
    for e in exprs {
        let _ = e.rewrite(&|x| {
            turned.set(turned.get() || matches!(x, Expr::Call(Func::Atan | Func::Asin | Func::Acos, _)));
            None
        });
    }
    turned.get() && level(body, var, range.as_deref(), params)
}

/// 変数の名前・答え・確かめ方
pub(super) fn decide(f: &Formula, params: &Params) -> Option<(String, Found, &'static str)> {
    let f = &super::induction::unfolded(f);
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    if level(body, var, range.as_deref(), params) {
        return Some((var.clone(), (true, None), LEVEL));
    }
    let mut rows = Vec::new();
    read(body, &mut rows)?;
    if rows.is_empty() || !rows.iter().any(|r| r.gap().uses_var(var)) {
        return None;
    }
    // 番号の文は、実数の x ≥ 1 で
    let natural = matches!(range.as_deref(), Some(SetE::Numbers('ℕ')));
    let range = if natural { Some(from(1.0)?) } else { range.as_deref().cloned() };
    let mut why = COUNTED;
    for r in &rows {
        for (f, range, back) in halves(&r.gap(), var, range.as_ref(), params)? {
            let range = range.as_ref();
            let (t, at) = one(&f, r.strict, var, range, params)
                .or_else(|| apart(&f, r.strict, var, range, params))
                .or_else(|| {
                    let sure = settles(&f, r.strict, var, range, params, DEEP)
                        // x を −x に置いた側では、元の両辺とは式が違う
                        || !back && logs(r, var, range, params).is_some_and(|g| settles(&g, r.strict, var, range, params, DEEP));
                    sure.then(|| {
                        why = SETTLED;
                        (true, None)
                    })
                })?;
            if !t {
                return (!natural).then(|| (var.clone(), (false, at.map(|x| if back { -x } else { x })), COUNTED));
            }
        }
    }
    Some((var.clone(), (true, None), why))
}

/// 等式 $F=G$ の差が、1 つの区間で定数 0 か（$\arctan x+\arctan\frac1x=\frac\pi2$、$x>0$）。閉じた端では、値を別に確かめる
fn level(body: &Formula, var: &str, range: Option<&SetE>, params: &Params) -> bool {
    let go = || -> Option<bool> {
        let Formula::Chain(Chain { exprs, rels, .. }) = body else { return None };
        let ([l, r], [Rel::Eq]) = (exprs.as_slice(), rels.as_slice()) else { return None };
        let gap = exponentials(&opened(&bin(BinOp::Sub, l.clone(), r.clone()), var, params)?);
        let (inside, at, ends) = match range {
            None | Some(SetE::Numbers('ℝ')) => (None, Expr::Num(0.0), Vec::new()),
            Some(SetE::Interval { lo, hi, lo_open, hi_open }) => {
                let two = |a: Expr| bin(BinOp::Div, a, Expr::Num(2.0));
                let at = match (lo.infinity_sign(), hi.infinity_sign()) {
                    (None, None) => two(bin(BinOp::Add, lo.clone(), hi.clone())),
                    (None, _) => bin(BinOp::Add, lo.clone(), Expr::Num(1.0)),
                    (_, None) => bin(BinOp::Sub, hi.clone(), Expr::Num(1.0)),
                    _ => Expr::Num(0.0),
                };
                let ends = [(lo, lo_open), (hi, hi_open)].into_iter().filter(|e| !e.1).map(|e| e.0.clone()).collect();
                (Some(SetE::Interval { lo: lo.clone(), hi: hi.clone(), lo_open: true, hi_open: true }), at, ends)
            }
            _ => return None,
        };
        let zero = |x: &Expr| crate::belongs::is_exact_zero(&gap.substitute(&|v| (v == var).then(|| x.clone())), params);
        if !zero(&at) || !ends.iter().all(zero) || !smooth(&gap, var, inside.as_ref(), params) {
            return Some(false);
        }
        let slope = crate::diff::diff(&gap, var).ok()?;
        // 双曲線関数は、指数関数に開いてからも。e^{kx} だけの式は、e^x を 1 つの文字と見る
        let same = |s: &Expr, v: &str| crate::discrete::letters::proved(s, &Expr::Num(0.0), &[v.to_string()], &[], params);
        Some(same(&slope, var) || same(&exponentials(&slope), var) || powers(&exponentials(&slope), var, params).is_some_and(|s| same(&s, "w")))
    };
    go() == Some(true)
}

/// $e^{kx}$（k は整数）と双曲線関数だけで書かれた式を、$w=e^x$ の分数式に。ほかの形で x が出れば None
fn powers(e: &Expr, var: &str, params: &Params) -> Option<Expr> {
    if e.uses_var("w") {
        return None;
    }
    let fine = std::cell::Cell::new(true);
    let put = |u: &Expr| -> Option<Expr> {
        let zero = u.substitute(&|v| (v == var).then_some(Expr::Num(0.0)));
        let k = super::rational(&crate::diff::diff(u, var).ok()?)?;
        let n = k.is_int().then(|| k.to_f64().value()).filter(|n| n.abs() <= 64.0)?;
        crate::belongs::is_exact_zero(&zero, params).then(|| bin(BinOp::Pow, Expr::Var("w".into()), Expr::Num(n)))
    };
    let turned = e.rewrite(&|x| {
        let Expr::Call(f @ (Func::Exp | Func::Sinh | Func::Cosh | Func::Tanh), a) = x else { return None };
        if !a[0].uses_var(var) {
            return None;
        }
        let Some(w) = put(&a[0]) else {
            fine.set(false);
            return None;
        };
        let back = bin(BinOp::Div, Expr::Num(1.0), w.clone());
        let half = |op: BinOp| bin(BinOp::Div, bin(op, w.clone(), back.clone()), Expr::Num(2.0));
        Some(match f {
            Func::Exp => w,
            Func::Sinh => half(BinOp::Sub),
            Func::Cosh => half(BinOp::Add),
            _ => bin(BinOp::Div, half(BinOp::Sub), half(BinOp::Add)),
        })
    });
    (fine.get() && !turned.uses_var(var)).then_some(turned)
}

/// $[a,\infty)$
fn from(a: f64) -> Option<SetE> {
    Some(SetE::Interval { lo: Expr::Num(a), hi: crate::parser::parse("∞").ok()?, lo_open: false, hi_open: true })
}

/// $F$ が、減りながら 0 以上の極限へ近づくか、0 以上の極限から増えていくか
fn settles(f: &Expr, strict: bool, var: &str, range: Option<&SetE>, params: &Params, deep: usize) -> bool {
    let far = |up: bool| crate::parser::parse("∞").ok().map(|e| if up { e } else { Expr::Neg(Box::new(e)) });
    let go = || -> Option<bool> {
        let f = exponentials(&opened(f, var, params)?);
        let (lo, hi, lo_open, hi_open) = match range {
            None | Some(SetE::Numbers('ℝ')) => (far(false)?, far(true)?, true, true),
            Some(SetE::Interval { lo, hi, lo_open, hi_open }) => (lo.clone(), hi.clone(), *lo_open, *hi_open),
            _ => return None,
        };
        if !smooth(&f, var, range, params) {
            return Some(false);
        }
        let slope = crate::diff::diff(&f, var).ok()?;
        for (end, open, side, down) in [(hi, hi_open, -1, true), (lo, lo_open, 1, false)] {
            let near = match toward(&f, var, &end, side, params) {
                Some(Lim::Value(z)) => crate::exact::values::real_sign(&z).or_else(|| z.is_zero().then_some(0)),
                Some(Lim::PlusInf) => Some(1),
                _ => None,
            };
            if !near.is_some_and(|s| s > 0 || s == 0 && (!strict || open)) {
                continue;
            }
            let g = if down { Expr::Neg(Box::new(slope.clone())) } else { slope.clone() };
            let row = Formula::Chain(Chain { exprs: vec![g.clone(), Expr::Num(0.0)], rels: vec![Rel::Gt], pos: vec![0; 2] });
            if told(&quant(var, range, row), params) == Some(true) || deep > 0 && settles(&g, true, var, range, params, deep - 1) {
                return Some(true);
            }
        }
        Some(false)
    };
    go() == Some(true)
}

/// $A^B<C$ を、対数の差 $\ln C-B\ln A$ に（A が動くときだけ。両辺が正と言えなければ None）
fn logs(r: &Row, var: &str, range: Option<&SetE>, params: &Params) -> Option<Expr> {
    let moving = |e: &Expr| matches!(e, Expr::Bin(BinOp::Pow, a, b) if a.uses_var(var) && b.uses_var(var));
    if !moving(&r.low) && !moving(&r.high) {
        return None;
    }
    let one = |e: &Expr| -> Option<Expr> {
        let ln = |a: &Expr| if matches!(a, Expr::Const(crate::parser::Constant::E)) { Expr::Num(1.0) } else { Expr::Call(Func::Ln, vec![a.clone()]) };
        let (inside, out) = match e {
            Expr::Bin(BinOp::Pow, a, b) => (&**a, bin(BinOp::Mul, (**b).clone(), ln(a))),
            e => (e, ln(e)),
        };
        let row = Formula::Chain(Chain { exprs: vec![inside.clone(), Expr::Num(0.0)], rels: vec![Rel::Gt], pos: vec![0; 2] });
        let sure = if inside.uses_var(var) { told(&quant(var, range, row), params) } else { crate::belongs::holds(&row, params) };
        (sure == Some(true)).then_some(out)
    };
    Some(bin(BinOp::Sub, one(&r.high)?, one(&r.low)?))
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn read(f: &Formula, out: &mut Vec<Row>) -> Option<()> {
    match f {
        Formula::And(v) => v.iter().try_for_each(|g| read(g, out)),
        Formula::Chain(Chain { exprs, rels, .. }) => exprs.windows(2).zip(rels).try_for_each(|(w, r)| {
            let (low, high, strict) = match r {
                Rel::Lt => (&w[0], &w[1], true),
                Rel::Le => (&w[0], &w[1], false),
                Rel::Gt => (&w[1], &w[0], true),
                Rel::Ge => (&w[1], &w[0], false),
                Rel::Eq => return None,
            };
            let gap = |low: Expr| Row { low, high: high.clone(), strict };
            match low {
                Expr::Call(Func::Abs, a) if !matches!(a[0], Expr::Var(_)) => {
                    out.push(gap(a[0].clone()));
                    out.push(gap(Expr::Neg(Box::new(a[0].clone()))));
                }
                low => out.push(gap(low.clone())),
            }
            Some(())
        }),
        _ => None,
    }
}

/// $|x|$ の無い式と、その範囲。最後は、$x$ を $-x$ に替えたか
fn halves(f: &Expr, var: &str, range: Option<&SetE>, params: &Params) -> Option<Vec<(Expr, Option<SetE>, bool)>> {
    let f = opened(f, var, params)?;
    let own = |e: &Expr| matches!(e, Expr::Var(v) if v == var);
    let found = std::cell::Cell::new(false);
    let at = |inside: Expr| {
        f.rewrite(&|e| match e {
            Expr::Call(Func::Abs, a) if own(&a[0]) || matches!(&a[0], Expr::Neg(b) if own(b)) => {
                found.set(true);
                Some(inside.clone())
            }
            _ => None,
        })
    };
    let right = at(Expr::Var(var.into()));
    if !found.get() {
        return Some(vec![(f, range.cloned(), false)]);
    }
    let (lo, hi, _) = ends(range, params)?;
    if lo >= 0.0 {
        return Some(vec![(right, range.cloned(), false)]);
    }
    if lo != f64::NEG_INFINITY || hi != f64::INFINITY {
        return None;
    }
    let half = SetE::Interval { lo: Expr::Num(0.0), hi: crate::parser::parse("∞").ok()?, lo_open: false, hi_open: true };
    // 左の側: |x| を先に印に替えてから、x を −x に
    let left = at(Expr::Var("#size".into())).substitute(&|v| match v {
        "#size" => Some(Expr::Var(var.into())),
        v if v == var => Some(Expr::Neg(Box::new(Expr::Var(var.into())))),
        _ => None,
    });
    Some(vec![(right, Some(half.clone()), false), (left, Some(half), true)])
}

/// 実数全体を、0 の右と左に分けて。0 で高い次数まで接する式（$\cos x-1+\frac{x^2}2$）は、0 が範囲の端にあるほうが調べやすい
fn apart(f: &Expr, strict: bool, var: &str, range: Option<&SetE>, params: &Params) -> Option<Found> {
    if !matches!(range, None | Some(SetE::Numbers('ℝ'))) {
        return None;
    }
    let far = crate::parser::parse("∞").ok()?;
    let right = SetE::Interval { lo: Expr::Num(0.0), hi: far.clone(), lo_open: false, hi_open: true };
    let left = SetE::Interval { lo: Expr::Neg(Box::new(far)), hi: Expr::Num(0.0), lo_open: true, hi_open: false };
    for half in [right, left] {
        let found = one(f, strict, var, Some(&half), params)?;
        if !found.0 {
            return Some(found);
        }
    }
    Some((true, None))
}

fn one(f: &Expr, strict: bool, var: &str, range: Option<&SetE>, params: &Params) -> Option<Found> {
    let f = exponentials(f);
    let (lo, hi, closed) = ends(range, params)?;
    // 端が範囲に入るのに、端の値が丸めた数のときは、端で 0 になるかを言えない
    if let Some(SetE::Interval { lo_open, hi_open, .. }) = range {
        if strict && (!lo_open && !closed[0] || !hi_open && !closed[1]) {
            return None;
        }
    }
    if !smooth(&f, var, range, params) {
        return None;
    }
    let mut near = params.clone();
    near.remove(var);
    let prog = Program::compile_with(&f, &[var], &near).ok().filter(Program::supports_interval)?;
    let zero = Formula::Chain(Chain { exprs: vec![f, Expr::Num(0.0)], rels: vec![Rel::Eq], pos: vec![0; 2] });
    let roots = super::real_zeros::solutions(var, range, &zero, params)?;
    // 零点の間（と外側）の 1 点ずつ
    let mut cuts: Vec<f64> = roots.iter().map(|r| r.at).collect();
    for end in [lo, hi] {
        if end.is_finite() && !cuts.contains(&end) {
            cuts.push(end);
        }
    }
    cuts.sort_by(f64::total_cmp);
    let mut points: Vec<f64> = cuts.windows(2).map(|w| 0.5 * (w[0] + w[1])).collect();
    if cuts.windows(2).any(|w| w[1] - w[0] < 1e-7 * (1.0 + w[0].abs())) {
        return None;
    }
    if lo == f64::NEG_INFINITY {
        points.push(cuts.first().map_or(0.0, |v| v - 1.0));
    }
    if hi == f64::INFINITY {
        points.push(cuts.last().map_or(0.0, |v| v + 1.0));
    }
    for x in points {
        let v = prog.eval_interval_dec(&[Interval::new(x, x)]);
        if v.is_empty() || v.dec < Dec::Def || v.may_contain_zero() {
            return None;
        }
        if v.hi < 0.0 {
            return Some((false, Some(x)));
        }
    }
    match roots.first() {
        // 0 になる点があるので、> は成り立たない
        Some(r) if strict => Some((false, Some(r.at))),
        _ => Some((true, None)),
    }
}
