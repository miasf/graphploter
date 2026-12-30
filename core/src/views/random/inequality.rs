//! 確率・平均・分散の値の不等式の行（文書 36 の RG9）: マルコフ $P(X\ge3)\le\frac{E[X]}3$・チェビシェフ・イェンセン $e^{E[X]}\le E[e^X]$。
//!
//! 両辺の値を並べて真偽を言う。真・偽と言うのは、両辺とも標本でない値（分布の式・検算した積分）で、差が計算の誤差よりはっきり大きいときだけ。
//! 標本の値が入れば「標本からは…」とだけ言い、差が丸めの範囲なら「決められません」（等号の成り立つ場合のことが多い）。
//! 有限でない平均は、中身がいつも 0 以上と形から分かるときだけ $+\infty$ として比べる。
//!
//! $\forall a>0,\ P(X\ge a)\le\frac{E[X]}a$ のように文字 1 つの全部についての行は、並べた a の値で調べる。1 つでも外れれば偽、外れなければ
//! 「調べた a では成り立つ」（全部とは言わない）。両辺を a の関数の曲線で描く。

use super::*;
use crate::parser::{Formula, SetE};

/// 関係の印と、読む関係
const SIGNS: [(&str, Rel); 6] = [("<=", Rel::Le), (">=", Rel::Ge), ("≤", Rel::Le), ("≥", Rel::Ge), ("<", Rel::Lt), (">", Rel::Gt)];
/// 差が、この割合より大きければはっきり違う
const CLEAR: f64 = 1e-8;
/// ∀ の行で調べる点の数
const TRIED: usize = 240;

/// いちばん外の関係で分けた、左・関係・右（ちょうど 1 つのとき）
fn sides(text: &str) -> Option<(String, Rel, String)> {
    let mut depth = 0i32;
    let mut found: Option<(usize, usize, Rel)> = None;
    let mut skip = 0;
    for (i, c) in text.char_indices() {
        match c {
            '(' | '[' | '{' | '⦃' | '⟦' => depth += 1,
            ')' | ']' | '}' | '⦄' | '⟧' => depth -= 1,
            _ => {}
        }
        if depth != 0 || i < skip {
            continue;
        }
        if let Some((s, r)) = SIGNS.iter().find(|s| text[i..].starts_with(s.0)) {
            if found.is_some() {
                return None;
            }
            found = Some((i, i + s.len(), *r));
            skip = i + s.len();
        } else if matches!(c, '=' | '≠' | '∈' | '∧' | '∨' | '⇒' | '⇔' | ',') {
            return None;
        }
    }
    let (a, b, r) = found?;
    Some((text[..a].trim().into(), r, text[b..].trim().into()))
}

/// 値のある命令か
fn valued(t: &str) -> bool {
    ["@prob", "@mean(", "@var(", "@cov", "@corr", "@cumulant", "@pdf"].iter().any(|n| t.contains(n))
}

/// 片側の値
struct Side {
    value: f64,
    /// 標本でない値か
    exact: bool,
    /// 狭い所で値の飛ぶ式の、密度の積分か（飛ぶ所を落としているかもしれない）
    odd: bool,
    /// 確率 1 つで、狭い所を落としていても、本当の値はこの値以上か
    low: bool,
    text: String,
}

/// 場合分け・段のある式で、ふつうでない大きさの数を書いているか
pub(super) fn jumpy(e: &Expr) -> bool {
    let cases = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        cases.set(cases.get() || matches!(x, Expr::Op { op, .. } if op == "cases" || op == "indicator"));
        None
    });
    let wide = {
        let text = std::cell::Cell::new(false);
        let _ = e.rewrite(&|x| {
            let far = |e: &Expr| !crate::claim::doubt::ordinary(e, 1e3);
            let hit = match x {
                Expr::Cond(f) => {
                    let found = std::cell::Cell::new(false);
                    let _ = f.rewrite_exprs(&|e| {
                        found.set(found.get() || far(e) || powers(e));
                        None
                    });
                    found.get()
                }
                x => far(x) || powers(x),
            };
            text.set(text.get() || hit);
            None
        });
        text.get()
    };
    (cases.get() || crate::claim::doubt::broken(e)) && wide
}

/// 式の全体が確率 $P(\cdots)$ 1 つか（積む中身が負にならない）
pub(super) fn one_chance(e: &Expr) -> bool {
    matches!(e, Expr::Op { op, args } if op == "prob" && args.len() == 1)
}

