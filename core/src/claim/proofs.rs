//! 標本からの値（[`super::doubt`]）の入った主張を、値を使わずに決め直す（担当 ap1）。
//!
//! | 左辺 | 決め方 |
//! |---|---|
//! | 上限・下限・最大・最小 $\sup_{x\in X}f(x)$・$\sup S$ | $\exists x\in X\ f(x)>c$・$\forall x\in X\ f(x)\le c$ の文（[`crate::judge`]） |
//! | 漸化式の極限 $\lim a_n$（$a_{n+1}=f(a_n)$） | 縮小写像: 区間 $J$ で $\lvert f'\rvert\le q<1$ で $f(J)\subseteq J$、$a_k\in J$ なら、$J$ の不動点に収束する |
//! | 〃 | 単調: 初項と $L$ の間で $f(x)$ が $x$ と $L$ の間にあり $f(L)=L$ なら $L$ に、$x\ge a_k$ で $f(x)>x$ なら $+\infty$ に |
//! | 多変数の極限 | 1 本の道 $(t,0)$・$(t,t)$・$(t,t^2)$ の極限が違えば偽（真とは言わない） |
//!
//! | 差の商 $\lim_{x\to a}\frac{N}{D}$（$N(a)=D(a)=0$） | 滑らかな式なら $\frac{N'(a)}{D'(a)}$ |
//!
//! どれも決まらなければ None（「決められません」のまま）

use super::Rel;
use crate::eval::{Params, Program};
use crate::interval::{Interval, Range};
use crate::parser::{BinOp, Chain, Expr, Formula, SetE};

/// 量化の文字（利用者の書けない名前）
const POINT: &str = "x′";
/// 漸化式の前の項の文字
const TERM: &str = "u′";
/// 縮小写像の区間に入るまで追う項の数
const FOLLOW: usize = 400;

/// 極限・上限の値が数値で求まらなかった行「左 関係 右」の、種類の文（決まらなければ None）
pub(crate) fn settle(source: &str, params: &Params) -> Option<String> {
    if !["@lim(", "@mlim(", "@sup(", "@inf(", "@max(", "@min(", "@supof(", "@infof(", "@maxof(", "@minof("].iter().any(|h| source.contains(h)) {
        return None;
    }
    let chains = crate::parser::parse_system_with(source, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    let ([l, r], [rel]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return None };
    use crate::parser::Rel as R;
    let rel = match (source.contains('≠'), rel) {
        (true, R::Eq) => return None,
        (_, R::Eq) => Rel::Eq,
        (_, R::Lt) => Rel::Lt,
        (_, R::Le) => Rel::Le,
        (_, R::Gt) => Rel::Gt,
        (_, R::Ge) => Rel::Ge,
    };
    // 座標・決めていない文字の残る行は、ほかの道
    let mut used = Vec::new();
    for n in [l, r].into_iter().flat_map(crate::limits_state::row::free) {
        if params.contains_key(&n) {
            used.push(n);
        } else if !crate::expand::is_defined(&n) {
            return None;
        }
    }
    // 漸化式の初項
    for n in crate::expand::isolated(|| [l, r].into_iter().filter_map(|e| step(e, params)).filter_map(|s| if let Expr::Var(v) = s.1 { Some(v) } else { None }).collect::<Vec<_>>()) {
        if !used.contains(&n) {
            used.push(n);
        }
    }
    let number = |e: &Expr| crate::expand::isolated(|| crate::expand::expand(e, params)).ok().and_then(|e| crate::views::measure::number(&e, params)).unwrap_or(f64::NAN);
    let plain = |e: &Expr| if matches!(e, Expr::Binder { .. } | Expr::Op { .. }) { f64::NAN } else { e.infinity_sign().map_or_else(|| number(e), |s| f64::from(s) * f64::INFINITY) };
    let t = verdict(rel, [l, r], [plain(l), plain(r)], params)?;
    crate::expand::note_params(&used);
    Some(format!("{}{}", if t { "成り立つ（真）" } else { "成り立たない（偽）" }, super::when_text(&used, params)))
}

/// 「左 `rel` 右」の真偽
pub(super) fn verdict(rel: Rel, [l, r]: [&Expr; 2], values: [f64; 2], params: &Params) -> Option<bool> {
    let turned = match rel {
        Rel::Lt => Rel::Gt,
        Rel::Le => Rel::Ge,
        Rel::Gt => Rel::Lt,
        Rel::Ge => Rel::Le,
        rel => rel,
    };
    crate::expand::isolated(|| {
        one(rel, l, r, values[1], params).or_else(|| one(turned, r, l, values[0], params))
    })
}

fn one(rel: Rel, e: &Expr, other: &Expr, value: f64, params: &Params) -> Option<bool> {
    extreme(rel, e, other, params).or_else(|| missed(rel, e, other, params)).or_else(|| orbit(rel, e, other, value, params)).or_else(|| quotient(rel, e, other, params)).or_else(|| paths(rel, e, other, params))
}

/// 上限の極限 $\lim\sup_x\lvert g\rvert=c$ は、差が $c$ より大きい値に近づく点の列があれば偽
fn missed(rel: Rel, e: &Expr, other: &Expr, params: &Params) -> Option<bool> {
    if rel != Rel::Eq || other.infinity_sign().is_some() || !matches!(e, Expr::Binder { body, .. } if matches!(&**body, Expr::Binder { op, .. } if matches!(op.as_str(), "sup" | "max")) || matches!(&**body, Expr::Index { .. })) {
        return None;
    }
    let c = crate::exact::term_of(other, params)?;
    let Some(v) = crate::expand::uniform_miss(e, params)?.1 else { return Some(false) };
    let size = if crate::limits_state::apart(&v)? { v } else { crate::exact::term::neg(v) };
    (crate::limits_state::apart(&crate::exact::term::sub(size, c)) == Some(true)).then_some(false)
}

fn relation(a: Expr, rel: crate::parser::Rel, b: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![a, b], rels: vec![rel], pos: vec![0, 0] })
}

