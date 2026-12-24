//! 関数の増分で測る測度 $\mu_F$（文書 41 の D2・CG1）。$\mu_F((a,b])=F(b+)-F(a+)$。
//!
//! 書き方: `∫_A f dF`（`@lebint(A; {dx}; F)(f)`・`@intset((x,y),(x,y)∈A; {d_F})(f)`）、`∫_A f dF(t)`・`d⌊x⌋`・`d(x²)`（`@increment(t)(F(t))`）、
//! `{mu_F}`、測度の行 `d mu=x dF+2dx`（`mu=dF` は、今までどおり微分形式の行）。
//!
//! 測る集合が決まってから、集合を含む区間の上で 2 つに分ける（[`parts`]）:
//!
//! - **なめらかな所**: 密度 $F'(x)\,dx$（$F$ を連続な区間に分けた、区間ごとの式を微分する。[`crate::views::darboux::shape`]）
//! - **跳ぶ所**: 点の重み $F(x+)-F(x-)$（[`crate::views::onesided`]）。$F(x)$ そのものの値は使わないので、右連続でなくてよい。$F$ が下がれば負
//!
//! 終わりの無い範囲で、$c\lfloor\alpha x+\beta\rfloor$ の和が混じるときは、跳びを番号の列 $x_n=\frac{n-\beta}\alpha$ の重みにする。
//! 跳びの場所が分けきれない $F$・端や中で有界でない $F$・途中で値の無い $F$ は、理由を言って断る

use super::exprs::{self, add, div, mul, num, sub, var};
use super::mass::{Kind, Measure, Meter, Part};
use super::sets::Sets;
use super::short;
use crate::diff::diff;
use crate::eval::Params;
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, SetE};
use crate::views::darboux::shape::{shape, tiny, Node};
use crate::views::onesided;

/// 端がこれより遠ければ ∞ とみなす
const FAR: f64 = crate::line_set::image::FAR;
/// 1 つずつ書き並べる跳びの数（床の 1 次式なら、これより多いときは番号の列にする）
const LISTED: f64 = 64.0;

/// 部分に直したもの
pub(super) struct Lowered {
    pub parts: Vec<Part>,
    /// 跳びの場所と重みを、丸めずに式で書けたか
    pub exact: bool,
    pub notes: Vec<String>,
}

/// 引数 1 つの関数の名前か（増分 $dF$ と読む）
pub(super) fn is_function(x: &Expander, name: &str) -> bool {
    !x.params.contains_key(name) && !matches!(name, "x" | "y" | "z") && crate::expand::function_arity(name) == Some(1)
}

/// 関数の名前 `F` から $\mu_F$
pub(super) fn of_name(x: &mut Expander, name: &str) -> Result<Measure, String> {
    // 1/3 を 0.333… に丸めずに開く（跳びの場所を式のまま使うため）
    let body = match crate::diff::exactly(|| x.def_value(name)) {
        Ok(Some(Val::Fn { arity: 1, body })) => crate::expand::apply_body(&body, &[var("x")]),
        Err(e) if e.contains('ℚ') => return Err(format!("{name} の値が有理数かどうかで変わり、どの区間でも限りなく跳ぶので、d{name} で測れません")),
        Err(e) => return Err(e),
        _ => return Err(format!("d{name} の {name} は、1 変数の関数にしてください（{name}(x) = ⌊x⌋ のような行を足してください）")),
    };
    of_body(x, &body, name)
}

/// 増分が特異な測度になる（カントール関数を使う）関数か
pub(super) fn is_singular(x: &mut Expander, name: &str) -> bool {
    is_function(x, name) && matches!(x.def_value(name), Ok(Some(Val::Fn { arity: 1, body })) if super::selfsimilar::uses_cantor(&crate::expand::apply_body(&body, &[var("x")])))
}

/// `@increment(t)(F(t))` から
pub(super) fn of_binder(x: &mut Expander, v: &str, body: &Expr) -> Result<Measure, String> {
    if let Expr::Apply { name, primes: 0, args } = body {
        if matches!(args.as_slice(), [Expr::Var(a)] if a == v) && is_function(x, name) {
            return of_name(x, name);
        }
    }
    let at = if v == "x" { body.clone() } else { exprs::put(body, v, &var("x")) };
    let at = crate::diff::exactly(|| x.scalar(&at))?;
    of_body(x, &at, "F")
}

