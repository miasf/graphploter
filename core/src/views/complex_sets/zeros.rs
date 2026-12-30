//! 方程式 $f(z)=0$ の解の点（文書 26 の SN19）。
//!
//! - $z$ の多項式・分数式（係数は数とスライダー）: 全部の解。アバース法で求めて、重なった解は 1 つにする。分母も 0 になる所は除く
//! - ほかの関数（$e^z=1$・$z^2=\overline z$）: 見えている範囲を、格子の点から始めるニュートン法で。正則な関数なら、範囲の縁を 1 周する
//!   偏角の増え方（偏角の原理）で数え漏れを確かめる
//! - 解の正確な値（$-\frac12+\frac{\sqrt3}2i$・$2^{1/3}e^{2\pi i/3}$）は、候補を作って元の方程式に入れ、厳密値の道で 0 になったものだけを書く

mod enclosed;
pub(crate) mod waves;

use std::f64::consts::{PI, TAU};

use super::{re_name, ROOT};
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::logic::conjuncts;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};
use num_complex::Complex64 as C;

const ZERO: C = C::new(0.0, 0.0);
/// 「または」を開く数の上限（超えたら、今までの道に任せる）
const BRANCHES: usize = 64;
/// 多項式の次数の上限（これより上は、見えている範囲を探す道へ）
const DEGREE: usize = 400;
/// 説明に書く解の数
const SHOWN: usize = 8;

/// 見えている範囲の解しか並べられない方程式の集合か（$e^z=z+2$ など）
pub(crate) fn partial(s: &SetE, params: &Params) -> bool {
    set_has_root(s, 0) && roots(s, params).is_none()
}

/// 論理式の中の、方程式の印のある集合を、解の点の集合に直す。無ければ None
pub(crate) fn points(f: &Formula, params: &Params) -> Option<Formula> {
    if !has_root(f) {
        return None;
    }
    let out = formula(f, params);
    (out != *f).then_some(out)
}

/// 方程式の解の全体を求められた集合の、点の並び（冪集合などの、要素を並べる所から）。
/// 見えている範囲だけを探す方程式（e^z = 1）が混ざるなら None（有限個と言わない）
pub(crate) fn roots(s: &SetE, params: &Params) -> Option<SetE> {
    fn whole(s: &SetE, params: &Params, depth: usize) -> bool {
        let go = |a: &SetE| whole(a, params, depth);
        match s {
            SetE::Named(n) if set_has_root(s, 0) => depth < super::DEPTH && crate::expand::set_def(n).is_some_and(|d| whole(&d, params, depth + 1)),
            SetE::Builder { cond, .. } => branches(&opened(cond, 0)).is_some_and(|v| v.iter().all(|b| all_solved(b, params))),
            SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => go(a) && go(b),
            _ => true,
        }
    }
    // 方程式が z の分数式か、ほかの条件が囲む範囲の中の解を全部求められたか
    fn all_solved(branch: &[Formula], params: &Params) -> bool {
        let Some(d) = equation(branch) else { return !branch.iter().any(has_root) };
        names_of(d).is_some_and(|(re, im)| {
            let z = Unknown { re, im };
            z.fraction(d, params).is_some() || z.enclosed(d, z.frame(&others(branch), params), params).is_some()
        })
    }
    if !set_has_root(s, 0) || !whole(s, params, 0) {
        return None;
    }
    let t = set(s, params);
    (t != *s).then_some(t)
}

fn has_root(f: &Formula) -> bool {
    let two = |a: &Formula, b: &Formula| has_root(a) || has_root(b);
    match f {
        Formula::In(p, s) => is_root(p) || set_has_root(s, 0),
        Formula::Set(s) => set_has_root(s, 0),
        Formula::Not(a) => has_root(a),
        Formula::And(v) | Formula::Or(v) => v.iter().any(has_root),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => two(a, b),
        _ => false,
    }
}

