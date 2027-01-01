//! どの関数でも成り立つかを聞く、$L^p$ ノルムの不等式 $\lVert fg\rVert_1\le\lVert f\rVert_p\lVert g\rVert_q$・$\lVert f+g\rVert_p\le\lVert f\rVert_p+\lVert g\rVert_p$・
//! $\lVert f*g\rVert_1\le\lVert f\rVert_1\lVert g\rVert_1$。
//!
//! | 形 | 決め方 |
//! |---|---|
//! | 積 $\lVert\prod f_i^{a_i}\rVert_r\le\prod\lVert f_i^{b_i}\rVert_{p_i}^{k_i}$ | ヘルダーの不等式: 関数ごとの次数が同じで $\frac1r=\sum\frac{k_i}{p_i}$（長さ 1 の範囲なら $\ge$ でも） |
//! | 和 | ミンコフスキーの不等式（同じ $p\ge1$ の三角不等式。[`super::inner_products::triangle`]） |
//! | 畳み込み $\lVert f*g\rVert_r$ | ヤングの不等式: $1+\frac1r=\frac1p+\frac1q$ |
//! | 等式 | $\lVert\lvert f\rvert^b\rVert_p=\lVert f\rVert_{bp}^b$ で指数をそろえて同じか |
//!
//! 指数の文字の条件は、上の行か $\Rightarrow$ の前の $\frac1p+\frac1q=1$。書いていないときは、成り立つための条件を答える。
//! 「偽」は、2 つの部分で値の違う関数を実際に入れて、両辺がはっきり違ったときだけ

use std::collections::BTreeMap;

use super::inner_products::{combo, relation, told, triangle, Value2};
use super::{Read, Sheet};
use crate::exact::num::Rat;
use crate::functions::Func;
use crate::parser::{parse, BinOp, Expr};
use crate::views::set_of_sets::{bare, matching, split};

/// $\frac1p$ の 1 次式: 文字ごとの係数（数の項は空の名前）
type Inverse = BTreeMap<String, Rat>;

#[derive(Clone, Debug)]
struct Norm {
    inner: Expr,
    /// $\frac1p$
    inverse: Inverse,
    range: String,
}

const EXPONENTS: [&str; 5] = ["p", "q", "r", "s", "theta"];

fn inverse(t: &str) -> Option<Inverse> {
    let t = bare(t).trim();
    if t == "∞" {
        return Some(Inverse::new());
    }
    if EXPONENTS[..4].contains(&t) {
        return Some(Inverse::from([(t.to_string(), Rat::ONE)]));
    }
    let v: f64 = t.parse().ok()?;
    (v > 0.0 && v.fract() == 0.0).then(|| Inverse::from([(String::new(), Rat::ONE / Rat::from(v as i64))]))
}

fn added(a: &Inverse, b: &Inverse, k: &Rat) -> Inverse {
    let mut out = a.clone();
    for (n, c) in b {
        *out.entry(n.clone()).or_insert(Rat::ZERO) += c.clone() * k.clone();
    }
    out.retain(|_, c| *c != Rat::ZERO);
    out
}

/// 条件 $\frac1p+\frac1q=1$ の、左 − 右
fn condition(t: &str) -> Option<Inverse> {
    fn side(e: &Expr) -> Option<Inverse> {
        Some(match e {
            Expr::Num(v) if v.fract() == 0.0 => if *v == 0.0 { Inverse::new() } else { Inverse::from([(String::new(), Rat::from(*v as i64))]) },
            Expr::Bin(BinOp::Add, a, b) => added(&side(a)?, &side(b)?, &Rat::ONE),
            Expr::Bin(BinOp::Sub, a, b) => added(&side(a)?, &side(b)?, &Rat::from(-1)),
            Expr::Bin(BinOp::Div, a, b) => match (&**a, &**b) {
                (Expr::Num(k), Expr::Var(p)) if k.fract() == 0.0 && EXPONENTS[..4].contains(&p.as_str()) => Inverse::from([(p.clone(), Rat::from(*k as i64))]),
                (Expr::Num(k), Expr::Num(d)) if *d != 0.0 && k.fract() == 0.0 && d.fract() == 0.0 => Inverse::from([(String::new(), Rat::from(*k as i64) / Rat::from(*d as i64))]),
                _ => return None,
            },
            _ => return None,
        })
    }
    let (l, sign, r) = relation(bare(t))?;
    let out = added(&side(&parse(&l).ok()?)?, &side(&parse(&r).ok()?)?, &Rat::from(-1));
    (sign == '=' && out.keys().any(|n| !n.is_empty())).then_some(out)
}

