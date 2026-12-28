//! 写した測度 $f_*\mu$（$\mu$ は密度を持つ測度）の、式のままの密度と点の重み。
//!
//! 動く範囲を、$f$ の折れ目・跳び・$f'=0$ の点で分ける。その間では $f$ は一定（点の重み $\mu(\text{区間})$）か単調で、単調な所の密度は
//! $\dfrac{g(x)}{\lvert f'(x)\rvert}$（$y=f(x)$）。折れ目を全部は求められない式（$\sin$ の終わりの無い範囲など）は None を返し、今までの見積もりのまま

use std::cell::RefCell;
use std::rc::Rc;

use super::sheet::{engine, value};
use super::{margins, zeros, End, Said, Search};
use crate::eval::Params;
use crate::exact::circle::uses;
use crate::exact::commands::expand;
use crate::exact::diff::{diff, subst_checked};
use crate::exact::limit::{limit, Lim, Point};
use crate::exact::term::{add, div, mul, sub, Term};
use crate::exact::{solve, vanish};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Expr, Tok};
use crate::views::measure::{spans, Kind, Measure};

/// 1 本の曲線の点の数
const SAMPLES: usize = 600;

/// 単調な所
struct Branch {
    from: f64,
    to: f64,
    map: Term,
    slope: Term,
    weight: Term,
    /// 値の範囲（小さい方から）
    ends: [(f64, Option<Term>); 2],
    /// 密度を、値 y の式（文字は x）で書いたもの
    density: Option<Term>,
}

/// 点の重み 1 つ（場所と大きさ）
type Weighted = (Term, Term);

pub(in crate::views) struct Flat {
    branches: Vec<Branch>,
    points: Vec<Weighted>,
    params: Params,
}

fn exact(e: &Expr, params: &Params) -> Option<Term> {
    let (t, a) = vanish::expr_with(e, params, &[]).ok()?;
    let t = vanish::at_sliders(&t, params)?;
    Some(vanish::simple(&expand(&t), &a))
}

/// 点 `at` の近くの、段差・絶対値・場合分けを決めた式
fn settled(e: &Expr, at: f64, params: &Params) -> Option<Expr> {
    let of = |e: &Expr| -> Option<f64> { crate::expand::numbers(&[e.substitute(&|v| (v == "x").then(|| Expr::Num(at)))], params).map(|v| v[0]).filter(|v| v.is_finite()) };
    let lost = std::cell::Cell::new(false);
    let out = e.rewrite(&|n| {
        let Expr::Call(f, a) = n else { return None };
        if !n.uses_var("x") {
            return None;
        }
        let inner = |k: usize| settled(&a[k], at, params);
        let new = match f {
            Func::Floor | Func::Ceil | Func::Sign | Func::Heaviside | Func::Round => of(n).map(Expr::Num),
            Func::Abs => of(&a[0]).and_then(|v| inner(0).map(|u| if v < 0.0 { Expr::Neg(Box::new(u)) } else { u })),
            Func::Max | Func::Min => {
                let v: Option<Vec<f64>> = a.iter().map(of).collect();
                v.and_then(|v| {
                    let best = (0..v.len()).reduce(|p, q| if (v[q] > v[p]) == (*f == Func::Max) { q } else { p })?;
                    inner(best)
                })
            }
            // 値が同じになる枝を選ぶ（この区間では、選ぶ枝は変わらない）
            Func::Piece => of(n).and_then(|v| {
                let same: Vec<&Expr> = a.iter().filter(|b| of(b).is_some_and(|w| (w - v).abs() <= 1e-12 * (1.0 + v.abs()))).collect();
                let near = |b: &&&Expr| {
                    let step = 1e-4 * (1.0 + at.abs());
                    let go = |e: &Expr| crate::expand::numbers(&[e.substitute(&|v| (v == "x").then(|| Expr::Num(at + step)))], params).map(|v| v[0]);
                    go(b).zip(go(n)).is_some_and(|(p, q)| (p - q).abs() <= 1e-10 * (1.0 + q.abs()))
                };
                same.iter().find(near).and_then(|b| settled(b, at, params))
            }),
            _ => return None,
        };
        if new.is_none() {
            lost.set(true);
        }
        new.or(Some(Expr::Num(0.0)))
    });
    (!lost.get()).then_some(out)
}

