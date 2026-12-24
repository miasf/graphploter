//! 番号で並べた数の集合 $\{f(n)\mid n\in\mathbb N\}$・$\{f(n,m)\mid n,m\in\mathbb N\}$ の上限・下限と、それが集合に入るか（文書 33 の残りの組 2）。
//! 値は式のまま（$e$・$1$・$\sqrt2$）。どの段も、番号の**全部**について証明できたときだけ答える:
//!
//! - 番号 1 つ: 周期で回る部分を類に分け（[`super::waves`]）、類ごとに、ある番号から先でずっと増える・減ることを示す（[`super::growth`]）。
//!   残った初めの番号は 1 つずつ比べる。向きが正しく近づく先は、取らない値
//! - 値の詰まる波 $c+d\sin(\alpha n+\beta)$（$\alpha/\pi$ が無理数）: 端は $c\pm d$。その番号があるかも決める
//! - 番号が 2 つから: 番号ごとの式の和なら、別々に。混ざった分数式なら、ほかの番号が何でも向きの変わらない番号から消す
//!
//! 決められなければ、**調べた番号の数と、その中での最大**だけを言う（[`checked`]）

use super::growth::compare;
use super::waves;
use crate::diff::{add, mul, sub};
use crate::eval::{Params, Program};
use crate::exact::mpoly::MPoly;
use crate::exact::num::{self, as_int, Int, Rat};
use crate::parser::{BinOp, Expr, Formula, SetE};

/// 1 つずつ比べる、初めの番号の数の限り
const FEW: i64 = 64;
/// 決められないときに調べる組の数
const CHECKED: usize = 1 << 12;
/// 分数式の累乗の限り
const POWER: i64 = 12;

/// 上限（下限）
#[derive(Debug, Clone)]
pub(crate) struct Extreme {
    /// 値の式（有界でなければ None）
    pub value: Option<Expr>,
    /// 集合に入るか（決められなければ None）
    pub attained: Option<bool>,
}

/// 番号の動く所 `from`・`from + step`・…
#[derive(Debug, Clone, Copy)]
struct Run {
    from: i64,
    step: i64,
}

/// 番号と、その動く所（ℤ なら 2 つ）
struct Family {
    e: Expr,
    names: Vec<(String, Vec<Run>)>,
}

fn number(v: i64) -> Expr {
    Expr::Num(v as f64)
}

fn family(set: &SetE, params: &Params) -> Option<Family> {
    let mut set = set.clone();
    for _ in 0..8 {
        match &set {
            SetE::Named(n) => set = crate::expand::set_def(n)?,
            SetE::Builder { point: Expr::Var(v), cond } => match &**cond {
                Formula::In(Expr::Var(w), s @ (SetE::Named(_) | SetE::Builder { .. })) if v == w => set = s.clone(),
                _ => break,
            },
            _ => break,
        }
    }
    let SetE::Builder { point, cond } = &set else { return None };
    if matches!(point, Expr::Tuple(_)) {
        return None;
    }
    let names = crate::bound::names(point, cond, &crate::expand::is_slider);
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let mut out = Vec::new();
    for n in &names {
        let (own, rest): (Vec<Formula>, Vec<Formula>) = parts.into_iter().partition(|f| {
            let mut v = Vec::new();
            f.collect_vars(&mut v);
            v.contains(n)
        });
        parts = rest;
        let runs = match own.as_slice() {
            [Formula::In(Expr::Var(v), SetE::Numbers('ℤ'))] if v == n => vec![Run { from: 0, step: 1 }, Run { from: -1, step: -1 }],
            [] => return None,
            _ => {
                let (from, step) = crate::views::measure::endless_count(n, &Formula::And(own), params)?;
                vec![Run { from, step }]
            }
        };
        out.push((n.clone(), runs));
    }
    // ほかの条件が残れば、番号の全部ではない
    if out.is_empty() || !parts.is_empty() {
        return None;
    }
    let mut open: Box<dyn FnOnce() -> Result<Expr, String>> = Box::new(|| crate::expand::expand(point, params));
    for n in &names {
        let inner = open;
        open = Box::new(move || crate::expand::without_param(n, inner));
    }
    let e = open().ok().filter(|e| !matches!(e, Expr::Tuple(_)))?;
    Some(Family { e, names: out })
}

