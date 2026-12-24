//! 複素数の集合の入った文（文書 34 の NS4）: 複素数を動く ∀z ∈ A・∃z ∈ A と、集合の包含。
//!
//! 1. 全部の解が正確に分かる方程式の集合（$\{z\mid z^4=1\}$）と有限集合は、要素を 1 つずつ入れる
//! 2. 例（∃）・反例（∀）を、方程式の解と、決まった点の並びから探す。点を入れた文は、所属の判定（[`crate::belongs`]）でちょうど調べる
//! 3. 実部と虚部の実数の文（[`super::region::lower`]）に直して、文の判定（[`crate::judge`]）に渡す
//!
//! どれでも決まらなければ「決められない」と、足りないものを言う。点を入れて調べただけの答えを「全部で成り立つ」とは言わない。

use super::condition::and;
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

fn listed_in(s: &SetE, depth: usize) -> Option<Vec<Expr>> {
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
        Formula::Quant { range, body, .. } => range.as_ref().is_some_and(|r| is_complex(r) || super::inside(r)) || mentions(body),
        Formula::Not(a) => mentions(a),
        Formula::And(v) | Formula::Or(v) => v.iter().any(mentions),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => mentions(a) || mentions(b),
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
        }
        [] => {}
    }
    Some(Seen::Nothing)
}

/// 複素数の値の文: −i・1/2+(√3/2)i
fn text((re, im): &(Expr, Expr)) -> String {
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
    let mut found = decided(&region::hidden(f), params)?;
    found.at.iter_mut().for_each(|(n, _)| *n = region::plain_name(n));
    Some(found)
}

fn decided(f: &Formula, params: &Params) -> Option<Found> {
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

/// 決められない理由
fn doubt(f: &Formula) -> &'static str {
    match f {
        Formula::Quant { exists: false, .. } => "反例は見つかりませんが、全部で成り立つことも示せません",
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
    if !["@exists", "@forall", "@unique", "∈", "∉"].iter().any(|q| source.contains(q)) {
        return None;
    }
    let f = super::written(|| crate::parser::parse_formula(source, &crate::expand::names())).ok()?;
    let deep = deep_member(&f);
    // 複素数の集合が無くても、虚数単位の入った式の文（∀t ∈ ℝ, |e^{it}| = 1）は、決まるときだけ
    if !(judge::quantified(&f) && (mentions(&f) || region::mentions_i(&f)) || deep) {
        return None;
    }
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    if free.iter().any(|v| !params.contains_key(v) && !judge::settled(v, params)) {
        return None;
    }
    crate::views::note_sliders(source, params);
    let found = decide(&f, params);
    // 複素数を動く変数が無ければ、決まらないときは今までの道でも調べる
    if found.as_ref().is_none_or(|f| f.truth.is_none()) && !over_complex(&f) && !deep {
        return None;
    }
    let kind = match found {
        Some(Found { truth: Some(t), at, used }) => return judge::report(Answer::Known(t, at), &used, params),
        Some(_) => format!("真偽は決められません（{}）", doubt(&f)),
        None => "真偽は決められません（集合か式を、実部と虚部の条件に直せません）".into(),
    };
    crate::expand::set_kind(kind);
    Some(Ok(Plot::Multi(Vec::new())))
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
