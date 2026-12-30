//! 関数の性質を定義のまま書いた文を、微積分の定理で。
//!
//! | 文（$F$ は 1 変数の式、$X$ は数直線か区間） | 使う定理 |
//! |---|---|
//! | $\forall a,b\in X\ (a<b\Rightarrow F(a)<F(b))$（$\le$・$>$・$\ge$ も） | $X$ の内側で $F'$ の符号が変わらない |
//! | $\forall a,b\in X\ (F(a)=F(b)\Rightarrow a=b)$ | 狭い意味で単調 |
//! | $\forall a,b\in X\ \forall t\in[0,1]\ F(ta+(1-t)b)\le tF(a)+(1-t)F(b)$（$\ge$ も） | $X$ の内側で $F''\ge0$ |
//! | $\forall a\in X\ \lim_{x\to a}F(x)=F(a)$ | 連続な関数の和・積・合成 |
//! | $\forall y\in Y\ \exists x\in X\ F(x)=y$ | 端での極限と中間値の定理 |
//! | $\exists T>0\ \forall x\ F(x+T)=F(x)$ | 三角関数の周期の公倍数を入れて、恒等式を確かめる |
//!
//! 符号・恒等式の文は、これまでの判定（`judge`）へ問う。式が範囲のどこでも連続・微分できるかは形から見て（[`continuous`]・[`smooth`]）、
//! 言えなければ答えない。$F'\ge0$ から狭い意味の単調を言うのは、$F$ が解析的で $F'$ がいつも 0 ではないとき（零点は離れている）

use super::monotone::{chain, exponentials, quant, shape, smooth, told};
use super::Answer;
use crate::eval::{Params, Program};
use crate::exact::limit::{Lim, Point};
use crate::exact::term::Term;
use crate::functions::Func;
use crate::interval::{Dec, Interval};
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};

/// 周期を探すとき、基本の周期の何倍まで見るか
const TURNS: i32 = 60;

pub(super) struct Found {
    pub truth: bool,
    pub why: &'static str,
    /// 例・反例にする値
    pub shown: Vec<(String, String)>,
}

fn found(truth: bool, why: &'static str) -> Option<Found> {
    Some(Found { truth, why, shown: Vec::new() })
}

/// 指数・対数・三角関数を含むか（多項式・分数式だけの文は、代数の道が先に答える）
pub(super) fn transcendental(f: &Formula) -> bool {
    let wanted = |shown: &str| shown.contains("Const(E)") || ["Exp", "Ln", "Sin", "Cos", "Tan", "Sinh", "Cosh", "Tanh", "Atan", "Sqrt"].iter().any(|n| shown.contains(&format!("Call({n},")));
    crate::expand::reaches(f, &wanted)
}

pub(super) fn decide(f: &Formula, params: &Params) -> Option<Found> {
    match f {
        Formula::Not(a) => decide(a, params).map(|r| Found { truth: !r.truth, ..r }),
        // 全単射（単射かつ全射）など。1 つでも偽なら偽、全部が真なら真
        Formula::And(v) if v.iter().all(|g| matches!(g, Formula::Quant { .. })) => {
            let each: Vec<Option<bool>> = v
                .iter()
                .map(|g| match super::decide(g, params)?.0 {
                    Answer::Known(t, _) => Some(t),
                    Answer::Open { .. } => None,
                })
                .collect();
            let why = "「かつ」の文を 1 つずつ確かめました";
            if each.contains(&Some(false)) {
                return found(false, why);
            }
            each.iter().all(|t| *t == Some(true)).then(|| found(true, why)).flatten()
        }
        Formula::Quant { .. } => ordered(f, params).or_else(|| one_to_one(f, params)).or_else(|| bent(f, params)).or_else(|| unbroken(f, params)).or_else(|| onto(f, params)).or_else(|| repeating(f, params)),
        _ => None,
    }
}

/// 関数を開いた式
fn open(e: &Expr, params: &Params) -> Option<Expr> {
    crate::expand::isolated(|| crate::expand::expand(e, params)).ok().map(|e| exponentials(&e))
}

