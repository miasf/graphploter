//! 自己相似な測度で積む（文書 41 の CG1）。計算の芯は [`crate::selfsimilar`]。
//!
//! 書き方は 2 つで、どちらも同じ部分 [`Kind::Similar`] になる:
//!
//! - **カントール関数の増分** `dC`（`C(x)={cantor}(x)`・残す割合を変えた `{cantor}(x,r)`）。$F(x)=x^2+3C(2x-1)$ のように、なめらかな所・跳びと足して
//!   あってもよい（[`of_body`]。$dC(\alpha x+\beta)$ は、写しを $x=\frac{t-\beta}\alpha$ で移す）
//! - **測度の等式** `mu=((1)/(2))f_(*) mu+((1)/(2))g_(*) mu`（$f$, $g$ は縮む 1 次関数。[`of_equation`]）
//!
//! 写しの係数が分数で、積む関数が多項式なら厳密に、ほかは誤差の限界つきの数値で。集合の端は、点の重みが無いので、含むかどうかで値が変わらない

use super::exprs::{self, add, div, mul, num, sub, var};
use super::mass::{Kind, Mass, Measure, Meter, Part, COUNTABLE};
use super::sets::Sets;
use super::short;
use crate::eval::{Params, Program};
use crate::exact::num::{Int, Rat};
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, SetE};
use crate::selfsimilar::{integrate, Map, Nature, System};

/// 写し $S(t)=rt+b$ と重み $p$ の式（[p, r, b]）
pub type Fold = [Expr; 3];

/// テイラー展開の階数
const ORDER: usize = 8;
/// 厳密に積む多項式の次数の上限（これより高ければ、数値で）
const DEGREE: usize = 24;
/// 答えと言える、誤差の限界
const ERROR: f64 = 1e-9;

/// カントール関数が式の中にあるか
pub(super) fn uses_cantor(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|n| {
        found.set(found.get() || matches!(n, Expr::Call(Func::Cantor, a) if a.iter().any(|a| a.uses_var("x"))));
        None
    });
    found.get()
}

/// カントール関数の写し（残す割合 `r`）
fn cantor(r: Expr) -> Vec<Fold> {
    let half = || div(num(1.0), num(2.0));
    vec![[half(), r.clone(), num(0.0)], [half(), r.clone(), sub(num(1.0), r)]]
}

/// 写しを $x=\frac{t-\beta}\alpha$ で移す
fn moved(maps: Vec<Fold>, slope: &Expr, shift: &Expr) -> Vec<Fold> {
    let put = |[p, r, b]: Fold| {
        let b = div(sub(add(mul(r.clone(), shift.clone()), b), shift.clone()), slope.clone());
        [p, r, b]
    };
    maps.into_iter().map(put).collect()
}

/// 関数 `body`（変数 x）の増分を、カントール関数の部分と、残りの式に分ける。カントール関数が無ければ `None`
pub(super) fn of_body(x: &Expander, body: &Expr, name: &str) -> Result<Option<(Vec<Part>, Expr)>, String> {
    if !uses_cantor(body) {
        return Ok(None);
    }
    let mut parts = Vec::new();
    let rest = split(x.params, body, &num(1.0), name, &mut parts)
        .ok_or_else(|| format!("{name} の中のカントール関数は、c·cantor(αx + β) の和の形のときだけ、増分 d{name} で測れます"))?;
    Ok(Some((parts, rest)))
}

fn split(params: &Params, e: &Expr, c: &Expr, name: &str, out: &mut Vec<Part>) -> Option<Expr> {
    if !uses_cantor(e) {
        return Some(mul(c.clone(), e.clone()));
    }
    let minus = |c: &Expr| mul(num(-1.0), c.clone());
    let mut go = |e: &Expr, c: &Expr| split(params, e, c, name, out);
    match e {
        Expr::Neg(a) => go(a, &minus(c)),
        Expr::Bin(BinOp::Add, a, b) => Some(add(go(a, c)?, go(b, c)?)),
        Expr::Bin(BinOp::Sub, a, b) => Some(add(go(a, c)?, go(b, &minus(c))?)),
        Expr::Bin(BinOp::Mul, a, b) if !a.uses_var("x") => go(b, &mul(c.clone(), (**a).clone())),
        Expr::Bin(BinOp::Mul, a, b) if !b.uses_var("x") => go(a, &mul(c.clone(), (**b).clone())),
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var("x") => go(a, &div(c.clone(), (**b).clone())),
        Expr::Call(Func::Cantor, args) => {
            let slope = crate::diff::diff(&args[0], "x").ok().filter(|d| !d.uses_var("x"))?;
            let shift = exprs::put(&args[0], "x", &num(0.0));
            let r = args.get(1).cloned().unwrap_or(div(num(1.0), num(3.0)));
            let a = exprs::value(&slope, params).filter(|a| *a != 0.0 && !r.uses_var("x"))?;
            let kind = Kind::Similar { name: name.into(), maps: moved(cantor(r), &slope, &shift), weight: num(1.0) };
            let scale = if a > 0.0 { c.clone() } else { minus(c) };
            out.push(Part { scale, kind, dim: 1, on: None });
            Some(num(0.0))
        }
        _ => None,
    }
}

