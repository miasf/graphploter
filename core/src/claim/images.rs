//! 平面・空間の集合の包含で、格子と境目（[`super::points`]）のほかに調べる点（文書 26 の SN12）:
//! 左の像 $\{(\cos t, \sin t) \mid 0 \le t \le 2\pi\}$ の点と、両側に書いてある有限集合の点（数の上限は無い）。
//! 像の点は、名前ごとの範囲を等分して作る標本なので、反例が無いことは証明ではない。
//!
//! 像の書き方をそろえるのもここ（文書 36 の RG4）: ∃ で書いた像 `{x ∣ ∃t∈S (x = g(t))}` を `{g(t) ∣ t∈S}` に（[`unfold`]）、
//! 写像の名前の像 `f[A]` を `{f(t) ∣ t∈A}` に（[`spelled`]）

use crate::eval::{Params, Program};
use crate::logic::{Lit, Op};
use crate::parser::{Expr, Formula, SetE};
use num_complex::Complex64 as C;

pub(super) struct Points {
    /// 左の像の点（必ず左にある）
    pub image: Vec<Vec<f64>>,
    /// 書いてある有限集合の点（左にあるとは限らない）
    pub listed: Vec<Vec<f64>>,
}

/// 2 つ以上の文字を動かす像を、∃ の条件に直した集合: $\{a\mid a,b\in\mathbb R,\ a^2+b^2=1\}$ は $\{a\mid\exists b\ (a^2+b^2=1)\}$、
/// $\{ab\mid\dots\}$ は $\{t\mid\exists a\exists b\ (t=ab\wedge\dots)\}$。要素が組のもの・動く範囲を書いていない文字のあるものは None
pub(super) fn projected(s: &SetE) -> Option<SetE> {
    let SetE::Builder { point, cond } = super::sets::open(s) else { return None };
    // `0 + a` は、文字 1 つの像の印（`views/complex_sets.rs`）
    let point = match point {
        Expr::Bin(crate::parser::BinOp::Add, zero, v) if *zero == Expr::Num(0.0) && matches!(*v, Expr::Var(_)) => *v,
        Expr::Tuple(_) => return None,
        p => p,
    };
    let items = crate::logic::conjuncts(&cond);
    let mut moving: Vec<(String, SetE)> = Vec::new();
    let mut rest: Vec<Formula> = Vec::new();
    for f in &items {
        match f {
            Formula::In(Expr::Var(n), range) if !moving.iter().any(|m| m.0 == *n) && !crate::expand::is_slider(n) => moving.push((n.clone(), range.clone())),
            f => rest.push((*f).clone()),
        }
    }
    let mut used = Vec::new();
    point.collect_vars(&mut used);
    if moving.len() < 2 || used.is_empty() || !used.iter().all(|n| moving.iter().any(|m| m.0 == *n) || crate::expand::is_slider(n)) {
        return None;
    }
    let value = match &point {
        Expr::Var(v) => {
            let k = moving.iter().position(|m| m.0 == *v)?;
            let (n, range) = moving.remove(k);
            rest.insert(0, Formula::In(Expr::Var(n), range));
            point.clone()
        }
        p => {
            let t = Expr::Var("#image".into());
            rest.insert(0, Formula::Chain(crate::parser::Chain { exprs: vec![t.clone(), p.clone()], rels: vec![crate::parser::Rel::Eq], pos: vec![0, 0] }));
            t
        }
    };
    let body = moving.into_iter().rev().fold(Formula::And(rest), |g, (var, range)| Formula::Quant { exists: true, var, range: Some(Box::new(range)), body: Box::new(g) });
    Some(SetE::Builder { point: value, cond: Box::new(body) })
}

/// 名前の数ごとの、1 つの名前の標本の数
fn samples(names: usize) -> usize {
    match names {
        1 => 2001,
        2 => 61,
        3 => 15,
        _ => 7,
    }
}

/// 要素が式の内包（像）が中にあるか
pub(super) fn has_image(s: &SetE) -> bool {
    match super::sets::open(s) {
        SetE::Builder { point, .. } => crate::bound::distinct_names(&point).is_none(),
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => has_image(&a) || has_image(&b),
        SetE::Complement(a) => has_image(&a),
        _ => false,
    }
}

pub(super) fn points(left: &SetE, right: &SetE, dim: usize, params: &Params) -> Points {
    let mut listed = Vec::new();
    collect_listed(left, params, &mut listed, 0);
    collect_listed(right, params, &mut listed, 0);
    listed.retain(|p| p.len() == dim);
    let mut image = image_points(&super::sets::open(left), params).unwrap_or_default();
    image.retain(|p| p.len() == dim);
    Points { image, listed }
}

