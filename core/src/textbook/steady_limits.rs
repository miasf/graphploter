//! 漸化式で決まる数列の極限のうち、項を数値で追うだけでは「近い」としか言えないものを、式の計算で決める。
//!
//! - 隣どうしの比 $\lim_{n\to\infty}\frac{F_{n+1}}{F_n}=\frac{1+\sqrt5}2$（[`ratio`]）: 定数係数の 2 階までの漸化式
//!   $a_{n+2}=pa_{n+1}+qa_n$ の項は $c_1r_1^n+c_2r_2^n$ なので、$|r_1|>|r_2|$・$c_1\ne0$ なら、項の 1 次式どうしの比は $n$ 乗を約した
//!   $\frac{N(r_1)}{D(r_1)}$ に近づく。$c_1$ が 0 かは、項の分数で調べる
//! - 不動点 $b_{n+1}=\sqrt{7+b_n}$ の $\lim_{n\to\infty}b_n=\frac{1+\sqrt{29}}2$（[`fixed`]）: 右辺が $L=f(L)$ をちょうど満たし、
//!   $L$ を囲む区間で $|f'|\le\rho<1$（区間の計算）、ある項がその区間に入れば、そこから先は $L$ に縮む

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::{Read, Sheet};
use crate::eval::{Params, Program};
use crate::exact::num::{self, Rat};
use crate::exact::poly::Poly;
use crate::interval::{Interval, Range};
use crate::judge::literal::exact;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel};
use crate::views::{matching, split_outside, unwritten};

const RATIO: &str = "漸化式の特性方程式の、絶対値がいちばん大きい根から求めた極限です";
const SERIES: &str = "漸化式から、和の満たす 1 次方程式（母関数）を解いた値です";
const MOVED: &str = "極限が L なら L = f(L)（f は漸化式の右辺で、L で連続）のはずですが、書いた値 L（左辺）と f(L)（右辺）が違います";
const FIXED: &str = "右辺は漸化式の不動点（L = f(L)）で、そのまわりで f の傾きの大きさが 1 より小さく、項がそこへ入るので、極限はこの値です";

/// 漸化式 $a_{v+left}=$ 右辺（一覧に 1 行だけ）と、同じ行の初項
struct Step {
    var: String,
    left: i64,
    body: Expr,
    starts: BTreeMap<i64, Rat>,
}

fn step(name: &str, line: &str, sheet: &Sheet) -> Option<Step> {
    let head = format!("{name}_(");
    let rules: Vec<&String> = sheet.lines.iter().filter(|l| l.as_str() != line && l.starts_with(&head) && l.contains('=')).collect();
    let [rule] = rules.as_slice() else { return None };
    let mut parts = split_outside(rule, ',')?.into_iter().map(|a| a.text);
    let first = parts.next()?;
    let own = unwritten(name);
    let starts = parts.map(|p| {
        let (n, v) = p.split_once('=')?;
        let k = n.trim().strip_prefix(&own)?.trim_start_matches('_').trim_matches(['(', ')']).parse::<i64>().ok()?;
        Some((k, crate::judge::fraction_of(&crate::parser::parse(v.trim()).ok()?, sheet.params)?))
    }).collect::<Option<_>>()?;
    let (left, right) = first.split_once('=')?;
    let index = left.trim().strip_prefix(&head)?.strip_suffix(')')?;
    let var: String = index.chars().take_while(|c| c.is_alphabetic()).collect();
    let left = shift(&crate::parser::parse(index).ok()?, &var).filter(|s| (0..=2).contains(s))?;
    Some(Step { body: crate::parser::parse(right.trim()).ok()?, var, left, starts })
}

/// $n+d$ の d
fn shift(e: &Expr, n: &str) -> Option<i64> {
    let whole = |e: &Expr| if let Expr::Num(v) = e { (v.fract() == 0.0 && v.abs() < 100.0).then_some(*v as i64) } else { None };
    match e {
        Expr::Var(v) if v == n => Some(0),
        Expr::Bin(BinOp::Add, a, b) => Some(shift(a, n)? + whole(b)?),
        Expr::Bin(BinOp::Sub, a, b) => Some(shift(a, n)? - whole(b)?),
        _ => None,
    }
}

