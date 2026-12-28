//! 点・ベクトルを 1 文字で書く条件 $\{p+(2,0)\mid p\in A\}$・$\{x\in\mathbb R^3\mid\|x\|=1\}$・$\exists s\in S,\ \|x-s\|<1$（文書 30 の NX2）。
//!
//! 束縛した文字の所属先が 2 成分以上の点の集合なら、文字を成分の組 (p₁, p₂) に開く。開いた後は組で書いた行と同じなので、
//! 足し引き・ノルム・内積・行列との積・関数 F(p)・所属・⋃ の番号は、今までの道がそのまま読む。
//!
//! 成分の数は、書いてあることだけから決める:
//! - $p\in S$ の S の成分の数（$\mathbb R^2$・名前の集合・有限集合・直積の成分 $(p,q)\in A\times A$）
//! - 要素が文字 1 つの集合で、$\|p\|$ と書いてあるだけなら、表示の次元
//!
//! 行の集合・定義した集合とも [`super::terms`] と同じ所（使う所）で開く。

use crate::parser::{Expr, Formula, SetE};

/// 点の文字を開いた集合
pub(crate) fn open(s: SetE) -> SetE {
    match s {
        SetE::Builder { point, cond } => builder(point, *cond),
        SetE::Union(a, b) => SetE::Union(boxed(a), boxed(b)),
        SetE::Inter(a, b) => SetE::Inter(boxed(a), boxed(b)),
        SetE::Diff(a, b) => SetE::Diff(boxed(a), boxed(b)),
        SetE::SymDiff(a, b) => SetE::SymDiff(boxed(a), boxed(b)),
        SetE::Compose(a, b) => SetE::Compose(boxed(a), boxed(b)),
        SetE::Product(v) => SetE::Product(v.into_iter().map(open).collect()),
        SetE::Complement(a) => SetE::Complement(boxed(a)),
        SetE::Closure(a) => SetE::Closure(boxed(a)),
        SetE::Interior(a) => SetE::Interior(boxed(a)),
        SetE::Boundary(a) => SetE::Boundary(boxed(a)),
        SetE::Exterior(a) => SetE::Exterior(boxed(a)),
        SetE::Inverse(a) => SetE::Inverse(boxed(a)),
        SetE::Image(f, a) => SetE::Image(f, boxed(a)),
        SetE::Preimage(f, a) => SetE::Preimage(f, boxed(a)),
        SetE::Order(op, a, r) => SetE::Order(op, boxed(a), r),
        s => s,
    }
}

