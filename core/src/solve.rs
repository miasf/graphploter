//! 式を変数について解く（記号で）。
//!
//! - [`quadratic`]: g を変数 v の 2 次以下の式 a v² + b v + c と見たときの係数。2 次以下か・係数が数かは式の形で確かめ
//!   （[`form`]。(x − z)² + y² − 4 や √(z⁴) も）、係数は v = 0, ±1 を入れた式から作る
//! - [`roots`]: g = 0 を v について解いた式の並び（2 次以下なら根の公式、v が 1 か所にしか出てこなければ孤立法）
//!
//! 不等式の領域の境目の面 G = 0 を、陰関数（格子）ではなく陽関数 v = f(…) として作るのに使う（`system.rs` の [`crate::system::region_faces`]）。
//! 不等式を変数の範囲に直すもの（積分の領域）は `expand.rs` の `isolate`

use crate::diff::{add, div, mul, sub};
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use num_complex::Complex64 as C;

pub mod form;

/// v の 2 次以下の式 a v² + b v + c の (a, b, c) と、a・b が定数ならその値
pub type Quadratic = (Expr, Expr, Expr, Option<f64>, Option<f64>);

/// g（変数 v と、`names` のほかの変数の式）を v の 2 次以下の式と見たときの係数。式の形で 2 次以下と分からなければ None。
/// 点での値は、値の無い式（√ の中が負など）と丸めの大きい式を外すのと、数の係数を読むのにだけ使う
pub fn quadratic(g: &Expr, v: &str, names: &[&str], params: &Params) -> Option<Quadratic> {
    let at = |t: f64| g.substitute(&|name: &str| (name == v).then_some(Expr::Num(t)));
    let (c, p1, m1) = (at(0.0), at(1.0), at(-1.0));
    let b = div(sub(p1.clone(), m1.clone()), Expr::Num(2.0));
    let a = sub(div(add(p1, m1), Expr::Num(2.0)), c.clone());
    let k = names.iter().position(|n| *n == v)?;
    let progs: Vec<Program> = [g, &a, &b, &c].iter().map(|e| Program::compile_with(e, names, params).ok()).collect::<Option<_>>()?;
    // 確かめる点（どの変数にも、ありふれた値にならない数）
    let pts = [[0.37, -0.81, 0.53], [-1.29, 0.44, 1.71], [0.93, 1.37, -0.66], [2.13, -1.57, -1.21], [-0.52, 0.71, 0.29]];
    let mut checked = 0;
    // 確かめた点での a, b の値（どの点でも同じなら定数）
    let (mut a_seen, mut b_seen): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
    for pt in pts {
        let cols: Vec<[f64; 1]> = (0..names.len()).map(|i| [pt[i % 3]]).collect();
        let inputs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
        let val = |p: &Program| {
            let mut out = [C::new(0.0, 0.0)];
            p.eval_batch(&inputs, &mut out);
            crate::eval::as_real(out[0])
        };
        let (gv, av, bv, cv) = (val(&progs[0]), val(&progs[1]), val(&progs[2]), val(&progs[3]));
        if !(gv.is_finite() && av.is_finite() && bv.is_finite() && cv.is_finite()) {
            continue;
        }
        let t = pt[k % 3];
        let fit = av * t * t + bv * t + cv;
        if (gv - fit).abs() > 1e-9 * (gv.abs() + (av * t * t).abs() + (bv * t).abs() + cv.abs() + 1.0) {
            return None;
        }
        checked += 1;
        a_seen.push(av);
        b_seen.push(bv);
    }
    let same = |xs: &[f64], p: &Program| {
        let x0 = xs.first().copied().filter(|&x0| xs.iter().all(|x| (x - x0).abs() <= 1e-12 * (1.0 + x0.abs())))?;
        // 確かめる点の端数の丸めを残さない（s − p の s の係数が −0.9999999999999999 だと、p ≤ p が p ≤ 0 になる）
        let mut out = [C::new(0.0, 0.0)];
        p.eval_batch(&vec![&[0.0][..]; names.len()], &mut out);
        let at0 = crate::eval::as_real(out[0]);
        Some(short(if (at0 - x0).abs() <= 1e-12 * (1.0 + x0.abs()) { at0 } else { x0 }))
    };
    if checked < 3 {
        return None;
    }
    let fixed = form::quadratic_shape(g, v, names, params)?.fixed;
    let (p, q) = (same(&a_seen, &progs[1]).filter(|_| fixed[0]), same(&b_seen, &progs[2]).filter(|_| fixed[1]));
    Some((a, b, c, p, q))
}