/// 自分自身を使う測度の等式 $\mu=\sum_ip_i\,(f_i)_*\mu$（$f_i$ は縮む 1 次関数）。自分を使わない式なら `None`
pub(super) fn of_equation(x: &mut Expander, name: &str, e: &Expr) -> Result<Option<Measure>, String> {
    if !mentions(e, name) {
        return Ok(None);
    }
    let wrong = || format!("{0} を使って {0} を決める式は、{0} = (1/2)f_*{0} + (1/2)g_*{0}（f, g は縮む 1 次関数、重みの和は 1）の形だけ読めます", super::shown(name));
    let mut list: Vec<(Expr, String)> = Vec::new();
    terms(e, &num(1.0), name, &mut list).ok_or_else(wrong)?;
    let mut maps: Vec<Fold> = Vec::new();
    for (p, f) in list {
        let body = match x.def_value(&f)? {
            Some(Val::Fn { arity: 1, body }) => crate::expand::apply_body(&body, &[var("x")]),
            _ => return Err(format!("写した測度 {f}_*{} の {f} は、1 変数の関数の名前にしてください", super::shown(name))),
        };
        let slope = crate::diff::diff(&body, "x").ok().filter(|d| !d.uses_var("x") && !crate::views::onesided::jumps(&body, "x")).ok_or_else(wrong)?;
        maps.push([x.scalar(&p)?, slope, exprs::put(&body, "x", &num(0.0))]);
    }
    // 重み・縮み方が合わなければ、ここで断る
    system(&maps, x.params)?;
    Ok(Some(Measure::of(Kind::Similar { name: super::shown(name), maps, weight: num(1.0) }, 1)))
}

fn mentions(e: &Expr, name: &str) -> bool {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    vars.iter().any(|v| v == name)
}

fn terms(e: &Expr, c: &Expr, name: &str, out: &mut Vec<(Expr, String)>) -> Option<()> {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            terms(a, c, name, out)?;
            terms(b, c, name, out)
        }
        Expr::Bin(BinOp::Mul, a, b) if !mentions(a, name) => terms(b, &mul(c.clone(), (**a).clone()), name, out),
        Expr::Bin(BinOp::Mul, a, b) if !mentions(b, name) => terms(a, &mul(c.clone(), (**b).clone()), name, out),
        Expr::Bin(BinOp::Div, a, b) if !mentions(b, name) => terms(a, &div(c.clone(), (**b).clone()), name, out),
        Expr::Op { op, args } => match (op.as_str(), args.as_slice()) {
            ("pushforward", [Expr::Var(f), m]) => {
                if matches!(m, Expr::Var(m) if m == name) {
                    out.push((c.clone(), f.clone()));
                    return Some(());
                }
                None
            }
            // μ ∘ f⁻¹
            ("compose", [Expr::Var(m), Expr::Bin(BinOp::Pow, f, k)]) if m == name && k.is_minus_one() => {
                let Expr::Var(f) = &**f else { return None };
                out.push((c.clone(), f.clone()));
                Some(())
            }
            _ => None,
        },
        _ => None,
    }
}

/// 写しの組の数。2 つ目は、係数が全部、丸めていない分数か
pub(super) fn system(maps: &[Fold], params: &Params) -> Result<(System, bool), String> {
    let mut exact = true;
    let mut number = |e: &Expr| -> Result<Rat, String> {
        if let Some(q) = exprs::rational(e, params) {
            return Ok(q);
        }
        exact = false;
        exprs::value(e, params).filter(|v| v.is_finite()).and_then(crate::exact::num::rat_of_literal).ok_or_else(|| "写しの重み・傾きを、数で決めてください".to_string())
    };
    let mut list = Vec::new();
    for [p, r, b] in maps {
        list.push(Map { p: number(p)?, r: number(r)?, b: number(b)? });
    }
    if !exact {
        // 丸めた重みの和を 1 にそろえる
        let all = list.iter().fold(Rat::from(Int::from(0)), |s, m| s + &m.p);
        if (all.to_f64().value() - 1.0).abs() < 1e-12 {
            list.iter_mut().for_each(|m| m.p = &m.p / &all);
        }
    }
    System::new(list).map(|s| (s, exact))
}

