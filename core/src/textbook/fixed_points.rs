//! 連続写像の、式を決めない主張: 不動点（ブラウワー）・対蹠点（ボルスク–ウラム）・中間値の定理と、写像度・回転数。
//!
//! | 行 | 読み |
//! |---|---|
//! | $f:D\to D$ は連続 の下の $\exists x\in D\ f(x)=x$・$\forall f\in C(D,D)\ \exists x\in D\ f(x)=x$ | $D$ が閉じた有界の区間・球体 $D^n$・立方体なら真。$\mathbb R^n$・開区間・球面は、不動点の無い写像を示して偽 |
//! | $f:S^n\to\mathbb R^m$ は連続 の下の $\exists x\in S^n\ f(x)=f(-x)$ | $m\le n$ なら真 |
//! | 連続と $f(0)=1,\ f(1)=-1$ の下の $\exists x\in(0,1)\ f(x)=c$ | $c$ が間にあれば真 |
//! | $\deg(g\circ f)=\deg g\deg f$・$\deg(\operatorname{id})=1$・球面の $f(x)=-x$・円周の $f(z)=z^n,\bar z$ | 写像度 |
//! | $n(\gamma,a)$・$W(\gamma,a)$ | 回転数 $\frac1{2\pi i}\oint_\gamma\frac{dz}{z-a}$ |
//!
//! 定理の仮定（連続・行き先）が一覧に無ければ、真とは言わない

use super::chance::poly::{self, Frac, Key, Poly};
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::Rat;
use crate::parser::{BinOp, Expr};
use crate::views::set_of_sets::{matching, split};
use std::collections::BTreeMap;

