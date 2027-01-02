//! 複素数の集合の入った文（文書 34 の NS4）: 複素数を動く ∀z ∈ A・∃z ∈ A と、集合の包含。
//!
//! 1. 全部の解が正確に分かる方程式の集合（$\{z\mid z^4=1\}$）と有限集合は、要素を 1 つずつ入れる
//! 2. 例（∃）・反例（∀）を、方程式の解と、決まった点の並びから探す。点を入れた文は、所属の判定（[`crate::belongs`]）でちょうど調べる
//! 3. 実部と虚部の実数の文（[`super::region::lower`]）に直して、文の判定（[`crate::judge`]）に渡す
//!
//! どれでも決まらなければ「決められない」と、足りないものを言う。点を入れて調べただけの答えを「全部で成り立つ」とは言わない。

use super::condition::and;
use std::cell::Cell;
use super::region::{self, lower, not, number};
use super::{im_name, is_complex, re_name};
use crate::equation::Plot;
use crate::eval::Params;
use crate::judge::{self, Answer};
use crate::logic::{conjuncts, substitute};
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, SetE};
use crate::set_image::complex::ZERO;

/// 1 つずつ入れる要素の数の上限
const LISTED: usize = 64;
/// 点を入れて調べる回数の上限
const TRIES: usize = 400;

/// 文の答え
pub(crate) struct Found {
    /// 真か偽か（どちらも正確）。None は決められない
    pub truth: Option<bool>,
    /// 例・反例（外側の名前と、「= i」）
    pub at: Vec<(String, String)>,
    /// 使ったスライダー
    used: Vec<String>,
}

impl Found {
    fn known(truth: bool, at: Vec<(String, String)>) -> Found {
        Found { truth: Some(truth), at, used: Vec::new() }
    }
}

/// 点の名前と、座標の番号の間の印（[`spread`]）
pub(super) const AXIS: char = '‿';

/// 点の集合を動く ∀p ∈ A・∃p ∈ A（A は複素数の座標のある点の集合）を、座標の並びの量化に開く
fn spread(f: &Formula) -> Formula {
    let bx = |g: &Formula| Box::new(spread(g));
    let all = |v: &[Formula]| v.iter().map(spread).collect::<Vec<_>>();
    match f {
        Formula::Quant { exists, var, range: Some(s), body } => {
            let Some(axes) = super::complex_axes(s) else {
                return Formula::Quant { exists: *exists, var: var.clone(), range: Some(s.clone()), body: bx(body) };
            };
            let names: Vec<String> = (0..axes.len()).map(|k| format!("{var}{AXIS}{}", k + 1)).collect();
            let point = Expr::Tuple(names.iter().map(|n| Expr::Var(n.clone())).collect());
            let inside = Formula::In(point.clone(), (**s).clone());
            let body = spread(&substitute(body, &|n: &str| (n == var).then(|| point.clone())));
            let body = if *exists { Formula::And(vec![inside, body]) } else { Formula::Implies(Box::new(inside), Box::new(body)) };
            names.into_iter().rev().fold(body, |g, n| Formula::Quant { exists: *exists, var: n, range: None, body: Box::new(g) })
        }
        Formula::Quant { exists, var, range: None, body } => Formula::Quant { exists: *exists, var: var.clone(), range: None, body: bx(body) },
        Formula::Not(a) => Formula::Not(bx(a)),
        Formula::And(v) => Formula::And(all(v)),
        Formula::Or(v) => Formula::Or(all(v)),
        Formula::Xor(a, b) => Formula::Xor(bx(a), bx(b)),
        Formula::Iff(a, b) => Formula::Iff(bx(a), bx(b)),
        Formula::Implies(a, b) => Formula::Implies(bx(a), bx(b)),
        // 点どうしの等式 p = (1, i) は、座標ごとに
        Formula::Chain(c) if c.rels.iter().all(|r| *r == Rel::Eq) && c.exprs.iter().all(|e| matches!(e, Expr::Tuple(_))) => {
            let rows: Vec<&Vec<Expr>> = c.exprs.iter().filter_map(|e| if let Expr::Tuple(v) = e { Some(v) } else { None }).collect();
            if rows.windows(2).any(|w| w[0].len() != w[1].len()) {
                return f.clone();
            }
            Formula::And(rows.windows(2).flat_map(|w| w[0].iter().zip(w[1]).map(|(a, b)| super::condition::chain(a.clone(), Rel::Eq, b.clone()))).collect())
        }
        f => f.clone(),
    }
}

/// 座標の並びの例・反例 p‿1 = 1、p‿2 = i を、点 p = (1, i) に戻す
fn gathered(at: Vec<(String, String)>) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for (n, v) in at {
        let Some((name, _)) = n.split_once(AXIS) else {
            out.push((n, v));
            continue;
        };
        let (sign, v) = match v.split_once(' ') {
            Some((s @ ("=" | "≈"), v)) => (s, v.to_string()),
            _ => ("=", v),
        };
        match out.iter_mut().find(|(m, _)| m == name) {
            Some((_, p)) => {
                let head = p.trim_end_matches(')').to_string();
                *p = format!("{head}, {v})");
                if sign == "≈" {
                    *p = p.replacen('=', "≈", 1);
                }
            }
            None => out.push((name.to_string(), format!("{sign} ({v})"))),
        }
    }
    out
}

