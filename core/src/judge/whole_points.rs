//! 整数を動かす文と集合を、範囲が有限と言えるときに、点を全部調べて決める（検算 qa9）。
//!
//! - $\exists x,y,z\in\mathbb Z,\ x^2+y^2+z^2=28$・$\exists x,y\in\mathbb N_0,\ 5x+9y=13$・$\exists x,y\in\mathbb N,\ x^2-16y^2=1$（どれも偽）:
//!   条件を満たす整数の点を全部並べ（`views/set_of_sets.rs` の `whole_points`）、無ければ偽、あれば例。∀ は反例の集合が空か
//! - $\min\{x\in\mathbb N\mid x>1,\ \exists y\in\mathbb N,\ x^2-11y^2=1\}=10$: 1 から順に調べ、初めて入った数。
//!   それより小さい数が全部入らないと決まったときだけ答える
//!
//! 範囲が有限と言えなければ（$x^2-2y^2=-1$ など）None（ほかの道に任せる）

use crate::eval::Params;
use crate::parser::{Expr, Formula, SetE};

/// [`least`] で調べる数の目安（時間の守りは別に置く）
const MOST: usize = 200_000;
/// [`least`] の時間の守り [ms]
const TIME: f64 = 1500.0;

/// 範囲が整数の集合なら、点の条件に（ℕ・ℤ・ℤ∩[0,∞)・名前）
fn ranged(var: &str, set: &SetE, depth: usize) -> Option<Vec<Formula>> {
    let own = |s: &SetE| Formula::In(Expr::Var(var.into()), s.clone());
    match set {
        SetE::Numbers('ℕ' | 'ℤ') => Some(vec![own(set)]),
        // 素数の全体 ℙ（自分で決めた名前でなければ）
        SetE::Named(n) if matches!(n.as_str(), "vec_P" | "bb_P") && crate::expand::set_def(n).is_none() => {
            let prime = Expr::Call(crate::functions::Func::IsPrime, vec![Expr::Var(var.into())]);
            let one = Formula::Chain(crate::parser::Chain { exprs: vec![prime, Expr::Num(1.0)], rels: vec![crate::parser::Rel::Eq], pos: vec![0, 0] });
            Some(vec![own(&SetE::Numbers('ℕ')), one])
        }
        SetE::Named(n) if depth < 8 => ranged(var, &crate::expand::set_def(n)?, depth + 1),
        SetE::Inter(a, b) => {
            let (first, other) = match (ranged(var, a, depth + 1), ranged(var, b, depth + 1)) {
                (Some(v), _) => (v, b),
                (None, Some(v)) => (v, a),
                _ => return None,
            };
            matches!(**other, SetE::Interval { .. }).then(|| first.into_iter().chain([own(other)]).collect())
        }
        _ => None,
    }
}

/// 重なった同じ種類の量化を外した、文字・条件・中身
fn peeled(f: &Formula, some: bool, vars: &mut Vec<String>, conds: &mut Vec<Formula>) -> Option<Formula> {
    match f {
        Formula::Quant { exists, var, range: Some(set), body } if *exists == some => {
            if vars.contains(var) {
                return None;
            }
            conds.extend(ranged(var, set, 0)?);
            vars.push(var.clone());
            peeled(body, some, vars, conds)
        }
        f if crate::judge::quantified(f) => None,
        f => Some(f.clone()),
    }
}

/// 整数だけを動かし、動く文字の式で数を割り切る条件 $k\mid40$ のある文か
pub(crate) fn divides(f: &Formula) -> bool {
    let (mut vars, mut conds) = (Vec::new(), Vec::new());
    let Formula::Quant { exists, .. } = f else { return false };
    let Some(body) = peeled(f, *exists, &mut vars, &mut conds) else { return false };
    let found = std::cell::Cell::new(false);
    let _ = body.rewrite_exprs(&|e| {
        if let Expr::Call(crate::functions::Func::Mod, a) = e {
            let moves = |e: &Expr| vars.iter().any(|v| e.uses_var(v));
            found.set(found.get() || matches!(a.as_slice(), [n, d] if !moves(n) && moves(d)));
        }
        None
    });
    found.get()
}