fn collect_listed(s: &SetE, params: &Params, out: &mut Vec<Vec<f64>>, depth: usize) {
    if depth > super::sets::MAX_NAMES {
        return;
    }
    match super::sets::open(s) {
        f @ SetE::Finite(_) => out.extend(crate::relation::enumerate(&f, params).unwrap_or_default()),
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => {
            collect_listed(&a, params, out, depth + 1);
            collect_listed(&b, params, out, depth + 1);
        }
        SetE::Complement(a) => collect_listed(&a, params, out, depth + 1),
        _ => {}
    }
}

/// 像 {(f, g) ∣ 条件} の点。名前の範囲が分からなければ None
fn image_points(s: &SetE, params: &Params) -> Option<Vec<Vec<f64>>> {
    let SetE::Builder { point, cond } = s else { return None };
    if crate::bound::distinct_names(point).is_some() {
        return None;
    }
    let sets = crate::expand::set_def;
    let names = crate::bound::names(point, cond, &crate::expand::is_slider);
    if names.is_empty() || names.len() > 4 {
        return None;
    }
    let vars: Vec<String> = (0..names.len()).map(|k| format!("#im{k}")).collect();
    let put = |v: &str| names.iter().position(|n| n == v).map(|k| Expr::Var(vars[k].clone()));
    let refs: Vec<&str> = vars.iter().map(String::as_str).collect();
    let compile = |e: &Expr| -> Option<Program> { Program::compile_with(&super::sets::expanded(e, params).ok()?, &refs, params).ok() };
    let coords: Vec<Program> = crate::logic::components(point).iter().map(|e| compile(&e.substitute(&put))).collect::<Option<_>>()?;
    let clauses = crate::logic::clauses(&crate::logic::substitute(cond, &put), &[], &sets).ok()?;
    let mut out = Vec::new();
    for clause in &clauses {
        // 名前ごとの値: その名前だけの条件の範囲から
        let mut axes: Vec<Vec<f64>> = Vec::new();
        for v in &vars {
            let own = |l: &&Lit| {
                let mut used = Vec::new();
                l.l.collect_vars(&mut used);
                l.r.collect_vars(&mut used);
                used.iter().any(|u| u == v) && used.iter().all(|u| u == v || !vars.contains(u))
            };
            let f = Formula::And(clause.iter().filter(own).cloned().map(crate::logic::lit_formula).collect());
            axes.push(super::line::values(&f, v, params, samples(vars.len()))?);
        }
        let total: usize = axes.iter().map(Vec::len).product();
        let mut cols: Vec<Vec<f64>> = vec![Vec::with_capacity(total); vars.len()];
        for i in 0..total {
            let mut rest = i;
            for (k, a) in axes.iter().enumerate() {
                cols[k].push(a[rest % a.len()]);
                rest /= a.len();
            }
        }
        if total == 0 {
            continue;
        }
        let columns: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let values = |p: &Program| -> Vec<f64> {
            let mut v = vec![C::new(0.0, 0.0); total];
            p.eval_batch(&columns, &mut v);
            v.into_iter().map(crate::eval::as_real).collect()
        };
        let mut keep = vec![true; total];
        for l in clause {
            let (a, b) = (values(&compile(&l.l)?), values(&compile(&l.r)?));
            for (k, (a, b)) in keep.iter_mut().zip(a.into_iter().zip(b)) {
                let tol = 1e-12 * (1.0 + a.abs().max(b.abs()));
                *k &= match l.op {
                    Op::Lt => a < b,
                    Op::Le => a <= b + tol,
                    Op::Eq => (a - b).abs() <= tol,
                    Op::Ne => (a - b).abs() > tol,
                };
            }
        }
        let made: Vec<Vec<f64>> = coords.iter().map(values).collect();
        out.extend((0..total).filter(|&i| keep[i]).map(|i| made.iter().map(|c| c[i] + 0.0).collect::<Vec<f64>>()));
    }
    Some(out)
}

// ---------------------------------------------------------------------------
// 像の書き方をそろえる（文書 36 の RG4）
// ---------------------------------------------------------------------------

