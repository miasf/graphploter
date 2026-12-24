//! $\lVert f\rVert_{L^p(\mu)}$・$\operatorname{ess\,sup}f$・$\operatorname{ess\,inf}f$（文書 28 の 2.7a）。
//!
//! ess sup は $\mu(\{f>t\})>0$ となる t の上限。密度の所は、測度 0 の点を除いた式の、開いた区間の上の上限（[`reach_over`]）を候補にして、
//! その少し下を本当に超える所の大きさを確かめる（$\lfloor x\rfloor$ の右の端のように、1 点だけで取る値は落ちる）。落ちたら t を半分ずつ狭める

use super::super::exprs::{self, div, num};
use super::super::mass::{Kind, Mass, Measure, Meter, Part, COORDS, LISTED};
use super::super::sets::{Classes, Sets, UNKNOWN};
use super::super::{set_of, short};
use super::integral::cut;
use super::{almost, exactly, put_coords, simple, Ask};
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::parser::{Expr, Rel, SetE};
use crate::views::choice::reach::{reach_in, reach_over};

const INF: f64 = f64::INFINITY;

/// ノルム・本質的な上限の、関数・範囲・測度
fn ask(x: &mut Expander, f: &Expr, on: Option<&SetE>, m: Option<&Expr>) -> Result<Ask, String> {
    let measure = match m {
        Some(m) => super::super::measure_value(x, m)?,
        None => Measure::lebesgue(),
    };
    let mut vars = Vec::new();
    f.collect_vars(&mut vars);
    // 1 変数の式の文字（t の式でもよい）
    let free: Vec<&String> = vars.iter().filter(|v| !x.params.contains_key(*v) && x.defs.get(v).is_none() && !v.starts_with("one_")).collect();
    let v = if let [one] = free.as_slice() { (*one).clone() } else { "x".into() };
    let v = if COORDS.contains(&v.as_str()) || crate::expand::function_arity(&v).is_some() { "x".to_string() } else { v };
    Ask::of(x, f, &v, on.unwrap_or(&SetE::Numbers('ℝ')), measure)
}

/// 命令 `lpnorm`・`lpnormon`・`esssup`・`essinf` の値
pub(in crate::views::measure) fn mass(x: &mut Expander, op: &str, args: &[Expr]) -> Result<Mass, String> {
    match op {
        "esssup" | "essinf" => {
            let (Some(f), on) = (args.first(), args.get(1).and_then(set_of)) else { return Err("内部エラー: ess sup の形".into()) };
            let q = ask(x, f, on, None)?;
            essential(x, &q, op == "esssup")
        }
        _ => {
            let [f, p, rest @ ..] = args else { return Err("内部エラー: ノルムの形".into()) };
            if let Some(m) = listed(x, f, p)? {
                return Ok(m);
            }
            let (on, m) = if op == "lpnormon" { (rest.first().and_then(set_of), None) } else { (None, rest.first()) };
            let q = ask(x, f, on, m)?;
            norm(x, &q, p)
        }
    }
}

fn power(x: &mut Expander, p: &Expr) -> Result<(Expr, f64), String> {
    let p = x.scalar(p)?;
    if p.infinity_sign() == Some(1) {
        return Ok((p, INF));
    }
    if let Some(e) = crate::eval::param_error_in(&p, &[], x.params) {
        return Err(e);
    }
    let v = exprs::value(&p, x.params).unwrap_or(f64::NAN);
    if !(v > 0.0) {
        return Err("ノルムの p は、正の数か ∞ にしてください".into());
    }
    Ok((p, v))
}

fn root(m: Mass, p: &Expr, v: f64) -> Mass {
    if m.value.is_infinite() || m.value == 0.0 || v == 1.0 {
        return m;
    }
    let expr = if v == 2.0 { exprs::call(Func::Sqrt, m.expr) } else { exprs::pow(m.expr, div(num(1.0), p.clone())) };
    Mass { expr, value: m.value.powf(1.0 / v), ..m }
}

const BELOW_ONE: &str = "p < 1 なので、三角不等式が成り立たず、ノルムではありません";