/// 項の 1 次式: 番号のずれごとの係数と、項の無い所
type Line = (BTreeMap<i64, Rat>, Rat);

fn scaled(a: Line, k: &Rat) -> Line {
    (a.0.into_iter().map(|(d, c)| (d, c * k)).collect_tree(), a.1 * k)
}

fn line(e: &Expr, name: &str, n: &str, params: &Params) -> Option<Line> {
    let go = |e: &Expr| line(e, name, n, params);
    let number = |v: Rat| (BTreeMap::new(), v);
    let only = |l: Line| l.0.is_empty().then_some(l.1);
    Some(match e {
        Expr::Num(v) => number(exact(*v)?),
        Expr::Var(v) if v != n => number(exact(params.get(v).filter(|c| c.im == 0.0)?.re)?),
        Expr::Index { name: m, index } if m == name => (BTreeMap::from([(shift(index, n)?, Rat::ONE)]), Rat::ZERO),
        Expr::Neg(a) => scaled(go(a)?, &-Rat::ONE),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (mut p, q) = (go(a)?, scaled(go(b)?, &if *op == BinOp::Add { Rat::ONE } else { -Rat::ONE }));
            for (d, c) in q.0 {
                *p.0.entry(d).or_insert(Rat::ZERO) += c;
            }
            p.0.retain(|_, c| !c.is_zero());
            (p.0, p.1 + q.1)
        }
        Expr::Bin(BinOp::Mul, a, b) => match (go(a)?, go(b)?) {
            (p, q) if p.0.is_empty() => scaled(q, &p.1),
            (p, q) => scaled(p, &only(q)?),
        },
        Expr::Bin(BinOp::Div, a, b) => {
            let d = only(go(b)?).filter(|d| !d.is_zero())?;
            scaled(go(a)?, &(Rat::ONE / d))
        }
        _ => return None,
    })
}

/// 値を決めてある項
fn given(name: &str, s: &Step, params: &Params) -> Option<BTreeMap<i64, Rat>> {
    let own = unwritten(name);
    params.iter().filter_map(|(p, v)| {
        let (head, digits) = crate::expand::split_subscript(p)?;
        (head == own).then(|| Some((digits.parse::<i64>().ok()?, exact(v.re).filter(|_| v.im == 0.0)?)))
    }).chain(s.starts.iter().map(|(k, v)| Some((*k, v.clone())))).collect()
}

/// 分数の平方根（分数になるとき）
fn root(v: &Rat) -> Option<Rat> {
    let part = |t: String| num::exact_root(&t.parse().ok()?, 2);
    let (a, b) = (part(v.numerator().to_string())?, part(v.denominator().to_string())?);
    Some(Rat::from(a) / Rat::from(b))
}

fn text(v: &Rat) -> String {
    format!("(({})/({}))", v.numerator(), v.denominator())
}

/// $u+v\sqrt g$
type Surd = (Rat, Rat);

fn times(a: &Surd, b: &Surd, gap: &Rat) -> Surd {
    (&(&a.0 * &b.0) + &(&(&a.1 * &b.1) * gap), &(&a.0 * &b.1) + &(&a.1 * &b.0))
}

/// 式に出てくる数列の名前
fn named(e: &Expr) -> Vec<String> {
    let found = std::cell::RefCell::new(Vec::new());
    e.rewrite(&|x| {
        if let Expr::Index { name, .. } = x {
            found.borrow_mut().push(name.clone());
        }
        None
    });
    let mut names = found.into_inner();
    names.sort();
    names.dedup();
    names
}

/// どの数列も満たす 2 階の漸化式 $a_{n+2}=pa_{n+1}+qa_n$ の (p, q) と、数列ごとの続いた 2 項。1 本の 2 階までの漸化式か、2 本の 1 階の連立
type Shared = (Rat, Rat, BTreeMap<String, (Rat, Rat)>);

