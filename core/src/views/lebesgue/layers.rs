//! 層の積み重ね（文書 28 の 2.7・RL7）: $G(t)=\mu(\{f>t\})$ を、$t$ の式にする。$y=\mu(\{f>x\})$ の曲線・関数の行 $G(t)=\ldots$・
//! $\int_0^\infty\mu(\{f>t\})\,dt$ のどれも、同じ式から出る。
//!
//! 数直線の $f$ を、連続で上がるだけ・下がるだけの区間に分ける（`darboux/shape.rs`）。区間 $(a,b)$ で上がるなら、$f>t$ の所は
//! $(f^{-1}(t),b)$。逆関数は、外側から順にほどける式（$\sqrt t$・$\ln t$）ならその式、ほどけなければ $f(u)=t$ を点ごとに数で解く節
//! （`relation/implicit.rs`）。平らな所と点の重みは、$t$ がその値を越えたときに跳ぶ段になる。分けきれない所があれば、誤りにする

use super::super::exprs::{self, mul, num, sub, total, var};
use super::super::mass::{pulled, Kind, Mass, Measure, Meter, Part, LISTED};
use super::super::sets::{Sets, UNKNOWN};
use super::{almost, put_coords, uses_coords, Ask};
use crate::expand::Expander;
use crate::functions::Func;
use crate::parser::{Expr, Formula, Rel, SetE};
use crate::relation::implicit;
use crate::views::darboux::shape::{rises, shape, tiny};

/// 端がこれより遠ければ ∞ とみなす
const FAR: f64 = crate::line_set::image::FAR;

/// 集合 $\{u\in A\mid f(u)\mathrel{r}c\}$ の読み取り
pub(in crate::views::measure) struct Level {
    pub f: Expr,
    /// 点の文字
    pub v: String,
    pub on: SetE,
    pub r: Rel,
    /// 動く高さの式
    pub c: Expr,
}

/// 決まっていない文字（スライダーでも定義でも点の文字でもない）を使う式か
fn free(x: &mut Expander, e: &Expr, point: &str) -> bool {
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    let known = |n: &str| n == point || x.params.contains_key(n) || x.defs.get(n).is_some() || x.defs.views.get(n).is_some() || crate::expand::is_set_name(n) || n.starts_with("one_");
    names.iter().any(|n| !known(n))
}