/// 数の並び・ベクトルの p ノルム（関数なら `None`）
fn listed(x: &mut Expander, f: &Expr, p: &Expr) -> Result<Option<Mass>, String> {
    let items = match crate::expand::isolated(|| Expander::new(x.defs, x.params).val(f)) {
        Ok(Val::S(Expr::Tuple(v) | Expr::List(v, ..))) => v,
        _ => return Ok(None),
    };
    x.val(f)?;
    let (p, v) = power(x, p)?;
    let sizes: Vec<Expr> = items.iter().map(|e| exprs::call(Func::Abs, e.clone())).collect();
    if let Some(e) = sizes.iter().find_map(|e| crate::eval::param_error_in(e, &[], x.params)) {
        return Err(e);
    }
    let size = |e: &Expr| exprs::value(e, x.params).unwrap_or(f64::NAN);
    let sum = if v.is_infinite() { sizes.into_iter().max_by(|a, b| size(a).total_cmp(&size(b))).unwrap_or(num(0.0)) } else { exprs::total(sizes.into_iter().map(|s| if v == 1.0 { s } else { exprs::pow(s, p.clone()) }).collect()) };
    let m = (Meter { x }).mass(sum, true)?;
    let out = if v.is_infinite() { m } else { root(m, &p, v) };
    Ok(Some(if v < 1.0 { out.noted(BELOW_ONE) } else { out }))
}

pub(super) fn norm(x: &mut Expander, q: &Ask, p: &Expr) -> Result<Mass, String> {
    let (p, v) = power(x, p)?;
    let assumed = |m: Mass| match &q.measure.assumed {
        Some(name) => m.noted(format!("長さで測りました（{name} を決めていないとき）")),
        None => m,
    };
    if v.is_infinite() {
        let abs = Ask { f: exprs::call(Func::Abs, q.f.clone()), ..q.clone() };
        let mut m = essential(x, &abs, true)?;
        m.notes.insert(0, "L^∞ ノルムは |f| の ess sup".into());
        return Ok(assumed(m));
    }
    let raised = |f: Expr| if v == 1.0 { f } else { exprs::pow(f, p.clone()) };
    let zero = num(0.0);
    let sum = |x: &mut Expander, f: Expr, on: SetE| -> Result<Mass, String> { Ask { f, on, ..q.clone() }.value(x) };
    let whole = if v % 2.0 == 0.0 {
        sum(x, raised(q.f.clone()), q.on.clone())?
    } else {
        // |f|^p: 符号ごとに分けると、折れの無い式の積分になる
        let up = q.level(x, Rel::Gt, &zero);
        let down = q.level(x, Rel::Lt, &zero);
        let minus = Expr::Neg(Box::new(q.f.clone()));
        match (up, down) {
            (Ok(_), Ok(d)) if d.value == 0.0 => sum(x, raised(q.f.clone()), q.on.clone())?,
            (Ok(u), Ok(_)) if u.value == 0.0 => sum(x, raised(minus), q.on.clone())?,
            (Ok(_), Ok(_)) if q.dim == 1 && q.measure.parts.iter().all(|p| matches!(p.kind, Kind::Density(_))) => {
                let e = q.almost(x)?;
                let a = sum(x, raised(q.f.clone()), cut(&q.on, &e, Rel::Gt, &zero, 1))?;
                let b = sum(x, raised(minus), cut(&q.on, &e, Rel::Lt, &zero, 1))?;
                a.plus(b)
            }
            _ => sum(x, raised(exprs::call(Func::Abs, q.f.clone())), q.on.clone())?,
        }
    };
    let infinite = whole.value.is_infinite();
    let mut out = root(Mass { notes: whole.notes.iter().filter(|n| n.contains("有理数")).cloned().collect(), ..whole }, &p, v);
    if infinite {
        out = out.noted(format!("|f|^{} の積分が ∞ なので、L^{} に入りません", short(v), short(v)));
    }
    if v < 1.0 {
        out = out.noted(BELOW_ONE);
    }
    Ok(assumed(out))
}

