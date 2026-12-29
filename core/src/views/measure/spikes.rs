//! 中身が 1 次式でないデルタ関数 $\delta(g(x))$ の積分（文書 41 の CG1）: 単純な根 $x_k$ ごとの重み
//! $\int_a^bf(x)\,\delta(g(x))\,dx=\sum_k\frac{f(x_k)}{\lvert g'(x_k)\rvert}$。
//!
//! 根は符号の変わり方から全部見つけ（見落とさないと言えないときは断る）、式に解けた根は式のまま使う。重なった根（$g'(x_k)=0$）・範囲の端の根・
//! 根の所で跳ぶ $f$・終わりの無い根の列では、値が決まらないので、理由を言って断る

use super::exprs::{self, add, div, num};
use super::short;
use crate::expand::Expander;
use crate::line_set::signs::{Sign, Solver};
use crate::parser::{Expr, SetE};
use crate::views::onesided;

const FAR: f64 = crate::line_set::image::FAR;

/// 根 1 つ: 式（解けなければ丸めた数）・値・丸めていないか
struct Root {
    e: Expr,
    x: f64,
    exact: bool,
}

/// 展開した式 `g`（変数 x）の、開区間 $(a,b)$ の中の根の全部。端の上の根・見つけきれないものは誤り
fn roots(x: &Expander, g: &Expr, a: f64, b: f64) -> Result<Vec<Root>, String> {
    let params = x.params;
    let finite = |v: f64| if v.abs() < FAR { v.abs() } else { 0.0 };
    let mut s = Solver::new("x", params, 10.0_f64.max(2.0 * finite(a)).max(2.0 * finite(b)));
    s.near = 32.0_f64.max(s.size);
    let (lo, hi) = (a.max(-FAR), b.min(FAR));
    let cut = s.signs(g, lo, hi);
    if cut.gaps.contains(&Sign::Zero) {
        return Err("δ の中身が、範囲の中の区間でずっと 0 なので、値が決まりません".into());
    }
    if cut.gaps.contains(&Sign::Unknown) || s.sampled.get() {
        return Err("δ の中身が 0 になる点のすべてを見つけられないので（終わりなく続くか、式の形から言えない）、計算できません".into());
    }
    let mut out = Vec::new();
    for (k, v) in cut.xs.iter().enumerate() {
        match cut.at[k] {
            Sign::Zero if *v <= a || *v >= b => return Err(format!("δ の中身が 0 になる点 x = {} が、積分の範囲の端にあるので、値が決まりません", short(*v))),
            Sign::Zero => {
                let e = exprs::solve(g, &num(0.0), "x", *v, params);
                // 解けた根は、式の値のほう（丸めの残りの −2×10⁻¹⁷ を出さない）
                let x = e.as_ref().and_then(|e| exprs::value(e, params)).unwrap_or(*v);
                out.push(Root { exact: e.is_some(), e: e.unwrap_or(num(*v)), x });
            }
            Sign::Unknown => return Err(format!("δ の中身が x = {} で 0 になるかを、数値では決められません", short(*v))),
            _ => {}
        }
    }
    Ok(out)
}

/// $\int_a^bf\,\delta(g)\,dx$ の、式と、丸めていないか。`f`・`g` は変数 x の式（展開する前でよい）
fn spike(x: &mut Expander, f: &Expr, g: &Expr, a: f64, b: f64) -> Result<(Expr, bool, Vec<String>), String> {
    let g = x.scalar(g)?;
    if let Some(e) = crate::eval::param_error_in(&g, &["x"], x.params) {
        return Err(e);
    }
    let slope = crate::diff::diff(&g, "x")?;
    let open = x.scalar(f)?;
    super::note_sliders(&g, x.params);
    super::note_sliders(&open, x.params);
    let (mut sum, mut exact, mut seen) = (num(0.0), true, Vec::new());
    for r in roots(x, &g, a, b)? {
        let at = |e: &Expr| exprs::put(e, "x", &r.e);
        let d = at(&slope);
        let v = exprs::value(&d, x.params).filter(|v| v.is_finite()).ok_or_else(|| format!("δ の中身が、0 になる点 x = {} で微分できないので、値が決まりません", short(r.x)))?;
        let flat = if v.abs() > 1e-6 { Some(false) } else { crate::belongs::order(&d, &num(0.0), x.params).map(|s| s == 0) };
        match flat {
            Some(false) => {}
            Some(true) => return Err(format!("δ の中身が、x = {} で重なった根を持つ（そこでの傾きが 0）ので、値が決まりません", short(r.x))),
            None => return Err(format!("δ の中身の根 x = {} が重なっているかを、数値では決められません", short(r.x))),
        }
        if onesided::jumps(&open, "x") {
            let side = |right: bool| onesided::at_number(&open, "x", &r.e, right, x.params).ok().and_then(|e| exprs::value(&e, x.params));
            if side(true).zip(side(false)).is_none_or(|(p, q)| (p - q).abs() > 1e-9 * (1.0 + p.abs())) {
                return Err(format!("δ に掛けた関数が、δ の位置 x = {} で跳ぶので、値が決まりません", short(r.x)));
            }
        }
        exact &= r.exact;
        seen.push(short(r.x));
        // 符号は決まっているので、絶対値を外しておく（厳密値の道が短く書ける）
        let size = if v > 0.0 { d } else { crate::diff::neg(d) };
        sum = add(sum, div(at(f), size));
    }
    let note = if seen.is_empty() { "δ の中身は、範囲の中で 0 にならない".to_string() } else { format!("δ の中身が 0 になる x = {} で、掛けた関数を |傾き| で割って足した", seen.join("・")) };
    Ok((sum, exact, vec![note]))
}