/// 端: 小数と、式（±∞ なら None）
#[derive(Clone)]
struct Edge {
    at: f64,
    term: Option<Term>,
}

/// 範囲の中の、式 `us` が 0 になる点。全部は求められなければ None
fn cuts(us: &[Term], a: &Edge, b: &Edge) -> Option<Vec<Edge>> {
    let mut found = Search { spots: Vec::new(), all: true };
    // 積は因子ごとに。負のべきは 0 にならず、正のべきは底が 0 の所
    fn factors(u: &Term, out: &mut Vec<Term>) {
        use crate::exact::num;
        match u {
            Term::Mul(v) => v.iter().for_each(|f| factors(f, out)),
            Term::Pow(b, e) if e.as_rat().is_some() => {
                if e.as_rat().is_some_and(|r| num::sign(r) > 0) {
                    factors(b, out);
                }
            }
            Term::Pow(b, _) if crate::exact::term::is_positive_number(b) => {}
            u if uses(u, "x") => out.push(u.clone()),
            _ => {}
        }
    }
    let mut parts = Vec::new();
    us.iter().for_each(|u| factors(u, &mut parts));
    for u in &parts {
        zeros(u, "x", (End { at: a.at, closed: false }, End { at: b.at, closed: false }), &mut found)?;
    }
    if !found.all {
        return None;
    }
    let mut v: Vec<Edge> = found.spots.into_iter().map(|s| Edge { at: s.at, term: Some(s.term) }).collect();
    v.sort_by(|p, q| p.at.total_cmp(&q.at));
    Some(v)
}

/// 間の点（片方・両方が ±∞ でもよい）
fn between(a: f64, b: f64, s: f64) -> f64 {
    match (a.is_finite(), b.is_finite()) {
        (true, true) => a + (b - a) * 0.5 * (1.0 - (std::f64::consts::PI * s).cos()),
        (true, false) => a + s * s / (1.0 - s),
        (false, true) => b - (1.0 - s) * (1.0 - s) / s,
        _ => (std::f64::consts::PI * (s - 0.5)).tan(),
    }
}

/// $y=f(x)$ の逆の枝を求めて、密度を y の式に
fn inverted(map: &Term, slope: &Term, g: &Term, from: f64, to: f64) -> Option<Term> {
    let budget = crate::exact::Budget::new(200_000);
    let y = Term::Sym("y".into());
    let s = solve::solve_zero(&sub(map.clone(), y.clone()), "x", &budget, 0).map(|s| s.points).unwrap_or_default();
    let none = Params::new();
    let at = |t: &Term, n: &str, v: f64| -> Option<f64> { value(&subst_checked(t, n, &Term::Num(crate::exact::num::rat_of_literal(v)?)).ok()?, &none) };
    let probes: Vec<(f64, f64)> = [0.31, 0.5, 0.77].iter().map(|s| between(from, to, *s)).map(|x| at(map, "x", x).map(|y| (x, y))).collect::<Option<_>>()?;
    let mut roots = s;
    roots.extend(undone(map, &y));
    let branch = roots.into_iter().find(|p| probes.iter().all(|(x, y)| at(p, "y", *y).is_some_and(|v| (v - x).abs() < 1e-7 * (1.0 + x.abs()))))?;
    let up = at(slope, "x", probes[1].0)? > 0.0;
    let d = div(mul(vec![Term::int(if up { 1 } else { -1 }), g.clone()]), slope.clone());
    let d = logs(&subst_checked(&d, "x", &branch).ok()?);
    let d = vanish::simple(&expand(&d), &Default::default());
    // 書き直した式が、元の式と同じ値か
    let right = probes.iter().all(|(x, y)| {
        let own = at(g, "x", *x).zip(at(slope, "x", *x)).map(|(g, s)| g / s.abs());
        own.zip(at(&d, "y", *y)).is_some_and(|(p, q)| (p - q).abs() < 1e-7 * (1.0 + p.abs()))
    });
    right.then(|| subst_checked(&d, "y", &Term::Sym("x".into())).ok()).flatten()
}