/// 名前の無い条件の真偽（正確に決まるときだけ。数値の近さで決めた答えは None）
pub(super) fn exactly(f: &Formula, params: &Params) -> Option<bool> {
    match f {
        Formula::True => return Some(true),
        Formula::False => return Some(false),
        _ => {}
    }
    let before = crate::expand::notes();
    crate::expand::clear_notes();
    let set = SetE::Builder { point: Expr::Var("#row".into()), cond: Box::new(f.clone()) };
    let answer = match crate::belongs::judge(&ZERO, &set, params, &|_| Err("この条件は調べられません".into())) {
        Some(Ok(crate::belongs::Answer::Yes)) => Some(true),
        Some(Ok(crate::belongs::Answer::No)) => Some(false),
        _ => None,
    };
    let near = crate::expand::notes().iter().any(|n| n.contains("数値"));
    crate::expand::clear_notes();
    before.iter().for_each(|n| crate::expand::add_note(n));
    answer.filter(|_| !near)
}

/// ∃z ∈ S（中身）・∀z ∈ S（中身）で、調べる z を全部、正確に書けるなら、その値。S が有限集合か方程式の解の集合のときと、
/// 中身が方程式を決めているとき（$\exists z\ (z^2=2i\wedge\dots)$・$\forall z\ (z^4=1\Rightarrow\dots)$）
pub(super) fn few(exists: bool, z: &str, s: &SetE, body: &Formula) -> Option<Vec<Expr>> {
    listed_in(s, 0).or_else(|| {
        let given = match body {
            Formula::Implies(a, _) if !exists => a,
            f if exists => f,
            _ => return None,
        };
        let equation = conjuncts(given).into_iter().find(|f| roots(f, z).is_some())?.clone();
        let z = Expr::Var(z.into());
        listed_in(&SetE::Builder { point: z.clone(), cond: Box::new(Formula::And(vec![Formula::In(z, s.clone()), equation])) }, 0)
    })
}

pub(super) fn listed_in(s: &SetE, depth: usize) -> Option<Vec<Expr>> {
    if depth > super::DEPTH {
        return None;
    }
    let go = |s: &SetE| listed_in(s, depth + 1);
    match s {
        SetE::Empty => Some(Vec::new()),
        SetE::Named(n) => go(&crate::expand::set_def_written(n)?),
        SetE::Finite(items) if !items.iter().any(|e| matches!(e, Expr::Tuple(_))) => Some(items.clone()),
        SetE::Union(a, b) => Some(go(a)?.into_iter().chain(go(b)?).collect()),
        SetE::Diff(a, b) => within(go(a)?, |e| Some(!inside(e, b)?)),
        SetE::Inter(a, b) => match go(a) {
            Some(v) => within(v, |e| inside(e, b)),
            None => within(go(b)?, |e| inside(e, a)),
        },
        SetE::Builder { point: Expr::Var(z), cond } => {
            let items = conjuncts(cond);
            let range = items.iter().position(|f| matches!(f, Formula::In(Expr::Var(n), s) if n == z && is_complex(s)))?;
            let k = items.iter().position(|f| region::single(f).is_some_and(|(a, r, b)| r == Rel::Eq && (a.uses_var(z) || b.uses_var(z))))?;
            let (roots, true) = roots(items[k], z)? else { return None };
            let rest: Vec<Formula> = items.iter().enumerate().filter(|(j, _)| *j != k && *j != range).map(|(_, f)| (*f).clone()).chain([items[range].clone()]).collect();
            let rest = and(rest);
            within(roots.into_iter().map(|r| r.0).collect(), |e| {
                let f = lower(&substitute(&rest, &|n: &str| (n == z).then(|| e.clone())))?;
                exactly(&f, &crate::expand::sliders())
            })
        }
        _ => None,
    }
}

fn inside(e: &Expr, s: &SetE) -> Option<bool> {
    exactly(&lower(&Formula::In(e.clone(), s.clone()))?, &crate::expand::sliders())
}

fn within(v: Vec<Expr>, keep: impl Fn(&Expr) -> Option<bool>) -> Option<Vec<Expr>> {
    let mut out = Vec::new();
    for e in v {
        if keep(&e)? {
            out.push(e);
        }
    }
    Some(out)
}

/// 等式 f の、z についての正確な解（式と文）と、それで全部か。z の多項式の等式でなければ None
pub(crate) fn roots(f: &Formula, z: &str) -> Option<(Vec<(Expr, String)>, bool)> {
    let (a, Rel::Eq, b) = region::single(f)? else { return None };
    let d = super::open(&Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone())));
    // ほかの文字の入った方程式は、解が文字で変わる
    let mut names = Vec::new();
    d.collect_vars(&mut names);
    if names.iter().any(|n| n != z && !crate::expand::is_slider(n)) {
        return None;
    }
    let degree = region::polynomial(&d, z)?.len() - 1;
    if degree == 0 || degree > LISTED {
        return None;
    }
    let at = number(&Expr::Var(re_name(z)), &Expr::Var(im_name(z)));
    let found = super::zeros::exact_roots(&d.substitute(&|n: &str| (n == z).then(|| at.clone())), &crate::expand::sliders())?;
    // 次数と同じ数の、違う正確な解があれば、それで全部
    let all = found.len() == degree;
    Some((found.into_iter().map(|(x, y, t)| (number(&x, &y), t)).collect(), all))
}

/// 文に、複素数の集合が出てくるか
fn mentions(f: &Formula) -> bool {
    match f {
        Formula::Quant { range, body, .. } => range.as_ref().is_some_and(|r| is_complex(r) || super::inside(r) || super::complex_axes(r).is_some()) || mentions(body),
        Formula::Not(a) => mentions(a),
        Formula::And(v) | Formula::Or(v) => v.iter().any(mentions),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => mentions(a) || mentions(b),
        Formula::In(Expr::Tuple(_), s) if super::complex_axes(s).is_some() => true,
        f => super::mentions(f),
    }
}

/// 複素数を動く ∀・∃ があるか
pub(super) fn over_complex(f: &Formula) -> bool {
    match f {
        Formula::Quant { exists, var, range, body } => {
            let here = range.as_ref().map_or_else(|| region::complex_range(*exists, var, body).is_some(), |s| is_complex(s));
            here || over_complex(body)
        }
        Formula::Not(a) => over_complex(a),
        Formula::And(v) | Formula::Or(v) => v.iter().any(over_complex),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => over_complex(a) || over_complex(b),
        _ => false,
    }
}

