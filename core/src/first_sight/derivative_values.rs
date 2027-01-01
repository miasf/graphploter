//! 1 点での $n$ 階の微分係数の公式 $f(x)=\frac1{1-x}$ の下の $f^{(n)}(0)=n!$・$f(x)=xe^x$ の下の $f^{(n)}(0)=n$・
//! $f(x)=\log(1+x)$ の下の $f^{(n)}(0)=(-1)^{n-1}(n-1)!$（$n\ge1$）。どの $x$ でもの公式は [`crate::views::nth_derivatives`]。
//!
//! 1. $f$ か $f'$ を $g$ とし、$Ag'=Bg$（$A,B$ は多項式）を見つける（有理式・$e^{p(x)}$・平方根などの積）
//! 2. 両辺を $n$ 回微分して $x=c$ と置くと、$a_n=g^{(n)}(c)$ の漸化式 $\sum_k\binom nk\left(A^{(k)}(c)a_{n+1-k}-B^{(k)}(c)a_{n-k}\right)=0$ になる
//! 3. $A(c)\ne0$ なら（$A(c)=0,\ A'(c)\ne0$ なら $n>\frac{B(c)}{A'(c)}$ で）、$a_n$ は初めの値から決まる。右辺の式が同じ漸化式を満たし（式のまま示す）、初めの値が等しければ真
//! 4. 初めの 8 個のどれかが違えば偽（その $n$ が反例）。どちらでもなければ、今までの道へ

use crate::discrete::letters::proved;
use crate::eval::Params;
use crate::exact::poly::{from_poly, to_poly, to_rational};
use crate::exact::term::{add, mul, neg, Atom, Term};
use crate::exact::{diff::diff, diff::subst_checked, solve::contains};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use crate::textbook::Sheet;

/// 比べる初めの値の数
const FIRST: usize = 8;

/// 対数微分 $\frac{t'}t$ の、分子と分母の多項式
fn ratio(t: &Term, x: &str) -> Option<(Term, Term)> {
    if !contains(t, x) {
        return Some((Term::zero(), Term::one()));
    }
    let join = |(p, q): (Term, Term), (r, s): (Term, Term)| (add(vec![mul(vec![p, s.clone()]), mul(vec![r, q.clone()])]), mul(vec![q, s]));
    match t {
        Term::Mul(v) => v.iter().try_fold((Term::zero(), Term::one()), |a, t| Some(join(a, ratio(t, x)?))),
        // e^{p(x)}・u(x)^定数
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => Some((from_poly(&to_poly(&diff(e, x).ok()?, x)?, x), Term::one())),
        Term::Fn(Func::Exp, v) => Some((from_poly(&to_poly(&diff(v.first()?, x).ok()?, x)?, x), Term::one())),
        Term::Pow(b, e) if e.as_rat().is_some() => {
            let (p, q) = ratio(b, x)?;
            Some((mul(vec![(**e).clone(), p]), q))
        }
        _ => {
            let (n, d) = to_rational(t, x)?;
            let (n, d) = (from_poly(&n, x), from_poly(&d, x));
            let (dn, dd) = (diff(&n, x).ok()?, diff(&d, x).ok()?);
            Some((add(vec![mul(vec![dn, d.clone()]), neg(mul(vec![dd, n.clone()]))]), mul(vec![n, d])))
        }
    }
}

/// 多項式の、$x=c$ での 0 階・1 階…の微分係数
fn jets(p: &Term, x: &str, c: &Term) -> Option<Vec<Term>> {
    let p = to_poly(p, x)?;
    let mut now = from_poly(&p, x);
    let mut out = Vec::new();
    for _ in 0..=p.deg().max(0) {
        out.push(subst_checked(&now, x, c).ok()?);
        now = diff(&now, x).ok()?;
    }
    Some(out)
}

