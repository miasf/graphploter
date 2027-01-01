//! 固有値の並びのエントロピー $-\sum_k\lambda_k\log_2\lambda_k$。$\operatorname{entropy}(\rho)$（ρ は密度行列か、確率の並び）と、
//! 0 の固有値がある $\operatorname{tr}(\rho\log\rho)$。どちらも $0\log0=0$（$\lambda\to0$ の極限）と約束する
//!
//! 固有値は、0 でない成分でつながったブロックに分けてから、大きさ 1・2 は根の公式で、有理数の成分なら固有多項式の因数分解で、式のまま求める。ほかは小数

use fieldnum::decompose::{hermitian_eigen, C};

use crate::exact::matrix::{is_zero, EMat};
use crate::exact::term::{add, div, mul, pow, sub, Atom, Term};
use crate::exact::{ball, values, Stop};
use crate::expand::linalg::Mat;
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 0 とみなす固有値（トレースとの割合）
const TINY: f64 = 1e-12;

pub(crate) const PROMISE: &str = "0 の固有値の項は 0 と約束します（0 log 0 = 0）";

/// 数の共役
pub(crate) fn conj(t: &Term) -> Term {
    match crate::exact::term::re_im(t) {
        Some((re, im)) if im.is_zero() => re,
        Some((re, im)) => sub(re, mul(vec![Term::Atom(Atom::I), im])),
        None => crate::exact::term::call(Func::Conj, vec![t.clone()]),
    }
}

/// 値（実部・虚部）
pub(crate) fn number(t: &Term) -> Option<(f64, f64)> {
    if !t.is_number() {
        return None;
    }
    ball::value(t, 64).ok().map(|b| b.to_f64()).filter(|v| v.0.is_finite() && v.1.is_finite())
}

/// 成分どうしが 0 でない所でつながった番号の集まり
fn blocks(m: &EMat) -> Vec<Vec<usize>> {
    let n = m.rows;
    let mut group: Vec<usize> = (0..n).collect();
    for i in 0..n {
        for j in 0..n {
            if i != j && group[i] != group[j] && !is_zero(m.at(i, j)) {
                let (a, b) = (group[i], group[j]);
                group.iter_mut().filter(|g| **g == a).for_each(|g| *g = b);
            }
        }
    }
    let mut out: Vec<Vec<usize>> = Vec::new();
    for i in 0..n {
        match out.iter_mut().find(|b| group[b[0]] == group[i]) {
            Some(b) => b.push(i),
            None => out.push(vec![i]),
        }
    }
    out
}

/// 数だけのエルミート行列の、式のままの固有値（大きい順）。式で書けなければ None
pub(crate) fn exact_values(m: &EMat) -> Option<Vec<Term>> {
    let mut out: Vec<(f64, Term)> = Vec::new();
    let half = || Term::rat(1, 2);
    for b in blocks(m) {
        let found: Vec<Term> = match b.as_slice() {
            [i] => vec![m.at(*i, *i).clone()],
            [i, j] => {
                // (a + d)/2 ± √(((a − d)/2)² + |b|²)
                let (a, c, d) = (m.at(*i, *i), m.at(*i, *j), m.at(*j, *j));
                let gap = mul(vec![half(), sub(a.clone(), d.clone())]);
                let inside = crate::exact::commands::expand(&add(vec![pow(gap, Term::int(2)), mul(vec![c.clone(), conj(c)])]));
                let root = pow(inside, half());
                let middle = mul(vec![half(), add(vec![a.clone(), d.clone()])]);
                vec![add(vec![middle.clone(), root.clone()]), sub(middle, root)]
            }
            many => {
                let a: Vec<Term> = many.iter().flat_map(|i| many.iter().map(move |j| m.at(*i, *j).clone())).collect();
                let roots = crate::exact::eigen::real_roots(&EMat { rows: many.len(), cols: many.len(), a }).ok()??;
                roots.into_iter().flat_map(|(t, k)| vec![t; k]).collect()
            }
        };
        for t in found {
            out.push((number(&t)?.0, t));
        }
    }
    out.sort_by(fieldnum::sorts::by_first_down);
    Some(out.into_iter().map(|p| p.1).collect())
}

/// エルミート行列の固有値（小数。大きい順）
pub(crate) fn numeric_values(n: usize, a: &[(f64, f64)]) -> Option<Vec<f64>> {
    let mut v = hermitian_eigen(n, &a.iter().map(|z| C(z.0, z.1)).collect::<Vec<_>>())?.0;
    v.sort_by(|a, b| b.total_cmp(a));
    Some(v)
}

/// 0 か正か負か（決まらなければ None）
fn sign(t: &Term) -> Option<i32> {
    if is_zero(t) { Some(0) } else { values::real_sign(t).or_else(|| number(t).filter(|v| v.0.abs() > 1e-9).map(|v| if v.0 > 0.0 { 1 } else { -1 })) }
}