/// 10 桁までの小数と、丸めの誤差しか違わない値は、その小数（0.30000000000000004 → 0.3）
fn short(x: f64) -> f64 {
    let near = format!("{x:.9e}").parse().unwrap_or(x);
    if (near - x).abs() <= 4.0 * f64::EPSILON * (1.0 + x.abs()) { near } else { x }
}

/// g = 0 を v について解いた式の並び（v を含まない式。`names` のほかの変数の式）。解けなければ None。
/// 解いた式が定義されない所（√ の中が負）は NaN になる。余分な解（孤立法で 2 乗したときの枝）を含むことがあるので、
/// 使う側で g ≈ 0 を確かめる
pub fn roots(g: &Expr, v: &str, names: &[&str], params: &Params) -> Option<Vec<Expr>> {
    if !g.uses_var(v) {
        return None;
    }
    if let Some((a, b, c, a_const, _)) = quadratic(g, v, names, params) {
        let neg = |e: Expr| Expr::Neg(Box::new(e));
        // 1 次式（a が 0）: v = −c / b
        if a_const.is_some_and(|a| a.abs() <= 1e-12) {
            return Some(vec![div(neg(c), b)]);
        }
        // 2 次式: v = (−b ± √(b² − 4ac)) / (2a)
        let disc = sub(mul(b.clone(), b.clone()), mul(mul(Expr::Num(4.0), a.clone()), c));
        let root = Expr::Call(Func::Sqrt, vec![disc]);
        let two_a = mul(Expr::Num(2.0), a);
        return Some(vec![div(add(neg(b.clone()), root.clone()), two_a.clone()), div(sub(neg(b), root), two_a)]);
    }
    let mut out = Vec::new();
    solve_into(g, Expr::Num(0.0), v, &mut out)?;
    Some(out)
}

/// 解の条件: 式が 0 以上・正・0 でない・0
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RootCond {
    Ge0,
    Gt0,
    Ne0,
    Eq0,
}

/// 解と、その解が本物になる条件（[`isolate`]）。
/// `value` が None の枝は「条件を満たすどの v でもよい」（x·v = y の x = 0 ∧ y = 0）。この枝の条件だけは v を含みうる（x ln v = y なら v > 0）
#[derive(Debug, Clone)]
pub struct Root {
    pub value: Option<Expr>,
    pub conds: Vec<(Expr, RootCond)>,
}

/// v を含まない係数が 0 になりうるか（[`coefficient`]）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coef {
    /// いつも 0
    Zero,
    /// 0 にならない（値のある所で）
    NonZero,
    /// 座標などによる
    Unknown,
}

/// 係数 e が 0 になりうるか: 数とパラメータだけならその値、ほかは式の形で正と分かるか（eˣ・x² + 1）
pub fn coefficient(e: &Expr, params: &Params) -> Coef {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    if vars.iter().all(|v| params.contains_key(v)) {
        if let Ok(p) = Program::compile_with(e, &[], params) {
            let mut out = [C::new(0.0, 0.0)];
            p.eval_batch(&[], &mut out);
            return if out[0] == C::new(0.0, 0.0) { Coef::Zero } else { Coef::NonZero };
        }
    }
    if positive(e) == Some(true) { Coef::NonZero } else { Coef::Unknown }
}

/// 値のある所で、いつも正（true）・いつも 0 以上（false）と式の形で分かるか。分からなければ None
fn positive(e: &Expr) -> Option<bool> {
    use crate::parser::Constant;
    match e {
        Expr::Num(k) if *k >= 0.0 => Some(*k > 0.0),
        Expr::Const(Constant::Pi | Constant::E) => Some(true),
        Expr::Bin(BinOp::Add, a, b) => Some(positive(a)? | positive(b)?),
        Expr::Bin(BinOp::Mul, a, b) => Some(positive(a)? & positive(b)?),
        // 分母は 0 なら値が無いので、0 以上なら正
        Expr::Bin(BinOp::Div, a, b) => positive(b).and_then(|_| positive(a)),
        Expr::Bin(BinOp::Pow, b, k) => match (positive(b), number(k)) {
            (Some(true), _) => Some(true),
            (_, Some(k)) if k.rem_euclid(2.0) == 0.0 => Some(k <= 0.0),
            _ => None,
        },
        Expr::Call(Func::Exp, _) => Some(true),
        Expr::Call(Func::Sqrt | Func::Abs, a) if a.len() == 1 => Some(positive(&a[0]) == Some(true)),
        _ => None,
    }
}