/// 番号で並べた集合の上限（`up` でなければ下限）。証明できなければ None
pub(crate) fn extreme(set: &SetE, params: &Params, up: bool) -> Option<Extreme> {
    crate::expand::isolated(|| {
        let f = family(set, params)?;
        // 下限は、符号を替えた上限
        let e = if up { f.e } else { sub(number(0), f.e) };
        let top = highest(&e, &f.names, params)?;
        Some(Extreme { value: top.value.map(|v| if up { v } else { sub(number(0), v) }), ..top })
    })
}

/// [`extreme`] の値の数（有界でなければ ±∞）
pub(crate) fn end(set: &SetE, params: &Params, up: bool) -> Option<f64> {
    match extreme(set, params, up)?.value {
        None => Some(if up { f64::INFINITY } else { f64::NEG_INFINITY }),
        Some(v) => crate::expand::isolated(|| crate::views::setmath::number(&v)).map(|n| n.v),
    }
}

const ENDLESS: Extreme = Extreme { value: None, attained: Some(false) };

/// 2 つの上限の大きいほう（同じ値なら、どちらかが取れば取る）
fn larger(a: Extreme, b: Extreme, params: &Params) -> Option<Extreme> {
    let (Some(x), Some(y)) = (&a.value, &b.value) else { return Some(ENDLESS) };
    Some(match compare(x, y, params)? {
        1 => a,
        -1 => b,
        _ => {
            let attained = match (a.attained, b.attained) {
                (Some(true), _) | (_, Some(true)) => Some(true),
                (Some(false), Some(false)) => Some(false),
                _ => None,
            };
            Extreme { attained, ..a }
        }
    })
}

fn largest(all: impl Iterator<Item = Option<Extreme>>, params: &Params) -> Option<Extreme> {
    let mut best: Option<Extreme> = None;
    for e in all {
        let e = e?;
        best = Some(match best {
            None => e,
            Some(b) => larger(b, e, params)?,
        });
    }
    best
}

/// 0 から始まる番号に直した式
fn started(e: &Expr, n: &str, r: Run) -> Expr {
    if r.from == 0 && r.step == 1 {
        return e.clone();
    }
    let to = add(mul(number(r.step), Expr::Var(n.into())), number(r.from));
    e.substitute(&|v: &str| (v == n).then(|| to.clone()))
}

fn highest(e: &Expr, names: &[(String, Vec<Run>)], params: &Params) -> Option<Extreme> {
    let used: Vec<&(String, Vec<Run>)> = names.iter().filter(|(n, _)| e.uses_var(n)).collect();
    match used.as_slice() {
        [] => Some(Extreme { value: Some(e.clone()), attained: Some(true) }),
        [(n, runs)] => largest(runs.iter().map(|r| single(&started(e, n, *r), n, *r, e, params)), params),
        _ => separate(e, &used, params).or_else(|| mixed(e, &used, params)),
    }
}