/// 等式 `t = to`（x は `t` にだけ）を外側から順にほどいた、x の候補の全部。合う枝は、呼ぶ側が値で選ぶ
fn undone(t: &Term, to: &Term) -> Vec<Term> {
    use crate::exact::term::{call, pow, Atom};
    let inner = |a: &Term, v: Vec<Term>| v.iter().flat_map(|to| undone(a, to)).collect::<Vec<_>>();
    let minus = |t: Term| mul(vec![Term::int(-1), t]);
    if !uses(t, "x") {
        return Vec::new();
    }
    let mut out = match t {
        Term::Sym(_) => return vec![to.clone()],
        Term::Add(v) => {
            let (own, rest): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(|t| uses(t, "x"));
            if own.len() == 1 { undone(&own[0], &sub(to.clone(), add(rest))) } else { Vec::new() }
        }
        Term::Mul(v) => {
            let (own, rest): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(|t| uses(t, "x"));
            if own.len() == 1 { undone(&own[0], &div(to.clone(), mul(rest))) } else { Vec::new() }
        }
        Term::Pow(b, e) if !uses(e, "x") => {
            let root = pow(to.clone(), div(Term::one(), (**e).clone()));
            // 負の底の奇数乗は −(−y)^{1/n}
            let odd = minus(pow(minus(to.clone()), div(Term::one(), (**e).clone())));
            inner(b, vec![root.clone(), minus(root), odd])
        }
        Term::Pow(b, e) if !uses(b, "x") => {
            let ln = call(Func::Ln, vec![to.clone()]);
            inner(e, vec![if **b == Term::Atom(Atom::E) { ln } else { div(ln, call(Func::Ln, vec![(**b).clone()])) }])
        }
        Term::Fn(f, a) if a.len() == 1 => {
            let of = |f: Func| call(f, vec![to.clone()]);
            let turn = |k: i64| mul(vec![Term::int(k), Term::Atom(Atom::Pi)]);
            let v = match f {
                Func::Ln => vec![pow(Term::Atom(Atom::E), to.clone())],
                Func::Exp => vec![of(Func::Ln)],
                Func::Sqrt => vec![pow(to.clone(), Term::int(2))],
                Func::Atan => vec![of(Func::Tan)],
                Func::Tan => (-2..=2).map(|k| add(vec![of(Func::Atan), turn(k)])).collect(),
                Func::Sin => (-2..=2).flat_map(|k| [add(vec![of(Func::Asin), turn(2 * k)]), add(vec![minus(of(Func::Asin)), turn(2 * k + 1)])]).collect(),
                Func::Cos => (-2..=2).flat_map(|k| [add(vec![of(Func::Acos), turn(2 * k)]), add(vec![minus(of(Func::Acos)), turn(2 * k)])]).collect(),
                _ => Vec::new(),
            };
            inner(&a[0], v)
        }
        _ => Vec::new(),
    };
    // 2 次式
    if out.is_empty() {
        if let Some(p) = crate::exact::poly::to_poly(&expand(t), "x").filter(|p| p.0.len() == 3) {
            let c = |k: usize| Term::Num(p.0[k].clone());
            let root = pow(sub(mul(vec![c(1), c(1)]), mul(vec![Term::int(4), c(2), sub(c(0), to.clone())])), Term::rat(1, 2));
            out.extend([root.clone(), minus(root)].map(|r| div(sub(r, c(1)), mul(vec![Term::int(2), c(2)]))));
        }
    }
    out
}