/// 数直線か区間か（名前なら、その集合）。無ければ数直線
fn place(s: Option<&SetE>) -> Option<Option<SetE>> {
    match s {
        None | Some(SetE::Numbers('ℝ')) => Some(None),
        Some(s @ SetE::Interval { .. }) => Some(Some(s.clone())),
        Some(SetE::Named(n)) => place(Some(&crate::expand::set_def(n)?)),
        _ => None,
    }
}

/// 端を除いた範囲
fn inside(s: Option<&SetE>) -> Option<SetE> {
    match s? {
        SetE::Interval { lo, hi, .. } => Some(SetE::Interval { lo: lo.clone(), hi: hi.clone(), lo_open: true, hi_open: true }),
        s => Some(s.clone()),
    }
}

fn zero() -> Expr {
    Expr::Num(0.0)
}

fn bin(o: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(o, Box::new(a), Box::new(b))
}

/// 範囲のどこでも `e rel 0`
fn always(e: &Expr, v: &str, rel: Rel, range: Option<&SetE>, params: &Params) -> bool {
    told(&quant(v, range, chain(e.clone(), rel, zero())), params) == Some(true)
}

/// 範囲の全部で定義されていて連続だと、形から分かるか
fn continuous(e: &Expr, v: &str, range: Option<&SetE>, params: &Params) -> bool {
    let go = |e: &Expr| continuous(e, v, range, params);
    let is = |e: &Expr, r: Rel| always(e, v, r, range, params);
    if !e.uses_var(v) {
        return true;
    }
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
        Expr::Neg(a) => go(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => go(a) && go(b),
        Expr::Bin(BinOp::Div, a, b) => go(a) && go(b) && (is(b, Rel::Gt) || is(b, Rel::Lt)),
        Expr::Bin(BinOp::Pow, a, k) => match **k {
            Expr::Num(k) if k.fract() == 0.0 => go(a) && (k >= 0.0 || is(a, Rel::Gt) || is(a, Rel::Lt)),
            _ => matches!(**a, Expr::Num(a) if a > 0.0) && go(k),
        },
        Expr::Call(Func::Exp | Func::Sin | Func::Cos | Func::Atan | Func::Sinh | Func::Cosh | Func::Tanh | Func::Abs, a) => a.iter().all(go),
        Expr::Call(Func::Ln, a) => a.iter().all(go) && is(&a[0], Rel::Gt),
        Expr::Call(Func::Sqrt, a) => a.iter().all(go) && is(&a[0], Rel::Ge),
        Expr::Call(Func::Tan, a) => a.iter().all(go) && is(&Expr::Call(Func::Cos, a.clone()), Rel::Gt),
        _ => false,
    }
}

/// $F$ が範囲で連続で、内側で微分できるとき、内側での $n$ 階の導関数
fn slope(e: &Expr, v: &str, range: Option<&SetE>, n: usize, params: &Params) -> Option<Expr> {
    let inner = inside(range);
    (smooth(e, v, inner.as_ref(), params) && continuous(e, v, range, params)).then(|| crate::diff::diff_n(e, v, n).ok()).flatten().map(|d| exponentials(&d))
}

/// 導関数の符号
#[derive(Clone, Copy, PartialEq)]
enum Sign {
    /// 0 以上で、いつも 0 ではない
    Up,
    Down,
    /// 正の所も負の所もある
    Both,
}

/// `d` の、範囲の内側での符号
fn sign_of(d: &Expr, v: &str, range: Option<&SetE>, params: &Params) -> Option<Sign> {
    let inner = inside(range);
    let ask = |r: Rel| {
        let f = quant(v, inner.as_ref(), chain(d.clone(), r, zero()));
        told(&f, params).or_else(|| super::truth(&f, params))
    };
    let up = ask(Rel::Ge);
    let sign = match up {
        Some(true) => Sign::Up,
        _ => match (up, ask(Rel::Le)) {
            (_, Some(true)) => Sign::Down,
            (Some(false), Some(false)) => return Some(Sign::Both),
            _ => return None,
        },
    };
    (ask(Rel::Eq) == Some(false)).then_some(sign)
}