fn tight(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

fn truth(v: bool, why: &str) -> Option<String> {
    Some(answer(Answer { kind: format!("{}。{why}", if v { "成り立つ（真）" } else { "成り立たない（偽）" }), latex: String::new() }))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = tight(line);
    Ok(points(&t, sheet, notes).or_else(|| degree(&t, sheet, notes)).or_else(|| winding(&t, sheet, notes)))
}

/// 集合の形
#[derive(Debug, Clone, PartialEq)]
enum Shape {
    /// 閉じた有界の凸集合（区間・球体・立方体）
    Compact,
    /// 閉区間 $[a,b]$
    Closed(f64, f64),
    /// 不動点の無い連続写像（文）がある集合
    Free(String),
    /// $\mathbb R^m$（次元の文）
    Line(String),
    Sphere(String),
}

fn number(t: &str) -> Option<f64> {
    crate::equation::eval_constant_with(t, &Default::default()).ok().map(|v| v.0).filter(|v| v.is_finite())
}

fn shape(t: &str) -> Option<Shape> {
    let t = t.trim();
    let dimension = |t: &str| t.strip_prefix('(').and_then(|n| n.strip_suffix(')')).unwrap_or(t).to_string();
    if t == "ℝ" {
        return Some(Shape::Line("1".into()));
    }
    for (head, kind) in [("ℝ^", 0), ("S^", 1), ("D^", 2), ("[0,1]^", 2)] {
        if let Some(n) = t.strip_prefix(head) {
            let n = dimension(n);
            if !n.chars().all(|c| c.is_ascii_alphanumeric() || "+-".contains(c)) {
                return None;
            }
            return Some(match kind {
                0 => Shape::Line(n),
                1 => Shape::Sphere(n),
                _ => Shape::Compact,
            });
        }
    }
    // 積 [0,1]×[0,1]・ℝ×ℝ
    let parts = split(t, |c| c == '×');
    if parts.len() > 1 {
        let all = parts.iter().map(|p| shape(p)).collect::<Option<Vec<_>>>()?;
        if all.iter().all(|s| matches!(s, Shape::Closed(..) | Shape::Compact)) {
            return Some(Shape::Compact);
        }
        return all.iter().all(|s| *s == Shape::Line("1".into())).then(|| Shape::Line(all.len().to_string()));
    }
    let (open, close) = (t.chars().next()?, t.chars().last()?);
    if !"[(".contains(open) || !")]".contains(close) {
        return None;
    }
    let [a, b] = split(&t[1..t.len() - 1], |c| c == ',')[..] else { return None };
    match (a, b) {
        ("-∞", "∞") => return Some(Shape::Line("1".into())),
        (a, "∞") if number(a).is_some() => return Some(Shape::Free("f(x) = x + 1".into())),
        ("-∞", b) if number(b).is_some() => return Some(Shape::Free("f(x) = x − 1".into())),
        _ => {}
    }
    let letters = |t: &str| t.len() == 1 && t.starts_with(|c: char| c.is_ascii_lowercase());
    if let (Some(x), Some(y)) = (number(a), number(b)) {
        if x >= y {
            return None;
        }
        return Some(match (open, close) {
            ('[', ']') => Shape::Closed(x, y),
            (_, ')') => Shape::Free(format!("f(x) = (x + {y})/2")),
            _ => Shape::Free(format!("f(x) = (x + {x})/2")),
        });
    }
    (letters(a) && letters(b)).then(|| match (open, close) {
        ('[', ']') => Shape::Compact,
        (_, ')') => Shape::Free(format!("f(x) = (x + {b})/2")),
        _ => Shape::Free(format!("f(x) = (x + {a})/2")),
    })
}

/// 宣言した写像: 名前・始域・終域・連続と書いたか
struct Map {
    name: String,
    from: String,
    to: String,
    steady: bool,
}

fn declared(sheet: &Sheet, own: &str) -> Vec<Map> {
    let mut out = Vec::new();
    for l in sheet.lines.iter().map(|l| tight(l)).filter(|l| l != own) {
        let steady = l.ends_with("は連続") || l.ends_with("は連続写像") || l.ends_with("は連続関数");
        let body = l.trim_end_matches("は連続写像").trim_end_matches("は連続関数").trim_end_matches("は連続");
        let Some((name, rest)) = body.split_once(':') else { continue };
        let Some((a, b)) = rest.split_once('→') else { continue };
        if name.len() == 1 && !b.contains('↦') && split(b, |c| c == ',').len() == 1 {
            let all = |t: &str| t.replace("[-∞,∞]", "ℝ").replace("(-∞,∞)", "ℝ");
            out.push(Map { name: name.into(), from: all(a), to: all(b), steady });
        }
    }
    // 「f は連続」だけの行
    for l in sheet.lines.iter().map(|l| tight(l)) {
        if let Some(n) = l.strip_suffix("は連続").filter(|n| n.len() == 1) {
            out.iter_mut().filter(|m| m.name == n).for_each(|m| m.steady = true);
        }
    }
    out
}

/// 量化 1 つ: ∃ か・文字・範囲・残り
fn quantified(t: &str) -> Option<(bool, String, String, &str)> {
    let (exists, r) = match t.strip_prefix("@exists") {
        Some(r) => (true, r),
        None => (false, t.strip_prefix("@forall")?),
    };
    let end = matching(r).filter(|_| r.starts_with('('))?;
    let inner = &r[1..end];
    let (v, d) = match inner.split_once('∈') {
        Some((v, d)) => (v.to_string(), d.to_string()),
        None => match split(inner, |c| c == ',')[..] {
            [v, a, b] => (v.to_string(), format!("[{a},{b}]")),
            // ∃x∈ℝ は ∃x で届く。範囲を書かない x は、写像の始域を動く
            [v] => (v.to_string(), String::new()),
            _ => return None,
        },
    };
    let d = d.strip_prefix('(').and_then(|x| x.strip_suffix(')')).filter(|x| matching(&d) == Some(d.len() - 1) && (x.starts_with(['(', '[']) && matching(x) == Some(x.len() - 1))).map_or(d.clone(), String::from);
    Some((exists, v, d.replace("[-∞,∞]", "ℝ"), r[end + 1..].trim_start_matches(',')))
}

fn points(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let (exists, v, d, rest) = quantified(t)?;
    // ∀f∈C(D,D) ∃x∈D f(x)=x
    if let Some(inner) = d.strip_prefix("C(").and_then(|r| r.strip_suffix(')')).or_else(|| d.strip_prefix("C^(0)(").and_then(|r| r.strip_suffix(')'))) {
        let [a, b] = split(inner, |c| c == ',')[..] else { return None };
        let (own, x, e, body) = quantified(rest)?;
        if exists || v.len() != 1 {
            return None;
        }
        return claim(&Map { name: v, from: a.into(), to: b.into(), steady: true }, own, &x, &e, body, sheet, notes);
    }
    let maps = declared(sheet, t);
    let map = maps.iter().find(|m| rest.contains(&format!("{}(", m.name)))?;
    // 式で決めた写像は、今までの道で
    if sheet.lines.iter().any(|l| crate::parser::definition_head(l).is_some_and(|h| h.0 == map.name)) {
        return None;
    }
    crate::derivatives::use_name(&map.name);
    claim(map, exists, &v, &d, rest, sheet, notes).or_else(|| {
        // 行き先・連続の条件を見ない「偽」を出さない
        let own = !matches!(shape(&map.to), Some(Shape::Line(_)) | None) || rest.starts_with(&format!("{}({v})=", map.name)) || rest.ends_with(&format!("={}({v})", map.name));
        own.then(|| answer(Answer { kind: "真か偽か、この方法では決められません（写像の始域・終域と連続の条件だけからは、分かりません）".into(), latex: String::new() }))
    })
}

fn claim(f: &Map, exists: bool, v: &str, d: &str, body: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let d = if d.is_empty() { f.from.as_str() } else { d };
    let (l, r) = body.split_once('=').filter(|(_, r)| !r.contains(['=', '⇒', '∧', '∨']))?;
    let call = format!("{}({v})", f.name);
    let (l, r) = if r == call { (r, l) } else { (l, r) };
    // f(c)−c=0 は f(c)=c
    let solved = if l == call { None } else { Some(alone(l, r, &call, v)?) };
    let r = solved.as_deref().unwrap_or(r);
    let (from, to) = (shape(&f.from)?, shape(&f.to)?);
    // 不動点
    if r == v {
        if d != f.from {
            return None;
        }
        if !exists {
            // 1 点だけの集合でなければ、恒等写像でない写像がある
            return truth(false, "反例: 恒等写像でない写像（1 点への定値写像など）では、動く点があります");
        }
        if f.from != f.to {
            return None;
        }
        return match &from {
            Shape::Compact | Shape::Closed(..) if f.steady => {
                notes.push("ブラウワーの不動点定理: 閉じた有界の凸集合から自分への連続写像には、不動点があります".into());
                truth(true, "連続写像の不動点定理から")
            }
            Shape::Compact | Shape::Closed(..) => truth(false, "連続と決めていないので、反例があります（不動点の所だけ値を変えた、連続でない写像）"),
            Shape::Free(g) => truth(false, &format!("反例: {g} には、この範囲に不動点がありません（端の点が入っていないか、有界でない集合です）")),
            Shape::Line(_) => truth(false, "反例: f(x) = x + 1（平行移動）には不動点がありません"),
            Shape::Sphere(_) => truth(false, "反例: 対蹠点への写像 f(x) = −x には不動点がありません"),
        };
    }
    // f(x)=f(−x)
    if r == format!("{}(-{v})", f.name) && exists && d == f.from {
        let (Shape::Sphere(n), Shape::Line(m)) = (&from, &to) else { return None };
        if !f.steady {
            return None;
        }
        let gap = |t: &str| -> Option<Poly> { poly::read(&crate::parser::parse(t).ok()?, &|n| Some(Frac::of(Poly::var(n)))).map(|f| f.0) };
        let gap = gap(n)?.sub(&gap(m)?);
        let c = if gap.is_zero() { Rat::ZERO } else { gap.letters().is_empty().then(|| gap.eval(&|_| None)).flatten()? };
        if c >= Rat::ZERO {
            notes.push("ボルスク–ウラムの定理: 連続写像 Sⁿ → ℝⁿ には、同じ値になる対蹠点の組があります".into());
            return truth(true, "行き先の次元が球面の次元以下なので、対蹠点の組があります");
        }
        return truth(false, "反例: 球面を、そのまま ℝ の空間に入れる写像（x を x に移す）では、f(x) = −f(−x) ≠ f(−x)");
    }
    if let (true, Shape::Closed(a, b)) = (exists && f.from == f.to && d == f.from, &from) {
        if let Some(out) = crossing(f, v, r, *a, *b, notes) {
            return Some(out);
        }
    }
    // 中間値の定理
    if !exists || !f.steady {
        return None;
    }
    let c = number(r)?;
    let [a, b] = split(d.get(1..d.len().checked_sub(1)?)?, |c| c == ',')[..] else { return None };
    (d.starts_with(['(', '[']) && d.ends_with([')', ']'])).then_some(())?;
    let (x, y) = (number(a)?, number(b)?);
    let inside = match &from {
        Shape::Line(n) => n == "1",
        Shape::Closed(p, q) => *p <= x && y <= *q,
        _ => false,
    };
    let given = |x: f64| {
        sheet.lines.iter().map(|l| tight(l)).find_map(|l| {
            let (h, v) = l.split_once('=')?;
            let at = h.strip_prefix(&format!("{}(", f.name))?.strip_suffix(')')?;
            (number(at)? == x).then(|| number(v)).flatten()
        })
    };
    let (p, q) = (given(x)?, given(y)?);
    if !inside {
        return None;
    }
    if (p - c) * (q - c) < 0.0 || d.starts_with('[') && p == c || d.ends_with(']') && q == c {
        notes.push("中間値の定理: 連続関数は、区間の両端の値の間の値をすべて取ります".into());
        return truth(true, "両端の値の間の値なので、取る点があります");
    }
    Some(answer(Answer { kind: "真か偽か、この条件だけでは決められません（両端の値の間にない値です）".into(), latex: String::new() }))
}

/// $f(v)$ の 1 次の等式を $f(v)=\cdots$ に解いた、右辺の文（右辺は $v$ の多項式）
fn alone(l: &str, r: &str, call: &str, v: &str) -> Option<String> {
    let text = format!("({l})-({r})").replace(call, "{fv}");
    let f = poly::read(&crate::parser::parse(&text).ok()?, &|n| (n == "fv" || n == v).then(|| Frac::of(Poly::var(n))))?;
    let d = f.1.letters().is_empty().then(|| f.1.eval(&|_| None)).flatten()?;
    let mut by = Rat::ZERO;
    let mut rest: Vec<(u32, Rat)> = Vec::new();
    for (k, c) in &f.0 .0 {
        let c = c.clone() / d.clone();
        match (k.get("fv").copied().unwrap_or(0), k.get(v).copied().unwrap_or(0)) {
            (1, 0) => by = c,
            (0, e) => rest.push((e, c)),
            _ => return None,
        }
    }
    if by == Rat::ZERO {
        return None;
    }
    let q = |c: &Rat| format!("(({})/({}))", c.numerator(), c.denominator());
    match rest.as_slice() {
        [] => Some("0".into()),
        [(1, c)] if *c == -by.clone() => Some(v.to_string()),
        all => Some(all.iter().map(|(e, c)| format!("{}*{v}^({e})", q(&(-(c.clone()) / by.clone())))).collect::<Vec<_>>().join("+")),
    }
}

/// 閉区間 $[a,b]$ から自分への連続写像と、決まった関数のグラフが交わるか: $\exists x\in[a,b]\ f(x)=h(x)$。
/// $f$ の値は $[a,b]$ にあるので、$h(a)\le a,\ h(b)\ge b$ か、その逆なら、差の符号が変わる。$h$ が取らない値 $c\in[a,b]$ があれば、定値写像 $c$ が反例
fn crossing(f: &Map, v: &str, r: &str, a: f64, b: f64, notes: &mut Vec<String>) -> Option<String> {
    let e = crate::parser::parse(r).ok()?;
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    if names.iter().any(|n| n != v) {
        return None;
    }
    let h = |x: f64| -> Option<f64> {
        let params = crate::eval::Params::from([(v.to_string(), num_complex::Complex64::new(x, 0.0))]);
        crate::equation::eval_constant_with(r, &params).ok().map(|v| v.0).filter(|v| v.is_finite())
    };
    // 折れ目や値の無い所のある式は読まない（多項式だけ）
    poly::read(&e, &|n| Some(Frac::of(Poly::var(n)))).filter(|f| f.1.letters().is_empty())?;
    let (p, q) = (h(a)?, h(b)?);
    if f.steady && (p <= a && q >= b || p >= b && q <= a) {
        notes.push("f(x) とその式の差は、区間の両端で符号が逆（か 0）なので、中間値の定理から 0 になる点があります".into());
        return truth(true, "中間値の定理から");
    }
    const STEPS: usize = 256;
    let all = (0..=STEPS).map(|k| h(a + (b - a) * k as f64 / STEPS as f64)).collect::<Option<Vec<f64>>>()?;
    let wide = all.windows(2).map(|w| (w[0] - w[1]).abs()).fold(1e-6, f64::max);
    let (low, high) = all.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |s, v| (s.0.min(*v), s.1.max(*v)));
    let c = [a, b, (a + b) / 2.0].into_iter().find(|c| *c > high + 2.0 * wide || *c < low - 2.0 * wide)?;
    truth(false, &format!("反例: 定値写像 f(x) = {c}（右辺は、この範囲で {c} になりません）"))
}

