//! 測度の計算で使う、式の小さな道具: 四則（0・1 を消すだけ）、値、変数 1 つの等式を解く、厳密値の道との行き来

use crate::eval::Params;
use crate::exact::convert::Converter;
use crate::exact::num::{Int, Rat};
use crate::exact::term::Term;
use crate::exact::{latex, limit, poly, zero_test};
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel};

/// 厳密値の道の仕事の量の上限（式 1 つ。打つたびに計算するので小さく）
const WORK: u64 = 300_000;
/// 同じ値とみなす近さ（方程式の解の候補と、数値の解）
const NEAR: f64 = 1e-9;

pub(super) fn num(v: f64) -> Expr {
    Expr::Num(v)
}

pub(super) fn var(v: &str) -> Expr {
    Expr::Var(v.into())
}

fn is(e: &Expr, v: f64) -> bool {
    matches!(e, Expr::Num(x) if *x == v)
}

pub(super) fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

pub(super) fn add(a: Expr, b: Expr) -> Expr {
    if is(&a, 0.0) { b } else if is(&b, 0.0) { a } else { bin(BinOp::Add, a, b) }
}

pub(super) fn sub(a: Expr, b: Expr) -> Expr {
    if is(&b, 0.0) { a } else { bin(BinOp::Sub, a, b) }
}

pub(super) fn mul(a: Expr, b: Expr) -> Expr {
    if is(&a, 1.0) {
        b
    } else if is(&b, 1.0) {
        a
    } else if is(&a, 0.0) || is(&b, 0.0) {
        num(0.0)
    } else {
        bin(BinOp::Mul, a, b)
    }
}

pub(super) fn div(a: Expr, b: Expr) -> Expr {
    if is(&b, 1.0) { a } else { bin(BinOp::Div, a, b) }
}

pub(super) fn pow(a: Expr, b: Expr) -> Expr {
    bin(BinOp::Pow, a, b)
}

pub(super) fn call(f: Func, a: Expr) -> Expr {
    Expr::Call(f, vec![a])
}

/// 項の和を、深さが log₂ になるように組む
pub(super) fn total(mut terms: Vec<Expr>) -> Expr {
    terms.retain(|t| !is(t, 0.0));
    while terms.len() > 1 {
        terms = terms.chunks(2).map(|c| if let [a, b] = c { bin(BinOp::Add, a.clone(), b.clone()) } else { c[0].clone() }).collect();
    }
    terms.pop().unwrap_or(num(0.0))
}

/// 変数に式を入れる
pub(super) fn put(e: &Expr, name: &str, value: &Expr) -> Expr {
    e.substitute(&|v: &str| (v == name).then(|| value.clone()))
}

/// 数とスライダーだけの式の値（使ったスライダーを数える。±∞ も）
pub(super) fn value(e: &Expr, params: &Params) -> Option<f64> {
    if let Expr::Num(v) = e {
        return Some(*v);
    }
    if let Some(s) = e.infinity_sign() {
        return Some(f64::from(s) * f64::INFINITY);
    }
    let e = crate::expand::expand(e, params).ok()?;
    let p = crate::eval::Program::compile_with(&e, &[], params).ok()?;
    crate::expand::note_params(p.used_params());
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    let v = crate::eval::as_real(out[0]);
    (!v.is_nan()).then_some(v)
}

/// 式の、変数 `name` の値ごとの値
pub(super) fn values(e: &Expr, name: &str, xs: &[f64], params: &Params) -> Option<Vec<f64>> {
    let e = crate::expand::expand(e, params).ok()?;
    let p = crate::eval::Program::compile_with(&e, &[name], params).ok()?;
    crate::expand::note_params(p.used_params());
    let mut out = vec![0.0; xs.len()];
    p.eval_batch_real(&[xs], &mut out);
    Some(out)
}