/// 外側から続く、同じ向きの量化の変数
struct Head {
    name: String,
    /// 複素数を動くか
    complex: bool,
}

/// 外側の量化の変数と、範囲の条件・残りの中身
struct Heads {
    exists: bool,
    names: Vec<Head>,
    guards: Vec<Formula>,
    body: Formula,
}

fn heads(f: &Formula) -> Option<Heads> {
    let Formula::Quant { exists, .. } = f else { return None };
    let (mut names, mut guards, mut g): (Vec<Head>, _, _) = (Vec::new(), Vec::new(), f.clone());
    while let Formula::Quant { exists: e, var, range, body } = &g {
        if e != exists || names.iter().any(|h| h.name == *var) {
            break;
        }
        let (range, body) = match range.as_deref() {
            Some(s) => (Some(s.clone()), (**body).clone()),
            None => region::complex_range(*exists, var, body).map_or((None, (**body).clone()), |(s, b)| (Some(s), b)),
        };
        names.push(Head { name: var.clone(), complex: range.as_ref().is_some_and(is_complex) });
        guards.extend(range.map(|s| Formula::In(Expr::Var(var.clone()), s)));
        g = body;
    }
    Some(Heads { exists: *exists, names, guards, body: g })
}

fn whole(v: f64) -> Expr {
    if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) }
}

fn part(a: f64, b: f64) -> Expr {
    let size = Expr::Bin(BinOp::Div, Box::new(Expr::Num(a.abs())), Box::new(Expr::Num(b)));
    if a < 0.0 { Expr::Neg(Box::new(size)) } else { size }
}

/// 例・反例を探す点の、実部と虚部（簡単な順）
fn points() -> Vec<(Expr, Expr)> {
    let root = |k: f64| Expr::Call(crate::functions::Func::Sqrt, vec![Expr::Num(k)]);
    let half = |e: Expr| Expr::Bin(BinOp::Div, Box::new(e), Box::new(Expr::Num(2.0)));
    let small = [(0, 0), (1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1), (2, 0), (0, 2), (-2, 0), (0, -2), (1, 2), (2, 1)];
    let mut out: Vec<(Expr, Expr)> = small.iter().map(|(a, b)| (whole(f64::from(*a)), whole(f64::from(*b)))).collect();
    let one_half = || part(1.0, 2.0);
    out.extend([
        (one_half(), ZERO),
        (ZERO, one_half()),
        (part(-1.0, 2.0), ZERO),
        (one_half(), one_half()),
        (root(2.0), ZERO),
        (ZERO, root(2.0)),
        (part(3.0, 5.0), part(4.0, 5.0)),
        (one_half(), half(root(3.0))),
        (half(root(2.0)), half(root(2.0))),
    ]);
    for v in [3.0, -3.0, 10.0, -10.0] {
        out.extend([(whole(v), ZERO), (ZERO, whole(v))]);
    }
    out.extend([(part(1.0, 10.0), ZERO), (ZERO, part(1.0, 10.0)), (whole(100.0), ZERO), (whole(-100.0), whole(100.0)), (Expr::Const(Constant::Pi), ZERO)]);
    out
}

/// 点を入れるときの、名前ごとの式（複素数の名前は、実部と虚部）
fn placed(heads: &[Head], at: &[(Expr, Expr)]) -> Vec<(String, Expr)> {
    let mut out = Vec::new();
    for (h, (re, im)) in heads.iter().zip(at) {
        if h.complex {
            out.extend([(re_name(&h.name), re.clone()), (im_name(&h.name), im.clone())]);
        } else {
            out.push((h.name.clone(), re.clone()));
        }
    }
    out
}

/// [`search`] の結果
enum Seen {
    /// 例（∃）・反例（∀）
    At(Found),
    /// 1 つも無いと分かった（∃ の方程式の解を全部入れた・条件がいつも偽）
    Never,
    Nothing,
}

/// 探している点の条件（∃ なら範囲と中身、∀ なら範囲と「中身の否定」）を、「かつ」の項に分けたもの。組の所属は座標の条件に開く
fn wanted(h: &Heads) -> Vec<Formula> {
    fn add(f: &Formula, depth: usize, out: &mut Vec<Formula>) {
        for g in conjuncts(f) {
            match g {
                Formula::True | Formula::In(_, SetE::Numbers('ℂ')) => {}
                Formula::Not(x) if matches!(**x, Formula::False | Formula::In(_, SetE::Empty)) => {}
                Formula::In(Expr::Tuple(v), s) if depth < 8 => match super::opened(v, s, 0) {
                    Some(o) => add(&o, depth + 1, out),
                    None => out.push(g.clone()),
                },
                g => out.push(g.clone()),
            }
        }
    }
    let mut out = Vec::new();
    h.guards.iter().for_each(|g| add(g, 0, &mut out));
    match &h.body {
        body if h.exists => add(body, 0, &mut out),
        Formula::Implies(a, b) => {
            add(a, 0, &mut out);
            add(&Formula::Not(b.clone()), 0, &mut out);
        }
        body => add(&Formula::Not(Box::new(body.clone())), 0, &mut out),
    }
    // A = ∅ は「A の点なら ∅ の点、かつ逆」と読むので、同じ条件が 2 度出る
    let mut once: Vec<Formula> = Vec::new();
    for g in out {
        if !once.contains(&g) {
            once.push(g);
        }
    }
    once
}

