//! 1 変数の方程式の、区間で成り立つ解（$\lvert x\rvert = x$ の $x \ge 0$、$\lvert x-1\rvert + \lvert x+1\rvert = 2$ の $-1 \le x \le 1$）。
//!
//! 方程式の解き方（[`super::solve`]）は、絶対値を ± の場合に分け、根号を 2 乗する。分けた先の式が恒等式でも、
//! 成り立つのはその場合の範囲だけなので、「どの $x$ でも成り立つ」とは言えない。ここで元の式に戻って範囲を決める:
//! 1. 式の形が変わりうる所（絶対値・根号・対数の中が 0、分母が 0、逆三角関数の中が ±1）で数直線を区切る
//! 2. 区切りの間では差 $h$ は解析的なので、間の点をいくつか取り、定義域に入って $h = 0$ かを厳密に確かめる
//! 3. 区切りの点は 1 つずつ確かめ、続いた所をつなぐ
//!
//! 区切りを全部は求められない式（$\lfloor x\rfloor$・中が周期的な $\lvert\sin x\rvert$ など）は、範囲を言わずに「見つからない」にする

use super::latex::{to_latex, Style};
use super::solve::{approx, contains, solve_zero, verify};
use super::term::{add, neg, Term};
use super::{ball, values, Budget, Stop};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 数直線の区間。端は (値, 端を含むか)。None は限りなし
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Span {
    pub lo: Option<(Term, bool)>,
    pub hi: Option<(Term, bool)>,
}

impl Span {
    /// f64 の値 v が、許し tol で区間に入るか（端は含めて見る）
    pub fn covers(&self, v: f64, tol: f64) -> bool {
        let end = |e: &Option<(Term, bool)>| e.as_ref().map(|e| approx(&e.0).unwrap_or(f64::NAN));
        end(&self.lo).map_or(true, |a| v >= a - tol) && end(&self.hi).map_or(true, |b| v <= b + tol)
    }
}

/// 定義域の条件（元の式の部分から）
#[derive(Debug, Clone, PartialEq)]
pub enum Need {
    /// 中が 0 以上（√）
    NonNegative(Term),
    /// 中が正（対数）
    Positive(Term),
    /// 0 でない（分母）
    NonZero(Term),
    /// 折れ目（絶対値の中が 0 の所。定義域は狭めない）
    Fold(Term),
}

impl Need {
    pub(crate) fn term(&self) -> &Term {
        match self {
            Need::NonNegative(t) | Need::Positive(t) | Need::NonZero(t) | Need::Fold(t) => t,
        }
    }
    /// x = v で条件が成り立つか（決まらなければ None）
    pub(crate) fn holds(&self, x: &str, v: &Term) -> Option<bool> {
        if let Need::Fold(_) = self {
            return Some(true);
        }
        let Ok(t) = super::diff::subst_checked(self.term(), x, v) else { return Some(false) };
        let s = if t.is_zero() { 0 } else { values::real_sign(&t)? };
        Some(match self {
            Need::NonNegative(_) => s >= 0,
            Need::Positive(_) => s > 0,
            _ => s != 0,
        })
    }
}

fn unknown() -> Stop {
    Stop::NotFound("区間で成り立つ方程式ですが、その範囲を決められません".into())
}

fn one_minus_square(t: &Term) -> Term {
    add(vec![Term::int(1), neg(super::term::pow(t.clone(), Term::int(2)))])
}