fn every(exists: bool, var: &str, range: SetE, body: Formula) -> Formula {
    Formula::Quant { exists, var: var.into(), range: Some(Box::new(range)), body: Box::new(body) }
}

// ---------------------------------------------------------------------------
// 上限・下限
// ---------------------------------------------------------------------------

/// 上限・下限・最大・最小の式の（上の側か、量化の範囲、値の式）
fn searched(e: &Expr) -> Option<(bool, SetE, Expr)> {
    let up = |op: &str| match op {
        "max" | "sup" | "maxof" | "supof" => Some(true),
        "min" | "inf" | "minof" | "infof" => Some(false),
        _ => None,
    };
    let me = || Expr::Var(POINT.into());
    match e {
        Expr::Binder { op, var, args, body } => {
            let [lo, hi, rest @ ..] = args.as_slice() else { return None };
            let ends = if let Some(Expr::Num(v)) = rest.first() { *v as u8 } else { 0 };
            let range = SetE::Interval { lo: lo.clone(), hi: hi.clone(), lo_open: ends & 1 != 0 || lo.infinity_sign().is_some(), hi_open: ends & 2 != 0 || hi.infinity_sign().is_some() };
            Some((up(op)?, range, body.substitute(&|v| (v == var).then(me))))
        }
        Expr::Op { op, args } => {
            let [Expr::Cond(f)] = args.as_slice() else { return None };
            let Formula::Set(s) = &**f else { return None };
            // {f(x) ∣ x ∈ X} は、x を動かす
            if let SetE::Builder { point, cond } = s {
                if let Formula::In(Expr::Var(x), range) = &**cond {
                    if !matches!(point, Expr::Tuple(_)) {
                        return Some((up(op)?, range.clone(), point.substitute(&|v| (v == x).then(me))));
                    }
                }
            }
            Some((up(op)?, s.clone(), me()))
        }
        _ => None,
    }
}

