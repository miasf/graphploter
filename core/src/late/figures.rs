//! 図になる行の、真偽の注（図は変えない）。ほかの段が、もう真偽の注を付けた行には何も足さない。
//!
//! | 行 | 注 |
//! |---|---|
//! | $\int_0^xf(t)g(x-t)\,dt=e^x-x-1$・$\frac1\pi\int_0^\pi\cos(x\sin t)\,dt=J_0(x)$（値が近似の積分のある恒等式） | 両辺の決まるどの x でも成り立つ（真。恒等式） |
//! | $\sin^2x+\cos^2x=1$・$\sin^2x+\cos^2x=2$ | 何も足さない（描く道が「恒等式: 定義される所の全体」・「どの点でも、左辺 − 右辺 = −1」と書く） |
//! | $x^3+1=(x+1)(x^2+x+1)$（展開の形）・$\operatorname{erf}x=\frac1{\sqrt\pi}\int_0^xe^{-t^2}dt$（両辺に同じ文字のある、積分・特殊関数の等式） | 恒等式としては偽（外れる点） |
//! | $x^2=x+1$・$x^2+y^2=1$ | 何も書かない（文字を求める方程式・曲線の式） |
//! | 前の行で決めた $I=\int_0^1x\,dx$ の下の $I=\frac12$ | 前の行の I と同じ値: 成り立つ（真） |

use super::{any, free, sides, value_at};
use crate::critical::num_text;
use crate::diff::sub;
use crate::equation::Plot;
use crate::eval::Params;
use crate::exact::vanish::{self, Zero};
use crate::expand::Def;
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

pub(super) fn note(source: &str, plot: &Plot, kind: &str, already: &[String], params: &Params) -> Option<String> {
    // もう真偽を書いた行
    let told = |t: &str| ["（真", "（偽", "は偽", "解です", "解ではありません"].iter().any(|w| t.contains(w));
    if told(kind) || already.iter().any(|n| told(n)) {
        return None;
    }
    if kind.contains("の定義") {
        return super::fields::fundamental(source, params);
    }
    if kind == "パラメータ" {
        return again(source, params).or_else(|| super::fields::fundamental(source, params));
    }
    if kind.starts_with("常微分方程式の解曲線") {
        return equation_of(source, params).or_else(|| solved_by(source, params));
    }
    if kind.starts_with("左辺: 値") {
        return super::fields::chance(source, params);
    }
    if kind.starts_with("陰関数") || kind.starts_with("連立方程式の曲線") || matches!(plot, Plot::Implicit { from: None, .. }) {
        return mean(source, params).or_else(|| identity(source, params));
    }
    None
}

/// 名前を決める 2 つ目の行 $I=\frac12$ と、前の行 $I=\int_0^1x\,dx$ の値
fn again(source: &str, params: &Params) -> Option<String> {
    let (name, right) = source.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let name = name.trim();
    let first = super::above().into_iter().find(|l| l.split_once('=').is_some_and(|(n, _)| n.trim() == name))?;
    let before = first.split_once('=')?.1;
    let names = crate::expand::names();
    let read = |t: &str| crate::parser::parse_with(t.trim(), &names).ok();
    let (a, b) = (read(before)?, read(right)?);
    if !free(&a, params).is_empty() || !free(&b, params).is_empty() || any(&a, &|e| matches!(e, Expr::Var(n) if n == name)) {
        return None;
    }
    let shown = crate::expand::screen_name(name.trim_matches(['{', '}']));
    let value = |e: &Expr| crate::expand::expand(e, params).ok().and_then(|e| value_at(&e, &[], params));
    match crate::belongs::equal(&a, &b, params) {
        Some(true) => Some(format!("前の行の {shown} と同じ値: 成り立つ（真）")),
        Some(false) => Some(format!("前の行の {shown} は {} なので、成り立たない（偽）", num_text(value(&a)?))),
        None => {
            let (p, q) = (value(&a)?, value(&b)?);
            Some(if (p - q).abs() > 1e-4 * (1.0 + p.abs()) { format!("前の行の {shown} は {} なので、成り立たない（偽）", num_text(p)) } else { format!("前の行の {shown} と数値では同じです（等しいかは確かめていません）") })
        }
    }
}