fn set_has_root(s: &SetE, depth: usize) -> bool {
    let go = |a: &SetE| set_has_root(a, depth);
    match s {
        SetE::Builder { cond, .. } => has_root(cond),
        SetE::Named(n) => depth < super::DEPTH && super::is_complex(s) && crate::expand::set_def(n).is_some_and(|d| set_has_root(&d, depth + 1)),
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => go(a) || go(b),
        SetE::Complement(a) | SetE::Boundary(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Exterior(a) => go(a),
        SetE::Product(v) => v.iter().any(go),
        _ => false,
    }
}

fn is_root(p: &Expr) -> bool {
    matches!(p, Expr::Op { op, .. } if op == ROOT)
}

fn formula(f: &Formula, params: &Params) -> Formula {
    let go = |g: &Formula| Box::new(formula(g, params));
    match f {
        Formula::Set(s) => Formula::Set(set(s, params)),
        Formula::In(p, s) => Formula::In(p.clone(), set(s, params)),
        Formula::Not(a) => Formula::Not(go(a)),
        Formula::And(v) => Formula::And(v.iter().map(|g| formula(g, params)).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(|g| formula(g, params)).collect()),
        Formula::Xor(a, b) => Formula::Xor(go(a), go(b)),
        Formula::Iff(a, b) => Formula::Iff(go(a), go(b)),
        Formula::Implies(a, b) => Formula::Implies(go(a), go(b)),
        Formula::Nand(a, b) => Formula::Nand(go(a), go(b)),
        Formula::Nor(a, b) => Formula::Nor(go(a), go(b)),
        _ => f.clone(),
    }
}

/// 集合の中の、方程式の印のある内包を、解の点の集合に
pub(crate) fn set(s: &SetE, params: &Params) -> SetE {
    let bx = |a: &SetE| Box::new(set(a, params));
    match s {
        SetE::Named(n) if set_has_root(s, 0) => crate::expand::set_def(n).map_or_else(|| s.clone(), |d| set(&d, params)),
        SetE::Builder { point, cond } if has_root(cond) => solved(point, cond, params).unwrap_or_else(|| s.clone()),
        SetE::Union(a, b) => SetE::Union(bx(a), bx(b)),
        SetE::Inter(a, b) => SetE::Inter(bx(a), bx(b)),
        SetE::Diff(a, b) => SetE::Diff(bx(a), bx(b)),
        SetE::SymDiff(a, b) => SetE::SymDiff(bx(a), bx(b)),
        SetE::Complement(a) => SetE::Complement(bx(a)),
        SetE::Boundary(a) => SetE::Boundary(bx(a)),
        SetE::Closure(a) => SetE::Closure(bx(a)),
        SetE::Interior(a) => SetE::Interior(bx(a)),
        SetE::Exterior(a) => SetE::Exterior(bx(a)),
        SetE::Product(v) => SetE::Product(v.iter().map(|p| set(p, params)).collect()),
        _ => s.clone(),
    }
}

/// 条件を「または」で分ける（多すぎれば None）
fn branches(f: &Formula) -> Option<Vec<Vec<Formula>>> {
    match f {
        Formula::And(v) => {
            let mut out: Vec<Vec<Formula>> = vec![Vec::new()];
            for g in v {
                let more = branches(g)?;
                if out.len() * more.len() > BRANCHES {
                    return None;
                }
                out = out.iter().flat_map(|a| more.iter().map(move |b| a.iter().chain(b).cloned().collect())).collect();
            }
            Some(out)
        }
        // 方程式の無い「または」は、分けずに 1 つの条件のまま
        Formula::Or(v) if v.iter().any(has_root) => {
            let mut out = Vec::new();
            for g in v {
                out.extend(branches(g)?);
            }
            (out.len() <= BRANCHES).then_some(out)
        }
        f => Some(vec![vec![f.clone()]]),
    }
}

/// 条件の中の、方程式の集合への所属（z ∈ U）を、U の条件に開く
fn opened(f: &Formula, depth: usize) -> Formula {
    match f {
        Formula::In(p, s) if !is_root(p) && depth < super::DEPTH && set_has_root(s, 0) => match crate::logic::member(p, s, &crate::expand::set_def) {
            Ok(g) => opened(&g, depth + 1),
            Err(_) => f.clone(),
        },
        Formula::And(v) => Formula::And(v.iter().map(|g| opened(g, depth)).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(|g| opened(g, depth)).collect()),
        _ => f.clone(),
    }
}

/// 条件の中の、方程式（左辺 − 右辺）
fn equation(branch: &[Formula]) -> Option<&Expr> {
    branch.iter().find_map(|f| match f {
        Formula::In(Expr::Op { op, args }, _) if op == ROOT => args.first(),
        _ => None,
    })
}

/// 方程式のほかの条件
fn others(branch: &[Formula]) -> Vec<&Formula> {
    branch.iter().filter(|f| !matches!(f, Formula::In(p, _) if is_root(p))).collect()
}

/// 解を求められた集合。求められない形なら None（今までの道が描く）
fn solved(point: &Expr, cond: &Formula, params: &Params) -> Option<SetE> {
    let mut found: Vec<Root> = Vec::new();
    let mut solved = false;
    let mut rest: Vec<Formula> = Vec::new();
    for branch in branches(&opened(cond, 0))? {
        let Some(d) = equation(&branch) else {
            rest.push(Formula::And(branch));
            continue;
        };
        let (re, im) = names_of(d)?;
        let z = Unknown { re, im };
        let others = others(&branch);
        let inside = if z.fraction(d, params).is_some() { None } else { z.enclosed(d, z.frame(&others, params), params) };
        let roots = match inside {
            Some(v) => v,
            None => z.solve(d, params)?,
        };
        solved = true;
        for r in roots {
            if z.keeps(&others, r.at, params)? {
                let at = z.image(point, r.at, params)?;
                if found.iter().all(|q| (q.at - at).norm() > 1e-9 * (1.0 + at.norm())) {
                    let text = if z.is_point(point) { r.text } else { None };
                    found.push(Root { at, text, exact: None });
                }
            }
        }
    }
    // 方程式が「ならば」の中などにあるときは、今までの道
    if !solved {
        return None;
    }
    describe(&found);
    let num = |v: f64| if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) };
    let single = !matches!(point, Expr::Tuple(_));
    let dots = SetE::Finite(found.iter().map(|r| if single { num(r.at.re) } else { Expr::Tuple(vec![num(r.at.re), num(r.at.im)]) }).collect());
    let dots = if found.is_empty() { SetE::Empty } else { dots };
    if rest.is_empty() {
        return Some(dots);
    }
    let rest = SetE::Builder { point: point.clone(), cond: Box::new(if rest.len() == 1 { rest.remove(0) } else { Formula::Or(rest) }) };
    Some(SetE::Union(Box::new(rest), Box::new(dots)))
}