/// $10^{6}$・$10^{-6}$ と書いた数か
fn powers(e: &Expr) -> bool {
    let number = |e: &Expr| match e {
        Expr::Num(v) => Some(*v),
        Expr::Neg(a) => if let Expr::Num(v) = **a { Some(-v) } else { None },
        _ => None,
    };
    matches!(e, Expr::Bin(BinOp::Pow, a, k) if number(a).zip(number(k)).is_some_and(|(a, k)| !(1e-3..=1e3).contains(&a.powf(k).abs())))
}

/// いつも 0 以上と、形から分かるか
fn never_negative(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => *v >= 0.0,
        Expr::Const(_) => true,
        Expr::Bin(BinOp::Add | BinOp::Mul | BinOp::Div, a, b) => never_negative(a) && never_negative(b),
        Expr::Bin(BinOp::Pow, a, k) => matches!(**k, Expr::Num(k) if k % 2.0 == 0.0) || never_negative(a),
        Expr::Call(Func::Exp | Func::Abs | Func::Sqrt | Func::Cosh, _) => true,
        Expr::Call(Func::RandAt, _) => law_of_node(e).is_some_and(|(d, _)| if d.discrete() { d.whole_range().0 >= 0.0 } else { d.support().0 >= 0.0 }),
        _ => false,
    }
}

/// 片側を、見積もりを集めながら計算する
fn side(row: &Row, text: &str) -> Result<Option<Side>, String> {
    let Ok(e) = crate::parser::parse_with(text, &crate::expand::names()) else { return Ok(None) };
    ESTIMATES.with(|s| *s.borrow_mut() = Some(Vec::new()));
    let all = reading(Which::All, || crate::expand::expand(&e, row.params)).map_err(explain);
    let found = ESTIMATES.with(|s| s.borrow_mut().take()).unwrap_or_default();
    let all = all?;
    let vars: Vec<String> = (0..found.len()).map(estimate_name).collect();
    if random(&all) || matches!(all, Expr::Tuple(_) | Expr::List(..)) || free_vars(&all, row.params).iter().any(|v| !vars.contains(v)) {
        return Ok(None);
    }
    // 有限でない平均が、そのまま（か正の数を掛けて）片側の全部のとき
    if found.iter().any(|f| matches!(f.endless, Endless::Value(_))) {
        let inside = |e: &Expr| -> Option<Expr> { if let Expr::Op { op, args } = e { (op == "mean" && args.len() == 1).then(|| args[0].clone()) } else { None } };
        let positive = inside(&e).and_then(|g| inner(&mut Expander::new(&current_defs(), row.params), &[&g]).ok()).is_some_and(|g| never_negative(&g[0]));
        return Ok(Some(if positive {
            Side { value: f64::INFINITY, exact: true, odd: false, low: false, text: "+∞（積分が収束しない）".into() }
        } else {
            Side { value: f64::NAN, exact: false, odd: false, low: false, text: "有限になりません".into() }
        }));
    }
    let at = |v: &str| vars.iter().position(|n| n == v).map(|k| num(found[k].exact.map_or_else(|| statistic(found[k].what, &found[k].columns), |e| e.0)));
    let Some(value) = constant(&all.substitute(&at), row.params) else { return Ok(None) };
    let text = if found.is_empty() { short(value) } else { value_scene(&Row { draw: false, ..*row }, &all, &vars, &found)?.kind.trim_start_matches("値 ").to_string() };
    let odd = found.iter().any(|f| matches!(f.exact, Some((_, How::Integral)))) && jumpy(&e);
    let low = odd && one_chance(&e);
    Ok(Some(Side { value, exact: found.iter().all(|f| f.exact.is_some()), odd, low, text }))
}

/// 値の不等式の行。形が違えば None
pub(super) fn row(row: &Row, taken: &dyn Fn(&str) -> bool) -> Result<Option<Scene>, String> {
    let defs = current_defs();
    let text = words::rewritten(row.source, &defs.views, taken).unwrap_or_else(|| row.source.to_string());
    if text.trim_start().starts_with("@forall(") {
        return every(row, &text);
    }
    let Some((l, rel, r)) = sides(&text) else { return Ok(None) };
    if !valued(&l) && !valued(&r) {
        return Ok(None);
    }
    let (Some(a), Some(b)) = (side(row, &l)?, side(row, &r)?) else { return Ok(None) };
    // 差が丸めの範囲なら、厳密値の道で、ちょうど等しいかを確かめる
    let same = a.exact && b.exact && a.value.is_finite() && holds(a.value, rel, b.value).is_none() && equal(&l, &r, row.params);
    let mut s = Scene::new(if same {
        let t = matches!(rel, Rel::Le | Rel::Ge);
        format!("{}: 左辺 {}、右辺 {}（等しい）", if t { "成り立つ（真）" } else { "成り立たない（偽）" }, a.text, b.text)
    } else {
        told(&a, rel, &b)
    });
    if row.draw {
        bars(row, &mut s, &a, &b);
    }
    Ok(Some(s))
}