/// 前の行で決めた平均 $\bar x=\frac14\sum X_i$ の下の $\bar x=2$。図は、今までどおり共役の線
fn mean(source: &str, params: &Params) -> Option<String> {
    let (head, right) = source.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let head = head.trim();
    let letter = head.strip_prefix("conj(")?.strip_suffix(')')?.to_string();
    let first = super::above().into_iter().find(|l| l.split_once('=').is_some_and(|(n, _)| n.trim() == head))?;
    let names = crate::expand::names();
    let read = |t: &str| crate::parser::parse_with(t.trim(), &names).ok();
    let (a, b) = (read(first.split_once('=')?.1)?, read(right)?);
    if a.uses_var(&letter) || b.uses_var(&letter) {
        return None;
    }
    let value = |e: &Expr| crate::expand::expand(e, params).ok().and_then(|e| value_at(&e, &[], params));
    let (p, q) = (value(&a)?, value(&b)?);
    let told = format!("{letter}̄ を、前の行で決めた数の名前（平均など）と読むと、値は {}", num_text(p));
    if crate::belongs::equal(&a, &b, params) == Some(true) || (p - q).abs() == 0.0 {
        return Some(format!("{told} で、成り立つ（真）。図は、複素共役 {letter}̄ の式の線"));
    }
    Some(if (p - q).abs() > 1e-9 * (1.0 + p.abs()) { format!("{told} なので、成り立たない（偽）。図は、複素共役 {letter}̄ の式の線") } else { format!("{told} で、数値では同じです（等しいかは確かめていません）。図は、複素共役 {letter}̄ の式の線") })
}

/// 1 階の微分方程式と初期値で決まる $f$ の下の、もう 1 つの微分方程式 $f''=-f$
fn equation_of(source: &str, params: &Params) -> Option<String> {
    let names = crate::expand::names();
    let (l, r) = source.split_once('=').filter(|(_, r)| !r.contains('='))?;
    // f''(x) の形だけ（f は英字 1 つ）
    let letter = source.char_indices().find(|(k, c)| c.is_ascii_alphabetic() && source[k + 1..].starts_with('\''))?.1.to_string();
    let bare = |t: &str| t.replace(&format!("{letter}''(x)"), "⟪2⟫").replace(&format!("{letter}'(x)"), "⟪1⟫").replace(&format!("{letter}(x)"), "⟪0⟫").replace(&format!("{letter}''"), "⟪2⟫").replace(&format!("{letter}'"), "⟪1⟫");
    let lines = super::above();
    let others: Vec<&String> = lines.iter().collect();
    // 上の行の f'(x)=R(x,f)
    let rule = others.iter().find_map(|t| {
        let (h, r) = t.split_once('=')?;
        (bare(h).trim() == "⟪1⟫").then(|| bare(r)).filter(|r| !r.contains("⟪1⟫") && !r.contains("⟪2⟫"))
    })?;
    let start = others.iter().find_map(|t| {
        let (h, v) = t.split_once('=')?;
        let at = h.trim().strip_prefix(&format!("{letter}("))?.strip_suffix(')')?;
        Some((at.trim().parse::<f64>().ok()?, crate::parser::parse_with(v.trim(), &names).ok()?))
    })?;
    let y = "ϕ";
    let read = |t: &str| {
        // 中だけで使う名前で読む
        let t = t.replace("⟪0⟫", "({quantity})").replace("⟪1⟫", "({slope})").replace("⟪2⟫", "({bend})");
        crate::parser::parse_with(t.trim(), &names).ok()
    };
    let rename = |e: Expr| e.substitute(&|v: &str| (v == "quantity" || v == letter).then(|| Expr::Var(y.into())));
    let g = rename(read(&rule)?);
    let gx = crate::diff::diff(&g, "x").ok()?;
    let gy = crate::diff::diff(&g, y).ok()?;
    let second = crate::diff::add(gx, crate::diff::mul(gy, g.clone()));
    let claim = rename(sub(read(&bare(l))?, read(&bare(r))?)).substitute(&|v: &str| match v {
        "slope" => Some(g.clone()),
        "bend" => Some(second.clone()),
        _ => None,
    });
    let own = [y.to_string()];
    let (t, a) = vanish::expr_with(&claim, params, &own).ok()?;
    if vanish::decide(&t, &a, &[], params) == Zero::Always(false) {
        return Some(format!("上の行の微分方程式と初期値で決まる {letter} は、この方程式の解です"));
    }
    let v = value_at(&claim, &[("x", start.0), (y, value_at(&start.1, &[], params)?)], params).filter(|v| v.abs() > 1e-9)?;
    Some(format!("上の行の微分方程式と初期値で決まる {letter} は、この方程式の解ではありません。x = {} で 左 − 右 = {}", num_text(start.0), num_text(v)))
}

