//! 絶対値・符号・場合分けの入った 1 文字の ∀ の文 $\forall x\ne0\ \frac d{dx}|x|=\frac x{|x|}$ を、折れ目で区切った文に直す。
//!
//! 折れ目は、中身が $x$ の 1 次式（係数は有理数）の $|u|$・$\operatorname{sgn}u$ と、場合分けの条件の境目。間の区間では、
//! $|u|$ を $\pm u$ に、場合分けをその場合の式に置く。折れ目の点では、左右の式の値と導関数が同じときだけ、その導関数の値を置く

use crate::eval::Params;
use crate::exact::num::Rat;
use crate::expand::Def;
use crate::functions::Func;
use crate::parser::{Chain, Expr, Formula, Rel, SetE};

/// 答えの注
pub(super) const WHY: &str = "絶対値・場合分けの折れ目で範囲を分けて、式のまま比べました";
/// 折れ目の数の上限
const MOST: usize = 4;
/// 開く導関数の階数の上限
const ORDER: usize = 4;

fn written(v: &Rat) -> Expr {
    super::closed::expr(&crate::exact::term::Term::Num(v.clone())).unwrap_or(Expr::Num(v.to_f64().value()))
}

fn put(e: &Expr, var: &str, to: &Expr) -> Expr {
    e.substitute(&|n| (n == var).then(|| to.clone()))
}

/// 折れる部分を持つ関数の定義（引数の名前と右辺）
fn bent(name: &str) -> Option<(String, Expr)> {
    match crate::expand::current_defs().get(name)? {
        Def::Function { args, body } if args.len() == 1 && has_kink(body) => Some((args[0].clone(), body.clone())),
        _ => None,
    }
}

fn is_kink(e: &Expr) -> bool {
    matches!(e, Expr::Call(Func::Abs | Func::Sign, _)) || matches!(e, Expr::Op { op, .. } if op == "cases")
}

fn has_kink(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        found.set(found.get() || is_kink(x));
        None
    });
    found.get()
}

/// 折れる関数の値 $f(u)$ を右辺に、$f'(x)$ を右辺の微分に
fn opened(e: &Expr, var: &str) -> Expr {
    e.rewrite(&|x| {
        let Expr::Apply { name, primes, args } = x else { return None };
        let ([u], Some((v, body))) = (args.as_slice(), bent(name)) else { return None };
        if *primes == 0 {
            return Some(put(&body, &v, &opened(u, var)));
        }
        let own = matches!(u, Expr::Var(n) if n == var) && usize::from(*primes) <= ORDER;
        own.then(|| (0..*primes).fold(put(&body, &v, u), |b, _| Expr::Binder { op: "diff".into(), var: var.into(), args: Vec::new(), body: Box::new(b) }))
    })
}

/// 1 次式 $ax+b$ の $(a,b)$
fn line(u: &Expr, var: &str) -> Option<(Rat, Rat)> {
    let a = super::rational(&crate::diff::diff(u, var).ok()?)?;
    let b = super::rational(&put(u, var, &Expr::Num(0.0)))?;
    Some((a, b))
}

/// 条件の境目になる 1 次式
fn borders(c: &Formula, out: &mut Vec<Expr>) -> Option<()> {
    match c {
        Formula::True | Formula::False => {}
        Formula::Chain(c) => out.extend(c.exprs.windows(2).map(|w| crate::diff::sub(w[0].clone(), w[1].clone()))),
        Formula::Ne(a, b) => out.push(crate::diff::sub(a.clone(), b.clone())),
        Formula::Not(a) => borders(a, out)?,
        Formula::And(v) | Formula::Or(v) => v.iter().try_for_each(|c| borders(c, out))?,
        _ => return None,
    }
    Some(())
}