/// 整数だけを動かす文の真偽と、例・反例
pub(super) fn decide(f: &Formula) -> Option<(bool, Vec<(String, String)>)> {
    if let Formula::Not(a) = f {
        return decide(a).map(|(t, shown)| (!t, shown));
    }
    let Formula::Quant { exists, .. } = f else { return None };
    let (mut vars, mut conds) = (Vec::new(), Vec::new());
    let body = peeled(f, *exists, &mut vars, &mut conds)?;
    conds.push(if *exists { body } else { Formula::Not(Box::new(body)) });
    let conds = Formula::And(conds);
    let Some(points) = crate::views::set_of_sets::integers(&conds, &vars) else {
        // 1 次の等式と合同の連立は、点の数によらず解ける
        let shown = |p: Vec<i128>| vars.iter().zip(p).map(|(v, x)| (v.clone(), format!("= {}", x.to_string().replace('-', "−")))).collect();
        return super::linear_systems::decide(&conds, &vars).map(|p| (p.is_some() == *exists, p.map_or_else(Vec::new, shown)));
    };
    let shown = points.first().map_or_else(Vec::new, |p| vars.iter().zip(p).map(|(v, x)| (v.clone(), format!("= {}", x.to_string().replace('-', "−")))).collect());
    Some((points.is_empty() != *exists, shown))
}

/// 決まらなかった整数の文 $\forall a,b,c\in\mathbb Z\,(a^2+b^2=c^2\Rightarrow7\mid ab)$ の反例（∃ なら例）を、0 に近い組から探す。
/// 数を入れた文は分数のまま比べるので、見つかれば確か。見つからなければ何も言わない
pub(super) fn near_zero(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    /// 調べる組の数の目安
    const PAIRS: usize = 30_000;
    if let Formula::Not(a) = f {
        return near_zero(a, params).map(|(t, shown)| (!t, shown));
    }
    let Formula::Quant { exists, .. } = f else { return None };
    let (mut vars, mut conds) = (Vec::new(), Vec::new());
    let body = peeled(f, *exists, &mut vars, &mut conds)?;
    if vars.len() > 5 {
        return None;
    }
    // 範囲は ℤ か ℕ だけ
    let mut natural = vec![false; vars.len()];
    for c in &conds {
        let Formula::In(Expr::Var(v), SetE::Numbers(k)) = c else { return None };
        natural[vars.iter().position(|w| w == v)?] |= *k == 'ℕ';
    }
    let mut size = 1i64;
    while (2 * size as usize + 3).checked_pow(vars.len() as u32).is_some_and(|n| n <= PAIRS) && size < 200 {
        size += 1;
    }
    // 0, 1, −1, 2, −2, … の順（ℕ は 1 から）
    let runs: Vec<Vec<f64>> = natural.iter().map(|n| if *n { (1..=size).map(|k| k as f64).collect() } else { std::iter::once(0.0).chain((1..=size).flat_map(|k| [k as f64, -k as f64])).collect() }).collect();
    let mut best: Option<(f64, Vec<f64>)> = None;
    let mut pick = vec![0usize; vars.len()];
    loop {
        if crate::timing::overtime() {
            return None;
        }
        let at: Vec<f64> = pick.iter().zip(&runs).map(|(k, r)| r[*k]).collect();
        let far = at.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        if best.as_ref().is_none_or(|b| far < b.0) {
            let here = crate::logic::substitute(&body, &|n: &str| vars.iter().position(|v| v == n).map(|k| Expr::Num(at[k])));
            if holds(&here, params) == Some(*exists) {
                best = Some((far, at));
            }
        }
        let Some(k) = (0..pick.len()).rev().find(|k| pick[*k] + 1 < runs[*k].len()) else { break };
        pick[k] += 1;
        pick[k + 1..].iter_mut().for_each(|p| *p = 0);
    }
    let (_, at) = best?;
    Some((*exists, vars.iter().zip(at).map(|(v, x)| (v.clone(), format!("= {}", x.to_string().replace('-', "−")))).collect()))
}