/// e の中の、0 だと値が無くなる分母（割り算の分母・負のべきの底）のうち、座標などによるものを「≠ 0」の条件に足す
pub fn poles(e: &Expr, params: &Params, out: &mut Vec<(Expr, RootCond)>) {
    let mut ne = |d: &Expr| {
        if coefficient(d, params) != Coef::NonZero && !out.iter().any(|(x, c)| x == d && *c == RootCond::Ne0) {
            out.push((d.clone(), RootCond::Ne0));
        }
    };
    match e {
        Expr::Bin(BinOp::Div, _, d) => ne(d),
        Expr::Bin(BinOp::Pow, b, k) if number(k).is_some_and(|k| k < 0.0) => ne(b),
        _ => {}
    }
    match e {
        Expr::Neg(a) => poles(a, params, out),
        Expr::Bin(_, a, b) => {
            poles(a, params, out);
            poles(b, params, out);
        }
        Expr::Call(_, args) => args.iter().for_each(|a| poles(a, params, out)),
        _ => {}
    }
}

/// e に値がある条件を足す（v を含む条件も）。v を含む所が、値のある範囲の分からない関数なら None
fn defined(e: &Expr, v: &str, params: &Params, out: &mut Vec<(Expr, RootCond)>) -> Option<()> {
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => Some(()),
        Expr::Neg(a) => defined(a, v, params, out),
        Expr::Bin(op, a, b) => {
            defined(a, v, params, out)?;
            defined(b, v, params, out)?;
            match (op, number(b)) {
                (BinOp::Add | BinOp::Sub | BinOp::Mul, _) => {}
                (BinOp::Div, _) if coefficient(b, params) != Coef::NonZero => out.push(((**b).clone(), RootCond::Ne0)),
                (BinOp::Div, _) => {}
                (BinOp::Pow, Some(k)) if k.fract() == 0.0 => {
                    if k <= 0.0 && coefficient(a, params) != Coef::NonZero {
                        out.push(((**a).clone(), RootCond::Ne0));
                    }
                }
                (BinOp::Pow, Some(k)) => out.push(((**a).clone(), if k < 0.0 { RootCond::Gt0 } else { RootCond::Ge0 })),
                (BinOp::Pow, None) if positive(a) == Some(true) || !e.uses_var(v) => {}
                _ => return None,
            }
            Some(())
        }
        Expr::Call(f, args) => {
            args.iter().try_for_each(|a| defined(a, v, params, out))?;
            match f {
                Func::Sqrt if args.len() == 1 && positive(&args[0]).is_none() => out.push((args[0].clone(), RootCond::Ge0)),
                Func::Ln if args.len() == 1 && positive(&args[0]) != Some(true) => out.push((args[0].clone(), RootCond::Gt0)),
                Func::Sqrt | Func::Ln | Func::Abs | Func::Exp | Func::Sin | Func::Cos | Func::Sign | Func::Floor | Func::Ceil | Func::Min | Func::Max => {}
                _ if !e.uses_var(v) => {}
                _ => return None,
            }
            Some(())
        }
        _ => (!e.uses_var(v)).then_some(()),
    }
}

/// u = rhs を v について孤立法で解いた解の並び（v が 1 か所にしか出てこないとき）。[`roots`] と違って余分な解を含まない:
/// √・絶対値・偶数乗・指数を外すときに、解が本物になる条件（√w = r なら r ≥ 0 など）を付ける（文書 13 の RL3。否定の下でも、
/// 解が無い所を NaN でなく条件の偽で表す）。割るときは「割る式 ≠ 0」を付け、割る式が 0 の枝（どの v でもよい）も足す
/// （文書 26 の 2.2。0 にならない係数なら足さない）。解が無限にある関数（三角関数など）は解かない。解けなければ None（解が無ければ空の並び）
pub fn isolate(u: &Expr, rhs: Expr, v: &str, params: &Params) -> Option<Vec<Root>> {
    let mut out = Vec::new();
    isolate_into(u, rhs, v, params, Vec::new(), &mut out)?;
    Some(out)
}