/// 両辺がちょうど等しいか（厳密値の道で差が 0 になるときだけ）
fn equal(l: &str, r: &str, params: &Params) -> bool {
    let read = |t: &str| crate::parser::parse_with(t, &crate::expand::names()).ok();
    let (Some(l), Some(r)) = (read(l), read(r)) else { return false };
    let whole = bin(BinOp::Add, bin(BinOp::Sub, l, r), num(0.0));
    crate::views::landau::exact_limit(&whole, "#v", &num(0.0), 0, params) == crate::views::landau::Limit::Value(0.0)
}

fn holds(a: f64, rel: Rel, b: f64) -> Option<bool> {
    let clear = a.is_infinite() || b.is_infinite() || (a - b).abs() > CLEAR * a.abs().max(b.abs()).max(1e-300);
    if !clear || a.is_nan() || b.is_nan() || a == b {
        return None;
    }
    Some(match rel {
        Rel::Le | Rel::Lt => a < b,
        _ => a > b,
    })
}

fn told(a: &Side, rel: Rel, b: &Side) -> String {
    let both = format!("左辺 {}、右辺 {}", a.text, b.text);
    match holds(a.value, rel, b.value) {
        // 確率の積分は、狭い所を落としても小さくなるだけなので、見つけた値より大きい側だけ確か
        Some(t) if a.odd != b.odd && a.exact && b.exact && a.low == a.odd && b.low == b.odd && (a.odd == (a.value > b.value)) => format!("{}: {both}", if t { "成り立つ（真）" } else { "成り立たない（偽）" }),
        Some(_) if a.odd || b.odd => format!("決められません: {both}（狭い所で値の飛ぶ式の、積分の近似の値です）"),
        Some(t) if a.exact && b.exact => format!("{}: {both}", if t { "成り立つ（真）" } else { "成り立たない（偽）" }),
        Some(t) if !(a.value.is_nan() || b.value.is_nan()) => format!("標本からは{}: {both}（標本の値なので、真とも偽とも言えません）", if t { "成り立ちます" } else { "成り立ちません" }),
        _ if a.value.is_nan() || b.value.is_nan() => format!("比べられません: {both}"),
        _ => format!("決められません: {both}（差が計算の丸めの範囲です。等号の場合かもしれません）"),
    }
}

/// 両辺の値の棒
fn bars(row: &Row, s: &mut Scene, a: &Side, b: &Side) {
    for (k, (side, name, role)) in [(a, "左辺", Role::Main), (b, "右辺", Role::Result)].into_iter().enumerate() {
        let x = 1.0 + 1.5 * k as f64;
        let top = if side.value == f64::INFINITY { row.view[3] } else { side.value };
        if !top.is_finite() {
            continue;
        }
        let q = [row.place(&[x, 0.0]), row.place(&[x + 1.0, 0.0]), row.place(&[x + 1.0, top]), row.place(&[x, top])];
        s.fill(Layer::new(role, &[q[0], q[1], q[2], q[0], q[2], q[3]]).named(name));
        s.labels.push(crate::scene::Label { at: row.place(&[x + 0.5, top]), text: format!("{name} {}", if side.value.is_finite() { short(side.value) } else { "+∞".into() }), role });
    }
}

