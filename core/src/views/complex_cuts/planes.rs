//! 複素数の零点の集合 $V=\{F=0\}\subset\mathbb C^n$ を、媒介変数で書いた平面・直線で切った交わり。
//!
//! - 実数の文字の平面 $\{(e^{i\theta}s,e^{i\theta}t)\mid s,t\in\mathbb R\}$: $F$ に入れた式 $G(s,t)=\sum_mc_m\,s^at^b$ の
//!   $\operatorname{Re}G=\operatorname{Im}G=0$。係数 1 つの共役を掛けてから消去するので、2 つの式が本当に 1 つになる（$e^{2i\theta}$ が実数の）ときと
//!   そうでないときを、丸めずに分ける（[`super::phase`]）
//! - 複素数の文字の直線 $\{p+\lambda v\mid\lambda\in\mathbb C\}$: $G(\lambda)=0$ の根
//! - 引き戻した集合 $\{(s,t)\in\mathbb R^2\mid F(e^{i\theta}s,e^{i\theta}t)=0\}$ も、同じ計算
//!
//! 空と言うのは、0 でない定数・定まった符号の 2 次式（平方の和）・連立の厳密な解から分かるときだけ

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;

use num_complex::Complex64 as C;

use super::phase::{engine, Pw, Reader, Wave};
use super::{verdict, Drawn, Picture};
use crate::complex_rows::{Page, Told};
use crate::eval::Params;
use crate::exact::mpoly::MPoly;
use crate::exact::num::Rat;
use crate::logic::conjuncts;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};
use crate::varieties::factor::simple_roots;
use crate::varieties::field::{near, shared, trimmed, Field, Line, Poly};
use crate::varieties::pieces::{leading, rational, text, Pc};
use crate::views::set_of_sets::{matching, name_of, split};
use crate::views::singular::numbers::{self, Cx};

// ---------------------------------------------------------------------------
// 集合を読む
// ---------------------------------------------------------------------------

/// 媒介変数の平面・直線
struct Plane {
    names: Vec<String>,
    at: Vec<Pw>,
    real: bool,
}

/// 等式だけの条件の集合
struct Zeros {
    names: Vec<String>,
    eqs: Vec<(Expr, Expr)>,
}

fn is_real_line(s: &SetE) -> bool {
    match s {
        SetE::Numbers(c) => *c == 'ℝ',
        SetE::Interval { lo, hi, .. } => lo.infinity_sign() == Some(-1) && hi.infinity_sign() == Some(1),
        _ => false,
    }
}

/// 文字の並び `names` の全部の範囲が ℝ（か ℂ）で、残りの条件が等式だけなら
fn conditions(cond: &Formula, names: &[String]) -> Option<(bool, Vec<(Expr, Expr)>)> {
    let mut home: Vec<Option<bool>> = vec![None; names.len()];
    let mut eqs = Vec::new();
    for c in conjuncts(cond) {
        match c {
            Formula::True => {}
            Formula::In(p, s) => {
                let own: Vec<&Expr> = if let Expr::Tuple(v) = p { v.iter().collect() } else { vec![p] };
                let sets: Vec<&SetE> = match s {
                    SetE::Product(v) => v.iter().collect(),
                    s => vec![s],
                };
                if own.len() != sets.len() {
                    return None;
                }
                for (e, s) in own.into_iter().zip(sets) {
                    let Expr::Var(v) = e else { return None };
                    let k = names.iter().position(|n| n == v)?;
                    let real = is_real_line(s);
                    if !real && !matches!(s, SetE::Numbers('ℂ')) || home[k].replace(real).is_some() {
                        return None;
                    }
                }
            }
            Formula::Chain(c) if c.rels.iter().all(|r| *r == Rel::Eq) => eqs.extend(c.exprs.windows(2).map(|w| (w[0].clone(), w[1].clone()))),
            _ => return None,
        }
    }
    let real = (*home.first()?)?;
    home.iter().all(|h| *h == Some(real)).then_some((real, eqs))
}

/// 点の式の中の、定義した点・関数を開く（$p+\lambda v$。組とスカラーの積はそのまま残す）
pub(super) fn spread(e: &Expr, params: &Params) -> Expr {
    let go = |e: &Expr| Box::new(spread(e, params));
    match e {
        Expr::Tuple(v) => Expr::Tuple(v.iter().map(|x| spread(x, params)).collect()),
        Expr::Neg(a) => Expr::Neg(go(a)),
        Expr::Bin(op, a, b) if *op != BinOp::Pow => Expr::Bin(*op, go(a), go(b)),
        Expr::Apply { name, .. } if !crate::expand::is_defined(name) => e.clone(),
        e => crate::expand::expand(e, params).unwrap_or_else(|_| e.clone()),
    }
}

/// 文字だけの組
fn letters(e: &Expr) -> Option<Vec<String>> {
    let one = |e: &Expr| if let Expr::Var(v) = e { Some(v.clone()) } else { None };
    let v: Vec<String> = match e {
        Expr::Tuple(v) => v.iter().map(one).collect::<Option<_>>()?,
        e => vec![one(e)?],
    };
    v.iter().enumerate().all(|(k, x)| !v[..k].contains(x)).then_some(v)
}

/// ∩ でつないだ集合の並び（名前は定義の中身に）
fn operands(s: &SetE, depth: usize, out: &mut Vec<SetE>) -> Option<()> {
    match s {
        _ if depth > 16 => None,
        SetE::Inter(a, b) => {
            operands(a, depth + 1, out)?;
            operands(b, depth + 1, out)
        }
        SetE::Named(n) => operands(&crate::expand::set_def_written(n)?, depth + 1, out),
        s => {
            out.push(s.clone());
            Some(())
        }
    }
}