/// ∃ で書いた像を、今までの道が t について解けないときだけ、要素を式で書いた像に直した集合
pub(crate) fn unfold(s: SetE) -> SetE {
    let go = |a: Box<SetE>| Box::new(unfold(*a));
    match s {
        SetE::Builder { point, cond } => match by_formula(&point, &cond) {
            Some(image) => settled(SetE::Builder { point, cond }, image),
            None => SetE::Builder { point, cond },
        },
        SetE::Union(a, b) => SetE::Union(go(a), go(b)),
        SetE::Inter(a, b) => SetE::Inter(go(a), go(b)),
        SetE::Diff(a, b) => SetE::Diff(go(a), go(b)),
        SetE::SymDiff(a, b) => SetE::SymDiff(go(a), go(b)),
        SetE::Product(v) => SetE::Product(v.into_iter().map(unfold).collect()),
        SetE::Complement(a) => SetE::Complement(go(a)),
        SetE::Closure(a) => SetE::Closure(go(a)),
        SetE::Interior(a) => SetE::Interior(go(a)),
        SetE::Boundary(a) => SetE::Boundary(go(a)),
        s => s,
    }
}

/// 行の集合・所属の中の [`unfold`]
pub(crate) fn unfold_formula(f: Formula) -> Formula {
    let all = |v: Vec<Formula>| v.into_iter().map(unfold_formula).collect();
    match f {
        Formula::Set(s) => Formula::Set(unfold(s)),
        Formula::In(p, s) => Formula::In(p, unfold(s)),
        Formula::Not(a) => Formula::Not(Box::new(unfold_formula(*a))),
        Formula::And(v) => Formula::And(all(v)),
        Formula::Or(v) => Formula::Or(all(v)),
        f => f,
    }
}