/// 端の文字 2 つの式を、端の値の組ごとに計算する（何度も使うので、命令にしておく。計算できなければ値なし）
pub(super) fn of_ends<'p>(size: &Expr, ends: &[String; 2], params: &'p Params) -> impl Fn(f64, f64) -> f64 + use<'p> {
    let names = [ends[0].as_str(), ends[1].as_str()];
    let p = crate::expand::expand(size, params).ok().and_then(|e| crate::eval::Program::compile_with(&e, &names, params).ok());
    if let Some(p) = &p {
        crate::expand::note_params(p.used_params());
    }
    move |a, b| {
        let mut out = [f64::NAN];
        if let Some(p) = &p {
            p.eval_batch_real(&[&[a], &[b]], &mut out);
        }
        out[0]
    }
}

// ---------------------------------------------------------------------------
// 厳密値の道との行き来
// ---------------------------------------------------------------------------

/// 式を厳密値の道の式に（`free` は文字のまま残す変数）
fn term(e: &Expr, free: &str, params: &Params) -> Option<Term> {
    let defs = crate::expand::current_defs();
    crate::exact::with_work_limit(WORK, || {
        let t = Converter::new(&defs, params).term_with(vec![(free.to_string(), Term::Sym(free.into()))], e).ok()?;
        (!crate::exact::exhausted()).then_some(t)
    })
    .0
}

/// 厳密値の道の答え
pub(super) enum Proof {
    Value(Expr),
    /// 発散すると示せた
    Endless,
    Unknown,
}

/// 数だけの式（広義の積分）が、厳密値の道で値を持つか、発散と示せるか
pub(super) fn proof(e: &Expr, params: &Params) -> Proof {
    let defs = crate::expand::current_defs();
    let (found, _) = crate::exact::with_work_limit(WORK, || {
        let t = Converter::new(&defs, params).term(e);
        if crate::exact::exhausted() { Err(crate::exact::Stop::TimeUp) } else { t }
    });
    match found {
        Ok(t) if t.is_number() => back(&t).map_or(Proof::Unknown, Proof::Value),
        Err(crate::exact::Stop::NotExist(why)) if why.contains("発散") => Proof::Endless,
        _ => Proof::Unknown,
    }
}

fn back(t: &Term) -> Option<Expr> {
    crate::parser::parse(&latex::to_engine(t)).ok()
}

/// 式の値が分数なら、その分数（丸めない）
pub(super) fn rational(e: &Expr, params: &Params) -> Option<Rat> {
    term(e, "", params)?.as_rat().cloned()
}

pub(super) fn of_rat(r: &Rat) -> Option<Expr> {
    let int = |v: Int| i64::try_from(&v).ok().filter(|v| v.unsigned_abs() < 1 << 53).map(|v| num(v as f64));
    Some(div(int(r.numerator().clone())?, int(Int::from(r.denominator().clone()))?))
}

/// 変数の入った式の、計算エンジンの文（四則・べき・関数の呼び出しだけ）
pub(super) fn engine(e: &Expr) -> Option<String> {
    Some(match e {
        Expr::Num(v) if v.is_finite() => format!("({v})"),
        Expr::Const(Constant::Pi) => "pi ".into(),
        Expr::Const(Constant::E) => "e".into(),
        Expr::Var(v) => crate::views::written(v),
        Expr::Neg(a) => format!("(-{})", engine(a)?),
        Expr::Bin(op, a, b) => {
            let sign = match op {
                BinOp::Add => '+',
                BinOp::Sub => '-',
                BinOp::Mul => '*',
                BinOp::Div => '/',
                BinOp::Pow => '^',
            };
            format!("({}{sign}{})", engine(a)?, engine(b)?)
        }
        _ => return None,
    })
}

/// 計算エンジンの文（行の書き直しに使う）。厳密値の道で書けなければ、値を 17 桁で
pub(super) fn text(e: &Expr, params: &Params) -> Option<String> {
    if let Some(s) = e.infinity_sign() {
        return Some(if s > 0 { "∞" } else { "-∞" }.into());
    }
    match term(e, "", params).filter(Term::is_number) {
        Some(t) => Some(latex::to_engine(&t)),
        None => value(e, params).filter(|v| v.is_finite()).map(|v| format!("({v})")),
    }
}