/// $\mathbb R^2$・$i\mathbb R^2$・$e^{i\theta}\mathbb R^2$ の文を、媒介変数の平面の文に
fn scaled_reals(text: &str) -> Option<String> {
    let parts = split(text, |c| c == '∩');
    if parts.len() < 2 {
        return None;
    }
    let one = |t: &str| -> Option<String> {
        let (head, n) = t.trim().strip_suffix(')')?.rsplit_once("ℝ^(")?;
        let n: usize = n.trim().parse().ok().filter(|n| (1..=6).contains(n))?;
        let head = head.trim().trim_end_matches('*').trim();
        if head.contains(['⦃', '×', '∪', '∖', '∣']) {
            return None;
        }
        let c = if head.is_empty() { "1" } else { head };
        let names: Vec<String> = ["s", "t", "u", "v", "p", "q"][..n].iter().map(|v| v.to_string()).collect();
        Some(format!("⦃({})∣{}∈ℝ⦄", names.iter().map(|v| format!("({c})*{v}")).collect::<Vec<_>>().join(","), names.join(",")))
    };
    let out: Vec<Option<String>> = parts.iter().map(|t| one(t)).collect();
    out.iter().any(Option::is_some).then(|| out.into_iter().zip(parts).map(|(a, b)| a.unwrap_or_else(|| b.to_string())).collect::<Vec<_>>().join("∩"))
}

fn plane(s: &SetE, params: &Params, open: &RefCell<Vec<String>>) -> Option<Plane> {
    let SetE::Builder { point, cond } = s else { return None };
    // 範囲の文字は、条件から
    let mut names: Vec<String> = Vec::new();
    for c in conjuncts(cond) {
        if let Formula::In(p, _) = c {
            names.extend(letters(p)?);
        }
    }
    let (real, eqs) = conditions(cond, &names)?;
    if !eqs.is_empty() {
        return None;
    }
    let at = Reader { names: &names, params, open }.vector(&spread(point, params))?;
    (at.len() > 1 && at.iter().all(|p| p.degree() <= 1)).then_some(Plane { names, at, real })
}

fn zeros(s: &SetE) -> Option<Zeros> {
    let SetE::Builder { point, cond } = s else { return None };
    let names = letters(point)?;
    let (real, eqs) = conditions(cond, &names)?;
    (!real && names.len() > 1 && !eqs.is_empty()).then_some(Zeros { names, eqs })
}

/// 等式の左 − 右（文字 `names` の多項式）
fn gaps(eqs: &[(Expr, Expr)], names: &[String], params: &Params, open: &RefCell<Vec<String>>) -> Option<Vec<Pw>> {
    let r = Reader { names, params, open };
    eqs.iter().map(|(a, b)| {
        let one = |e: &Expr| r.read(&crate::expand::expand(e, params).ok()?);
        Some(one(a)?.sub(&one(b)?))
    }).collect()
}

// ---------------------------------------------------------------------------
// 実数の連立
// ---------------------------------------------------------------------------

/// 実数の係数の等式の並び。`rough` は、係数の比を厳密に書けなかった式
#[derive(Debug, Clone, Default)]
pub(super) struct System {
    exact: Vec<Pc>,
    rough: Vec<Poly<C>>,
}

/// $\operatorname{Re}G=\operatorname{Im}G=0$ と同じ実数の等式（1 つか 2 つ）
fn split_parts(g: &Pw, out: &mut System) -> Option<()> {
    let Some(first) = g.t.keys().max_by_key(|e| (e.iter().sum::<u32>(), (*e).clone())).cloned() else { return Some(()) };
    let turn = g.t[&first].conj()?;
    let turned = |f: &dyn Fn(&Wave) -> Option<Wave>| -> Option<Pw> {
        let mut p = Poly::zero(g.n);
        for (e, c) in &g.t {
            let v = f(&c.times(&turn))?;
            if !v.is_zero()? {
                p.t.insert(e.clone(), v);
            }
        }
        Some(p)
    };
    let (re, im) = (turned(&Wave::re)?, turned(&Wave::im)?);
    let Some((pivot, a)) = im.t.iter().next_back().map(|(e, c)| (e.clone(), c.clone())) else {
        settle(&re, out);
        return Some(());
    };
    // 虚部の 1 つの項で、実部のその項を消す
    let mut left = match re.t.get(&pivot) {
        Some(b) => re.scale(&a).sub(&im.scale(b)),
        None => re,
    };
    left.t.remove(&pivot);
    let mut kept = Poly::zero(g.n);
    for (e, c) in &left.t {
        if !c.is_zero()? {
            kept.t.insert(e.clone(), c.clone());
        }
    }
    settle(&kept, out);
    settle(&im, out);
    Some(())
}

/// 係数の比が平方根の数なら、厳密な式に
fn settle(p: &Pw, out: &mut System) {
    let Some(top) = p.t.values().next_back() else { return };
    let ratio = |c: &Wave| -> Option<Cx> {
        if let (Some(a), Some(b)) = (c.exact(), top.exact()) {
            return Some(a.mul(&b.inverse()?));
        }
        // 有理数の比の見当を付けて、式のまま確かめる
        let r = c.sample() / top.sample();
        let (q, p) = (1..=720i64).map(|q| (q, (r.re * q as f64).round())).find(|(q, p)| (r - C::new(p / *q as f64, 0.0)).norm() < 1e-11 * (1.0 + r.norm()))?;
        let r = Cx::rational(Rat::from(p as i64) / Rat::from(q));
        (c.plus(&top.times(&Wave::of(r.clone())).minus_self()).is_zero() == Some(true)).then_some(r)
    };
    let exact: Option<Vec<(Vec<u32>, Cx)>> = p.t.iter().map(|(e, c)| Some((e.clone(), ratio(c)?))).collect();
    match exact {
        Some(v) => {
            let q = Poly { n: p.n, t: v.into_iter().filter(|x| !x.1.is_zero()).collect_tree() };
            if !out.exact.contains(&q) {
                out.exact.push(q);
            }
        }
        None => out.rough.push(p.map(&Wave::sample)),
    }
}

/// 実数の解の集合
#[derive(Debug, Clone)]
pub(super) enum Cut {
    Empty,
    Points(Vec<Vec<Cx>>),
    Curve(Pc),
    /// 連立のまま（解の個数は決めていない）
    Several(Vec<Pc>),
    Whole,
    Rough(Vec<Poly<C>>),
}