/// 同じつなぎ（`all` なら ∧）の入れ子の段
fn nesting(f: &Formula, all: bool) -> usize {
    match f {
        Formula::And(v) if all => 1 + v.iter().map(|g| nesting(g, all)).max().unwrap_or(0),
        Formula::Or(v) if !all => 1 + v.iter().map(|g| nesting(g, all)).max().unwrap_or(0),
        _ => 0,
    }
}

/// 同じつなぎの中の文を、書いた順に（くり返しは初めの 1 つだけ）
fn leaves<'f>(f: &'f Formula, all: bool, out: &mut Vec<&'f Formula>) {
    match f {
        Formula::And(v) if all => v.iter().for_each(|g| leaves(g, all, out)),
        Formula::Or(v) if !all => v.iter().for_each(|g| leaves(g, all, out)),
        f => {
            if !out.contains(&f) {
                out.push(f);
            }
        }
    }
}

/// ∧・∨ でつないだ文 $14\mid140\land20\mid140\land\forall m\,(\cdots)$ の真偽を、1 つ 1 つの答えから
pub(super) fn pieces(f: &Formula, params: &Params) -> Option<bool> {
    let (parts, all) = match f {
        Formula::And(v) => (v, true),
        Formula::Or(v) => (v, false),
        _ => return None,
    };
    if !parts.iter().any(super::quantified) {
        return None;
    }
    // 何百個もつないだ文は (((a∧b)∧c)∧…) の木。1 つ外すたびに判定の全部を積み直すとスタックがあふれるので、平らに並べ、同じ文は 1 回だけ
    let mut flat: Vec<&Formula> = Vec::new();
    if nesting(f, all) > 16 {
        leaves(f, all, &mut flat);
    } else {
        flat.extend(parts);
    }
    let mut known = true;
    for g in flat {
        match super::truth(g, params) {
            Some(t) if t != all => return Some(!all),
            Some(_) => {}
            None => known = false,
        }
    }
    known.then_some(all)
}

/// 並べた整数だけを動く文 $\forall n\in\{1,\dots,15\},\ \sum_{d\mid n}\mu(d)=\lfloor\frac1n\rfloor$ の真偽と、例・反例。
/// 値を 1 つずつ入れて展開し（Σ・Π の番号も並ぶ）、分数のまま比べる。分数にならない式があれば None
pub(super) fn listed(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    /// 調べる組の数の目安
    const PAIRS: usize = 20_000;
    let mut runs: Vec<(String, Vec<f64>)> = Vec::new();
    let Formula::Quant { exists, .. } = f else { return None };
    let mut at = f;
    while let Formula::Quant { exists: e, var, range: Some(set), body } = at {
        if e != exists {
            return None;
        }
        let SetE::Finite(items) = &**set else { return None };
        let items = items.iter().map(|e| super::residues::exact(e, params).filter(|q| q.1 == 1).map(|q| q.0 as f64)).collect::<Option<Vec<_>>>()?;
        runs.push((var.clone(), items));
        at = body;
    }
    if super::quantified(at) || runs.iter().try_fold(1usize, |s, r| s.checked_mul(r.1.len())).is_none_or(|n| n > PAIRS) {
        return None;
    }
    let mut pick = vec![0; runs.len()];
    if runs.iter().any(|r| r.1.is_empty()) {
        return Some((!exists, Vec::new()));
    }
    loop {
        if crate::timing::overtime() {
            return None;
        }
        let here = |m: &str| runs.iter().zip(&pick).find(|(r, _)| r.0 == m).map(|(r, k)| Expr::Num(r.1[*k]));
        let t = holds(&crate::logic::substitute(at, &here), params)?;
        if t == *exists {
            let shown = runs.iter().zip(&pick).map(|(r, k)| (r.0.clone(), format!("= {}", r.1[*k].to_string().replace('-', "−")))).collect();
            return Some((*exists, shown));
        }
        let Some(k) = (0..pick.len()).rev().find(|k| pick[*k] + 1 < runs[*k].1.len()) else { return Some((!exists, Vec::new())) };
        pick[k] += 1;
        pick[k + 1..].iter_mut().for_each(|p| *p = 0);
    }
}