/// $\lim_{m\to\infty}$ が厳密に求まるときの、値の式（±∞ なら `Err(符号)`）
pub(super) fn limit_at_infinity(e: &Expr, m: &str, params: &Params) -> Option<Result<Expr, i32>> {
    limit_to(e, m, &limit::Point::PlusInf, 0, params)
}

/// 実数の文字 $m\to a+$（`side` が 1）・$a-$（−1）の極限（`to` は ±∞ でもよい）
pub(super) fn limit_at(e: &Expr, m: &str, to: &Expr, side: i32, params: &Params) -> Option<Result<Expr, i32>> {
    let to = match to.infinity_sign() {
        Some(s) if s > 0 => limit::Point::PlusInf,
        Some(_) => limit::Point::MinusInf,
        None => limit::Point::Finite(term(to, "", params).filter(Term::is_number)?),
    };
    limit_to(e, m, &to, side, params)
}

/// 変数 `m` の式が、いつも 0 と分かるか
pub(super) fn is_zero(e: &Expr, m: &str, params: &Params) -> bool {
    term(e, m, params).is_some_and(|t| t.is_zero() || crate::exact::with_work_limit(WORK, || matches!(zero_test::is_zero(&t, m), zero_test::Verdict::Zero)).0)
}

fn limit_to(e: &Expr, m: &str, to: &limit::Point, side: i32, params: &Params) -> Option<Result<Expr, i32>> {
    let t = term(e, m, params)?;
    let found = crate::exact::with_work_limit(WORK, || limit::limit(&t, m, to, side)).0;
    match found {
        Ok(limit::Lim::Value(t)) => back(&t).map(Ok),
        Ok(limit::Lim::PlusInf) => Some(Err(1)),
        Ok(limit::Lim::MinusInf) => Some(Err(-1)),
        Err(_) => None,
    }
}

// ---------------------------------------------------------------------------
// 変数 1 つの等式を解く
// ---------------------------------------------------------------------------

/// 等式 `l = r` の解のうち、数値の解 `x` に当たるものの式（`name` が変数）。変数が 1 か所だけの式は外側から順にほどき、多項式（分数式）は根の公式で。
/// 作れなければ None
pub(super) fn solve(l: &Expr, r: &Expr, name: &str, x: f64, params: &Params) -> Option<Expr> {
    let near = |e: &Expr| value(e, params).is_some_and(|v| (v - x).abs() <= NEAR * (1.0 + x.abs()));
    let one = match (l.uses_var(name), r.uses_var(name)) {
        (true, false) => peel(l, r.clone(), name, x, params),
        (false, true) => peel(r, l.clone(), name, x, params),
        _ => None,
    };
    one.filter(near).or_else(|| roots(&sub(l.clone(), r.clone()), name, params).into_iter().find(near))
}

/// 等式 `e = to` を、点 `x` の近くの枝で `name` について解いた式（外側から順にほどける形だけ。`to` には文字があってもよい）
pub(super) fn undone(e: &Expr, to: Expr, name: &str, x: f64, params: &Params) -> Option<Expr> {
    peel(e, to, name, x, params)
}

/// 左右を入れ替えた関係
pub(super) fn turned(r: Rel) -> Rel {
    match r {
        Rel::Lt => Rel::Gt,
        Rel::Le => Rel::Ge,
        Rel::Gt => Rel::Lt,
        Rel::Ge => Rel::Le,
        Rel::Eq => Rel::Eq,
    }
}