// ---------------------------------------------------------------------------
// 写像度
// ---------------------------------------------------------------------------

/// $(-1)^n$ の文字
const SIGN: &str = "#sign";

/// $(-1)^{n+1}$・$n$ の入った式。$(-1)^n$ は、2 乗が 1 の文字
fn signed(e: &Expr, leaf: &dyn Fn(&Expr) -> Option<Option<Poly>>) -> Option<Poly> {
    if let Some(v) = leaf(e) {
        return v;
    }
    let go = |e: &Expr| signed(e, leaf);
    Some(match e {
        Expr::Num(v) => Poly::num(crate::exact::num::rat_of_literal(*v)?),
        Expr::Var(n) => Poly::var(n),
        Expr::Neg(a) => go(a)?.scale(&-Rat::ONE),
        Expr::Bin(BinOp::Add, a, b) => go(a)?.add(&go(b)?),
        Expr::Bin(BinOp::Sub, a, b) => go(a)?.sub(&go(b)?),
        Expr::Bin(BinOp::Mul, a, b) => squared(&go(a)?.mul(&go(b)?)?),
        Expr::Bin(BinOp::Pow, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            if a == Poly::num(-Rat::ONE) {
                // 指数の、文字の係数と定数
                let mut out = Poly::num(Rat::ONE);
                for (k, c) in &b.0 {
                    let c = i64::try_from(crate::exact::num::as_int(c)?).ok()?;
                    let one = match k.iter().collect::<Vec<_>>()[..] {
                        [] => Poly::num(Rat::from(if c % 2 == 0 { 1 } else { -1 })),
                        [(n, 1)] => if c % 2 == 0 { Poly::num(Rat::ONE) } else { Poly::var(&format!("{SIGN}{n}")) },
                        _ => return None,
                    };
                    out = squared(&out.mul(&one)?);
                }
                return Some(out);
            }
            let k = if b.is_zero() { 0 } else { b.letters().is_empty().then(|| b.eval(&|_| None)).flatten().and_then(|c| crate::exact::num::as_int(&c)).and_then(|c| u32::try_from(c).ok()).filter(|c| *c <= 12)? };
            (0..k).try_fold(Poly::num(Rat::ONE), |s, _| s.mul(&a))?
        }
        _ => return None,
    })
}