/// $\{(x,y)\mid\exists t\in S\,(x=f(t)\land y=g(t)\land\varphi)\}$ と同じ集合 $\{(f(t),g(t))\mid t\in S,\ \varphi\}$。
/// 要素のどの成分にも、ほかの成分を使わない式との等式があるときだけ（残りの条件の成分には、その式を入れる）
pub(super) fn by_formula(point: &Expr, cond: &Formula) -> Option<SetE> {
    if !matches!(cond, Formula::Quant { exists: true, .. } | Formula::And(_)) {
        return None;
    }
    let names: Vec<String> = crate::bound::distinct_names(point)?.into_iter().map(String::from).collect();
    let mut open = Vec::new();
    crate::relation::conjuncts(cond, &mut open);
    let mut rest = Vec::new();
    let mut moving: Vec<String> = Vec::new();
    // ∃ の頭を外して、束縛した名前の範囲を条件に
    while let Some(f) = open.pop() {
        let Formula::Quant { exists: true, var, range, body } = f else {
            rest.push(f);
            continue;
        };
        if moving.contains(&var) || names.contains(&var) {
            return None;
        }
        // 複素数の像は複素数の集合の道（views/complex_sets.rs）、整数・有理数を動く像は、番号で並べる道（set_image/discrete.rs など）が読む
        if matches!(range.as_deref(), Some(SetE::Numbers(k)) if *k != 'ℝ') {
            return None;
        }
        rest.push(Formula::In(Expr::Var(var.clone()), range.map_or(SetE::Numbers('ℝ'), |r| *r)));
        moving.push(var);
        crate::relation::conjuncts(&body, &mut open);
    }
    if moving.is_empty() || crate::logic::has_quantifier(&Formula::And(rest.clone()), &crate::expand::set_def) {
        return None;
    }
    let free = |e: &Expr| !names.iter().any(|n| e.uses_var(n));
    let mut values: Vec<Option<Expr>> = vec![None; names.len()];
    rest.reverse();
    rest.retain(|f| {
        let Formula::Chain(c) = f else { return true };
        let ([l, r], [crate::parser::Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return true };
        for (a, b) in [(l, r), (r, l)] {
            // (x, y) = (f(t), g(t)) は成分ごと
            let pairs: Vec<(&Expr, &Expr)> = match (a, b) {
                (Expr::Tuple(a), Expr::Tuple(b)) if a.len() == b.len() => a.iter().zip(b).collect(),
                _ => vec![(a, b)],
            };
            let own = |(a, b): &(&Expr, &Expr)| match a {
                Expr::Var(v) if free(b) => names.iter().position(|n| n == v),
                _ => None,
            };
            let at: Option<Vec<usize>> = pairs.iter().map(own).collect();
            if let Some(at) = at.filter(|at| at.iter().all(|&k| values[k].is_none())) {
                at.iter().zip(&pairs).for_each(|(&k, p)| values[k] = Some(p.1.clone()));
                return false;
            }
        }
        true
    });
    let values: Vec<Expr> = values.into_iter().collect::<Option<_>>()?;
    if !values.iter().any(|e| moving.iter().any(|t| e.uses_var(t))) {
        return None;
    }
    let put = |v: &str| names.iter().position(|n| n == v).map(|k| values[k].clone());
    let mut parts: Vec<Formula> = rest.iter().map(|f| crate::logic::substitute(f, &put)).collect();
    let cond = if parts.len() == 1 { parts.swap_remove(0) } else { Formula::And(parts) };
    Some(SetE::Builder { point: crate::logic::tuple_of(values), cond: Box::new(cond) })
}

thread_local! {
    /// 開くかを決めた ∃ の集合と、その答え（名前の集合は、使うたびに引かれるので）。定義の表と表示範囲が同じ間だけ使える
    static KNOWN: std::cell::RefCell<Known> = std::cell::RefCell::new(Known::default());
}

#[derive(Default)]
struct Known {
    defs: Option<std::rc::Rc<crate::expand::Defs>>,
    view: [f64; 6],
    list: Vec<(SetE, SetE)>,
}

/// ∃ で書いた集合 `written` を、像 `image` に替えるか
fn settled(written: SetE, image: SetE) -> SetE {
    let (defs, view) = (crate::expand::current_defs(), crate::expand::view_box());
    let known = KNOWN.with(|k| {
        let mut k = k.borrow_mut();
        if k.view != view || !k.defs.as_ref().is_some_and(|d| std::rc::Rc::ptr_eq(d, &defs)) {
            *k = Known { defs: Some(defs), view, list: Vec::new() };
        }
        k.list.iter().find(|p| p.0 == written).map(|p| p.1.clone())
    });
    if let Some(s) = known {
        return s;
    }
    let out = match &written {
        SetE::Builder { point, cond } if solvable(point, cond) => written.clone(),
        _ => image,
    };
    KNOWN.with(|k| k.borrow_mut().list.push((written, out.clone())));
    out
}

/// 今までの道が、∃ を消せるか
fn solvable(point: &Expr, cond: &Formula) -> bool {
    let [x0, x1, ..] = crate::expand::view_box();
    let coords = crate::bound::distinct_names(point).unwrap_or_default().into_iter().map(String::from).collect();
    let opts = crate::logic::QuantOptions { samples: 16, view: (x0, x1), coords, ranges: Vec::new() };
    crate::logic::solved(cond, &crate::expand::sliders(), &opts, &crate::expand::set_def)
}

/// 整数を並べた有限集合の像は、値を並べた集合（$f(x)=x\bmod3$ のように、逆に解けない写像でも決まる）
fn finite_image(f: &str, a: &SetE, params: &Params) -> Option<SetE> {
    let whole = |p: &Vec<f64>| matches!(p.as_slice(), [v] if v.fract() == 0.0 && v.abs() < 9e15);
    let points = crate::relation::enumerate(a, params).filter(|p| p.iter().all(whole))?;
    let Some(SetE::Builder { point, cond }) = crate::equation::map_image(f, a, params) else { return None };
    let Formula::In(Expr::Var(t), _) = &*cond else { return None };
    let values: Vec<Expr> = points.iter().map(|p| super::sets::expanded(&point.substitute(&|n: &str| (n == t).then(|| Expr::Num(p[0]))), params).ok()).collect::<Option<_>>()?;
    if values.is_empty() {
        return Some(SetE::Empty);
    }
    values.iter().all(|e| !matches!(e, Expr::Tuple(_))).then_some(SetE::Finite(values))
}

/// 写像の像 `f[A]` を、要素を式で書いた像 `{f(t) ∣ t∈A}` に（集合の演算の中も。写像でない名前は、そのまま）
pub(super) fn spelled(s: &SetE, params: &Params) -> SetE {
    let go = |a: &SetE| Box::new(spelled(a, params));
    match s {
        SetE::Image(f, a) => {
            let a = go(a);
            if let Some(s) = finite_image(f, &a, params) {
                return s;
            }
            match crate::equation::map_image(f, &a, params) {
                // 値が点の写像 f(t) = (cos t, sin t) は、成分を並べた組に
                Some(SetE::Builder { point, cond }) => match super::sets::expanded(&point, params) {
                    Ok(e @ Expr::Tuple(_)) => SetE::Builder { point: e, cond },
                    _ => SetE::Builder { point, cond },
                },
                Some(s) => s,
                None => SetE::Image(f.clone(), a),
            }
        }
        SetE::Preimage(f, a) => SetE::Preimage(f.clone(), go(a)),
        SetE::Union(a, b) => SetE::Union(go(a), go(b)),
        SetE::Inter(a, b) => SetE::Inter(go(a), go(b)),
        SetE::Diff(a, b) => SetE::Diff(go(a), go(b)),
        SetE::SymDiff(a, b) => SetE::SymDiff(go(a), go(b)),
        SetE::Complement(a) => SetE::Complement(go(a)),
        s => s.clone(),
    }
}