/// 端での値（極限）
fn arrives(map: &Term, e: &Edge, side: i32) -> Option<(f64, Option<Term>)> {
    let p = match &e.term {
        Some(t) => Point::Finite(t.clone()),
        None if e.at > 0.0 => Point::PlusInf,
        None => Point::MinusInf,
    };
    match limit(map, "x", &p, side).ok()? {
        Lim::Value(t) => {
            let t = vanish::simple(&t, &Default::default());
            value(&t, &Params::new()).map(|v| (v, Some(t)))
        }
        Lim::PlusInf => Some((f64::INFINITY, None)),
        Lim::MinusInf => Some((f64::NEG_INFINITY, None)),
    }
}

/// 範囲の上での、式の値の上限（`None` は ∞）。折れ目・値の無い点・傾き 0 の点と端での極限を全部比べる。調べ切れなければ Err
pub(super) fn supremum(t: &Term, ends: [Option<Term>; 2], params: &Params) -> Result<Option<Term>, ()> {
    let e = crate::parser::parse(&engine(t)).map_err(|_| ())?;
    let edge = |t: &Option<Term>, far: f64| -> Result<Edge, ()> {
        match t {
            None => Ok(Edge { at: far, term: None }),
            Some(t) => Ok(Edge { at: value(t, params).ok_or(())?, term: Some(t.clone()) }),
        }
    };
    let (a, b) = (edge(&ends[0], f64::NEG_INFINITY)?, edge(&ends[1], f64::INFINITY)?);
    let mut folds = Vec::new();
    margins(&e, "x", &mut folds).map_err(|_| ())?;
    let folds = folds.iter().map(|e| exact(e, params)).collect::<Option<Vec<_>>>().ok_or(())?;
    let mut edges = vec![a.clone()];
    edges.extend(cuts(&folds, &a, &b).ok_or(())?);
    edges.push(b);
    let mut best: Option<(f64, Term)> = None;
    for w in edges.windows(2) {
        let own = settled(&e, between(w[0].at, w[1].at, 0.47), params).and_then(|e| exact(&e, params)).ok_or(())?;
        let slope = vanish::simple(&expand(&diff(&own, "x").map_err(|_| ())?), &Default::default());
        let mut at = vec![w[0].clone()];
        if !vanish::vanishes(&slope) {
            at.extend(cuts(&[slope], &w[0], &w[1]).ok_or(())?);
        }
        let last = at.len();
        at.push(w[1].clone());
        for (k, p) in at.iter().enumerate() {
            let v = if vanish::vanishes(&sub(own.clone(), Term::zero())) { Some((0.0, Some(Term::zero()))) } else { arrives(&own, p, if k == last { -1 } else { 1 }) };
            match v.ok_or(())? {
                (v, Some(t)) => {
                    if best.as_ref().is_none_or(|b| v > b.0) {
                        best = Some((v, t));
                    }
                }
                (v, None) if v > 0.0 => return Ok(None),
                _ => {}
            }
        }
    }
    best.map(|b| Some(b.1)).ok_or(())
}

/// $e^{c\ln u}=u^c$ に直す
fn logs(t: &Term) -> Term {
    use crate::exact::term::{pow, Atom};
    match t {
        Term::Add(v) => add(v.iter().map(logs).collect()),
        Term::Mul(v) => mul(v.iter().map(logs).collect()),
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => {
            let v = if let Term::Mul(v) = &**e { v.clone() } else { vec![(**e).clone()] };
            match v.iter().position(|f| matches!(f, Term::Fn(Func::Ln, _))) {
                Some(k) => {
                    let Term::Fn(_, u) = &v[k] else { return t.clone() };
                    pow(u[0].clone(), mul(v.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, f)| f.clone()).collect()))
                }
                None => t.clone(),
            }
        }
        Term::Pow(b, e) => pow(logs(b), logs(e)),
        _ => t.clone(),
    }
}