/// 点 (a, b) が像 {f(z) ∣ 条件} に入るかを、f(z) = a + bi の解ごとの条件に直す（どれか 1 つが成り立てば入る）。
/// 2 つ目は、解を全部求めたか（偽ならば「入らない」とは言えない）。f の印が無い・点が数でないときは None
pub(crate) fn preimages(p: &Expr, cond: &Formula, params: &Params) -> Option<(Vec<Formula>, bool)> {
    let f = conjuncts(cond).into_iter().find_map(|g| match g {
        Formula::In(Expr::Op { op, args }, _) if op == super::IMAGE => args.first(),
        _ => None,
    })?;
    let Expr::Tuple(v) = p else { return None };
    let [a, b] = v.as_slice() else { return None };
    let w = Expr::Bin(BinOp::Add, Box::new(a.clone()), Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::I)), Box::new(b.clone()))));
    let w = crate::expand::expand(&w, params).ok()?;
    let mut names = Vec::new();
    w.collect_vars(&mut names);
    if names.iter().any(|n| !params.contains_key(n)) {
        return None;
    }
    let (re, im) = names_of(f)?;
    let z = Unknown { re, im };
    let d = Expr::Bin(BinOp::Sub, Box::new(f.clone()), Box::new(w));
    let complete = z.fraction(&d, params).is_some();
    let roots = z.solve(&d, params)?;
    let num = |v: f64| if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) };
    let conds = roots
        .into_iter()
        .map(|r| {
            let (x, y) = r.exact.unwrap_or_else(|| (num(r.at.re), num(r.at.im)));
            crate::logic::substitute(cond, &|n: &str| if n == z.re { Some(x.clone()) } else { (n == z.im).then(|| y.clone()) })
        })
        .collect();
    Some((conds, complete))
}

/// z = ` Re z` + i ` Im z` の多項式の方程式 d = 0 の、正確に書けた解（実部と虚部の式と、値の文）。求められなければ None
pub(super) fn exact_roots(d: &Expr, params: &Params) -> Option<Vec<(Expr, Expr, String)>> {
    let (re, im) = names_of(d)?;
    let z = Unknown { re, im };
    z.fraction(d, params)?;
    Some(z.solve(d, params)?.into_iter().filter_map(|r| r.exact.zip(r.text).map(|((x, y), t)| (x, y, t))).collect())
}

/// 解の個数と値を、説明に
fn describe(found: &[Root]) {
    if found.is_empty() {
        crate::expand::add_note("解は無い");
        return;
    }
    let mut texts: Vec<String> = found.iter().take(SHOWN).map(|r| r.text.clone().unwrap_or_else(|| decimal(r.at))).collect();
    if found.len() > SHOWN {
        texts.push(format!("ほか {} 個", found.len() - SHOWN));
    }
    crate::expand::add_note(&format!("点 {} 個: {}", found.len(), texts.join(", ")));
}

fn decimal(z: C) -> String {
    let short = |v: f64| {
        let t = format!("{:.4}", v.abs());
        t.trim_end_matches('0').trim_end_matches('.').to_string()
    };
    let (a, b) = (short(z.re), short(z.im));
    let sign = if z.re < 0.0 && a != "0" { "−" } else { "" };
    match (a.as_str(), b.as_str()) {
        (_, "0") => format!("≈{sign}{a}"),
        ("0", _) => format!("≈{}{b}i", if z.im < 0.0 { "−" } else { "" }),
        _ => format!("≈{sign}{a}{}{b}i", if z.im < 0.0 { "−" } else { "+" }),
    }
}

/// 解 1 つと、正確な値の文
#[derive(Debug, Clone)]
struct Root {
    at: C,
    text: Option<String>,
    /// 実部と虚部の正確な式
    exact: Option<(Expr, Expr)>,
}

/// 方程式の中の z = ` Re z` + i ` Im z` の、名前の組
fn names_of(d: &Expr) -> Option<(String, String)> {
    let mut names = Vec::new();
    d.collect_vars(&mut names);
    let re: Vec<&String> = names.iter().filter(|n| crate::bound::shown(n).starts_with(" Re ")).collect();
    let [re] = re.as_slice() else { return None };
    let z = crate::bound::shown(re).strip_prefix(" Re ")?;
    debug_assert_eq!(crate::bound::shown(re), re_name(z));
    let im = names.iter().find(|n| crate::bound::shown(n).strip_prefix(" Im ") == Some(z))?;
    Some((re.to_string(), im.clone()))
}

struct Unknown {
    re: String,
    im: String,
}

impl Unknown {
    fn is_z(&self, e: &Expr) -> bool {
        let Expr::Bin(BinOp::Add, a, b) = e else { return false };
        matches!(&**a, Expr::Var(n) if *n == self.re) && matches!(&**b, Expr::Bin(BinOp::Mul, i, v) if matches!(**i, Expr::Const(Constant::I)) && matches!(&**v, Expr::Var(n) if *n == self.im))
    }

    fn is_point(&self, p: &Expr) -> bool {
        matches!(p, Expr::Tuple(v) if matches!(v.as_slice(), [Expr::Var(a), Expr::Var(b)] if *a == self.re && *b == self.im))
    }

    fn program(&self, e: &Expr, params: &Params) -> Option<Program> {
        let p = Program::compile_with(e, &[&self.re, &self.im], params).ok()?;
        crate::expand::note_params(p.used_params());
        Some(p)
    }

    fn value(&self, e: &Expr, z: C, params: &Params) -> Option<C> {
        let p = self.program(e, params)?;
        let mut out = [ZERO];
        p.eval_batch(&[&[z.re], &[z.im]], &mut out);
        Some(out[0])
    }

    /// 解の点の像（要素の式の値）
    fn image(&self, point: &Expr, z: C, params: &Params) -> Option<C> {
        if self.is_point(point) {
            return Some(z);
        }
        let real = |e: &Expr| self.value(&crate::expand::expand(e, params).ok()?, z, params).map(crate::eval::as_real);
        match point {
            Expr::Tuple(v) if v.len() == 2 => Some(C::new(real(&v[0])?, real(&v[1])?)),
            Expr::Tuple(_) => None,
            e => Some(C::new(real(e)?, 0.0)),
        }
    }

    /// 解がほかの条件に合うか。$10^{-9}$ まで近い両辺は、等しいとみなす
    fn keeps(&self, conds: &[&Formula], z: C, params: &Params) -> Option<bool> {
        for f in conds {
            if !self.holds(f, z, params)? {
                return Some(false);
            }
        }
        Some(true)
    }