/// $-\sum\lambda\ln\lambda$（式のまま。0 は飛ばす）。負の数・符号の決まらない数があれば None
fn exact_nats(values: &[Term]) -> Option<Term> {
    let mut parts = Vec::new();
    for v in values {
        match sign(v)? {
            0 => {}
            1 => parts.push(mul(vec![Term::int(-1), v.clone(), crate::exact::term::call(Func::Ln, vec![v.clone()])])),
            _ => return None,
        }
    }
    Some(crate::exact::commands::expand(&add(parts)))
}

/// $-\sum\lambda\log_2\lambda$
pub(crate) fn exact_bits(values: &[Term]) -> Option<Term> {
    let two = crate::exact::term::call(Func::Ln, vec![Term::int(2)]);
    Some(crate::exact::commands::expand(&div(exact_nats(values)?, two)))
}

pub(crate) fn numeric_bits(values: &[f64]) -> f64 {
    let v = -values.iter().filter(|v| **v > 0.0).map(|v| v * v.log2()).sum::<f64>();
    // −0 と丸めの誤差を 0 に
    if v.abs() < 1e-15 { 0.0 } else { v }
}

/// 数だけの成分（スライダーは今の値。使ったと数える）
pub(crate) fn numbers(x: &Expander, items: &[Expr]) -> Option<Vec<(f64, f64)>> {
    let v = items.iter().map(|e| x.constant_value(e).map(|z| (z.re, z.im))).collect::<Option<Vec<_>>>()?;
    crate::expand::note_names(items);
    Some(v)
}

/// 正方行列が密度行列か（エルミート・固有値が 0 以上・トレースが 1）を調べて、固有値を返す
fn density(n: usize, a: &[(f64, f64)]) -> Result<Vec<f64>, String> {
    let size = a.iter().fold(0.0f64, |m, z| m.max(z.0.hypot(z.1)));
    if (0..n).any(|i| (0..n).any(|j| (a[i * n + j].0 - a[j * n + i].0).hypot(a[i * n + j].1 + a[j * n + i].1) > 1e-9 * size)) {
        return Err("密度行列は、エルミート行列（転置の共役が自分と同じ）です".into());
    }
    let trace: f64 = (0..n).map(|i| a[i * n + i].0).sum();
    if (trace - 1.0).abs() > 1e-9 {
        return Err(format!("規格化されていません（トレースが 1 でなく {}）。トレースで割った行列にしてください", super::short(trace)));
    }
    let v = numeric_values(n, a).ok_or("固有値を計算できませんでした")?;
    match v.last() {
        Some(l) if *l < -1e-9 => Err(format!("負の固有値 {} があるので、密度行列ではありません", super::short(*l))),
        // 丸めの誤差で 0・1 からずれた固有値を戻す
        _ => Ok(v.into_iter().map(|l| if l < TINY { 0.0 } else if (l - 1.0).abs() < TINY { 1.0 } else { l }).collect()),
    }
}

fn probabilities(a: &[(f64, f64)]) -> Result<Vec<f64>, String> {
    if a.iter().any(|z| z.1 != 0.0 || z.0 < 0.0) {
        return Err("確率の並びは、0 以上の数にしてください".into());
    }
    let sum: f64 = a.iter().map(|z| z.0).sum();
    if (sum - 1.0).abs() > 1e-9 {
        return Err(format!("規格化されていません（和が 1 でなく {}）", super::short(sum)));
    }
    Ok(a.iter().map(|z| z.0).collect())
}

/// `entropy(ρ)`（ρ は正方行列か、数の並び）。どちらでもなければ None（出力の情報の量など、今までの読み）
pub(crate) fn value(x: &mut Expander, args: &[Expr]) -> Option<Result<Val, String>> {
    let [a] = args else { return None };
    let Val::S(v) = x.val(a).ok()? else { return None };
    let m = Mat::of(&v)?;
    let a = numbers(x, &m.items)?;
    let found = if m.cols == 1 {
        crate::expand::add_note("確率の並び p の −Σ p log₂ p（ビット）。0 log 0 = 0 と約束します");
        probabilities(&a)
    } else if m.rows == m.cols {
        crate::expand::add_note("ρ の固有値 λ の −Σ λ log₂ λ（ビット）。0 log 0 = 0 と約束します");
        density(m.rows, &a)
    } else {
        Err(format!("entropy には、正方行列か確率の並びを書いてください（{}です）", m.describe()))
    };
    Some(found.map(|v| Val::S(Expr::Num(numeric_bits(&v)))))
}

/// 厳密値の道の `entropy(ρ)`（[`value`] が受けた引数だけ）
pub(crate) fn exact(t: &Term) -> Result<Term, Stop> {
    let no = |s: &str| Stop::NotFound(s.into());
    let m = EMat::of_term(t).filter(|m| m.a.iter().all(Term::is_number)).ok_or_else(|| no("数の成分だけで書いた行列にしてください"))?;
    let v = if m.cols == 1 { m.a.clone() } else { exact_values(&m).ok_or_else(|| no("固有値を式で書けません"))? };
    exact_bits(&v).ok_or_else(|| no("固有値の符号が決まりません"))
}

