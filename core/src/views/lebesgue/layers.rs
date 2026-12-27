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

/// 端に決まっていない文字のある区間 $[0,t]$ と、交わり $\{x\mid x\le t\}\cap[-1,1]$ を、1 つの条件の並び $\{u\mid 0\le u,\ u\le t\}$ に。
/// 決まっていない文字の無い集合・ほかの形は `None`（今までの読み方へ）
pub(in crate::views::measure) fn lined(x: &mut Expander, s: &SetE) -> Option<SetE> {
    const POINT: &str = "layerpoint";
    fn moves(x: &mut Expander, s: &SetE) -> bool {
        match s {
            SetE::Interval { lo, hi, .. } => free(x, lo, POINT) || free(x, hi, POINT),
            SetE::Inter(a, b) => moves(x, a) || moves(x, b),
            SetE::Builder { point: Expr::Var(v), cond } => {
                let mut names = Vec::new();
                cond.collect_vars(&mut names);
                names.iter().any(|n| free(x, &var(n), v))
            }
            _ => false,
        }
    }
    fn conditions(s: &SetE, out: &mut Vec<Formula>) -> Option<()> {
        match s {
            SetE::Interval { lo, hi, lo_open, hi_open } => {
                let rel = |open: bool| if open { Rel::Lt } else { Rel::Le };
                let mut put = |a: &Expr, r: Rel, b: &Expr| out.push(Formula::Chain(crate::parser::Chain { exprs: vec![a.clone(), b.clone()], rels: vec![r], pos: vec![0, 0] }));
                if lo.infinity_sign().is_none() {
                    put(lo, rel(*lo_open), &var(POINT));
                }
                if hi.infinity_sign().is_none() {
                    put(&var(POINT), rel(*hi_open), hi);
                }
            }
            SetE::Inter(a, b) => {
                conditions(a, out)?;
                conditions(b, out)?;
            }
            SetE::Builder { point: Expr::Var(v), cond } => out.push(crate::logic::substitute(cond, &|n| (n == v).then(|| var(POINT)))),
            SetE::Builder { .. } => return None,
            other => out.push(Formula::In(var(POINT), other.clone())),
        }
        Some(())
    }
    if !matches!(s, SetE::Interval { .. } | SetE::Inter(..)) || !moves(x, s) || crate::logic::arity(s, &crate::expand::set_def) != Ok(1) {
        return None;
    }
    let mut parts = Vec::new();
    conditions(s, &mut parts)?;
    Some(SetE::Builder { point: var(POINT), cond: Box::new(Formula::And(parts)) })
}

/// 高さの動く集合か（ほかの集合は `None`）
pub(in crate::views::measure) fn read(x: &mut Expander, s: &SetE) -> Option<Level> {
    let (v, moving, on) = split(x, s)?;
    let [one] = moving.as_slice() else { return None };
    level_of(x, one, v, on)
}

/// 集合の条件を、決まっていない文字のあるものと、ほか（点の範囲）に分ける
fn split<'s>(x: &mut Expander, s: &'s SetE) -> Option<(&'s str, Vec<Formula>, SetE)> {
    let SetE::Builder { point: Expr::Var(v), cond } = s else { return None };
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let (moving, rest): (Vec<Formula>, Vec<Formula>) = parts.into_iter().partition(|f| {
        let mut names = Vec::new();
        f.collect_vars(&mut names);
        names.iter().any(|n| free(x, &var(n), v))
    });
    let on = match rest.as_slice() {
        [] => SetE::Numbers('ℝ'),
        [Formula::In(Expr::Var(p), s)] if p == v => s.clone(),
        _ => SetE::Builder { point: var(v), cond: Box::new(Formula::And(rest)) },
    };
    Some((v, moving, on))
}

/// 動く高さとの比べ $f(u)\mathrel rc$ 1 つ
fn level_of(x: &mut Expander, one: &Formula, v: &str, on: SetE) -> Option<Level> {
    let Formula::Chain(c) = one else { return None };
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
    Some(Level { f, v: v.into(), on, r, c })
}

/// 密度 g の部分の、$A\cap[a,b]$ の大きさ: 区間 $(p,q)$ ごとに $\int_{\max(a,p)}^{\max(a,p,\min(b,q))}g$。端 a・b の片方は無くてもよい
/// （$A$ がそちらへ限りなく続くときは誤り）
fn window(x: &mut Expander, g: &Expr, on: &SetE, a: Option<&Expr>, b: Option<&Expr>) -> Result<Vec<Expr>, String> {
    let sets = Sets::new(x.params);
    if sets.countable(on) {
        return Ok(Vec::new());
    }
    let classes = sets.line(on).ok_or_else(|| sets.unknown(on))?;
    sets.learn(on);
    let two = |f: Func, p: Expr, q: Expr| Expr::Call(f, vec![p, q]);
    let mut out = Vec::new();
    for s in classes.irrational.spans.iter().filter(|s| s.hi > s.lo) {
        let end = |moving: Option<&Expr>, fixed: f64, f: Func| match (moving, fixed.is_infinite()) {
            (Some(a), true) => Ok(a.clone()),
            (Some(a), false) => Ok(two(f, a.clone(), sets.end(fixed).0)),
            (None, false) => Ok(sets.end(fixed).0),
            (None, true) => Err(UNKNOWN.to_string()),
        };
        let (from, to) = (end(a, s.lo, Func::Max)?, end(b, s.hi, Func::Min)?);
        out.push(if uses_coords(g, 1) {
            let u = "layervar";
            Expr::Binder { op: "int".into(), var: u.into(), args: vec![from.clone(), two(Func::Max, from, to)], body: Box::new(exprs::put(g, "x", &var(u))) }
        } else {
            mul(g.clone(), two(Func::Max, num(0.0), sub(to, from)))
        });
    }
    Ok(out)
}