fn shared(names: &[String], line_of: &str, sheet: &Sheet) -> Option<Shared> {
    if let [name] = names {
        let s = step(name, line_of, sheet)?;
        if let Some(rule) = line(&s.body, name, &s.var, sheet.params).filter(|l| l.1.is_zero()) {
            // a_{n+2} = p a_{n+1} + q a_n（1 階なら q = 0）
            let back: BTreeMap<i64, Rat> = rule.0.into_iter().map(|(d, c)| (s.left - d, c)).collect_tree();
            if back.keys().any(|k| !(1..=2).contains(k)) {
                return None;
            }
            let of = |k: i64| back.get(&k).cloned().unwrap_or(Rat::ZERO);
            let (p, q) = (of(1), of(2));
            let start = given(name, &s, sheet.params)?;
            let last = *start.keys().next_back()?;
            let two = if q.is_zero() { (start[&last].clone(), &p * &start[&last]) } else { (start.get(&(last - 1))?.clone(), start[&last].clone()) };
            return Some((p, q, BTreeMap::from([(name.clone(), two)])));
        }
    }
    // 同じ漸化式を満たす 2 本（連分数の近似分数の分子と分母）。同じ番号の続いた 2 項から
    if let [x, y] = names {
        let one = |name: &String| -> Option<(i64, Shared)> {
            let s = step(name, line_of, sheet)?;
            Some((*given(name, &s, sheet.params)?.keys().next_back()?, shared(std::slice::from_ref(name), line_of, sheet)?))
        };
        let own = |name: &String| step(name, line_of, sheet).is_some_and(|s| named(&s.body) == [name.clone()]);
        if own(x) && own(y) {
            let ((i, (p, q, mut u)), (j, (r, s, v))) = (one(x)?, one(y)?);
            if i != j || p != r || q != s {
                return None;
            }
            u.extend(v);
            return Some((p, q, u));
        }
    }
    // x_{n+1} = ax_n + by_n, y_{n+1} = cx_n + dy_n: どちらも特性方程式 r² = (a + d)r − (ad − bc) の数列
    let mut all: Vec<(String, Step)> = names.iter().map(|n| Some((n.clone(), step(n, line_of, sheet)?))).collect::<Option<_>>()?;
    for n in all.iter().flat_map(|s| named(&s.1.body)).collect::<Vec<_>>() {
        if !all.iter().any(|a| a.0 == n) {
            all.push((n.clone(), step(&n, line_of, sheet)?));
        }
    }
    let [(x, f), (y, g)] = all.as_slice() else { return None };
    let row = |s: &Step| -> Option<(Rat, Rat)> {
        let only = |keep: &str| line(&s.body.rewrite(&|e| matches!(e, Expr::Index { name, .. } if name != keep).then(|| Expr::Num(0.0))), keep, &s.var, sheet.params).filter(|l| l.1.is_zero() && l.0.keys().all(|d| *d == s.left - 1));
        let whole = |l: Line| l.0.values().next().cloned().unwrap_or(Rat::ZERO);
        Some((whole(only(x)?), whole(only(y)?)))
    };
    let ((a, b), (c, d)) = (row(f)?, row(g)?);
    let (u, v) = (given(x, f, sheet.params)?, given(y, g, sheet.params)?);
    let last = *u.keys().next_back()?;
    if v.keys().next_back() != Some(&last) {
        return None;
    }
    let (u, v) = (u[&last].clone(), v[&last].clone());
    let next = (&a * &u + &b * &v, &c * &u + &d * &v);
    Some((&a + &d, &b * &c - &a * &d, BTreeMap::from([(x.clone(), (u, next.0)), (y.clone(), (v, next.1))])))
}