/// 数直線の密度を写した、式のままの測度
pub(in crate::views) fn flat(map: &Expr, of: &Measure, params: &Params) -> Option<Rc<Flat>> {
    thread_local! {
        // 1 枚の絵の中で、曲線・点・注が同じものを引く
        static LAST: RefCell<Option<(String, Option<Rc<Flat>>)>> = const { RefCell::new(None) };
    }
    let mut sliders: Vec<String> = params.iter().map(|(n, v)| format!("{n}={v}")).collect();
    sliders.sort();
    let key = format!("{map:?}|{of:?}|{}", sliders.join(","));
    if let Some(v) = LAST.with(|l| l.borrow().as_ref().filter(|l| l.0 == key).map(|l| l.1.clone())) {
        return v;
    }
    let v = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || flattened(map, of, params)).0.map(Rc::new);
    LAST.with(|l| *l.borrow_mut() = Some((key, v.clone())));
    v
}

fn flattened(map: &Expr, of: &Measure, params: &Params) -> Option<Flat> {
    let mut out = Flat { branches: Vec::new(), points: Vec::new(), params: params.clone() };
    for p in &of.parts {
        let Kind::Density(g) = &p.kind else { return None };
        if p.dim > 1 {
            return None;
        }
        let scale = exact(&p.scale, params)?;
        let ranges = match &p.on {
            None => vec![[Edge { at: f64::NEG_INFINITY, term: None }, Edge { at: f64::INFINITY, term: None }]],
            Some(on) => {
                let mut v = Vec::new();
                for [a, b] in spans(on, params).ok()? {
                    let edge = |e: Option<crate::views::measure::End>, far: f64| -> Option<Edge> {
                        match e {
                            None => Some(Edge { at: far, term: None }),
                            Some(e) => Some(Edge { at: e.value, term: Some(exact(&e.expr, params)?) }),
                        }
                    };
                    v.push([edge(a, f64::NEG_INFINITY)?, edge(b, f64::INFINITY)?]);
                }
                v
            }
        };
        let mut folds = Vec::new();
        margins(map, "x", &mut folds).ok()?;
        margins(g, "x", &mut folds).ok()?;
        let folds = folds.iter().map(|e| exact(e, params)).collect::<Option<Vec<_>>>()?;
        for [a, b] in ranges.into_iter().filter(|r| r[1].at > r[0].at) {
            let mut edges = vec![a.clone()];
            edges.extend(cuts(&folds, &a, &b)?);
            edges.push(b);
            for w in edges.windows(2) {
                pieces(map, g, &scale, &w[0], &w[1], params, &mut out)?;
            }
        }
    }
    Some(out)
}

/// 折れ目の無い区間
fn pieces(map: &Expr, g: &Expr, scale: &Term, a: &Edge, b: &Edge, params: &Params, out: &mut Flat) -> Option<()> {
    let mid = between(a.at, b.at, 0.47);
    let (own, g) = (exact(&settled(map, mid, params)?, params)?, exact(&settled(g, mid, params)?, params)?);
    let g = expand(&mul(vec![scale.clone(), g]));
    if g.is_zero() {
        return Some(());
    }
    let slope = vanish::simple(&expand(&diff(&own, "x").ok()?), &Default::default());
    if vanish::vanishes(&slope) {
        let end = |e: &Edge| e.term.as_ref().map_or_else(|| if e.at > 0.0 { "∞".to_string() } else { "-∞".into() }, engine);
        let size = crate::exact::evaluate_term(&format!("@int(x,{},{})({})", end(a), end(b), engine(&g)), params).ok()?.0;
        let at = vanish::simple(&own, &Default::default());
        match out.points.iter_mut().find(|p| vanish::vanishes(&sub(p.0.clone(), at.clone()))) {
            Some(p) => p.1 = expand(&add(vec![p.1.clone(), size])),
            None => out.points.push((at, size)),
        }
        return Some(());
    }
    let mut edges = vec![a.clone()];
    edges.extend(cuts(std::slice::from_ref(&slope), a, b)?);
    edges.push(b.clone());
    for w in edges.windows(2).filter(|w| w[1].at > w[0].at) {
        let (p, q) = (arrives(&own, &w[0], 1)?, arrives(&own, &w[1], -1)?);
        let ends = if p.0 <= q.0 { [p, q] } else { [q, p] };
        let density = inverted(&own, &slope, &g, w[0].at, w[1].at);
        out.branches.push(Branch { from: w[0].at, to: w[1].at, map: own.clone(), slope: slope.clone(), weight: g.clone(), ends, density });
    }
    Some(())
}

