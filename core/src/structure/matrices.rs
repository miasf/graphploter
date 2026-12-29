//! 台が行列の全体 $M_2(\mathbb R)$・可逆な行列の全体 $GL_2(\mathbb R)$ の演算の法則（文書 43 の OP3）。
//!
//! 2×2 の行列は、成分 4 つの組として、[`super::solved`] の式の計算で調べる（単位元と逆元も解いて出す）。
//! $GL_2$ では、行列式の式で「閉じている」「逆元がある」を決める: $\det(A\star B)$ が $\det A\det B$ の数倍なら閉じている。
//! 3×3 からも、結合・交換は成分の式の計算で決める。単位元は $O$・$I$・$2I$・$-I$ だけを試し、逆元は調べない。

use super::laws::{several, Found, Outcome};
use super::solved::{denominators, inverse_outcome, minus, vanishes, work, Body, Unit, LETTERS};
use crate::algebra::{OpDef, Role, Shape, Source};
use crate::eval::Params;
use crate::exact::convert::Converter;
use crate::exact::term::{add, mul, neg, Term};

/// 正方行列の台の大きさと、可逆なものだけか
pub(crate) fn size(text: &str) -> Option<(usize, bool)> {
    let t = text.trim();
    let bare: String = t.chars().filter(|c| !c.is_whitespace()).collect();
    if let Some(n) = bare.strip_prefix("GL_").or_else(|| bare.strip_prefix("{GL}_")).and_then(|r| r.strip_suffix("(ℝ)")) {
        return n.trim_matches(['(', ')']).parse().ok().filter(|n| (1..=9).contains(n)).map(|n| (n, true));
    }
    crate::views::matrix_sets::whole(t).filter(|(r, c)| r == c && *r > 1).map(|(n, _)| (n, false))
}

/// 演算の決まりの式の、行列 `x`・`y` を入れた文
fn applied(op: &OpDef, x: &str, y: &str) -> Option<String> {
    match op {
        OpDef::Sign(c) => match crate::operations::formula(*c) {
            Some((ps, body)) => put(&ps, &body, x, y),
            None => matches!(c, '+' | '-' | '*').then(|| format!("({x}){c}({y})")),
        },
        OpDef::Rule(ps, body) => put(ps, body, x, y),
        OpDef::Name(f) => Some(format!("{}({x},{y})", crate::views::written(f))),
        _ => None,
    }
}

fn put(ps: &[Vec<String>], body: &str, x: &str, y: &str) -> Option<String> {
    let [a, b] = [ps.first()?, ps.get(1)?];
    if a.len() != 1 || b.len() != 1 {
        return None;
    }
    crate::algebra::substitute(body, &[&a[0], &b[0]], &[x.to_string(), y.to_string()])
}

/// 2×2 の演算の、成分の式
fn body(op: &OpDef, params: &Params) -> Option<Body> {
    let m = |k: usize| {
        let [a, b, c, d] = LETTERS[k];
        format!("⟦{a},{b};{c},{d}⟧")
    };
    let e = crate::parser::parse_with(&applied(op, &m(0), &m(1))?, &crate::expand::names()).ok()?;
    let defs = crate::expand::current_defs();
    let letters: Vec<String> = LETTERS[..2].concat().iter().map(|s| s.to_string()).collect();
    match work(|| Converter::new(&defs, params).with_letters(&letters, &[], &e).ok())? {
        Term::Matrix(2, 2, v) => Some(Body::square(v)),
        _ => None,
    }
}

fn det(v: &[Term]) -> Term {
    crate::exact::commands::expand(&add(vec![mul(vec![v[0].clone(), v[3].clone()]), neg(mul(vec![v[1].clone(), v[2].clone()]))]))
}

/// 法則（台が行列の全体でなければ None）
pub(super) fn laws(s: &Source, params: &Params) -> Option<(Vec<Found>, Vec<String>)> {
    let set = &s.carrier.as_ref()?.text;
    let (n, regular) = size(set)?;
    let op = s.ops.get(&Role::And)?;
    let sign = crate::operations::shown(&crate::algebra::eval::single_sign(s).to_string());
    let refuse = |why: &str| Some((vec![Found::new("法則", Outcome::Open(why.into()))], Vec::new()));
    if s.shape == Shape::Two {
        return refuse("行列の全体では、演算 1 つずつの組にしてください");
    }
    if n > 2 {
        return if regular { refuse("3×3 からの可逆な行列の全体は、まだ調べられません") } else { Some((large(op, n, params), Vec::new())) };
    }
    let Some(b) = body(op, params) else { return refuse("演算の式を、2×2 の行列の成分の式にできません（値が 2×2 の行列でないか、扱えない関数があります）") };
    if !regular {
        let mut found = several(&b, &sign, params);
        // 反例は、成分でなく行列で
        for (k, many) in [(1, 3), (4, 2)] {
            if let (true, Some(at)) = (found[k].out.fails(), witness(&b, many)) {
                found[k].out = Outcome::Fails(at);
            }
        }
        return Some((found, Vec::new()));
    }
    Some((invertible(&b, &sign, params), Vec::new()))
}