/// 不等式 `e r to`（`to` は変数を使わない）の、指数・対数・1 次式を外側からほどいて `変数 r' 値` にする。指数か対数を 1 つも通らないか、ほどけなければ None
pub(super) fn untangled(e: &Expr, r: Rel, to: Expr, name: &str, params: &Params) -> Option<Formula> {
    let (mut e, mut r, mut to) = (e.clone(), r, to);
    let one = |a: Expr, r: Rel, b: Expr| Formula::Chain(Chain { exprs: vec![a, b], rels: vec![r], pos: vec![0, 0] });
    let mut positive: Option<Formula> = None;
    let mut passed = false;
    loop {
        e = match e {
            Expr::Var(ref v) if v == name => break,
            Expr::Neg(a) => {
                (r, to) = (turned(r), Expr::Neg(Box::new(to)));
                *a
            }
            Expr::Bin(op, a, b) => match (op, a.uses_var(name), b.uses_var(name)) {
                (BinOp::Add, true, false) => {
                    to = sub(to, *b);
                    *a
                }
                (BinOp::Add, false, true) => {
                    to = sub(to, *a);
                    *b
                }
                (BinOp::Sub, true, false) => {
                    to = add(to, *b);
                    *a
                }
                (BinOp::Sub, false, true) => {
                    (r, to) = (turned(r), sub(*a, to));
                    *b
                }
                (BinOp::Mul | BinOp::Div, _, _) if a.uses_var(name) != b.uses_var(name) && (op == BinOp::Mul || a.uses_var(name)) => {
                    let (inner, c) = if a.uses_var(name) { (*a, *b) } else { (*b, *a) };
                    let v = value(&c, params).filter(|v| *v != 0.0 && v.is_finite())?;
                    to = if op == BinOp::Mul { div(to, c) } else { mul(to, c) };
                    if v < 0.0 {
                        r = turned(r);
                    }
                    inner
                }
                (BinOp::Pow, false, true) => {
                    let base = value(&a, params).filter(|v| *v > 0.0 && *v != 1.0)?;
                    passed = true;
                    if value(&to, params)? <= 0.0 {
                        // a^u はいつも正
                        return Some(if matches!(r, Rel::Gt | Rel::Ge) { positive.unwrap_or(Formula::True) } else { Formula::False });
                    }
                    let ln = |t: Expr| call(Func::Ln, t);
                    to = if matches!(*a, Expr::Const(Constant::E)) { ln(to) } else { div(ln(to), ln(*a)) };
                    if base < 1.0 {
                        r = turned(r);
                    }
                    *b
                }
                _ => return None,
            },
            Expr::Call(Func::Ln, mut args) if args.len() == 1 => {
                passed = true;
                let a = args.remove(0);
                positive = Some(one(a.clone(), Rel::Gt, num(0.0)));
                // 対数の中の条件が 1 次式でなければ、まとめて解けない
                to = pow(Expr::Const(Constant::E), to);
                a
            }
            _ => return None,
        };
    }
    let found = one(e, r, to);
    passed.then(|| match positive {
        Some(p) => Formula::And(vec![p, found]),
        None => found,
    })
}