/// ノルムを名前に替えた文
fn lifted(t: &str, out: &mut Vec<Norm>) -> Option<String> {
    let (mut now, mut at) = (String::new(), 0);
    'next: while at < t.len() {
        let rest = &t[at..];
        for head in ["@lpnormon", "@lpnorm"] {
            let Some(r) = rest.strip_prefix(head).filter(|r| r.starts_with('(')) else { continue };
            let end = matching(r)?;
            let parts = split(&r[1..end], |c| c == ',');
            let (f, p, range) = match parts.as_slice() {
                [f, p] if head == "@lpnorm" => (f, p, String::new()),
                [f, p, ..] => (f, p, parts[2..].join(",").trim().to_string()),
                _ => return None,
            };
            let names = Vec::new();
            let inner = crate::parser::parse_with(&f.replace('⊛', "⊗"), &names).ok()?;
            now += &format!(" {{hat_q{}}} ", 9000 + out.len());
            out.push(Norm { inner, inverse: inverse(p)?, range });
            at += head.len() + end + 1;
            continue 'next;
        }
        let c = rest.chars().next()?;
        now.push(c);
        at += c.len_utf8();
    }
    Some(now)
}

/// 関数の積 $c\prod f^{a}$ の、関数ごとの次数
fn monomial(e: &Expr) -> Option<BTreeMap<String, Rat>> {
    let join = |a: BTreeMap<String, Rat>, b: BTreeMap<String, Rat>, k: Rat| {
        let mut out = a;
        for (n, c) in b {
            *out.entry(n).or_insert(Rat::ZERO) += c * k.clone();
        }
        out
    };
    Some(match e {
        Expr::Var(n) if matches!(n.as_str(), "f" | "g" | "h" | "u" | "v") => BTreeMap::from([(n.clone(), Rat::ONE)]),
        Expr::Call(Func::Abs | Func::Conj, v) => monomial(v.first()?)?,
        Expr::Neg(a) => monomial(a)?,
        Expr::Bin(BinOp::Mul, a, b) => join(monomial(a)?, monomial(b)?, Rat::ONE),
        Expr::Bin(BinOp::Pow, a, k) => match &**k {
            Expr::Num(k) if *k > 0.0 && k.fract() == 0.0 => join(BTreeMap::new(), monomial(a)?, Rat::from(*k as i64)),
            _ => return None,
        },
        _ => return None,
    })
}

/// 数を掛けた関数 $cF$ の $|c|$ と $F$
fn factored(e: &Expr) -> Option<(Rat, Expr)> {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => match (&**a, &**b) {
            (Expr::Num(k), _) if k.fract() == 0.0 && *k != 0.0 => Some((Rat::from(k.abs() as i64), (**b).clone())),
            _ => {
                let (k, a) = factored(a)?;
                Some((k, Expr::Bin(BinOp::Mul, Box::new(a), b.clone())))
            }
        },
        Expr::Neg(a) => Some(factored(a).unwrap_or((Rat::ONE, (**a).clone()))),
        Expr::Bin(BinOp::Div, a, b) => match &**b {
            Expr::Num(k) if k.fract() == 0.0 && *k != 0.0 => {
                let (c, a) = factored(a).unwrap_or((Rat::ONE, (**a).clone()));
                Some((c / Rat::from(k.abs() as i64), a))
            }
            _ => None,
        },
        _ => None,
    }
}