/// 2 つ以上の変数の例・反例を、方程式を 1 つの変数について解いて作る: ほかの変数に簡単な数を入れ、残りの 1 変数の方程式の解を入れて調べる。
/// 条件が多項式の方程式 1 つだけなら、解が式で書けなくても、代数学の基本定理で解はある
fn by_solving(h: &Heads, holds: &dyn Fn(&[(Expr, Expr)]) -> Option<bool>) -> Option<Found> {
    let all = wanted(h);
    let equations: Vec<&Formula> = all.iter().filter(|g| matches!(region::single(g), Some((_, Rel::Eq, _)))).collect();
    let others: Vec<(Expr, Expr)> = points().into_iter().take(6).collect();
    for (k, z) in h.names.iter().enumerate().filter(|(_, z)| z.complex) {
        for p in &others {
            if p.1 != ZERO && h.names.iter().any(|n| !n.complex) {
                continue;
            }
            let value = number(&p.0, &p.1);
            for e in &equations {
                let e = substitute(e, &|n: &str| (n != z.name && h.names.iter().any(|m| m.name == n)).then(|| value.clone()));
                for (root, text_of) in roots(&e, &z.name).map_or(Vec::new(), |r| r.0) {
                    let at: Vec<(Expr, Expr)> = (0..h.names.len()).map(|j| if j == k { region::split(&root) } else { p.clone() }).collect();
                    if holds(&at) == Some(true) {
                        let told = |j: usize| if j == k { text_of.clone() } else { text(p) };
                        return Some(Found::known(h.exists, h.names.iter().enumerate().map(|(j, n)| (n.name.clone(), format!("= {}", told(j)))).collect()));
                    }
                }
                if let (1, Some((a, _, b))) = (all.len(), region::single(&e)) {
                    let d = super::open(&Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone())));
                    let mut names = Vec::new();
                    d.collect_vars(&mut names);
                    let closed = names.iter().all(|n| *n == z.name || crate::expand::is_slider(n));
                    if closed && region::polynomial(&d, &z.name).is_some_and(|c| c.len() > 1) {
                        return Some(Found::known(h.exists, Vec::new()));
                    }
                }
            }
        }
    }
    None
}

/// 点の値で、文が成り立たないと見えるか: 「a ≠ b」の両辺が 10⁻¹¹ まで同じか、分母が 0 のような「a = b」の両辺がはっきり離れている
fn alike(test: &Formula, given: &[(String, Expr)], params: &Params) -> bool {
    let value = |e: &Expr| {
        let e = e.substitute(&|n: &str| given.iter().find(|(m, _)| m == n).map(|(_, e)| e.clone()));
        let p = crate::eval::Program::compile_with(&crate::expand::expand(&e, params).ok()?, &[], params).ok()?;
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        p.eval_batch(&[], &mut out);
        Some(out[0]).filter(|v| v.re.is_finite() && v.im.is_finite())
    };
    let same = |a: &Expr, b: &Expr| matches!((value(a), value(b)), (Some(p), Some(q)) if (p - q).norm() <= 1e-11 * (1.0 + p.norm()));
    let apart = |a: &Expr, b: &Expr| matches!((value(a), value(b)), (Some(p), Some(q)) if (p - q).norm() > 1e-6 * (1.0 + p.norm()));
    // 「違う」が、どの項でも成り立たない
    fn never(f: &Formula, same: &dyn Fn(&Expr, &Expr) -> bool, apart: &dyn Fn(&Expr, &Expr) -> bool) -> bool {
        match f {
            Formula::Chain(c) => c.rels.iter().all(|r| *r == Rel::Eq) && c.exprs.windows(2).any(|p| apart(&p[0], &p[1])),
            Formula::And(v) => v.iter().any(|g| never(g, same, apart)),
            Formula::Or(v) => v.iter().all(|g| never(g, same, apart)),
            Formula::Ne(a, b) => same(a, b),
            Formula::Not(g) => match &**g {
                Formula::Chain(c) => c.rels.iter().all(|r| *r == Rel::Eq) && c.exprs.windows(2).all(|p| same(&p[0], &p[1])),
                Formula::Ne(a, b) => apart(a, b),
                Formula::And(v) => v.iter().all(|g| never(&not(g.clone()), same, apart)),
                Formula::Or(v) => v.iter().any(|g| never(&not(g.clone()), same, apart)),
                _ => false,
            },
            _ => false,
        }
    }
    never(test, &same, &apart)
}