/// 高さの動く集合か（ほかの集合は `None`）
pub(in crate::views::measure) fn read(x: &mut Expander, s: &SetE) -> Option<Level> {
    let SetE::Builder { point: Expr::Var(v), cond } = s else { return None };
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let (moving, rest): (Vec<Formula>, Vec<Formula>) = parts.into_iter().partition(|f| {
        let mut names = Vec::new();
        f.collect_vars(&mut names);
        names.iter().any(|n| free(x, &var(n), v))
    });
    let [Formula::Chain(c)] = moving.as_slice() else { return None };
    let ([a, b], [r]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    // 片方が点だけの式、もう片方が高さだけの式
    let level = |x: &mut Expander, e: &Expr| !e.uses_var(v) && free(x, e, v);
    let (f, r, c) = if level(x, b) && !free(x, a, v) {
        (a.clone(), *r, b.clone())
    } else if level(x, a) && !free(x, b, v) {
        (b.clone(), exprs::turned(*r), a.clone())
    } else {
        return None;
    };
    if r == Rel::Eq {
        return None;
    }
    let on = match rest.as_slice() {
        [] => SetE::Numbers('ℝ'),
        [Formula::In(Expr::Var(p), s)] if p == v => s.clone(),
        _ => SetE::Builder { point: var(v), cond: Box::new(Formula::And(rest)) },
    };
    Some(Level { f, v: v.clone(), on, r, c })
}

/// 高さの動く集合の大きさ $\mu(\{u\in A\mid f(u)>c\})$ を、$c$ の式に。高さの動かない集合なら `None`（今までの数の計算へ）
pub(in crate::views::measure) fn moving(x: &mut Expander, m: &Measure, s: &SetE) -> Option<Result<Expr, String>> {
    let l = read(x, s)?;
    let made = |x: &mut Expander| -> Result<Expr, String> {
        let q = Ask::of(x, &l.f, &l.v, &l.on, m.clone())?;
        if q.dim != 1 {
            return Err(format!("{UNKNOWN}（高さの動く集合の大きさは、数直線の関数だけ曲線にできます）"));
        }
        let c = x.scalar(&l.c)?;
        let terms = parts(x, &q.measure, &q.on, &q.f, l.r, &c)?;
        x.scalar(&total(terms))
    };
    Some(made(x))
}

/// 高さを決めた集合 $\{f\mathrel rt\}$ の大きさ。条件を解いて決まらなければ、連続な区間に分けて
pub(super) fn level(x: &mut Expander, q: &Ask, r: Rel, t: &Expr) -> Result<Mass, String> {
    q.level(x, r, t).or_else(|e| apart(x, q, r, t).ok_or(e))
}

fn apart(x: &mut Expander, q: &Ask, r: Rel, t: &Expr) -> Option<Mass> {
    if q.dim != 1 {
        return None;
    }
    let c = num(exprs::value(t, x.params)?);
    let e = parts(x, &q.measure, &q.on, &q.f, r, &c).and_then(|v| x.scalar(&total(v))).ok()?;
    exprs::value(&e, x.params).map(|v| Mass { expr: num(v), value: v, exact: false, notes: Vec::new() })
}

/// 場合分け: `[(余白, 狭い不等号か)…] → 値` の並びと、ほかの値
pub(in crate::views::measure) fn cases(list: Vec<(Vec<(Expr, bool)>, Expr)>, other: Expr) -> Expr {
    let mut args = Vec::new();
    for (margins, value) in list {
        let bits = margins.iter().enumerate().fold(0u32, |b, (j, m)| b | u32::from(m.1) << j);
        args.extend([num(margins.len() as f64), num(f64::from(bits))]);
        args.extend(margins.into_iter().map(|m| m.0));
        args.push(value);
    }
    args.extend([num(0.0), num(0.0), other]);
    Expr::Call(Func::Piece, args)
}

/// 値 `v` の所が入るかの段: $v\mathrel rc$ なら `size`、そうでなければ 0
fn step(v: Expr, r: Rel, c: &Expr, size: Expr) -> Expr {
    let (margin, open) = match r {
        Rel::Gt => (sub(v, c.clone()), true),
        Rel::Ge => (sub(v, c.clone()), false),
        Rel::Lt => (sub(c.clone(), v), true),
        _ => (sub(c.clone(), v), false),
    };
    cases(vec![(vec![(margin, open)], size)], num(0.0))
}

/// 測度の部分ごとの項
pub(in crate::views::measure) fn parts(x: &mut Expander, m: &Measure, on: &SetE, f: &Expr, r: Rel, c: &Expr) -> Result<Vec<Expr>, String> {
    let mut out = Vec::new();
    for p in &m.parts {
        let on = match &p.on {
            Some(o) => SetE::Inter(Box::new(o.clone()), Box::new(on.clone())),
            None => on.clone(),
        };
        let own = match &p.kind {
            Kind::Density(g) => dense(x, g, &on, f, r, c)?,
            Kind::Point(at) => {
                if !(Meter { x }).inside(at, &on)? {
                    continue;
                }
                vec![step((Meter { x }).value_at(f, at)?.expr, r, c, num(1.0))]
            }
            Kind::Points { n, from, to: Some(to), weight, at } if to - from < LISTED => {
                let mut terms = Vec::new();
                for k in *from..=*to {
                    let k = num(k as f64);
                    let place: Vec<Expr> = at.iter().map(|a| exprs::put(a, n, &k)).collect();
                    if (Meter { x }).inside(&place, &on)? {
                        terms.push(step((Meter { x }).value_at(f, &place)?.expr, r, c, exprs::put(weight, n, &k)));
                    }
                }
                terms
            }
            Kind::Count => {
                let points = super::super::capacity::points(x, &on)
                    .ok_or_else(|| format!("{UNKNOWN}（高さの動く集合の個数は、有限集合の上だけ曲線にできます）"))?;
                points.into_iter().map(|p| Ok(step((Meter { x }).value_at(f, &[p])?.expr, r, c, num(1.0)))).collect::<Result<_, String>>()?
            }
            Kind::Cdf { ends, size, .. } => {
                let parts: Vec<Part> = super::steps::of_cdf(&mut Meter { x }, ends, size, &on)?;
                self::parts(x, &Measure { parts, assumed: None }, &on, f, r, c)?
            }
            Kind::Increment { name, f: g, weight } => {
                let low = super::super::increment::parts(&mut Meter { x }, name, g, weight, &on)?;
                self::parts(x, &Measure { parts: low.parts, assumed: None }, &on, f, r, c)?
            }
            Kind::Image { map, of } => {
                let k = of.dim().max(1);
                if k != 1 {
                    return Err(format!("{UNKNOWN}（平面の測度を写した測度は、まだ曲線にできません）"));
                }
                self::parts(x, of, &pulled(map, &on, k), &put_coords(f, map), r, c)?
            }
            _ => return Err(format!("{UNKNOWN}（番号の終わらない点の重み・積の測度は、まだ曲線にできません）")),
        };
        out.push(mul(p.scale.clone(), total(own)));
    }
    Ok(out)
}

/// 密度 g の部分
fn dense(x: &mut Expander, g: &Expr, on: &SetE, f: &Expr, r: Rel, c: &Expr) -> Result<Vec<Expr>, String> {
    let e = x.scalar(&almost(x, f, 1)?)?;
    let sets = Sets::new(x.params);
    if sets.countable(on) {
        return Ok(Vec::new());
    }
    let classes = sets.line(on).ok_or_else(|| sets.unknown(on))?;
    sets.learn(on);
    let mut out = Vec::new();
    // 区間 (a, b) の大きさ（端は式）
    let size = |a: Expr, b: Expr| {
        if !uses_coords(g, 1) {
            return mul(g.clone(), sub(b, a));
        }
        let u = "layervar";
        Expr::Binder { op: "int".into(), var: u.into(), args: vec![a, b], body: Box::new(exprs::put(g, "x", &var(u))) }
    };
    let up = matches!(r, Rel::Gt | Rel::Ge);
    for s in classes.irrational.spans.iter().filter(|s| s.hi > s.lo) {
        let end = |v: f64| if v.abs() >= FAR { num(v.signum() * f64::INFINITY) } else if v == s.lo || v == s.hi { sets.end(v).0 } else { num(v) };
        let endless = |a: f64, b: f64| a.abs() >= FAR || b.abs() >= FAR;
        let whole = |a: f64, b: f64| if endless(a, b) && !uses_coords(g, 1) { num(f64::INFINITY) } else { size(end(a), end(b)) };
        if !uses_coords(&e, 1) {
            out.push(step(e.clone(), r, c, whole(s.lo, s.hi)));
            continue;
        }
        let (lo, hi) = (s.lo.max(-FAR), s.hi.min(FAR));
        let form = shape(&e, "x", x.params, lo, hi)?;
        if !form.holes.is_empty() {
            return Err(format!("関数の値の無い所があります（x = {} の近く）", super::super::short(form.holes[0].0)));
        }
        if !form.complete() {
            return Err(format!("{UNKNOWN}（関数を、上がるだけ・下がるだけの区間に分けきれません）"));
        }
        for gap in &form.gaps {
            let near = if endless(gap.a, gap.b) { 10.0 } else { 10f64.max(2.0 * gap.a.abs()).max(2.0 * gap.b.abs()) };
            let (runs, stuck) = rises(gap, "x", x.params, near);
            if !stuck.is_empty() {
                return Err(format!("{UNKNOWN}（関数を、上がるだけ・下がるだけの区間に分けきれません）"));
            }
            for run in runs {
                let (from, to) = (tiny(run.from, 1.0), tiny(run.to, 1.0));
                let all = whole(run.a, run.b);
                if from == to {
                    let v = if run.from == run.to && !uses_coords(&gap.e, 1) { gap.e.clone() } else { num(from) };
                    out.push(step(v, r, c, all));
                    continue;
                }
                let back = inverse(x, &gap.e, c, run.a, run.b)?;
                // f > c の所は、上がるなら右、下がるなら左（f < c は逆）
                let part = if (to > from) == up { size(back, end(run.b)) } else { size(end(run.a), back) };
                let (low, high) = (num(from.min(to)), num(from.max(to)));
                let (first, last) = if up { (all, num(0.0)) } else { (num(0.0), all) };
                out.push(cases(vec![(vec![(sub(low, c.clone()), false)], first), (vec![(sub(high, c.clone()), true)], part)], last));
            }
        }
    }
    Ok(out)
}

/// 2 次式 $e(x)=ax^2+bx+c_0$ の、$e(x)=c$ の解 2 つの式（c は文字 `name`）
fn quadratic(x: &Expander, e: &Expr, name: &str) -> Option<[Expr; 2]> {
    let first = crate::diff::diff(e, "x").ok()?;
    let second = crate::diff::diff(&first, "x").ok()?;
    let third = crate::diff::diff(&second, "x").ok()?;
    let zero = |e: &Expr| !e.uses_var("x") && exprs::value(e, x.params) == Some(0.0);
    let at = |e: &Expr| exprs::value(&exprs::put(e, "x", &num(0.0)), x.params).filter(|v| v.is_finite());
    if !zero(&third) && !exprs::is_zero(&third, "x", x.params) {
        return None;
    }
    let (a, b, c) = (at(&second)? / 2.0, at(&first)?, at(e)?);
    // 係数が短く書ける数のときだけ（丸めた数で「厳密」と言わない）
    if a == 0.0 || [a, b, c].iter().any(|v| super::rounded(&super::exactly(*v))) {
        return None;
    }
    let [a, b, c] = [a, b, c].map(super::exactly);
    let inside = sub(mul(b.clone(), b.clone()), mul(mul(num(4.0), a.clone()), sub(c, var(name))));
    let root = Expr::Call(Func::Sqrt, vec![inside]);
    let below = mul(num(2.0), a);
    let side = |s: f64| exprs::div(exprs::add(mul(num(-1.0), b.clone()), mul(num(s), root.clone())), below.clone());
    Some([side(1.0), side(-1.0)])
}

/// 単調な区間 $(a,b)$ の上の、$e(u)=c$ の解 $u$ の式
fn inverse(x: &Expander, e: &Expr, c: &Expr, a: f64, b: f64) -> Result<Expr, String> {
    let mid = match (a > -FAR, b < FAR) {
        (true, true) => 0.5 * (a + b),
        (true, false) => a + 1.0,
        (false, true) => b - 1.0,
        _ => 0.0,
    };
    let near = |k: f64| if a > -FAR && b < FAR { a + (b - a) * k } else if a > -FAR { a + 4.0 * k } else if b < FAR { b - 4.0 * k } else { 8.0 * k - 4.0 };
    let name = "layerlevel";
    let ks = [0.07, 0.31, 0.5, 0.77, 0.94].map(near);
    let fits = |u: &Expr| {
        // 値を戻すと、もとの点になるか
        let Some(v) = exprs::values(e, "x", &ks, x.params) else { return false };
        exprs::values(u, name, &v, x.params).is_some_and(|w| w.iter().zip(&ks).all(|(w, k)| (w - k).abs() <= 1e-7 * (1.0 + k.abs())))
    };
    let made = exprs::undone(e, var(name), "x", mid, x.params).filter(|u| fits(u)).or_else(|| quadratic(x, e, name).into_iter().flatten().find(|u| fits(u)));
    if let Some(u) = made {
        return Ok(exprs::put(&u, name, c));
    }
    let far = |v: f64| if v.abs() >= FAR { v.signum() * f64::INFINITY } else { v };
    let body = sub(exprs::put(e, "x", &var(implicit::VAR)), c.clone());
    Ok(Expr::Binder { op: implicit::OP.into(), var: implicit::VAR.into(), args: vec![num(far(a)), num(far(b))], body: Box::new(body) })
}