/// ヤングの不等式 $ab\le\frac{a^p}p+\frac{b^q}q$（$\frac1p+\frac1q=1$）: 重みつきの相加・相乗平均。0 以上の数 $a,b$ で
pub(crate) fn weighted(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    if !t.contains("^(p)") && !t.contains("^(q)") || t.contains(['@', '∈', '[', ';', '⦃']) {
        return Ok(None);
    }
    Ok(means(t, sheet, notes))
}

fn means(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let parts = split(t, |c| c == '⇒');
    let (given, last) = match parts.as_slice() {
        [c] => (Vec::new(), *c),
        [p, c] => (split(p, |c| c == ',' || c == '∧'), *c),
        _ => return None,
    };
    let (l, sign, r) = relation(bare(last))?;
    (sign == '≤').then_some(())?;
    let mut facts: Vec<Inverse> = given.iter().filter_map(|g| condition(g)).collect();
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    for c in sheet.lines[..end].iter().filter_map(|l| condition(l)) {
        facts.push(c);
        notes.push("上の行を条件にしました".into());
    }
    // 右辺 Σ x^p/p
    fn sum(e: &Expr, out: &mut Vec<(String, String)>) -> Option<()> {
        match e {
            Expr::Bin(BinOp::Add, a, b) => sum(a, out).and_then(|()| sum(b, out)),
            Expr::Bin(BinOp::Div, a, b) => match (&**a, &**b) {
                (Expr::Bin(BinOp::Pow, x, p), Expr::Var(q)) => match (&**x, &**p) {
                    (Expr::Var(x), Expr::Var(p)) if p == q && EXPONENTS[..4].contains(&p.as_str()) && x.len() == 1 => {
                        out.push((x.clone(), p.clone()));
                        Some(())
                    }
                    _ => None,
                },
                _ => None,
            },
            Expr::Bin(BinOp::Mul, a, b) => match (&**a, &**b) {
                (Expr::Bin(BinOp::Div, one, q), pow) if **one == Expr::Num(1.0) => sum(&Expr::Bin(BinOp::Div, Box::new(pow.clone()), q.clone()), out),
                _ => None,
            },
            _ => None,
        }
    }
    let mut terms = Vec::new();
    // 向きが逆の a^p/p+b^q/q ≤ ab
    let turned = sum(&parse(&r).ok()?, &mut terms).is_none();
    let (l, r) = if turned { (r, l) } else { (l, r) };
    if turned {
        terms.clear();
        sum(&parse(&r).ok()?, &mut terms)?;
    }
    // 左辺は、その文字の積
    let mut letters = Vec::new();
    parse(&l).ok()?.collect_vars(&mut letters);
    let product = parse(&terms.iter().map(|t| t.0.as_str()).collect::<Vec<_>>().join("*")).ok()?;
    let spread = |e: &Expr| {
        fn go(e: &Expr, out: &mut Vec<String>) -> bool {
            match e {
                Expr::Bin(BinOp::Mul, a, b) => go(a, out) && go(b, out),
                Expr::Var(n) => {
                    out.push(n.clone());
                    true
                }
                _ => false,
            }
        }
        let mut v = Vec::new();
        let ok = go(e, &mut v);
        v.sort();
        ok.then_some(v)
    };
    if terms.len() < 2 || spread(&parse(&l).ok()?)? != spread(&product)? || letters.iter().any(|n| sheet.params.contains_key(n)) {
        return None;
    }
    let total = terms.iter().fold(Inverse::from([(String::new(), Rat::from(-1))]), |s, t| added(&s, &Inverse::from([(t.1.clone(), Rat::ONE)]), &Rat::ONE));
    let met = facts.iter().any(|f| f.iter().find(|(n, _)| !n.is_empty()).is_some_and(|(n, c)| total.get(n).is_some_and(|d| added(&total, f, &(-(d.clone() / c.clone()))).is_empty())));
    let names = letters.join("・");
    if turned {
        return told(format!("一般には成り立たない（偽）。反例: {} = 1、{} = 0 のとき、片側は 0、もう片側は正", terms[0].0, terms[1..].iter().map(|t| t.0.as_str()).collect::<Vec<_>>().join(" = ")));
    }
    let said = format!("0 以上のどの数 {names} でも（重みつきの相加・相乗平均の不等式。ヤングの不等式）");
    if met {
        told(format!("成り立つ（真）。{said}"))
    } else if facts.is_empty() {
        told(format!("{} のとき成り立つ（真）。{said}", shown(&total)))
    } else {
        None
    }
}