/// 単調
fn ordered(f: &Formula, params: &Params) -> Option<Found> {
    let (range, v, e, rel) = shape(f, params)?;
    let (a, b, ..) = two(f)?;
    // 小さいほうの文字を先に
    let names = if *a == v { (a, b) } else { (b, a) };
    let range = place(range)?;
    let range = range.as_ref();
    let sign = sign_of(&slope(&e, &v, range, 1, params)?, &v, range, params)?;
    if sign == Sign::Both {
        let mut no = found(false, "導関数が正の所も負の所もあるので、単調ではありません")?;
        no.shown = pair(&e, &v, range, params, &|p, q, _| match rel {
            Rel::Lt | Rel::Le => p.0 > q.1,
            _ => p.1 < q.0,
        })
        .map(|(a, b)| vec![(names.0.clone(), a), (names.1.clone(), b)])
        .unwrap_or_default();
        return Some(no);
    }
    let wanted = matches!(rel, Rel::Lt | Rel::Le);
    found((sign == Sign::Up) == wanted, "導関数の符号が範囲の中で変わらないので、値の大小は決まった向きです（平均値の定理）")
}

/// 値を囲う幅（下・上）
type Span = (f64, f64);

/// 簡単な数の組 $p<q$ のうち、`broken`（$F(p)$・$F(q)$・真ん中での値の幅を見る）が成り立つもの。値は、丸めを入れた区間で囲う
fn pair(e: &Expr, v: &str, range: Option<&SetE>, params: &Params, broken: &dyn Fn(Span, Span, Span) -> bool) -> Option<(String, String)> {
    let mut near = params.clone();
    near.remove(v);
    let p = Program::compile_with(e, &[v], &near).ok().filter(Program::supports_interval)?;
    let at = |x: f64| {
        let y = p.eval_interval_dec(&[Interval { lo: x, hi: x }]);
        (y.dec >= Dec::Def && !y.is_empty()).then_some((y.lo, y.hi))
    };
    let inner = inside(range);
    let within = |x: f64| match &inner {
        Some(SetE::Interval { lo, hi, .. }) => matches!((crate::logic::end_value(lo, params), crate::logic::end_value(hi, params)), (Some(a), Some(b)) if a + 1e-9 < x && x < b - 1e-9),
        _ => true,
    };
    let mut points: Vec<f64> = (-20..=20).map(|k| f64::from(k) / 2.0).chain([0.25, 0.75, 0.125, 0.875]).filter(|x| within(*x)).collect();
    points.sort_by(f64::total_cmp);
    let mut found: Vec<(f64, f64)> = Vec::new();
    for (k, a) in points.iter().enumerate() {
        for b in &points[k + 1..] {
            if let (Some(p), Some(q), Some(m)) = (at(*a), at(*b), at(0.5 * (a + b))) {
                if broken(p, q, m) {
                    found.push((*a, *b));
                }
            }
        }
    }
    // 0 に近い、短い数の組
    let cost = |x: &(f64, f64)| x.0.abs() + x.1.abs() + if x.0.fract() == 0.0 { 0.0 } else { 3.0 } + if x.1.fract() == 0.0 { 0.0 } else { 3.0 };
    let (a, b) = found.into_iter().min_by(|x, y| cost(x).total_cmp(&cost(y)))?;
    Some((format!("= {a}"), format!("= {b}")))
}

/// 2 つの ∀ の文 `∀a∈X ∀b∈X 中身`
fn two(f: &Formula) -> Option<(&String, &String, Option<&SetE>, &Formula)> {
    let Formula::Quant { exists: false, var: a, range: ra, body } = f else { return None };
    let Formula::Quant { exists: false, var: b, range: rb, body } = &**body else { return None };
    (ra == rb).then_some((a, b, ra.as_deref(), &**body))
}

fn equation(f: &Formula) -> Option<(&Expr, &Expr)> {
    match f {
        Formula::Chain(Chain { exprs, rels, .. }) if rels == &[Rel::Eq] => Some((&exprs[0], &exprs[1])),
        _ => None,
    }
}

fn put(e: &Expr, v: &str, to: &Expr) -> Expr {
    e.substitute(&|n: &str| (n == v).then(|| to.clone()))
}

fn var(v: &str) -> Expr {
    Expr::Var(v.into())
}