fn of_body(x: &mut Expander, body: &Expr, name: &str) -> Result<Measure, String> {
    if matches!(body, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }) {
        return Err(format!("d{name} の {name} は、値が数 1 つの関数にしてください"));
    }
    if let Some(e) = crate::eval::param_error_in(body, &["x"], x.params) {
        return Err(e);
    }
    super::note_sliders(body, x.params);
    if crate::expand::has_dirac(body) {
        return Err(format!("{name} にデルタ関数 δ があるので、増分 d{name} を測度にできません"));
    }
    let smooth = |f: Expr| Measure::of(Kind::Increment { name: name.into(), f, weight: num(1.0) }, 1);
    match super::selfsimilar::of_body(x, body, name)? {
        Some((parts, rest)) => {
            let own = Measure { parts, assumed: None };
            Ok(if rest.uses_var("x") { own.plus(smooth(rest)) } else { own })
        }
        None => Ok(smooth(body.clone())),
    }
}

/// 点 `v`（丸めてあってよい）の式を、床・場合分けの中身から作る。作れなければ `None`
pub(super) fn place(f: &Expr, v: f64, params: &Params) -> Option<Expr> {
    if v.fract() == 0.0 && v.abs() < 1e15 && !told(f) {
        return Some(num(v));
    }
    let found = std::cell::RefCell::new(None);
    let near = |e: &Expr| exprs::value(e, params).is_some_and(|p| (p - v).abs() <= 1e-9 * (1.0 + v.abs()));
    let set = |u: &Expr, to: Expr| {
        if found.borrow().is_none() && u.uses_var("x") {
            if let Some(e) = exprs::solve(u, &to, "x", v, params).filter(near) {
                *found.borrow_mut() = Some(e);
            }
        }
    };
    let whole = |u: &Expr, by: f64| {
        if let Some(y) = exprs::values(u, "x", &[v], params).filter(|y| y[0].is_finite()) {
            set(u, num((y[0] - by).round() + by));
        }
    };
    f.rewrite(&|n| {
        match n {
            Expr::Call(Func::Floor | Func::Ceil, a) => whole(&a[0], 0.0),
            Expr::Call(Func::Round, a) => whole(&a[0], 0.5),
            Expr::Call(Func::Mod, a) if a.len() == 2 => whole(&div(a[0].clone(), a[1].clone()), 0.0),
            Expr::Call(Func::Sign | Func::Heaviside | Func::Abs, a) => set(&a[0], num(0.0)),
            Expr::Call(Func::Min | Func::Max, a) if a.len() == 2 => set(&sub(a[0].clone(), a[1].clone()), num(0.0)),
            Expr::Call(Func::Piece, a) => {
                for m in a {
                    let m = if let Expr::Neg(m) = m { m } else { m };
                    let m = if let Expr::Call(Func::Abs, d) = m { &d[0] } else { m };
                    // 値の式も入るが、解いた点が v に当たるものだけを使う
                    set(m, num(0.0));
                }
            }
            _ => {}
        }
        None
    });
    found.into_inner()
}

/// 跳びの場所が、小数の丸めで整数に見えるだけかもしれない式か（スライダー・無理数の入った中身）
fn told(f: &Expr) -> bool {
    let mut vars = Vec::new();
    f.collect_vars(&mut vars);
    vars.iter().any(|v| v != "x")
}

/// $c\lfloor\alpha x+\beta\rfloor$（$c$, $\alpha$, $\beta$ は $x$ を使わない）
struct Stair {
    c: Expr,
    slope: Expr,
    shift: Expr,
}

/// 式を、床の 1 次式の和と、残りに分ける（$\lceil u\rceil=-\lfloor-u\rfloor$）
fn stairs(e: &Expr, c: &Expr, out: &mut Vec<Stair>) -> Option<Expr> {
    if !onesided::jumps(e, "x") {
        return Some(mul(c.clone(), e.clone()));
    }
    let minus = |c: &Expr| mul(num(-1.0), c.clone());
    match e {
        Expr::Neg(a) => stairs(a, &minus(c), out),
        Expr::Bin(BinOp::Add, a, b) => Some(add(stairs(a, c, out)?, stairs(b, c, out)?)),
        Expr::Bin(BinOp::Sub, a, b) => Some(add(stairs(a, c, out)?, stairs(b, &minus(c), out)?)),
        Expr::Bin(BinOp::Mul, a, b) if !a.uses_var("x") => stairs(b, &mul(c.clone(), (**a).clone()), out),
        Expr::Bin(BinOp::Mul, a, b) if !b.uses_var("x") => stairs(a, &mul(c.clone(), (**b).clone()), out),
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var("x") => stairs(a, &div(c.clone(), (**b).clone()), out),
        Expr::Call(f @ (Func::Floor | Func::Ceil), args) => {
            let slope = diff(&args[0], "x").ok().filter(|d| !d.uses_var("x"))?;
            let shift = exprs::put(&args[0], "x", &num(0.0));
            out.push(if *f == Func::Floor { Stair { c: c.clone(), slope, shift } } else { Stair { c: minus(c), slope: mul(num(-1.0), slope), shift: mul(num(-1.0), shift) } });
            Some(num(0.0))
        }
        // 場合分けは、残りの側で分ける
        e => (!e.uses_var("x") || !has_stair(e)).then(|| mul(c.clone(), e.clone())),
    }
}