fn squared(p: &Poly) -> Poly {
    let mut out = Poly::num(Rat::ZERO);
    for (k, c) in &p.0 {
        let k: Key = k.iter().map(|(n, e)| (n.clone(), if n.starts_with(SIGN) { e % 2 } else { *e })).filter(|(_, e)| *e > 0).collect();
        out = out.add(&Poly(BTreeMap::from([(k, c.clone())])));
    }
    out
}

/// 円周の写像 $f(z)=z^n,\ \bar z^n$ の度
fn circle(e: &Expr, z: &str) -> Option<Poly> {
    Some(match e {
        Expr::Var(n) if n == z => Poly::num(Rat::ONE),
        Expr::Call(crate::functions::Func::Conj, a) => circle(&a[0], z)?.scale(&-Rat::ONE),
        Expr::Neg(a) => circle(a, z)?,
        Expr::Num(v) if v.abs() == 1.0 => Poly::num(Rat::ZERO),
        Expr::Bin(BinOp::Mul, a, b) => circle(a, z)?.add(&circle(b, z)?),
        Expr::Bin(BinOp::Div, a, b) => circle(a, z)?.sub(&circle(b, z)?),
        Expr::Bin(BinOp::Pow, a, b) => circle(a, z)?.mul(&signed(b, &|_| None)?)?,
        _ => return None,
    })
}