/// 1 点・一様な密度になる組は、点の重み・密度に直した部分
pub(super) fn plain(maps: &[Fold], weight: &Expr, params: &Params) -> Result<Option<Part>, String> {
    let (sys, exact) = system(maps, params)?;
    let (lo, hi) = (exprs::of_rat(&sys.hull.0), exprs::of_rat(&sys.hull.1));
    let (Some(lo), Some(hi)) = (lo, hi) else { return Ok(None) };
    Ok(match sys.nature() {
        Nature::Point if exact => Some(Part { scale: exprs::put(weight, "x", &lo), kind: Kind::Point(vec![lo]), dim: 1, on: None }),
        Nature::Uniform if exact => {
            let width = sub(hi.clone(), lo.clone());
            Some(Part { scale: num(1.0), kind: Kind::Density(div(weight.clone(), width)), dim: 1, on: Some(SetE::closed(lo, hi)) })
        }
        _ => None,
    })
}

/// 測度の種類の 1 行
pub(super) fn nature_note(name: &str, sys: &System) -> String {
    match sys.nature() {
        Nature::Null => format!("{name} は特異: 密度も点の重みも無く、長さ 0 の集合にのっている"),
        Nature::Skew => format!("{name} は特異: 密度も点の重みも無い（長さで測るほとんど全部の点で、密度は 0）"),
        Nature::Overlap => format!("{name} の写しが重なるので、密度があるかは決めていません"),
        Nature::Point => format!("{name} は 1 点の重み"),
        Nature::Uniform => format!("{name} は一様な密度"),
    }
}

/// x の多項式の係数（低い次数から）。多項式でなければ `None`
fn coefficients(e: &Expr) -> Option<Vec<Expr>> {
    if !e.uses_var("x") {
        return Some(vec![e.clone()]);
    }
    let times = |a: &[Expr], b: &[Expr]| -> Option<Vec<Expr>> {
        (a.len() + b.len() - 2 <= DEGREE).then(|| {
            let mut out = vec![num(0.0); a.len() + b.len() - 1];
            for (i, p) in a.iter().enumerate() {
                for (j, q) in b.iter().enumerate() {
                    out[i + j] = add(out[i + j].clone(), mul(p.clone(), q.clone()));
                }
            }
            out
        })
    };
    let join = |a: Vec<Expr>, b: Vec<Expr>, minus: bool| -> Vec<Expr> {
        let at = |v: &[Expr], k: usize| v.get(k).cloned().unwrap_or(num(0.0));
        (0..a.len().max(b.len())).map(|k| if minus { sub(at(&a, k), at(&b, k)) } else { add(at(&a, k), at(&b, k)) }).collect()
    };
    Some(match e {
        Expr::Var(_) => vec![num(0.0), num(1.0)],
        Expr::Neg(a) => coefficients(a)?.into_iter().map(|c| mul(num(-1.0), c)).collect(),
        Expr::Bin(BinOp::Add, a, b) => join(coefficients(a)?, coefficients(b)?, false),
        Expr::Bin(BinOp::Sub, a, b) => join(coefficients(a)?, coefficients(b)?, true),
        Expr::Bin(BinOp::Mul, a, b) => times(&coefficients(a)?, &coefficients(b)?)?,
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var("x") => coefficients(a)?.into_iter().map(|c| div(c, (**b).clone())).collect(),
        Expr::Bin(BinOp::Pow, a, k) => {
            let Expr::Num(k) = &**k else { return None };
            if k.fract() != 0.0 || *k < 1.0 || *k > DEGREE as f64 {
                return None;
            }
            let a = coefficients(a)?;
            (1..*k as usize).try_fold(a.clone(), |out, _| times(&out, &a))?
        }
        _ => return None,
    })
}