/// $\forall a>0,\ \dots$（文字 1 つ・範囲は数直線か区間）
fn every(row: &Row, text: &str) -> Result<Option<Scene>, String> {
    let Ok(Formula::Quant { exists: false, var, range, body }) = crate::parser::parse_formula(text, &crate::expand::names()) else { return Ok(None) };
    let Formula::Chain(c) = &*body else { return Ok(None) };
    let ([l, r], [rel]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return Ok(None) };
    if *rel == Rel::Eq || row.params.contains_key(&var) {
        return Ok(None);
    }
    let end = |e: &Expr| if let Some(s) = e.infinity_sign() { Some(f64::from(s) * f64::INFINITY) } else { constant(&crate::expand::expand(e, row.params).ok()?, row.params) };
    // k ∈ ℤ ∩ (0, ∞) は、範囲の中の整数
    let (range, whole) = match range.as_deref() {
        Some(SetE::Inter(a, b)) if **a == SetE::Numbers('ℤ') => (Some(&**b), true),
        Some(SetE::Numbers('ℤ')) => (None, true),
        r => (r, false),
    };
    let (lo, hi, open) = match range {
        None | Some(SetE::Numbers('ℝ')) => (f64::NEG_INFINITY, f64::INFINITY, (true, true)),
        Some(SetE::Interval { lo, hi, lo_open, hi_open }) => match (end(lo), end(hi)) {
            (Some(a), Some(b)) => (a, b, (*lo_open, *hi_open)),
            _ => return Ok(None),
        },
        _ => return Ok(None),
    };
    // 中の P・E は、文字のままの式に（標本の曲線になるものは、真偽に使わない）
    let before = crate::expand::notes();
    let both = [l, r].map(|e| reading(Which::All, || crate::expand::expand(e, row.params)));
    let sampled = crate::expand::notes().iter().any(|n| n.contains("標本 ") && !before.contains(n));
    let [Ok(l), Ok(r)] = both else { return Ok(None) };
    if random(&l) || random(&r) || [&l, &r].iter().any(|e| free_vars(e, row.params).iter().any(|v| *v != var)) {
        return Ok(None);
    }
    let progs = [&l, &r].map(|e| Program::compile_with(e, &[var.as_str()], row.params));
    let [Ok(p), Ok(q)] = progs else { return Ok(None) };
    // 範囲を、0 のそばも遠くも通る点で
    let shape = |t: f64| 3.0 * (6.0 * (t - 0.5)).sinh();
    let at = |k: usize| {
        let t = (k as f64 + 0.5) / TRIED as f64;
        match (lo.is_finite(), hi.is_finite()) {
            (true, true) => lo + (hi - lo) * t,
            (true, false) => lo + (9.0 * (t - 0.5)).exp(),
            (false, true) => hi - (9.0 * (t - 0.5)).exp(),
            _ => shape(t),
        }
    };
    let mut xs: Vec<f64> = (0..TRIED).map(at).collect();
    xs.extend([(lo, open.0), (hi, open.1)].iter().filter(|e| e.0.is_finite() && !e.1).map(|e| e.0));
    if whole {
        // 近い所は続けて、遠くはとびとびに
        let first = if lo.is_finite() { lo.ceil() } else if hi.is_finite() { hi.floor() - TRIED as f64 } else { -0.5 * TRIED as f64 };
        xs = (0..=TRIED).map(|k| first + k as f64).chain(xs.iter().map(|x| x.round())).filter(|x| (*x > lo || *x == lo && !open.0) && (*x < hi || *x == hi && !open.1)).collect();
        xs.sort_by(f64::total_cmp);
        xs.dedup();
    }
    let run = |p: &Program, xs: &[f64]| {
        let mut out = vec![0.0; xs.len()];
        p.eval_batch_real(&[xs], &mut out);
        out
    };
    let (a, b) = (run(&p, &xs), run(&q, &xs));
    let name = crate::expand::screen_name(&var);
    let broken = xs.iter().zip(a.iter().zip(&b)).find(|(_, (a, b))| holds(**a, *rel, **b) == Some(false));
    let blank = a.iter().zip(&b).filter(|(a, b)| a.is_nan() || b.is_nan()).count();
    let mut s = Scene::new(match broken {
        Some((x, (a, b))) if !sampled => format!("成り立たない（偽）。反例: {name} = {}（左辺 {}、右辺 {}）", short(*x), short(*a), short(*b)),
        Some((x, _)) => format!("標本からは、{name} = {} で成り立ちません（標本の値なので、偽とは言えません）", short(*x)),
        None if blank * 2 > xs.len() => "決められません（値の無い所が多すぎます）".into(),
        None if sampled => format!("標本からは、調べた {} 個の {name} で成り立ちます（真とは言えません）", xs.len()),
        None => format!("調べた {} 個の {name} では成り立つ（すべてで成り立つかは決められません）", xs.len()),
    });
    if row.draw && row.flat {
        let [x0, x1, ..] = row.view;
        let xs: Vec<f64> = (0..=600).map(|k| x0 + (x1 - x0) * f64::from(k) / 600.0).collect();
        for (p, role, title) in [(&p, Role::Main, "左辺"), (&q, Role::Result, "右辺")] {
            let points: Vec<P3> = xs.iter().zip(run(p, &xs)).map(|(x, y)| if *x > lo && *x < hi && y.is_finite() && y.abs() < 1e6 { row.place(&[*x, y]) } else { BREAK }).collect();
            s.line(Layer::new(role, &points).named(title));
        }
        s.note(format!("横は {name}。両辺を {name} の関数として描いています"));
    }
    Ok(Some(s))
}