/// 点 `at` での条件の真偽（1 次式だけなので、値は正確）
fn holds(c: &Formula, var: &str, at: &Rat) -> Option<bool> {
    let value = |e: &Expr| super::rational(&put(&flat(e, var, at), var, &written(at)));
    Some(match c {
        Formula::True => true,
        Formula::False => false,
        Formula::Chain(Chain { exprs, rels, .. }) => {
            let v: Vec<_> = exprs.iter().map(value).collect::<Option<_>>()?;
            v.windows(2).zip(rels).try_fold(true, |all, (w, r)| {
                let one = match r {
                    Rel::Eq => w[0] == w[1],
                    Rel::Lt => w[0] < w[1],
                    Rel::Le => w[0] <= w[1],
                    Rel::Gt => w[0] > w[1],
                    Rel::Ge => w[0] >= w[1],
                };
                Some(all && one)
            })?
        }
        Formula::Ne(a, b) => value(a)? != value(b)?,
        Formula::Not(a) => !holds(a, var, at)?,
        Formula::And(v) => v.iter().map(|c| holds(c, var, at)).collect::<Option<Vec<_>>>()?.into_iter().all(|t| t),
        Formula::Or(v) => v.iter().map(|c| holds(c, var, at)).collect::<Option<Vec<_>>>()?.into_iter().any(|t| t),
        _ => return None,
    })
}

/// 1 次式か、1 次式の絶対値の入った式 $|x|-1$ の、根と折れ目
fn zeros(u: &Expr, var: &str) -> Option<Vec<Rat>> {
    if let Some((a, b)) = line(u, var) {
        return Some(if a == Rat::ZERO { Vec::new() } else { vec![-b / a] });
    }
    let folds = std::cell::RefCell::new(Vec::new());
    let _ = u.rewrite(&|x| {
        if let Expr::Call(Func::Abs, v) = x {
            folds.borrow_mut().push(line(&v[0], var));
        }
        None
    });
    let mut at: Vec<Rat> = folds.into_inner().into_iter().collect::<Option<Vec<_>>>()?.into_iter().filter(|l| l.0 != Rat::ZERO).map(|(a, b)| -b / a).collect();
    if at.is_empty() {
        return None;
    }
    at.sort();
    at.dedup();
    let two = Rat::ONE + Rat::ONE;
    let mut middles = vec![at[0].clone() - Rat::ONE, at[at.len() - 1].clone() + Rat::ONE];
    middles.extend(at.windows(2).map(|w| (w[0].clone() + w[1].clone()) / two.clone()));
    for m in middles {
        let (a, b) = line(&flat(u, var, &m), var)?;
        if a != Rat::ZERO {
            at.push(-b / a);
        }
    }
    Some(at)
}

/// 折れ目の点を集める。1 次式でない $|x^2-1|$ などがあれば None
fn corners(e: &Expr, var: &str, out: &mut Vec<Rat>) -> Option<()> {
    let bad = std::cell::Cell::new(false);
    let found = std::cell::RefCell::new(Vec::new());
    let _ = e.rewrite(&|x| {
        let mut lines = Vec::new();
        match x {
            Expr::Call(Func::Abs | Func::Sign, v) if v[0].uses_var(var) => lines.push(v[0].clone()),
            // max・min・床は、ほかの道に任せる
            Expr::Call(Func::Max | Func::Min | Func::Floor | Func::Ceil | Func::Round | Func::Mod, v) if v.iter().any(|a| a.uses_var(var)) => bad.set(true),
            Expr::Op { op, args } if op == "cases" => {
                for case in args {
                    let Expr::Op { args: case, .. } = case else { continue };
                    for c in case.iter().skip(1) {
                        let fine = crate::expand::condition_formula(c).is_ok_and(|f| borders(&f, &mut lines).is_some());
                        bad.set(bad.get() || !fine);
                    }
                }
            }
            _ => {}
        }
        for u in lines {
            match zeros(&u, var) {
                Some(v) => found.borrow_mut().extend(v),
                None => bad.set(true),
            }
        }
        None
    });
    out.extend(found.into_inner());
    (!bad.get()).then_some(())
}

/// 点 `at` のある区間での式
fn flat(e: &Expr, var: &str, at: &Rat) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Call(f @ (Func::Abs | Func::Sign), v) if v[0].uses_var(var) => {
            let (a, b) = line(&v[0], var)?;
            let up = a * at.clone() + b;
            Some(match f {
                Func::Sign => Expr::Num(f64::from(crate::exact::num::sign(&up))),
                _ if up > Rat::ZERO => v[0].clone(),
                _ => crate::diff::neg(v[0].clone()),
            })
        }
        Expr::Op { op, args } if op == "cases" => args.iter().find_map(|case| {
            let Expr::Op { args: case, .. } = case else { return None };
            let fits = case.iter().skip(1).all(|c| crate::expand::condition_formula(c).is_ok_and(|f| holds(&f, var, at) == Some(true)));
            fits.then(|| flat(&case[0], var, at))
        }),
        _ => None,
    })
}