/// 番号 1 つの式 `e`（番号は 0 から）。`written` は元の番号の式で、初めの値を見やすい式にするため
fn single(e: &Expr, n: &str, run: Run, written: &Expr, params: &Params) -> Option<Extreme> {
    let p = waves::period(e, n, params);
    let at = |k: i64| written.substitute(&|v: &str| (v == n).then(|| number(run.from + run.step * k)));
    largest(
        (0..p).map(|j| {
            let e = waves::on_class(e, n, (p, j), params);
            if !e.uses_var(n) {
                return Some(Extreme { value: Some(at(j)), attained: Some(true) });
            }
            if let Some(w) = waves::swing(&e, n, params) {
                return swinging(&w, n, params);
            }
            let c = crate::logic::endless::course(&e, n, 0, params)?;
            if c.from > FEW {
                return None;
            }
            let first = (0..=c.from).map(|k| {
                let e = at(p * k + j);
                // 値の無い項（1/0）があれば、集合が決まらない
                crate::views::setmath::number(&e).filter(|v| v.v.is_finite())?;
                Some(Extreme { value: Some(e), attained: Some(true) })
            });
            let tail = (c.way > 0).then(|| Some(c.goal.map_or(ENDLESS, |v| Extreme { value: Some(v), attained: Some(false) })));
            largest(first.chain(tail), params)
        }),
        params,
    )
}

/// 値の詰まる波の上限
fn swinging(w: &waves::Swing, n: &str, params: &Params) -> Option<Extreme> {
    if !w.scale.uses_var(n) {
        let (value, at) = w.end(true, &w.scale, params)?;
        return Some(Extreme { value: Some(value), attained: w.hits(&at, 0, params) });
    }
    // 幅が、始めの番号から正のまま増えていく: 端は幅の極限で、取らない。減っていくなら、いちばん大きい項は決まらない
    let c = crate::logic::endless::course(&w.scale, n, 0, params)?;
    let start = w.scale.substitute(&|v: &str| (v == n).then(|| number(0)));
    if c.from != 0 || c.way <= 0 || compare(&start, &number(0), params)? < 0 {
        return None;
    }
    let Ok(d) = c.goal else { return Some(ENDLESS) };
    let (value, at) = w.end(true, &d, params)?;
    // 0·w の項だけは、基準の値を取る
    Some(Extreme { value: Some(value), attained: if at == [waves::At::Middle] { None } else { Some(false) } })
}

/// 番号ごとの式の和なら、別々に
fn separate(e: &Expr, names: &[&(String, Vec<Run>)], params: &Params) -> Option<Extreme> {
    fn terms(e: &Expr, minus: bool, out: &mut Vec<(Expr, bool)>) {
        match e {
            Expr::Neg(a) => terms(a, !minus, out),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                terms(a, minus, out);
                terms(b, minus != (*op == BinOp::Sub), out);
            }
            e => out.push((e.clone(), minus)),
        }
    }
    let mut all = Vec::new();
    terms(e, false, &mut all);
    let mut sum = Extreme { value: Some(number(0)), attained: Some(true) };
    let join = |v: &[&(Expr, bool)]| v.iter().fold(number(0), |s, (e, minus)| if *minus { sub(s, e.clone()) } else { add(s, e.clone()) });
    let uses = |t: &Expr| names.iter().filter(|(n, _)| t.uses_var(n)).count();
    if all.iter().any(|t| uses(&t.0) > 1) {
        return None;
    }
    let fixed: Vec<&(Expr, bool)> = all.iter().filter(|t| uses(&t.0) == 0).collect();
    let mut constant = join(&fixed);
    for (n, runs) in names {
        let own: Vec<&(Expr, bool)> = all.iter().filter(|t| t.0.uses_var(n)).collect();
        let top = highest(&join(&own), &[(n.clone(), runs.clone())], params)?;
        constant = add(constant, top.value?);
        sum.attained = match (sum.attained, top.attained) {
            (Some(false), _) | (_, Some(false)) => Some(false),
            (Some(true), Some(true)) => Some(true),
            _ => None,
        };
    }
    Some(Extreme { value: Some(constant), ..sum })
}

