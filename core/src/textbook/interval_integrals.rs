//! 積分の値の行の 1 次結合で決まる等式: $\int_0^1f=2,\ \int_1^3f=5$ の下の $\int_0^3f=7$、$\int f=2,\ \int g=3$ の下の $\int(f+g)=5$。
//!
//! 区間の積分は、全部の端で区切った小さな区間ごとの、関数の積（$f$・$fg$・$xf$）の積分の 1 次式にする。関数の無い項 $x^n$ は値を計算する。
//! 条件の行を掃き出して、問いの式が 0 になれば真、数だけが残れば偽。ほかの文字が残れば、ここでは答えない。[`super::any_integrals`] から呼ぶ

use fieldnum::trees::CollectTree as _;
use super::any_integrals::{expanded, holes, FUNCTIONS};
use super::chance::poly::{self, Frac, Poly};
use crate::exact::num::Rat;
use crate::parser::{parse, parse_with, Expr};

/// 数の項に付ける文字
pub(super) const ONE: &str = "hat_one";

/// 数の多項式（分母は数だけ）
pub(super) fn polynomial(e: &Expr) -> Option<Poly> {
    let Frac(p, q) = poly::read(e, &|n| Some(Frac::of(Poly::var(n))))?;
    let q = q.letters().is_empty().then(|| q.eval(&|_| None)).flatten().filter(|q| *q != Rat::ZERO)?;
    Some(p.scale(&(Rat::ONE / q)))
}

/// 条件 $b=0$（`base`）の下で、`claim` が 0 か。決まらなければ None
pub(super) fn settled(mut base: Vec<Poly>, mut claim: Poly) -> Option<bool> {
    for k in 0..base.len() {
        let Some((key, c)) = base[k].0.iter().find(|(m, _)| !m.contains_key(ONE)).map(|(m, c)| (m.clone(), c.clone())) else { continue };
        let row = base[k].scale(&(Rat::ONE / c));
        for (_, r) in base.iter_mut().enumerate().filter(|(j, _)| *j != k) {
            if let Some(d) = r.0.get(&key).cloned() {
                *r = r.sub(&row.scale(&d));
            }
        }
        if let Some(d) = claim.0.get(&key).cloned() {
            claim = claim.sub(&row.scale(&d));
        }
    }
    let only = |p: &Poly| p.0.keys().all(|m| m.len() == 1 && m.contains_key(ONE));
    // 条件どうしが食い違う
    if base.iter().any(|b| !b.is_zero() && only(b)) {
        return None;
    }
    if claim.is_zero() {
        return Some(true);
    }
    only(&claim).then_some(false)
}

/// 積分 1 つ: 両端と、中身の多項式（$f(x)$ は文字 f、積分の文字は `hat_x`）
struct Part {
    from: Rat,
    to: Rat,
    body: Poly,
}

fn part((range, x, body): &(String, String, String)) -> Option<Part> {
    let number = |t: &str| {
        let p = polynomial(&parse(t).ok()?)?;
        p.letters().is_empty().then(|| p.eval(&|_| None)).flatten()
    };
    let (a, b) = range.split_once(',')?;
    let known: Vec<String> = FUNCTIONS.iter().map(|n| n.to_string()).collect();
    let e = parse_with(body, &known).ok()?.rewrite(&|e| match e {
        Expr::Apply { name, primes: 0, args } if matches!(args.as_slice(), [Expr::Var(v)] if v == x) => Some(Expr::Var(name.clone())),
        Expr::Var(n) if n == x => Some(Expr::Var("hat_x".into())),
        _ => None,
    });
    Some(Part { from: number(a)?, to: number(b)?, body: polynomial(&e)? })
}

/// 式（左 − 右）の、積分の番号の入った文と、積分の並び
struct Line {
    gap: Expr,
    parts: Vec<Part>,
}

fn line(left: &str, right: &str) -> Option<Line> {
    let mut raw = Vec::new();
    let whole = holes(&format!("({right})-({left})"), &mut raw)?;
    Some(Line { gap: parse_with(&whole, &[]).ok()?, parts: raw.iter().map(part).collect::<Option<_>>()? })
}

/// 小さな区間ごとの 1 次式
fn linear(l: &Line, ends: &[Rat]) -> Option<Poly> {
    let mut out = Poly::num(Rat::ZERO);
    for (c, k) in expanded(&l.gap)? {
        let c = polynomial(&c)?;
        let value = match k.as_slice() {
            [] => Poly::var(ONE),
            [j] => {
                let p = &l.parts[*j];
                let mut sum = Poly::num(Rat::ZERO);
                for (m, d) in &p.body.0 {
                    let n = m.get("hat_x").copied().unwrap_or(0);
                    if m.keys().all(|n| !FUNCTIONS.contains(&n.as_str())) {
                        // ∫x^n
                        let power = |v: &Rat| (0..=n).fold(Rat::ONE, |s, _| s * v.clone());
                        let value = (power(&p.to) - power(&p.from)) / Rat::from(i64::from(n) + 1);
                        let mut rest = m.clone();
                        rest.remove("hat_x");
                        sum = sum.add(&Poly([(rest, d.clone() * value)].into_iter().collect_tree()).mul(&Poly::var(ONE))?);
                        continue;
                    }
                    let (low, high, sign) = if p.from <= p.to { (&p.from, &p.to, d.clone()) } else { (&p.to, &p.from, -d.clone()) };
                    for (j, _) in ends.iter().enumerate().filter(|(_, e)| *e >= low && *e < high) {
                        let cell = Poly::var(&format!("hat_cell{j}"));
                        sum = sum.add(&Poly([(m.clone(), sign.clone())].into_iter().collect_tree()).mul(&cell)?);
                    }
                }
                sum
            }
            _ => return None,
        };
        out = out.add(&c.mul(&value)?);
    }
    Some(out)
}

/// 等式 `left = right` が、値の行 `rows`（両辺の組）から決まるか
pub(super) fn decided(left: &str, right: &str, rows: &[(String, String)]) -> Option<bool> {
    let claim = line(left, right)?;
    let rows: Vec<Line> = rows.iter().filter_map(|(a, b)| line(a, b)).collect();
    let mut ends: Vec<Rat> = rows.iter().chain([&claim]).flat_map(|l| &l.parts).flat_map(|p| [p.from.clone(), p.to.clone()]).collect();
    ends.sort();
    ends.dedup();
    if ends.len() > 12 {
        return None;
    }
    let base = rows.iter().filter_map(|l| linear(l, &ends)).collect();
    settled(base, linear(&claim, &ends)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_join_over_intervals() {
        let row = |a: &str, b: &str| (a.to_string(), b.to_string());
        let rows = [row("@int(x,0,1)(f(x))", "2"), row("@int(x,1,3)(f(x))", "5")];
        assert_eq!(decided("@int(x,0,3)(f(x))", "7", &rows), Some(true));
        assert_eq!(decided("@int(t,0,3)(f(t))", "10", &rows), Some(false));
        assert_eq!(decided("@int(x,1,0)(f(x))", "-2", &rows), Some(true));
        assert_eq!(decided("@int(x,0,1)(2f(x)+x)", "((9)/(2))", &rows), Some(true));
        // 決まらない
        assert_eq!(decided("@int(x,0,2)(f(x))", "4", &rows), None);
        assert_eq!(decided("@int(x,0,1)(f(x)^(2))", "4", &rows), None);
    }
}