/// 試しに入れる可逆な行列（I・−I と、交換しない組）
fn samples() -> Vec<Vec<Term>> {
    [[1, 0, 0, 1], [-1, 0, 0, -1], [1, 1, 0, 1], [1, 0, 1, 1], [0, 1, 1, 0], [2, 0, 0, 1], [0, -1, 1, 0]].iter().map(|m| m.iter().map(|v| Term::int(*v)).collect()).collect()
}

/// 可逆な行列の中の、交換（`many` = 2）・結合（3）の反例
fn witness(b: &Body, many: usize) -> Option<String> {
    let all = samples();
    let differs = |l: &[Term], r: &[Term]| l.iter().zip(r).any(|(l, r)| minus(l, r).as_rat().is_some() && !minus(l, r).is_zero());
    let pairs = || all.iter().flat_map(|p| all.iter().map(move |q| (p, q)));
    if many == 2 {
        let (p, q) = pairs().find(|(p, q)| b.at(p, q).zip(b.at(q, p)).is_some_and(|(l, r)| differs(&l, &r)))?;
        return Some(format!("A = {}, B = {}", b.show(p), b.show(q)));
    }
    let (p, q, r) = pairs().flat_map(|(p, q)| all.iter().map(move |r| (p, q, r))).find(|(p, q, r)| {
        let l = b.at(p, q).and_then(|v| b.at(&v, r));
        l.zip(b.at(q, r).and_then(|v| b.at(p, &v))).is_some_and(|(l, r)| differs(&l, &r))
    })?;
    Some(format!("A = {}, B = {}, C = {}", b.show(p), b.show(q), b.show(r)))
}

/// 可逆な行列の全体の法則
fn invertible(b: &Body, sign: &str, params: &Params) -> Vec<Found> {
    let x = b.letters(0);
    let whole = several(b, sign, params);
    let zero = |t: &Term| vanishes(t, 4);
    let samples = samples();
    let name = |v: &[Term]| b.show(v);
    // 値の行列式が det A det B の数倍か
    let product = b.multiplicative().then_some(());
    let pairs = || samples.iter().flat_map(|p| samples.iter().map(move |q| (p, q)));
    let shut = match product {
        Some(()) => Outcome::Proved,
        None => match pairs().find(|(p, q)| b.at(p, q).is_some_and(|v| det(&v).is_zero())) {
            Some((p, q)) => Outcome::Fails(format!("A = {}, B = {}: A {sign} B = {} は可逆でない", name(p), name(q), b.at(p, q).map_or(String::new(), |v| name(&v)))),
            None => Outcome::Open("行列式の式からは決められません".into()),
        },
    };
    // どの行列でも成り立てば、可逆なものでも。反例は、可逆なものの中から探し直す
    let within = |f: &Found, again: Option<String>| match (&f.out, again) {
        (Outcome::Fails(_), Some(at)) => Outcome::Fails(at),
        (Outcome::Fails(_), None) => Outcome::Open("可逆でない行列では成り立たないが、可逆な行列の反例は見つからない".into()),
        (o, _) => o.clone(),
    };
    let (mut unit, mut inverse) = (whole[2].clone(), whole[3].clone());
    if let Unit::Found(u) = b.unit(params) {
        if unit.out.holds() && det(&u).is_zero() {
            unit = Found::new("単位元", Outcome::Fails(format!("解いて出る {} が、可逆でない", name(&u))));
            inverse = Found::new("逆元", Outcome::Open("単位元が無いので、逆元も決まらない".into()));
        } else if unit.out.holds() {
            // 分母が det A の数倍だけで、逆元の行列式が 0 にならない（det A との積が数）
            let good = b.inverse(&u, params).filter(|g| {
                let own = det(&x);
                let over = |d: &Term| zero(&minus(d, &own)) || zero(&add(vec![d.clone(), own.clone()]));
                let back = b.at(&x, &g.formula).is_some();
                g.formula.iter().flat_map(denominators).all(|d| over(&d)) && product.is_some() && back
            });
            inverse = match good {
                Some(g) => Found { value: Some(format!("{}⁻¹ = {}", name(&x), name(&g.formula))), ..Found::new("逆元", Outcome::Proved) },
                None => match inverse_outcome(b, &u, None, params) {
                    Some((o, _, _)) if o.holds() => Found::new("逆元", Outcome::Open("逆元が可逆かどうか、決められません".into())),
                    _ => Found::new("逆元", Outcome::Open("この方法では決められません".into())),
                },
            };
        }
    }
    vec![Found::new("閉じている", shut), Found::new("結合", within(&whole[1], witness(b, 3))), unit, inverse, Found::new("交換", within(&whole[4], witness(b, 2)))]
}