fn number(t: &Term) -> String {
    crate::exact::plain::text(t).unwrap_or_else(|| value(t, &Params::new()).map_or_else(|| "式".into(), crate::equation::format_number))
}

impl Flat {
    /// 密度の曲線（値の小さい方から）
    pub fn curves(&self, scale: f64) -> Vec<Vec<[f64; 2]>> {
        let mut out = Vec::new();
        for b in &self.branches {
            let xs: Vec<f64> = (0..=SAMPLES).map(|k| between(b.from, b.to, (k as f64).clamp(0.02, SAMPLES as f64 - 0.02) / SAMPLES as f64)).collect();
            let read = |t: &Term| -> Option<Vec<f64>> {
                let e = crate::parser::parse(&engine(t)).ok()?;
                let p = crate::eval::Program::compile_with(&e, &["x"], &self.params).ok()?;
                let mut v = vec![0.0; xs.len()];
                p.eval_batch_real(&[&xs], &mut v);
                Some(v)
            };
            let (Some(y), Some(s), Some(g)) = (read(&b.map), read(&b.slope), read(&b.weight)) else { continue };
            let mut line: Vec<[f64; 2]> = (0..xs.len()).map(|k| [y[k], scale * g[k] / s[k].abs()]).filter(|p| p[0].is_finite() && p[1].is_finite()).collect();
            line.sort_by(|p, q| p[0].total_cmp(&q[0]));
            out.push(line);
        }
        out
    }

    /// 点の重み（位置, 重み）
    pub fn atoms(&self, scale: f64) -> Vec<(f64, f64)> {
        self.points.iter().filter_map(|(a, w)| Some((value(a, &self.params)?, scale * value(w, &self.params)?))).collect()
    }

    /// 密度と点の重みの文（いつも 1 行）
    pub fn note(&self) -> String {
        let mut parts = Vec::new();
        if !self.branches.is_empty() {
            parts.push(self.densities().unwrap_or_else(|| "密度は g(x)/|f′(x)|（y = f(x) の所。もとの測度の密度が g。f の逆を y の短い式で書けません）".into()));
        }
        if !self.points.is_empty() {
            let mut v: Vec<&Weighted> = self.points.iter().collect();
            v.sort_by(|p, q| value(&p.0, &self.params).unwrap_or(0.0).total_cmp(&value(&q.0, &self.params).unwrap_or(0.0)));
            let more = if v.len() > 6 { format!("、…（全部で {} 個）", v.len()) } else { String::new() };
            parts.push(format!("点の重みは {}{more}", v.iter().take(6).map(|(a, w)| format!("{} に {}", number(a), number(w))).collect::<Vec<_>>().join("、")));
        }
        if parts.is_empty() { "写した測度は 0".into() } else { format!("写した測度の{}", parts.join("、")) }
    }