/// 頭の量化に点を入れて、例（∃）・反例（∀）を探す
fn search(f: &Formula, params: &Params) -> Option<Seen> {
    let h = heads(f)?;
    let names = &h.names;
    let to: Vec<(String, Expr)> = names.iter().filter(|h| h.complex).map(|h| (h.name.clone(), number(&Expr::Var(re_name(&h.name)), &Expr::Var(im_name(&h.name))))).collect();
    let put = |f: &Formula| lower(&substitute(f, &|n: &str| to.iter().find(|(m, _)| m == n).map(|(_, e)| e.clone())));
    let mut test = h.guards.iter().map(put).collect::<Option<Vec<_>>>()?;
    let body = put(&h.body)?;
    test.push(if h.exists { body } else { not(body) });
    let test = and(test);
    if test == Formula::False {
        return Some(Seen::Never);
    }
    let holds = |at: &[(Expr, Expr)]| {
        let given = placed(names, at);
        // 数値で同じ値になる点は、反例の候補にしない（点ごとの厳密な計算は重い）
        if alike(&test, &given, params) {
            return Some(false);
        }
        exactly(&substitute(&test, &|n: &str| given.iter().find(|(m, _)| m == n).map(|(_, e)| e.clone())), params)
    };
    let shown = |at: &[(Expr, Expr)]| Seen::At(Found::known(h.exists, names.iter().zip(at).map(|(h, e)| (h.name.clone(), format!("= {}", text(e)))).collect()));
    let on_axis = |p: &(Expr, Expr)| p.1 == ZERO;
    let pool = |h: &Head| -> Vec<(Expr, Expr)> { points().into_iter().filter(|p| h.complex || on_axis(p)).collect() };
    match names.as_slice() {
        [one] => {
            if one.complex && h.exists {
                let equation = h.guards.iter().chain([&h.body]).flat_map(conjuncts).find_map(|g| roots(g, &one.name));
                if let Some((roots, complete)) = equation {
                    let mut none = complete;
                    for r in roots {
                        match holds(&[region::split(&r.0)]) {
                            Some(true) => return Some(Seen::At(Found::known(true, vec![(one.name.clone(), format!("= {}", r.1))]))),
                            Some(false) => {}
                            None => none = false,
                        }
                    }
                    if none {
                        return Some(Seen::Never);
                    }
                }
            }
            for p in pool(one) {
                if holds(std::slice::from_ref(&p)) == Some(true) {
                    return Some(shown(&[p]));
                }
            }
        }
        [a, b, rest @ ..] => {
            let (p, q) = (pool(a), pool(b));
            let mut pairs: Vec<(usize, usize)> = (0..p.len()).flat_map(|i| (0..q.len()).map(move |j| (i, j))).collect();
            pairs.sort_by_key(|(i, j)| (i + j, *i.max(j)));
            for (i, j) in pairs.into_iter().take(TRIES) {
                // 3 つ目からは、初めの 2 つと同じ点を交互に
                let more = (0..rest.len()).map(|k| if k % 2 == 0 { p[i].clone() } else { q[j].clone() });
                let at: Vec<(Expr, Expr)> = [p[i].clone(), q[j].clone()].into_iter().chain(more).collect();
                if at.iter().zip(names).any(|(e, h)| !h.complex && !on_axis(e)) {
                    continue;
                }
                if holds(&at) == Some(true) {
                    return Some(shown(&at));
                }
            }
            if let Some(found) = by_solving(&h, &holds) {
                return Some(Seen::At(found));
            }
        }
        [] => {}
    }
    Some(Seen::Nothing)
}

/// 複素数の値の文: −i・1/2+(√3/2)i
pub(crate) fn text((re, im): &(Expr, Expr)) -> String {
    let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
    if zero(im) {
        return written(re);
    }
    let (minus, size) = match im {
        Expr::Neg(a) => (true, written(a)),
        e => (false, written(e)),
    };
    joined(if zero(re) { None } else { Some(written(re)) }, minus, &size)
}

/// 実数の式の文（分数と平方根は、そのまま）
fn written(e: &Expr) -> String {
    match e {
        Expr::Num(v) => format!("{v}"),
        Expr::Const(Constant::Pi) => "π".into(),
        Expr::Neg(a) => format!("−{}", written(a)),
        Expr::Bin(BinOp::Div, a, b) => format!("{}/{}", written(a), written(b)),
        Expr::Bin(BinOp::Mul, a, b) if matches!(**b, Expr::Call(..)) => format!("{}{}", written(a), written(b)),
        Expr::Call(crate::functions::Func::Sqrt, v) if matches!(v.as_slice(), [Expr::Num(_)]) => format!("√{}", written(&v[0])),
        e => judge::text(e),
    }
}

fn joined(re: Option<String>, minus: bool, size: &str) -> String {
    let im = if size == "1" { "i".to_string() } else if size.contains(['/', '√', 'π']) { format!("({size})i") } else { format!("{size}i") };
    match (re, minus) {
        (None, true) => format!("−{im}"),
        (None, false) => im,
        (Some(a), true) => format!("{a}−{im}"),
        (Some(a), false) => format!("{a}+{im}"),
    }
}

/// 判定の答えの例（実部と虚部が別々の名前）を、元の名前の複素数に
fn merged(names: &[Head], w: &[(String, String)]) -> Vec<(String, String)> {
    let value = |n: &str| w.iter().find(|(m, _)| m == n).map(|(_, v)| v.clone());
    let mut out = Vec::new();
    for h in names {
        if !h.complex {
            let Some(v) = value(&h.name) else { break };
            out.push((h.name.clone(), v));
            continue;
        }
        let (Some(a), Some(b)) = (value(&re_name(&h.name)), value(&im_name(&h.name))) else { break };
        let near = a.starts_with('≈') || b.starts_with('≈');
        let bare = |s: &str| s.trim_start_matches(['=', '≈', ' ']).to_string();
        let (a, b) = (bare(&a), bare(&b));
        let (minus, size) = match b.strip_prefix(['-', '−']) {
            Some(s) => (true, s.to_string()),
            None => (false, b),
        };
        let v = if size == "0" { a } else { joined(if a == "0" { None } else { Some(a) }, minus, &size) };
        out.push((h.name.clone(), format!("{} {v}", if near { "≈" } else { "=" })));
    }
    out
}

/// 文の答え。複素数の式を実部と虚部に直せなければ None
pub(crate) fn decide(f: &Formula, params: &Params) -> Option<Found> {
    if let Some(used) = identity(f, params) {
        return Some(Found { used, ..Found::known(true, Vec::new()) });
    }
    let found = decided(&region::hidden(f), params);
    // 実部・虚部の多項式の条件（∀(z,w)∈ℂ², z²+w²=1 ⇒ (Re z)²+(Re w)²≥1）は、文字を消して
    if found.as_ref().is_none_or(|f| f.truth.is_none()) {
        if let Some(t) = crate::complex_shadow::quantified::decide(f, params) {
            return Some(Found { used: crate::expand::reached_by(f, params), ..Found::known(t, Vec::new()) });
        }
    }
    let mut found = found?;
    found.at.iter_mut().for_each(|(n, _)| *n = region::plain_name(n));
    Some(found)
}