    fn holds(&self, f: &Formula, z: C, params: &Params) -> Option<bool> {
        let go = |g: &Formula| self.holds(g, z, params);
        let near = |a: C, b: C| (a - b).norm() <= 1e-9 * (1.0 + a.norm().max(b.norm()));
        let value = |e: &Expr| self.value(&crate::expand::expand(e, params).ok()?, z, params);
        let finite = |v: C| v.re.is_finite() && v.im.is_finite();
        Some(match f {
            Formula::True => true,
            Formula::False => false,
            Formula::And(v) => {
                for g in v {
                    if !go(g)? {
                        return Some(false);
                    }
                }
                true
            }
            Formula::Or(v) => {
                for g in v {
                    if go(g)? {
                        return Some(true);
                    }
                }
                false
            }
            Formula::Not(g) => !go(g)?,
            Formula::Ne(a, b) => {
                let (a, b) = (value(a)?, value(b)?);
                finite(a) && finite(b) && !near(a, b)
            }
            Formula::Chain(Chain { exprs, rels, .. }) => {
                let v: Vec<C> = exprs.iter().map(value).collect::<Option<_>>()?;
                v.iter().all(|x| finite(*x))
                    && v.windows(2).zip(rels).all(|(w, r)| {
                        let (same, less) = (near(w[0], w[1]), w[0].re < w[1].re);
                        match r {
                            Rel::Eq => same,
                            Rel::Le => same || less,
                            Rel::Ge => same || !less,
                            Rel::Lt => !same && less,
                            Rel::Gt => !same && !less,
                        }
                    })
            }
            // 印と、実部・虚部の宣言
            Formula::In(p, SetE::Numbers('ℂ' | 'ℝ')) if super::is_mark(p) || matches!(p, Expr::Var(_)) => true,
            Formula::In(p, s) => {
                let at = p.substitute(&|n: &str| if n == self.re { Some(Expr::Num(z.re)) } else { (n == self.im).then_some(Expr::Num(z.im)) });
                match crate::belongs::judge(&at, s, params, &|_| Err("この条件は調べられません".into()))? {
                    Ok(crate::belongs::Answer::Yes) => true,
                    Ok(crate::belongs::Answer::No) => false,
                    _ => return None,
                }
            }
            _ => return None,
        })
    }

    // ------------------------------------------------------------ 解く

    fn solve(&self, d: &Expr, params: &Params) -> Option<Vec<Root>> {
        // 積 = 0 は因子ごと（重なった解の値がにじまない）
        match d {
            Expr::Neg(a) => return self.solve(a, params),
            Expr::Bin(BinOp::Pow, a, b) if matches!(**b, Expr::Num(n) if n > 0.0) && self.uses(a) => return self.solve(a, params),
            Expr::Bin(BinOp::Mul, a, b) if self.uses(a) && self.uses(b) => {
                let (mut u, v) = (self.solve(a, params)?, self.solve(b, params)?);
                // もう片方の因子に値の無い所は、解でない
                u.retain(|r| self.value(b, r.at, params).is_some_and(|w| w.norm() < 1e12));
                for r in v {
                    if self.value(a, r.at, params).is_some_and(|w| w.norm() < 1e12) && u.iter().all(|q| (q.at - r.at).norm() > 1e-9 * (1.0 + r.at.norm())) {
                        u.push(r);
                    }
                }
                return Some(u);
            }
            _ => {}
        }
        match self.fraction(d, params) {
            Some((p, q)) => self.rational(d, trimmed(p), &trimmed(q), params),
            None => self.search(d, params),
        }
    }

    fn uses(&self, e: &Expr) -> bool {
        e.uses_var(&self.re) || e.uses_var(&self.im)
    }