/// 2 次式の平方完成。どの平方の係数も同じ符号なら、定数の残りの符号から、空か 1 点
fn definite(p: &Pc) -> Option<Option<Vec<Cx>>> {
    let n = p.n;
    if p.degree() != 2 {
        // $s^4+t^4+1$: 偶数乗だけで、どの係数も同じ符号
        let even = p.t.iter().all(|(e, c)| e.iter().all(|k| k % 2 == 0) && c.is_real());
        let sign = p.t.values().next()?.sign();
        if !even || p.t.values().any(|c| c.sign() != sign) {
            return None;
        }
        if p.t.contains_key(&vec![0; n]) {
            return Some(None);
        }
        let alone = |k: usize| p.t.keys().any(|e| e[k] > 0 && e.iter().enumerate().all(|(j, d)| j == k || *d == 0));
        return (0..n).all(alone).then(|| Some(vec![Cx::zero(); n]));
    }
    let mut rest = p.clone();
    let mut sign = 0;
    // 文字ごとに x_k = −l/(2a)（l は残りの文字の 1 次式）
    let mut back: Vec<Option<Pc>> = vec![None; n];
    for k in 0..n {
        if rest.t.keys().all(|e| e[k] == 0) {
            continue;
        }
        let mut square = vec![0; n];
        square[k] = 2;
        let a = rest.t.get(&square)?.clone();
        if !a.is_real() || sign != 0 && a.sign() != sign {
            return None;
        }
        sign = a.sign();
        let mut l = Poly::zero(n);
        for (e, c) in rest.t.iter().filter(|(e, _)| e[k] == 1) {
            let mut e = e.clone();
            e[k] = 0;
            l.put(e, c.clone());
        }
        let half = a.scale(&Rat::from(2)).inverse()?;
        let shift = l.scale(&half);
        let whole = Poly::var(n, k).add(&shift);
        rest = rest.sub(&whole.mul(&whole).scale(&a));
        back[k] = Some(shift.neg());
    }
    let c = rest.as_constant()?;
    if c.is_zero() {
        // どの文字も決まる
        let mut at = vec![Cx::zero(); n];
        for k in (0..n).rev() {
            at[k] = back[k].as_ref()?.at(&at);
        }
        return Some(Some(at));
    }
    (c.sign() == sign).then_some(None)
}

fn solve(s: &System) -> Cut {
    if s.exact.iter().any(|p| p.as_constant().is_some_and(|c| !c.is_zero())) || s.rough.iter().any(|p| p.t.len() == 1 && p.degree() == 0) {
        return Cut::Empty;
    }
    let holds = |at: &[Cx]| s.exact.iter().all(|p| p.at(at).is_zero());
    for p in &s.exact {
        match definite(p) {
            Some(None) => return Cut::Empty,
            Some(Some(at)) if s.rough.is_empty() => return if holds(&at) { Cut::Points(vec![at]) } else { Cut::Empty },
            _ => {}
        }
    }
    if !s.rough.is_empty() {
        return Cut::Rough(s.exact.iter().map(|p| p.map(&near)).chain(s.rough.iter().cloned()).collect());
    }
    // 重なりの無い因子だけに（s³ = 0 は s = 0）
    let simple = |p: &Pc| rational(p).and_then(|q| numbers::squarefree(&q)).map_or_else(|| p.clone(), |q| crate::varieties::factor::from_exact(&q).map(&Cx::of));
    let mut list: Vec<Pc> = Vec::new();
    for p in s.exact.iter().map(simple) {
        if !list.contains(&p) {
            list.push(p);
        }
    }
    let Some(first) = list.first() else { return Cut::Whole };
    let n = first.n;
    if n == 1 {
        let lines: Vec<Line<Cx>> = list.iter().map(line_of).collect();
        let g = lines.iter().skip(1).try_fold(lines[0].clone(), |g, p| shared(&g, p));
        return match g.and_then(|g| if g.len() < 2 { Some(Vec::new()) } else { numbers::all_roots(&g) }) {
            Some(v) => points(v.into_iter().map(|x| vec![x]).collect()),
            None => Cut::Several(list),
        };
    }
    if list.len() == 1 {
        return Cut::Curve(first.clone());
    }
    let exact: Option<Vec<MPoly>> = list.iter().map(rational).collect();
    match exact.and_then(|v| numbers::finite_points(&v, n)) {
        Some(v) => points(v),
        None => Cut::Several(list),
    }
}

/// 実数の点だけ
fn points(v: Vec<Vec<Cx>>) -> Cut {
    let v: Vec<Vec<Cx>> = v.into_iter().filter(|p| p.iter().all(Cx::is_real)).collect();
    if v.is_empty() { Cut::Empty } else { Cut::Points(v) }
}

fn line_of(p: &Pc) -> Line<Cx> {
    let mut out = vec![Cx::zero(); p.degree() as usize + 1];
    p.t.iter().for_each(|(e, c)| out[e[0] as usize] = c.clone());
    trimmed(out)
}

// ---------------------------------------------------------------------------
// 文
// ---------------------------------------------------------------------------

fn faces(names: &[String]) -> Vec<String> {
    names.iter().map(|n| crate::expand::screen_name(n)).collect()
}

fn equation_face(p: &Pc, names: &[String]) -> String {
    let mut left = leading(p);
    let right = left.t.remove(&vec![0; p.n]).map_or_else(Cx::zero, |c| c.neg());
    // 分数を払わず、先頭の係数 1 の形のまま
    format!("{} = {}", text(&left, &faces(names)), crate::varieties::pieces::number(&right))
}