/// 正規化した式 t の中の、形が変わりうる所
fn needs_of_term(t: &Term, x: &str, out: &mut Vec<Need>) -> Result<(), Stop> {
    if !contains(t, x) {
        return Ok(());
    }
    match t {
        Term::Sym(_) => {}
        Term::Add(v) | Term::Mul(v) => v.iter().try_for_each(|a| needs_of_term(a, x, out))?,
        Term::Pow(b, e) => {
            needs_of_term(b, x, out)?;
            needs_of_term(e, x, out)?;
            if contains(e, x) {
                if contains(b, x) {
                    out.push(Need::Positive((**b).clone()));
                }
            } else {
                let q = e.as_rat().ok_or_else(unknown)?;
                let negative = super::num::sign(q) < 0;
                if *q.denominator() != super::num::Nat::ONE {
                    out.push(if negative { Need::Positive((**b).clone()) } else { Need::NonNegative((**b).clone()) });
                } else if negative {
                    out.push(Need::NonZero((**b).clone()));
                }
            }
        }
        Term::Fn(f, a) => {
            a.iter().try_for_each(|y| needs_of_term(y, x, out))?;
            needs_of_call(*f, a, out)?;
        }
        _ => return Err(unknown()),
    }
    Ok(())
}

/// 関数の呼び出し f(a) の形が変わりうる所。知らない関数は「分からない」
fn needs_of_call(f: Func, a: &[Term], out: &mut Vec<Need>) -> Result<(), Stop> {
    match (f, a) {
        (Func::Abs, [t]) => out.push(Need::Fold(t.clone())),
        (Func::Sqrt, [t]) => out.push(Need::NonNegative(t.clone())),
        (Func::Ln | Func::Log10, [t]) => out.push(Need::Positive(t.clone())),
        (Func::Tan, [t]) => out.push(Need::NonZero(super::term::call(Func::Cos, vec![t.clone()]))),
        (Func::Asin | Func::Acos, [t]) => out.push(Need::NonNegative(one_minus_square(t))),
        (Func::Atanh, [t]) => out.push(Need::Positive(one_minus_square(t))),
        (Func::Acosh, [t]) => out.push(Need::NonNegative(add(vec![t.clone(), Term::int(-1)]))),
        (Func::Surd, [t, n]) => match n.as_rat().and_then(|n| i64::try_from(n.numerator()).ok().filter(|_| *n.denominator() == super::num::Nat::ONE)) {
            // 奇数乗根は負の数でも実数
            Some(n) if n > 0 && n % 2 == 1 => out.push(Need::Fold(t.clone())),
            Some(n) if n > 0 => out.push(Need::NonNegative(t.clone())),
            _ => return Err(unknown()),
        },
        (Func::Sin | Func::Cos | Func::Sinh | Func::Cosh | Func::Tanh | Func::Exp | Func::Atan | Func::Asinh, [_]) => {}
        _ => return Err(unknown()),
    }
    Ok(())
}

/// 書いた式 e の、正規化で消える所（√x·√x・sin(arcsin x)・(x² − 1)/(x − 1)）も入れた、形が変わりうる所。
/// `term` は部分の式を正規化した式にする。定義した関数は中身を開いて見る（$d(x)=x^2/x$ の $d(x)=x$ は $x\ne0$）
pub fn needs_of_expr(e: &Expr, x: &str, term: &mut dyn FnMut(&Expr) -> Result<Term, Stop>, out: &mut Vec<Need>) -> Result<(), Stop> {
    needs_within(e, x, term, out, 0)
}

/// 定義の中を開く深さの上限（自分を呼ぶ定義で止まるように）
const DEPTH: usize = 12;