    /// z の分数式の (分子, 分母) の係数（低い次から）
    fn fraction(&self, e: &Expr, params: &Params) -> Option<(Vec<C>, Vec<C>)> {
        let one = || vec![C::new(1.0, 0.0)];
        if self.is_z(e) {
            return Some((vec![ZERO, C::new(1.0, 0.0)], one()));
        }
        if !self.uses(e) {
            let v = self.value(e, ZERO, params)?;
            return (v.re.is_finite() && v.im.is_finite()).then(|| (vec![v], one()));
        }
        let go = |e: &Expr| self.fraction(e, params);
        let ok = |(p, q): (Vec<C>, Vec<C>)| (p.len() <= DEGREE && q.len() <= DEGREE).then_some((p, q));
        match e {
            Expr::Neg(a) => go(a).map(|(p, q)| (p.iter().map(|c| -c).collect(), q)),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let ((p, q), (r, s)) = (go(a)?, go(b)?);
                let sign = if *op == BinOp::Add { 1.0 } else { -1.0 };
                let r: Vec<C> = r.iter().map(|c| c * sign).collect();
                ok(if q == s { (add(&p, &r), q) } else { (add(&product(&p, &s), &product(&r, &q)), product(&q, &s)) })
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let ((p, q), (r, s)) = (go(a)?, go(b)?);
                ok((product(&p, &r), product(&q, &s)))
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let ((p, q), (r, s)) = (go(a)?, go(b)?);
                ok((product(&p, &s), product(&q, &r)))
            }
            Expr::Bin(BinOp::Pow, a, b) if !self.uses(b) => {
                let n = self.value(b, ZERO, params)?;
                if n.im != 0.0 || n.re.fract() != 0.0 || n.re.abs() > DEGREE as f64 {
                    return None;
                }
                let (p, q) = go(a)?;
                let (p, q) = if n.re < 0.0 { (q, p) } else { (p, q) };
                let mut out = (one(), one());
                for _ in 0..n.re.abs() as usize {
                    out = ok((product(&out.0, &p), product(&out.1, &q)))?;
                }
                Some(out)
            }
            _ => None,
        }
    }

    fn rational(&self, d: &Expr, p: Vec<C>, q: &[C], params: &Params) -> Option<Vec<Root>> {
        if p.len() <= 1 {
            // 0 = 0（スライダーの値で方程式が消えた）は、点でない
            return if p.is_empty() { None } else { Some(Vec::new()) };
        }
        // 分母も 0 になる点は、値が無い
        let pole = |z: C| {
            let size: f64 = q.iter().enumerate().map(|(k, c)| c.norm() * z.norm().powi(k as i32)).sum();
            q.len() > 1 && horner(q, z).0.norm() <= 1e-9 * size
        };
        let plain = q.len() <= 1;
        let binomial = p[1..p.len() - 1].iter().all(|c| *c == ZERO);
        let n = p.len() - 1;
        let mut roots: Vec<C> = if binomial && p[0] != ZERO {
            let w = -p[0] / p[n];
            (0..n).map(|k| C::from_polar(w.norm().powf(1.0 / n as f64), (w.arg() + TAU * k as f64) / n as f64)).collect()
        } else {
            polynomial_roots(&p)?
        };
        roots.retain(|z| !pole(*z));
        let exact = roots.len() <= 64;
        Some(
            roots
                .into_iter()
                .enumerate()
                .map(|(k, z)| {
                    let z = tidy(z);
                    if let Some(r) = if exact { self.exact(d, z, params) } else { None } {
                        return r;
                    }
                    let text = if plain && binomial && p[0] != ZERO { polar(-p[0] / p[n], n, k) } else { None };
                    Root { at: z, text, exact: None }
                })
                .collect(),
        )
    }

    /// 解の正確な値: 候補を方程式に入れて、ちょうど 0 になるもの
    fn exact(&self, d: &Expr, z: C, params: &Params) -> Option<Root> {
        let (a, b) = (nice(z.re)?, nice(z.im)?);
        let at = d.substitute(&|n: &str| if n == self.re { Some(a.expr.clone()) } else { (n == self.im).then(|| b.expr.clone()) });
        if !crate::belongs::is_exact_zero(&at, params) {
            return None;
        }
        let text = union_text(&a.text, &b.text);
        Some(Root { at: C::new(a.value, b.value), text: Some(text), exact: Some((a.expr, b.expr)) })
    }

    /// 見えている範囲の解
    fn search(&self, d: &Expr, params: &Params) -> Option<Vec<Root>> {
        let b = crate::expand::view_box();
        let (w, h) = (b[1] - b[0], b[3] - b[2]);
        if !(w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite()) {
            return None;
        }
        // 縁のちょうど上の解も拾うように、少し広く
        let (roots, whole) = self.hunt(d, [b[0] - 1e-3 * w, b[1] + 1e-3 * w, b[2] - 1e-3 * h, b[3] + 1e-3 * h], params)?;
        crate::expand::add_note(if whole { "見えている範囲の解" } else { "見えている範囲で見つけた解（数値）" });
        Some(roots.into_iter().map(|z| self.exact(d, z, params).unwrap_or(Root { at: tidy(z), text: None, exact: None })).collect())
    }

    /// 長方形の中の解と、正則な式で、縁を 1 周した偏角から数えた個数と合ったか
    fn hunt(&self, d: &Expr, view: [f64; 4], params: &Params) -> Option<(Vec<C>, bool)> {
        let program = self.program(d, params)?;
        let (w, h) = (view[1] - view[0], view[3] - view[2]);
        let analytic = self.analytic(d);
        let mut roots = Vec::new();
        let mut full = false;
        for side in [40usize, 80, 160] {
            roots = newton(&program, view, side)?;
            // 1 つの解に集まらない（曲線に沿って並ぶ）方程式は、点の集合でない
            if roots.len() > side * side / 4 {
                return None;
            }
            // 重なった解は、その重さで数える
            let weight = |z: &C| {
                let r = 1e-3 * (1.0 + z.norm()).min(w.min(h));
                turns(&program, [z.re - r, z.re + r, z.im - r, z.im + r]).unwrap_or(1).max(1)
            };
            full = !analytic || turns(&program, view).is_some_and(|n| n <= roots.iter().map(weight).sum());
            if full {
                break;
            }
        }
        Some((roots, analytic && full))
    }

    /// 正則な関数だけの式か（極・枝は、あってもよい）
    fn analytic(&self, e: &Expr) -> bool {
        use Func::*;
        if self.is_z(e) || !self.uses(e) {
            return true;
        }
        match e {
            Expr::Neg(a) => self.analytic(a),
            Expr::Bin(_, a, b) => self.analytic(a) && self.analytic(b),
            Expr::Call(Exp | Sin | Cos | Sinh | Cosh, args) => args.iter().all(|a| self.analytic(a)),
            _ => false,
        }
    }
}

fn trimmed(mut p: Vec<C>) -> Vec<C> {
    let size = p.iter().map(|c| c.norm()).fold(0.0, f64::max);
    while p.last().is_some_and(|c| c.norm() <= 1e-13 * size) {
        p.pop();
    }
    p
}

fn add(a: &[C], b: &[C]) -> Vec<C> {
    (0..a.len().max(b.len())).map(|k| a.get(k).copied().unwrap_or(ZERO) + b.get(k).copied().unwrap_or(ZERO)).collect()
}

fn product(a: &[C], b: &[C]) -> Vec<C> {
    let mut out = vec![ZERO; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] += x * y;
        }
    }
    out
}

/// 値と微分
fn horner(p: &[C], z: C) -> (C, C) {
    p.iter().rev().fold((ZERO, ZERO), |(v, d), c| (v * z + c, d * z + v))
}

/// 実部と虚部の文から、複素数の文
fn union_text(a: &str, b: &str) -> String {
    if b == "0" {
        return a.to_string();
    }
    let (sign, size) = match b.strip_prefix('−') {
        Some(s) => ("−", s),
        None => ("+", b),
    };
    let size = if size == "1" { "i".to_string() } else if size.contains(['/', '√']) { format!("({size})i") } else { format!("{size}i") };
    if a == "0" { format!("{}{size}", if sign == "−" { "−" } else { "" }) } else { format!("{a}{sign}{size}") }
}