/// 上の行で決めた $x(t)=e^{-t}\cos2t$ の下の $x''+2x'+5x=0$（$y(x)$ の行は、前からある段が言う）
fn solved_by(source: &str, params: &Params) -> Option<String> {
    let (l, r) = source.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let letter = source.char_indices().find(|(k, c)| c.is_ascii_alphabetic() && source[k + 1..].starts_with('\''))?.1.to_string();
    let lines = super::above();
    let (t, body) = lines.iter().find_map(|l| {
        let (h, b) = l.split_once('=')?;
        let t = h.trim().strip_prefix(&format!("{letter}("))?.strip_suffix(')')?;
        (t.len() == 1 && t.chars().all(|c| c.is_ascii_alphabetic())).then(|| (t.to_string(), b.to_string()))
    })?;
    let names = crate::expand::names();
    let body = crate::expand::expand(&crate::parser::parse_with(body.trim(), &names).ok()?, params).ok()?;
    let slopes = [body.clone(), crate::diff::diff(&body, &t).ok()?, crate::diff::diff_n(&body, &t, 2).ok()?];
    // 文字を、中だけで使う名前に
    let read = |side: &str| {
        let mut text = side.to_string();
        for (k, name) in [(2, "bend"), (1, "slope")] {
            let mark = format!("{letter}{}", "'".repeat(k));
            text = text.replace(&format!("{mark}({t})"), &format!("({{{name}}})")).replace(&mark, &format!("({{{name}}})"));
        }
        if text.contains('\'') {
            return None;
        }
        crate::parser::parse_with(text.trim(), &[]).ok()
    };
    let gap = sub(read(l)?, read(r)?).substitute(&|v: &str| match v {
        "bend" => Some(slopes[2].clone()),
        "slope" => Some(slopes[1].clone()),
        v if v == letter => Some(slopes[0].clone()),
        _ => None,
    });
    let (term, a) = vanish::expr_with(&gap, params, std::slice::from_ref(&t)).ok()?;
    match vanish::decide(&term, &a, &[], params) {
        Zero::Always(_) => Some(format!("上の行の {letter}({t}) は、この方程式の解です")),
        Zero::Never(at, v) => Some(format!("上の行の {letter}({t}) は、この方程式の解ではありません。{} で 左 − 右 = {}", vanish::point_text(&at), num_text(v))),
        _ => None,
    }
}

/// 掛け算か、1 次でない累乗の括弧があるか
fn product(e: &Expr) -> bool {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            let sum = |e: &Expr| matches!(e, Expr::Bin(BinOp::Add | BinOp::Sub, ..)) || matches!(e, Expr::Bin(BinOp::Pow, b, _) if matches!(**b, Expr::Bin(BinOp::Add | BinOp::Sub, ..)));
            sum(a) || sum(b) || product(a) || product(b)
        }
        Expr::Bin(BinOp::Pow, b, n) => matches!(**b, Expr::Bin(BinOp::Add | BinOp::Sub, ..)) && super::integer(n).is_some_and(|n| n > 1),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => product(a) || product(b),
        Expr::Neg(a) => product(a),
        _ => false,
    }
}

