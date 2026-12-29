//! 不定積分の、`integrate.rs` の規則で見つからなかった後に試す 2 つの形。どちらも、答えを微分して中身に戻ることを確かめてから返す。
//!
//! - [`with_absolute`]: 1 次式の絶対値。$\int(a+b\lvert l\rvert)dx=\int a\,dx+\frac{\lvert l\rvert}{l}\bigl(B(x)-B(c)\bigr)$（$B'=bl$、$l(c)=0$）。
//!   $a, b$ が多項式なら $l$ で割り切れて、$\int\lvert x\rvert dx=\frac{x\lvert x\rvert}2$ のように、折れ目でつながった式になる
//! - [`of_product`]: 積の微分の逆。項 $T=u'v$ を 1 つ選んで $u=\int\frac Tv$ とし、$f-(uv)'$ が 0 か、前より項が少なく積分できるもの。
//!   $\int\frac{xe^x}{(x+1)^2}dx=\frac{e^x}{x+1}$ のように、項ごとには積分できない和に効く

use super::assume::Assumptions;
use super::integrate::{antiderivative_with, has};
use super::poly::{self, from_poly};
use super::term::{add, call, mul, neg, pow, Term};
use super::zero_test::{derivative_is, Verdict};
use super::{Budget, Stop};
use crate::functions::Func;

/// 調べる項の数・項の中の因子の数の上限（組み合わせは積で増える）
const MOST_TERMS: usize = 6;
const MOST_FACTORS: usize = 5;

/// 原始関数と、規則の名前
pub(super) type Found = Option<(Term, Vec<&'static str>)>;

fn terms_of(t: &Term) -> Vec<Term> {
    match super::commands::expand(t) {
        Term::Add(v) => v,
        o => vec![o],
    }
}

fn factors(t: &Term) -> Vec<Term> {
    if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] }
}

pub(super) fn search(f: &Term, x: &str, asm: &Assumptions) -> Result<Found, Stop> {
    if let Some(g) = with_absolute(f, x, asm)? {
        return Ok(Some((g, vec!["不定積分: 絶対値の折れ目の左右で原始関数をつなぐ"])));
    }
    Ok(of_product(f, x, asm)?.map(|g| (g, vec!["不定積分: 積の微分の逆"])))
}

/// 1 次式 l の絶対値を含む項の (l, |l| の係数)
fn absolute(t: &Term, x: &str) -> Option<(Term, Term)> {
    let mut found = None;
    let mut rest = Vec::new();
    for g in factors(t) {
        match &g {
            Term::Fn(Func::Abs, a) if a.len() == 1 && has(&a[0], x) && found.is_none() => found = Some(a[0].clone()),
            _ => rest.push(g),
        }
    }
    let l = found?;
    let p = poly::to_poly(&l, x)?;
    (p.deg() == 1).then(|| (l, mul(rest)))
}

fn with_absolute(f: &Term, x: &str, asm: &Assumptions) -> Result<Option<Term>, Stop> {
    let mut plain = Vec::new();
    let mut out = Vec::new();
    for t in terms_of(f) {
        let Some((l, b)) = absolute(&t, x) else {
            plain.push(t);
            continue;
        };
        let (Some(b), Some(lp)) = (poly::to_poly(&b, x), poly::to_poly(&l, x)) else { return Ok(None) };
        // B = ∫ b l（多項式）。B(x) − B(c) は l で割り切れる
        let bl = b.mul(&lp);
        let Some(primitive) = antiderivative_with(&from_poly(&bl, x), x, asm)?.and_then(|g| poly::to_poly(&g, x)) else { return Ok(None) };
        let (quotient, _) = primitive.divrem(&lp);
        out.push(mul(vec![call(Func::Abs, vec![l]), from_poly(&quotient, x)]));
    }
    if out.is_empty() {
        return Ok(None);
    }
    let plain = add(plain);
    if !plain.is_zero() {
        let Some(g) = antiderivative_with(&plain, x, asm)? else { return Ok(None) };
        out.push(g);
    }
    let g = add(out);
    // 折れ目を除いて、微分が中身に戻るか（絶対値の微分 l/|l| は記号の 0 判定に乗らないので、折れ目の両側の式で）
    Ok(both_sides(&g, f, x).then_some(g))
}

