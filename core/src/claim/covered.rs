//! 標本に反例の無かった包含 $x\subseteq y$ を、全部の点で示す（担当 ap1）。格子の点・見えている範囲だけの答えは真と言わないので、その代わり。
//!
//! 1. 閉包・内部・境界を決まりで開く: $\overline{A\cup B}=\overline A\cup\overline B$・$\partial A=\overline A\setminus A^\circ$・$(A\cap B)^\circ=A^\circ\cap B^\circ$・
//!    空でない凸集合 $\{g_i<0\}$（$g_i$ は凸関数）の閉包は $\{g_i\le0\}$、$\{g_i\le0\}$ の内部は $\{g_i<0\}$
//! 2. 開いた形どうしが、和・共通部分・差の組み立てから含まれるか
//! 3. 「どの点 $p$ でも $p\in x\Rightarrow p\in y$」の文の判定（[`crate::judge`]）。式で書いた点の集合は文字を動かし、像・逆像は定義に開く
//!
//! 決められなければ None

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

/// 名前をたどる段の上限
const DEEP: usize = 24;

pub(super) fn everywhere(x: &SetE, y: &SetE, params: &Params) -> Option<bool> {
    crate::expand::isolated(|| {
        let (x, y) = (normal(x, params, 0), normal(y, params, 0));
        if inside(&x, &y) {
            return Some(true);
        }
        same_points(&x, &y, params).filter(|t| *t).or_else(|| by_statement(&x, &y, params))
    })
}

// ---------------------------------------------------------------------------
// 形
// ---------------------------------------------------------------------------

/// 組み立てから $x\subseteq y$ と分かるか
fn inside(x: &SetE, y: &SetE) -> bool {
    use SetE::*;
    if x == y || matches!(x, Empty) {
        return true;
    }
    match (x, y) {
        (Union(a, b), _) => inside(a, y) && inside(b, y),
        (Diff(a, b), Diff(c, d)) if inside(a, c) && inside(d, b) => true,
        (_, Inter(c, d)) => inside(x, c) && inside(x, d),
        (Inter(a, b), _) if inside(a, y) || inside(b, y) => true,
        (Diff(a, _), _) if inside(a, y) => true,
        (_, Union(c, d)) => inside(x, c) || inside(x, d),
        (Closure(a), Closure(b)) | (Interior(a), Interior(b)) => inside(a, b),
        (Interior(a), _) => inside(a, y),
        (_, Closure(b)) => inside(x, b),
        _ => false,
    }
}