/// ∀ の範囲を、折れ目の点で区切ったもの: 間の区間と、その中の 1 点・範囲に入る折れ目
type Pieces = (Vec<(SetE, Rat)>, Vec<Rat>);

fn pieces(range: Option<&SetE>, mut at: Vec<Rat>) -> Option<Pieces> {
    let far = |s: f64| Expr::Num(s * f64::INFINITY);
    let (mut lo, mut hi, mut out) = ((None, true), (None, true), Vec::new());
    match range {
        None | Some(SetE::Numbers('ℝ')) => {}
        Some(SetE::Interval { lo: a, hi: b, lo_open, hi_open }) => {
            let end = |e: &Expr| if e.infinity_sign().is_some() { Some(None) } else { super::rational(e).map(Some) };
            (lo, hi) = ((end(a)?, *lo_open), (end(b)?, *hi_open));
        }
        // x ≠ c
        Some(SetE::Diff(a, b)) if **a == SetE::Numbers('ℝ') => {
            let SetE::Finite(v) = &**b else { return None };
            out = v.iter().map(super::rational).collect::<Option<Vec<_>>>()?;
        }
        _ => return None,
    }
    at.extend(out.iter().cloned());
    at.sort();
    at.dedup();
    let inside = |c: &Rat| lo.0.as_ref().is_none_or(|l| l < c || l == c && !lo.1) && hi.0.as_ref().is_none_or(|h| c < h || h == c && !hi.1);
    at.retain(inside);
    if at.len() > MOST {
        return None;
    }
    // 区切り: 左の端・折れ目・右の端
    let mut cuts = vec![(lo.0.clone(), lo.1)];
    cuts.extend(at.iter().map(|c| (Some(c.clone()), true)));
    cuts.push((hi.0.clone(), hi.1));
    let two = Rat::ONE + Rat::ONE;
    let spans = cuts.windows(2).filter_map(|w| {
        let ((a, open_a), (b, open_b)) = (&w[0], &w[1]);
        let middle = match (a, b) {
            (Some(a), Some(b)) if a >= b => return None,
            (Some(a), Some(b)) => (a.clone() + b.clone()) / two.clone(),
            (Some(a), None) => a.clone() + Rat::ONE,
            (None, Some(b)) => b.clone() - Rat::ONE,
            (None, None) => Rat::ZERO,
        };
        let end = |e: &Option<Rat>, s: f64| e.as_ref().map_or(far(s), written);
        Some((SetE::Interval { lo: end(a, -1.0), hi: end(b, 1.0), lo_open: *open_a || a.is_none(), hi_open: *open_b || b.is_none() }, middle))
    });
    Some((spans.collect(), at.iter().filter(|c| !out.contains(c)).cloned().collect()))
}

/// 折れ目の点での答え
enum Corner {
    Value(Box<Formula>),
    /// 左右の導関数が違い、導関数の無い式がある
    Broken,
}

/// 折れ目 `c` での文。左 `l`・右 `r` は、両どなりの区間の中の点
fn corner(body: &Formula, var: &str, c: &Rat, l: &Rat, r: &Rat, params: &Params) -> Option<Corner> {
    let here = written(c);
    let (unknown, broken) = (std::cell::Cell::new(false), std::cell::Cell::new(false));
    let slope = |e: &Expr| -> Option<Expr> {
        let (mut inside, mut order) = (e, 0usize);
        while let Expr::Binder { op, var: v, args, body } = inside {
            if op != "diff" || v != var || !args.is_empty() || order == ORDER {
                return None;
            }
            (inside, order) = (body, order + 1);
        }
        let (mut a, mut b) = (crate::expand::expand(&flat(inside, var, l), params).ok()?, crate::expand::expand(&flat(inside, var, r), params).ok()?);
        let own = crate::expand::expand(&put(&flat(inside, var, c), var, &here), params).ok()?;
        let same = |p: &Expr, q: &Expr| crate::belongs::is_exact_zero(&crate::diff::sub(p.clone(), q.clone()), params);
        let mut value = put(&a, var, &here);
        if !same(&value, &own) || !same(&put(&b, var, &here), &own) {
            return None;
        }
        for _ in 0..order {
            (a, b) = (crate::diff::diff(&a, var).ok()?, crate::diff::diff(&b, var).ok()?);
            value = put(&a, var, &here);
            let other = put(&b, var, &here);
            if !same(&value, &other) {
                let gap = super::rational(&crate::diff::sub(value, other))?;
                broken.set(broken.get() || gap != Rat::ZERO);
                return None;
            }
        }
        Some(value)
    };
    let at = body.rewrite_exprs(&|e| {
        let whole = e.rewrite(&|x| match x {
            Expr::Binder { op, .. } if op == "diff" => slope(x).or_else(|| {
                unknown.set(true);
                None
            }),
            _ => None,
        });
        Some(put(&flat(&whole, var, c), var, &here))
    });
    if broken.get() {
        return Some(Corner::Broken);
    }
    (!unknown.get()).then(|| Corner::Value(Box::new(at)))
}