/// 0 に近い成分を 0 に
fn tidy(z: C) -> C {
    let small = 1e-14 * z.norm();
    let zero = |v: f64| if v.abs() <= small { 0.0 } else { v };
    C::new(zero(z.re), zero(z.im))
}

/// 多項式の解（重なった解は 1 つ）
pub(crate) fn polynomial_roots(p: &[C]) -> Option<Vec<C>> {
    // 0 の解は先に外す
    let low = p.iter().position(|c| *c != ZERO)?;
    let q = &p[low..];
    let n = q.len() - 1;
    let mut out = if low > 0 { vec![ZERO] } else { Vec::new() };
    if n == 0 {
        return Some(out);
    }
    let lead = q[n];
    let radius = q[..n].iter().enumerate().map(|(k, c)| (c.norm() / lead.norm()).powf(1.0 / (n - k) as f64)).fold(0.0, f64::max).max(1e-300);
    let mut z: Vec<C> = (0..n).map(|k| C::from_polar(radius * (0.6 + 0.4 * (k as f64 + 0.5) / n as f64), TAU * k as f64 / n as f64 + 0.4)).collect();
    for _ in 0..800 {
        let mut moved = 0.0f64;
        for i in 0..n {
            let (v, d) = horner(q, z[i]);
            if v == ZERO {
                continue;
            }
            let s: C = (0..n).filter(|j| *j != i).map(|j| 1.0 / (z[i] - z[j])).sum();
            // v/d が作れない所（微分が 0）は、反発だけで動かす
            let step = v / (d - v * s);
            if !(step.re.is_finite() && step.im.is_finite()) {
                let size = z[i].norm();
                z[i] += C::new(1e-7, 1e-7) * (1.0 + size);
                moved = 1.0;
                continue;
            }
            z[i] -= step;
            moved = moved.max(step.norm() / (1e-300 + z[i].norm()));
        }
        if moved <= 1e-15 {
            break;
        }
    }
    if z.iter().any(|v| !(v.re.is_finite() && v.im.is_finite())) {
        return None;
    }
    // m 重の解は 10^(-16/m) ほどに散らばる: 平均して、m − 1 階の微分の解に寄せる
    let mut used = vec![false; n];
    for i in 0..n {
        if used[i] {
            continue;
        }
        let near: Vec<usize> = (i..n).filter(|&j| !used[j] && (z[j] - z[i]).norm() <= 3e-3 * (1e-3 * radius + z[i].norm())).collect();
        match merged(q, &near.iter().map(|&j| z[j]).collect::<Vec<_>>()) {
            Some(w) => {
                near.iter().for_each(|&j| used[j] = true);
                out.push(w);
            }
            None => {
                used[i] = true;
                out.push(z[i]);
            }
        }
    }
    Some(out)
}

/// 近い解の組が、1 つの重なった解か。そうなら、その位置
fn merged(p: &[C], near: &[C]) -> Option<C> {
    let m = near.len();
    if m == 1 {
        return Some(near[0]);
    }
    let derived = |p: &[C]| -> Vec<C> { p.iter().enumerate().skip(1).map(|(k, c)| c * k as f64).collect() };
    let mut levels = vec![p.to_vec()];
    for _ in 1..m {
        let next = derived(levels.last()?);
        levels.push(next);
    }
    let mut w = near.iter().sum::<C>() / m as f64;
    for _ in 0..20 {
        let (v, d) = horner(levels.last()?, w);
        let step = v / d;
        if !(step.re.is_finite() && step.im.is_finite()) {
            break;
        }
        w -= step;
    }
    // そこで、p から m − 1 階の微分までが、すべて 0
    let zero = levels.iter().all(|q| {
        let size: f64 = q.iter().enumerate().map(|(k, c)| c.norm() * w.norm().powi(k as i32)).sum();
        horner(q, w).0.norm() <= 1e-12 * size
    });
    (zero && near.iter().all(|z| (z - w).norm() <= 1e-2 * (1e-3 + w.norm()))).then_some(w)
}