/// 名前を定義に、閉包・内部・境界を決まりで開いた形（書いた位置の番号は消す）
fn normal(s: &SetE, params: &Params, depth: usize) -> SetE {
    use SetE::*;
    if depth > DEEP {
        return s.clone();
    }
    let go = |s: &SetE| normal(s, params, depth + 1);
    let two = |f: fn(Box<SetE>, Box<SetE>) -> SetE, a: &SetE, b: &SetE| f(Box::new(go(a)), Box::new(go(b)));
    match s {
        Named(n) => crate::expand::set_def(n).map_or_else(|| s.clone(), |d| go(&d)),
        Union(a, b) => two(Union, a, b),
        Inter(a, b) => two(Inter, a, b),
        Diff(a, b) => two(Diff, a, b),
        Product(v) => Product(v.iter().map(go).collect()),
        Complement(a) => Complement(Box::new(go(a))),
        // {(x, y) ∣ (x, y) ∈ S} は S
        Builder { point, cond } => match &**cond {
            Formula::In(p, inner) if p == point && letters(point, params).is_some() => go(inner),
            c => Builder { point: point.clone(), cond: Box::new(plain(c)) },
        },
        // 単射なら f⁻¹(f(A)) = A
        Preimage(f, b) => match go(b) {
            Image(g, a) if g == *f && injective(f, params) => *a,
            // f(A) は {f(t) | t ∈ A} とも読まれる
            Builder { point: Expr::Apply { name, primes: 0, args }, cond } if name == *f && matches!(&*cond, Formula::In(p, _) if matches!(p, Expr::Var(_)) && args.as_slice() == std::slice::from_ref(p)) && injective(f, params) => {
                let Formula::In(_, a) = *cond else { return s.clone() };
                go(&a)
            }
            b => Preimage(f.clone(), Box::new(b)),
        },
        Image(f, a) => Image(f.clone(), Box::new(go(a))),
        Boundary(a) => Diff(Box::new(go(&Closure(a.clone()))), Box::new(go(&Interior(a.clone())))),
        Closure(a) => match go(a) {
            Union(p, q) => two(Union, &Closure(p), &Closure(q)),
            Product(v) => Product(v.iter().map(|s| go(&Closure(Box::new(s.clone())))).collect()),
            Interval { lo, hi, .. } if apart(&lo, &hi, params) => Interval { lo_open: lo.infinity_sign().is_some(), hi_open: hi.infinity_sign().is_some(), lo, hi },
            a @ Closure(_) => a,
            a => convex(&a, params).map_or_else(|| Closure(Box::new(a)), |v| v.1),
        },
        Interior(a) => match go(a) {
            Inter(p, q) => two(Inter, &Interior(p), &Interior(q)),
            Product(v) => Product(v.iter().map(|s| go(&Interior(Box::new(s.clone())))).collect()),
            Interval { lo, hi, .. } => Interval { lo, hi, lo_open: true, hi_open: true },
            a @ Interior(_) => a,
            // 等式のある条件の点の集まりは、太さが無い
            a if thin(&a, params) => Empty,
            a => convex(&a, params).map_or_else(|| Interior(Box::new(a)), |v| v.0),
        },
        s => s.clone(),
    }
}

/// 座標の多項式の等式（恒等式でないもの）が「かつ」で入った条件か。そういう点の集まりは内部を持たない
fn thin(s: &SetE, params: &Params) -> bool {
    let SetE::Builder { point, cond } = s else { return false };
    let Some(names) = letters(point, params) else { return false };
    crate::logic::conjuncts(cond).iter().any(|f| {
        let Formula::Chain(c) = f else { return false };
        c.exprs.windows(2).zip(&c.rels).any(|(w, r)| {
            let d = Expr::Bin(BinOp::Sub, Box::new(w[0].clone()), Box::new(w[1].clone()));
            *r == Rel::Eq && crate::judge::polynomial_of(&d, &names).is_some_and(|p| p.as_constant().is_none())
        })
    })
}

/// どの実数でも値のある、単射の関数か
fn injective(f: &str, params: &Params) -> bool {
    let call = |v: &str| Expr::Apply { name: f.into(), primes: 0, args: vec![Expr::Var(v.into())] };
    let same = |a: Expr, b: Expr| Box::new(Formula::Chain(Chain { exprs: vec![a, b], rels: vec![Rel::Eq], pos: vec![0, 0] }));
    let names = ["x′".to_string(), "y′".to_string()];
    let value = Formula::In(call("x′"), SetE::Numbers('ℝ'));
    let once = Formula::Implies(same(call("x′"), call("y′")), same(Expr::Var("x′".into()), Expr::Var("y′".into())));
    crate::judge::tried(&all(&names[..1], value), params) == Some(true) && crate::judge::tried(&all(&names, once), params) == Some(true)
}

/// 位置の番号を消した文（同じ文を同じと見る）
fn plain(f: &Formula) -> Formula {
    match f {
        Formula::Chain(c) => Formula::Chain(Chain { exprs: c.exprs.clone(), rels: c.rels.clone(), pos: vec![0; c.exprs.len()] }),
        Formula::And(v) => Formula::And(v.iter().map(plain).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(plain).collect()),
        Formula::Not(a) => Formula::Not(Box::new(plain(a))),
        f => f.clone(),
    }
}