fn num(v: usize) -> Expr {
    Expr::Num(v as f64)
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// $\binom nk$ を $n$ の式で
fn choose(n: &Expr, k: usize) -> Expr {
    let top = (0..k).fold(num(1), |t, j| bin(BinOp::Mul, t, bin(BinOp::Sub, n.clone(), num(j))));
    bin(BinOp::Div, top, num((1..=k).product::<usize>().max(1)))
}

struct Claim {
    f: String,
    order: String,
    point: String,
    right: String,
}

/// `f^((n))(c)=式`
fn claim(line: &str) -> Option<Claim> {
    let (l, r) = line.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let l: String = l.chars().filter(|c| !c.is_whitespace()).collect();
    let (f, rest) = l.split_once("^((")?;
    let (order, rest) = rest.split_once("))(")?;
    let point = rest.strip_suffix(')')?;
    let letter = |t: &str| t.len() == 1 && t.starts_with(|c: char| c.is_ascii_lowercase());
    (letter(f) && matches!(order, "n" | "k" | "m") && !r.contains(['<', '>', ',', ';', '⦃', '⟦', '@', '\''])).then(|| Claim { f: f.into(), order: order.into(), point: point.into(), right: r.trim().into() })
}

pub(super) fn read(line: &str, others: &[&str], sheet: &Sheet) -> Option<String> {
    if !line.contains("^((") {
        return None;
    }
    let c = claim(line)?;
    if sheet.params.contains_key(&c.order) || sheet.params.contains_key(&c.f) || !super::names(&c.point).is_empty() {
        return None;
    }
    // f(x)=… の行はちょうど 1 つ
    let mut rows = others.iter().filter_map(|l| {
        let (h, body) = l.split_once('=')?;
        let h: String = h.chars().filter(|c| !c.is_whitespace()).collect();
        let x = h.strip_prefix(&c.f)?.strip_prefix('(')?.strip_suffix(')')?.to_string();
        Some((x, body.trim()))
    });
    let (x, body) = rows.next().filter(|_| rows.next().is_none())?;
    if body.contains(['=', '⦃', '⟦', '@', '…']) {
        return None;
    }
    let read = |t: &str| crate::parser::parse(t).ok();
    let (body, right, point) = (read(body)?, read(&c.right)?, read(&c.point)?);
    let only = |e: &Expr, v: &str| {
        let mut used = Vec::new();
        e.collect_vars(&mut used);
        used.iter().all(|n| n == v)
    };
    if !only(&body, &x) || !only(&right, &c.order) {
        return None;
    }
    let none = Params::new();
    let (holds, from) = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || judged(&body, &x, &point, &right, &c.order, &none)).0?;
    let n = &c.order;
    super::told(match holds {
        Ok(()) => format!("成り立つ（真）。{n} ≥ {from} の全部の整数で等しい（{} を {n} 回微分して x = {} と置いた漸化式を、右辺の式も満たし、初めの値も等しい）", if from == 0 { format!("{} の満たす微分方程式", c.f) } else { format!("{}′ の満たす微分方程式", c.f) }, c.point),
        Err((k, l, r)) => format!("成り立たない（偽）。反例: {n} = {k} のとき、左辺 {l}・右辺 {r}"),
    })
}

type Judged = (Result<(), (usize, String, String)>, usize);