/// 集合の上限 $\sup\{f(x)\mid x\in I\}$ は、式の計算（稠密な角・端の極限）の値と比べる
fn supremum(rel: Rel, e: &Expr, up: bool, range: &SetE, f: &Expr, c: &Expr, params: &Params) -> Option<bool> {
    let Expr::Op { op, .. } = e else { return None };
    if !matches!(op.as_str(), "supof" | "infof") {
        return None;
    }
    let far = |s: f64| Expr::Num(s * f64::INFINITY);
    let args = match range {
        SetE::Numbers('ℝ') => vec![far(-1.0), far(1.0)],
        SetE::Interval { lo, hi, lo_open, hi_open } => {
            let ends = u8::from(*lo_open && lo.infinity_sign().is_none()) | u8::from(*hi_open && hi.infinity_sign().is_none()) << 1;
            let mut v = vec![lo.clone(), hi.clone()];
            if ends != 0 {
                v.push(Expr::Num(f64::from(ends)));
            }
            v
        }
        _ => return None,
    };
    let same = Expr::Binder { op: if up { "sup" } else { "inf" }.into(), var: POINT.into(), args, body: Box::new(f.clone()) };
    let defs = crate::expand::current_defs();
    let (found, _) = crate::exact::with_work_limit(crate::limits_state::eval::LIGHT_WORK, || {
        let mut made = crate::exact::convert::Converter::new(&defs, params);
        made.as_written = true;
        let mut read = |e: &Expr| made.with_letters(&[], &[], e).ok();
        sign(&read(&same)?, &read(c)?)
    });
    found.map(|o| rel.accepts(o))
}

/// 2 つの数の式の大小を、式の計算で（$\ln e^{1/2}$・$\sqrt{1/2}\,e^{-1/2}=1/\sqrt{2e}$。示せなければ None）
pub(crate) fn order_of_values(a: &Expr, b: &Expr, params: &Params) -> Option<std::cmp::Ordering> {
    let defs = crate::expand::current_defs();
    crate::exact::with_work_limit(crate::limits_state::eval::LIGHT_WORK, || {
        let mut made = crate::exact::convert::Converter::new(&defs, params);
        made.as_written = true;
        let mut read = |e: &Expr| made.with_letters(&[], &[], e).ok();
        sign(&read(a)?, &read(b)?)
    })
    .0
}

/// 2 つの厳密な数の大小（示せなければ None）
fn sign(a: &crate::exact::term::Term, b: &crate::exact::term::Term) -> Option<std::cmp::Ordering> {
    use std::cmp::Ordering;
    if !a.is_number() || !b.is_number() {
        return None;
    }
    let gap = crate::exact::commands::expand(&crate::exact::term::sub(a.clone(), b.clone()));
    if crate::limits_state::shown_zero(&gap) {
        return Some(Ordering::Equal);
    }
    crate::exact::term::is_real_number(&gap).then_some(())?;
    crate::limits_state::apart(&gap).map(|up| if up { Ordering::Greater } else { Ordering::Less })
}