/// 変数が 1 か所だけの式 `e = to` をほどく
fn peel(e: &Expr, to: Expr, name: &str, x: f64, params: &Params) -> Option<Expr> {
    let at = |e: &Expr| values(e, name, &[x], params).map(|v| v[0]).filter(|v| v.is_finite());
    let go = |e: &Expr, to: Expr| peel(e, to, name, x, params);
    // 周期 `step` の枝を、数値の値 v に合わせて選ぶ
    let turn = |base: Expr, step: f64, v: f64| -> Option<Expr> {
        let k = ((v - value(&base, params)?) / (step * std::f64::consts::PI)).round();
        Some(add(base, mul(num(step * k), Expr::Const(Constant::Pi))))
    };
    match e {
        Expr::Var(v) if v == name => Some(to),
        Expr::Neg(a) => go(a, Expr::Neg(Box::new(to))),
        Expr::Bin(op, a, b) => match (op, a.uses_var(name), b.uses_var(name)) {
            (BinOp::Add, true, false) => go(a, sub(to, (**b).clone())),
            (BinOp::Add, false, true) => go(b, sub(to, (**a).clone())),
            (BinOp::Sub, true, false) => go(a, add(to, (**b).clone())),
            (BinOp::Sub, false, true) => go(b, sub((**a).clone(), to)),
            (BinOp::Mul, true, false) => go(a, div(to, (**b).clone())),
            (BinOp::Mul, false, true) => go(b, div(to, (**a).clone())),
            (BinOp::Div, true, false) => go(a, mul(to, (**b).clone())),
            (BinOp::Div, false, true) => go(b, div((**a).clone(), to)),
            (BinOp::Pow, true, false) => {
                let k = value(b, params)?;
                let root = |t: Expr| if k == 2.0 { call(Func::Sqrt, t) } else { pow(t, div(num(1.0), (**b).clone())) };
                let base = at(a)?;
                if base >= 0.0 {
                    return go(a, root(to));
                }
                // 負の数の整数乗: 偶数乗なら −(to)^{1/k}、奇数乗なら −(−to)^{1/k}
                if k.fract() != 0.0 {
                    return None;
                }
                let t = if k % 2.0 == 0.0 { to } else { Expr::Neg(Box::new(to)) };
                go(a, Expr::Neg(Box::new(root(t))))
            }
            (BinOp::Pow, false, true) => {
                let ln = |t: Expr| call(Func::Ln, t);
                go(b, if matches!(**a, Expr::Const(Constant::E)) { ln(to) } else { div(ln(to), ln((**a).clone())) })
            }
            _ => None,
        },
        Expr::Call(f, args) => {
            let [a] = args.as_slice() else { return None };
            let v = at(a)?;
            let inner = match f {
                Func::Sqrt => pow(to, num(2.0)),
                Func::Cbrt => pow(to, num(3.0)),
                Func::Exp => call(Func::Ln, to),
                Func::Ln => pow(Expr::Const(Constant::E), to),
                Func::Log10 => pow(num(10.0), to),
                Func::Abs => if v < 0.0 { Expr::Neg(Box::new(to)) } else { to },
                Func::Sin => {
                    let s = call(Func::Asin, to);
                    if v.cos() >= 0.0 { turn(s, 2.0, v)? } else { turn(sub(Expr::Const(Constant::Pi), s), 2.0, v)? }
                }
                Func::Cos => {
                    let c = call(Func::Acos, to);
                    if v.sin() >= 0.0 { turn(c, 2.0, v)? } else { turn(Expr::Neg(Box::new(c)), 2.0, v)? }
                }
                Func::Tan => turn(call(Func::Atan, to), 1.0, v)?,
                Func::Asin => call(Func::Sin, to),
                Func::Acos => call(Func::Cos, to),
                Func::Atan => call(Func::Tan, to),
                Func::Sinh => call(Func::Asinh, to),
                Func::Tanh => call(Func::Atanh, to),
                _ => return None,
            };
            go(a, inner)
        }
        _ => None,
    }
}

/// 有理数の係数の分数式の、分子の根（有理数の根と、2 次以下の因子の根）
fn roots(e: &Expr, name: &str, params: &Params) -> Vec<Expr> {
    let found = || -> Option<Vec<Expr>> {
        let (mut p, _) = poly::to_rational(&term(e, name, params)?, name)?;
        let mut out = Vec::new();
        for q in poly::rational_roots(&p, &crate::exact::Budget::new(WORK)).ok()? {
            out.extend(of_rat(&q));
            let factor = poly::Poly::new(vec![-q.clone(), Rat::from(Int::from(1))]);
            while p.deg() > 0 {
                let (next, rest) = p.divrem(&factor);
                if !rest.is_zero() {
                    break;
                }
                p = next;
            }
        }
        if p.deg() == 2 {
            let c: Vec<Expr> = p.0.iter().map(of_rat).collect::<Option<_>>()?;
            let square = call(Func::Sqrt, sub(mul(c[1].clone(), c[1].clone()), mul(num(4.0), mul(c[2].clone(), c[0].clone()))));
            let half = mul(num(2.0), c[2].clone());
            for s in [add(Expr::Neg(Box::new(c[1].clone())), square.clone()), sub(Expr::Neg(Box::new(c[1].clone())), square)] {
                out.push(div(s, half.clone()));
            }
        }
        Some(out)
    };
    found().unwrap_or_default()
}
