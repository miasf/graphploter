//! 上の行の $y=x^3$・$xy=1$ と、微分方程式の行 $\frac{dy}{dx}=2x^2$。
//!
//! 図（傾きの場と解曲線）はそのままで、上の行で決まる $y$ がその解かを注に書く。$y'=\dots$ と書いた行には、前からある段
//! （`property_words/analysis.rs`）が同じ注を付けるので、ここは $\frac{dy}{dx}$・$\frac{d^2y}{dx^2}$ の書き方と、$y=\dots$ の形でない条件の行を受ける。
//!
//! - $y=g(x)$: $y,\frac{dy}{dx},\frac{d^2y}{dx^2}$ に $g,g',g''$ を入れて、両辺の差が 0 かを式のまま計算する
//! - $F(x,y)=c$: 陰関数の微分 $\frac{dy}{dx}=-\frac{F_x}{F_y}$ を入れる。偽の反例は、その曲線の上の点

use super::Asked;
use crate::critical::num_text;
use crate::diff::{diff, diff_n, sub};
use crate::eval::{Params, Program};
use crate::exact::vanish::{self, Zero};
use crate::parser::{parse_with, BinOp, Expr};
use num_complex::Complex64;

const MARKS: [(&str, &str); 6] = [("@diff(x,2) y", "({bend})"), ("@diff(x, 2) y", "({bend})"), ("@diff(x) y", "({slope})"), ("y''", "({bend})"), ("y'(x)", "({slope})"), ("y'", "({slope})")];

fn read(t: &str) -> Option<Expr> {
    parse_with(t.trim(), &crate::expand::names()).ok()
}

fn value(e: &Expr, at: &[(&str, f64)], params: &Params) -> Option<f64> {
    let names: Vec<&str> = at.iter().map(|a| a.0).collect();
    let p = Program::compile_with(e, &names, params).ok()?;
    let columns: Vec<[f64; 1]> = at.iter().map(|a| [a.1]).collect();
    let point: Vec<&[f64]> = columns.iter().map(|c| c.as_slice()).collect();
    let mut out = [Complex64::new(0.0, 0.0)];
    p.eval_batch(&point, &mut out);
    (out[0].re.is_finite() && out[0].im.abs() < 1e-9).then_some(out[0].re)
}

/// 座標 x, y だけの式か
fn plane(e: &Expr) -> bool {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    v.iter().all(|n| n == "x" || n == "y")
}