/// ess sup（`up`）・ess inf と、ふつうの sup・inf との違い
pub(super) fn essential(x: &mut Expander, q: &Ask, up: bool) -> Result<Mass, String> {
    let turned = if up { q.clone() } else { Ask { f: Expr::Neg(Box::new(q.f.clone())), ..q.clone() } };
    let Some(top) = highest(x, &q.measure, &turned.on, &turned.f, q.dim)? else {
        return Err("集合の大きさが 0 なので、本質的な上限・下限はありません".into());
    };
    let back = |v: f64| if up { v } else { -v };
    let mut out = if up || top.value == 0.0 { top } else {
        let expr = match top.expr {
            Expr::Num(v) => num(-v),
            Expr::Neg(e) => *e,
            e => Expr::Neg(Box::new(e)),
        };
        Mass { expr, value: -top.value, ..top }
    };
    let (word, own) = if up { ("sup", "ess sup") } else { ("inf", "ess inf") };
    // 全部の点を見る、ふつうの上限
    let usual = if q.dim == 1 { crate::expand::isolated(|| reach_over(x, &turned.f, "x", &turned.on)).ok().map(|r| back(r.hi)) } else { None };
    if let Some(v) = usual {
        let near = (v - out.value).abs() <= 1e-6 * (1.0 + v.abs()) || v == out.value;
        out = out.noted(if near { format!("{word} と同じ値") } else { format!("{word} は {}（{own} は、測度 0 の点での値を数えない）", short(v)) });
    }
    Ok(out)
}

fn larger(a: Option<Mass>, b: Option<Mass>) -> Option<Mass> {
    match (a, b) {
        (Some(a), Some(b)) => Some(if b.value > a.value { b } else { a }),
        (a, b) => a.or(b),
    }
}

/// 測度 0 の所を除いた上限。集合の大きさが 0 なら `None`
fn highest(x: &mut Expander, m: &Measure, s: &SetE, f: &Expr, dim: usize) -> Result<Option<Mass>, String> {
    let mut out = None;
    for p in &m.parts {
        let c = (Meter { x }).mass(p.scale.clone(), true)?.value;
        if c == 0.0 {
            continue;
        }
        let on = match &p.on {
            Some(o) => SetE::Inter(Box::new(o.clone()), Box::new(s.clone())),
            None => s.clone(),
        };
        let own = match &p.kind {
            Kind::Density(g) => dense(x, g, &on, f, dim)?,
            Kind::Point(at) => {
                if (Meter { x }).inside(at, &on)? { Some((Meter { x }).value_at(f, at)?) } else { None }
            }
            Kind::Points { n, from, to, at, .. } => {
                let ranges = (Meter { x }).ranges(n, *from, *to, at, &on).ok_or_else(|| Sets::new(x.params).unknown(&on))?;
                along(x, f, n, at, &ranges)?
            }
            Kind::Count if dim == 1 => {
                let r = reach_over(x, f, "x", &on)?;
                (r.hi > -INF).then(|| found(r.hi, &[], x.params, r.proven))
            }
            Kind::Cdf { ends, size, .. } => {
                let parts = super::steps::of_cdf(&mut Meter { x }, ends, size, &on)?;
                highest(x, &Measure { parts, assumed: None }, &on, f, 1)?
            }
            Kind::Increment { name, f: g, weight } => {
                let low = super::super::increment::parts(&mut Meter { x }, name, g, weight, &on)?;
                highest(x, &Measure { parts: low.parts, assumed: None }, &on, f, 1)?
            }
            Kind::Image { map, of } => {
                let k = of.dim().max(1);
                highest(x, of, &super::super::mass::pulled(map, &on, k), &put_coords(f, map), k)?
            }
            _ => return Err(format!("{UNKNOWN}（この測度での本質的な上限）")),
        };
        out = larger(out, own);
    }
    Ok(out)
}

/// 番号の列の点での、いちばん大きい値
fn along(x: &mut Expander, f: &Expr, n: &str, at: &[Expr], ranges: &[(i64, Option<i64>)]) -> Result<Option<Mass>, String> {
    let mut out = None;
    for (a, b) in ranges {
        if let Some(b) = b.filter(|b| b - a < LISTED) {
            for k in *a..=b {
                let place: Vec<Expr> = at.iter().map(|e| exprs::put(e, n, &num(k as f64))).collect();
                out = larger(out, Some((Meter { x }).value_at(f, &place)?));
            }
            continue;
        }
        let t = put_coords(&super::generic(x, f, at.len())?, at);
        let set = SetE::Inter(Box::new(SetE::Numbers('ℤ')), Box::new(SetE::closed(num(*a as f64), num(b.map_or(INF, |b| b as f64)))));
        let r = reach_over(x, &t, n, &set)?;
        out = larger(out, Some(found(r.hi, &[], x.params, r.proven)));
    }
    Ok(out)
}

