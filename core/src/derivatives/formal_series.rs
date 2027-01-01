//! 係数を決めていないべき級数の等式: 項別微分 $\left(\sum_{n=0}^\infty a_nx^n\right)'=\sum_{n=1}^\infty na_nx^{n-1}$・項別積分・
//! 積 $\sum a_nx^n\sum b_nx^n=\sum_n\left(\sum_{k=0}^na_kb_{n-k}\right)x^n$。
//!
//! - 微分の定義の形のテイラーの定理 $f(a+h)=f(a)+hf'(a)+\frac{h^2}2f''(a)+o(h^2)$（[`peano`]）も、$f(a+h)$ を $h$ のべきに並べて比べる
//!
//! 両辺を $x$ のべきに並べ、$x^j$ の係数（$a_0,a_1,\dots$ の多項式）を比べる。係数は番号の有理式（次数は低い）なので、
//! [`DEPTH`] 個の番号で同じなら、どの番号でも同じ。違う番号があれば、その係数を書いて偽

use super::{answer, Answer};
use crate::exact::num::Rat;
use crate::parser::{BinOp, Expr};
use crate::textbook::chance::poly::Poly;
use crate::textbook::{Read, Sheet};
use crate::views::set_of_sets::{matching, split};

/// 比べる係数の数
const DEPTH: usize = 12;
/// 途中で持つ係数の数（微分で 1 つずつ減る）
const KEPT: usize = DEPTH + 4;

type Series = Vec<Poly>;

fn zero() -> Poly {
    Poly::num(Rat::ZERO)
}

/// 番号の値まで決めた数の式
fn whole(e: &Expr, at: &[(String, i64)]) -> Option<i64> {
    Some(match e {
        Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e9 => *v as i64,
        Expr::Var(v) => at.iter().rev().find(|a| a.0 == *v)?.1,
        Expr::Neg(a) => -whole(a, at)?,
        Expr::Bin(op, a, b) => {
            let (a, b) = (whole(a, at)?, whole(b, at)?);
            match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Pow if b >= 0 => a.checked_pow(u32::try_from(b).ok()?)?,
                _ => return None,
            }
        }
        _ => return None,
    })
}

/// `e` を `x` のべきに並べた係数
fn series(e: &Expr, x: &str, at: &[(String, i64)]) -> Option<Series> {
    let constant = |p: Poly| {
        let mut v = vec![zero(); KEPT];
        v[0] = p;
        v
    };
    let go = |e: &Expr| series(e, x, at);
    Some(match e {
        Expr::Num(v) => constant(Poly::num(crate::exact::num::rat_of_literal(*v)?)),
        Expr::Var(v) if v == x => {
            let mut out = vec![zero(); KEPT];
            out[1] = Poly::num(Rat::ONE);
            out
        }
        Expr::Var(v) => match at.iter().rev().find(|a| a.0 == *v) {
            Some(a) => constant(Poly::num(Rat::from(a.1))),
            None => constant(Poly::var(v)),
        },
        Expr::Index { name, index } => {
            let k = whole(index, at)?;
            constant(Poly::var(&format!("{name}[{k}]")))
        }
        // f^(j)(a+ch)=Σ c^i h^i f^(j+i)(a)/i!
        Expr::Apply { name, primes, args } if args.len() == 1 => {
            let arg = go(&args[0])?;
            if arg[2..].iter().any(|p| !p.is_zero()) {
                return None;
            }
            let base = format!("{:?}", arg[0]);
            let (mut out, mut power) = (Vec::new(), Poly::num(Rat::ONE));
            for i in 0..KEPT {
                out.push(power.mul(&Poly::var(&format!("{name}{}({base})", usize::from(*primes) + i)))?);
                power = power.mul(&arg[1])?.scale(&(Rat::ONE / Rat::from(i as i64 + 1)));
            }
            out
        }
        Expr::Neg(a) => go(a)?.iter().map(|p| p.scale(&-Rat::ONE)).collect(),
        Expr::Bin(BinOp::Add, a, b) => go(a)?.iter().zip(&go(b)?).map(|(p, q)| p.add(q)).collect(),
        Expr::Bin(BinOp::Sub, a, b) => go(a)?.iter().zip(&go(b)?).map(|(p, q)| p.sub(q)).collect(),
        Expr::Bin(BinOp::Mul, a, b) => product(&go(a)?, &go(b)?)?,
        Expr::Bin(BinOp::Div, a, b) => {
            let b = go(b)?;
            if b[1..].iter().any(|p| !p.is_zero()) || !b[0].letters().is_empty() || b[0].is_zero() {
                return None;
            }
            let by = Rat::ONE / b[0].eval(&|_| None)?;
            go(a)?.iter().map(|p| p.scale(&by)).collect()
        }
        Expr::Bin(BinOp::Pow, a, b) => {
            let k = whole(b, at)?;
            if k < 0 {
                return None;
            }
            if matches!(&**a, Expr::Var(v) if v == x) {
                let mut out = vec![zero(); KEPT];
                if let Some(c) = out.get_mut(k as usize) {
                    *c = Poly::num(Rat::ONE);
                }
                return Some(out);
            }
            let a = go(a)?;
            let mut out = constant(Poly::num(Rat::ONE));
            for _ in 0..k.min(20) {
                out = product(&out, &a)?;
            }
            (k <= 20).then_some(out)?
        }
        Expr::Binder { op, var, args, body } if op == "sum" => {
            let [lo, hi] = args.as_slice() else { return None };
            let lo = whole(lo, at)?;
            // 先の項は、x の高いべきだけ（1 項ずつ確かめる）
            let (hi, endless) = if hi.infinity_sign() == Some(1) { (lo + KEPT as i64 + 2, true) } else { (whole(hi, at)?, false) };
            let mut out = vec![zero(); KEPT];
            for k in lo..=hi {
                let mut at = at.to_vec();
                at.push((var.clone(), k));
                let t = series(body, x, &at)?;
                if endless && k >= lo + KEPT as i64 && t[..DEPTH].iter().any(|p| !p.is_zero()) {
                    return None;
                }
                out = out.iter().zip(&t).map(|(p, q)| p.add(q)).collect();
            }
            out
        }
        Expr::Binder { op, var, args, body } if op == "diff" && var == x => {
            let times = match args.as_slice() {
                [] => 1,
                [k] => whole(k, at)?,
                _ => return None,
            };
            let mut v = go(body)?;
            (1..=3).contains(&times).then_some(())?;
            for _ in 0..times {
                v = (1..=KEPT).map(|k| v.get(k).map_or_else(zero, |p| p.scale(&Rat::from(k as i64)))).collect();
            }
            v
        }
        Expr::Binder { op, var, args, body } if op == "int" => {
            let ([lo, hi], false) = (args.as_slice(), var == x) else { return None };
            if !matches!(lo, Expr::Num(z) if *z == 0.0) || *hi != Expr::Var(x.into()) || body.uses_var(x) {
                return None;
            }
            let v = series(body, var, at)?;
            let mut out = vec![zero()];
            out.extend(v.iter().take(KEPT - 1).enumerate().map(|(k, p)| p.scale(&(Rat::ONE / Rat::from(k as i64 + 1)))));
            out
        }
        _ => return None,
    })
}