/// 単射
fn one_to_one(f: &Formula, params: &Params) -> Option<Found> {
    let (a, b, range, body) = two(f)?;
    let Formula::Implies(given, then) = body else { return None };
    let ((l, r), (p, q)) = (equation(given)?, equation(then)?);
    if ![(var(a), var(b)), (var(b), var(a))].contains(&(p.clone(), q.clone())) {
        return None;
    }
    let (l, r) = if l.uses_var(a) { (open(l, params)?, open(r, params)?) } else { (open(r, params)?, open(l, params)?) };
    if l.uses_var(b) || put(&l, a, &var(b)) != r {
        return None;
    }
    let range = place(range)?;
    if sign_of(&slope(&l, a, range.as_ref(), 1, params)?, a, range.as_ref(), params)? == Sign::Both {
        return found(false, "導関数が正の所も負の所もある連続な関数なので、同じ値を 2 回とります");
    }
    found(true, "導関数の符号が変わらないので、狭い意味で単調です。違う点の値は違います")
}

/// 掛ける 1・0 と足す 0 を片づける
fn folded(e: &Expr) -> Expr {
    e.rewrite(&|x| {
        let Expr::Bin(o, a, b) = x else { return None };
        let (a, b) = (folded(a), folded(b));
        let is = |e: &Expr, n: f64| matches!(e, Expr::Num(v) if *v == n);
        Some(match o {
            BinOp::Mul if is(&a, 0.0) || is(&b, 0.0) => zero(),
            BinOp::Mul if is(&a, 1.0) => b,
            BinOp::Mul if is(&b, 1.0) => a,
            BinOp::Add if is(&a, 0.0) => b,
            BinOp::Add | BinOp::Sub if is(&b, 0.0) => a,
            BinOp::Sub if is(&a, 1.0) && is(&b, 1.0) => zero(),
            _ => bin(*o, a, b),
        })
    })
}

/// `made` が、`e` の文字 `v` の所に $ta+(1-t)b$ を入れた式か
fn filled(e: &Expr, v: &str, made: &Expr, inner: &dyn Fn(&Expr) -> bool) -> bool {
    if matches!(e, Expr::Var(n) if n == v) {
        return inner(made);
    }
    let all = |a: &[Expr], b: &[Expr]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| filled(a, v, b, inner));
    match (e, made) {
        (Expr::Neg(a), Expr::Neg(b)) => filled(a, v, b, inner),
        (Expr::Bin(o, a, b), Expr::Bin(p, c, d)) => o == p && filled(a, v, c, inner) && filled(b, v, d, inner),
        (Expr::Call(g, a), Expr::Call(h, b)) => g == h && all(a, b),
        _ => !e.uses_var(v) && e == made,
    }
}

/// 下に凸・上に凸
fn bent(f: &Formula, params: &Params) -> Option<Found> {
    let (a, b, range, body) = two(f)?;
    let Formula::Quant { exists: false, var: t, range: Some(weight), body } = body else { return None };
    let SetE::Interval { lo: Expr::Num(lo), hi: Expr::Num(hi), lo_open, hi_open } = &**weight else { return None };
    if (*lo, *hi) != (0.0, 1.0) {
        return None;
    }
    // a ≠ b ⇒ … の形は、狭い意味の凸
    let (body, apart) = match &**body {
        Formula::Implies(given, then) => match &**given {
            Formula::Ne(p, q) if [(var(a), var(b)), (var(b), var(a))].contains(&(p.clone(), q.clone())) => (&**then, true),
            _ => return None,
        },
        body => (body, false),
    };
    let Formula::Chain(Chain { exprs, rels, .. }) = body else { return None };
    let ([l, r], [rel]) = (&exprs[..], &rels[..]) else { return None };
    let (l, r) = (open(l, params)?, open(r, params)?);
    let one = |chord: &Expr, v: &str, w: f64| Some(put(&folded(&put(chord, t, &Expr::Num(w))), v, &var(a))).filter(|e| !e.uses_var(b) || v == b);
    // どちらの辺が弦（t F(a) + (1−t) F(b)）か
    let (e, down) = [(&l, &r, true), (&r, &l, false)].into_iter().find_map(|(curve, chord, left)| {
        let e = [(a, 1.0), (b, 1.0)].into_iter().find_map(|(v, w)| one(chord, v, w).filter(|e| e.uses_var(a) && !e.uses_var(b)))?;
        let (at_a, at_b) = (e.clone(), put(&e, a, &var(b)));
        let named = chord.rewrite(&|x| if *x == at_a { Some(var("cvxp")) } else if *x == at_b { Some(var("cvxq")) } else { None });
        if named.uses_var(a) || named.uses_var(b) {
            return None;
        }
        // 弦の重みと、中の点の重みは、同じ向き
        let way = super::convex::between(&named, "cvxp", "cvxq", t, params)?;
        let mix = |e: &Expr| super::convex::between(e, a, b, t, params) == Some(way);
        filled(&e, a, curve, &mix).then_some((e, left == matches!(rel, Rel::Lt | Rel::Le)))
    })?;
    let strict = matches!(rel, Rel::Lt | Rel::Gt);
    if *rel == Rel::Eq || strict && !(apart && *lo_open && *hi_open) {
        return None;
    }
    let range = place(range)?;
    let range = range.as_ref();
    let d = slope(&e, a, range, 2, params)?;
    let sign = sign_of(&d, a, range, params)?;
    if sign == Sign::Both {
        let mut no = found(false, "2 階の導関数が正の所も負の所もあるので、曲がる向きが途中で変わります")?;
        // 真ん中の値と、両端の値の平均
        no.shown = pair(&e, a, range, params, &|p, q, m| if down { 2.0 * m.0 > p.1 + q.1 + 1e-9 } else { 2.0 * m.1 < p.0 + q.0 - 1e-9 })
            .map(|(p, q)| vec![(a.clone(), p), (b.clone(), q), (t.clone(), "= 1/2".into())])
            .unwrap_or_default();
        return Some(no);
    }
    found((sign == Sign::Up) == down, "2 階の導関数の符号が、範囲の中で変わりません")
}