/// 積を展開した式か: 片側だけが括弧の積で、両辺が同じ次数の多項式で、いちばん高い次数の部分が同じ
fn expanded(l: &Expr, r: &Expr, letters: &[String]) -> bool {
    if product(l) == product(r) {
        return false;
    }
    let (Some(p), Some(q)) = (crate::judge::polynomial_of(l, letters), crate::judge::polynomial_of(r, letters)) else { return false };
    let top = |p: &crate::exact::mpoly::MPoly| p.t.keys().map(|m| m.iter().map(|k| *k as usize).sum::<usize>()).max().unwrap_or(0);
    let lead = |p: &crate::exact::mpoly::MPoly, d: usize| {
        let mut v: Vec<(Vec<u32>, crate::exact::num::Rat)> = p.t.iter().filter(|(m, _)| m.iter().map(|k| *k as usize).sum::<usize>() == d).map(|(m, c)| (m.clone(), c.clone())).collect();
        v.sort_by(|a, b| a.0.cmp(&b.0));
        v
    };
    let d = top(&p);
    let whole = |p: &crate::exact::mpoly::MPoly| p.t.keys().all(|m| m.iter().map(|k| *k as usize).sum::<usize>() == d);
    // (x+y)²=x²+y² のように、どちらも同次式なら、展開の書き間違い
    d > 1 && top(&q) == d && (lead(&p, d) == lead(&q, d) || letters.len() > 1 && whole(&p) && whole(&q))
}

/// 和・積の公式の形か: $F(x+y)$・$F(xy)$・$a^{x+y}$ の 1 つと、同じ関数を $x$ だけ・$y$ だけに使った式（$2^{x+y}=2^x+2^y$）
fn spread(l: &Expr, r: &Expr, letters: &[String]) -> bool {
    let [x, y] = letters else { return false };
    let both = |e: &Expr| e.uses_var(x) && e.uses_var(y);
    let join = |e: &Expr| matches!(e, Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div, ..)) && both(e);
    let alone = |e: &Expr, n: &String| matches!(e, Expr::Var(v) if v == n);
    match l {
        Expr::Call(f, v) => {
            use crate::functions::Func::{Acos, Asin, Atan, Cos, Cosh, Exp, Ln, Log10, Sin, Sinh, Sqrt, Tan, Tanh};
            matches!(f, Sin | Cos | Tan | Sinh | Cosh | Tanh | Exp | Ln | Log10 | Asin | Acos | Atan | Sqrt)
                && matches!(v.as_slice(), [u] if join(u))
                && [x, y].iter().all(|n| any(r, &|e| matches!(e, Expr::Call(g, w) if g == f && matches!(w.as_slice(), [u] if alone(u, n)))))
        }
        Expr::Bin(BinOp::Pow, a, k) => join(k) && !letters.iter().any(|n| a.uses_var(n)) && [x, y].iter().all(|n| any(r, &|e| matches!(e, Expr::Bin(BinOp::Pow, b, m) if b == a && alone(m, n)))),
        _ => false,
    }
}

/// 関数とその逆を続けて使って、元の文字に戻る形か: $\sqrt{x^2}=x$・$\arcsin(\sin x)=x$
fn undone(l: &Expr, r: &Expr) -> bool {
    use crate::functions::Func::{Acos, Asin, Atan, Cos, Sin, Sqrt, Tan};
    let (Expr::Call(f, v), Expr::Var(x)) = (l, r) else { return false };
    let own = |e: &Expr| matches!(e, Expr::Var(n) if n == x);
    match v.as_slice() {
        [Expr::Call(g, w)] => matches!((f, g), (Asin, Sin) | (Acos, Cos) | (Atan, Tan)) && matches!(w.as_slice(), [u] if own(u)),
        [Expr::Bin(BinOp::Pow, a, k)] => *f == Sqrt && own(a) && super::integer(k) == Some(2),
        _ => false,
    }
}