/// 番号の混ざった分数式（どの番号も 0 から）。ほかの番号が何でも向きの変わらない番号から、端の値・極限に替えて消す
fn mixed(e: &Expr, names: &[&(String, Vec<Run>)], params: &Params) -> Option<Extreme> {
    // 番号の動く所の選び方の全部
    let mut choices: Vec<Vec<Run>> = vec![Vec::new()];
    for (_, runs) in names {
        choices = choices.into_iter().flat_map(|c| runs.iter().map(move |r| c.iter().copied().chain([*r]).collect())).collect();
    }
    let letters: Vec<&str> = names.iter().map(|(n, _)| n.as_str()).collect();
    largest(
        choices.into_iter().map(|c| {
            let e = letters.iter().zip(&c).fold(e.clone(), |e, (n, r)| started(&e, n, *r));
            let (p, q) = quotient(&e, &letters, params)?;
            cleared(p, q, letters.len(), Some(true))
        }),
        params,
    )
}

fn quotient(e: &Expr, names: &[&str], params: &Params) -> Option<(MPoly, MPoly)> {
    let k = names.len();
    if !names.iter().any(|n| e.uses_var(n)) {
        return Some((MPoly::constant(k, crate::belongs::exact_rational(e, params)?), MPoly::one(k)));
    }
    let go = |e: &Expr| quotient(e, names, params);
    Some(match e {
        Expr::Var(v) => (MPoly::var(k, names.iter().position(|n| n == v)?), MPoly::one(k)),
        Expr::Neg(a) => {
            let (p, q) = go(a)?;
            (p.neg(), q)
        }
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let ((p, q), (r, s)) = (go(a)?, go(b)?);
            let (x, y) = (p.mul(&s).ok()?, r.mul(&q).ok()?);
            (if *op == BinOp::Add { x.add(&y) } else { x.sub(&y) }.ok()?, q.mul(&s).ok()?)
        }
        Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => {
            let ((p, q), (r, s)) = (go(a)?, go(b)?);
            let (r, s) = if *op == BinOp::Mul { (r, s) } else { (s, r) };
            (p.mul(&r).ok()?, q.mul(&s).ok()?)
        }
        Expr::Bin(BinOp::Pow, a, b) => {
            let b = i64::try_from(as_int(&crate::belongs::exact_rational(b, params)?)?).ok().filter(|b| b.abs() <= POWER)?;
            let (p, q) = go(a)?;
            let (p, q) = (p.pow(b.unsigned_abs() as u32).ok()?, q.pow(b.unsigned_abs() as u32).ok()?);
            if b < 0 { (q, p) } else { (p, q) }
        }
        _ => return None,
    })
}

/// 番号が 0 以上のどこでも変わらない符号（0 なら、いつも 0）と、0 にもならないか
fn sign(p: &MPoly) -> Option<(i32, bool)> {
    let Some(first) = p.t.values().next() else { return Some((0, false)) };
    let s = num::sign(first);
    p.t.values().all(|c| num::sign(c) == s).then(|| (s, p.t.contains_key(&vec![0; p.n])))
}

fn slope(p: &MPoly, i: usize) -> MPoly {
    let mut out = MPoly::zero(p.n);
    for (k, c) in p.t.iter().filter(|(k, _)| k[i] > 0) {
        let mut key = k.clone();
        key[i] -= 1;
        out.t.insert(key, c * Rat::from(Int::from(k[i])));
    }
    out
}

/// 番号 i の `deg` 次の係数（番号 i の無い多項式）
fn part(p: &MPoly, i: usize, deg: u32) -> MPoly {
    let mut out = MPoly::zero(p.n);
    for (k, c) in p.t.iter().filter(|(k, _)| k[i] == deg) {
        let mut key = k.clone();
        key[i] = 0;
        out.t.insert(key, c.clone());
    }
    out
}