/// 格子の点から始めるニュートン法（実部と虚部の 2 つの方程式）。解が曲線に並ぶ方程式は None
fn newton(program: &Program, [x0, x1, y0, y1]: [f64; 4], side: usize) -> Option<Vec<C>> {
    let (w, h) = (x1 - x0, y1 - y0);
    let mut z: Vec<C> = Vec::new();
    for i in 0..side {
        for j in 0..side {
            z.push(C::new(x0 + w * (i as f64 + 0.5) / side as f64, y0 + h * (j as f64 + 0.5) / side as f64));
        }
    }
    let eval = |z: &[C], dx: f64, dy: f64| -> Vec<C> {
        let (xs, ys): (Vec<f64>, Vec<f64>) = z.iter().map(|z| (z.re + dx, z.im + dy)).unzip();
        let mut out = vec![ZERO; z.len()];
        program.eval_batch(&[&xs, &ys], &mut out);
        out
    };
    let scale = w.max(h);
    let step = 1e-6 * scale.min(1.0);
    let mut found: Vec<(C, bool)> = Vec::new();
    for _ in 0..80 {
        if z.is_empty() {
            break;
        }
        let f = eval(&z, 0.0, 0.0);
        let sides = [eval(&z, step, 0.0), eval(&z, -step, 0.0), eval(&z, 0.0, step), eval(&z, 0.0, -step)];
        let mut next = Vec::new();
        for (k, &p) in z.iter().enumerate() {
            let fx = (sides[0][k] - sides[1][k]) / (2.0 * step);
            let fy = (sides[2][k] - sides[3][k]) / (2.0 * step);
            let det = fx.re * fy.im - fx.im * fy.re;
            let v = f[k];
            let d = C::new((v.re * fy.im - v.im * fy.re) / det, (fx.re * v.im - fx.im * v.re) / det);
            let d = if v == ZERO { ZERO } else { d };
            if !(d.re.is_finite() && d.im.is_finite()) {
                continue;
            }
            // 遠くへ飛ばないように
            let q = p - if d.norm() > 0.25 * scale { d * (0.25 * scale / d.norm()) } else { d };
            if d.norm() <= 1e-10 * (1.0 + p.norm()) {
                let size = fx.norm_sqr() + fy.norm_sqr();
                // 片方の向きにだけ動かない: 曲線の上
                let flat = det.abs() < 1e-7 * size && size > 1e-10;
                if q.re >= x0 && q.re <= x1 && q.im >= y0 && q.im <= y1 && found.iter().all(|(r, _)| (r - q).norm() > 1e-6 * (1.0 + q.norm())) {
                    found.push((q, flat));
                }
                continue;
            }
            if (q.re - 0.5 * (x0 + x1)).abs() < 2.0 * scale && (q.im - 0.5 * (y0 + y1)).abs() < 2.0 * scale {
                next.push(q);
            }
        }
        z = next;
    }
    if found.iter().any(|(_, flat)| *flat) {
        return None;
    }
    // 値も小さいか（極の近くの止まり・飛びを除く）
    let at: Vec<C> = found.into_iter().map(|(z, _)| z).collect();
    let values = eval(&at, 0.0, 0.0);
    let around = eval(&at, 1e-3 * scale.min(1.0), 0.0);
    let mut out: Vec<C> = at.iter().zip(values.iter().zip(&around)).filter(|(_, (v, u))| v.norm() <= 1e-6 * u.norm().max(1e-300) || v.norm() < 1e-13).map(|(z, _)| *z).collect();
    out.sort_by(|a, b| a.norm().total_cmp(&b.norm()).then(a.arg().total_cmp(&b.arg())));
    Some(out)
}

/// 範囲の縁を 1 周したときに、値が原点の周りを回る数（正則な関数では、中の解の数）。縁の近くに解があれば None
fn turns(program: &Program, [x0, x1, y0, y1]: [f64; 4]) -> Option<i64> {
    let corners = [C::new(x0, y0), C::new(x1, y0), C::new(x1, y1), C::new(x0, y1), C::new(x0, y0)];
    let mut n = 512;
    while n <= 1 << 15 {
        let at: Vec<C> = corners.windows(2).flat_map(|w| (0..n).map(move |k| w[0] + (w[1] - w[0]) * (k as f64 / n as f64))).collect();
        let (xs, ys): (Vec<f64>, Vec<f64>) = at.iter().map(|z| (z.re, z.im)).unzip();
        let mut v = vec![ZERO; at.len()];
        program.eval_batch(&[&xs, &ys], &mut v);
        let steps: Vec<f64> = (0..v.len()).map(|k| (v[(k + 1) % v.len()] / v[k]).arg()).collect();
        if steps.iter().any(|s| !s.is_finite()) {
            return None;
        }
        if steps.iter().all(|s| s.abs() < 1.0) {
            return Some((steps.iter().sum::<f64>() / TAU).round() as i64);
        }
        n *= 4;
    }
    None
}

// ---------------------------------------------------------------- 正確な値

/// 正確な値の候補
struct Nice {
    expr: Expr,
    text: String,
    value: f64,
}

/// 分母 q の約分した分数の文と式
fn ratio(p: i64, q: i64) -> (Expr, String) {
    let num = Expr::Num(p.unsigned_abs() as f64);
    let (e, t) = if q == 1 { (num, p.unsigned_abs().to_string()) } else { (Expr::Bin(BinOp::Div, Box::new(num), Box::new(Expr::Num(q as f64))), format!("{}/{q}", p.unsigned_abs())) };
    if p < 0 { (Expr::Neg(Box::new(e)), format!("−{t}")) } else { (e, t) }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-11 * (1.0 + a.abs())
}

/// 近い分数 p/q（q ≤ 120）
fn rational(v: f64) -> Option<(i64, i64)> {
    if v.abs() > 1e6 {
        return None;
    }
    (1..=120i64).map(|q| ((v * q as f64).round() as i64, q)).find(|(p, q)| close(v, *p as f64 / *q as f64))
}

/// n = s² m（m は平方で割れない）
fn square_part(n: i64) -> (i64, i64) {
    let (mut s, mut m, mut k) = (1, n, 2);
    while k * k <= m {
        while m % (k * k) == 0 {
            m /= k * k;
            s *= k;
        }
        k += 1;
    }
    (s, m)
}