fn needs_within(e: &Expr, x: &str, term: &mut dyn FnMut(&Expr) -> Result<Term, Stop>, out: &mut Vec<Need>, depth: usize) -> Result<(), Stop> {
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => {}
        Expr::Neg(a) => needs_within(a, x, term, out, depth)?,
        Expr::Bin(op, a, b) => {
            needs_within(a, x, term, out, depth)?;
            needs_within(b, x, term, out, depth)?;
            match op {
                BinOp::Div => {
                    let t = term(b)?;
                    if contains(&t, x) {
                        out.push(Need::NonZero(t));
                    }
                }
                BinOp::Pow => {
                    // 底と指数だけの式として見る（中は上で見た）
                    let (b, e) = (term(a)?, term(b)?);
                    needs_of_term(&Term::Pow(Box::new(b), Box::new(e)), x, out)?;
                }
                _ => {}
            }
        }
        Expr::Call(f, args) => {
            args.iter().try_for_each(|a| needs_within(a, x, term, out, depth))?;
            let ts = args.iter().map(&mut *term).collect::<Result<Vec<_>, _>>()?;
            if ts.iter().any(|t| contains(t, x)) {
                needs_of_call(*f, &ts, out)?;
            }
        }
        Expr::Apply { args, .. } => {
            args.iter().try_for_each(|a| needs_within(a, x, term, out, depth))?;
            if let Some(body) = crate::expand::inlined(e).filter(|_| args.iter().any(|a| a.uses_var(x))) {
                if depth >= DEPTH {
                    return Err(unknown());
                }
                needs_within(&body, x, term, out, depth + 1)?;
            }
        }
        // 端に x のある積分 $\int_0^xf(t)\,dt$: 中身も端もどこでも滑らかなら、どの x でも決まる
        Expr::Binder { op, args, body, .. } if op == "int" && args.len() == 2 => {
            if !args.iter().chain([&**body]).all(|e| smooth(e, DEPTH)) {
                return Err(unknown());
            }
        }
        _ => return Err(unknown()),
    }
    Ok(())
}

/// 書いた式が、どの文字の値でも滑らかか（和・積・自然数のべき・$e^u$・$\sin$・$\cos$ など。定義した関数は中身で見る）
fn smooth(e: &Expr, depth: usize) -> bool {
    use crate::parser::Constant;
    let go = |e: &Expr| smooth(e, depth);
    let fixed = |e: &Expr| {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        names.is_empty()
    };
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
        Expr::Neg(a) => go(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => go(a) && go(b),
        Expr::Bin(BinOp::Div, a, b) => go(a) && matches!(**b, Expr::Num(v) if v != 0.0),
        Expr::Bin(BinOp::Pow, a, b) => match (&**a, &**b) {
            (a, Expr::Num(k)) if *k >= 0.0 && k.fract() == 0.0 => go(a),
            (Expr::Const(Constant::E), b) => go(b),
            (Expr::Num(a), b) if *a > 0.0 => go(b),
            _ => false,
        },
        Expr::Call(Func::Exp | Func::Sin | Func::Cos | Func::Sinh | Func::Cosh, v) => v.iter().all(go),
        Expr::Apply { args, .. } => depth > 0 && args.iter().all(go) && crate::expand::inlined(e).is_some_and(|b| !matches!(b, Expr::Apply { .. }) && smooth(&b, depth - 1)),
        _ => fixed(e) && matches!(e, Expr::Call(Func::Sqrt, v) if matches!(v.as_slice(), [Expr::Num(a)] if *a >= 0.0)),
    }
}