fn extreme(rel: Rel, e: &Expr, c: &Expr, params: &Params) -> Option<bool> {
    use crate::parser::Rel as R;
    let (up, range, f) = searched(e)?;
    // min_{|v|=1} |Av| の v はベクトル。数として調べると、|Av| が行列式になる
    if crate::relation::optimum::ball::moves_vectors(&range, params) {
        return None;
    }
    if let Some(t) = supremum(rel, e, up, &range, &f, c, params) {
        return Some(t);
    }
    // 臨界点と端での値で。最大・最小は、その値を取る点があるときだけ
    let named = match e {
        Expr::Binder { op, .. } | Expr::Op { op, .. } => op.as_str(),
        _ => "",
    };
    if let Some((order, taken)) = crate::expand::isolated(|| crate::judge::peaks::compare(up, POINT, Some(&range), &f, c, params)) {
        if taken || matches!(named, "sup" | "inf" | "supof" | "infof") {
            return Some(rel.accepts(order));
        }
    }
    let says = |exists: bool, r: R| {
        let f = every(exists, POINT, range.clone(), relation(f.clone(), r, c.clone()));
        crate::judge::tried(&f, params)
    };
    let (past, within) = if up { (R::Gt, R::Le) } else { (R::Lt, R::Ge) };
    // c を超える値があるか（上限 > c）
    let over = says(true, past).or_else(|| says(false, within).map(|t| !t))?;
    // 上の側にそろえた関係で答える
    let rel = match (up, rel) {
        (false, Rel::Lt) => Rel::Gt,
        (false, Rel::Le) => Rel::Ge,
        (false, Rel::Gt) => Rel::Lt,
        (false, Rel::Ge) => Rel::Le,
        (_, rel) => rel,
    };
    match (rel, over) {
        (Rel::Gt | Rel::Ge | Rel::Ne, true) => Some(true),
        (Rel::Lt | Rel::Le | Rel::Eq, true) => Some(false),
        (Rel::Le, false) => Some(true),
        (Rel::Gt, false) => Some(false),
        // 上限 ≤ c。等しいかは、上限の定義の文で
        (_, false) => {
            let op = if up { "supof" } else { "infof" };
            let set = if f == Expr::Var(POINT.into()) { range } else { SetE::Builder { point: f, cond: Box::new(Formula::In(Expr::Var(POINT.into()), range)) } };
            let same = crate::judge::extreme_tried(op, &set, c, params)?;
            Some(match rel {
                Rel::Eq | Rel::Ge => same,
                _ => !same,
            })
        }
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 漸化式の極限
// ---------------------------------------------------------------------------

/// $a_{n+1}=f(a_n)$（番号を直に使わない）の、$f$ と初項の式
fn step(e: &Expr, params: &Params) -> Option<(Expr, Expr)> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    let (Expr::Index { name, index }, [to]) = (&**body, args.as_slice()) else { return None };
    if !matches!(op.as_str(), "lim" | "seqlim") || to.infinity_sign() != Some(1) || !matches!(&**index, Expr::Var(v) if v == var) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let (n, _, rule) = defs.seq(name)?.plain_step()?;
    // 規則は a_(n+1)=…a_(n)… の形だけ
    let f = rule.rewrite(&|x| match x {
        Expr::Index { name: a, index } if a == name && matches!(&**index, Expr::Var(v) if v == n) => Some(Expr::Var(TERM.into())),
        _ => None,
    });
    if f.uses_var(n) || !f.uses_var(TERM) || format!("{f:?}").contains("Index") {
        return None;
    }
    let first = crate::expand::first_term(name, params)?;
    let start = Expr::Var(format!("{name}{first}"));
    Some((f, start))
}

fn orbit(rel: Rel, e: &Expr, other: &Expr, value: f64, params: &Params) -> Option<bool> {
    let (f, start) = step(e, params)?;
    // 初項が動かない点なら、ずっとその値
    if super::sign_of_difference(&put(&f, &start), &start, params) == Some(std::cmp::Ordering::Equal) {
        return super::sign_of_difference(&start, other, params).map(|o| rel.accepts(o));
    }
    if let Some((at, pad)) = contraction(&f, &start, params) {
        if value.is_finite() && (at - value).abs() > pad + 1e-9 * (1.0 + value.abs()) {
            return Some(match rel {
                Rel::Lt | Rel::Le => at < value,
                Rel::Gt | Rel::Ge => at > value,
                Rel::Ne => true,
                _ => false,
            });
        }
        // ただ 1 つの不動点が、書いた値か
        let there = put(&f, other);
        if value.is_finite() && super::sign_of_difference(&there, other, params) == Some(std::cmp::Ordering::Equal) {
            return Some(matches!(rel, Rel::Eq | Rel::Le | Rel::Ge));
        }
        return None;
    }
    let to = monotone(&f, &start, other, params)?;
    use std::cmp::Ordering::{Equal, Greater};
    // 極限と右辺の大小
    let order = match to {
        Goes::There => Equal,
        Goes::Up if other.infinity_sign() == Some(1) => Equal,
        Goes::Up => Greater,
    };
    Some(rel.accepts(order))
}

fn put(f: &Expr, at: &Expr) -> Expr {
    f.substitute(&|v| (v == TERM).then(|| at.clone()))
}

/// 縮小写像になる区間に項が入れば、極限のある所（中心と幅）
fn contraction(f: &Expr, start: &Expr, params: &Params) -> Option<(f64, f64)> {
    let f = crate::expand::expand(f, params).ok()?;
    let slope = crate::diff::diff(&f, TERM).ok()?;
    let compile = |e: &Expr| Program::compile_with(e, &[TERM], params).ok().filter(Program::supports_interval);
    let (f, slope) = (compile(&f)?, compile(&slope)?);
    let over = |p: &Program, i: Interval| match p.eval_interval(&[i]) {
        Range::Known(i) if i.lo.is_finite() && i.hi.is_finite() => Some(i),
        _ => None,
    };
    let first = crate::views::measure::number(&crate::expand::expand(start, params).ok()?, params)?;
    let mut x = Interval::new(first, first);
    for _ in 0..FOLLOW {
        let c = 0.5 * (x.lo + x.hi);
        let half = 0.5 * (x.hi - x.lo);
        for r in [1e-6, 1e-4, 1e-3, 1e-2, 0.05, 0.2, 0.5].map(|r| r * (1.0 + c.abs())) {
            let (Some(d), Some(v)) = (over(&slope, Interval::new(c - r, c + r)), over(&f, Interval::new(c, c))) else { continue };
            let q = d.lo.abs().max(d.hi.abs());
            let gap = (v.lo - c).abs().max((v.hi - c).abs());
            // f(J) ⊆ J（|f(x) − c| ≤ q r + |f(c) − c|）で、x の入る項が J の中
            if q < 0.999 && half <= r && gap <= (1.0 - q) * r {
                let pad = gap / (1.0 - q);
                // 極限がはっきりするまで、もう少し追う
                if pad <= 1e-7 * (1.0 + c.abs()) {
                    return Some((c, pad));
                }
                break;
            }
        }
        // f(x) = f(c) + f′(ξ)(x − c)。x をそのまま入れるより、同じ文字の重なりで広がらない
        let (at, d) = (over(&f, Interval::new(c, c))?, over(&slope, x)?);
        let wide = d.lo.abs().max(d.hi.abs()) * half * (1.0 + 1e-12);
        x = Interval::new(at.lo - wide, at.hi + wide);
        if x.hi - x.lo > 1.0 + c.abs() {
            return None;
        }
    }
    None
}

enum Goes {
    /// 書いた値に近づく
    There,
    /// $+\infty$ へ
    Up,
}

/// 単調に動く列の行き先
fn monotone(f: &Expr, start: &Expr, goal: &Expr, params: &Params) -> Option<Goes> {
    use crate::parser::Rel as R;
    let me = || Expr::Var(TERM.into());
    let truth = |f: Formula| crate::judge::tried(&f, params) == Some(true);
    let mut from = start.clone();
    for _ in 0..2 {
        // f(x) > x が先の全部で成り立てば、上がり続けて、止まる所（不動点）も無い
        let tail = SetE::Interval { lo: from.clone(), hi: Expr::Num(f64::INFINITY), lo_open: false, hi_open: true };
        if truth(every(false, TERM, tail, relation(f.clone(), R::Gt, me()))) {
            return Some(Goes::Up);
        }
        if goal.infinity_sign().is_none() && !super::doubt::broken(f) {
            let fixed = super::sign_of_difference(&put(f, goal), goal, params) == Some(std::cmp::Ordering::Equal);
            // 間の x で、f(x) は x より L に近く、L を越えない
            let down = SetE::Interval { lo: goal.clone(), hi: from.clone(), lo_open: true, hi_open: false };
            let up = SetE::Interval { lo: from.clone(), hi: goal.clone(), lo_open: false, hi_open: true };
            let nearer = |range: SetE, down: bool| {
                let (step, stay) = if down { (R::Lt, R::Ge) } else { (R::Gt, R::Le) };
                truth(relation(from.clone(), if down { R::Gt } else { R::Lt }, goal.clone())) && truth(every(false, TERM, range.clone(), relation(f.clone(), step, me()))) && truth(every(false, TERM, range, relation(f.clone(), stay, goal.clone())))
            };
            if fixed && (nearer(down, true) || nearer(up, false)) {
                return Some(Goes::There);
            }
        }
        from = put(f, &from);
    }
    None
}

// ---------------------------------------------------------------------------
// 多変数の極限
// ---------------------------------------------------------------------------

/// $\frac{N(x)}{D(x)}$（$N(a)=D(a)=0$、$D'(a)\ne0$、どちらも $a$ のまわりで滑らか）の極限は $\frac{N'(a)}{D'(a)}$
fn quotient(rel: Rel, e: &Expr, other: &Expr, params: &Params) -> Option<bool> {
    use crate::exact::{commands::expand, diff::{diff, subst_checked}, term::{div, Term}};
    let Expr::Binder { op, var, args, body } = e else { return None };
    let Expr::Bin(BinOp::Div, top, bottom) = &**body else { return None };
    if op != "lim" || args.is_empty() || args[0].infinity_sign().is_some() {
        return None;
    }
    let defs = crate::expand::current_defs();
    let letter = [TERM.to_string()];
    let (found, _) = crate::exact::with_work_limit(crate::limits_state::eval::LIGHT_WORK, || {
        let mut c = crate::exact::convert::Converter::new(&defs, params);
        let mut read = |e: &Expr| c.with_letters(&letter, &[], &e.substitute(&|v| (v == var).then(|| Expr::Var(TERM.into())))).ok();
        let (n, d, a, w) = (read(top)?, read(bottom)?, read(&args[0])?, read(other)?);
        if !smooth(&n) || !smooth(&d) || !a.is_number() || !w.is_number() {
            return None;
        }
        let at = |t: &Term| subst_checked(t, TERM, &a).ok().map(|t| expand(&t));
        let slope = |t: &Term| diff(t, TERM).ok().and_then(|t| at(&t));
        let zero = crate::limits_state::shown_zero;
        let (dn, dd) = (slope(&n)?, slope(&d)?);
        if !zero(&at(&n)?) || !zero(&at(&d)?) || crate::limits_state::apart(&dd).is_none() {
            return None;
        }
        sign(&div(dn, dd), &w)
    });
    found.map(|o| rel.accepts(o))
}

/// どこでも滑らかな関数だけの式か（多項式・指数関数・三角関数と、その和・積・合成）
fn smooth(t: &crate::exact::term::Term) -> bool {
    use crate::exact::term::{Atom, Term};
    use crate::functions::Func;
    match t {
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => true,
        t if t.is_number() => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(smooth),
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => smooth(e),
        Term::Pow(b, e) => smooth(b) && e.as_rat().and_then(crate::exact::num::as_int).is_some_and(|k| k >= crate::exact::num::Int::ZERO),
        Term::Fn(Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan | Func::Erf, v) => v.iter().all(smooth),
        _ => false,
    }
}

/// 1 本の道での極限が主張と合わなければ偽
fn paths(rel: Rel, e: &Expr, other: &Expr, params: &Params) -> Option<bool> {
    use crate::views::landau::{exact_limit, Limit};
    let Expr::Binder { op, var, args, body } = e else { return None };
    if op != "mlim" || rel == Rel::Ne || other.infinity_sign().is_some() {
        return None;
    }
    let (names, inside) = crate::parser::unroll_mlim(var, body);
    if names.len() != args.len() || names.len() < 2 {
        return None;
    }
    let t = || Expr::Var(POINT.into());
    let square = || Expr::Bin(BinOp::Mul, Box::new(t()), Box::new(t()));
    let zero = Expr::Num(0.0);
    let n = names.len();
    let mut ways: Vec<Vec<Expr>> = (0..n).map(|k| (0..n).map(|j| if j == k { t() } else { zero.clone() }).collect()).collect();
    ways.push(vec![t(); n]);
    ways.push((0..n).map(|j| if j == 0 { t() } else { square() }).collect());
    for w in ways {
        let along = inside.substitute(&|v| {
            let k = names.iter().position(|x| x == v)?;
            Some(if args[k] == zero { w[k].clone() } else { Expr::Bin(BinOp::Add, Box::new(args[k].clone()), Box::new(w[k].clone())) })
        });
        let gap = Expr::Bin(BinOp::Sub, Box::new(along), Box::new(other.clone()));
        let broken = match exact_limit(&gap, POINT, &zero, 1, params) {
            Limit::Value(v) => match rel {
                Rel::Eq => v != 0.0,
                Rel::Lt => v >= 0.0,
                Rel::Le => v > 0.0,
                Rel::Gt => v <= 0.0,
                Rel::Ge => v < 0.0,
                _ => false,
            },
            Limit::Infinite(_) | Limit::None => rel == Rel::Eq,
            Limit::Unknown => false,
        };
        if broken {
            return Some(false);
        }
    }
    None
}