/// 辺: 係数 × ノルムの番号と累乗の積、の和
type Terms = Vec<(Rat, Vec<(usize, u32)>)>;

fn terms(e: &Expr) -> Option<Terms> {
    let scale = |t: Terms, k: Rat| t.into_iter().map(|(c, v)| (c * k.clone(), v)).collect::<Terms>();
    Some(match e {
        Expr::Num(v) if v.fract() == 0.0 => vec![(Rat::from(*v as i64), Vec::new())],
        Expr::Var(n) => vec![(Rat::ONE, vec![(super::any_sets::index(n)?, 1)])],
        Expr::Neg(a) => scale(terms(a)?, Rat::from(-1)),
        Expr::Bin(BinOp::Add, a, b) => [terms(a)?, terms(b)?].concat(),
        Expr::Bin(BinOp::Sub, a, b) => [terms(a)?, scale(terms(b)?, Rat::from(-1))].concat(),
        Expr::Bin(BinOp::Mul, a, b) => {
            let (a, b) = (terms(a)?, terms(b)?);
            a.iter().flat_map(|(c, p)| b.iter().map(move |(d, q)| (c.clone() * d.clone(), [p.clone(), q.clone()].concat()))).collect()
        }
        Expr::Bin(BinOp::Pow, a, k) => match (&**k, terms(a)?.as_slice()) {
            (Expr::Num(k), [(c, v)]) if *c == Rat::ONE && (1.0..=6.0).contains(k) && k.fract() == 0.0 => vec![(Rat::ONE, v.iter().map(|(n, e)| (*n, e * *k as u32)).collect())],
            _ => return None,
        },
        _ => return None,
    })
}

fn value(e: &Expr, at: &dyn Fn(&str) -> Option<f64>) -> Option<f64> {
    Some(match e {
        Expr::Num(v) => *v,
        Expr::Var(n) => at(n)?,
        Expr::Neg(a) => -value(a, at)?,
        Expr::Call(Func::Abs, v) => value(v.first()?, at)?.abs(),
        Expr::Call(Func::Conj, v) => value(v.first()?, at)?,
        Expr::Bin(op, a, b) => {
            let (a, b) = (value(a, at)?, value(b, at)?);
            match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div => a / b,
                BinOp::Pow => a.powf(b),
            }
        }
        _ => return None,
    })
}

/// 畳み込みの 2 つの関数
fn convolved(e: &Expr) -> Option<(&Expr, &Expr)> {
    match e {
        Expr::Op { op, args } if op == crate::parser::KRONECKER => args.first().zip(args.get(1)),
        _ => None,
    }
}

/// 反例に使う関数: 長さ 1 ずつの区間の値
struct Sample<'a> {
    values: &'a BTreeMap<String, [f64; 2]>,
    weights: [f64; 2],
}