/// 数を動かす ∀ の、多項式の等式（$P_1=0\land\cdots\Rightarrow Q=0$ か $Q=0$）が、式の計算だけで出るか（根と係数の関係・恒等式。検算 qa9）。
/// 使ったスライダーを返す
fn identity(f: &Formula, params: &Params) -> Option<Vec<String>> {
    let mut names = Vec::new();
    let mut at = f;
    while let Formula::Quant { exists: false, var, range: Some(range), body } = at {
        matches!(&**range, SetE::Numbers(_)).then_some(())?;
        names.push(var.as_str());
        at = body;
    }
    if names.is_empty() {
        return None;
    }
    let (premises, claim) = if let Formula::Implies(a, b) = at { (conjuncts(a), &**b) } else { (Vec::new(), at) };
    let gaps = |f: &Formula| -> Option<Vec<Expr>> {
        let Formula::Chain(c) = f else { return None };
        c.rels.iter().all(|r| *r == Rel::Eq).then(|| c.exprs.windows(2).map(|w| crate::diff::sub(w[0].clone(), w[1].clone())).collect())
    };
    // 等式でない前提は、使わなくてもよい
    let given: Vec<Expr> = premises.iter().filter_map(|p| gaps(p)).flatten().collect();
    let claims: Vec<Expr> = conjuncts(claim).iter().map(|c| gaps(c)).collect::<Option<Vec<_>>>()?.into_iter().flatten().collect();
    (!claims.is_empty() && claims.iter().all(|q| crate::groebner::follows(&given, q, &names, params))).then_some(())?;
    let mut used = Vec::new();
    f.collect_vars(&mut used);
    used.retain(|n| params.contains_key(n) && !names.contains(&n.as_str()));
    Some(used)
}

/// 量化の文どうしの「でない・かつ・または」（A = ∅ は ¬∃p ∈ A）を、1 つずつ決めて合わせる。どれかが決まらず、残りでも決まらなければ None
fn by_parts(f: &Formula, params: &Params) -> Option<Found> {
    let quantified = |v: &[Formula]| v.iter().any(judge::quantified);
    match f {
        Formula::Not(g) if judge::quantified(g) => {
            let mut found = decided(g, params)?;
            found.truth = Some(!found.truth?);
            Some(found)
        }
        Formula::And(v) | Formula::Or(v) if v.len() <= 8 && quantified(v) => {
            // 「または」は 1 つ真なら真、「かつ」は 1 つ偽なら偽
            let stop = matches!(f, Formula::Or(_));
            let parts: Vec<Option<Found>> = v.iter().map(|g| decided(g, params)).collect();
            let used: Vec<String> = parts.iter().flatten().flat_map(|p| p.used.iter().cloned()).collect();
            if parts.iter().all(|p| p.as_ref().is_some_and(|p| p.truth == Some(!stop))) {
                return Some(Found { truth: Some(!stop), at: Vec::new(), used });
            }
            let one = parts.into_iter().flatten().find(|p| p.truth == Some(stop))?;
            Some(Found { used, ..one })
        }
        _ => None,
    }
}

fn decided(f: &Formula, params: &Params) -> Option<Found> {
    if let Some(found) = by_parts(f, params) {
        return Some(found);
    }
    // ∞ までの和の部分和・数値の積分では、真とも偽とも言えない
    if estimated(f, params) {
        return None;
    }
    let real = lower(f)?;
    let head = heads(f);
    let ready = match &real {
        Formula::True => Some(true),
        Formula::False => Some(false),
        _ => None,
    };
    if let Some(h) = &head {
        // 決まっていても、例（真の ∃）・反例（偽の ∀）は言う
        if ready.is_none_or(|t| t == h.exists) {
            match search(f, params) {
                Some(Seen::At(found)) => return Some(found),
                Some(Seen::Never) => return Some(Found::known(!h.exists, Vec::new())),
                _ => {}
            }
        }
    }
    if let Some(t) = ready {
        return Some(Found::known(t, Vec::new()));
    }
    if head.is_none() {
        if let Some(t) = exactly(&real, params) {
            return Some(Found::known(t, Vec::new()));
        }
    }
    Some(match judge::decide(&real, params) {
        Some((Answer::Known(t, w), used)) => Found { truth: Some(t), at: head.map_or(Vec::new(), |h| merged(&h.names, &w)), used },
        Some((Answer::Open { .. }, used)) => Found { truth: None, at: Vec::new(), used },
        None => Found { truth: None, at: Vec::new(), used: Vec::new() },
    })
}

/// 開くと近似の値になる、∞ までの和・積・極限・積分の入った文か
fn estimated(f: &Formula, params: &Params) -> bool {
    let hit = Cell::new(false);
    f.rewrite_exprs(&|e| {
        if hit.get() {
            return None;
        }
        let endless = match e {
            Expr::Binder { op, args, .. } => matches!(op.as_str(), "lim" | "seqlim" | "int") || args.iter().any(|a| a.infinity_sign().is_some()),
            Expr::Op { op, .. } => op == "intset",
            _ => false,
        };
        hit.set(endless && crate::expand::isolated(|| crate::expand::expand_exactly(e, params)).1);
        None
    });
    hit.get()
}

/// 決められない理由
fn doubt(f: &Formula) -> &'static str {
    match f {
        Formula::Quant { exists: false, .. } => "反例は見つかりませんが、すべてで成り立つことも示せません",
        Formula::Quant { .. } => "例は見つかりませんが、無いことも示せません",
        _ => "実部と虚部の条件に直しても、決まりません",
    }
}

/// 条件の中で複素数を動く ∃・∀ のある集合への所属か
fn deep_member(f: &Formula) -> bool {
    match f {
        Formula::In(_, s) => super::has_complex_quantifier(s, 0),
        Formula::Not(f) => deep_member(f),
        _ => false,
    }
}