/// 座標の文字だけで書いた点の、文字（$(x,x)$ のように重なる・スライダーの文字なら None）
fn letters(point: &Expr, params: &Params) -> Option<Vec<String>> {
    let list = if let Expr::Tuple(v) = point { v.as_slice() } else { std::slice::from_ref(point) };
    let mut out: Vec<String> = Vec::new();
    for e in list {
        let Expr::Var(n) = e else { return None };
        if out.contains(n) || params.contains_key(n) {
            return None;
        }
        out.push(n.clone());
    }
    Some(out)
}

/// 区間に点があるか（$(1,1)$ の閉包は空集合）
fn apart(lo: &Expr, hi: &Expr, params: &Params) -> bool {
    let less = Formula::Chain(Chain { exprs: vec![lo.clone(), hi.clone()], rels: vec![Rel::Lt], pos: vec![0, 0] });
    lo.infinity_sign() == Some(-1) || hi.infinity_sign() == Some(1) || crate::judge::tried(&less, params) == Some(true)
}

/// 凸関数の不等式だけで書いた、内側に点のある集合の、（内部, 閉包）
fn convex(s: &SetE, params: &Params) -> Option<(SetE, SetE)> {
    let SetE::Builder { point, cond } = s else { return None };
    let vars = letters(point, params)?;
    let list = match &**cond {
        Formula::And(v) => v.clone(),
        f => vec![f.clone()],
    };
    let turn = |open: bool| -> Option<Formula> {
        let parts = list.iter().map(|f| {
            let Formula::Chain(c) = f else { return None };
            let rels = c.rels.iter().map(|r| match (r, open) {
                (Rel::Lt | Rel::Le, true) => Some(Rel::Lt),
                (Rel::Lt | Rel::Le, false) => Some(Rel::Le),
                (Rel::Gt | Rel::Ge, true) => Some(Rel::Gt),
                (Rel::Gt | Rel::Ge, false) => Some(Rel::Ge),
                _ => None,
            });
            let rels = rels.collect::<Option<Vec<_>>>()?;
            // 小さい側が凸、大きい側が凹
            let fine = c.rels.iter().zip(c.exprs.windows(2)).all(|(r, w)| {
                let (small, large) = if matches!(r, Rel::Lt | Rel::Le) { (&w[0], &w[1]) } else { (&w[1], &w[0]) };
                bends(small, &vars, true) && bends(large, &vars, false)
            });
            fine.then(|| Formula::Chain(Chain { exprs: c.exprs.clone(), rels, pos: c.pos.clone() }))
        });
        let mut parts = parts.collect::<Option<Vec<_>>>()?;
        Some(if parts.len() == 1 { parts.remove(0) } else { Formula::And(parts) })
    };
    let (open, closed) = (turn(true)?, turn(false)?);
    let some = vars.iter().rev().fold(open.clone(), |body, v| Formula::Quant { exists: true, var: v.clone(), range: None, body: Box::new(body) });
    if crate::judge::tried(&some, params) != Some(true) {
        return None;
    }
    let set = |f: Formula| SetE::Builder { point: point.clone(), cond: Box::new(f) };
    Some((set(open), set(closed)))
}