impl Sample<'_> {
    fn norm(&self, n: &Norm, powers: &BTreeMap<String, f64>) -> Option<f64> {
        let inverse = n.inverse.iter().map(|(k, c)| Some(c.to_f64().value() * if k.is_empty() { 1.0 } else { 1.0 / powers.get(k)? })).sum::<Option<f64>>()?;
        let at = |e: &Expr, k: usize| value(e, &|n| self.values.get(n).map(|v| v[k]));
        if let Some((f, g)) = convolved(&n.inner) {
            // 区間 [0,1)・[1,2) の段の畳み込みは、0, 1, 2, 3 を結ぶ折れ線
            let (a, b) = ([at(f, 0)?, at(f, 1)?], [at(g, 0)?, at(g, 1)?]);
            let knots = [0.0, a[0] * b[0], a[0] * b[1] + a[1] * b[0], a[1] * b[1], 0.0];
            if inverse < 1e-12 {
                return Some(knots.iter().fold(0.0, |m: f64, v| m.max(v.abs())));
            }
            let p = 1.0 / inverse;
            // |u+(v−u)t|^p の積分
            let piece = |u: f64, v: f64| {
                let antiderivative = |x: f64| x.signum() * x.abs().powf(p + 1.0) / (p + 1.0);
                if (v - u).abs() < 1e-12 { u.abs().powf(p) } else { (antiderivative(v) - antiderivative(u)) / (v - u) }
            };
            return Some(knots.windows(2).map(|w| piece(w[0], w[1])).sum::<f64>().powf(inverse));
        }
        let (x, y) = (at(&n.inner, 0)?.abs(), at(&n.inner, 1)?.abs());
        if inverse < 1e-12 {
            return Some(x.max(y));
        }
        Some((self.weights[0] * x.powf(1.0 / inverse) + self.weights[1] * y.powf(1.0 / inverse)).powf(inverse))
    }

    fn side(&self, t: &Terms, norms: &[Norm], powers: &BTreeMap<String, f64>) -> Option<f64> {
        t.iter().map(|(c, v)| Some(c.to_f64().value() * v.iter().map(|(k, e)| Some(self.norm(&norms[*k], powers)?.powi(*e as i32))).product::<Option<f64>>()?)).sum()
    }
}

fn shown(i: &Inverse) -> String {
    let mut out = String::new();
    for (n, c) in i.iter().filter(|(n, _)| !n.is_empty()) {
        let sign = if *c < Rat::ZERO { " − " } else if out.is_empty() { "" } else { " + " };
        let size = if *c < Rat::ZERO { -c.clone() } else { c.clone() };
        out += &format!("{sign}{size}/{n}");
    }
    let k = i.get("").cloned().unwrap_or(Rat::ZERO);
    format!("{} = {}", out.trim(), -k)
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    if !t.contains("@lpnorm") || t.contains(['⟦', '⦃', '∀', '∃', '…']) || ["@forall", "@lim", "@sup", "{hat_", "@sum", "{ell}", "{cal_F}"].iter().any(|w| t.contains(w)) {
        return Ok(None);
    }
    Ok(decided(t, sheet, notes))
}