/// 名前 `f` の写像度と、読み方
fn own_degree(f: &str, sheet: &Sheet) -> Option<(Poly, String)> {
    // 球面から自分への写像と書いてあるか
    let sphere = sheet.lines.iter().find_map(|l| {
        let l = tight(l);
        if let Some(r) = l.strip_prefix(&format!("{f}:")) {
            let (a, b) = r.split_once('→')?;
            let b = b.split(',').next()?;
            return (a == b).then(|| a.strip_prefix("S^").map(|n| n.trim_matches(['(', ')']).to_string())).flatten();
        }
        // @arrow f=⦃(x,y)∣((x,y)∈S^(n)×S^(n))∧(y=-x)⦄
        if let Some(r) = l.strip_prefix(&format!("@quotmap({f};")) {
            let (a, r) = r.split_once(';')?;
            return r.starts_with(&format!("{a};")).then(|| a.strip_prefix("S^").map(|n| n.trim_matches(['(', ')']).to_string())).flatten();
        }
        let r = l.strip_prefix(&format!("@arrow{f}=⦃(x,y)∣((x,y)∈"))?;
        let (place, _) = r.split_once(")∧(")?;
        let (a, b) = place.split_once('×')?;
        (a == b).then(|| a.strip_prefix("S^").map(|n| n.trim_matches(['(', ')']).to_string())).flatten()
    });
    let rule = sheet.lines.iter().find_map(|l| {
        let t = tight(l);
        if let Some(r) = t.strip_prefix(&format!("@arrow{f}=⦃")) {
            let body = r.split_once(")∧(y=")?.1.strip_suffix(")⦄")?;
            return Some(("x".to_string(), body.to_string()));
        }
        // @quotmap(f;S^(1);S^(1);z;z^(n))
        if let Some(r) = l.trim().strip_prefix(&format!("@quotmap({f};")).and_then(|r| r.strip_suffix(')')) {
            let [_, _, v, body] = split(r, |c| c == ';')[..] else { return None };
            return Some((v.trim().to_string(), body.trim().to_string()));
        }
        let (h, args) = crate::parser::definition_head(l)?;
        (h == f && args.len() == 1).then(|| (args[0].clone(), l.split_once('=').map(|p| p.1.trim().to_string()).unwrap_or_default()))
    })?;
    let (v, body) = rule;
    if let Some(n) = &sphere {
        let b = tight(&body);
        let dim = crate::parser::parse(n).ok()?;
        let one = |c: i64| Poly::num(Rat::from(c));
        if b == v {
            return Some((one(1), format!("恒等写像 S^{n} → S^{n}")));
        }
        if b == format!("-{v}") {
            let e = Expr::Bin(BinOp::Pow, Box::new(Expr::Neg(Box::new(Expr::Num(1.0)))), Box::new(Expr::Bin(BinOp::Add, Box::new(dim), Box::new(Expr::Num(1.0)))));
            return Some((signed(&e, &|_| None)?, format!("対蹠点への写像 S^{n} → S^{n} は、{n}+1 個の座標の符号を変えるので、度は (−1)^({n}+1)")));
        }
        if n != "1" {
            return None;
        }
    }
    // z の累乗の写像
    if sphere.is_some() || v == "z" {
        let p = circle(&crate::parser::parse(&body).ok()?, &v)?;
        return Some((p, "円周から円周への写像の度（偏角が何回まわるか）".into()));
    }
    None
}