/// 漸化式で決まる項があるか
fn steps(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Index { name, .. } if crate::expand::current_defs().seq(name).is_some_and(|s| s.explicit().is_none())));
        None
    });
    found.get()
}

/// 積分・極限・微分などが入っているか（有限の Σ・Π は、分数のまま計算できる）
fn analytic(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Binder { op, .. } if !matches!(op.as_str(), "sum" | "prod" | "max" | "min")));
        None
    });
    found.get()
}

/// 値が分数にならない関数（√・ln・sin など）を使う漸化式の項があるか
fn rounds(e: &Expr) -> bool {
    use crate::functions::Func as F;
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        let Expr::Index { name, .. } = x else { return None };
        let defs = crate::expand::current_defs();
        if let Some((_, _, body)) = defs.seq(name).and_then(|s| s.single_step()) {
            body.rewrite(&|y| {
                let plain = match y {
                    Expr::Call(f, _) => matches!(f, F::Gamma | F::NCr | F::Mod | F::Gcd | F::Lcm | F::Floor | F::Ceil | F::Abs | F::Max | F::Min | F::Piece),
                    Expr::Const(_) => false,
                    _ => true,
                };
                found.set(found.get() || !plain);
                None
            });
        }
        None
    });
    found.get()
}

/// 展開で、書いていない小数・大きい整数が出てきたか（f64 で足した和・漸化式の項。丸めが入っているかもしれない）
fn folded(written: &Expr, open: &Expr) -> bool {
    let numbers = |e: &Expr| {
        let all = std::cell::RefCell::new(Vec::new());
        e.rewrite(&|x| {
            if let Expr::Num(v) = x {
                all.borrow_mut().push(v.abs());
            }
            None
        });
        all.into_inner()
    };
    // 2⁵³ より小さくても、階乗と二項係数を f64 で足した和は 1 ずれていることがある（Σ(−1)ᵏC(18,k)(18−k)!）
    const SURE: f64 = 1e12;
    let own = numbers(written);
    numbers(open).iter().any(|v| (v.fract() != 0.0 || *v >= SURE) && !own.contains(v))
}

/// 文字の無い条件の真偽を、展開して分数のまま
fn holds(f: &Formula, params: &Params) -> Option<bool> {
    const WHOLE: f64 = (1u64 << 48) as f64;
    let value = |e: &Expr| {
        // √ や ln のある漸化式の項は、f64 の値（1.999…96 が 2 になる）しか分からない
        if rounds(e) {
            return None;
        }
        // 積分・極限を f64 で求めた値は、2⁵² の近くでは整数に見える（∫₁² 52x⁵¹dx が 1 小さい）。厳密値の道の分数だけ
        if analytic(e) {
            let defs = crate::expand::current_defs();
            let work = || crate::exact::convert::Converter::new(&defs, params).with_letters(&[], &[], e).ok()?.as_rat().cloned();
            let v = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 5, work).0?;
            return Some((v.numerator().to_string().parse().ok()?, v.denominator().to_string().parse().ok()?));
        }
        let open = crate::expand::expand(e, params).ok()?;
        // 漸化式の項は、整数に見えても（2 − 2⁻⁵³ が 2 になる）f64 の値なので、分数で
        if !folded(e, &open) && !steps(e) {
            return super::residues::exact(&open, params);
        }
        // 和や項が、丸めた小数にたたまれた（Σ 9!/j! = 986410.000000004）。その桁を値と読まずに、分数で計算し直す
        let v = super::build::Builder::new(params).rational(e)?;
        // f64 で進めた漸化式の項は、2⁵² の近くでは小数の分が消えて、違う整数に見える（u_53 = 6243314768165357 と …359）
        if steps(e) && v.to_f64().value().abs() >= WHOLE {
            return None;
        }
        Some((v.numerator().to_string().parse().ok()?, v.denominator().to_string().parse().ok()?))
    };
    let gap = |a: &Expr, b: &Expr| {
        let (p, q) = (value(a)?, value(b)?);
        Some(p.0.checked_mul(q.1)?.cmp(&q.0.checked_mul(p.1)?))
    };
    Some(match f {
        Formula::True => true,
        Formula::False => false,
        Formula::Not(a) => !holds(a, params)?,
        Formula::And(v) => v.iter().map(|g| holds(g, params)).collect::<Option<Vec<_>>>()?.into_iter().all(|t| t),
        Formula::Or(v) => v.iter().map(|g| holds(g, params)).collect::<Option<Vec<_>>>()?.into_iter().any(|t| t),
        Formula::Implies(a, b) => !holds(a, params)? || holds(b, params)?,
        Formula::Iff(a, b) => holds(a, params)? == holds(b, params)?,
        Formula::Ne(a, b) => gap(a, b)?.is_ne(),
        Formula::Chain(c) => {
            use crate::parser::Rel;
            let v = c.exprs.windows(2).map(|w| gap(&w[0], &w[1])).collect::<Option<Vec<_>>>()?;
            v.iter().zip(&c.rels).all(|(o, r)| match r {
                Rel::Eq => o.is_eq(),
                Rel::Lt => o.is_lt(),
                Rel::Le => o.is_le(),
                Rel::Gt => o.is_gt(),
                Rel::Ge => o.is_ge(),
            })
        }
        _ => return None,
    })
}