/// `vars` の凸関数（`up` でなければ凹関数）と、形から分かるか
pub(crate) fn bends(e: &Expr, vars: &[String], up: bool) -> bool {
    let fixed = |e: &Expr| !vars.iter().any(|v| e.uses_var(v));
    let straight = |e: &Expr| bends(e, vars, true) && bends(e, vars, false);
    if fixed(e) {
        return true;
    }
    match e {
        Expr::Var(_) => true,
        Expr::Neg(a) => bends(a, vars, !up),
        Expr::Bin(BinOp::Add, a, b) => bends(a, vars, up) && bends(b, vars, up),
        Expr::Bin(BinOp::Sub, a, b) => bends(a, vars, up) && bends(b, vars, !up),
        Expr::Bin(BinOp::Mul, k, a) | Expr::Bin(BinOp::Mul | BinOp::Div, a, k) if matches!(**k, Expr::Num(v) if v > 0.0) => bends(a, vars, up),
        Expr::Bin(BinOp::Pow, a, k) => up && matches!(**k, Expr::Num(v) if v > 0.0 && v % 2.0 == 0.0) && straight(a),
        Expr::Call(Func::Abs, a) if a.len() == 1 => up && straight(&a[0]),
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// 文
// ---------------------------------------------------------------------------

fn all(names: &[String], body: Formula) -> Formula {
    names.iter().rev().fold(body, |body, n| Formula::Quant { exists: false, var: n.clone(), range: None, body: Box::new(body) })
}

/// 点を式で書いた集合の、（点の式, 動く文字, 条件）
fn written(s: &SetE, params: &Params) -> Option<(Expr, Vec<String>, Formula)> {
    let SetE::Builder { point, cond } = s else { return None };
    // 等間隔の点 $\{k\mid\frac{k-a}m\in\mathbb Z\}$（$m\mathbb Z+a$ の読み）は $mj+a$
    if let (Expr::Var(k), Formula::In(Expr::Bin(BinOp::Div, top, m), z @ SetE::Numbers('ℤ' | 'ℕ'))) = (point, &**cond) {
        if let Expr::Bin(BinOp::Sub, v, a) = &**top {
            let nonzero = matches!(**m, Expr::Num(v) if v != 0.0);
            if matches!(&**v, Expr::Var(n) if n == k) && !a.uses_var(k) && nonzero {
                let j = Expr::Var(k.clone());
                let at = Expr::Bin(BinOp::Add, Box::new(Expr::Bin(BinOp::Mul, m.clone(), Box::new(j.clone()))), a.clone());
                return Some((at, vec![k.clone()], Formula::In(j, z.clone())));
            }
        }
    }
    let single = |e: &Expr| matches!(e, Expr::Var(_));
    let bare = if let Expr::Tuple(v) = point { v.iter().all(single) } else { single(point) };
    let mut names = Vec::new();
    point.collect_vars(&mut names);
    names.retain(|n| !params.contains_key(n));
    (!bare && !names.is_empty()).then(|| (point.clone(), names, (**cond).clone()))
}

/// 同じ式で書いた点の集合 $\{2^k\mid\dots\}$ どうしは、文字の条件だけを比べる（含まれると言えるときだけ）
fn same_points(x: &SetE, y: &SetE, params: &Params) -> Option<bool> {
    let ((p, a, c), (q, b, d)) = (written(x, params)?, written(y, params)?);
    let ([m], [n]) = (a.as_slice(), b.as_slice()) else { return None };
    let turned = |v: &str| (v == n).then(|| Expr::Var(m.clone()));
    let q = q.substitute(&turned);
    let same = Formula::Chain(Chain { exprs: vec![p.clone(), q.clone()], rels: vec![Rel::Eq], pos: vec![0, 0] });
    if p != q && crate::judge::tried(&all(&a, Formula::Implies(Box::new(c.clone()), Box::new(same))), params) != Some(true) {
        return None;
    }
    let d = crate::logic::substitute(&d, &turned);
    // 右の条件は 1 つずつ: 左に同じ条件があるか、大小の条件だけから従うか
    let list = |f: Formula| if let Formula::And(v) = f { v } else { vec![f] };
    let (c, d) = (list(plain(&c)), list(plain(&d)));
    let sizes: Vec<Formula> = c.iter().filter(|f| matches!(f, Formula::Chain(_))).cloned().collect();
    let given = |f: &Formula| if sizes.is_empty() { f.clone() } else { Formula::Implies(Box::new(Formula::And(sizes.clone())), Box::new(f.clone())) };
    d.iter().all(|f| c.contains(f) || matches!(f, Formula::Chain(_)) && crate::judge::tried(&all(&a, given(f)), params) == Some(true)).then_some(true)
}

/// 条件に $n\in\mathbb Z$・$n\in\mathbb N$ のある文字の、その範囲（和集合なら、どちらにもあるときの整数の全体）
fn whole(n: &str, cond: &Formula, params: &Params) -> Option<SetE> {
    match cond {
        Formula::In(Expr::Var(v), s) if v == n => match normal(s, params, 0) {
            s @ SetE::Numbers('ℤ' | 'ℕ') => Some(s),
            SetE::Builder { point: Expr::Var(w), cond } => whole(&w, &cond, params),
            _ => None,
        },
        Formula::And(v) => v.iter().find_map(|f| whole(n, f, params)),
        Formula::Or(v) => v.iter().all(|f| whole(n, f, params).is_some()).then_some(SetE::Numbers('ℤ')),
        _ => None,
    }
}

/// $\forall$ 文字 (cond ⇒ then) を決める。整数の条件のある文字は、整数を動く文に（$\{n\in\mathbb Z\mid i^n=1\}\subseteq4\mathbb Z$）
fn follows(names: &[String], cond: Formula, then: Formula, params: &Params) -> Option<bool> {
    let ranges: Vec<Option<SetE>> = names.iter().map(|n| whole(n, &cond, params)).collect();
    let body = Formula::Implies(Box::new(cond), Box::new(then));
    if ranges.iter().any(Option::is_some) {
        let over = names.iter().zip(&ranges).rev().fold(body.clone(), |body, (n, r)| Formula::Quant { exists: false, var: n.clone(), range: r.clone().map(Box::new), body: Box::new(body) });
        if let Some(t) = crate::judge::tried(&over, params) {
            return Some(t);
        }
    }
    crate::judge::tried(&all(names, body), params)
}

fn by_statement(x: &SetE, y: &SetE, params: &Params) -> Option<bool> {
    // 式で書いた点の集合 {(cos t, sin t) ∣ t ∈ [0, 2π]} は、文字を動かす
    if let Some((point, names, cond)) = written(x, params) {
        return follows(&names, cond, member(&point, y, 0)?, params);
    }
    let dim = crate::logic::arity(x, &crate::expand::set_def).ok().filter(|d| (1..=8).contains(d))?;
    let names: Vec<String> = ["x′", "y′", "z′", "w′", "s′", "u′", "v′", "p′"][..dim].iter().map(|n| n.to_string()).collect();
    let point = if dim == 1 { Expr::Var(names[0].clone()) } else { Expr::Tuple(names.iter().map(|n| Expr::Var(n.clone())).collect()) };
    follows(&names, member(&point, x, 0)?, member(&point, y, 0)?, params)
}

/// $p\in s$ の文（像・逆像は定義で開く。閉包などが残れば None）
fn member(p: &Expr, s: &SetE, depth: usize) -> Option<Formula> {
    use SetE::*;
    if depth > DEEP {
        return None;
    }
    let go = |p: &Expr, s: &SetE| member(p, s, depth + 1);
    let call = |f: &str, p: &Expr| Expr::Apply { name: f.into(), primes: 0, args: if let Expr::Tuple(v) = p { v.clone() } else { vec![p.clone()] } };
    Some(match s {
        Union(a, b) => Formula::Or(vec![go(p, a)?, go(p, b)?]),
        Inter(a, b) => Formula::And(vec![go(p, a)?, go(p, b)?]),
        Diff(a, b) => Formula::And(vec![go(p, a)?, Formula::Not(Box::new(go(p, b)?))]),
        Complement(a) => Formula::Not(Box::new(go(p, a)?)),
        Preimage(f, b) => go(&call(f, p), b)?,
        Image(f, a) => {
            let t = format!("t′{depth}");
            let me = Expr::Var(t.clone());
            let same = Formula::Chain(Chain { exprs: vec![call(f, &me), p.clone()], rels: vec![Rel::Eq], pos: vec![0, 0] });
            Formula::Quant { exists: true, var: t, range: None, body: Box::new(Formula::And(vec![go(&me, a)?, same])) }
        }
        Boundary(_) | Closure(_) | Interior(_) | Exterior(_) => return None,
        s => Formula::In(p.clone(), s.clone()),
    })
}