/// 等式・不等式と、その「かつ」だけの文
fn claims(f: &Formula) -> bool {
    match f {
        Formula::Chain(_) => true,
        Formula::And(v) => v.iter().all(claims),
        _ => false,
    }
}

struct Read<'a> {
    var: &'a String,
    body: Formula,
    spans: Vec<(SetE, Rat)>,
    points: Vec<Rat>,
}

fn read(f: &Formula) -> Option<Read<'_>> {
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    if !claims(body) {
        return None;
    }
    let body = body.rewrite_exprs(&|e| Some(opened(e, var)));
    let (mut at, fine) = (Vec::new(), std::cell::Cell::new(true));
    let mut whole = Vec::new();
    exprs(&body, &mut whole);
    if !whole.iter().any(has_kink) {
        return None;
    }
    for e in &whole {
        let _ = e.rewrite(&|x| {
            fine.set(fine.get() && !matches!(x, Expr::Binder { op, var: v, .. } if op != "diff" && v == var));
            None
        });
        corners(e, var, &mut at)?;
    }
    if !fine.get() || at.is_empty() {
        return None;
    }
    let (spans, points) = pieces(range.as_deref(), at)?;
    Some(Read { var, body, spans, points })
}

fn exprs(f: &Formula, out: &mut Vec<Expr>) {
    match f {
        Formula::Chain(c) => out.extend(c.exprs.iter().cloned()),
        Formula::And(v) => v.iter().for_each(|f| exprs(f, out)),
        _ => {}
    }
}

/// 折れ目 `c` の両どなりの点（折れ目どうしの間の真ん中か、1 だけ離れた点）
fn beside(r: &Read, c: &Rat) -> (Rat, Rat) {
    let two = Rat::ONE + Rat::ONE;
    let mut all = Vec::new();
    let mut whole = Vec::new();
    exprs(&r.body, &mut whole);
    whole.iter().for_each(|e| {
        let _ = corners(e, r.var, &mut all);
    });
    let left = all.iter().filter(|p| *p < c).max().map_or(c.clone() - Rat::ONE, |p| (p.clone() + c.clone()) / two.clone());
    let right = all.iter().filter(|p| *p > c).min().map_or(c.clone() + Rat::ONE, |p| (p.clone() + c.clone()) / two.clone());
    (left, right)
}

/// 折れ目で分けた文
pub(super) fn split(f: &Formula, params: &Params) -> Option<Formula> {
    let r = read(f)?;
    let mut out = Vec::new();
    for (range, at) in &r.spans {
        let body = r.body.rewrite_exprs(&|e| Some(flat(e, r.var, at)));
        out.push(Formula::Quant { exists: false, var: r.var.clone(), range: Some(Box::new(range.clone())), body: Box::new(body) });
    }
    for c in &r.points {
        let (left, right) = beside(&r, c);
        match corner(&r.body, r.var, c, &left, &right, params)? {
            Corner::Value(f) => out.push(*f),
            Corner::Broken => return None,
        }
    }
    Some(if out.len() == 1 { out.remove(0) } else { Formula::And(out) })
}

/// 導関数の無い折れ目（反例）
pub(super) fn broken(f: &Formula, params: &Params) -> Option<(String, String)> {
    let r = read(f)?;
    r.points.iter().find_map(|c| {
        let (left, right) = beside(&r, c);
        matches!(corner(&r.body, r.var, c, &left, &right, params), Some(Corner::Broken)).then(|| (r.var.clone(), format!("= {c}")))
    })
}