/// 比の極限の文
fn ratio(body: &Expr, n: &str, line_of: &str, sheet: &Sheet) -> Option<(String, String)> {
    let Expr::Bin(BinOp::Div, top, bottom) = body else { return None };
    let names = named(body);
    let (p, q, starts) = shared(&names, line_of, sheet)?;
    let half = Rat::ONE / Rat::from(2);
    let gap = &(&p * &p) + &(&Rat::from(4) * &q);
    // 大きさの等しい 2 つの根（p = 0）・複素数の根では、比は落ち着かない
    if p.is_zero() || num::sign(&gap) < 0 || starts.values().all(|t| t.0.is_zero() && t.1.is_zero()) {
        return None;
    }
    let side = if num::sign(&p) < 0 { -Rat::ONE } else { Rat::ONE };
    // 大きい根 u + v√gap と、小さい根
    let (big, small): (Surd, Surd) = match root(&gap) {
        Some(r) => ((&(&p + &(&side * &r)) * &half, Rat::ZERO), (&(&p - &(&side * &r)) * &half, Rat::ZERO)),
        None => ((&p * &half, &side * &half), (&p * &half, -(&side * &half))),
    };
    let zero = |a: &Surd| a.0.is_zero() && a.1.is_zero();
    // 数列ごとの、根 r の成分 a₁ − r'a₀（共通の数で割ったもの）。重根では、どちらの成分も n 倍の項が残るので r だけ使う
    let part = |other: &Surd| -> BTreeMap<&String, Surd> { starts.iter().map(|(k, (a, b))| (k, (b - &(&other.0 * a), -(&other.1 * a)))).collect_tree() };
    let mut choice = (big.clone(), part(&small));
    if choice.1.values().all(zero) {
        choice = if gap.is_zero() { (big, starts.iter().map(|(k, t)| (k, (t.0.clone(), Rat::ZERO))).collect_tree()) } else { (small, part(&big)) };
    }
    let (r, weights) = choice;
    if zero(&r) {
        return None;
    }
    // 1 次式ごとに、数列の成分 × r のべき
    let lines = |e: &Expr| -> Option<Vec<(String, Line)>> {
        let mut all = Vec::new();
        for m in &names {
            let own = e.rewrite(&|x| matches!(x, Expr::Index { name, .. } if name != m).then(|| Expr::Num(0.0)));
            let l = line(&own, m, n, sheet.params)?;
            if !l.1.is_zero() {
                return None;
            }
            all.push((m.clone(), l));
        }
        Some(all)
    };
    let (top, bottom) = (lines(top)?, lines(bottom)?);
    let least = *top.iter().chain(&bottom).flat_map(|l| l.1 .0.keys()).min()?;
    let at = |all: Vec<(String, Line)>| {
        let mut sum = (Rat::ZERO, Rat::ZERO);
        for (m, l) in all {
            for (d, c) in l.0 {
                let power = (0..d - least).fold(weights[&m].clone(), |a, _| times(&a, &r, &gap));
                sum = (sum.0 + &power.0 * &c, sum.1 + &power.1 * &c);
            }
        }
        sum
    };
    let (top, bottom) = (at(top), at(bottom));
    let size = &(&bottom.0 * &bottom.0) - &(&(&bottom.1 * &bottom.1) * &gap);
    if size.is_zero() {
        return None;
    }
    let turned = times(&top, &(bottom.0.clone(), -bottom.1.clone()), &gap);
    let (a, b) = (turned.0 / &size, turned.1 / &size);
    Some((if b.is_zero() { text(&a) } else { format!("({}+{}* sqrt({}))", text(&a), text(&b), text(&gap)) }, names[0].clone()))
}