    /// 値の範囲ごとの、枝の密度の和
    fn densities(&self) -> Option<String> {
        let mut at: Vec<&(f64, Option<Term>)> = self.branches.iter().flat_map(|b| &b.ends).collect();
        at.sort_by(|p, q| p.0.total_cmp(&q.0));
        at.dedup_by(|p, q| p.0 == q.0 || (p.0 - q.0).abs() < 1e-12 * (1.0 + p.0.abs()));
        let mut out: Vec<(String, Vec<String>)> = Vec::new();
        let mut last: Option<Term> = None;
        for w in at.windows(2) {
            let mid = between(w[0].0, w[1].0, 0.5);
            let over: Vec<&Branch> = self.branches.iter().filter(|b| b.ends[0].0 < mid && mid < b.ends[1].0).collect();
            if over.is_empty() {
                last = None;
                continue;
            }
            let sum = add(over.iter().map(|b| b.density.clone()).collect::<Option<Vec<_>>>()?);
            let sum = vanish::simple(&expand(&sum), &Default::default());
            let end = |e: &(f64, Option<Term>)| e.1.as_ref().map(number);
            // 前の範囲と同じ式なら、つなぐ
            let joined = last.as_ref().is_some_and(|l| vanish::vanishes(&sub(l.clone(), sum.clone())));
            if joined {
                let own = &mut out.last_mut()?.1;
                own[1] = end(w[1]).unwrap_or_default();
            } else {
                let text = crate::views::operators::function_text_in(&sum, "y");
                if text.chars().count() > 60 {
                    return None;
                }
                out.push((text, vec![end(w[0]).unwrap_or_default(), end(w[1]).unwrap_or_default()]));
            }
            last = Some(sum);
        }
        if out.len() > 4 {
            return None;
        }
        let range = |v: &[String]| match (v[0].as_str(), v[1].as_str()) {
            ("", "") => "どの y でも".to_string(),
            ("", b) => format!("y < {b}"),
            (a, "") => format!("y > {a}"),
            (a, b) => format!("{a} < y < {b}"),
        };
        Some(format!("密度は {}", out.iter().map(|(t, r)| format!("{t}（{}）", range(r))).collect::<Vec<_>>().join("、")))
    }
}

// ---------------------------------------------------------------------------
// f_*μ(A) = μ(f⁻¹(A))
// ---------------------------------------------------------------------------

/// 集合の文字 A の、測度の文 1 つ
#[derive(PartialEq)]
enum Side {
    /// $f_*\mu(A)$・$\mu(f^{-1}(A))$
    Pulled(String, String),
    /// $\mu(f(A))$
    Pushed(String, String),
    Plain(String),
}

/// 差を探す区間
const TRIES: [(&str, &str); 9] = [("0", "1"), ("0", "1/4"), ("1/4", "1"), ("1/2", "2"), ("1", "3"), ("0", "9"), ("(-1)", "0"), ("(-1)", "1"), ("(-3)", "1/3")];

fn side(text: &str, set: &str) -> Option<Side> {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let t = t.replace("_(∗)", "_(*)");
    let whole = t.strip_suffix(&format!("({set})"))?;
    if let Some((f, m)) = super::sheet::bare(whole).split_once("_(*)") {
        return Some(Side::Pulled(f.into(), m.into()));
    }
    if let Some((h, f)) = whole.strip_suffix("^(-1)").and_then(|h| h.split_once('(')) {
        return t.ends_with("))").then(|| Side::Pulled(f.into(), h.into()));
    }
    Some(Side::Plain(whole.into()))
}

fn sided(text: &str, set: &str) -> Option<Side> {
    // μ(f^{-1}(A))・μ(f(A)): 外の括弧の中が f の呼び出し
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    if let Some(inner) = t.strip_suffix(&format!("({set}))")) {
        if let Some((m, f)) = inner.split_once('(') {
            return Some(match f.strip_suffix("^(-1)") {
                Some(f) => Side::Pulled(f.into(), m.into()),
                None => Side::Pushed(f.into(), m.into()),
            });
        }
    }
    side(&t, set)
}