pub(super) fn note(asked: &Asked, params: &Params) -> Option<String> {
    let row = &asked.row;
    if row.contains(['<', '>', '≤', '≥', '≠', '⇒', '∧', '∨', ';', ',']) && !row.contains("@diff(x,") {
        return None;
    }
    let (l, r) = row.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let marked = |t: &str| {
        let t = MARKS.iter().fold(t.to_string(), |t, (from, to)| t.replace(from, to));
        if t.contains(['@', '\'']) { None } else { read(&t) }
    };
    let claim = sub(marked(l)?, marked(r)?);
    if !claim.uses_var("slope") && !claim.uses_var("bend") {
        return None;
    }
    // y と x のある、いちばん近い上の行。ほかにも y の行があれば、どれの y かが決まらない
    let rows: Vec<(&String, Expr, Expr)> = asked
        .above
        .iter()
        .filter(|t| crate::generic::uses(t, "y"))
        .map(|t| {
            let (l, r) = t.split_once('=').filter(|(_, r)| !r.contains('=')).filter(|_| !t.contains(['@', '\'', '<', '>', '≤', '≥', ';', ',', '⦃', '∣']))?;
            Some((t, read(l)?, read(r)?))
        })
        .collect::<Option<_>>()?;
    let [(text, l, r)] = rows.as_slice() else { return None };
    if !plane(l) || !plane(r) {
        return None;
    }
    let shown = text.trim();
    let graph = matches!(l, Expr::Var(v) if v == "y") && !r.uses_var("y");
    let point = |x: f64, y: Option<f64>, v: f64| {
        let y = y.map_or(String::new(), |y| format!("、y = {}", num_text(y)));
        format!("x = {}{y} で 左 − 右 = {}", num_text(x), num_text(v))
    };
    if graph {
        let body = crate::expand::expand(r, params).ok()?;
        let (one, two) = (diff(&body, "x").ok()?, diff_n(&body, "x", 2).ok()?);
        let gap = put(&claim, &body, &one, Some(&two))?;
        let gap = crate::expand::expand(&gap, params).ok()?;
        let name = crate::generic::atoms::text(body_text(shown));
        let values: Vec<(f64, f64)> = [1.0, 2.0, 0.5, 3.0, -1.0, -2.0, 1.5].iter().filter_map(|x| Some((*x, value(&gap, &[("x", *x)], params)?))).collect();
        if let Some((x, v)) = values.iter().find(|v| v.1.abs() > 1e-6) {
            return Some(format!("一覧の y = {name} は、この方程式の解ではありません。{}", point(*x, None, *v)));
        }
        let (t, a) = vanish::expr_with(&gap, params, &["x".to_string()]).ok()?;
        return (values.len() > 1 && matches!(vanish::decide(&t, &a, &[], params), Zero::Always(_))).then(|| format!("一覧の y = {name} は、この方程式の解です"));
    }
    if !l.uses_var("y") && !r.uses_var("y") || claim.uses_var("bend") {
        return None;
    }
    let f = crate::expand::expand(&sub(l.clone(), r.clone()), params).ok()?;
    let (fx, fy) = (diff(&f, "x").ok()?, diff(&f, "y").ok()?);
    if !f.uses_var("x") {
        return None;
    }
    let slope = Expr::Neg(Box::new(Expr::Bin(BinOp::Div, Box::new(fx), Box::new(fy.clone()))));
    let gap = put(&claim, &Expr::Var("y".into()), &slope, None)?;
    let gap = crate::expand::expand(&gap, params).ok()?;
    let (t, a) = vanish::expr_with(&gap, params, &["x".to_string(), "y".to_string()]).ok()?;
    if matches!(vanish::decide(&t, &a, &[], params), Zero::Always(_)) {
        return Some(format!("上の行 {} で決まる y は、この方程式の解です（陰関数の微分）", screen(shown)));
    }
    // 曲線の上の点で
    let mut seen = Vec::new();
    for x in [1.0, 2.0, 0.5, -1.0, 0.6, 0.25, 3.0, -2.0] {
        for start in [1.0, 2.0, -1.0, 0.5, 3.0] {
            let Some(y) = solved(&f, &fy, x, start, params) else { continue };
            // 接線が縦の点は、どちらの側にも値が無い
            if value(&fy, &[("x", x), ("y", y)], params).is_none_or(|d| d.abs() < 1e-3) {
                continue;
            }
            if let Some(v) = value(&gap, &[("x", x), ("y", y)], params) {
                seen.push((x, y, v));
            }
        }
    }
    let (x, y, v) = seen.into_iter().find(|s| s.2.abs() > 1e-6)?;
    Some(format!("上の行 {} で決まる y は、この方程式の解ではありません。{}", screen(shown), point(x, Some(y), v)))
}

/// $y,y',y''$ に式を入れる
fn put(claim: &Expr, y: &Expr, one: &Expr, two: Option<&Expr>) -> Option<Expr> {
    if two.is_none() && claim.uses_var("bend") {
        return None;
    }
    Some(claim.substitute(&|v: &str| match v {
        "y" => Some(y.clone()),
        "slope" => Some(one.clone()),
        "bend" => two.cloned(),
        _ => None,
    }))
}

fn solved(f: &Expr, fy: &Expr, x: f64, start: f64, params: &Params) -> Option<f64> {
    let mut y = start;
    for _ in 0..40 {
        let d = value(f, &[("x", x), ("y", y)], params)? / value(fy, &[("x", x), ("y", y)], params).filter(|d| *d != 0.0)?;
        y -= d;
        if d.abs() < 1e-14 * (1.0 + y.abs()) {
            break;
        }
    }
    (y.abs() < 1e4 && value(f, &[("x", x), ("y", y)], params)?.abs() < 1e-10).then_some(y)
}

fn body_text(row: &str) -> String {
    screen(row.split_once('=').map_or(row, |(_, r)| r))
}

/// 計算エンジンの文を、画面の注に書く形に（空白と、指数の括弧だけ）
fn screen(t: &str) -> String {
    let t: String = t.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = String::new();
    let mut rest = t.trim();
    while let Some(k) = rest.find("^(") {
        out.push_str(&rest[..=k]);
        rest = &rest[k + 1..];
        if let Some(end) = rest.find(')').filter(|e| rest[1..*e].chars().all(|c| c.is_ascii_digit() || c.is_ascii_lowercase()) && *e == 2) {
            out.push_str(&rest[1..end]);
            rest = &rest[end + 1..];
        }
    }
    out.push_str(rest);
    out
}