fn isolate_into(u: &Expr, rhs: Expr, v: &str, params: &Params, conds: Vec<(Expr, RootCond)>, out: &mut Vec<Root>) -> Option<()> {
    let neg = |e: Expr| Expr::Neg(Box::new(e));
    let pow = |b: Expr, k: f64| Expr::Bin(BinOp::Pow, Box::new(b), Box::new(Expr::Num(k)));
    let and = |e: &Expr, cond: RootCond| {
        let mut c = conds.clone();
        c.push((e.clone(), cond));
        c
    };
    // 0 でないことの条件（0 にならないと分かっていれば足さない）
    let nonzero = |e: &Expr| if coefficient(e, params) == Coef::NonZero { conds.clone() } else { and(e, RootCond::Ne0) };
    // `zero` の全部が 0 のときの「どの v でもよい」枝（`extra` と、w に値がある条件つき）。0 にならない式があれば無い
    let free = |zero: &[&Expr], w: &Expr, extra: Option<&Expr>, out: &mut Vec<Root>| -> Option<()> {
        let mut c = conds.clone();
        for e in zero {
            match coefficient(e, params) {
                Coef::NonZero => return Some(()),
                Coef::Zero => {}
                Coef::Unknown => c.push(((*e).clone(), RootCond::Eq0)),
            }
        }
        c.extend(extra.map(|e| (e.clone(), RootCond::Ne0)));
        defined(w, v, params, &mut c)?;
        out.push(Root { value: None, conds: c });
        Some(())
    };
    if matches!(u, Expr::Var(n) if n == v) {
        out.push(Root { value: Some(rhs), conds });
        return Some(());
    }
    match u {
        Expr::Bin(BinOp::Add | BinOp::Sub, ..) | Expr::Neg(_) => {
            let mut terms = Vec::new();
            add_terms(u, 1.0, &mut terms);
            let with: Vec<&(f64, Expr)> = terms.iter().filter(|t| t.1.uses_var(v)).collect();
            if with.len() != 1 {
                return None;
            }
            let (sigma, w) = with[0].clone();
            let mut rest = rhs;
            for (s, t) in terms.iter().filter(|t| !t.1.uses_var(v)) {
                rest = if *s > 0.0 { sub(rest, t.clone()) } else { add(rest, t.clone()) };
            }
            isolate_into(&w, if sigma > 0.0 { rest } else { neg(rest) }, v, params, conds, out)
        }
        // k w = r: k ≠ 0 なら w = r / k、k = 0 ∧ r = 0 ならどの v でもよい
        Expr::Bin(BinOp::Mul, a, b) if !a.uses_var(v) || !b.uses_var(v) => {
            let (k, w) = if a.uses_var(v) { (b, a) } else { (a, b) };
            if coefficient(k, params) != Coef::Zero {
                let mut c = nonzero(k);
                poles(k, params, &mut c);
                isolate_into(w, div(rhs.clone(), (**k).clone()), v, params, c, out)?;
            }
            free(&[&**k, &rhs], w, None, out)
        }
        // w / d = r: d ≠ 0 で w = r d
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(v) => {
            if coefficient(b, params) == Coef::Zero {
                return Some(());
            }
            isolate_into(a, mul(rhs, (**b).clone()), v, params, nonzero(b), out)
        }
        // k / w = r（w ≠ 0）: k ≠ 0 ∧ r ≠ 0 なら w = k / r、k = 0 ∧ r = 0 なら w ≠ 0 のどの v でもよい
        Expr::Bin(BinOp::Div, a, b) if !a.uses_var(v) => {
            if coefficient(a, params) != Coef::Zero && coefficient(&rhs, params) != Coef::Zero {
                let mut c = nonzero(&rhs);
                if coefficient(a, params) != Coef::NonZero {
                    c.push(((**a).clone(), RootCond::Ne0));
                }
                isolate_into(b, div((**a).clone(), rhs.clone()), v, params, c, out)?;
            }
            free(&[&**a, &rhs], b, Some(b), out)
        }
        // √w = r: w = r²（r ≥ 0）
        Expr::Call(Func::Sqrt, args) if args.len() == 1 => {
            let c = and(&rhs, RootCond::Ge0);
            isolate_into(&args[0], mul(rhs.clone(), rhs), v, params, c, out)
        }
        // |w| = r: w = ±r（r ≥ 0）
        Expr::Call(Func::Abs, args) if args.len() == 1 => {
            let c = and(&rhs, RootCond::Ge0);
            isolate_into(&args[0], rhs.clone(), v, params, c.clone(), out)?;
            isolate_into(&args[0], neg(rhs), v, params, c, out)
        }
        // eʷ = r: w = ln r（r > 0）
        Expr::Call(Func::Exp, args) if args.len() == 1 => {
            let c = and(&rhs, RootCond::Gt0);
            isolate_into(&args[0], Expr::Call(Func::Ln, vec![rhs]), v, params, c, out)
        }
        Expr::Call(Func::Ln, args) if args.len() == 1 => isolate_into(&args[0], Expr::Call(Func::Exp, vec![rhs]), v, params, conds, out),
        // 実数の奇数乗根 surd(w, n) = r: w = rⁿ
        Expr::Call(Func::Surd, args) if args.len() == 2 && number(&args[1]).is_some_and(|n| crate::functions::real_surd(1.0, n).is_some()) => {
            isolate_into(&args[0], Expr::Bin(BinOp::Pow, Box::new(rhs), Box::new(args[1].clone())), v, params, conds, out)
        }
        Expr::Bin(BinOp::Pow, w, e) if !e.uses_var(v) => {
            let k = number(e)?;
            if k == 0.0 {
                return None;
            }
            let sign = if k < 0.0 { RootCond::Gt0 } else { RootCond::Ge0 };
            if k.fract() == 0.0 && k.rem_euclid(2.0) == 1.0 {
                // 奇数乗: 実数の k 乗根（符号を保つ）sign(r) |r|^(1/k)。負のべきは 0 にならない
                let c = if k < 0.0 { nonzero(&rhs) } else { conds.clone() };
                let root = mul(Expr::Call(Func::Sign, vec![rhs.clone()]), pow(Expr::Call(Func::Abs, vec![rhs]), 1.0 / k));
                isolate_into(w, root, v, params, c, out)
            } else if k.fract() == 0.0 {
                // 偶数乗: w = ±r^(1/k)（r ≥ 0。負のべきなら r > 0）
                let c = and(&rhs, sign);
                let r = if k == 2.0 { Expr::Call(Func::Sqrt, vec![rhs]) } else { pow(rhs, 1.0 / k) };
                isolate_into(w, r.clone(), v, params, c.clone(), out)?;
                isolate_into(w, neg(r), v, params, c, out)
            } else {
                // 整数でない k: 実数の wᵏ は w ≥ 0 だけで、値も 0 以上。w = r^(1/k)（r ≥ 0。負のべきなら r > 0）
                let c = and(&rhs, sign);
                isolate_into(w, pow(rhs, 1.0 / k), v, params, c, out)
            }
        }
        // 正の定数の累乗 cʷ = r: w = ln r / ln c（r > 0）
        Expr::Bin(BinOp::Pow, c, w) if !c.uses_var(v) => {
            let base = match &**c {
                Expr::Const(crate::parser::Constant::E) => std::f64::consts::E,
                other => number(other)?,
            };
            if !(base > 0.0 && base != 1.0) {
                return None;
            }
            let cc = and(&rhs, RootCond::Gt0);
            isolate_into(w, div(Expr::Call(Func::Ln, vec![rhs]), Expr::Num(base.ln())), v, params, cc, out)
        }
        _ => None,
    }
}