fn judged(body: &Expr, x: &str, point: &Expr, right: &Expr, n: &str, params: &Params) -> Option<Judged> {
    let t = crate::exact::term_in(body, params, &[x.to_string()])?;
    let c = crate::exact::term_in(point, params, &[])?;
    // 初めの値
    let mut values = Vec::new();
    let mut now = t.clone();
    for _ in 0..FIRST {
        values.push(subst_checked(&now, x, &c).ok()?);
        now = diff(&now, x).ok()?;
    }
    let at = |k: usize| crate::exact::term_in(&right.substitute(&|v| (v == n).then(|| num(k))), params, &[]).filter(|t| t.is_number() && !t.has_division_by_zero());
    let same = |k: usize| -> Option<bool> {
        let gap = add(vec![values[k].clone(), neg(at(k)?)]);
        if gap.is_zero() || crate::limits_state::shown_zero(&gap) { Some(true) } else { crate::exact::values::real_sign(&gap).map(|s| s == 0) }
    };
    for k in 1..FIRST {
        if same(k) == Some(false) {
            let show = |t: &Term| crate::exact::solve::approx(t).map(crate::critical::num_text);
            return Some((Err((k, show(&values[k])?, show(&at(k)?)?)), 0));
        }
    }
    // $f''=cf$（$\sin ax$・$\cos ax$・$\cosh ax$）なら $a_{n+2}=ca_n$
    let free = [n.to_string()];
    let twice = diff(&t, x).and_then(|d| diff(&d, x)).ok()?;
    let rate = crate::exact::term::div(twice, t.clone());
    if let Some(rate) = rate.as_rat().filter(|_| (0..FIRST).all(|k| same(k) == Some(true))) {
        let after = right.substitute(&|v| (v == n).then(|| bin(BinOp::Add, Expr::Var(n.into()), num(2))));
        let now = bin(BinOp::Mul, crate::judge::closed::expr(&Term::Num(rate.clone()))?, right.clone());
        if proved(&after, &now, &free, &free, params) {
            return Some((Ok(()), 0));
        }
    }
    // g = f なら a_n の番号は n から、g = f′ なら n+1 から
    for from in 0..=1usize {
        if !(from..FIRST).all(|k| same(k) == Some(true)) {
            continue;
        }
        let g = if from == 0 { t.clone() } else { diff(&t, x).ok()? };
        let Some((b, a)) = ratio(&g, x) else { continue };
        let (Some(a), Some(b)) = (jets(&a, x, &c), jets(&b, x, &c)) else { continue };
        let mut deep = a.len().max(b.len() + 1);
        if a[0].is_zero() {
            // $c$ で $g=(x-c)^r\cdots$ となる所: $a_n$ の係数は $nA'(c)-B(c)$。$n>r=\frac{B(c)}{A'(c)}$ なら 0 でない
            let (Some(p), Some(q)) = (a.get(1).filter(|t| !t.is_zero()), b.first()) else { continue };
            let Some(r) = crate::exact::term::div(q.clone(), p.clone()).as_rat().map(|r| r.to_f64().value()) else { continue };
            if !(0.0..FIRST as f64).contains(&r) {
                continue;
            }
            deep = deep.max(r.floor() as usize + 1);
        } else if crate::exact::values::real_sign(&a[0]).is_none_or(|s| s == 0) {
            continue;
        }
        if deep + 1 >= FIRST - from {
            continue;
        }
        // m = n + deep と置くと、漸化式に出る番号はどれも from 以上
        let m = bin(BinOp::Add, Expr::Var(n.into()), num(deep));
        let term = |shift: usize| right.substitute(&|v| (v == n).then(|| bin(BinOp::Add, Expr::Var(n.into()), num(shift + from))));
        let mut sum = num(0);
        for (v, up, sign) in [(&a, 1, BinOp::Add), (&b, 0, BinOp::Sub)] {
            for (k, c) in v.iter().enumerate().filter(|(_, c)| !c.is_zero()) {
                let c = crate::judge::closed::expr(c)?;
                sum = bin(sign, sum, bin(BinOp::Mul, bin(BinOp::Mul, choose(&m, k), c), term(deep + up - k)));
            }
        }
        if proved(&sum, &num(0), &free, &free, params) {
            return Some((Ok(()), from));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn say(f: &str, c: &str, right: &str) -> Option<bool> {
        let read = |t: &str| crate::parser::parse(t).unwrap();
        judged(&read(f), "x", &read(c), &read(right), "n", &Params::new()).map(|j| j.0.is_ok())
    }

    #[test]
    fn closed_forms_of_the_values() {
        for (f, c, right, want) in [
            ("1/(1-x)", "0", "n!", true),
            ("1/(1-x)", "0", "(n+1)!", false),
            ("1/(1+x)", "0", "(-1)^n n!", true),
            ("1/(1-x)^(2)", "0", "(n+1)!", true),
            ("x e^(x)", "0", "n", true),
            ("x^(2) e^(x)", "0", "n(n-1)", true),
            ("x^(2) e^(x)", "0", "n^(2)", false),
            ("e^(2x)", "0", "2^n", true),
            ("e^(2x)", "0", "2n", false),
            ("ln(1+x)", "0", "(-1)^(n-1)(n-1)!", true),
            ("ln(1+x)", "0", "(-1)^(n)(n-1)!", false),
            ("1/x", "1", "(-1)^n n!", true),
            ("sin x", "0", "sin((n pi)/2)", true),
            ("cos(2x)", "0", "2^n cos((n pi)/2)", true),
            ("sin x", "0", "cos((n pi)/2)", false),
        ] {
            assert_eq!(say(f, c, right), Some(want), "{f} {c} {right}");
        }
    }
}