/// 積・商の因子を、項の 1 次式・等比の底（番号が 1 増えるごとに掛かる数）・数・番号のべきの次数に分ける
fn split(e: &Expr, under: bool, name: &str, n: &str, params: &Params, out: &mut (Option<Line>, Rat, Rat, u32)) -> Option<()> {
    let turned = |v: Rat, under: bool| if under { (!v.is_zero()).then(|| Rat::ONE / v) } else { Some(v) };
    let power = |v: &Rat, k: i64| -> Option<Rat> {
        let base = turned(v.clone(), k < 0)?;
        Some((0..k.abs()).fold(Rat::ONE, |a, _| &a * &base))
    };
    match e {
        Expr::Bin(BinOp::Mul, a, b) => split(a, under, name, n, params, out).and_then(|_| split(b, under, name, n, params, out)),
        Expr::Bin(BinOp::Div, a, b) => split(a, under, name, n, params, out).and_then(|_| split(b, !under, name, n, params, out)),
        Expr::Neg(a) => {
            out.2 = -out.2.clone();
            split(a, under, name, n, params, out)
        }
        Expr::Var(v) if v == n && !under => {
            out.3 += 1;
            Some(())
        }
        Expr::Bin(BinOp::Pow, base, p) if !under && matches!((&**base, &**p), (Expr::Var(v), Expr::Num(k)) if v == n && k.fract() == 0.0 && (0.0..=6.0).contains(k)) => {
            out.3 += if let Expr::Num(k) = **p { k as u32 } else { 0 };
            Some(())
        }
        Expr::Bin(BinOp::Pow, base, p) if p.uses_var(n) => {
            let base = line(base, name, n, params).filter(|l| l.0.is_empty())?.1;
            let (c, d) = crate::judge::index_form(p, n).filter(|(c, d)| c.abs() <= 12 && d.abs() <= 100)?;
            let s = if under { -1 } else { 1 };
            out.1 = &out.1 * &power(&base, s * c)?;
            out.2 = &out.2 * &power(&base, s * d)?;
            Some(())
        }
        e => {
            let l = line(e, name, n, params)?;
            if l.0.is_empty() {
                out.2 = &out.2 * &turned(l.1, under)?;
            } else if under || out.0.replace(l).is_some() {
                return None;
            }
            Some(())
        }
    }
}

/// 項の 1 次式と等比の積の、∞ までの和 $\sum_{n=0}^\infty\frac{F_n}{2^n}=2$: $u_{n+2}=pu_{n+1}+qu_n$ なら
/// $(1-px-qx^2)\sum_{n\ge K}u_nx^n=u_Kx^K+(u_{K+1}-pu_K)x^{K+1}$（根の大きさ × |x| が 1 より小さいとき）
fn series(body: &Expr, n: &str, from: i64, line_of: &str, sheet: &Sheet) -> Option<(String, String)> {
    let found = std::cell::RefCell::new(Vec::new());
    body.rewrite(&|x| {
        if let Expr::Index { name, .. } = x {
            found.borrow_mut().push(name.clone());
        }
        None
    });
    let mut names = found.into_inner();
    names.dedup();
    let [name] = names.as_slice() else { return None };
    let s = step(name, line_of, sheet)?;
    let rule = line(&s.body, name, &s.var, sheet.params).filter(|l| l.1.is_zero())?;
    let back: BTreeMap<i64, Rat> = rule.0.into_iter().map(|(d, c)| (s.left - d, c)).collect_tree();
    if back.keys().any(|k| !(1..=2).contains(k)) {
        return None;
    }
    let of = |k: i64| back.get(&k).cloned().unwrap_or(Rat::ZERO);
    let (p, q) = (of(1), of(2));
    let mut terms = given(name, &s, sheet.params)?;
    let first = *terms.keys().next()?;
    // 初めの項だけが決めてあるとき（途中の項を決め直していれば、漸化式が切れる）
    let need = s.left.max(if q.is_zero() { 1 } else { 2 });
    if terms.keys().copied().ne(first..first + need) {
        return None;
    }
    let mut out = (None, Rat::ONE, Rat::ONE, 0);
    split(body, false, name, n, sheet.params, &mut out)?;
    let (Some(own), x, scale, degree) = out else { return None };
    (degree <= 6).then_some(())?;
    if !own.1.is_zero() || from + own.0.keys().next()? < first || from + own.0.keys().next_back()? - first > 500 {
        return None;
    }
    let far = |v: &Rat| v.to_f64().value();
    let (pf, qf) = (far(&p), far(&q));
    let gap = pf * pf + 4.0 * qf;
    let size = if gap < 0.0 { (-qf).sqrt() } else { 0.5 * (pf.abs() + gap.sqrt()) };
    if size * far(&x).abs() > 1.0 - 1e-9 || x.is_zero() {
        return None;
    }
    let most = from + 1 + own.0.keys().next_back()?;
    for k in first + need..=most {
        let get = |k: i64| terms.get(&k).cloned().unwrap_or(Rat::ZERO);
        let v = &p * &get(k - 1) + &q * &get(k - 2);
        terms.insert(k, v);
    }
    let u = |k: i64| own.0.iter().try_fold(Rat::ZERO, |a, (d, c)| Some(a + c * terms.get(&(k + d))?));
    let (a, b) = (u(from)?, u(from + 1)?);
    // 母関数 f(t) = N/D。番号を掛けた和 Σ n u_n tⁿ は t f'(t)
    let mut top = vec![Rat::ZERO; usize::try_from(from).ok()?];
    top.extend([a.clone(), &b - &(&p * &a)]);
    let (mut top, mut bottom) = (Poly::new(top), Poly::new(vec![Rat::ONE, -p.clone(), -q.clone()]));
    for _ in 0..degree {
        let up = top.deriv().mul(&bottom).add(&top.mul(&bottom.deriv()).scale(&-Rat::ONE));
        (top, bottom) = (up.mul(&Poly::new(vec![Rat::ZERO, Rat::ONE])), bottom.mul(&bottom));
    }
    let at = |f: &Poly| f.0.iter().rev().fold(Rat::ZERO, |s, c| &(&s * &x) + c);
    let below = at(&bottom);
    if below.is_zero() {
        return None;
    }
    Some((text(&(at(&top) / below * &scale)), name.clone()))
}