/// 和・差を (符号, 項) に分ける
fn add_terms(e: &Expr, sign: f64, out: &mut Vec<(f64, Expr)>) {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            add_terms(a, sign, out);
            add_terms(b, sign, out);
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            add_terms(a, sign, out);
            add_terms(b, -sign, out);
        }
        Expr::Neg(a) => add_terms(a, -sign, out),
        _ => out.push((sign, e.clone())),
    }
}

fn number(e: &Expr) -> Option<f64> {
    match e {
        Expr::Num(k) => Some(*k),
        Expr::Neg(a) => number(a).map(|k| -k),
        _ => None,
    }
}

/// u = rhs を v について解いて、解を out に足す（孤立法: u の外側の演算から順に逆の演算を当てる）。解けなければ None
fn solve_into(u: &Expr, rhs: Expr, v: &str, out: &mut Vec<Expr>) -> Option<()> {
    let neg = |e: Expr| Expr::Neg(Box::new(e));
    if matches!(u, Expr::Var(n) if n == v) {
        out.push(rhs);
        return Some(());
    }
    match u {
        Expr::Bin(BinOp::Add | BinOp::Sub, ..) | Expr::Neg(_) => {
            // u = A + σ w（w だけが v を含む）: w = σ (rhs − A)
            let mut terms = Vec::new();
            add_terms(u, 1.0, &mut terms);
            let with: Vec<&(f64, Expr)> = terms.iter().filter(|t| t.1.uses_var(v)).collect();
            if with.len() != 1 {
                return None;
            }
            let (sigma, w) = with[0].clone();
            let mut rest = rhs;
            for (s, t) in terms.iter().filter(|t| !t.1.uses_var(v)) {
                rest = if *s > 0.0 { sub(rest, t.clone()) } else { add(rest, t.clone()) };
            }
            solve_into(&w, if sigma > 0.0 { rest } else { neg(rest) }, v, out)
        }
        // 片方が v を含まない積・商（係数が座標の式でもよい: 2x z = 1 → z = 1 / (2x)）
        Expr::Bin(BinOp::Mul, a, b) if !a.uses_var(v) => solve_into(b, div(rhs, (**a).clone()), v, out),
        Expr::Bin(BinOp::Mul, a, b) if !b.uses_var(v) => solve_into(a, div(rhs, (**b).clone()), v, out),
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(v) => solve_into(a, mul(rhs, (**b).clone()), v, out),
        Expr::Bin(BinOp::Div, a, b) if !a.uses_var(v) => solve_into(b, div((**a).clone(), rhs), v, out),
        Expr::Call(Func::Sqrt, args) if args.len() == 1 => solve_into(&args[0], mul(rhs.clone(), rhs), v, out),
        // 実数の奇数乗根（#165）: surd(u, n) = r → u = r^n
        Expr::Call(Func::Surd, args) if args.len() == 2 && number(&args[1]).is_some_and(|n| crate::functions::real_surd(1.0, n).is_some()) => {
            solve_into(&args[0], Expr::Bin(BinOp::Pow, Box::new(rhs), Box::new(args[1].clone())), v, out)
        }
        Expr::Call(Func::Abs, args) if args.len() == 1 => {
            solve_into(&args[0], rhs.clone(), v, out)?;
            solve_into(&args[0], neg(rhs), v, out)
        }
        Expr::Call(Func::Exp, args) if args.len() == 1 => solve_into(&args[0], Expr::Call(Func::Ln, vec![rhs]), v, out),
        Expr::Call(Func::Ln, args) if args.len() == 1 => solve_into(&args[0], Expr::Call(Func::Exp, vec![rhs]), v, out),
        Expr::Bin(BinOp::Pow, w, e) if !e.uses_var(v) => {
            let k = number(e)?;
            if k.fract() == 0.0 && k != 0.0 && k.rem_euclid(2.0) == 0.0 {
                // 偶数乗: w = ±r^(1/k)（r < 0 なら NaN。z⁴ の負の枝も。#341）
                let r = if k == 2.0 { Expr::Call(Func::Sqrt, vec![rhs]) } else { Expr::Bin(BinOp::Pow, Box::new(rhs), Box::new(Expr::Num(1.0 / k))) };
                solve_into(w, r.clone(), v, out)?;
                solve_into(w, neg(r), v, out)
            } else if k.fract() == 0.0 && k.rem_euclid(2.0) == 1.0 {
                // 奇数乗: 実数の k 乗根（符号を保つ）sign(r) |r|^(1/k)
                let root = mul(Expr::Call(Func::Sign, vec![rhs.clone()]), Expr::Bin(BinOp::Pow, Box::new(Expr::Call(Func::Abs, vec![rhs])), Box::new(Expr::Num(1.0 / k))));
                solve_into(w, root, v, out)
            } else if k != 0.0 {
                solve_into(w, Expr::Bin(BinOp::Pow, Box::new(rhs), Box::new(Expr::Num(1.0 / k))), v, out)
            } else {
                None
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    /// g = 0 の解を、いくつかの (x, y) で計算して、g に戻したときに 0 になるか
    fn check(src: &str, v: &str, count: usize) {
        let g = parse(src).unwrap();
        let names = ["x", "y", "z"];
        let rs = roots(&g, v, &names, &Params::new()).unwrap_or_else(|| panic!("{src} を {v} について解けない"));
        assert_eq!(rs.len(), count, "{src}");
        let gp = Program::compile(&g, &names).unwrap();
        let k = names.iter().position(|n| *n == v).unwrap();
        let others: Vec<&str> = names.iter().copied().filter(|n| *n != v).collect();
        let mut hits = 0;
        for r in &rs {
            let rp = Program::compile(r, &others).unwrap();
            for (p, q) in [(0.3, 0.2), (0.1, 0.15), (0.2, 0.05)] {
                let mut out = [C::new(0.0, 0.0)];
                rp.eval_batch(&[&[p], &[q]], &mut out);
                let t = crate::eval::as_real(out[0]);
                if !t.is_finite() {
                    continue;
                }
                // 解いた変数の所に t、ほかの所に順に p, q
                let mut rest = [p, q].into_iter();
                let pt: [f64; 3] = std::array::from_fn(|i| if i == k { t } else { rest.next().unwrap_or(0.0) });
                let mut o = [C::new(0.0, 0.0)];
                gp.eval_batch(&[&[pt[0]], &[pt[1]], &[pt[2]]], &mut o);
                if crate::eval::as_real(o[0]).abs() < 1e-9 {
                    hits += 1;
                }
            }
        }
        assert!(hits >= 3, "{src}: 解が g = 0 に乗らない");
    }

    #[test]
    fn solves_common_surfaces() {
        check("z - (x^3 + y^3)", "z", 1);
        check("x^2 + y^2 + z^2 - 1", "z", 2);
        check("x^2 + y^2 - 1", "x", 2);
        check("sqrt(x) + sqrt(y) + sqrt(z) - 1", "z", 1);
        check("abs(x) + abs(y) + abs(z) - 1", "z", 2);
        check("exp(z) - x - 2", "z", 1);
        check("z^3 - x y", "z", 1);
        check("x^2 + y^2 + z^4 - 1", "z", 2);
        check("z^6 - x - 1", "z", 2);
        check("z^(-2) - x - 1", "z", 2);
        check("2 x z - 1", "z", 1);
        assert!(roots(&parse("sin(z) - x").unwrap(), "z", &["x", "y", "z"], &Params::new()).is_none());
    }

    /// 割る式が 0 になりうるときだけ、条件と「どの v でもよい」枝が付く
    #[test]
    fn branches_where_the_divisor_vanishes() {
        let count = |u: &str, rhs: &str| {
            let roots = isolate(&parse(u).unwrap(), parse(rhs).unwrap(), "t", &Params::new()).unwrap_or_else(|| panic!("{u} = {rhs}"));
            let free = roots.iter().filter(|r| r.value.is_none()).count();
            (roots.len() - free, free, roots.iter().map(|r| r.conds.len()).sum::<usize>())
        };
        // (解の枝, どの t でもよい枝, 条件の数)
        assert_eq!(count("2 t", "x"), (1, 0, 0));
        assert_eq!(count("(x^2+1) t", "y"), (1, 0, 0));
        assert_eq!(count("x t", "2"), (1, 0, 1));
        assert_eq!(count("x t", "y"), (1, 1, 3));
        assert_eq!(count("0 t", "y"), (0, 1, 1));
        assert_eq!(count("t/x", "y"), (1, 0, 1));
        assert_eq!(count("1/t", "x"), (1, 0, 1));
        assert_eq!(count("x/t", "y"), (1, 1, 5));
        assert_eq!(count("1/t", "0"), (0, 0, 0));
        // x ln t = y の x = y = 0 は t > 0 だけ
        let r = isolate(&parse("x ln(t)").unwrap(), parse("y").unwrap(), "t", &Params::new()).unwrap();
        assert!(r[1].value.is_none() && r[1].conds.iter().any(|(e, c)| *c == RootCond::Gt0 && e.uses_var("t")), "{r:?}");
        // 値のある範囲の分からない関数は解かない
        assert!(isolate(&parse("x t tan(t)").unwrap(), parse("y").unwrap(), "t", &Params::new()).is_none());
    }
}