/// 差 h = 0 の成り立つ区間と、区間から離れた解の点。`domain` は書いた式の側の条件（正規化で消えたもの）
pub fn find(h: &Term, x: &str, domain: &[Need], budget: &Budget) -> Result<(Vec<Span>, Vec<Term>), Stop> {
    let mut needs = domain.to_vec();
    needs_of_term(h, x, &mut needs)?;
    let mut edges: Vec<(f64, Term)> = Vec::new();
    for n in &needs {
        let t = n.term();
        let s = verify(t, x, solve_zero(t, x, budget, 1)?)?;
        if !s.families.is_empty() {
            return Err(unknown());
        }
        // 中がどこでも 0（または区間で 0）の所の端は、その中の式の区切りとして別に入っている
        for p in s.points {
            edges.push((approx(&p).ok_or_else(unknown)?, p));
        }
    }
    edges.sort_by(|a, b| a.0.total_cmp(&b.0));
    edges.dedup_by(|a, b| (a.0 - b.0).abs() <= 1e-12 * (1.0 + b.0.abs()));
    if edges.iter().any(|e| !e.0.is_finite() || e.0.abs() > 1e5) || edges.windows(2).any(|w| w[1].0 - w[0].0 < 1e-5) {
        return Err(unknown());
    }
    let ok = |v: &Term| -> Result<bool, Stop> {
        budget.charge(h.size() as u64 + 1).map_err(|_| Stop::TimeUp)?;
        for n in &needs {
            if !n.holds(x, v).ok_or_else(unknown)? {
                return Ok(false);
            }
        }
        let Ok(t) = super::diff::subst_checked(h, x, v) else { return Ok(false) };
        ball::is_zero(&t, &mut Vec::new()).ok_or_else(unknown)
    };
    // 区切りの間の点（2 進の分数）。どれも同じ答えでなければ、区切りを見落としている
    let between = |a: Option<f64>, b: Option<f64>| -> Result<bool, Stop> {
        let at = |k: f64| match (a, b) {
            (Some(a), Some(b)) => a + (b - a) * [0.137, 0.391, 0.618, 0.873][k as usize],
            (Some(a), None) => a + [0.37, 1.93, 5.3, 17.1][k as usize],
            (None, Some(b)) => b - [0.37, 1.93, 5.3, 17.1][k as usize],
            (None, None) => [-7.3, -0.61, 0.83, 9.7][k as usize],
        };
        let first = ok(&dyadic(at(0.0)))?;
        for k in 1..4 {
            if ok(&dyadic(at(k as f64)))? != first {
                return Err(unknown());
            }
        }
        Ok(first)
    };
    let (mut spans, mut points) = (Vec::new(), Vec::new());
    let mut open: Option<Span> = None;
    for k in 0..=edges.len() {
        let before = k.checked_sub(1).map(|j| &edges[j]);
        let inside = between(before.map(|e| e.0), edges.get(k).map(|e| e.0))?;
        // 左の区切りの点
        if let Some((_, e)) = before {
            let on = ok(e)?;
            match (open.take(), on, inside) {
                (Some(s), true, true) => open = Some(s),
                (Some(s), on, _) => {
                    spans.push(Span { hi: Some((e.clone(), on)), ..s });
                    if inside {
                        open = Some(Span { lo: Some((e.clone(), on)), hi: None });
                    }
                }
                (None, on, true) => open = Some(Span { lo: Some((e.clone(), on)), hi: None }),
                (None, true, false) => points.push(e.clone()),
                (None, false, false) => {}
            }
        } else if inside {
            open = Some(Span::default());
        }
    }
    spans.extend(open);
    Ok((spans, points))
}

/// f64 の値を 2 進の分数の数の式に（|v| ≤ 10⁵ ほど）
fn dyadic(v: f64) -> Term {
    Term::rat((v * (1u64 << 30) as f64).round() as i64, 1 << 30)
}

/// 区間の並びの LaTeX。数直線から点を除いただけなら $x\ne 1$、ほかは $x\le -2$・$-1\le x\le 1$ を並べる
pub fn latex(x: &str, spans: &[Span], st: &Style) -> Vec<String> {
    let punctured = spans.first().is_some_and(|s| s.lo.is_none())
        && spans.last().is_some_and(|s| s.hi.is_none())
        && spans.windows(2).all(|w| matches!((&w[0].hi, &w[1].lo), (Some((a, false)), Some((b, false))) if a == b));
    if punctured && spans.len() > 1 {
        let holes: Vec<Term> = spans.iter().filter_map(|s| s.hi.as_ref().map(|e| e.0.clone())).collect();
        return vec![format!("{x}\\ne {}", super::solve::points_latex(&holes, st))];
    }
    let side = |closed: bool| if closed { "\\le " } else { "<" };
    spans
        .iter()
        .map(|s| match (&s.lo, &s.hi) {
            (None, None) => format!("{x}\\in\\mathbb{{R}}"),
            (Some((a, c)), None) => format!("{x}{}{}", if *c { "\\ge " } else { ">" }, to_latex(a, st)),
            (None, Some((b, c))) => format!("{x}{}{}", side(*c), to_latex(b, st)),
            (Some((a, c)), Some((b, d))) => format!("{}{}{x}{}{}", to_latex(a, st), side(*c), side(*d), to_latex(b, st)),
        })
        .collect()
}