/// どの点でも、極限が点での値
fn unbroken(f: &Formula, params: &Params) -> Option<Found> {
    let Formula::Quant { exists: false, var: a, range, body } = f else { return None };
    let (l, r) = equation(body)?;
    let (Expr::Binder { op, var: v, args, body }, at) = (if matches!(l, Expr::Binder { .. }) { (l, r) } else { (r, l) }) else { return None };
    if op != "lim" || args.first() != Some(&var(a)) || body.uses_var(a) {
        return None;
    }
    let range = place(range.as_deref())?;
    // 両側からの極限なので、端の点は入れない
    if matches!(&range, Some(SetE::Interval { lo_open, hi_open, .. }) if !lo_open || !hi_open) {
        return None;
    }
    let e = open(body, params)?;
    if put(&e, v, &var(a)) != open(at, params)? || !continuous(&e, v, range.as_ref(), params) {
        return None;
    }
    found(true, "範囲全体で定義された、連続な関数の和・積・合成です")
}

/// 端での極限
pub(super) fn toward(e: &Expr, v: &str, end: &Expr, side: i32, params: &Params) -> Option<Lim> {
    let e = &tails(e, v, end, params);
    crate::exact::with_work_limit(200_000, || {
        let defs = crate::expand::current_defs();
        let mut c = crate::exact::convert::Converter::new(&defs, params);
        let t = c.term_with(vec![(v.to_string(), Term::Sym(v.to_string()))], e).ok()?;
        let (to, side) = match end {
            Expr::Num(x) if x.is_infinite() => (if *x > 0.0 { Point::PlusInf } else { Point::MinusInf }, 0),
            Expr::Neg(x) if matches!(**x, Expr::Num(x) if x.is_infinite()) => (Point::MinusInf, 0),
            end => (Point::Finite(c.term_with(Vec::new(), end).ok()?), side),
        };
        crate::exact::limit::limit(&t, v, &to, side).ok()
    })
    .0
}