/// 両端の動く $A\cap[a,b]$ の大きさを、$a$・$b$ の式に。密度の部分は [`window`]、ほかは 0 の右と左に分けて、
/// $\mu(A_+\cap\{u\le b\})-\mu(A_+\cap\{u<a\})+\mu(A_-\cap\{u\ge a\})-\mu(A_-\cap\{u>b\})$（$a>b$ なら 0 以下になるので、0 と比べる）
fn between(x: &mut Expander, m: &Measure, s: &SetE) -> Option<Result<Expr, String>> {
    let (v, moving, on) = split(x, s)?;
    let [p, q] = moving.as_slice() else { return None };
    let ends = [level_of(x, p, v, on.clone())?, level_of(x, q, v, on)?];
    if ends.iter().any(|l| l.f != var(v)) {
        return None;
    }
    let lower = |l: &&Level| matches!(l.r, Rel::Gt | Rel::Ge);
    let (lo, hi) = (ends.iter().find(lower)?, ends.iter().find(|l| !lower(l))?);
    let past = |r: Rel| match r {
        Rel::Ge => Rel::Lt,
        Rel::Gt => Rel::Le,
        Rel::Le => Rel::Gt,
        _ => Rel::Ge,
    };
    let made = |x: &mut Expander| -> Result<Expr, String> {
        let (a, b) = (x.scalar(&lo.c)?, x.scalar(&hi.c)?);
        let whole = Ask::of(x, &var(v), v, &lo.on, m.clone())?;
        if whole.dim != 1 {
            return Err(format!("{UNKNOWN}（両端の動く集合の大きさは、数直線だけ曲線にできます）"));
        }
        let (dense, rest): (Vec<Part>, Vec<Part>) = whole.measure.parts.iter().cloned().partition(|p| matches!(p.kind, Kind::Density(_)));
        let mut sum = Vec::new();
        for p in dense {
            let Kind::Density(g) = &p.kind else { continue };
            let on = p.on.iter().fold(whole.on.clone(), |s, o| SetE::Inter(Box::new(o.clone()), Box::new(s)));
            sum.push(mul(p.scale.clone(), total(window(x, g, &on, Some(&a), Some(&b))?)));
        }
        if rest.is_empty() {
            return x.scalar(&total(sum));
        }
        let m = Measure { parts: rest, assumed: None };
        let half = |lo: f64, hi: f64| SetE::Interval { lo: num(lo), hi: num(hi), lo_open: lo.is_infinite(), hi_open: true };
        let mut terms = Vec::new();
        for (side, near, far) in [(half(0.0, f64::INFINITY), (hi.r, &b), (past(lo.r), &a)), (half(f64::NEG_INFINITY, 0.0), (lo.r, &a), (past(hi.r), &b))] {
            let on = SetE::Inter(Box::new(whole.on.clone()), Box::new(side));
            terms.extend(parts(x, &m, &on, &whole.f, near.0, near.1)?);
            terms.extend(parts(x, &m, &on, &whole.f, far.0, far.1)?.into_iter().map(|t| mul(num(-1.0), t)));
        }
        sum.push(Expr::Call(Func::Max, vec![num(0.0), total(terms)]));
        x.scalar(&total(sum))
    };
    Some(made(x))
}

/// 高さの動く集合の大きさ $\mu(\{u\in A\mid f(u)>c\})$ を、$c$ の式に。高さの動かない集合なら `None`（今までの数の計算へ）
pub(in crate::views::measure) fn moving(x: &mut Expander, m: &Measure, s: &SetE) -> Option<Result<Expr, String>> {
    let Some(l) = read(x, s) else { return between(x, m, s) };
    let made = |x: &mut Expander| -> Result<Expr, String> {
        let q = Ask::of(x, &l.f, &l.v, &l.on, m.clone())?;
        if q.dim != 1 {
            return Err(format!("{UNKNOWN}（高さの動く集合の大きさは、数直線の関数だけ曲線にできます）"));
        }
        let c = x.scalar(&l.c)?;
        // 点そのものの比べ u ≤ c の、変わらない密度の部分（長さ）は、端の差で
        let ends = if matches!(l.r, Rel::Gt | Rel::Ge) { (Some(&c), None) } else { (None, Some(&c)) };
        let (mut sum, mut rest) = (Vec::new(), Vec::new());
        for p in &q.measure.parts {
            let on = p.on.iter().fold(q.on.clone(), |s, o| SetE::Inter(Box::new(o.clone()), Box::new(s)));
            let size = match &p.kind {
                Kind::Density(g) if q.f == var("x") && !uses_coords(g, 1) => window(x, g, &on, ends.0, ends.1).ok(),
                _ => None,
            };
            match size {
                Some(v) => sum.push(mul(p.scale.clone(), total(v))),
                None => rest.push(p.clone()),
            }
        }
        if !rest.is_empty() {
            sum.extend(parts(x, &Measure { parts: rest, assumed: None }, &q.on, &q.f, l.r, &c)?);
        }
        x.scalar(&total(sum))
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