/// 決まっていない集合 A の等式 $f_*\mu(A)=\mu(f^{-1}(A))$
pub(super) fn identity(line: &str, lines: &[String], params: &Params) -> Option<Said> {
    if !line.contains("_(*)") && !line.contains("_(∗)") && !line.contains("^(-1)(") {
        return None;
    }
    let body = match line.strip_prefix("@forall(") {
        Some(r) => r.split_once(')')?.1.trim_start_matches([',', ' ']),
        None => line,
    };
    let [l, r] = super::sheet::World::sides(body)?;
    // 集合の文字: いちばん内側の括弧の名前 1 つ
    let inner = |t: &str| -> Option<String> {
        let t = t.trim().trim_end_matches(')');
        let name = t.rsplit_once('(')?.1.trim();
        let s = Scan::new(name)?;
        matches!(s.tok(0), Some(Tok::Var(_)) if s.len_tokens() == 1).then(|| name.to_string())
    };
    let set = inner(&l).filter(|a| inner(&r).as_ref() == Some(a) && a.starts_with(|c: char| c.is_ascii_uppercase()))?;
    let known = |n: &str| lines.iter().any(|l| l != line && l.split_once('=').is_some_and(|(h, _)| crate::views::unwritten(h.split('(').next().unwrap_or(h)) == n));
    if known(&set) || params.contains_key(&set) {
        return None;
    }
    let (a, b) = (sided(&l, &set)?, sided(&r, &set)?);
    // ν(A)=μ(f^{-1}(A)) は、測度 ν の定義
    if matches!((&a, &b), (Side::Plain(_), _) | (_, Side::Plain(_))) && !matches!(&a, Side::Pulled(..)) && !matches!(&a, Side::Pushed(..)) {
        return None;
    }
    let functions = [&a, &b].iter().all(|s| match s {
        Side::Pulled(f, _) | Side::Pushed(f, _) => known(&crate::views::unwritten(f)),
        Side::Plain(_) => true,
    });
    if !functions {
        return None;
    }
    if a == b {
        return Some(Said { kind: "成り立つ（真）。写した測度の定義の式（どの集合 A でも等しい）".replace('A', &set), ..Said::default() });
    }
    Some(Said { check: Some([l, r, set]), ..Said::default() })
}

/// [`identity`] の、式の一覧が決まってからの調べ: 区間を入れて、違う例を探す
pub(super) fn checked(c: &[String; 3], params: &Params) -> String {
    crate::expand::isolated(|| tried(c, params))
}

fn tried([l, r, set]: &[String; 3], params: &Params) -> String {
    let read = |t: &str| crate::equation::eval_constant_with(t, params).ok().map(|v| v.0);
    let at = |t: &str, (a, b): (&str, &str)| {
        let own = match sided(t, set) {
            // 途切れない関数の区間の像は、下限から上限まで
            Some(Side::Pushed(f, m)) => {
                let body = crate::parser::parse_with(&format!("{f}(x)"), &crate::expand::names()).ok().and_then(|e| crate::expand::expand(&e, params).ok())?;
                let mut folds = Vec::new();
                margins(&body, "x", &mut folds).ok().filter(|()| folds.is_empty())?;
                let end = |op: &str| read(&format!("@{op}({f}(x),([{a},{b}]))"));
                format!("{m}([{},{}])", end("essinf")?, end("esssup")?)
            }
            _ => t.rsplit_once(&format!("({set}")).map(|(h, rest)| format!("{h}([{a},{b}]{rest}"))?,
        };
        crate::equation::eval_constant_with(&own, params).ok().map(|v| v.0).filter(|v| !v.is_nan())
    };
    for e in TRIES {
        if let (Some(p), Some(q)) = (at(l, e), at(r, e)) {
            if p != q && (p - q).abs() > 1e-6 * (1.0 + p.abs().min(q.abs())) {
                let show = |t: &str| t.trim_matches(['(', ')']).replace('-', "−");
                let number = |v: f64| if v.is_infinite() { "∞".into() } else { crate::equation::format_number(v) };
                return format!("成り立たない（偽）。反例: {set} = [{}, {}] のとき、左 {}・右 {}", show(e.0), show(e.1), number(p), number(q));
            }
        }
    }
    "真か偽か、この方法では決められません（区間をいくつか入れた範囲では、違いが見つかりません）".into()
}