/// ∞ へ向かう極限の式の、足した項 $c\,\mathrm{erfc}(u)$・$c\,\mathrm{erf}(u)$ を、極限の値に（$u\to\pm\infty$ のとき。c は定数）
fn tails(e: &Expr, v: &str, end: &Expr, params: &Params) -> Expr {
    let far = |e: &Expr| matches!(e, Expr::Num(x) if x.is_infinite());
    if !(far(end) || matches!(end, Expr::Neg(x) if far(x))) {
        return e.clone();
    }
    let go = |e: &Expr| Box::new(tails(e, v, end, params));
    match e {
        Expr::Neg(a) => Expr::Neg(go(a)),
        Expr::Bin(o @ (BinOp::Add | BinOp::Sub), a, b) => Expr::Bin(*o, go(a), go(b)),
        Expr::Bin(BinOp::Mul, a, b) if !a.uses_var(v) => Expr::Bin(BinOp::Mul, a.clone(), go(b)),
        Expr::Bin(o @ (BinOp::Mul | BinOp::Div), a, b) if !b.uses_var(v) => Expr::Bin(*o, go(a), b.clone()),
        Expr::Call(f @ (Func::Erf | Func::Erfc), u) if u.len() == 1 && u[0].uses_var(v) => match (toward(&u[0], v, end, 0, params), f) {
            (Some(Lim::PlusInf), Func::Erf) => Expr::Num(1.0),
            (Some(Lim::MinusInf), Func::Erf) => Expr::Neg(Box::new(Expr::Num(1.0))),
            (Some(Lim::PlusInf), _) => Expr::Num(0.0),
            (Some(Lim::MinusInf), _) => Expr::Num(2.0),
            _ => e.clone(),
        },
        _ => e.clone(),
    }
}

fn endless(e: &Expr) -> bool {
    matches!(e, Expr::Num(x) if x.is_infinite()) || matches!(e, Expr::Neg(x) if endless(x))
}

/// 全射
fn onto(f: &Formula, params: &Params) -> Option<Found> {
    let Formula::Quant { exists: false, var: y, range: into, body } = f else { return None };
    let Formula::Quant { exists: true, var: x, range, body } = &**body else { return None };
    let (l, r) = equation(body)?;
    let e = if *r == var(y) { l } else if *l == var(y) { r } else { return None };
    let mut ends_use = Vec::new();
    if let Some(SetE::Interval { lo, hi, .. }) = range.as_deref() {
        [lo, hi].into_iter().for_each(|e| e.collect_vars(&mut ends_use));
    }
    if e.uses_var(y) || ends_use.contains(y) {
        return None;
    }
    let e = open(e, params)?;
    let (range, into) = (place(range.as_deref())?, place(into.as_deref())?);
    let range = range.as_ref();
    if !continuous(&e, x, range, params) {
        return None;
    }
    let far = |up: bool| Expr::Num(if up { f64::INFINITY } else { f64::NEG_INFINITY });
    // 範囲の、入っていない端での極限（向きは、範囲の中から）
    let (lo, hi) = match range {
        Some(SetE::Interval { lo, hi, lo_open, hi_open }) => ((lo.clone(), *lo_open || endless(lo)), (hi.clone(), *hi_open || endless(hi))),
        _ => ((far(false), true), (far(true), true)),
    };
    let ends: Vec<Lim> = [(lo, 1), (hi, -1)].into_iter().filter(|(e, _)| e.1).filter_map(|((end, _), side)| toward(&e, x, &end, side, params)).collect();
    // 値がどれだけ小さく（大きく）なれるか
    let reaches = |up: bool| -> bool {
        let (end, open_end) = match &into {
            Some(SetE::Interval { lo, hi, lo_open, hi_open }) => if up { (hi.clone(), *hi_open) } else { (lo.clone(), *lo_open) },
            _ => (far(up), true),
        };
        if endless(&end) {
            return ends.iter().any(|l| matches!((l, up), (Lim::PlusInf, true) | (Lim::MinusInf, false)));
        }
        let beyond = Formula::Quant {
            exists: true,
            var: x.clone(),
            range: range.map(|s| Box::new(s.clone())),
            body: Box::new(chain(e.clone(), if up { Rel::Ge } else { Rel::Le }, end.clone())),
        };
        let past = ends.iter().any(|l| match (l, up) {
            (Lim::PlusInf, true) | (Lim::MinusInf, false) => true,
            (Lim::Value(t), _) if open_end => {
                let defs = crate::expand::current_defs();
                let mut c = crate::exact::convert::Converter::new(&defs, params);
                c.term_with(Vec::new(), &end).ok().and_then(|n| crate::exact::ball::is_zero(&crate::exact::term::sub(t.clone(), n), &mut Vec::new())) == Some(true)
            }
            _ => false,
        });
        past || told(&beyond, params) == Some(true)
    };
    (reaches(false) && reaches(true)).then(|| found(true, "連続な関数で、値が両方の端まで届く（近づく）ので、間の値をすべてとります（中間値の定理）")).flatten()
}