fn product(a: &Series, b: &Series) -> Option<Series> {
    (0..KEPT).map(|k| {
        let mut s = zero();
        for j in 0..=k {
            if !a[j].is_zero() && !b[k - j].is_zero() {
                s = s.add(&a[j].mul(&b[k - j])?);
            }
        }
        Some(s)
    }).collect()
}

/// `(…)'` を `(@diff(x) (…))` に
fn primes(t: &str) -> Option<String> {
    let mut out = t.to_string();
    while let Some(at) = out.find(")'") {
        let open = out[..=at].char_indices().rev().filter(|c| c.1 == '(').map(|c| c.0).find(|k| matching(&out[*k..]) == Some(at - k))?;
        out = format!("{}(@diff(x) {}){}", &out[..open], &out[open..=at], &out[at + 2..]);
    }
    Some(out)
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet).or_else(|| peano(line.trim(), sheet)))
}

fn told(t: &str, sheet: &Sheet) -> Option<String> {
    if !t.contains("@sum(") || !t.contains('∞') || !t.contains("_(") || !t.contains('x') || t.contains(['<', '>', '≤', '≥', '⇒', '⇔', ';', '∈', '∧', '⦃', '⟦']) {
        return None;
    }
    let whole = primes(t)?;
    let [l, r] = <[&str; 2]>::try_from(split(&whole, |c| c == '=')).ok()?;
    let read = |t: &str| crate::parser::parse(t.trim()).ok();
    let (l, r) = (read(l)?, read(r)?);
    // 両辺に、決めていない数列がある
    let names = |e: &Expr| {
        let out = std::cell::RefCell::new(Vec::new());
        e.rewrite(&|x| {
            if let Expr::Index { name, .. } = x {
                out.borrow_mut().push(name.clone());
            }
            None
        });
        let mut v = out.into_inner();
        v.sort();
        v.dedup();
        v
    };
    let (a, b) = (names(&l), names(&r));
    if a.is_empty() || a != b || a.iter().any(|n| sheet.params.contains_key(n) || crate::expand::is_defined(n) || crate::expand::seq_def(n).is_some() || sheet.lines.iter().any(|o| o.trim() != t && o.trim_start().starts_with(&format!("{n}_(")))) || sheet.params.contains_key("x") {
        return None;
    }
    let (p, q) = (series(&l, "x", &[])?, series(&r, "x", &[])?);
    let kind = match (0..DEPTH).find(|k| !p[*k].sub(&q[*k]).is_zero()) {
        None => "成り立つ（真）。どの係数でも、収束円の中のどの x でも（xⁿ の係数が両辺で同じ）".to_string(),
        Some(k) => {
            let text = |p: &Poly| shown(p);
            format!("成り立たない（偽）。{} の係数が、左辺 {}・右辺 {}", if k == 0 { "定数項".into() } else { format!("x^{k}") }, text(&p[k]), text(&q[k]))
        }
    };
    Some(answer(Answer { kind, latex: String::new() }))
}