/// 複素数の集合の入った ∀・∃ の行と、条件に ∀・∃ のある集合への所属の行。ほかの行は None
pub(crate) fn row(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    if !["@exists", "@forall", "@unique", "∈", "∉", "∅"].iter().any(|q| source.contains(q)) {
        return None;
    }
    let f = spread(&super::written(|| crate::parser::parse_formula(source, &crate::expand::names())).ok()?);
    // u = Re f(x + iy) の偏微分 u_x は、微分した後の値
    let f = judge::unfolds::partials(&f, params);
    // 絶対値の中の絶対値・2πk だけ違う偏角・向きによる極限（[`super::textbook`]）
    let f = match super::textbook::read(&f, params) {
        Some(super::textbook::Read::Known(t, at, how)) => {
            crate::expand::add_note(how);
            return judge::report(Answer::Known(t, at), &crate::expand::reached_by(&f, params), params);
        }
        Some(super::textbook::Read::Same(g)) => g,
        None => f,
    };
    // 決めた関数の中の虚数単位（$f(x)=e^{ix}$ の $f(x+y)=f(x)f(y)$）
    let inside = f.rewrite_exprs(&|e| matches!(e, Expr::Apply { primes: 0, .. }).then(|| crate::expand::expand(e, params).ok()).flatten().filter(crate::parser::uses_i));
    let f = if judge::quantified(&f) && !mentions(&f) && !region::mentions_i(&f) && region::mentions_i(&inside) { inside } else { f };
    let deep = deep_member(&f);
    // 複素数の集合が無くても、虚数単位の入った式の文（∀t ∈ ℝ, |e^{it}| = 1）は、決まるときだけ
    if !(judge::quantified(&f) && (mentions(&f) || region::mentions_i(&f)) || deep) {
        return None;
    }
    // 行列・ベクトルの式（単位行列 I・転置の印もここで無くなる）は成分に開く
    let f = super::homogeneous::opened(&f, params);
    // |u/v| は |u|/|v| の分母を払って・|P(z)| ≤ M は係数の絶対値の和で
    let f = super::moduli::cleared(&f, params).unwrap_or(f);
    if super::moduli::bounded(&f, params) {
        crate::expand::add_note("三角不等式で、係数の絶対値の和から上を押さえました");
        return judge::report(Answer::Known(true, Vec::new()), &crate::expand::reached_by(&f, params), params);
    }
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    if free.iter().any(|v| !params.contains_key(v) && !judge::settled(v, params)) {
        return None;
    }
    crate::views::note_sliders(source, params);
    // 「0 でない v で Mv = 0」は行列式の条件に
    let mut f = f;
    if let Some(g) = super::homogeneous::solved(&f) {
        crate::expand::add_note("連立一次方程式 Mv = 0 に 0 でない解 v があることは、det M = 0 と同じです");
        f = g;
    }
    if formal(&f, params) {
        return judge::report(Answer::Known(true, Vec::new()), &[], params);
    }
    let mut found = decide(&f, params);
    // 斉次座標の等しさ ∃λ, q = λp・番号の累乗 c = bᵏd は、1 次の等式と絶対値から
    if found.as_ref().is_none_or(|f| f.truth.is_none()) {
        if let Some((t, at)) = judge::whole::complex(&f, params) {
            found = Some(Found { used: crate::expand::reached_by(&f, params), ..Found::known(t, at) });
        }
    }
    // 複素数を動く変数が無ければ、決まらないときは今までの道でも調べる
    if found.as_ref().is_none_or(|f| f.truth.is_none()) && !over_complex(&f) && !deep {
        return None;
    }
    let kind = match found {
        Some(Found { truth: Some(t), at, used }) => return judge::report(Answer::Known(t, gathered(at)), &used, params),
        Some(_) => format!("真偽は決められません（{}）", doubt(&f)),
        None => "真偽は決められません（集合か式を、実部と虚部の条件に直せません）".into(),
    };
    crate::expand::set_kind(kind);
    Some(Ok(Plot::Multi(Vec::new())))
}

/// $\forall x,y\in\mathbb R\ e^{i(x+y)}=e^{ix}e^{iy}$・$\forall z,w\in\mathbb C\ f(z+w)=f(z)f(w)$: 全部の変数が ℝ か ℂ の全体を動く等式が、
/// 式の計算だけで示せるか。どこでも値のある式（分母・根号・対数の無いもの）だけ。
/// 文字は実数として計算するが、$\lvert z\rvert$・$\bar z$ の無い式は整関数なので、実数で等しければ複素数でも等しい
fn formal(f: &Formula, params: &Params) -> bool {
    let (mut names, mut f, mut complex, mut ints) = (Vec::new(), f, false, Vec::new());
    while let Formula::Quant { exists: false, var, range, body } = f {
        match range.as_deref() {
            None | Some(SetE::Numbers('ℝ')) => {}
            Some(SetE::Numbers('ℂ')) => complex = true,
            // 番号の文字 (cos x + i sin x)ⁿ = cos nx + i sin nx
            Some(SetE::Numbers('ℕ' | 'ℤ')) => ints.push(var.clone()),
            _ => return false,
        }
        if names.contains(var) {
            return false;
        }
        names.push(var.clone());
        f = body;
    }
    let Formula::Chain(c) = f else { return false };
    if names.is_empty() || c.rels.iter().any(|r| *r != Rel::Eq) || !c.exprs.iter().all(judge::literal::faithful) {
        return false;
    }
    crate::expand::isolated(|| {
        let sides: Option<Vec<Expr>> = c.exprs.iter().map(|e| crate::expand::expand(e, params).ok().map(|e| crate::discrete::letters::whole_powers(&e, &ints)).filter(|e| everywhere(e, &names, complex))).collect();
        // 名前から正の数・整数と読まれない文字に替えてから
        let free: Vec<String> = (0..names.len()).map(|k| format!("ϑ{k}")).collect();
        let put = |e: &Expr| e.substitute(&|n: &str| names.iter().position(|m| m == n).map(|k| Expr::Var(free[k].clone())));
        sides.is_some_and(|v| {
            v.windows(2).all(|p| {
                let (a, b) = (put(&p[0]), put(&p[1]));
                crate::discrete::complex_letters::same(&a, &b, &free, params) || crate::discrete::letters::proved(&a, &b, &free, &[], params)
            })
        })
    })
}