/// 積・商を、掛ける因子（真）と割る因子に
fn factors<'a>(e: &'a Expr, up: bool, out: &mut Vec<(&'a Expr, bool)>) {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            factors(a, up, out);
            factors(b, up, out);
        }
        Expr::Bin(BinOp::Div, a, b) => {
            factors(a, up, out);
            factors(b, !up, out);
        }
        e => out.push((e, up)),
    }
}

/// $\operatorname{tr}(M\log M)$ の中身なら、M と、残りの数の因子
type Logarithmic<'a> = (&'a Expr, Vec<(&'a Expr, bool)>);

fn logarithmic(e: &Expr) -> Option<Logarithmic<'_>> {
    let mut list = Vec::new();
    factors(e, true, &mut list);
    let inside = |f: &(&Expr, bool)| match f {
        (Expr::Call(Func::Ln, a), true) => a.first().cloned(),
        _ => None,
    };
    let at = list.iter().position(|f| inside(f).is_some_and(|m| list.iter().any(|(g, up)| *up && **g == m)))?;
    let m = inside(&list.remove(at))?;
    let own = list.iter().position(|(g, up)| *up && **g == m)?;
    Some((list.remove(own).0, list))
}

/// 0 の固有値があって $\log M$ が無いときの $\operatorname{tr}(M\log M)=\sum\lambda\log\lambda$（$0\log0=0$）。M が固有値 0 以上のエルミート行列のときだけ
pub(crate) fn trace_log(x: &mut Expander, e: &Expr) -> Option<Expr> {
    let (m, rest) = logarithmic(e)?;
    let v = x.scalar(m).ok()?;
    let m = Mat::of(&v).filter(|m| m.rows == m.cols && m.rows > 1)?;
    let a = numbers(x, &m.items)?;
    let trace: f64 = (0..m.rows).map(|i| a[i * m.rows + i].0).sum();
    if trace.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return None;
    }
    let unit: Vec<(f64, f64)> = a.iter().map(|z| (z.0 / trace, z.1 / trace)).collect();
    let values = density(m.rows, &unit).ok()?;
    let total: f64 = values.iter().map(|l| l * trace).filter(|l| *l > 0.0).map(|l| l * l.ln()).sum();
    let mut out = Expr::Num(if total == 0.0 { 0.0 } else { total });
    for (f, up) in rest {
        let f = x.scalar(f).ok().filter(|f| Mat::of(f).is_none())?;
        out = Expr::Bin(if up { BinOp::Mul } else { BinOp::Div }, Box::new(out), Box::new(f));
    }
    crate::expand::add_note(PROMISE);
    Some(out)
}

/// 厳密値の道の [`trace_log`]。`read` は式を項に
pub(crate) fn exact_trace_log(e: &Expr, read: &mut dyn FnMut(&Expr) -> Result<Term, Stop>) -> Option<Result<Term, Stop>> {
    let (m, rest) = logarithmic(e)?;
    let m = EMat::of_term(&read(m).ok()?).filter(|m| m.rows == m.cols && m.rows > 1 && m.a.iter().all(Term::is_number))?;
    if (0..m.rows).any(|i| (0..m.rows).any(|j| !is_zero(&sub(m.at(i, j).clone(), conj(m.at(j, i)))))) {
        return None;
    }
    // 固有値が 0 以上と分かるときだけ
    let mut out = vec![mul(vec![Term::int(-1), exact_nats(&exact_values(&m)?)?])];
    for (f, up) in rest {
        match read(f) {
            Ok(t) if EMat::of_term(&t).is_none() => out.push(if up { t } else { pow(t, Term::int(-1)) }),
            Ok(_) => return None,
            Err(e) => return Some(Err(e)),
        }
    }
    Some(Ok(crate::exact::commands::expand(&mul(out))))
}

/// Σ の中の $p\log_bp$ の命令 `@plogp(p,b)`
pub(crate) const PLOGP: &str = "plogp";
const ZERO_TERM: &str = "p = 0 の項は 0 と約束します（0 log 0 = 0）";

pub(crate) fn plogp(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [p, b] = args else { return Err("p log p の書き方が違います".into()) };
    let v = x.scalar(p)?;
    if x.constant_value(&v).is_some_and(|c| c.re == 0.0 && c.im == 0.0) {
        crate::expand::add_note(ZERO_TERM);
        return Ok(Val::S(Expr::Num(0.0)));
    }
    let log = |e: Expr| Expr::Call(Func::Ln, vec![e]);
    let base = x.scalar(b)?;
    let value = log(v.clone());
    let value = if matches!(base, Expr::Const(crate::parser::Constant::E)) { value } else { Expr::Bin(BinOp::Div, Box::new(value), Box::new(log(base))) };
    Ok(Val::S(Expr::Bin(BinOp::Mul, Box::new(v), Box::new(value))))
}

pub(crate) fn exact_plogp(p: Term, base: Term) -> Term {
    if is_zero(&p) {
        crate::expand::add_note(ZERO_TERM);
        return Term::zero();
    }
    let log = |t: Term| crate::exact::term::call(Func::Ln, vec![t]);
    let value = log(p.clone());
    mul(vec![p, if base == Term::Atom(Atom::E) { value } else { div(value, log(base)) }])
}