/// 条件の中のベクトルの等式 $Ax=0$・$Av=2v$ を、成分ごとの等式に（$0$ は零ベクトルとも読む）
fn by_component(f: Formula) -> Formula {
    let all = |v: Vec<Formula>| v.into_iter().map(by_component).collect::<Vec<_>>();
    match f {
        Formula::And(v) => Formula::And(all(v)),
        Formula::Or(v) => Formula::Or(all(v)),
        Formula::Not(a) => Formula::Not(Box::new(by_component(*a))),
        Formula::Chain(c) => {
            let ([l, r], [crate::parser::Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return Formula::Chain(c) };
            // 組どうしの等式は、今までの道が成分に分ける
            if matches!((l, r), (Expr::Tuple(_), Expr::Tuple(_))) {
                return Formula::Chain(c);
            }
            let zeros = |e: &Expr, n: usize| matches!(e, Expr::Num(v) if *v == 0.0).then(|| vec![Expr::Num(0.0); n]);
            let sides = match (crate::logic::components_of(l), crate::logic::components_of(r)) {
                (Some(a), Some(b)) => Some((a, b)),
                (Some(a), None) => zeros(r, a.len()).map(|b| (a, b)),
                (None, Some(b)) => zeros(l, b.len()).map(|a| (a, b)),
                (None, None) => None,
            };
            match sides.filter(|(a, b)| a.len() == b.len() && a.len() >= 2) {
                Some((a, b)) => Formula::And(a.into_iter().zip(b).map(|(a, b)| Formula::Chain(crate::parser::Chain { exprs: vec![a, b], ..c.clone() })).collect()),
                None => Formula::Chain(c),
            }
        }
        f => f,
    }
}

/// 点の文字を開き、要素の式も成分の組 $(a_1+b_1,\ a_2+b_2)$ に計算した集合（集合どうしを比べる行。組で書いた集合と同じ道で比べる）
pub(crate) fn in_components(s: SetE) -> SetE {
    let go = |a: Box<SetE>| Box::new(in_components(*a));
    match open(s) {
        SetE::Builder { point, cond } => {
            let point = match &point {
                Expr::Tuple(_) => point,
                _ => crate::logic::components_of(&point).filter(|v| v.len() >= 2).map_or(point, Expr::Tuple),
            };
            SetE::Builder { point, cond: Box::new(by_component(*cond)) }
        }
        SetE::Union(a, b) => SetE::Union(go(a), go(b)),
        SetE::Inter(a, b) => SetE::Inter(go(a), go(b)),
        SetE::Diff(a, b) => SetE::Diff(go(a), go(b)),
        SetE::SymDiff(a, b) => SetE::SymDiff(go(a), go(b)),
        SetE::Complement(a) => SetE::Complement(go(a)),
        s => s,
    }
}

fn boxed(s: Box<SetE>) -> Box<SetE> {
    Box::new(open(*s))
}

/// 点の文字を開いた論理式（行の集合）
pub(crate) fn open_formula(f: Formula) -> Formula {
    let go = |a: Box<Formula>| Box::new(open_formula(*a));
    match f {
        Formula::Set(s) => Formula::Set(open(s)),
        Formula::In(p, s) => Formula::In(p, open(s)),
        Formula::Not(a) => Formula::Not(go(a)),
        Formula::And(v) => Formula::And(v.into_iter().map(open_formula).collect()),
        Formula::Or(v) => Formula::Or(v.into_iter().map(open_formula).collect()),
        Formula::Xor(a, b) => Formula::Xor(go(a), go(b)),
        Formula::Iff(a, b) => Formula::Iff(go(a), go(b)),
        Formula::Implies(a, b) => Formula::Implies(go(a), go(b)),
        Formula::Nand(a, b) => Formula::Nand(go(a), go(b)),
        Formula::Nor(a, b) => Formula::Nor(go(a), go(b)),
        Formula::Big { or, vars, cond, body } => big(or, vars, *cond, *body),
        Formula::Quant { exists, var, range, body } => {
            let f = quantified(exists, var, range, *body);
            crate::logic::corners::opened(&f).unwrap_or(f)
        }
        f => f,
    }
}

/// 集合の点の成分の数（2 以上で、描く・調べる道のある数まで）
fn size(s: &SetE) -> Option<usize> {
    size_within(s, 64)
}

fn size_within(s: &SetE, most: usize) -> Option<usize> {
    crate::logic::arity(s, &crate::expand::set_def).ok().filter(|n| (2..=most).contains(n))
}

/// 中の Σ・Π を 1 項ずつに書き直すときの、項の数の合計（入れ子は積）
const SPELLED: usize = 1 << 14;

/// 番号が点の Σ_{p ∈ A} の中身の、成分の番号を動かす Σ・Π（$\sum_{i=1}^{n}x_i$・$\prod_i(1+x_i)$）を、1 項ずつの和・積に開く。
/// 番号が文字のままでは、どの成分か決まらず、「x が定義されていません」になる
fn spelled(e: &Expr, new: &[(String, Vec<Expr>)], left: &std::cell::Cell<usize>) -> Expr {
    e.rewrite(&|e| {
        let Expr::Binder { op, var, args, body } = e else { return None };
        let (sum, [Expr::Num(a), Expr::Num(b)]) = (op == "sum", args.as_slice()) else { return None };
        if !sum && op != "prod" || a.fract() != 0.0 || b.fract() != 0.0 || b < a || new.iter().any(|(n, _)| n == var) {
            return None;
        }
        let used = std::cell::Cell::new(false);
        body.rewrite(&|e| {
            used.set(used.get() || matches!(e, Expr::Index { name, index } if !matches!(**index, Expr::Num(_)) && new.iter().any(|(n, _)| n == name)));
            None
        });
        let count = b - a + 1.0;
        if !used.get() || count > left.get() as f64 {
            return None;
        }
        left.set(left.get() / count as usize);
        let index = |e: &Expr, k: f64| {
            let put = e.substitute(&|v| (v == var).then(|| Expr::Num(k)));
            // 番号 i は、虚数単位として読まれている
            if var == "i" { put.rewrite(&|e| matches!(e, Expr::Const(crate::parser::Constant::I)).then(|| Expr::Num(k))) } else { put }
        };
        // 番号が 1+1 のような式なら、数に
        let settle = |e: Expr| {
            e.rewrite(&|e| match e {
                Expr::Index { name, index } if new.iter().any(|(n, _)| n == name) => Some(Expr::Index { name: name.clone(), index: Box::new(Expr::Num(super::setmath::number(index)?.v)) }),
                _ => None,
            })
        };
        let terms = (0..count as usize).map(|k| spelled(&settle(index(body, a + k as f64)), new, left)).collect();
        left.set(left.get() * count as usize);
        Some(crate::expand::balanced(terms, if sum { crate::parser::BinOp::Add } else { crate::parser::BinOp::Mul }))
    })
}

fn letter(e: &Expr) -> Option<&String> {
    if let Expr::Var(n) = e { Some(n) } else { None }
}

/// 条件（「かつ」の並び）の所属 $p\in S$・$(p,q)\in A\times B$ が決める、文字の成分の数
fn sizes(cond: &Formula, out: &mut Vec<(String, usize)>) {
    sizes_within(cond, 64, out);
}

/// [`sizes`] の、成分の数が `most` までの版
fn sizes_within(cond: &Formula, most: usize, out: &mut Vec<(String, usize)>) {
    let size = |s: &SetE| size_within(s, most);
    let mut put = |n: &String, k: usize| {
        if !out.iter().any(|(m, _)| m == n) {
            out.push((n.clone(), k));
        }
    };
    match cond {
        Formula::And(v) => v.iter().for_each(|g| sizes_within(g, most, out)),
        Formula::In(Expr::Var(n), s) => {
            if let Some(k) = size(s) {
                put(n, k);
            }
        }
        Formula::In(Expr::Tuple(items), SetE::Product(parts)) if items.len() == parts.len() => {
            for (e, s) in items.iter().zip(parts) {
                if let (Some(n), Some(k)) = (letter(e), size(s)) {
                    put(n, k);
                }
            }
        }
        _ => {}
    }
}

/// 式 `e` の中に、条件 `cond` の所属で点と決まる文字があるか
pub(crate) fn uses_point(e: &Expr, cond: &Formula) -> bool {
    let mut found = Vec::new();
    sizes(cond, &mut found);
    found.iter().any(|(n, _)| e.uses_var(n))
}

/// 式の文字 `name` を、点の成分の組に替える
pub(crate) fn put_point(e: &Expr, name: &str, items: Vec<Expr>) -> Expr {
    put_expr(e, &[(name.to_string(), items)])
}

/// 条件の文字 `name` を、点の成分の組に替える
pub(crate) fn put_formula(f: &Formula, name: &str, items: Vec<Expr>) -> Formula {
    put(f, &[(name.to_string(), items)])
}

/// 文字の成分の名前。利用者の書けない名前なので、ほかの名前とぶつからない
fn parts(name: &str, k: usize) -> Vec<Expr> {
    (1..=k).map(|j| Expr::Var(format!("{name}.{j}"))).collect()
}

/// 成分を書いた式 $x_1$・$p_x$（文字 x・p を開くとき）
fn component(e: &Expr, new: &[(String, Vec<Expr>)]) -> Option<Expr> {
    let of = |name: &str, by: &str| {
        let (_, v) = new.iter().find(|(m, _)| m == name)?;
        let k = by.parse::<usize>().ok().or_else(|| ["x", "y", "z"].iter().position(|c| *c == by).map(|k| k + 1))?;
        v.get(k.checked_sub(1)?).cloned()
    };
    match e {
        Expr::Var(n) if !crate::expand::is_defined(n) => new.iter().find_map(|(m, _)| of(m, n.strip_prefix(m.as_str())?.trim_start_matches('_'))),
        Expr::Index { name, index } => match &**index {
            Expr::Num(k) => of(name, &format!("{k}")),
            Expr::Var(c) => of(name, c),
            _ => None,
        },
        _ => None,
    }
}

/// 成分の番号を動かす和・積 $\sum_{i=1}^nx_i$ を、項に開いた式。範囲が数に決まるときだけ
pub(crate) fn unrolled(e: &Expr, new: &[(String, Vec<Expr>)]) -> Expr {
    e.rewrite(&|e| {
        let Expr::Binder { op, var, args, body } = e else { return None };
        let ("sum" | "prod", [lo, hi]) = (op.as_str(), args.as_slice()) else { return None };
        let own = std::cell::Cell::new(false);
        body.rewrite(&|e| {
            if matches!(e, Expr::Index { name, index } if index.uses_var(var) && new.iter().any(|(m, _)| m == name)) {
                own.set(true);
            }
            None
        });
        if !own.get() {
            return None;
        }
        let end = |e: &Expr| super::setmath::number(e).map(|n| n.v).filter(|v| v.fract() == 0.0 && v.abs() < 1e6).map(|v| v as i64);
        let (lo, hi) = (end(lo)?, end(hi)?);
        let term = |k: i64| {
            let at = body.substitute(&|v| (v == var).then_some(Expr::Num(k as f64)));
            unrolled(&at.rewrite(&|e| folded(e)), new)
        };
        let join = if op == "sum" { crate::diff::add } else { crate::diff::mul };
        Some((lo..=hi).map(term).reduce(join).unwrap_or(Expr::Num(if op == "sum" { 0.0 } else { 1.0 })))
    })
}

/// 番号の式を数にした $x_{i+1}$ → $x_3$
fn folded(e: &Expr) -> Option<Expr> {
    let Expr::Index { name, index } = e else { return None };
    let k = super::setmath::number(index).filter(|n| n.v.fract() == 0.0)?;
    Some(Expr::Index { name: name.clone(), index: Box::new(Expr::Num(k.v)) })
}

/// 文字を組に替えた式。組の中に文字だけが並んでいれば、成分を並べる（(p, q) は 4 つ組）
fn put_expr(e: &Expr, new: &[(String, Vec<Expr>)]) -> Expr {
    let e = &unrolled(e, new);
    let of = |e: &Expr| letter(e).and_then(|n| new.iter().find(|(m, _)| m == n)).map(|(_, v)| v);
    let flat = e.rewrite(&|e| match e {
        Expr::Tuple(items) if items.iter().any(|a| of(a).is_some()) => Some(Expr::Tuple(
            items.iter().flat_map(|a| of(a).cloned().unwrap_or_else(|| vec![put_expr(a, new)])).collect(),
        )),
        e => component(e, new),
    });
    flat.substitute(&|n| new.iter().find(|(m, _)| m == n).map(|(_, v)| Expr::Tuple(v.clone())))
}

fn put(f: &Formula, new: &[(String, Vec<Expr>)]) -> Formula {
    // 先に、成分 x₁ と、組の中の文字を替える。替えた後の座標の名前 x が、同じ名前の文字 x と混ざらないように、仮の名前を通す
    let held: Vec<(String, Vec<Expr>)> = new.iter().map(|(n, v)| (n.clone(), (0..v.len()).map(|k| Expr::Var(format!("{n}..{k}"))).collect())).collect();
    let flat = f.rewrite_exprs(&|e| match e {
        Expr::Tuple(items) if items.iter().any(|a| letter(a).is_some_and(|n| new.iter().any(|(m, _)| m == n))) => Some(put_expr(e, &held)),
        // 条件の中の $x\cdot y=\sum_{i=1}^nx_iy_i$
        Expr::Binder { op, .. } if op == "sum" || op == "prod" => {
            let open = unrolled(e, new);
            (open != *e).then(|| put_expr(&open, &held))
        }
        e => component(e, &held),
    });
    let back = |n: &str| {
        let (name, k) = n.split_once("..")?;
        new.iter().find(|(m, _)| m == name)?.1.get(k.parse::<usize>().ok()?).cloned()
    };
    crate::logic::substitute(&flat, &|n: &str| back(n).or_else(|| new.iter().find(|(m, _)| m == n).map(|(_, v)| Expr::Tuple(v.clone()))))
}

fn builder(point: Expr, cond: Formula) -> SetE {
    let cond = open_formula(cond);
    let mut names = Vec::new();
    point.collect_vars(&mut names);
    let mut found = Vec::new();
    sizes(&cond, &mut found);
    // 外の名前（⋃ の番号・∃ の文字）の所属は、外側で開く
    // 組 (x, y, z) の中の座標は数（x, y ∈ D の x は、平面の点ではない）
    let tuple = matches!(point, Expr::Tuple(_));
    found.retain(|(n, _)| (names.contains(n) || !outside(n)) && !(tuple && names.contains(n) && crate::equation::coord_index(n).is_some()));
    if let (true, Expr::Var(n)) = (found.is_empty(), &point) {
        if normed(&cond, n) {
            found.push((n.clone(), if crate::equation::flat_view() { 2 } else { 3 }));
        }
    }
    if found.is_empty() {
        return SetE::Builder { point, cond: Box::new(cond) };
    }
    // 要素が文字 1 つの集合は、座標の組の集合 {(x, y) ∣ …} に（同じ図になる）
    let mut used = Vec::new();
    cond.collect_vars(&mut used);
    let whole = letter(&point).cloned();
    let new: Vec<(String, Vec<Expr>)> = found
        .into_iter()
        .map(|(n, k)| {
            let standard = crate::logic::standard_point(k).ok().map(|p| crate::logic::components(&p));
            let free = |v: &[Expr]| v.iter().filter_map(letter).all(|c| *c == n || !used.contains(c) && !crate::expand::is_defined(c));
            let v = standard.filter(|v| whole.as_ref() == Some(&n) && free(v)).unwrap_or_else(|| parts(&n, k));
            (n, v)
        })
        .collect();
    // 点の文字を開くと、中の ∀y (x·y ≤ 1) が y の 1 次式と分かる
    SetE::Builder { point: put_expr(&point, &new), cond: Box::new(crate::logic::corners::everywhere(by_component(put(&cond, &new)))) }
}

/// 外で決まっている名前（スライダー・定義）か
fn outside(n: &str) -> bool {
    crate::expand::sliders().contains_key(n) || crate::expand::is_defined(n)
}

/// 所属先を書いていない文字 p の条件が、$\|p\|$・$\|p\|_1$ と、点として使っているか
fn normed(cond: &Formula, name: &str) -> bool {
    if crate::equation::coord_index(name).is_some() || crate::equation::is_param_var(name) || outside(name) {
        return false;
    }
    let mut alone = false;
    let mut other = false;
    let seen = std::cell::RefCell::new((&mut alone, &mut other));
    cond.rewrite_exprs(&|e| {
        match e {
            Expr::Op { op, args } if (op == "norm" || op == "lpnorm") && args.first().is_some_and(|a| letter(a).is_some_and(|n| n == name)) => {
                *seen.borrow_mut().0 = true;
                return Some(e.clone());
            }
            Expr::Var(n) if n == name => *seen.borrow_mut().1 = true,
            _ => {}
        }
        None
    });
    alone && !other
}

/// ⋃_{s ∈ S} … の番号 s
fn big(or: bool, vars: Expr, cond: Formula, body: Formula) -> Formula {
    let (cond, body) = (open_formula(cond), open_formula(body));
    let mut found = Vec::new();
    sizes(&cond, &mut found);
    let mut names = Vec::new();
    vars.collect_vars(&mut names);
    found.retain(|(n, _)| names.contains(n));
    if found.is_empty() {
        return Formula::Big { or, vars, cond: Box::new(cond), body: Box::new(body) };
    }
    let new: Vec<(String, Vec<Expr>)> = found.into_iter().map(|(n, k)| { let v = parts(&n, k); (n, v) }).collect();
    Formula::Big { or, vars: put_expr(&vars, &new), cond: Box::new(put(&cond, &new)), body: Box::new(put(&body, &new)) }
}

/// ∃s ∈ S, φ・∀s ∈ S, φ。組で書いたとき（`@exists((a, b)∈S)`）と同じ入れ子にする
fn quantified(exists: bool, var: String, range: Option<Box<SetE>>, body: Formula) -> Formula {
    let body = open_formula(body);
    let range = range.map(boxed);
    let Some(k) = range.as_deref().and_then(size) else { return Formula::Quant { exists, var, range, body: Box::new(body) } };
    let v = parts(&var, k);
    let new = [(var, v.clone())];
    let body = put(&body, &new);
    let (ranges, body) = match range.map(|s| *s) {
        Some(SetE::Product(s)) if s.len() == k => (s.into_iter().map(|s| Some(Box::new(s))).collect::<Vec<_>>(), body),
        Some(s) => {
            let inside = Formula::In(Expr::Tuple(v.clone()), s);
            (vec![None; k], if exists { Formula::And(vec![inside, body]) } else { Formula::Implies(Box::new(inside), Box::new(body)) })
        }
        None => (vec![None; k], body),
    };
    let names: Vec<String> = v.iter().filter_map(letter).cloned().collect();
    names.into_iter().zip(ranges).rev().fold(body, |body, (var, range)| Formula::Quant { exists, var, range, body: Box::new(body) })
}

/// Σ_{p ∈ A} の番号 p が点なら、成分の組に開いた引数 [番号, 条件, 中身]
pub(crate) fn sum_arguments(args: &[Expr]) -> Option<Vec<Expr>> {
    opened_arguments(args, false)
}

/// [`sum_arguments`] と同じ。中身の、成分の番号を動かす Σ・Π も、1 項ずつに開く
pub(crate) fn spelled_arguments(args: &[Expr]) -> Option<Vec<Expr>> {
    opened_arguments(args, true)
}

fn opened_arguments(args: &[Expr], spell: bool) -> Option<Vec<Expr>> {
    let [vars, Expr::Cond(cond), body] = args else { return None };
    let mut found = Vec::new();
    // 描かずに足すだけなので、直積の冪に書ける大きさ（{0,1}^4096）まで
    sizes_within(cond, 4096, &mut found);
    found.retain(|(n, _)| vars.uses_var(n));
    if found.is_empty() {
        return None;
    }
    let new: Vec<(String, Vec<Expr>)> = found.into_iter().map(|(n, k)| (n.clone(), parts(&n, k))).collect();
    let body = if spell { spelled(body, &new, &std::cell::Cell::new(SPELLED)) } else { body.clone() };
    Some(vec![put_expr(vars, &new), Expr::Cond(Box::new(put(cond, &new))), put_expr(&body, &new)])
}