/// 三角関数の中身の、`v` の係数
fn turns(e: &Expr, v: &str, out: &mut Vec<Expr>) {
    match e {
        Expr::Call(g, a) => {
            if matches!(g, Func::Sin | Func::Cos | Func::Tan) && a[0].uses_var(v) {
                if let Some(k) = crate::diff::diff(&a[0], v).ok().filter(|k| !k.uses_var(v)) {
                    out.push(k);
                }
            }
            a.iter().for_each(|x| turns(x, v, out));
        }
        Expr::Neg(a) => turns(a, v, out),
        Expr::Bin(_, a, b) => {
            turns(a, v, out);
            turns(b, v, out);
        }
        _ => {}
    }
}

/// 分母が 60 までの分数なら、その文（$\frac{2\pi}3$ は `2π/3`）
fn fraction_text(v: f64, unit: &str) -> Option<String> {
    let q = (1..=60).find(|q| (v * f64::from(*q) - (v * f64::from(*q)).round()).abs() < 1e-11 * v.abs().max(1.0))?;
    let p = (v * f64::from(q)).round();
    let top = if p == 1.0 && !unit.is_empty() { unit.to_string() } else { format!("{p}{unit}") };
    Some(if q == 1 { top } else { format!("{top}/{q}") })
}

/// 周期がある
fn repeating(f: &Formula, params: &Params) -> Option<Found> {
    let Formula::Quant { exists: true, var: t, range: positive, body } = f else { return None };
    let Formula::Quant { exists: false, var: x, range: None, body } = &**body else { return None };
    let (l, r) = equation(body)?;
    let (l, r) = (open(l, params)?, open(r, params)?);
    let (moved, e) = if l.uses_var(t) { (l, r) } else { (r, l) };
    let sum = |a: &str, b: &str| bin(BinOp::Add, var(a), var(b));
    if e.uses_var(t) || !e.uses_var(x) || ![sum(x, t), sum(t, x)].iter().any(|s| put(&e, x, s) == moved) {
        return None;
    }
    let mut rates = Vec::new();
    turns(&e, x, &mut rates);
    let first = rates.first()?;
    let number = |e: &Expr| crate::logic::end_value(e, params);
    let speed = number(first)?.abs();
    let at = |x0: f64| number(&put(&e, x, &Expr::Num(x0)));
    (1..=TURNS).find_map(|k| {
        let period = std::f64::consts::TAU * f64::from(k) / speed;
        let near = [0.3, 1.1, -2.7].iter().all(|x0| matches!((at(*x0), at(x0 + period)), (Some(a), Some(b)) if (a - b).abs() < 1e-9 * a.abs().max(1.0)));
        if !near {
            return None;
        }
        let turn = bin(BinOp::Mul, Expr::Num(2.0 * f64::from(k)), Expr::Const(Constant::Pi));
        let value = folded(&bin(BinOp::Div, turn, if number(first)? < 0.0 { Expr::Neg(Box::new(first.clone())) } else { first.clone() }));
        let value = match first {
            Expr::Num(n) if n.abs() == 1.0 => bin(BinOp::Mul, Expr::Num(2.0 * f64::from(k)), Expr::Const(Constant::Pi)),
            _ => value,
        };
        let inside = match positive.as_deref() {
            None | Some(SetE::Numbers('ℝ')) => true,
            Some(s) => told(&Formula::In(value.clone(), s.clone()), params) == Some(true),
        };
        let same = quant(x, None, chain(put(&moved, t, &value), Rel::Eq, e.clone()));
        let said = match first {
            Expr::Num(n) => fraction_text(2.0 * f64::from(k) / n.abs(), "π"),
            _ => fraction_text(period, ""),
        };
        let said = said.map_or_else(|| super::told(&super::Given::Near(period)), |s| format!("= {s}"));
        (inside && matches!(super::decide(&same, params), Some((Answer::Known(true, _), _)))).then(|| Found { truth: true, why: "三角関数の周期の公倍数を入れて、どの点でも等しいことを確かめました", shown: vec![(t.clone(), said)] })
    })
}