fn degree(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let text = t.replace("{deg}", "@deg");
    if !text.contains("@deg") || text.contains(['⇒', '⇔', '<', '>', '∈', '[']) {
        return None;
    }
    let sides = split(&text, |c| c == '=');
    let [_, _] = sides[..] else { return None };
    // @deg(X)・@deg f を置いた名前に
    let mut atoms: Vec<Poly> = Vec::new();
    let mut general = false;
    let mut concrete = false;
    let mut place = |t: &str| -> Option<Expr> {
        let (mut out, mut rest) = (String::new(), t);
        while let Some(k) = rest.find("@deg") {
            out += &rest[..k];
            let r = &rest[k + 4..];
            let (inner, left) = if r.starts_with('(') {
                let e = matching(r)?;
                (r[1..e].to_string(), &r[e + 1..])
            } else {
                (r.get(..1)?.to_string(), r.get(1..)?)
            };
            let mut all = Poly::num(Rat::ONE);
            for f in inner.split('∘') {
                let p = if f == "{id}" || f == "id" || f.starts_with("{id}_") || f == "1_X" {
                    general = true;
                    Poly::num(Rat::ONE)
                } else if let Some(n) = f.strip_prefix("-{id}_(S^").and_then(|r| r.strip_suffix(')')) {
                    general = true;
                    signed(&crate::parser::parse(&format!("(-1)^(({n})+1)")).ok()?, &|_| None)?
                } else if f.len() == 1 && f.starts_with(|c: char| c.is_ascii_alphabetic()) {
                    let known = sheet.lines.iter().any(|l| tight(l) != t && (crate::parser::definition_head(l).is_some_and(|h| h.0 == f) || [format!("@arrow{f}="), format!("@quotmap({f};"), format!("{f}:")].iter().any(|h| tight(l).starts_with(h.as_str()))));
                    match own_degree(f, sheet) {
                        Some((p, why)) => {
                            concrete = true;
                            crate::derivatives::use_name(f);
                            notes.push(why);
                            p
                        }
                        None if known => return None,
                        None => {
                            general = true;
                            Poly::var(&format!("#deg{f}"))
                        }
                    }
                } else {
                    return None;
                };
                all = squared(&all.mul(&p)?);
            }
            // 和・積の次数 deg(fg) は多項式のもの
            out += &format!("({{dg{}}})", atoms.len());
            atoms.push(all);
            rest = left;
        }
        crate::parser::parse(&(out + rest)).ok()
    };
    let exprs = sides.iter().map(|s| place(s)).collect::<Option<Vec<_>>>()?;
    // 式で決めた多項式の次数の行は、今までの道で（数だけの比べ）
    let leaf = |e: &Expr| -> Option<Option<Poly>> {
        let Expr::Var(n) = e else { return None };
        if let Some(k) = n.strip_prefix("dg").and_then(|k| k.parse::<usize>().ok()) {
            return Some(atoms.get(k).cloned());
        }
        sheet.params.contains_key(n).then_some(None)
    };
    let v = exprs.iter().map(|e| signed(e, &leaf)).collect::<Option<Vec<_>>>()?;
    // deg f=2 だけの行（f を決めていない）は、条件
    if !concrete && !text.contains('∘') && !text.contains("{id}") {
        return None;
    }
    let _ = general;
    let gap = squared(&v[0].sub(&v[1]));
    truth(gap.is_zero(), if gap.is_zero() { "写像度は、合成すると掛かります" } else { "写像度を比べると、両辺は一般には違います" })
}