/// 文字の無い条件の真偽（∃ は、整数の点を全部調べて）
fn truth(f: &Formula, params: &Params) -> Option<bool> {
    match f {
        Formula::And(v) => {
            let mut all = Some(true);
            for g in v {
                match truth(g, params) {
                    Some(false) => return Some(false),
                    None => all = None,
                    _ => {}
                }
            }
            all
        }
        Formula::Not(a) => truth(a, params).map(|t| !t),
        Formula::Quant { .. } => decide(f).map(|d| d.0),
        f => super::holds(f, params),
    }
}

/// 自然数の集合 $\{n\in\mathbb N\mid\cdots\}$ のいちばん小さい元
pub(crate) fn least(s: &SetE, params: &Params) -> Option<f64> {
    let named = if let SetE::Named(n) = s { crate::expand::set_def(n) } else { None };
    let SetE::Builder { point: Expr::Var(v), cond } = named.as_ref().unwrap_or(s) else { return None };
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let natural = parts.iter().position(|p| matches!(p, Formula::In(Expr::Var(n), SetE::Numbers('ℕ')) if n == v))?;
    parts.remove(natural);
    let mut used = Vec::new();
    let fixed = |m: &str| params.get(m).filter(|c| c.im == 0.0 && m != v).and_then(|c| super::literal::exact(c.re)).map(|q| super::literal::written(&q));
    parts.iter().for_each(|p| p.collect_vars(&mut used));
    used.retain(|m| fixed(m).is_some());
    let rest = crate::logic::substitute(&Formula::And(parts), &fixed);
    crate::expand::note_params(&used);
    // ほかの条件は、今までの道が端から決める
    let prime = std::cell::Cell::new(false);
    rest.rewrite_exprs(&|e| {
        prime.set(prime.get() || matches!(e, Expr::Call(crate::functions::Func::IsPrime, _)));
        None
    });
    let some = |f: &Formula| matches!(f, Formula::And(v) if v.iter().any(crate::judge::quantified));
    if !prime.get() && !some(&rest) {
        return None;
    }
    let start = crate::timing::now_ms();
    for n in 1..=MOST {
        if n % 64 == 0 && crate::timing::now_ms() - start > TIME {
            crate::timing::note_cut();
            return None;
        }
        let at = crate::logic::substitute(&rest, &|m: &str| (m == v).then_some(Expr::Num(n as f64)));
        if truth(&at, params)? {
            return Some(n as f64);
        }
    }
    None
}