fn has_stair(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|n| {
        found.set(found.get() || matches!(n, Expr::Call(Func::Floor | Func::Ceil | Func::Round | Func::Mod, a) if a.iter().any(|a| a.uses_var("x"))));
        None
    });
    found.get()
}

/// 階段の跳びを、番号の列の重みに
fn steps_of(s: &Stair, weight: &Expr, params: &Params) -> Result<Vec<Part>, String> {
    let slope = exprs::value(&s.slope, params).filter(|v| v.is_finite()).ok_or("床の中の傾きを、数で決めてください")?;
    if slope == 0.0 {
        return Ok(Vec::new());
    }
    let size = if slope > 0.0 { s.c.clone() } else { mul(num(-1.0), s.c.clone()) };
    let list = |n: Expr, from: i64| {
        let at = div(sub(n, s.shift.clone()), s.slope.clone());
        let weight = mul(size.clone(), exprs::put(weight, "x", &at));
        Part::new(Kind::Points { n: "k".into(), from, to: None, weight, at: vec![at] }, 1)
    };
    Ok(vec![list(var("k"), 0), list(mul(num(-1.0), var("k")), 1)])
}

/// 集合 `s` を含む区間の上の、密度と点の重み
pub(super) fn parts(meter: &mut Meter, name: &str, f: &Expr, weight: &Expr, s: &SetE) -> Result<Lowered, String> {
    let params = meter.x.params;
    let sets = Sets::new(params);
    let mut out = Lowered { parts: Vec::new(), exact: true, notes: Vec::new() };
    let Some((lo, hi)) = sets.line(s).ok_or_else(|| sets.unknown(s))?.reach() else { return Ok(out) };
    let mut f = f.clone();
    // 終わりの無い範囲・細かすぎる階段は、床の 1 次式を番号の列に
    if has_stair(&f) {
        let mut found = Vec::new();
        if let Some(rest) = stairs(&f, &num(1.0), &mut found) {
            let many = |s: &Stair| exprs::value(&s.slope, params).is_some_and(|v| v.abs() * (hi - lo) > LISTED);
            if !found.is_empty() && (hi - lo >= FAR || found.iter().any(many)) {
                for s in &found {
                    out.parts.extend(steps_of(s, weight, params)?);
                }
                f = rest;
            }
        }
    }
    let (a, b) = ((lo - 0.5).max(-FAR), (hi + 0.5).min(FAR));
    let form = shape(&f, "x", params, a, b)?;
    let touches = |u: f64, v: f64| u < hi && v > lo || (lo == hi && u < lo && v > hi);
    if let Some((u, v)) = form.unknown.iter().find(|r| r.0 <= hi && r.1 >= lo) {
        return Err(format!("{name} の跳びの場所を、[{}, {}] の中で分けきれないので、d{name} で測れません", short(*u), short(*v)));
    }
    if let Some((u, v)) = form.holes.iter().find(|r| touches(r.0, r.1)) {
        return Err(format!("{name} の値が ({}, {}) でないので、d{name} で測れません", short(*u), short(*v)));
    }
    let end = |v: f64| if v.abs() >= FAR { (num(v.signum() * f64::INFINITY), true) } else { place(&f, v, params).map_or((num(v), false), |e| (e, true)) };
    // 範囲に入らない端では、F が限りなく大きくなってもよい（ln x の (0, 1]）
    let mut outside = [false; 2];
    for (k, v) in [lo, hi].into_iter().enumerate().filter(|(_, v)| v.abs() < FAR) {
        outside[k] = !meter.inside(std::slice::from_ref(&end(v).0), s)?;
    }
    let left_out = |v: f64| outside[0] && v == lo || outside[1] && v == hi;
    for g in form.gaps.iter().filter(|g| touches(g.a, g.b)) {
        let wild = |v: Option<f64>, at: f64| v.is_some_and(f64::is_infinite) && at.abs() < FAR && at >= lo && at <= hi && !left_out(at);
        if wild(g.left, g.a) || wild(g.right, g.b) {
            let at = if wild(g.left, g.a) { g.a } else { g.b };
            return Err(format!("{name} が x = {} のそばで有界でないので、d{name} で測れません", short(at)));
        }
        let d = diff(&g.e, "x")?;
        if matches!(d, Expr::Num(v) if v == 0.0) {
            continue;
        }
        // 範囲の外まで広げて見た端は、集合のほうで切る
        let ends = [if g.a <= a { num(f64::NEG_INFINITY) } else { end(g.a).0 }, if g.b >= b { num(f64::INFINITY) } else { end(g.b).0 }];
        out.exact &= (g.a <= a || g.a < lo || end(g.a).1) && (g.b >= b || g.b > hi || end(g.b).1);
        let [l, r] = ends;
        let whole = l.infinity_sign().is_some() && r.infinity_sign().is_some();
        let on = (!whole).then_some(SetE::Interval { lo: l, hi: r, lo_open: true, hi_open: true });
        out.parts.push(Part { scale: num(1.0), kind: Kind::Density(mul(weight.clone(), d)), dim: 1, on });
    }
    let (mut seen, mut left): (Vec<String>, Vec<String>) = Default::default();
    for n in form.nodes.iter().filter(|n| n.x >= lo && n.x <= hi && n.x > a && n.x < b) {
        if left_out(n.x) && [n.before, n.after].iter().any(|v| v.is_none_or(f64::is_infinite)) {
            continue;
        }
        let Some((size, value, exact)) = jump(name, &f, n, params, &mut out.notes)? else { continue };
        let (at, sure) = end(n.x);
        out.exact &= exact && sure;
        // 端の跳びは、範囲に入るかどうかで値が変わるので、行の下に言う
        if meter.inside(std::slice::from_ref(&at), s)? {
            seen.push(short(n.x));
        } else if n.x == lo || n.x == hi {
            left.push(format!("x = {} の跳び {}", short(n.x), short(value)));
        }
        out.parts.push(Part { scale: mul(size, exprs::put(weight, "x", &at)), kind: Kind::Point(vec![at]), dim: 1, on: None });
    }
    let smooth = out.parts.iter().any(|p| matches!(p.kind, Kind::Density(_)));
    let listed = out.parts.iter().any(|p| matches!(p.kind, Kind::Points { .. }));
    let shown = if seen.len() > 6 { format!("x = {}, …, {}（{} 個）", seen[..3].join(", "), seen[seen.len() - 1], seen.len()) } else { format!("x = {}", seen.join(", ")) };
    let jumps = match (seen.is_empty(), listed) {
        (true, false) => String::new(),
        (true, true) => format!("番号の列で並ぶ点の、跳びの重み {name}(x+) − {name}(x−)"),
        _ => format!("{shown} の跳びの重み {name}(x+) − {name}(x−)"),
    };
    let mut note = match (smooth, jumps.is_empty()) {
        (true, true) => format!("d{name} = {name}′(x) dx で測りました"),
        (true, false) => format!("d{name} で測りました: {name}′(x) dx と、{jumps}"),
        (false, false) => format!("d{name} で測りました: {jumps}"),
        (false, true) => format!("d{name} で測りました（範囲の中で {name} は動かない）"),
    };
    if !left.is_empty() {
        note.push_str(&format!("。範囲に入らない端の {} は数えない", left.join("・")));
    }
    out.notes.insert(0, note);
    Ok(out)
}