// ---------------------------------------------------------------------------
// 回転数
// ---------------------------------------------------------------------------

/// 回転数の書き方
const WINDING: [&str; 6] = ["n(", "W(", "w(", "I(", "{ind}(", "{wind}("];

/// $n(\gamma,a)$・$W(\gamma,a)$・$\operatorname{ind}$ を、曲線の積分の文に
fn winding(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let mut text = t.to_string();
    let mut hit = false;
    // 定義の積分のまま書いた行
    for c in ["{gamma}", "C", "{Gamma}"] {
        let head = format!("((1)/(2pii))@intset({c};{{d_z}})(((1)/(");
        let Some(k) = text.find(&head) else { continue };
        let open = k + head.len() - 3;
        let open = text[..open + 1].rfind("(((1)")?;
        let end = open + matching(&text[open..])?;
        let inner = text[open + 1..end].strip_prefix("((1)/(")?.strip_suffix("))")?.to_string();
        let p = if inner == "z" { "0" } else { inner.strip_prefix("z-")? };
        // z−a−b は、中心 a のまわりではない
        if p.contains(['+', '-', ')', '(', 'z']) {
            continue;
        }
        let curve = curve(c, sheet)?;
        let Some(now) = steady(&curve, p, sheet) else { continue };
        period_note(&curve, notes);
        crate::derivatives::use_name(c.trim_matches(['{', '}']));
        text.replace_range(k..=end, &now);
        hit = true;
    }
    for head in WINDING {
        while let Some(k) = text.find(head) {
            if text[..k].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '{') {
                return None;
            }
            let open = k + head.len() - 1;
            let end = open + matching(&text[open..])?;
            let [c, a] = split(&text[open + 1..end], |c| c == ',' || c == ';')[..] else { return None };
            let name = c.trim_matches(['{', '}']).to_string();
            if !matches!(name.as_str(), "gamma" | "C" | "c" | "Gamma") {
                return None;
            }
            let curve = curve(c, sheet)?;
            crate::derivatives::use_name(&name);
            let steady = steady(&curve, a, sheet).inspect(|_| period_note(&curve, notes));
            text.replace_range(k..=end, &steady.unwrap_or_else(|| format!("(((1)/(2 pi i)) @intset({c}; {{d_z}})(((1)/(z-({a})))) )")));
            hit = true;
        }
    }
    hit.then(|| {
        notes.push("回転数は、(1/2πi)∮ dz/(z − a) です".into());
        text
    })
}

/// 文字の入った円 $\gamma=p+ce^{imt}$ の、中心 $p$ のまわりの回転数 $\frac{m(b-a)}{2\pi}$ の文。
/// $\frac{\gamma'}{\gamma-p}$ が $t$ に依らない数のときだけ（数だけの曲線は、今までの周回積分で）
fn steady(c: &Curve, p: &str, sheet: &Sheet) -> Option<String> {
    use crate::exact::term::{mul, pow, sub, Term};
    use crate::exact::{diff, latex, vanish};
    let [body] = c.parts.as_slice() else { return None };
    let (body, p) = (crate::parser::parse(body).ok()?, crate::parser::parse(p).ok()?);
    let mut names = Vec::new();
    body.collect_vars(&mut names);
    names.iter().any(|n| *n != c.by && !["i", "e", "pi"].contains(&n.as_str()) && !sheet.params.contains_key(n)).then_some(())?;
    p.collect_vars(&mut names);
    let term = |e: &Expr| vanish::expr_with(e, &Default::default(), &names).ok().map(|t| t.0);
    let away = sub(term(&body)?, term(&p)?);
    let speed = diff::diff(&away, &c.by).ok()?;
    let start = |t: &Term| diff::subst(t, &c.by, &Term::int(0));
    let (from, rate) = (start(&away), start(&speed));
    let rest = sub(mul(vec![speed, from.clone()]), mul(vec![rate.clone(), away]));
    let zero = rest.is_zero() || matches!(vanish::decide(&crate::exact::commands::expand(&rest), &Default::default(), &[], sheet.params), vanish::Zero::Always(_));
    (zero && !from.is_zero()).then(|| {
        let turn = mul(vec![rate, pow(from, Term::int(-1))]);
        format!("((({})*(({})-({})))/(2 pi i))", latex::to_engine(&turn), c.range.1, c.range.0)
    })
}

