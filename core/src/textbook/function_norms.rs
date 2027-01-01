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

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::inner_products::{combo, premise, relation, told, triangle, Value2};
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
type Terms = Vec<(Rat, Vec<(usize, Rat)>)>;

/// 1 乗のノルム 1 つ・2 つ
fn single(v: &[(usize, Rat)]) -> Option<usize> {
    if let [(k, e)] = v { (*e == Rat::ONE).then_some(*k) } else { None }
}

fn double(v: &[(usize, Rat)]) -> Option<(usize, usize)> {
    if let [(k, e), (j, d)] = v { (*e == Rat::ONE && *d == Rat::ONE).then_some((*k, *j)) } else { None }
}

/// 片側だけにノルムがあるか
fn one_side(a: &Terms, b: &Terms) -> bool {
    a.iter().all(|t| t.1.is_empty()) != b.iter().all(|t| t.1.is_empty())
}

fn terms(e: &Expr) -> Option<Terms> {
    let scale = |t: Terms, k: Rat| t.into_iter().map(|(c, v)| (c * k.clone(), v)).collect::<Terms>();
    Some(match e {
        Expr::Num(v) if v.fract() == 0.0 => vec![(Rat::from(*v as i64), Vec::new())],
        Expr::Var(n) => vec![(Rat::ONE, vec![(super::any_sets::index(n)?, Rat::ONE)])],
        Expr::Neg(a) => scale(terms(a)?, Rat::from(-1)),
        Expr::Bin(BinOp::Add, a, b) => [terms(a)?, terms(b)?].concat(),
        Expr::Bin(BinOp::Sub, a, b) => [terms(a)?, scale(terms(b)?, Rat::from(-1))].concat(),
        Expr::Bin(BinOp::Mul, a, b) => {
            let (a, b) = (terms(a)?, terms(b)?);
            a.iter().flat_map(|(c, p)| b.iter().map(move |(d, q)| (c.clone() * d.clone(), [p.clone(), q.clone()].concat()))).collect()
        }
        Expr::Bin(BinOp::Pow, a, k) => {
            let whole = |e: &Expr| if let Expr::Num(v) = e { (*v > 0.0 && v.fract() == 0.0 && *v <= 12.0).then(|| Rat::from(*v as i64)) } else { None };
            let k = match &**k {
                Expr::Bin(BinOp::Div, p, q) => whole(p)? / whole(q)?,
                k => whole(k)?,
            };
            match terms(a)?.as_slice() {
                [(c, v)] if *c == Rat::ONE => vec![(Rat::ONE, v.iter().map(|(n, e)| (*n, e.clone() * k.clone())).collect())],
                _ => return None,
            }
        }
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
        t.iter().map(|(c, v)| Some(c.to_f64().value() * v.iter().map(|(k, e)| Some(self.norm(&norms[*k], powers)?.powf(e.to_f64().value()))).product::<Option<f64>>()?)).sum()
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
    // 成分を決めたベクトルの ‖x‖_1・‖x‖_∞
    if let Some(t) = super::inner_products::components(t, sheet) {
        notes.push("ベクトルの成分を入れました".into());
        return Ok(Some(t));
    }
    Ok(decided(t, sheet, notes))
}

/// 決めていないベクトル $x\in\mathbb R^n$ の $\lVert x\rVert_\infty\le\lVert x\rVert_2\le\lVert x\rVert_1\le\sqrt n\lVert x\rVert_2$。
/// $\lVert x\rVert_p\le C\lVert x\rVert_q$ のいちばん小さい $C$ は、$p\ge q$ なら 1、$p<q$ なら $n^{1/p-1/q}$
fn vectors(t: &str, sheet: &Sheet) -> Option<String> {
    let (left, sign, right) = relation(bare(t))?;
    // 係数 c n^k とノルム
    let side = |s: &str| -> Option<(f64, f64, String, f64)> {
        let mut own = Vec::new();
        let text = lifted(s, &mut own)?;
        let [n] = own.as_slice() else { return None };
        let Expr::Var(x) = &n.inner else { return None };
        if !matches!(x.as_str(), "x" | "y" | "z") || !n.range.is_empty() || n.inverse.keys().any(|k| !k.is_empty()) || crate::derivatives::taken(sheet, x) {
            return None;
        }
        let front = text.replace("{hat_q9000}", "").replace(' ', "");
        let front = front.trim_end_matches('*');
        let (c, k) = match front {
            "" => (1.0, 0.0),
            "sqrt(n)" => (1.0, 0.5),
            "n" => (1.0, 1.0),
            c => (c.parse::<f64>().ok()?, 0.0),
        };
        Some((c, k, x.clone(), n.inverse.get("").map_or(0.0, |v| v.to_f64().value())))
    };
    let ((c, j, x, p), (d, k, y, q)) = (side(&left)?, side(&right)?);
    if x != y || c <= 0.0 || d <= 0.0 || sheet.params.contains_key("n") || p == q && j == k {
        return None;
    }
    let (room, need) = (d / c, (p - q).max(0.0));
    if sign == '≤' && (k - j >= need - 1e-12 && room >= 1.0) {
        return told(format!("成り立つ（真）。どのベクトル {x} ∈ ℝⁿ でも"));
    }
    // 反例: n = 2 の (1, 1)・(1, 0)
    let (two, one) = (|c: f64, e: f64, r: f64| c * 2f64.powf(e + r), |c: f64, e: f64| c * 2f64.powf(e));
    let num = crate::critical::num_text;
    let off = |l: f64, r: f64| if sign == '≤' { l > r + 1e-9 } else { (l - r).abs() > 1e-9 };
    for (v, l, r) in [("(1, 1)", two(c, j, p), two(d, k, q)), ("(1, 0)", one(c, j), one(d, k))] {
        if off(l, r) {
            let (l, r) = if t.contains(">=") || t.contains('≥') { (r, l) } else { (l, r) };
            return told(format!("一般には成り立たない（偽）。反例: {x} = {v} のとき、左辺 {}・右辺 {}", num(l), num(r)));
        }
    }
    None
}

fn decided(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if let Some(said) = vectors(t, sheet) {
        return Some(said);
    }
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
        if a.iter().chain(&b).flat_map(|t| &t.1).any(|(k, e)| *k == n && crate::exact::num::as_int(e).is_none()) {
            continue;
        }
        if let Some((k, inner)) = factored(&norms[n].inner) {
            norms[n].inner = inner;
            for t in a.iter_mut().chain(b.iter_mut()) {
                for (_, e) in t.1.iter().filter(|p| p.0 == n) {
                    (0..e.to_f64().value().round() as u32).for_each(|_| t.0 *= k.clone());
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
            if let Some(s) = single(small) {
                let left = &norms[s];
                // ヤング
                if let (Some((f, g)), true, '≤') = (convolved(&left.inner), *c <= *d, sign) {
                    if let Some((x, y)) = double(big) {
                        let (p, q) = (&norms[x], &norms[y]);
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
            let degrees = |v: &[(usize, Rat)]| -> Option<(BTreeMap<String, Rat>, Inverse)> {
                let mut all = BTreeMap::new();
                let mut inverse = Inverse::new();
                for (k, e) in v {
                    for (n, a) in monomial(&norms[*k].inner)? {
                        *all.entry(n).or_insert(Rat::ZERO) += a * e.clone();
                    }
                    inverse = added(&inverse, &norms[*k].inverse, e);
                }
                Some((all, inverse))
            };
            if let (Some((m, i)), Some((n, j))) = (degrees(small), degrees(big)) {
                let rest = added(&j, &i, &Rat::from(-1));
                // ‖|f|^b‖_p = ‖f‖_{bp}^b
                let alone = |v: &[(usize, Rat)]| v.len() == 1 && monomial(&norms[v[0].0].inner).is_some_and(|m| m.len() == 1);
                if sign == '=' && c == d && m == n && alone(small) && alone(big) && met(&rest) {
                    return told(format!("成り立つ（真）。{whose}"));
                }
                if sign == '≤' && c <= d && m == n && small.len() == 1 {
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
            let combos = |t: &Terms| -> Option<Vec<Value2>> { t.iter().map(|(c, v)| single(v).and_then(|k| Some((c.clone(), combo(&norms[k].inner)?)))).collect() };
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
    // ノルムの値の行 ‖f‖₂=1・‖g‖₂=1 の下の ‖fg‖₁≤1
    let valued: Vec<(Norm, f64, char)> = sheet.lines[..end].iter().filter_map(|l| {
        let (h, sign, r) = relation(l)?;
        let mut own = Vec::new();
        let text = lifted(&h, &mut own)?;
        (own.len() == 1 && text.trim() == "{hat_q9000}" && matches!(sign, '=' | '≤')).then(|| Some((own.pop()?, r.trim().parse::<f64>().ok()?, sign))).flatten()
    }).collect();
    let bounds = sheet.lines[..end].iter().any(|l| l.contains("@lpnorm"));
    if bounds {
        // ‖f‖₃=2 の下の ‖2f‖₃=4
        if let ([(c, one)], [(d, rest)], '=') = (a.as_slice(), b.as_slice(), sign) {
            let (c, one, d) = if rest.is_empty() { (c, one, d) } else { (d, rest, c) };
            let own = single(one).filter(|_| a[0].1.is_empty() != b[0].1.is_empty()).and_then(|s| match &norms[s].inner {
                Expr::Var(n) => valued.iter().find(|v| v.2 == '=' && v.0.inverse == norms[s].inverse && matches!(&v.0.inner, Expr::Var(m) if m == n)),
                _ => None,
            });
            if let Some(v) = own {
                notes.push("上の行を条件にしました".into());
                let same = (c.to_f64().value() * v.1 - d.to_f64().value()).abs() < 1e-9;
                return told(if same { "成り立つ（真）" } else { "成り立たない（偽）。上の行で決めたノルムの値と違います" }.into());
            }
        }
        if let ([(c, small)], [(d, big)], '≤') = (a.as_slice(), b.as_slice(), sign) {
            if let (Some(s), true) = (single(small), big.is_empty()) {
                let goal = d.to_f64().value() / c.to_f64().value();
                // 与えられたノルムの 1 つずつの積で、ヘルダーの不等式
                for mask in 1u32..1 << valued.len().min(6) {
                    let pick: Vec<&(Norm, f64, char)> = valued.iter().enumerate().filter(|(k, _)| mask >> k & 1 == 1).map(|p| p.1).collect();
                    let sum = pick.iter().fold(Inverse::new(), |s, p| added(&s, &p.0.inverse, &Rat::ONE));
                    let mut all: BTreeMap<String, Rat> = BTreeMap::new();
                    for (n, a) in pick.iter().filter_map(|p| monomial(&p.0.inner)).flatten() {
                        *all.entry(n).or_insert(Rat::ZERO) += a;
                    }
                    let product: f64 = pick.iter().map(|p| p.1).product();
                    if monomial(&norms[s].inner).as_ref() == Some(&all) && met(&added(&sum, &norms[s].inverse, &Rat::from(-1))) && product <= goal + 1e-12 {
                        notes.push("上の行を条件にしました".into());
                        return told(format!("成り立つ（真）。条件のもとで、{whose}（ヘルダーの不等式）"));
                    }
                }
                // ヤングの不等式 ‖f*g‖_r ≤ ‖f‖_p‖g‖_q（1+1/r = 1/p+1/q）
                if let Some((f, g)) = convolved(&norms[s].inner) {
                    let of = |n: &Expr| valued.iter().filter(|v| format!("{:?}", v.0.inner) == format!("{n:?}")).collect::<Vec<_>>();
                    for (p, q) in of(f).iter().flat_map(|p| of(g).into_iter().map(move |q| (*p, q))) {
                        let mut sum = added(&added(&p.0.inverse, &q.0.inverse, &Rat::ONE), &norms[s].inverse, &Rat::from(-1));
                        *sum.entry(String::new()).or_insert(Rat::ZERO) -= Rat::ONE;
                        sum.retain(|_, c| *c != Rat::ZERO);
                        if sum.is_empty() && p.1 * q.1 <= goal + 1e-12 {
                            notes.push("上の行を条件にしました".into());
                            return told(format!("成り立つ（真）。条件のもとで、{whose}（ヤングの不等式）"));
                        }
                    }
                }
                // 三角不等式
                let sum = combo(&norms[s].inner).and_then(|c| {
                    c.iter().try_fold(0.0, |sum, (n, k)| {
                        let k = k.letters().is_empty().then(|| k.eval(&|_| None)).flatten()?;
                        let own = valued.iter().find(|v| v.0.inverse == norms[s].inverse && matches!(&v.0.inner, Expr::Var(m) if m == n))?;
                        Some(sum + k.to_f64().value().abs() * own.1)
                    })
                });
                if sum.is_some_and(|v| v <= goal + 1e-12) {
                    notes.push("上の行を条件にしました".into());
                    return told(format!("成り立つ（真）。条件のもとで、{whose}（ミンコフスキーの不等式）"));
                }
            }
        }
        // ほかの関数のノルムの行は、関わらない
        let shared = sheet.lines[..end].iter().any(|l| l.contains("@lpnorm") && crate::generic::Scan::new(l).is_some_and(|s| s.names().iter().any(|n| names.contains(n))));
        let fresh = valued.iter().all(|v| !norms.iter().any(|n| format!("{:?}", n.inner) == format!("{:?}", v.0.inner) && n.inverse == v.0.inverse));
        if shared && !(fresh && one_side(&a, &b) && norms.len() == 1 && matches!(norms[0].inner, Expr::Var(_))) {
            return told(if sign == '=' && one_side(&a, &b) { "上の行だけからは決まりません（このノルムの値は、関数によって違います）" } else { "真か偽か、上の行の条件だけでは決められません" }.into());
        }
    }
    // 片側が数だけの ‖f‖₂=1 は、関数への条件
    if one_side(&a, &b) {
        return premise();
    }
    // 反例
    const VALUES: [f64; 4] = [1.0, 0.0, 2.0, -1.0];
    let letters: Vec<String> = ["p", "q", "r", "s"].iter().filter(|n| norms.iter().any(|x| x.inverse.contains_key(**n)) || facts.iter().any(|f| f.contains_key(**n))).map(|n| n.to_string()).collect();
    const POWERS: [f64; 5] = [2.0, 3.0, 1.5, 4.0, 1.0];
    let weights = if norms.iter().any(|n| convolved(&n.inner).is_some()) { vec![[1.0, 1.0]] } else if unit { vec![[0.5, 0.5], [0.25, 0.75]] } else { vec![[1.0, 1.0], [1.0, 2.0], [0.25, 0.25]] };
    for e in 0..POWERS.len().pow(letters.len() as u32) {
        let mut rest = e;
        let powers: BTreeMap<String, f64> = letters.iter().map(|n| { let d = rest % POWERS.len(); rest /= POWERS.len(); (n.clone(), POWERS[d]) }).collect_tree();
        if !facts.iter().all(|f| f.iter().map(|(n, c)| c.to_f64().value() * if n.is_empty() { 1.0 } else { 1.0 / powers[n] }).sum::<f64>().abs() < 1e-9) {
            continue;
        }
        for w in &weights {
            for k in 0..(VALUES.len() * VALUES.len()).pow(names.len() as u32) {
                let mut rest = k;
                let values: BTreeMap<String, [f64; 2]> = names.iter().map(|n| {
                    let mut pick = || { let d = rest % VALUES.len(); rest /= VALUES.len(); VALUES[d] };
                    (n.clone(), [pick(), pick()])
                }).collect_tree();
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