/// $\int_sg\,d\mu$（`g` は x の式。展開したもの）
pub(super) fn mass(meter: &mut Meter, name: &str, maps: &[Fold], g: &Expr, s: &SetE) -> Result<Mass, String> {
    let params = meter.x.params;
    let (sys, exact) = system(maps, params)?;
    let sets = Sets::new(params);
    if sets.countable(s) {
        return Ok(Mass::zero().noted(COUNTABLE.replace("長さは 0", &format!("{name} で測ると 0（点の重みが無い）"))));
    }
    let line = sets.line(s).ok_or_else(|| sets.unknown(s))?;
    sets.learn(s);
    let spans: Vec<_> = line.irrational.spans.iter().filter(|s| s.hi > s.lo).copied().collect();
    let note = nature_note(name, &sys);
    if exact {
        if let Some(m) = polynomial(meter, &sys, g, &spans, &sets)? {
            return Ok(m.noted(note));
        }
    }
    // 導関数の命令（微分できない・命令にできない階の手前まで）
    let mut e = g.clone();
    let mut list = Vec::new();
    for k in 0..=ORDER {
        match Program::compile_with(&e, &["x"], params) {
            Ok(p) if p.supports_interval() => list.push(p),
            Ok(_) | Err(_) if k > 0 => break,
            Ok(_) => return Err("自己相似な測度で積む関数は、値の範囲を挟めるもの（四則・累乗・三角・指数・対数など）にしてください".into()),
            Err(e) => return Err(e),
        }
        match crate::diff::diff(&e, "x") {
            Ok(d) if size(&d) < 4000 => e = d,
            _ => break,
        }
    }
    let ends: Vec<(f64, f64)> = spans.iter().map(|s| (s.lo, s.hi)).collect();
    let v = integrate(&sys, &list, &ends).ok_or_else(|| format!("積む関数が、{name} ののっている [{}, {}] の中で有界と言えないので、計算できません", short(sys.span().0), short(sys.span().1)))?;
    if v.error > ERROR * (1.0 + v.value.abs()) {
        return Err(format!("計算が大きすぎます（{} ± {} まで。{name} ののっている所で、積む関数が細かく動きすぎます）", short(v.value), short(v.error)));
    }
    let bound = v.error.max(1e-15);
    Ok(Mass { expr: num(v.value), value: v.value, exact: false, notes: vec![format!("自己相似の写しごとに展開した数値（誤差は {} 以下）", short(10f64.powi(bound.log10().ceil() as i32))), note] })
}

fn size(e: &Expr) -> usize {
    let n = std::cell::Cell::new(0);
    e.rewrite(&|_| {
        n.set(n.get() + 1);
        None
    });
    n.get()
}

/// 多項式の積分を厳密に。多項式でない・端が分数でない・端が戻ってこないものは `None`
fn polynomial(meter: &mut Meter, sys: &System, g: &Expr, spans: &[crate::line_set::Span], sets: &Sets) -> Result<Option<Mass>, String> {
    let Some(c) = coefficients(g) else { return Ok(None) };
    let n = c.len() - 1;
    let (lo, hi) = sys.span();
    let below = |v: f64| -> Option<Vec<Rat>> {
        // のっている所の外の端は、値を問わない
        if v < lo {
            return Some(vec![Rat::from(Int::from(0)); n + 1]);
        }
        if v > hi {
            return Some(sys.moments(n));
        }
        let (e, exact) = sets.end(v);
        sys.below(&exprs::rational(&e, meter.x.params).filter(|_| exact)?, n)
    };
    let mut all = vec![Rat::from(Int::from(0)); n + 1];
    for s in spans {
        let (Some(a), Some(b)) = (below(s.lo), below(s.hi)) else { return Ok(None) };
        all.iter_mut().zip(a.iter().zip(&b)).for_each(|(m, (a, b))| *m += b - a);
    }
    let mut out = Vec::new();
    for (c, m) in c.into_iter().zip(&all) {
        let Some(m) = exprs::of_rat(m) else { return Ok(None) };
        out.push(mul(c, m));
    }
    meter.mass(exprs::total(out), true).map(Some)
}

/// 絵に使う、短い写しの行き先（左端, 右端, 大きさ）
pub(super) fn cells(maps: &[Fold], params: &Params, width: f64) -> Vec<(f64, f64, f64)> {
    let Ok((sys, _)) = system(maps, params) else { return Vec::new() };
    let (lo, hi) = sys.span();
    let maps = sys.floats();
    let mut out = Vec::new();
    let mut stack = vec![(1.0, 1.0, 0.0)];
    while let Some((p, r, b)) = stack.pop() {
        let (a, c) = (r * lo + b, r * hi + b);
        if (c - a).abs() <= width || out.len() + stack.len() > 20_000 {
            out.push((a.min(c), a.max(c), p));
        } else {
            stack.extend(maps.iter().map(|m| (p * m[0], r * m[1], r * m[2] + b)));
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}