/// 小数の係数の式
fn rough_face(p: &Poly<C>, names: &[String]) -> String {
    let shown = faces(names);
    let mut terms: Vec<(&Vec<u32>, f64)> = p.t.iter().map(|(e, c)| (e, c.re)).collect();
    terms.sort_by_key(|(e, _)| std::cmp::Reverse((e.iter().sum::<u32>(), (*e).clone())));
    let mut out = String::new();
    for (e, c) in terms {
        let own: String = e.iter().zip(&shown).filter(|x| *x.0 > 0).map(|(k, n)| if *k == 1 { n.clone() } else { format!("{n}{}", crate::rings::ring::raised(*k as usize)) }).collect();
        out.push_str(match (out.is_empty(), c < 0.0) { (true, true) => "−", (true, false) => "", (false, true) => " − ", _ => " + " });
        out.push_str(&crate::complex_rows::short(C::new(c.abs(), 0.0)));
        out.push_str(&own);
    }
    format!("{out} ≈ 0")
}

/// 実数の等式の並びの文（いつも 1 つの注）
fn told_parts(s: &System, names: &[String]) -> String {
    let all: Vec<String> = s.exact.iter().map(|p| match p.as_constant() {
        Some(_) => "0 でない定数 = 0（成り立たない）".to_string(),
        None => equation_face(p, names),
    }).chain(s.rough.iter().map(|p| rough_face(p, names))).collect();
    let who = faces(names).join(", ");
    match &all[..] {
        [] => format!("{who} は実数。実部と虚部の式は、どちらもいつも 0 です"),
        [one] => format!("{who} は実数なので、実部と虚部の 2 つの式が要ります。ここでは 1 つの式 {one} と同じです"),
        many => format!("{who} は実数なので、実部と虚部の 2 つの式が要ります。整理すると {} の全部です", many.join("、")),
    }
}

/// 計算エンジンの文の、実数の多項式
fn written(p: &Pc, names: &[String]) -> String {
    let names: Vec<String> = names.iter().map(|n| crate::views::written(n)).collect();
    let terms: Vec<String> = p.t.iter().map(|(e, c)| {
        let own: String = e.iter().zip(&names).filter(|x| *x.0 > 0).map(|(k, n)| format!("* {n} ^({k})")).collect();
        format!("{}{own}", engine(c))
    }).collect();
    if terms.is_empty() { "0".into() } else { terms.join("+") }
}

fn tuple_text(p: &[Cx]) -> String {
    let v: Vec<String> = p.iter().map(engine).collect();
    if let [one] = &v[..] { one.clone() } else { format!("({})", v.join(",")) }
}

fn list_text(v: &[Vec<Cx>]) -> String {
    format!("⦃{}⦄", v.iter().map(|p| tuple_text(p)).collect::<Vec<_>>().join(","))
}

/// 引き戻した集合の、計算エンジンの文。連立のままなら、その等式で
fn pulled_text(cut: &Cut, names: &[String]) -> Option<String> {
    let own: Vec<String> = names.iter().map(|n| crate::views::written(n)).collect();
    let point = if let [one] = &own[..] { one.clone() } else { format!("( {} )", own.join(" , ")) };
    let home = vec!["[-∞,∞]"; names.len()].join("×");
    let build = |eqs: Vec<String>| format!("⦃{point}∣({point}∈{home}){}⦄", eqs.iter().map(|e| format!("∧({e}=0)")).collect::<String>());
    Some(match cut {
        Cut::Empty => "∅".into(),
        Cut::Points(v) => list_text(v),
        Cut::Curve(p) => build(vec![written(p, names)]),
        Cut::Several(v) => build(v.iter().map(|p| written(p, names)).collect()),
        Cut::Whole => build(Vec::new()),
        Cut::Rough(_) => return None,
    })
}

const TURNED: &str = "切る平面のほうを回した交わりです。方程式の図形は回していません";