/// $f(a+h)=f(a)+hf'(a)+o(h)\ (h\to0)$・$f(x)=f(a)+f'(a)(x-a)+O((x-a)^2)\ (x\to a)$
fn peano(t: &str, sheet: &Sheet) -> Option<String> {
    let rest = t.strip_prefix("@toward(")?;
    let (head, body) = rest.split_once(')')?;
    let (v, to) = head.split_once(',')?;
    let (l, r) = body.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let names: Vec<String> = ["f", "g", "h", "F"].iter().filter(|n| **n != v.trim()).map(|n| n.to_string()).collect();
    let (at, last) = {
        let parts = split(r, |c| c == '+');
        let last = parts.last()?.trim().to_string();
        (r.rfind(&last)?, last)
    };
    let little = last.starts_with("o(");
    if !little && !last.starts_with("O(") || matching(&last[1..]) != Some(last.len() - 2) {
        return None;
    }
    let read = |t: &str| crate::parser::parse_with(t.trim(), &names).ok();
    let main = read(r[..at].trim_end().strip_suffix('+')?)?;
    let (left, size, to) = (read(l)?, read(&last[2..last.len() - 1])?, read(to)?);
    // 決めていない関数だけ
    let mut used = Vec::new();
    for e in [&left, &main] {
        let found = std::cell::RefCell::new(Vec::new());
        e.rewrite(&|x| {
            if let Expr::Apply { name, .. } = x {
                found.borrow_mut().push(name.clone());
            }
            None
        });
        used.extend(found.into_inner());
    }
    let others: Vec<String> = sheet.lines.iter().filter(|l| l.trim() != t).cloned().collect();
    let functions = super::functions(&others);
    if used.is_empty() || used.iter().any(|n| functions.contains_key(n) || sheet.params.contains_key(n) || crate::expand::is_defined(n)) || others.iter().any(|l| used.iter().any(|n| crate::generic::uses(l, n))) {
        return None;
    }
    // v = to + u
    let moved = |e: &Expr| e.substitute(&|n: &str| (n == v.trim()).then(|| Expr::Bin(BinOp::Add, Box::new(to.clone()), Box::new(Expr::Var("ǀu".into())))));
    let of = |e: &Expr| series(&moved(e), "ǀu", &[]);
    let (a, b, g) = (of(&left)?, of(&main)?, of(&size)?);
    // g は u^m の定数倍
    let m = g.iter().position(|p| !p.is_zero())?;
    if g[m + 1..].iter().any(|p| !p.is_zero()) || !g[m].letters().is_empty() {
        return None;
    }
    let upto = if little { m + 1 } else { m };
    let what = if to == Expr::Num(0.0) { v.trim().to_string() } else { format!("({} − {})", v.trim(), head.split_once(',')?.1.trim()) };
    let kind = match (0..upto.min(KEPT)).find(|k| !a[*k].sub(&b[*k]).is_zero()) {
        None => format!("成り立つ（真）。必要な回数だけ微分できるどの関数でも（テイラーの定理。{what} の {} 次までの係数が同じ）", upto.saturating_sub(1)),
        Some(0) => "成り立たない（偽）。定数項が違います".into(),
        Some(k) => format!("成り立たない（偽）。{what} の {k} 次の係数が違います"),
    };
    Some(answer(Answer { kind, latex: String::new() }))
}

/// 係数の見せ方 `3a_3`
fn shown(p: &Poly) -> String {
    if p.is_zero() {
        return "0".into();
    }
    let mut out = String::new();
    for (k, c) in &p.0 {
        let sign = if *c < Rat::ZERO { "−" } else if out.is_empty() { "" } else { "+ " };
        let size = if *c < Rat::ZERO { -c.clone() } else { c.clone() };
        let letters = k.iter().map(|(n, e)| { let n = n.replace('[', "_").replace(']', ""); if *e == 1 { n } else { format!("{n}^{e}") } }).collect::<Vec<_>>().join(" ");
        let number = if size == Rat::ONE && !letters.is_empty() { String::new() } else { format!("{size} ") };
        out += &format!("{}{sign}{number}{letters}", if out.is_empty() { "" } else { " " });
    }
    out.trim().to_string()
}