/// `names` のどの値でも、値のある式か
fn everywhere(e: &Expr, names: &[String], complex: bool) -> bool {
    use crate::functions::Func;
    let ok = |e: &Expr| everywhere(e, names, complex);
    let fixed = |e: &Expr| !names.iter().any(|n| e.uses_var(n));
    match e {
        Expr::Num(_) | Expr::Const(_) => true,
        Expr::Var(n) => names.contains(n),
        Expr::Neg(a) => ok(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => ok(a) && ok(b),
        // 指数関数は 0 にならない
        Expr::Bin(BinOp::Div, a, b) if matches!(&**b, Expr::Call(Func::Exp, _)) || matches!(&**b, Expr::Bin(BinOp::Pow, e, _) if **e == Expr::Const(Constant::E)) => ok(a) && ok(b),
        Expr::Bin(BinOp::Div, a, b) => ok(a) && fixed(b) && matches!(**b, Expr::Num(n) if n != 0.0),
        Expr::Bin(BinOp::Pow, a, b) => match (&**a, &**b) {
            (Expr::Const(Constant::E), b) => ok(b),
            (a, Expr::Num(n)) => ok(a) && *n >= 1.0 && n.fract() == 0.0,
            _ => false,
        },
        Expr::Call(Func::Exp | Func::Sin | Func::Cos | Func::Sinh | Func::Cosh, v) => v.iter().all(ok),
        Expr::Call(Func::Abs | Func::Conj | Func::Re | Func::Im, v) => !complex && v.iter().all(ok),
        _ => false,
    }
}

/// 点が組の集合の包含 A ⊆ B の答え
pub(crate) enum Tuples {
    /// 複素数の座標が無い（今までの道で）
    Real,
    /// 正確に決まった。偽なら、A にあって B に無い点の文も
    Known(bool, Option<String>),
    /// 決められない（実数の点だけで調べた答えは言わない）
    Open,
}

/// 包含 A ⊆ B で、どちらかの点に複素数の座標があるとき
pub(crate) fn subset_of_tuples(a: &SetE, b: &SetE, params: &Params) -> Tuples {
    let Some(axes) = super::complex_axes(a).or_else(|| super::complex_axes(b)) else { return Tuples::Real };
    if a == b || *a == SetE::Empty {
        return Tuples::Known(true, None);
    }
    // P ∪ Q ⊆ B は両方、A ⊆ P ∩ Q も両方。P ∩ Q ⊆ B と A ⊆ P ∪ Q は、片方で足りる
    let part = |p: &SetE, q: &SetE| match subset_of_tuples(p, q, params) {
        Tuples::Real => None,
        Tuples::Known(t, at) => Some((t, at)),
        Tuples::Open => None,
    };
    let both = match (a, b) {
        (SetE::Union(p, q), _) => Some([part(p, b), part(q, b)]),
        (_, SetE::Inter(p, q)) => Some([part(a, p), part(a, q)]),
        _ => None,
    };
    if let Some(v) = both {
        if let Some((_, at)) = v.iter().flatten().find(|r| !r.0) {
            return Tuples::Known(false, at.clone());
        }
        if v.iter().all(Option::is_some) {
            return Tuples::Known(true, None);
        }
    }
    let either = match (a, b) {
        (SetE::Inter(p, q), _) => [part(p, b), part(q, b)].into_iter().flatten().any(|r| r.0),
        (_, SetE::Union(p, q)) => [part(a, p), part(a, q)].into_iter().flatten().any(|r| r.0),
        _ => false,
    };
    if either {
        return Tuples::Known(true, None);
    }
    let names: Vec<String> = (0..axes.len()).map(|k| format!("ω′{}", k + 1)).collect();
    let point = Expr::Tuple(names.iter().map(|n| Expr::Var(n.clone())).collect());
    let mut f = Formula::Implies(Box::new(Formula::In(point.clone(), a.clone())), Box::new(Formula::In(point, b.clone())));
    for n in names.iter().rev() {
        f = Formula::Quant { exists: false, var: n.clone(), range: None, body: Box::new(f) };
    }
    match decide(&f, params) {
        Some(Found { truth: Some(t), at, .. }) => {
            let value = |n: &String| at.iter().find(|(m, _)| m == n).map(|(_, v)| v.trim_start_matches(['=', '≈', ' ']).to_string());
            let point = names.iter().map(value).collect::<Option<Vec<_>>>();
            Tuples::Known(t, point.map(|v| format!("({})", v.join(", "))))
        }
        _ if axes.iter().all(|c| *c) && super::ideals::covers(a, b, axes.len(), params) => Tuples::Known(true, None),
        _ => Tuples::Open,
    }
}

/// 包含 A ⊆ B（どちらかが複素数の集合）が、正確に決まるか。偽なら、A にあって B に無い点の文も
pub(crate) fn subset(a: &SetE, b: &SetE, params: &Params) -> Option<(bool, Option<String>)> {
    let z = "ω′";
    let all = SetE::Inter(Box::new(a.clone()), Box::new(SetE::Numbers('ℂ')));
    let f = Formula::Quant { exists: false, var: z.into(), range: Some(Box::new(all)), body: Box::new(Formula::In(Expr::Var(z.into()), b.clone())) };
    let found = decide(&f, params)?;
    let at = found.at.first().map(|(_, v)| v.trim_start_matches(['=', ' ']).to_string());
    found.truth.map(|t| (t, at))
}