/// 公式として書いた式か: 積分・∞ までの和・微分・特殊関数・逆関数のある式
fn formula_like(e: &Expr) -> bool {
    any(e, &|x| match x {
        Expr::Binder { op, .. } => matches!(op.as_str(), "int" | "diff" | "lim"),
        Expr::Call(Func::Erf | Func::Erfc | Func::BesselJ | Func::BesselI | Func::BesselK | Func::BesselY | Func::Gamma, v) => v.iter().any(|a| matches!(a, Expr::Var(_))) || v.len() > 1,
        Expr::Op { op, .. } => op == "#subcall",
        _ => false,
    })
}

fn identity(source: &str, params: &Params) -> Option<String> {
    if source.contains(['⦃', '≈', '≡', '…']) {
        return None;
    }
    let names = crate::expand::names();
    let formula = crate::parser::parse_formula(source, &names).ok()?;
    let (l, r) = sides(&formula)?;
    // 決める行 y=…・f(x)=…・x=2
    let single = |e: &Expr| matches!(e, Expr::Var(_));
    if (single(l) || single(r)) && !undone(l, r) && !undone(r, l) || crate::expand::definition_line(l).is_some() {
        return None;
    }
    let letters = |e: &Expr| {
        let mut v = free(e, params);
        v.retain(|v| crate::equation::coord_index(v).is_some());
        v.sort();
        v.dedup();
        v
    };
    let (a, b) = (letters(l), letters(r));
    let mut all: Vec<String> = a.iter().chain(&b).cloned().collect();
    all.sort();
    all.dedup();
    // スライダーの入る式は、動かすたびに注が変わるので書かない
    let mut used = Vec::new();
    l.collect_vars(&mut used);
    r.collect_vars(&mut used);
    // z だけの式は、複素数の式とも読む
    if all.is_empty() || all == ["z"] || all.len() > 3 || used.iter().any(|v| params.contains_key(v)) {
        return None;
    }
    // ベッセルの積分などは、関数の値に。番号が数の範囲を動く和・積は、項に
    let known = |e: &Expr| e.rewrite(&|x| super::theorems::bessel(x, params).or_else(|| unrolled(x, None)));
    let turned = turned(l, r, params);
    let (l, r) = turned.as_ref().map_or((l, r), |(a, b)| (a, b));
    let open = |e: &Expr| {
        let (e, rounded) = crate::expand::expand_exactly(&known(e), params);
        e.ok().map(|e| (e, rounded))
    };
    let ((l1, p), (r1, q)) = (open(l)?, open(r)?);
    // 値が近似の積分のある式か（ベッセルの積分は、上で値に直していても）
    let rough = p || q || [l, r].iter().any(|e| any(e, &|x| matches!(x, Expr::Binder { op, .. } if op == "int")));
    let parts = |e: Expr| if let Expr::Tuple(v) = e { v } else { vec![e] };
    let (lv, rv) = (parts(l1), parts(r1));
    if lv.len() != rv.len() || lv.iter().chain(&rv).any(|e| matches!(e, Expr::Matrix { .. } | Expr::List(..) | Expr::Tuple(_))) {
        return None;
    }
    // e^x=exp x・x=x のように、同じ式を書いただけの行
    let plain = |e: &Expr| e.rewrite(&|x| match x {
        Expr::Call(Func::Exp, v) if v.len() == 1 => Some(crate::diff::pow(Expr::Const(crate::parser::Constant::E), v[0].clone())),
        _ => None,
    });
    if !rough && lv.iter().zip(&rv).all(|(a, b)| plain(a) == plain(b)) {
        return None;
    }
    let gaps: Vec<Expr> = lv.iter().zip(&rv).map(|(a, b)| sub(a.clone(), b.clone())).collect();
    // わかりやすい点から順に
    let points = [[1.0, 2.0, 3.0], [2.0, 1.0, -1.0], [0.5, 1.5, 0.7], [1.3, 0.4, 2.1], [-1.0, 0.5, 1.5], [3.0, -2.0, 0.3]];
    let at = |p: &[f64; 3]| -> Vec<(&str, f64)> { all.iter().map(String::as_str).zip(p.iter().copied()).collect() };
    let values: Vec<(usize, Vec<f64>)> = points.iter().enumerate().filter_map(|(k, p)| Some((k, gaps.iter().map(|g| value_at(g, &at(p), params)).collect::<Option<Vec<_>>>()?))).collect();
    if values.len() < 2 {
        return None;
    }
    let point = if let [v] = all.as_slice() { v.clone() } else { all.join(", ") };
    let small = |v: &f64| v.abs() < 1e-7;
    if values.iter().all(|(_, v)| v.iter().all(small)) {
        // 式のまま計算できる恒等式には、描く道が「恒等式: 定義される所の全体」と書く（`mesh.rs`）。近似の積分のある式だけを、ここで証明する
        if !rough {
            return None;
        }
        return proved(l, r, &gaps, p || q, &all, params).then(|| format!("両辺の決まるどの {point} でも成り立つ（真。恒等式）"));
    }
    // 差がどこでも同じ数の等式には、描く道が「成り立たない（偽）。どの点でも、左辺 − 右辺 = …」と書く
    if gaps.len() == 1 && !rough && values.iter().all(|(_, w)| (w[0] - values[0].1[0]).abs() < 1e-7) {
        return None;
    }
    // 両辺に同じ文字のある、公式の形だけ
    let claim = turned.is_some() || a == b && (gaps.len() > 1 || formula_like(l) || formula_like(r) || expanded(l, r, &all) || spread(l, r, &all) || spread(r, l, &all) || undone(l, r) || undone(r, l));
    if !claim {
        return None;
    }
    // 近似の積分の入った式は、差がはっきり大きい点が 2 つ以上あるときだけ
    let far = if rough { 1e-3 } else { 1e-6 };
    if rough && values.iter().filter(|(_, v)| v.iter().any(|v| v.abs() > far)).count() < 2 {
        return None;
    }
    let (k, j, v) = values.iter().find_map(|(k, v)| v.iter().position(|v| v.abs() > far).map(|j| (*k, j, v[j])))?;
    let place = at(&points[k]).iter().map(|(n, v)| format!("{n} = {}", num_text(*v))).collect::<Vec<_>>().join("、");
    let which = if gaps.len() > 1 { format!("{} 番目の成分の ", j + 1) } else { String::new() };
    Some(format!("恒等式としては偽: {place} で {which}左 − 右 = {}。図は、成り立つ点", num_text(v)))
}