/// 上限の値を、式の候補の中から探した大きさ
fn found(v: f64, forms: &[Expr], params: &crate::eval::Params, proven: bool) -> Mass {
    // 標本で登った値は、近くの短い小数に
    let v = if proven || !v.is_finite() { v } else { crate::boundary::shortest(v - 1e-8 * (1.0 + v.abs()), v + 1e-8 * (1.0 + v.abs())) };
    let same = |e: &&Expr| exprs::value(e, params).is_some_and(|w| (w - v).abs() <= 1e-12 * (1.0 + v.abs()));
    let expr = forms.iter().find(same).cloned().unwrap_or_else(|| exactly(v));
    let exact = proven && !super::rounded(&expr);
    Mass { expr, value: v, exact, notes: Vec::new() }
}

/// 密度の所の上限
fn dense(x: &mut Expander, g: &Expr, on: &SetE, f: &Expr, dim: usize) -> Result<Option<Mass>, String> {
    let e = almost(x, f, dim)?;
    let moves = |e: &Expr| COORDS[..dim].iter().any(|n| e.uses_var(n));
    let on = if moves(g) { cut(on, g, Rel::Gt, &num(0.0), dim) } else { on.clone() };
    let one = Part { scale: num(1.0), kind: Kind::Density(num(1.0)), dim, on: None };
    if (Meter { x }).part(&one, &on, dim)?.value == 0.0 {
        return Ok(None);
    }
    if !moves(&e) {
        return (Meter { x }).mass(e, true).map(Some);
    }
    if dim > 1 {
        let r = reach_in(x, &e, &COORDS[..dim], &on)?;
        return Ok(Some(found(r.hi, &[], x.params, r.proven)));
    }
    let sets = Sets::new(x.params);
    let c = sets.line(&on).ok_or_else(|| sets.unknown(&on))?;
    // 数直線の全体の上の、周期のある関数は、1 周期だけ見る（値は全部出てくる。文書 36 の RG4）
    let c = Classes { irrational: crate::views::setmath::one_period(c.irrational, &e, "x"), ..c };
    sets.learn(&on);
    let mut best: Option<Mass> = None;
    for s in c.irrational.spans.iter().filter(|s| s.hi > s.lo) {
        let (lo, hi) = (sets.end(s.lo).0, sets.end(s.hi).0);
        let here = SetE::Interval { lo: lo.clone(), hi: hi.clone(), lo_open: true, hi_open: true };
        let r = reach_over(x, &e, "x", &here)?;
        let ends: Vec<Expr> = [&lo, &hi].iter().filter(|v| v.infinity_sign().is_none()).map(|v| simple(&exprs::put(&e, "x", v), &[], x.params)).collect();
        // 上限の少し下を、本当に超える所があるか
        let step = |v: f64| 1e-7 * (1.0 + v.abs());
        let inside = |x: &mut Expander, t: f64| -> Result<bool, String> {
            let set = cut(&here, &e, Rel::Gt, &num(t), 1);
            (Meter { x }).part(&one, &set, 1).map(|m| m.value > 0.0)
        };
        let m = if r.hi.is_infinite() {
            if r.proven || inside(x, 1e3)? { Mass::infinite() } else { return Err(format!("{UNKNOWN}（本質的に有界かどうか）")) }
        } else if inside(x, r.hi - step(r.hi)).unwrap_or(r.proven) {
            found(r.hi, &ends, x.params, r.proven)
        } else {
            // 1 点だけで取る値だった: 超える所の大きさが 0 になる境目を、半分ずつ
            let (mut p, mut q) = (if r.lo.is_finite() { r.lo } else { r.hi - 1e6 }, r.hi);
            if !inside(x, p)? && p > r.lo {
                return Err(format!("{UNKNOWN}（本質的な上限）"));
            }
            while q - p > 1e-9 * (1.0 + q.abs()) {
                let mid = 0.5 * (p + q);
                if inside(x, mid)? { p = mid } else { q = mid }
            }
            let v = crate::boundary::shortest(p - 1e-8 * (1.0 + q.abs()), q + 1e-8 * (1.0 + q.abs()));
            found(v, &ends, x.params, true)
        };
        best = larger(best, Some(m));
    }
    Ok(best)
}