/// 曲線の行: 動く文字・式（平面の組は 2 つ）・範囲。範囲を書かなければ、1 周分
struct Curve {
    by: String,
    parts: Vec<String>,
    range: (String, String),
    /// 範囲を補ったか
    guessed: bool,
}

fn curve(c: &str, sheet: &Sheet) -> Option<Curve> {
    let (t, body, range) = sheet.lines.iter().find_map(|l| {
        let (h, r) = l.split_once('=')?;
        let h = tight(h);
        let v = h.strip_prefix(c)?.strip_prefix('(')?.strip_suffix(')')?.to_string();
        let r = r.trim();
        // @cases(式,0<=t<=2 pi)
        if let Some(inner) = r.strip_prefix("@cases(").and_then(|r| r.strip_suffix(')')) {
            let [e, cond] = split(inner, |c| c == ',')[..] else { return None };
            let ends: Vec<String> = tight(cond).split("<=").map(String::from).collect();
            let [a, m, b] = ends.as_slice() else { return None };
            return (*m == v).then(|| (v.clone(), e.to_string(), Some((a.clone(), b.clone()))));
        }
        Some((v, r.to_string(), None))
    })?;
    let parts = match body.strip_prefix('(').and_then(|b| b.strip_suffix(')')).map(|b| split(b, |c| c == ',')) {
        Some(v) if v.len() == 2 => v.iter().map(|p| p.to_string()).collect(),
        _ => vec![body.clone()],
    };
    // 「0≤t≤1」だけの行が別にあれば、今までの道で
    if range.is_none() && sheet.lines.iter().any(|l| { let l = tight(l); l.contains(&format!("<={t}<=")) && !l.contains('=') || l.ends_with(&format!("<={t}<=1")) || l.contains(&format!("<={t}<=2pi")) }) {
        return None;
    }
    let guessed = range.is_none();
    let (a, b) = range.or_else(|| {
        let s = tight(&body);
        // 範囲を書かないとき: e^{2πi…t} は 0 から 1、e^{it}・cos t は 0 から 2π
        (s.contains("^(2pii") || s.contains(&format!("2pi{t}"))).then(|| ("0".to_string(), "1".to_string())).or_else(|| (s.contains("e^(") || s.contains("cos")).then(|| ("0".to_string(), "2 pi".to_string())))
    })?;
    Some(Curve { by: t, parts, range: (a, b), guessed })
}

fn period_note(c: &Curve, notes: &mut Vec<String>) {
    if c.guessed {
        notes.push(format!("曲線の範囲が書いていないので、1 周分の {} ≤ {} ≤ {} としました", c.range.0, crate::expand::screen_name(&c.by), c.range.1.replace("pi", "π").replace(' ', "")));
    }
}

/// 範囲を書いていない曲線の行 $\gamma(t)=e^{2\pi it}$・$\gamma(t)=(\cos t,\sin t)$ に、1 周分の範囲を書き足した一覧。
/// $2e^{it}$ のように、今までの道が $0\le t\le2\pi$ と読む行は、そのまま
pub(crate) fn ranged(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<Vec<String>> {
    let t = tight(t);
    let name = ["{gamma}", "C", "{Gamma}"].into_iter().find(|n| t.contains(&format!("@intset({n};")) || t.contains(&format!("(x,y)∈{n};")) || WINDING.iter().any(|h| t.contains(&format!("{h}{n},"))) || t.contains(&format!("@ind({n};")))?;
    let c = curve(name, sheet).filter(|c| c.guessed && (c.parts.len() == 2 || tight(&c.parts[0]).contains("^(2pii") || tight(&c.parts[0]).contains("^(-2pii")))?;
    // 微分形式の積分は、今までの道が同じ範囲を補う
    if t.contains("{form}") && c.range.1.contains("2 pi") {
        return None;
    }
    period_note(&c, notes);
    let body = if c.parts.len() == 2 { format!("({},{})", c.parts[0], c.parts[1]) } else { c.parts[0].clone() };
    let now = format!("@cases({body},{}<={}<={})", c.range.0, c.by, c.range.1);
    Some(sheet.lines.iter().map(|l| match l.split_once('=') {
        Some((h, _)) if tight(h) == format!("{name}({})", c.by) => format!("{h}= {now}"),
        _ => l.clone(),
    }).collect())
}