/// 項の和 $r(x)+\sum_kf_k(x)\,\delta(g_k(x))$ の積分（`terms` は δ の項の組、`rest` は残り）。端 `lo`, `hi` は、数とスライダーの式
fn over(x: &mut Expander, v: &str, terms: &[(Expr, Expr)], rest: &Expr, lo: &Expr, hi: &Expr) -> Result<(Expr, bool, Vec<String>), String> {
    let end = |e: &Expr| exprs::value(e, x.params).ok_or("δ(g(x)) の積分の端は、数とスライダーで書いてください");
    let (a, b) = (end(lo)?, end(hi)?);
    let back = a > b;
    let named = |e: &Expr| if v == "x" { e.clone() } else { exprs::put(e, v, &exprs::var("x")) };
    let (mut sum, mut exact, mut notes) = (num(0.0), true, Vec::new());
    for (f, g) in terms {
        let (e, sure, n) = spike(x, &named(f), &named(g), a.min(b), a.max(b))?;
        sum = add(sum, if back { crate::diff::neg(e) } else { e });
        exact &= sure;
        notes.extend(n);
    }
    if *rest != num(0.0) {
        sum = add(sum, Expr::Binder { op: "int".into(), var: v.into(), args: vec![lo.clone(), hi.clone()], body: Box::new(rest.clone()) });
    }
    Ok((sum, exact, notes))
}

/// δ のある積分 $\int_a^b$ の値の式（`expand.rs` の、1 次式でない δ から）
pub(crate) fn integral(x: &mut Expander, v: &str, args: &[Expr], body: &Expr) -> Result<Expr, String> {
    let (e, exact, notes) = form(x, v, args, body)?;
    notes.iter().for_each(|n| crate::expand::add_note(n));
    if !exact {
        crate::expand::mark_numeric();
    }
    x.scalar(&e)
}

fn form(x: &mut Expander, v: &str, args: &[Expr], body: &Expr) -> Result<(Expr, bool, Vec<String>), String> {
    let [lo, hi] = args else { return Err("δ(g(x)) の積分は、範囲を書いた定積分で計算できます".into()) };
    let (rest, terms) = crate::expand::split_dirac(body).ok_or("δ を含む積分は、δ(g(x)) が項に掛かった形だけ計算できます")?;
    over(x, v, &terms, &rest, lo, hi)
}

/// 厳密値の道に渡す式。δ が無い・丸めた根があるなら `None`
pub(crate) fn exact(v: &str, args: &[Expr], body: &Expr, params: &crate::eval::Params) -> Option<Expr> {
    let hidden = crate::expand::hides_dirac(body);
    if !hidden && !crate::expand::has_dirac(body) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, params);
    let body = &if hidden { x.scalar(body).ok()? } else { body.clone() };
    form(&mut x, v, args, body).ok().filter(|f| f.1).map(|f| f.0)
}

/// 集合の上の $\int_Af\,\delta(g)\,dx$（区間ごと）。端の上・孤立した点の上に根があれば誤り
pub(super) fn on_set(x: &mut Expander, body: &Expr, s: &SetE) -> Result<super::mass::Mass, String> {
    let sets = super::sets::Sets::new(x.params);
    let line = sets.line(s).ok_or_else(|| sets.unknown(s))?;
    sets.learn(s);
    let (rest, terms) = crate::expand::split_dirac(body).ok_or("δ を含む積分は、δ(g(x)) が項に掛かった形だけ計算できます")?;
    let (mut sum, mut exact, mut notes) = (num(0.0), true, Vec::new());
    for p in &line.irrational.spans {
        let ((lo, a), (hi, b)) = (sets.end(p.lo), sets.end(p.hi));
        if p.is_point() {
            // 1 点だけの範囲: 根がその点にあれば端の上
            for (_, g) in &terms {
                let g = x.scalar(g)?;
                let zero = exprs::value(&exprs::put(&g, "x", &lo), x.params).is_none_or(|v| v.abs() < 1e-9);
                if zero {
                    return Err(format!("δ の中身が 0 になる点 x = {} が、積分の範囲の端にあるので、値が決まりません", short(p.lo)));
                }
            }
            continue;
        }
        let (e, sure, n) = over(x, "x", &terms, &rest, &lo, &hi)?;
        sum = add(sum, e);
        exact &= sure && a && b;
        notes.extend(n);
    }
    let value = x.scalar(&sum)?;
    let value = exprs::value(&value, x.params).ok_or("δ の積分の値を計算できません")?;
    Ok(super::mass::Mass { expr: sum, value, exact, notes })
}