/// 折れる中身の定積分 $\int_{-\pi}^\pi\operatorname{sgn}(x)\sin nx\,dx$・$\int_{-\infty}^\infty f\,dx$（$f$ は場合分け）を、折れ目で区切った積分の和に。
/// 1 つも直さなければ None
pub(crate) fn areas(e: &Expr, params: &Params) -> Option<Expr> {
    let hit = std::cell::Cell::new(false);
    let out = e.rewrite(&|x| {
        let Expr::Binder { op, var, args, body } = x else { return None };
        let ([lo, hi], "int") = (args.as_slice(), op.as_str()) else { return None };
        let body = opened(body, var);
        if !has_kink(&body) {
            return None;
        }
        let size = |e: &Expr| match e.infinity_sign() {
            Some(s) => Some(f64::from(s) * f64::INFINITY),
            None => {
                let open = crate::expand::expand(e, params).ok()?;
                let p = crate::eval::Program::compile_with(&open, &[], params).ok()?;
                let mut out = [num_complex::Complex64::new(0.0, 0.0)];
                p.eval_batch(&[], &mut out);
                (out[0].im == 0.0 && out[0].re.is_finite()).then_some(out[0].re)
            }
        };
        let (a, b) = (size(lo)?, size(hi)?);
        let mut at = Vec::new();
        corners(&body, var, &mut at)?;
        at.sort();
        at.dedup();
        // 端と紛れる近さの折れ目は、端とちょうど同じ数のときだけ除く
        let mut inside = Vec::new();
        for c in at {
            let v = c.to_f64().value();
            let near = |w: f64, e: &Expr| (v - w).abs() < 1e-9 * (1.0 + v.abs()) && super::rational(e).as_ref() != Some(&c);
            if near(a, lo) || near(b, hi) {
                return None;
            }
            if a < v && v < b {
                inside.push(c);
            }
        }
        if a >= b || inside.len() > MOST {
            return None;
        }
        let mut cuts = vec![(lo.clone(), None)];
        cuts.extend(inside.iter().map(|c| (written(c), Some(c.clone()))));
        cuts.push((hi.clone(), None));
        let two = Rat::ONE + Rat::ONE;
        // 端が無理数の区間の中の点は、折れ目から外へ、端より近く
        let near = |v: f64| Rat::try_from((v * 1024.0).round()).ok().map(|r| r / Rat::from(crate::exact::num::Int::from(1024)));
        let mut sum: Option<Expr> = None;
        for w in cuts.windows(2) {
            let middle = match (&w[0].1, &w[1].1) {
                (Some(p), Some(q)) => (p.clone() + q.clone()) / two.clone(),
                (None, Some(q)) if a.is_infinite() => q.clone() - Rat::ONE,
                (Some(p), None) if b.is_infinite() => p.clone() + Rat::ONE,
                (None, Some(q)) => near((a + q.to_f64().value()) / 2.0)?,
                (Some(p), None) => near((b + p.to_f64().value()) / 2.0)?,
                (None, None) => match (a.is_finite(), b.is_finite()) {
                    (true, true) => near((a + b) / 2.0)?,
                    (true, false) => near(a + 1.0)?,
                    (false, true) => near(b - 1.0)?,
                    _ => Rat::ZERO,
                },
            };
            let g = flat(&body, var, &middle);
            // 丸めた中の点が、区間の外に出ていないか
            let m = middle.to_f64().value();
            let bound = |c: &(Expr, Option<Rat>), end: f64| c.1.as_ref().map_or(end, |c| c.to_f64().value());
            if has_kink(&g) || !(bound(&w[0], a) < m && m < bound(&w[1], b)) {
                return None;
            }
            if matches!(g, Expr::Num(v) if v == 0.0) {
                continue;
            }
            let part = Expr::Binder { op: "int".into(), var: var.clone(), args: vec![w[0].0.clone(), w[1].0.clone()], body: Box::new(g) };
            sum = Some(match sum {
                Some(s) => crate::diff::add(s, part),
                None => part,
            });
        }
        hit.set(true);
        Some(sum.unwrap_or(Expr::Num(0.0)))
    });
    hit.get().then_some(out)
}

/// 中の定積分を [`areas`] で分けた文
pub(super) fn parted(f: &Formula, params: &Params) -> Option<Formula> {
    let hit = std::cell::Cell::new(false);
    let g = f.rewrite_exprs(&|e| {
        let new = areas(e, params)?;
        hit.set(true);
        Some(new)
    });
    hit.get().then_some(g)
}