/// 番号が数の範囲（12 個まで）を動く和・積を、項に開いた式。$\prod_{j\ne i}$ の j は、外の和の i と同じ範囲を動く
fn unrolled(e: &Expr, around: Option<(i64, i64)>) -> Option<Expr> {
    let put = |e: &Expr, v: &str, k: i64| e.substitute(&|x: &str| (x == v).then(|| Expr::Num(k as f64)));
    match e {
        Expr::Binder { op, var, args, body } if matches!(op.as_str(), "sum" | "prod") && args.len() == 2 => {
            let (lo, hi) = (super::integer(&args[0])?, super::integer(&args[1])?);
            if !(0..=12).contains(&(hi - lo)) {
                return None;
            }
            let term = |k: i64| {
                let t = put(body, var, k);
                t.rewrite(&|x| unrolled(x, Some((lo, hi))))
            };
            (lo..=hi).map(term).reduce(if op == "sum" { crate::diff::add } else { crate::diff::mul })
        }
        Expr::Op { op, args } if matches!(op.as_str(), "sumset" | "prodset") => {
            let ([Expr::Var(j), Expr::Cond(c), body], (lo, hi)) = (args.as_slice(), around?) else { return None };
            let crate::parser::Formula::Ne(a, b) = &**c else { return None };
            let skip = match (a, b) {
                (Expr::Var(v), k) | (k, Expr::Var(v)) if v == j => super::integer(k)?,
                _ => return None,
            };
            (lo..=hi).filter(|k| *k != skip).map(|k| put(body, j, k)).reduce(if op == "sumset" { crate::diff::add } else { crate::diff::mul })
        }
        _ => None,
    }
}