/// 3×3 からの行列の全体: 結合・交換は成分の式で、単位元は $cI$ の形だけを試す
fn large(op: &OpDef, n: usize, params: &Params) -> Vec<Found> {
    let open = |what: &str| Outcome::Open(what.into());
    let defs = crate::expand::current_defs();
    // 成分の文字 a1, a2, …
    let letters: Vec<String> = "abc".chars().flat_map(|c| (1..=n * n).map(move |k| format!("{c}{k}"))).collect();
    let written: Vec<String> = "abc".chars().flat_map(|c| (1..=n * n).map(move |k| format!("{c}_{k}"))).collect();
    let whole = |v: &[String]| format!("⟦{}⟧", v.chunks(n).map(|r| r.join(",")).collect::<Vec<_>>().join(";"));
    let general = |k: usize| whole(&written[k * n * n..(k + 1) * n * n]);
    let entry = |i: usize, j: usize, extra: i64| whole(&(0..n * n).map(|k| if k == i * n + j { "1".into() } else if k / n == k % n { extra.to_string() } else { "0".to_string() }).collect::<Vec<_>>());
    let scalar = |c: i64| whole(&(0..n * n).map(|k| if k / n == k % n { c.to_string() } else { "0".into() }).collect::<Vec<_>>());
    let value = |t: &str| -> Option<Vec<Term>> {
        let e = crate::parser::parse_with(t, &crate::expand::names()).ok()?;
        match work(|| Converter::new(&defs, params).with_letters(&letters, &[], &e).ok())? {
            Term::Matrix(r, c, v) if (r, c) == (n, n) => Some(v),
            _ => None,
        }
    };
    let f = |x: &str, y: &str| applied(op, x, y);
    // 0 でない差があれば Some(false)、すべて 0 なら Some(true)
    let same = |l: Option<String>, r: Option<String>| -> Option<bool> {
        let (l, r) = (value(&l?)?, value(&r?)?);
        let d: Vec<Term> = l.iter().zip(&r).map(|(l, r)| crate::exact::commands::expand(&minus(l, r))).collect();
        if d.iter().all(Term::is_zero) { Some(true) } else { d.iter().any(|t| t.as_rat().is_some() && !t.is_zero()).then_some(false) }
    };
    let swap = |x: &str, y: &str| same(f(x, y), f(y, x));
    let regroup = |x: &str, y: &str, z: &str| same(f(x, y).and_then(|v| f(&v, z)), f(y, z).and_then(|v| f(x, &v)));
    let [a, b, c] = [0, 1, 2].map(general);
    // 反例は、1 か所だけ 1 の行列と、それに I を足したもの
    let few: Vec<String> = [(0, 1), (1, 0), (1, 2)].iter().flat_map(|(i, j)| [entry(*i, *j, 0), entry(*i, *j, 1)]).collect();
    let shown = |t: &str| value(t).map_or(t.to_string(), |v| format!("[{}]", v.chunks(n).map(|r| format!("[{}]", r.iter().map(crate::limits_state::say::term).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join(", ")));
    let undecided = || open("この方法では決められません");
    let commutes = match swap(&a, &b) {
        Some(true) => Outcome::Proved,
        _ => few.iter().flat_map(|x| few.iter().map(move |y| (x, y))).find(|(x, y)| swap(x, y) == Some(false)).map_or_else(undecided, |(x, y)| Outcome::Fails(format!("A = {}, B = {}", shown(x), shown(y)))),
    };
    let joins = match regroup(&a, &b, &c) {
        Some(true) => Outcome::Proved,
        _ => few.iter().flat_map(|x| few.iter().map(move |y| (x, y))).flat_map(|(x, y)| few.iter().map(move |z| (x, y, z))).find(|(x, y, z)| regroup(x, y, z) == Some(false)).map_or_else(undecided, |(x, y, z)| Outcome::Fails(format!("A = {}, B = {}, C = {}", shown(x), shown(y), shown(z)))),
    };
    // 成分の式に分母が無ければ、どの行列でも値がある
    let shut = match f(&a, &b).and_then(|t| value(&t)) {
        Some(v) if v.iter().all(|t| denominators(t).is_empty()) => Outcome::Proved,
        _ => undecided(),
    };
    let unit = [("O", 0), ("I", 1), ("2I", 2), ("−I", -1)].into_iter().find(|(_, k)| same(f(&scalar(*k), &a), Some(a.clone())) == Some(true) && same(f(&a, &scalar(*k)), Some(a.clone())) == Some(true));
    vec![
        Found::new("閉じている", shut),
        Found::new("結合", joins),
        match unit {
            Some((name, _)) => Found { value: Some(name.into()), ..Found::new("単位元", Outcome::Proved) },
            None => Found::new("単位元", open("O・I・2I・−I は単位元でない。ほかは、3×3 からの行列では調べていない")),
        },
        Found::new("逆元", open("3×3 からの行列の全体では、まだ調べられません")),
        Found::new("交換", commutes),
    ]
}