/// 分数・$\frac{a\sqrt m}{c}$・$\frac{a+b\sqrt m}{c}$ の候補
fn nice(v: f64) -> Option<Nice> {
    if let Some((p, q)) = rational(v) {
        let (expr, text) = ratio(p, q);
        return Some(Nice { expr, text, value: p as f64 / q as f64 });
    }
    // π の分数倍
    if let Some((p, q)) = rational(v / PI).filter(|(_, q)| *q <= 12) {
        let (k, text) = ratio(p, q);
        let expr = Expr::Bin(BinOp::Mul, Box::new(k), Box::new(Expr::Const(Constant::Pi)));
        let top = match p.abs() {
            1 => "π".to_string(),
            m => format!("{m}π"),
        };
        let text = format!("{}{top}{}", if text.starts_with('−') { "−" } else { "" }, if q == 1 { String::new() } else { format!("/{q}") });
        return Some(Nice { expr, text, value: p as f64 / q as f64 * PI });
    }
    for c in 1..=12i64 {
        for a in 0..=24i64 {
            for a in [a, -a] {
                let r = v * c as f64 - a as f64;
                let n = (r * r).round();
                if n < 2.0 || n > 1e6 || !close(r * r, n) {
                    continue;
                }
                let (s, m) = square_part(n as i64);
                if m == 1 {
                    continue;
                }
                let root = Expr::Call(Func::Sqrt, vec![Expr::Num(m as f64)]);
                let root = if s == 1 { root } else { Expr::Bin(BinOp::Mul, Box::new(Expr::Num(s as f64)), Box::new(root)) };
                let word = if s == 1 { format!("√{m}") } else { format!("{s}√{m}") };
                let minus = r < 0.0;
                let (top, text) = match a {
                    0 if minus => (Expr::Neg(Box::new(root)), format!("−{word}")),
                    0 => (root, word),
                    _ => {
                        let (x, t) = ratio(a, 1);
                        let op = if minus { BinOp::Sub } else { BinOp::Add };
                        (Expr::Bin(op, Box::new(x), Box::new(root)), format!("{t}{}{word}", if minus { "−" } else { "+" }))
                    }
                };
                let value = (a as f64 + if minus { -n.sqrt() } else { n.sqrt() }) / c as f64;
                if c == 1 {
                    // 和は、虚部に付けるときに括弧がいる
                    return Some(Nice { expr: top, text: if a == 0 { text } else { format!("({text})") }, value });
                }
                let text = if a == 0 { format!("{text}/{c}") } else { format!("({text})/{c}") };
                return Some(Nice { expr: Expr::Bin(BinOp::Div, Box::new(top), Box::new(Expr::Num(c as f64))), text, value });
            }
        }
    }
    None
}

/// $z^n=w$ の k 番目の解 $\lvert w\rvert^{1/n}e^{i(\arg w+2\pi k)/n}$ の文。w の大きさと偏角が分数で書けるときだけ
fn polar(w: C, n: usize, k: usize) -> Option<String> {
    let (p, q) = rational(w.norm())?;
    // 偏角 a π（a は分母 12 までの分数）は、係数が厳密な数のときだけ正確なので、実数・純虚数の w だけ
    let quarter = if w.im == 0.0 { if w.re > 0.0 { 0 } else { 2 } } else if w.re == 0.0 { if w.im > 0.0 { 1 } else { 3 } } else { return None };
    // (quarter/2 + 2k)/n π = (quarter + 4k)/(2n) π を (−π, π] に
    let (mut a, b) = (quarter + 4 * k as i64, 2 * n as i64);
    if a > b {
        a -= 2 * b;
    }
    let g = gcd(a.unsigned_abs(), b as u64) as i64;
    let (a, b) = (a / g, b / g);
    let size = if (p, q) == (1, 1) { String::new() } else { format!("{}^(1/{n})", if q == 1 { p.to_string() } else { format!("({p}/{q})") }) };
    let turn = match (a, b) {
        (0, _) => return Some(if size.is_empty() { "1".into() } else { size }),
        (a, b) => {
            let top = match a.abs() {
                1 => "πi".to_string(),
                m => format!("{m}πi"),
            };
            format!("e^({}{top}{})", if a < 0 { "−" } else { "" }, if b == 1 { String::new() } else { format!("/{b}") })
        }
    };
    debug_assert!((a as f64 / b as f64 * PI).abs() <= PI + 1e-9);
    Some(if size.is_empty() { turn } else { format!("{size}{turn}") })
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a.max(1) } else { gcd(b, a % b) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn poly(c: &[f64]) -> Vec<C> {
        c.iter().map(|v| C::new(*v, 0.0)).collect()
    }

    fn has(roots: &[C], want: &[(f64, f64)]) {
        assert_eq!(roots.len(), want.len(), "{roots:?}");
        for w in want {
            assert!(roots.iter().any(|z| (z - C::new(w.0, w.1)).norm() < 1e-9), "{w:?} が無い: {roots:?}");
        }
    }

    #[test]
    fn repeated_roots_are_one_point() {
        // (z − 1)³ (z + 2) = z⁴ − z³ − 3z² + 5z − 2
        has(&polynomial_roots(&poly(&[-2.0, 5.0, -3.0, -1.0, 1.0])).unwrap(), &[(1.0, 0.0), (-2.0, 0.0)]);
        // z² (z² + 1)
        has(&polynomial_roots(&poly(&[0.0, 0.0, 1.0, 0.0, 1.0])).unwrap(), &[(0.0, 0.0), (0.0, 1.0), (0.0, -1.0)]);
        // 近いが別の 2 つの解 1 と 1.001
        has(&polynomial_roots(&poly(&[1.001, -2.001, 1.0])).unwrap(), &[(1.0, 0.0), (1.001, 0.0)]);
    }

    #[test]
    fn exact_forms() {
        let text = |v: f64| nice(v).map(|n| n.text);
        assert_eq!(text(-0.5).as_deref(), Some("−1/2"));
        assert_eq!(text(3f64.sqrt() / 2.0).as_deref(), Some("√3/2"));
        assert_eq!(text((5f64.sqrt() - 1.0) / 4.0).as_deref(), Some("(−1+√5)/4"));
        assert_eq!(text(-8f64.sqrt()).as_deref(), Some("−2√2"));
        assert_eq!(text(0.123_456_789_123), None);
        // z⁵ = 1 の 2 つ目と 4 つ目、z³ = −2 の 1 つ目
        assert_eq!(polar(C::new(1.0, 0.0), 5, 1).as_deref(), Some("e^(2πi/5)"));
        assert_eq!(polar(C::new(1.0, 0.0), 5, 3).as_deref(), Some("e^(−4πi/5)"));
        assert_eq!(polar(C::new(-2.0, 0.0), 3, 0).as_deref(), Some("2^(1/3)e^(πi/3)"));
    }
}