/// 不動点の極限の等式か
fn fixed(body: &Expr, n: &str, right: &str, line_of: &str, sheet: &Sheet) -> Option<(String, String, &'static str)> {
    let Expr::Index { name, index } = body else { return None };
    shift(index, n)?;
    let s = step(name, line_of, sheet)?;
    let odd = std::cell::Cell::new(false);
    let f = s.body.rewrite(&|x| {
        let Expr::Index { name: m, index } = x else { return None };
        odd.set(odd.get() || m != name || shift(index, &s.var) != Some(s.left - 1));
        Some(Expr::Var("ξ".into()))
    });
    if odd.get() || !f.uses_var("ξ") || f.uses_var(&s.var) {
        return None;
    }
    let limit = crate::parser::parse(right).ok()?;
    let at = f.substitute(&|v| (v == "ξ").then(|| limit.clone()));
    let own = |e: &Expr| Program::compile_with(e, &["ξ"], sheet.params).ok();
    let value = |p: &Program, x: f64| {
        let mut out = [num_complex::Complex64::default()];
        p.eval_batch(&[&[x]], &mut out);
        (out[0].im == 0.0 && out[0].re.is_finite()).then_some(out[0].re)
    };
    let to = value(&own(&limit)?, 0.0)?;
    let (go, slope) = (own(&f)?, own(&crate::diff::diff(&f, "ξ").ok()?)?);
    // 極限が L なら、L で連続な f では L = f(L)。L のまわりで傾きが有限なら、f は L で連続
    let near = 1e-3 * (1.0 + to.abs());
    let steady = matches!(slope.eval_interval(&[Interval::new(to - near, to + near)]), Range::Known(i) if i.lo.is_finite() && i.hi.is_finite());
    if let Some(next) = value(&go, to).filter(|v| steady && (v - to).abs() > 1e-6 * (1.0 + to.abs())) {
        return Some((name.clone(), format!("({right})=({next:.12})"), MOVED));
    }
    // L を囲み、傾きの大きさが 1 より小さい区間
    let room = [1.0, 0.3, 0.1, 0.03, 0.01, 1e-3].map(|w| w * (1.0 + to.abs())).into_iter().find(|w| match slope.eval_interval(&[Interval::new(to - w, to + w)]) {
        Range::Known(i) => i.lo > -0.999 && i.hi < 0.999,
        Range::Unknown => false,
    })?;
    let mut now = given(name, &s, sheet.params)?.into_iter().next_back()?.1.to_f64().value();
    (0..100_000).any(|_| {
        now = value(&go, now).unwrap_or(f64::NAN);
        now.is_nan() || (now - to).abs() < 0.5 * room
    });
    if now.is_nan() || (now - to).abs() >= 0.5 * room {
        return None;
    }
    let same = Formula::Chain(Chain { exprs: vec![at, limit], rels: vec![Rel::Eq], pos: vec![0; 2] });
    (crate::expand::isolated(|| crate::belongs::holds(&same, sheet.params)) == Some(true)).then(|| (name.clone(), format!("({right})=({right})"), FIXED))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let sum = line.trim().strip_prefix("@sum(");
    let Some(rest) = sum.or_else(|| line.trim().strip_prefix("@lim(")).filter(|r| r.contains("∞)") && r.contains("_(")) else { return Ok(None) };
    let c: Vec<char> = rest.chars().collect();
    let Some(close) = c.iter().position(|c| *c == ')') else { return Ok(None) };
    let ends: String = c[..close].iter().collect();
    let ends: Vec<&str> = ends.split(',').map(str::trim).collect();
    let (n, from_index) = match (ends.as_slice(), sum) {
        ([n, "∞" | "+∞"], None) => (*n, 0),
        ([n, k, "∞" | "+∞"], Some(_)) => match k.parse::<i64>().ok().filter(|k| (0..=100).contains(k)) {
            Some(k) => (*n, k),
            None => return Ok(None),
        },
        _ => return Ok(None),
    };
    // 極限を取る式: 括弧 1 組か、項 1 つ
    let mut from = close + 1;
    while c.get(from) == Some(&' ') {
        from += 1;
    }
    let open = if c.get(from) == Some(&'(') { from } else { from + 2 };
    if open != from && (c.get(from + 1) != Some(&'_') || c.get(open) != Some(&'(')) {
        return Ok(None);
    }
    let Some(mut end) = matching(&c, open) else { return Ok(None) };
    // 積 F_n (1/10)^n の続き（足し算は、どこまでが中身か分からないので読まない）
    let mut depth = 0;
    let mut stop = end + 1;
    while stop < c.len() && (depth > 0 || !matches!(c[stop], '=' | '<' | '>' | '≤' | '≥' | '≠' | '+' | '-' | ',')) {
        depth += i32::from(matches!(c[stop], '(' | '[')) - i32::from(matches!(c[stop], ')' | ']'));
        stop += 1;
    }
    if !matches!(c.get(stop), Some('+' | '-' | ',')) {
        end = stop - 1;
    }
    let after: String = c[end + 1..].iter().collect();
    let after = after.trim();
    if !(after.is_empty() || after.starts_with(['=', '<', '>', '≤', '≥', '≠'])) {
        return Ok(None);
    }
    let Ok(body) = crate::parser::parse(&c[from..=end].iter().collect::<String>()) else { return Ok(None) };
    let (name, new, why) = if sum.is_some() {
        let Some((value, name)) = series(&body, n, from_index, line, sheet) else { return Ok(None) };
        (name, format!("{value}{after}"), SERIES)
    } else if let Some((value, name)) = ratio(&body, n, line, sheet) {
        (name, format!("{value}{after}"), RATIO)
    } else if let Some(right) = after.strip_prefix('=').map(str::trim).filter(|r| !r.contains(['=', '<', '>', '≤', '≥', '≠', '@'])) {
        let Some(found) = fixed(&body, n, right, line, sheet) else { return Ok(None) };
        found
    } else {
        return Ok(None);
    };
    notes.push(why.into());
    let own = unwritten(&name);
    let sliders = sheet.params.keys().filter(|p| crate::expand::split_subscript(p).is_some_and(|(h, _)| h == own)).cloned();
    super::depends(&new, sliders.chain([name.clone()]).collect());
    Ok(Some(new))
}