/// 逆関数の等式 $(f^{-1})(x)=r(x)$ を、$x=f(r(x))$ に。$f$ がいつも増えるか、いつも減る関数のときだけ（逆関数が 1 つに決まる）
fn turned(l: &Expr, r: &Expr, params: &Params) -> Option<(Expr, Expr)> {
    let Expr::Bin(BinOp::Mul, f, at) = l else { return None };
    let Expr::Bin(BinOp::Pow, name, k) = &**f else { return None };
    let Expr::Var(name) = &**name else { return None };
    if super::integer(k) != Some(-1) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let Some(Def::Function { args, .. }) = defs.get(name) else { return None };
    let [v] = args.as_slice() else { return None };
    let call = |a: Expr| Expr::Apply { name: name.clone(), primes: 0, args: vec![a] };
    let body = crate::expand::expand(&call(Expr::Var(v.clone())), params).ok()?;
    let slope = crate::diff::diff(&body, v).ok()?;
    // 負の数で値が無ければ（対数・根号）、正の数だけで調べる
    let lo = if value_at(&body, &[(v, -1.0)], params).is_none() { Expr::Num(0.0) } else { Expr::Num(f64::NEG_INFINITY) };
    let range = crate::parser::SetE::Interval { lo, hi: Expr::Num(f64::INFINITY), lo_open: true, hi_open: true };
    let all = |rel| {
        let body = super::chain(slope.clone(), rel, Expr::Num(0.0));
        crate::judge::tried(&crate::parser::Formula::Quant { exists: false, var: v.clone(), range: Some(Box::new(range.clone())), body: Box::new(body) }, params) == Some(true)
    };
    (all(crate::parser::Rel::Gt) || all(crate::parser::Rel::Lt)).then(|| ((**at).clone(), call(r.clone())))
}

/// 負の $x$ で値の無い等式（$\int_0^x\frac{dt}{\sqrt{x-t}}=2\sqrt x$）を、$x>0$ として
fn on_positive(gap: &Expr, x: &str, params: &Params) -> bool {
    use crate::exact::assume::Props;
    use crate::exact::limit::Point;
    use crate::exact::multiple::{with_outer, Step};
    use crate::exact::term::Term;
    let defs = crate::expand::current_defs();
    let found = crate::exact::with_work_limit(1_000_000, || {
        let mut c = crate::exact::convert::Converter::new(&defs, params);
        c.hold(x, Term::Sym(x.into()), Props::POSITIVE);
        let t = with_outer(&[Step::Range(x.into(), Point::Finite(Term::zero()), Point::PlusInf)], || c.term(gap)).ok().filter(|t| !t.has_division_by_zero())?;
        Some((t, c.assume))
    })
    .0;
    found.is_some_and(|(t, a)| vanish::simple(&t, &a).is_zero())
}

/// 数値で等しい等式を、式のまま示せるか
fn proved(l: &Expr, r: &Expr, gaps: &[Expr], rough: bool, letters: &[String], params: &Params) -> bool {
    let decided = |e: &Expr| vanish::expr_with(e, params, letters).map_or(Zero::Unknown, |(t, a)| vanish::decide(&t, &a, &[], params));
    if !rough && gaps.iter().all(|g| decided(g) == Zero::Always(false)) {
        return true;
    }
    let gap = sub(l.clone(), r.clone());
    if decided(&gap) == Zero::Always(false) {
        return true;
    }
    // 端に x のある積分の等式: 両辺の微分が同じで、x = 0 で両辺が同じ
    let [x] = letters else { return false };
    if value_at(&gap, &[(x, -1.0)], params).is_none() && on_positive(&gap, x, params) {
        return true;
    }
    if !any(&gap, &|e| matches!(e, Expr::Binder { op, args, .. } if op == "int" && args.len() == 2)) {
        return false;
    }
    let slope = Expr::Binder { op: "diff".into(), var: x.clone(), args: Vec::new(), body: Box::new(gap.clone()) };
    let Some(slope) = crate::views::leibniz::opened(&slope, params) else { return false };
    let zero = |e: &Expr| decided(e) == Zero::Always(false);
    let flat = zero(&crate::views::leibniz::gathered(&slope, &zero));
    let start = crate::views::leibniz::emptied(&gap.substitute(&|v: &str| (v == x).then_some(Expr::Num(0.0))), params);
    flat && zero(&start)
}