/// 絶対値を外した 2 通り（全部の |l| を ±l に。折れ目の同じ側の組だけ）で、g′ = f か
fn both_sides(g: &Term, f: &Term, x: &str) -> bool {
    let mut ls = Vec::new();
    collect(g, x, &mut ls);
    collect(f, x, &mut ls);
    // 折れ目の位置の順に並べ、その間の区間ごとに符号を決める
    let mut cuts: Vec<(f64, Term, bool)> = Vec::new();
    for l in ls {
        let Some(p) = poly::to_poly(&l, x).filter(|p| p.deg() == 1) else { return false };
        let at = Term::Num(-(p.0[0].clone() / p.0[1].clone()));
        let Some(v) = super::ode::real_value(&at) else { return false };
        cuts.push((v, l, super::num::sign(&p.0[1]) > 0));
    }
    let mut at: Vec<f64> = cuts.iter().map(|c| c.0).collect();
    at.sort_by(f64::total_cmp);
    at.dedup();
    let mut probes = vec![at.first().map_or(0.0, |v| v - 1.0)];
    probes.extend(at.windows(2).map(|w| 0.5 * (w[0] + w[1])));
    probes.extend(at.last().map(|v| v + 1.0));
    probes.iter().all(|&p| {
        let open = |t: &Term| {
            cuts.iter().fold(t.clone(), |t, (c, l, up)| {
                let positive = (p > *c) == *up;
                swap(&t, l, &if positive { l.clone() } else { neg(l.clone()) })
            })
        };
        derivative_is(&open(g), &open(f), x) == Verdict::Zero
    })
}

/// 式の中の |l| の l を集める
fn collect(t: &Term, x: &str, out: &mut Vec<Term>) {
    match t {
        Term::Add(v) | Term::Mul(v) => v.iter().for_each(|t| collect(t, x, out)),
        Term::Pow(b, e) => {
            collect(b, x, out);
            collect(e, x, out);
        }
        Term::Fn(Func::Abs, a) if a.len() == 1 && has(&a[0], x) => {
            if !out.contains(&a[0]) {
                out.push(a[0].clone());
            }
        }
        Term::Fn(_, a) => a.iter().for_each(|t| collect(t, x, out)),
        _ => {}
    }
}

/// |l| を `to` に
fn swap(t: &Term, l: &Term, to: &Term) -> Term {
    let go = |t: &Term| swap(t, l, to);
    match t {
        Term::Add(v) => add(v.iter().map(go).collect()),
        Term::Mul(v) => mul(v.iter().map(go).collect()),
        Term::Pow(b, e) => pow(go(b), go(e)),
        Term::Fn(Func::Abs, a) if a.len() == 1 && a[0] == *l => to.clone(),
        Term::Fn(f, a) => call(*f, a.iter().map(go).collect()),
        _ => t.clone(),
    }
}

/// 項の中の有理式を部分分数に分けた項の並び（$\frac{x}{(x+1)^2}e^x$ → $\frac{e^x}{x+1}-\frac{e^x}{(x+1)^2}$）
fn split(t: &Term, x: &str) -> Vec<Term> {
    let (rational, rest): (Vec<Term>, Vec<Term>) = factors(t).into_iter().partition(|g| poly::to_rational(g, x).is_some());
    if rest.iter().all(|g| !has(g, x)) {
        return vec![t.clone()];
    }
    let Some((n, d)) = poly::to_rational(&mul(rational), x).filter(|(_, d)| d.deg() > 0) else { return vec![t.clone()] };
    let Some((whole, parts)) = poly::apart(&n, &d, &Budget::new(20_000)) else { return vec![t.clone()] };
    let rest = mul(rest);
    let mut out = Vec::new();
    if !whole.is_zero() {
        out.push(mul(vec![from_poly(&whole, x), rest.clone()]));
    }
    for (a, q, k) in parts {
        out.push(mul(vec![from_poly(&a, x), pow(from_poly(&q, x), Term::int(-i64::from(k))), rest.clone()]));
    }
    out
}

fn of_product(f: &Term, x: &str, asm: &Assumptions) -> Result<Option<Term>, Stop> {
    let terms: Vec<Term> = terms_of(f).iter().flat_map(|t| split(t, x)).collect();
    if terms.len() > MOST_TERMS {
        return Ok(None);
    }
    let whole = add(terms.clone());
    for t in &terms {
        let fs: Vec<Term> = factors(t).into_iter().filter(|g| has(g, x)).collect();
        if fs.len() < 2 || fs.len() > MOST_FACTORS {
            continue;
        }
        for v in &fs {
            if super::exhausted() {
                return Err(Stop::TimeUp);
            }
            let Some(u) = antiderivative_with_plain(&mul(vec![t.clone(), pow(v.clone(), Term::int(-1))]), x, asm)? else { continue };
            let g = mul(vec![u, v.clone()]);
            let rest = terms_of(&add(vec![whole.clone(), neg(super::diff::diff(&g, x)?)]));
            let rest = add(rest);
            if rest.is_zero() || super::zero_test::is_zero(&rest, x) == Verdict::Zero {
                return Ok(Some(g));
            }
            let left = if let Term::Add(v) = &rest { v.len() } else { 1 };
            if left < terms.len() {
                if let Some(r) = antiderivative_with_plain(&rest, x, asm)? {
                    let g = add(vec![g, r]);
                    if derivative_is(&g, f, x) == Verdict::Zero {
                        return Ok(Some(g));
                    }
                }
            }
        }
    }
    Ok(None)
}

/// `integrate.rs` の規則だけの原始関数（ここへ戻って来ない）
fn antiderivative_with_plain(f: &Term, x: &str, asm: &Assumptions) -> Result<Option<Term>, Stop> {
    super::integrate::by_rules(f, x, asm).map(|g| g.map(|g| g.0))
}