/// 点での跳び $F(x+)-F(x-)$ の式・値・丸めずに書けたか。跳ばなければ `None`
fn jump(name: &str, f: &Expr, n: &Node, params: &Params, notes: &mut Vec<String>) -> Result<Option<(Expr, f64, bool)>, String> {
    let finite = |v: Option<f64>| v.filter(|v| v.is_finite());
    // 片側に F の値が無い端（√x の 0）は、F がそのまま続くとみなす
    let (before, after, hole) = match (finite(n.before), finite(n.after)) {
        (Some(a), Some(b)) => (a, b, None),
        (None, Some(b)) if n.before.is_none() => (n.v.unwrap_or(b), b, Some("左")),
        (Some(a), None) if n.after.is_none() => (a, n.v.unwrap_or(a), Some("右")),
        _ => return Err(format!("x = {} の前後の {name} の値を決められないので、d{name} で測れません", short(n.x))),
    };
    if let Some(side) = hole {
        notes.push(format!("x = {} の{side}側に {name} の値が無いので、{name}({}) のまま続くとみなした", short(n.x), short(n.x)));
    }
    let value = tiny(after - before, after.abs().max(before.abs()));
    let at = place(f, n.x, params).unwrap_or(num(n.x));
    let side = |right: bool| if hole == Some(if right { "右" } else { "左" }) { onesided::settled(&exprs::put(f, "x", &at), params).ok_or(String::new()) } else { onesided::at_number(f, "x", &at, right, params) };
    if value == 0.0 {
        return Ok(None);
    }
    if let (Ok(p), Ok(q)) = (side(true), side(false)) {
        let size = crate::diff::sub(p, q);
        // 標本で見た跳びと合うときだけ、式を使う
        if exprs::value(&size, params).is_some_and(|v| (v - value).abs() <= 1e-7 * (1.0 + value.abs())) {
            return Ok(Some((size, value, true)));
        }
    }
    Ok(Some((num(value), value, false)))
}