fn cleared(p: MPoly, q: MPoly, left: usize, attained: Option<bool>) -> Option<Extreme> {
    if left == 0 || p.as_constant().is_some() && q.as_constant().is_some() {
        let v = p.as_constant()? / q.as_constant().filter(|q| !q.is_zero())?;
        return Some(Extreme { value: Some(crate::logic::endless::fraction(&v)?), attained });
    }
    // 分母がどこかで 0 になりうるなら、答えない
    if !sign(&q)?.1 {
        return None;
    }
    (0..p.n).filter(|i| p.deg_in(*i) + q.deg_in(*i) > 0).find_map(|i| {
        let up = slope(&p, i).mul(&q).ok()?.sub(&p.mul(&slope(&q, i)).ok()?).ok()?;
        let (way, strict) = sign(&up)?;
        if way <= 0 {
            return cleared(part(&p, i, 0), part(&q, i, 0), left - 1, attained);
        }
        let (a, b) = (p.deg_in(i), q.deg_in(i));
        if a > b {
            return Some(ENDLESS);
        }
        // 増えていくだけなので、近づく先は取らない（増え方が 0 の所があれば、そこで取るかもしれない）
        let attained = if strict { Some(false) } else { attained.filter(|a| !a) };
        cleared(part(&p, i, b), part(&q, i, b), left - 1, attained)
    })
}

/// 決められないときの、調べた分だけの答え: 「n = 1〜4096 の 4096 個」と、その中でいちばん大きい（`up` でなければ小さい）値と番号
pub(crate) fn checked(set: &SetE, params: &Params, up: bool) -> Option<(f64, String)> {
    crate::expand::isolated(|| {
        let f = family(set, params)?;
        let names: Vec<&str> = f.names.iter().map(|(n, _)| n.as_str()).collect();
        let each = (CHECKED as f64).powf(1.0 / names.len() as f64).round().max(2.0) as usize;
        let list = |runs: &[Run]| -> Vec<f64> {
            (0..each).map(|k| (runs[k % runs.len()], (k / runs.len()) as i64)).map(|(r, k)| (r.from + r.step * k) as f64).collect()
        };
        let lists: Vec<Vec<f64>> = f.names.iter().map(|(_, r)| list(r)).collect();
        let count = each.pow(names.len() as u32);
        let columns: Vec<Vec<f64>> = lists.iter().enumerate().map(|(i, l)| (0..count).map(|k| l[k / each.pow(i as u32) % each]).collect()).collect();
        let program = Program::compile_with(&f.e, &names, params).ok()?;
        let mut out = vec![num_complex::Complex64::new(f64::NAN, 0.0); count];
        program.eval_batch(&columns.iter().map(Vec::as_slice).collect::<Vec<_>>(), &mut out);
        let side = if up { 1.0 } else { -1.0 };
        let best = out.iter().enumerate().map(|(k, v)| (k, crate::eval::as_real(*v))).filter(|(_, v)| v.is_finite()).max_by(|a, b| (side * a.1).total_cmp(&(side * b.1)).then(b.0.cmp(&a.0)))?;
        let shown = |i: usize| crate::expand::screen_name(names[i]);
        let ranges: Vec<String> = lists.iter().enumerate().map(|(i, l)| {
            let (lo, hi) = l.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
            format!("{} = {}〜{}", shown(i), lo, hi).replace('-', "−")
        }).collect();
        let place: Vec<String> = (0..names.len()).map(|i| format!("{} = {}", shown(i), columns[i][best.0]).replace('-', "−")).collect();
        let word = if up { "大きい" } else { "小さい" };
        // 1 に近いだけの値を「1」と書かない
        let digits = |v: f64| {
            let t = format!("{v:.12}");
            let t = t.trim_end_matches('0').trim_end_matches('.').to_string();
            (3..12).map(|k| format!("{v:.k$}")).find(|s| s.parse::<f64>().is_ok_and(|r| (r - v).abs() < 1e-5 && (r.fract() != 0.0 || v.fract() == 0.0))).unwrap_or(t)
        };
        let value = digits(best.1).replace('-', "−");
        let near = if value.replace('−', "-").parse::<f64>().ok() == Some(best.1) { "" } else { "約 " };
        Some((best.1, format!("{} の {count} 個を調べた中では、いちばん{word}のは {near}{value}（{}）。その先は調べていないので、決められません", ranges.join("、"), place.join("、"))))
    })
}