fn decided(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let parts = split(t, |c| c == '⇒');
    let (given, last) = match parts.as_slice() {
        [c] => (Vec::new(), *c),
        [p, c] => (split(p, |c| c == ',' || c == '∧'), *c),
        _ => return None,
    };
    let (left, sign, right) = relation(bare(last))?;
    let mut norms = Vec::new();
    let (l, r) = (lifted(&left, &mut norms)?, lifted(&right, &mut norms)?);
    if norms.is_empty() || norms.iter().any(|n| n.range != norms[0].range) {
        return None;
    }
    let mut names = Vec::new();
    norms.iter().for_each(|n| n.inner.collect_vars(&mut names));
    names.sort();
    if names.is_empty() || !names.iter().all(|n| matches!(n.as_str(), "f" | "g" | "h" | "u" | "v")) || names.iter().any(|n| crate::derivatives::taken(sheet, n)) || ["p", "q", "r", "s"].iter().any(|n| sheet.params.contains_key(*n)) {
        return None;
    }
    // L² のノルムだけの 1 次結合は、内積空間の公式（inner_products.rs）
    let half = Inverse::from([(String::new(), Rat::ONE / Rat::from(2))]);
    if norms[0].range.is_empty() && norms.iter().all(|n| n.inverse == half && combo(&n.inner).is_some()) {
        return None;
    }
    let mut facts: Vec<Inverse> = Vec::new();
    for g in &given {
        match condition(g) {
            Some(c) => facts.push(c),
            // 1≤p などの範囲
            None if !g.contains("norm") => {}
            None => return None,
        }
    }
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    for c in sheet.lines[..end].iter().filter_map(|l| condition(l)) {
        facts.push(c);
        notes.push("上の行を条件にしました".into());
    }
    let (a, b) = (terms(&parse(&l).ok()?)?, terms(&parse(&r).ok()?)?);
    let whose = format!("どの関数 {} でも", names.join("・"));
    // ‖3f‖ = 3‖f‖ の数の倍数は前へ
    let (mut a, mut b) = (a, b);
    for n in 0..norms.len() {
        if let Some((k, inner)) = factored(&norms[n].inner) {
            norms[n].inner = inner;
            for t in a.iter_mut().chain(b.iter_mut()) {
                for (_, e) in t.1.iter().filter(|p| p.0 == n) {
                    (0..*e).for_each(|_| t.0 *= k.clone());
                }
            }
        }
    }
    // 条件の倍数を引いて 0 か
    let met = |i: &Inverse| i.is_empty() || facts.iter().any(|f| f.iter().find(|(n, _)| !n.is_empty()).is_some_and(|(n, c)| i.get(n).is_some_and(|d| added(i, f, &(-(d.clone() / c.clone()))).is_empty())));
    let unit = norms[0].range == "[0,1]" || norms[0].range == "(0,1)";
    let yes = |how: &str, rest: &Inverse| {
        if met(rest) {
            told(format!("成り立つ（真）。{whose}（{how}）"))
        } else if rest.keys().any(|n| !n.is_empty()) && facts.is_empty() {
            told(format!("{} のとき成り立つ（真）。{whose}（{how}。ほかの指数では、一般には成り立ちません）", shown(rest)))
        } else {
            None
        }
    };
    if sign != '<' {
        if let ([(c, small)], [(d, big)]) = (a.as_slice(), b.as_slice()) {
            if let [(s, 1)] = small.as_slice() {
                let left = &norms[*s];
                // ヤング
                if let (Some((f, g)), true, '≤') = (convolved(&left.inner), *c <= *d, sign) {
                    if let [(x, 1), (y, 1)] = big.as_slice() {
                        let (p, q) = (&norms[*x], &norms[*y]);
                        if p.inner == *f && q.inner == *g || p.inner == *g && q.inner == *f {
                            let rest = added(&added(&added(&p.inverse, &q.inverse, &Rat::ONE), &left.inverse, &Rat::from(-1)), &Inverse::from([(String::new(), Rat::ONE)]), &Rat::from(-1));
                            if let Some(t) = yes("ヤングの不等式。指数は 1 以上", &rest) {
                                return Some(t);
                            }
                        }
                    }
                }
            }
            // ヘルダー
            let degrees = |v: &[(usize, u32)]| -> Option<(BTreeMap<String, Rat>, Inverse)> {
                let mut all = BTreeMap::new();
                let mut inverse = Inverse::new();
                for (k, e) in v {
                    for (n, a) in monomial(&norms[*k].inner)? {
                        *all.entry(n).or_insert(Rat::ZERO) += a * Rat::from(i64::from(*e));
                    }
                    inverse = added(&inverse, &norms[*k].inverse, &Rat::from(i64::from(*e)));
                }
                Some((all, inverse))
            };
            if let (Some((m, i)), Some((n, j))) = (degrees(small), degrees(big)) {
                let rest = added(&j, &i, &Rat::from(-1));
                // ‖|f|^b‖_p = ‖f‖_{bp}^b
                let alone = |v: &[(usize, u32)]| v.len() == 1 && monomial(&norms[v[0].0].inner).is_some_and(|m| m.len() == 1);
                if sign == '=' && c == d && m == n && alone(small) && alone(big) && met(&rest) {
                    return told(format!("成り立つ（真）。{whose}"));
                }
                if sign == '≤' && c <= d && m == n && small.len() == 1 && small[0].1 >= 1 {
                    if let Some(t) = yes("ヘルダーの不等式", &rest) {
                        return Some(t);
                    }
                    // 長さ 1 の範囲では、指数が大きいほどノルムも大きい
                    if unit && rest.len() == 1 && rest.get("").is_some_and(|k| *k < Rat::ZERO) {
                        return told(format!("成り立つ（真）。{whose}（ヘルダーの不等式。範囲の長さが 1 なので）"));
                    }
                }
            }
        }
        // ミンコフスキー
        let same = norms.iter().all(|n| n.inverse == norms[0].inverse);
        if sign == '≤' && same {
            let combos = |t: &Terms| -> Option<Vec<Value2>> { t.iter().map(|(c, v)| if let [(k, 1)] = v.as_slice() { Some((c.clone(), combo(&norms[*k].inner)?)) } else { None }).collect() };
            if let (Some(mut l), Some(mut r)) = (combos(&a), combos(&b)) {
                // 負の項を反対の辺へ
                let (up, down): (Vec<Value2>, Vec<Value2>) = l.drain(..).partition(|x| x.0 > Rat::ZERO);
                let (good, bad): (Vec<Value2>, Vec<Value2>) = r.drain(..).partition(|x| x.0 > Rat::ZERO);
                let turn = |v: Vec<Value2>| v.into_iter().map(|(c, x)| (-c, x)).collect::<Vec<_>>();
                let (l, r) = ([up, turn(bad)].concat(), [good, turn(down)].concat());
                if l.len() == 1 && triangle(&l[0], &r) {
                    let p = if norms[0].inverse.keys().any(|n| !n.is_empty()) { "。指数は 1 以上" } else { "" };
                    return told(format!("成り立つ（真）。{whose}（ミンコフスキーの不等式{p}）"));
                }
            }
        }
    }
    // 反例
    const VALUES: [f64; 4] = [1.0, 0.0, 2.0, -1.0];
    let letters: Vec<String> = ["p", "q", "r", "s"].iter().filter(|n| norms.iter().any(|x| x.inverse.contains_key(**n)) || facts.iter().any(|f| f.contains_key(**n))).map(|n| n.to_string()).collect();
    const POWERS: [f64; 5] = [2.0, 3.0, 1.5, 4.0, 1.0];
    let weights = if norms.iter().any(|n| convolved(&n.inner).is_some()) { vec![[1.0, 1.0]] } else if unit { vec![[0.5, 0.5], [0.25, 0.75]] } else { vec![[1.0, 1.0], [1.0, 2.0], [0.25, 0.25]] };
    for e in 0..POWERS.len().pow(letters.len() as u32) {
        let mut rest = e;
        let powers: BTreeMap<String, f64> = letters.iter().map(|n| { let d = rest % POWERS.len(); rest /= POWERS.len(); (n.clone(), POWERS[d]) }).collect();
        if !facts.iter().all(|f| f.iter().map(|(n, c)| c.to_f64().value() * if n.is_empty() { 1.0 } else { 1.0 / powers[n] }).sum::<f64>().abs() < 1e-9) {
            continue;
        }
        for w in &weights {
            for k in 0..(VALUES.len() * VALUES.len()).pow(names.len() as u32) {
                let mut rest = k;
                let values: BTreeMap<String, [f64; 2]> = names.iter().map(|n| {
                    let mut pick = || { let d = rest % VALUES.len(); rest /= VALUES.len(); VALUES[d] };
                    (n.clone(), [pick(), pick()])
                }).collect();
                let s = Sample { values: &values, weights: *w };
                let (x, y) = (s.side(&a, &norms, &powers)?, s.side(&b, &norms, &powers)?);
                let slack = 1e-9 * (1.0 + x.abs().max(y.abs()));
                let bad = match sign { '=' => (x - y).abs() > slack, '<' => x >= y - slack, _ => x > y + slack };
                if !bad {
                    continue;
                }
                let num = crate::critical::num_text;
                let said = values.iter().map(|(n, v)| format!("{n} = {}, {}", num(v[0]), num(v[1]))).chain(powers.iter().map(|(n, v)| format!("{n} = {}", num(*v)))).collect::<Vec<_>>().join("、");
                let (x, y) = if last.contains(">=") || last.contains(['>', '≥']) { (y, x) } else { (x, y) };
                return told(format!("一般には成り立たない（偽）。反例: 長さ {}・{} の隣り合う区間で {said} のとき、左辺 {}・右辺 {}", num(w[0]), num(w[1]), num(x), num(y)));
            }
        }
    }
    told("真か偽か、この方法では決められません（値を 2 つ取る関数で試した限り、反例は見つかりません）".into())
}