/// 使った名前（スライダー・定義）
pub(in crate::views) fn uses(page: &Page, line: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut queue = vec![line.to_string()];
    while let Some(t) = queue.pop() {
        for n in crate::generic::Scan::new(&t).map(|s| s.names()).unwrap_or_default() {
            if out.contains(&n) || !page.taken(&n) {
                continue;
            }
            queue.extend(page.value(&n));
            queue.extend(page.function(&n).map(|f| f.1));
            out.push(n);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 引き戻した集合 {(s,t) ∈ ℝ² ∣ F(e^{iθ}s, e^{iθ}t) = 0}
// ---------------------------------------------------------------------------

struct Pulled {
    text: Option<String>,
    note: String,
    turned: bool,
    /// θ を決めていないときの、場合分けの文
    cases: Option<String>,
    /// 空か、空でないか（言い切れるとき）
    some: Option<bool>,
}

fn pulled(set: &str, params: &Params) -> Option<Pulled> {
    let s = crate::views::complex_sets::written(|| crate::parser::parse_set(set, &crate::expand::names())).ok()?;
    let SetE::Builder { point, cond } = &s else { return None };
    let names = letters(point)?;
    if names.len() > 3 {
        return None;
    }
    let (real, eqs) = conditions(cond, &names)?;
    if !real || eqs.is_empty() {
        return None;
    }
    let open = RefCell::new(Vec::new());
    let g = gaps(&eqs, &names, params, &open)?;
    // 虚数の無い式は、今までの道
    let imaginary = eqs.iter().any(|(a, b)| [a, b].iter().any(|e| crate::expand::expand(e, params).is_ok_and(|e| crate::parser::uses_i(&e))));
    if !imaginary && g.iter().all(|p| p.t.values().all(|c| c.exact().is_some_and(|c| c.is_real()))) {
        return None;
    }
    // どの文字にも同じ e^{iθ} が掛かる書き方は、平面の回転
    let turned = g.iter().any(|p| p.t.values().any(|c| c.exact().is_none())) || set.contains("e^(") || set.contains("cos") || set.contains("sin");
    let open = open.into_inner();
    if !open.is_empty() {
        return Some(Pulled { text: None, note: String::new(), turned, cases: Some(cases(&g, &names, &open)?), some: None });
    }
    let mut sys = System::default();
    g.iter().try_for_each(|p| split_parts(p, &mut sys))?;
    let cut = solve(&sys);
    let some = match &cut {
        Cut::Empty => Some(false),
        Cut::Points(_) | Cut::Whole => Some(true),
        Cut::Curve(p) => changes(p).then_some(true),
        Cut::Several(v) => (v.len() == 1 && changes(&v[0])).then_some(true),
        Cut::Rough(_) => None,
    };
    Some(Pulled { text: Some(pulled_text(&cut, &names)?), note: told_parts(&sys, &names), turned, cases: None, some })
}

/// 決めていない角 θ 1 つの場合分け: 実部と虚部が 1 つの式になる θ と、それ以外
fn cases(g: &[Pw], names: &[String], open: &[String]) -> Option<String> {
    let [letter] = open else { return None };
    let general = {
        let mut sys = System::default();
        g.iter().try_for_each(|p| split_parts(p, &mut sys))?;
        // 係数に θ が残る式は、θ ごとに解が違う
        if sys.exact.is_empty() || !sys.rough.is_empty() { None } else { Some(solve(&sys)) }
    };
    // 項ごとの角の差が π の整数倍になる θ = kπ/D だけが、特別な値の候補
    let step = Wave::steps(g, letter)?;
    let theta = crate::expand::screen_name(letter);
    let told = |c: &Cut| match c {
        Cut::Empty => Some("空集合".to_string()),
        Cut::Points(v) => Some(format!("点 {}", v.iter().map(|p| tuple_face(p)).collect::<Vec<_>>().join(", "))),
        Cut::Curve(p) => Some(format!("曲線 {}", equation_face(p, names))),
        _ => None,
    };
    let mut out: Vec<String> = Vec::new();
    for k in 0..2 * step {
        let q = Rat::from(k) / Rat::from(step);
        let fixed: Vec<Pw> = g.iter().map(|p| {
            let mut out = Poly::zero(p.n);
            for (e, c) in &p.t {
                out.put(e.clone(), c.put(letter, &q)?);
            }
            Some(out)
        }).collect::<Option<_>>()?;
        let mut sys = System::default();
        fixed.iter().try_for_each(|p| split_parts(p, &mut sys))?;
        out.push(format!("{theta} = {} で{}", crate::varieties::angles::turn_face(&q), told(&solve(&sys))?));
    }
    let rest = general.and_then(|c| told(&c)).unwrap_or_else(|| format!("{theta} ごとに違う点（{theta} の値を決めると計算します）"));
    Some(format!("{theta}（2π ごとに同じ）で決まる集合: {}。ほかの {theta} では{rest}", out.join("、")))
}

// ---------------------------------------------------------------------------
// 交わり V ∩ P
// ---------------------------------------------------------------------------

/// 交わりの答え
pub(super) struct Met {
    /// 正確な点の全部（空なら空集合）
    points: Option<Vec<Vec<Cx>>>,
    /// 近似の点（重なりを除く）
    rough: Vec<Vec<C>>,
    /// 点でなく、曲線か、直線の全部
    wide: bool,
    /// 空でないと言えるか
    some: bool,
    kind: String,
    notes: Vec<String>,
    /// 図の行だけに付ける注
    drawn: Vec<String>,
    picture: Picture,
}

/// 集合の文が V ∩ P（1 つだけが媒介変数の平面・直線）なら、その交わり
fn met(text: &str, params: &Params) -> Option<Met> {
    let opened = crate::varieties::sets::opened(text);
    let s = crate::views::complex_sets::written(|| crate::parser::parse_set(opened.as_deref().unwrap_or(text), &crate::expand::names())).ok()?;
    let mut list = Vec::new();
    operands(&s, 0, &mut list)?;
    if list.len() < 2 {
        return None;
    }
    let open = RefCell::new(Vec::new());
    let (mut own, mut eqs): (Option<Plane>, Vec<(Vec<String>, Vec<Pw>)>) = (None, Vec::new());
    for s in &list {
        if let Some(z) = zeros(s) {
            let g = gaps(&z.eqs, &z.names, params, &open)?;
            eqs.push((z.names, g));
        } else if own.replace(plane(s, params, &open)?).is_some() {
            return None;
        }
    }
    let p = own?;
    if eqs.is_empty() || eqs.iter().any(|e| e.0.len() != p.at.len()) || !p.real && p.names.len() != 1 {
        return None;
    }
    let m = p.names.len();
    let g: Vec<Pw> = eqs.iter().flat_map(|(_, g)| g.iter().map(|f| f.composed(&p.at, m))).collect();
    let open = open.into_inner();
    // 決めていない角が、入れた式で消えることもある（z = e^{iθ}s, w = e^{−iθ}t と zw = 1）
    let gone = g.iter().all(|f| f.t.values().all(|c| c.exact().is_some()));
    if !open.is_empty() && gone {
        let mut m = if p.real { real_met(&p, &g) } else { line_met(&p, &g) }?;
        let who = open.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join(", ");
        m.drawn = vec![format!("この式は {who} によりません。図は、{who} の値を決めると描きます")];
        m.picture = Picture::default();
        return Some(m);
    }
    if !open.is_empty() {
        let text = cases(&g, &p.names, &open).filter(|_| p.real)?;
        return Some(Met { points: None, rough: Vec::new(), wide: true, some: false, kind: format!("{}（{} は実数の媒介変数）", text, faces(&p.names).join(", ")), notes: vec![TURNED.into()], drawn: Vec::new(), picture: Picture::default() });
    }
    if p.real { real_met(&p, &g) } else { line_met(&p, &g) }
}

fn place(p: &Plane, at: &[Cx]) -> Vec<Wave> {
    let at: Vec<Wave> = at.iter().map(|c| Wave::of(c.clone())).collect();
    p.at.iter().map(|f| f.at(&at)).collect()
}

fn point_face(p: &[Wave]) -> String {
    match p.iter().map(Wave::exact).collect::<Option<Vec<_>>>() {
        Some(v) => tuple_face(&v),
        None => rough_point(&p.iter().map(Wave::sample).collect::<Vec<_>>()),
    }
}

/// 正確な点の文。虚部の符号は外に出す
fn tuple_face(p: &[Cx]) -> String {
    let v: Vec<String> = p.iter().map(crate::varieties::pieces::number).collect();
    if let [one] = &v[..] { one.clone() } else { format!("({})", v.join(", ")) }
}

fn rough_point(p: &[C]) -> String {
    format!("≈({})", p.iter().map(|c| crate::complex_rows::short(*c)).collect::<Vec<_>>().join(", "))
}

fn real_met(p: &Plane, g: &[Pw]) -> Option<Met> {
    let mut sys = System::default();
    g.iter().try_for_each(|f| split_parts(f, &mut sys))?;
    let cut = solve(&sys);
    let all: Vec<&Wave> = p.at.iter().flat_map(|f| f.t.values()).collect();
    let real = all.iter().all(|c| c.exact().is_some_and(|c| c.is_real()));
    // どの係数も、同じ e^{iθ} の実数倍か
    let turned = all.first().and_then(|a| a.conj()).is_some_and(|a| all.iter().all(|c| c.times(&a).im().and_then(|c| c.is_zero()) == Some(true)));
    let what = if real { "座標が全部実数の点との交わり（実の断面）です" } else if turned { TURNED } else { "実数の媒介変数で書いた平面で切った交わりです" };
    let notes = vec![what.to_string(), told_parts(&sys, &p.names)];
    let at: Vec<Poly<C>> = p.at.iter().map(|f| f.map(&Wave::sample)).collect();
    let mut picture = Picture { at, ..Picture::default() };
    let who = faces(&p.names).join(", ");
    let (points, wide, some, kind) = match cut {
        Cut::Empty => (Some(Vec::new()), false, false, "交わりは空集合".to_string()),
        Cut::Points(v) => {
            let at: Vec<Vec<Wave>> = v.iter().map(|q| place(p, q)).collect();
            picture.points = at.iter().map(|q| q.iter().map(Wave::sample).collect()).collect();
            let kind = format!("交わりは点 {} 個: {}", at.len(), at.iter().map(|q| point_face(q)).collect::<Vec<_>>().join(", "));
            (at.iter().map(|q| q.iter().map(Wave::exact).collect::<Option<Vec<_>>>()).collect::<Option<Vec<_>>>(), false, true, kind)
        }
        Cut::Curve(f) => {
            let some = changes(&f);
            let kind = if p.names.len() == 2 { "曲線" } else { "図形" };
            let kind = format!("交わりは{kind}（媒介変数 ({who}) で {}）", equation_face(&f, &p.names));
            picture.curve = Some(f.map(&near));
            (None, true, some, kind)
        }
        Cut::Whole => {
            picture.whole = true;
            (None, true, true, "平面の全体が入ります".to_string())
        }
        Cut::Several(v) => {
            picture.several = v.iter().map(|f| f.map(&near)).collect();
            // 1 本の式が正の値も負の値も取れば、点がある
            let some = v.len() == 1 && changes(&v[0]);
            (None, false, some, format!("交わりの点{}（近似。図は、表示範囲の中で見つかった点）", if some { "があります" } else { "" }))
        }
        Cut::Rough(v) => {
            picture.several = v;
            (None, false, false, "交わりの点（近似。図は、表示範囲の中で見つかった点）".to_string())
        }
    };
    let drawn = vec!["図の座標は、1 つ目の複素数の実部・虚部、2 つ目の実部・虚部、… の順です".to_string()];
    Some(Met { points, rough: Vec::new(), wide, some, kind, notes, drawn, picture })
}

/// 多項式が正の値も負の値も取るか（格子の有理数の点で。取れば、間に零点がある）
fn changes(p: &Pc) -> bool {
    let n = p.n;
    let list: Vec<Cx> = [0i64, 1, -1, 2, -2, 5, -5].iter().map(|k| Cx::rational(Rat::from(*k))).collect();
    let mut seen = [false; 2];
    let mut k = vec![0usize; n];
    loop {
        let v = p.at(&k.iter().map(|j| list[*j].clone()).collect::<Vec<_>>());
        match v.sign() {
            0 => return true,
            s => seen[usize::from(s > 0)] = true,
        }
        if seen == [true; 2] {
            return true;
        }
        let Some(j) = (0..n).find(|j| k[*j] + 1 < list.len()) else { return false };
        k[..j].iter_mut().for_each(|x| *x = 0);
        k[j] += 1;
    }
}

/// 複素の直線 p + λv との交わり
fn line_met(p: &Plane, g: &[Pw]) -> Option<Met> {
    let list: Vec<&Pw> = g.iter().filter(|f| !f.is_zero()).collect();
    let who = faces(&p.names).join(", ");
    let at: Vec<Poly<C>> = p.at.iter().map(|f| f.map(&Wave::sample)).collect();
    let mut picture = Picture { at, complex: true, ..Picture::default() };
    if list.is_empty() {
        picture.whole = true;
        return Some(Met { points: None, rough: Vec::new(), wide: true, some: true, kind: "直線の全体が入ります".into(), notes: vec![format!("{who} がどの値でも、等式の左右の差が 0 になります")], drawn: Vec::new(), picture });
    }
    // 0 か決まらない係数があれば、次数を言えない
    if list.iter().any(|f| f.t.values().any(|c| c.is_zero().is_none())) {
        return None;
    }
    let kept: Vec<Poly<Wave>> = list.iter().map(|f| Poly { n: 1, t: f.t.iter().filter(|x| x.1.is_zero() == Some(false)).map(|(e, c)| (e.clone(), c.clone())).collect_tree() }).collect();
    let degree = kept[0].degree();
    let exact: Option<Vec<Line<Cx>>> = kept.iter().map(|f| {
        let q = Poly { n: 1, t: f.t.iter().map(|(e, c)| Some((e.clone(), c.exact()?))).collect::<Option<_>>()? };
        Some(line_of(&q))
    }).collect();
    let common = exact.as_ref().and_then(|v| v.iter().skip(1).try_fold(v[0].clone(), |g, q| shared(&g, q)));
    let roots = common.as_ref().and_then(|g| if g.len() < 2 { Some(Vec::new()) } else { numbers::all_roots(g) });
    let count = |n: usize| if kept.len() == 1 && degree == 0 { format!("{who} の入らない、0 でない定数になるので、根はありません") } else if kept.len() == 1 { format!("{who} の {degree} 次方程式の、違う根 {n} 個（重複を込めて {degree} 個）") } else { format!("等式 {} 本に共通の {who} が {n} 個", kept.len()) };
    if let Some(v) = roots {
        let at: Vec<Vec<Wave>> = v.iter().map(|x| place(p, std::slice::from_ref(x))).collect();
        let exact: Option<Vec<Vec<Cx>>> = at.iter().map(|q| q.iter().map(Wave::exact).collect()).collect();
        picture.points = at.iter().map(|q| q.iter().map(Wave::sample).collect()).collect();
        let kind = if at.is_empty() { "交わりは空集合".to_string() } else { format!("交わりは点 {} 個: {}", at.len(), at.iter().map(|q| point_face(q)).collect::<Vec<_>>().join(", ")) };
        let some = !at.is_empty();
        return Some(Met { points: exact, rough: Vec::new(), wide: false, some, kind, notes: vec![count(v.len())], drawn: Vec::new(), picture });
    }
    // 根を平方根で書けない式は、小数で
    if kept.len() != 1 {
        return None;
    }
    let mut c = vec![C::new(0.0, 0.0); degree as usize + 1];
    kept[0].t.iter().for_each(|(e, v)| c[e[0] as usize] = v.sample());
    let v = if degree == 0 { Vec::new() } else { crate::views::complex_sets::zeros::polynomial_roots(&c).or_else(|| simple_roots(&c))? };
    let rough: Vec<Vec<C>> = v.iter().map(|x| picture.at.iter().map(|f| f.at(std::slice::from_ref(x))).collect()).collect();
    picture.points = rough.clone();
    let kind = if v.is_empty() { "交わりは空集合".to_string() } else { format!("交わりは点 {} 個（近似）: {}", v.len(), rough.iter().map(|q| rough_point(q)).collect::<Vec<_>>().join(", ")) };
    let points = v.is_empty().then(Vec::new);
    Some(Met { points, some: degree > 0, rough, wide: false, kind, notes: vec![count(v.len())], drawn: Vec::new(), picture })
}

// ---------------------------------------------------------------------------
// 行
// ---------------------------------------------------------------------------

/// 並べた点の集合 $\{(0,0),(1,i)\}$・$\emptyset$
pub(super) fn finite(text: &str, params: &Params) -> Option<Vec<Vec<Cx>>> {
    let s = crate::views::complex_sets::written(|| crate::parser::parse_set(text, &crate::expand::names())).ok()?;
    let s = if let SetE::Named(n) = &s { crate::expand::set_def_written(n)? } else { s };
    match s {
        SetE::Empty => Some(Vec::new()),
        SetE::Finite(v) => v.iter().map(|e| {
            let open = RefCell::new(Vec::new());
            let (r, e) = (Reader { names: &[], params, open: &open }, spread(e, params));
            let v = r.vector(&e).or_else(|| Some(vec![r.read(&e)?]))?;
            v.iter().map(|f| f.as_constant()?.exact()).collect()
        }).collect(),
        _ => None,
    }
}

/// 関係の行の両辺と記号
fn related(line: &str) -> Option<(&str, char, &str)> {
    let parts = split(line, |c| matches!(c, '=' | '≠' | '⊂' | '⊆' | '⇒' | '⇔' | '∧' | '∨' | ',' | ';' | '<' | '>' | '∈' | '∉'));
    let [a, b] = parts[..] else { return None };
    let op = line[a.as_ptr() as usize - line.as_ptr() as usize + a.len()..].trim_start().chars().next()?;
    matches!(op, '=' | '≠' | '⊂' | '⊆').then_some((a.trim(), op, b.trim()))
}

fn meets(t: &str, page: &Page) -> bool {
    t.contains('∩') && (t.contains('ℂ') || page.lines.iter().any(|l| l.contains('ℂ')))
}

pub(super) fn row(page: &Page, line: &str) -> Option<(String, Told)> {
    if line.starts_with("@forall(") || line.starts_with("@exists(") {
        return some_real(page, line);
    }
    if line.contains(['∪', '∖', '△']) || line.contains("@forall") || line.contains("@exists") {
        return None;
    }
    if meets(line, page) || line.contains("∅") || line.contains('=') && page.lines.iter().any(|l| l != line && meets(l, page)) {
        if let Some(r) = crossing(page, line) {
            return Some(r);
        }
    }
    pulled_row(page, line)
}

/// 交わりの行・交わりの主張の行・点の個数の行
fn crossing(page: &Page, line: &str) -> Option<(String, Told)> {
    let run = |t: &str| {
        let t = scaled_reals(t).unwrap_or_else(|| t.to_string());
        page.with(&t, |t| Ok(met(t, page.params))).ok().flatten()
    };
    let mut told = Told::default();
    told.uses(uses(page, line));
    let size = |t: &str| t.strip_prefix("abs").map(str::trim).filter(|r| r.starts_with('(') && matching(r) == Some(r.len() - 1)).map(|r| r[1..r.len() - 1].trim().to_string());
    let Some((left, op, right)) = related(line) else {
        if let Some(inner) = size(line) {
            let m = run(&inner)?;
            let n = m.points.as_ref().map(Vec::len).or((!m.rough.is_empty()).then_some(m.rough.len()))?;
            m.notes.iter().for_each(|t| told.note(t.clone()));
            return Some((n.to_string(), told));
        }
        let m = run(line)?;
        return Some((super::keep(Drawn { kind: m.kind, notes: m.notes.into_iter().chain(m.drawn).collect(), uses: told.names.clone(), picture: m.picture }), told));
    };
    // 名前だけの左辺の = は、定義の行（前の行で決めた名前なら、等しいという主張）
    if op == '=' && name_of(left).is_some() && page.lines.iter().find(|l| l.split_once('=').is_some_and(|(h, _)| h.trim() == left)).is_none_or(|l| l == line) {
        return None;
    }
    if let (Some(inner), true) = (size(left), matches!(op, '=' | '≠')) {
        let m = run(&inner)?;
        let n = m.points.as_ref().map(Vec::len).or((!m.rough.is_empty()).then_some(m.rough.len()))?;
        m.notes.iter().for_each(|t| told.note(t.clone()));
        told.note(m.kind);
        return Some((format!("{n}{op}{right}"), told));
    }
    let (m, other, flipped) = match (run(left), run(right)) {
        (Some(m), None) => (m, right, false),
        (None, Some(m)) => (m, left, true),
        _ => return None,
    };
    let v = page.with(other, |t| Ok(finite(t, page.params))).ok().flatten()?;
    m.notes.iter().for_each(|t| told.note(t.clone()));
    let has = |list: &[Vec<Cx>], p: &Vec<Cx>| list.contains(p);
    let (same, why) = match &m.points {
        Some(own) => {
            let (a, b) = (own.iter().find(|p| !has(&v, p)), v.iter().find(|p| !has(own, p)));
            let gone = if op == '=' || op == '≠' { a.or(b) } else if flipped { b } else { a };
            (gone.is_none(), match gone {
                Some(p) => format!("{} は片方だけに入ります。{}", tuple_face(p), m.kind),
                None => m.kind.clone(),
            })
        }
        // 点が有限個で、その座標を平方根で書けないときと、曲線のとき
        None if m.some && (v.is_empty() || m.wide) && !(flipped && op != '=' && op != '≠') => (false, m.kind.clone()),
        None => return None,
    };
    Some((verdict((op != '≠') == same, &why), told))
}

/// `@exists(s) @exists(t) 等式`・`@forall(s) @forall(t) a≠b`（文字は実数。虚数単位のある式だけ）の真偽を、引き戻した集合が空かから
fn some_real(page: &Page, line: &str) -> Option<(String, Told)> {
    let exists = line.starts_with("@exists(");
    let head = if exists { "@exists" } else { "@forall" };
    let (mut rest, mut names) = (line, Vec::new());
    while let Some(r) = rest.strip_prefix(head) {
        let e = matching(r).filter(|_| r.starts_with('('))?;
        let (v, home) = r[1..e].split_once('∈').unwrap_or((&r[1..e], "ℝ"));
        if !matches!(home.trim(), "ℝ" | "[-∞,∞]") {
            return None;
        }
        names.extend(split(v, |c| c == ',').into_iter().map(name_of).collect::<Option<Vec<_>>>()?);
        rest = r[e + 1..].trim_start();
    }
    let body = crate::views::set_of_sets::bare(rest);
    let sides = split(body, |c| c == if exists { '=' } else { '≠' });
    let [a, b] = sides[..] else { return None };
    if names.is_empty() || names.len() > 3 || body.contains(['@', '⦃', '∧', '∨', '⇒', '⇔', '<', '>', '∈', ';', '¬']) || exists == body.contains('≠') || body.matches('=').count() > 1 {
        return None;
    }
    // 角の入った式だけ（ほかは、今までの道が答える）
    if !["e^(", "cos", "sin"].iter().any(|w| body.contains(w)) || !crate::parser::tokenize(body).is_ok_and(|t| t.iter().any(|t| matches!(t.tok, crate::parser::Tok::Const(crate::parser::Constant::I)))) {
        return None;
    }
    let own: Vec<String> = names.iter().map(|n| crate::views::written(n)).collect();
    let point = if let [one] = &own[..] { one.clone() } else { format!("( {} )", own.join(" , ")) };
    let set = format!("⦃{point}∣({point}∈{})∧({a}={b})⦄", vec!["[-∞,∞]"; own.len()].join("×"));
    let p = page.with(&set, |t| Ok(pulled(t, page.params))).ok().flatten()?;
    let mut told = Told::default();
    told.uses(uses(page, line));
    told.note(p.note);
    let some = p.some?;
    Some((verdict(some == exists, if some { "等式を満たす実数の組があります" } else { "等式を満たす実数の組はありません" }), told))
}

/// 行の中の、引き戻した集合を、解いた形に
fn pulled_row(page: &Page, line: &str) -> Option<(String, Told)> {
    // 定義の行の = の左
    if !line.contains('⦃') {
        return None;
    }
    let mut told = Told::default();
    let mut now = line.to_string();
    let mut from = 0;
    let mut any = false;
    while let Some(a) = now[from..].find('⦃').map(|k| from + k) {
        let end = a + matching(&now[a..])? + '⦄'.len_utf8();
        let set = now[a..end].to_string();
        // 虚数単位を書いた集合だけ（一覧の定義を開き直すので、要るときだけ）
        let imaginary = || crate::parser::tokenize(&set).is_ok_and(|t| t.iter().any(|t| matches!(t.tok, crate::parser::Tok::Const(crate::parser::Constant::I))));
        let real = (set.contains("[-∞,∞]") || set.contains('ℝ')) && imaginary();
        let found = if real && set.contains('=') { page.with(&set, |t| Ok(pulled(t, page.params))).ok().flatten() } else { None };
        match found {
            Some(Pulled { text: Some(t), note, turned, .. }) => {
                now.replace_range(a..end, &t);
                from = a + t.len();
                any = true;
                told.note(note);
                if turned {
                    told.note(TURNED);
                }
            }
            Some(Pulled { cases: Some(c), .. }) if a == 0 && end == now.len() => {
                told.note(TURNED);
                told.uses(uses(page, line));
                return Some((crate::complex_rows::said(c, String::new()), told));
            }
            _ => from = a + '⦃'.len_utf8(),
        }
    }
    told.uses(uses(page, line));
    any.then_some((now, told))
}
