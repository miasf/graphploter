//! 実数を動く Σ・Π の番号: 像の 1 点に来る元の上の和 $\sum_{x\in g^{-1}(\{4\})}\frac1{\lvert g'(x)\rvert}$・$\sum_{x\in[-1,3],\,x^2=y}1$・
//! 像の点の上の和 $\sum_{y\in g(X)}n(y)$。
//!
//! 番号の集合が、等式で有限個に決まる実数の集合なら、要素を全部求めて 1 つずつ入れる（整数だけを調べると、$x^2=\frac14$ の
//! $\pm\frac12$ が落ちて、和が黙って 0 になる）。等式に外の文字 $y$ が入るときは、$y$ の式で解けた枝ごとに、その枝の解が本物になる
//! 条件を付けた和にする。同じ点になる枝は 1 回だけ数える。
//!
//! 整数の番号（$n\in\mathbb Z$・$1\le n\le10$・整数の有限集合・等式の無い $n\in[1,10]$）は、今までの道のまま

use crate::eval::Params;
use crate::expand::set_def;
use crate::functions::Func;
use crate::logic::{Lit, Op};
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};
use crate::solve::RootCond;

/// 外の文字のために式にできない誤りの、決まり文句
pub(crate) const OUTSIDE: &str = "外の文字に数を入れると";
/// 名前の付いた集合をたどる深さ
const DEPTH: usize = 16;

/// 集合の書き方から分かること
#[derive(Default)]
struct Look {
    /// 整数・有理数の全体か、整数の関数の条件が入る
    whole: bool,
    /// 区間・実数の全体が入る
    line: bool,
    /// 整数でない数を並べてある
    fractions: bool,
    /// 等式の条件がある
    pinned: bool,
    /// 像・逆像・合成・式の要素（今までの道は番号の集合として読めない）
    made: bool,
}

fn integral_function(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        if matches!(x, Expr::Call(Func::Mod | Func::Gcd | Func::Lcm | Func::IsPrime | Func::Floor | Func::Ceil | Func::Round, _)) {
            found.set(true);
        }
        None
    });
    found.get()
}

/// 番号そのものでなく、番号の式の値の条件 $f(t)\in\{1,4\}$ か（$\mathbb Z[i]$ の $(x-y)/2\in\mathbb Z$ のような整数の条件は違う）
fn of_value(p: &Expr, s: &SetE) -> bool {
    crate::bound::distinct_names(p).is_none() && !matches!(s, SetE::Numbers(_))
}

impl Look {
    fn formula(&mut self, f: &Formula, depth: usize) {
        match f {
            Formula::And(v) | Formula::Or(v) => v.iter().for_each(|g| self.formula(g, depth)),
            Formula::Not(a) => self.formula(a, depth),
            // f(t) ∈ {1, 4}・f(t) ∈ [1, 4]: 等式を並べたものと同じ（右の集合は、番号の動く所ではない）
            Formula::In(p, s) if of_value(p, s) => {
                self.pinned = true;
                self.whole |= integral_function(p);
            }
            Formula::In(_, s) => self.set(s, depth),
            Formula::Chain(c) => {
                self.pinned |= c.rels.contains(&Rel::Eq);
                self.whole |= c.exprs.iter().any(integral_function);
            }
            Formula::Ne(a, b) => self.whole |= integral_function(a) || integral_function(b),
            _ => {}
        }
    }

    fn set(&mut self, s: &SetE, depth: usize) {
        if depth > DEPTH {
            return;
        }
        match s {
            SetE::Builder { point, cond } => {
                self.made |= !crate::bound::distinct_names(point).is_some();
                self.formula(cond, depth + 1);
                // 範囲を書いていない {x ∣ g(x) = 3} の x は実数
                let mut names = Vec::new();
                point.collect_vars(&mut names);
                let mut parts = Vec::new();
                crate::relation::conjuncts(cond, &mut parts);
                self.line |= names.iter().any(|n| !crate::expand::is_slider(n) && !parts.iter().any(|f| matches!(f, Formula::In(p, s) if p.uses_var(n) && !of_value(p, s))));
            }
            SetE::Named(n) => {
                if let Some(s) = set_def(n) {
                    self.set(&s, depth + 1);
                }
            }
            SetE::Finite(items) => {
                let whole = |e: &Expr| matches!(crate::views::setmath::number(e), Some(n) if n.v.fract() == 0.0);
                self.fractions |= items.iter().any(|e| if let Expr::Tuple(v) = e { !v.iter().all(whole) } else { !whole(e) });
            }
            SetE::Interval { .. } => self.line = true,
            SetE::Numbers('ℝ') => self.line = true,
            SetE::Numbers(_) => self.whole = true,
            SetE::Product(v) => v.iter().for_each(|s| self.set(s, depth + 1)),
            SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => {
                self.set(a, depth + 1);
                self.set(b, depth + 1);
            }
            SetE::Image(_, a) | SetE::Preimage(_, a) => {
                self.made = true;
                self.set(a, depth + 1);
            }
            SetE::Compose(..) | SetE::Inverse(_) | SetE::Class(..) => self.made = true,
            _ => {}
        }
    }
}

/// 番号が ℝ の全部か、不等式だけで切った $x\in\mathbb R,\ x^2\le4$ か（整数だけを数えると、黙って違う値になる）
fn whole_line(parts: &[Formula]) -> Option<String> {
    let mut found = None;
    for f in parts {
        match f {
            Formula::In(Expr::Var(v), SetE::Numbers('ℝ')) if found.is_none() => found = Some(v.clone()),
            Formula::Chain(c) if !c.rels.contains(&Rel::Eq) && !c.exprs.iter().any(integral_function) => {}
            Formula::Ne(..) => {}
            _ => return None,
        }
    }
    found.filter(|_| parts.len() > 1)
}

/// `args` は [番号, 条件, 中身]。実数の番号でなければ None
pub(crate) fn rewritten(sum: bool, args: &[Expr], params: &Params) -> Option<Result<Expr, String>> {
    let [vars, Expr::Cond(cond), body] = args else { return None };
    let names: Vec<String> = crate::bound::distinct_names(vars)?.into_iter().map(String::from).collect();
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    // どの番号も、集合の要素と書いてある（p ∈ F⁻¹(…)・x ∈ ℝ, y ∈ ℝ・(x, y) ∈ ℝ²）
    let held = |n: &String| parts.iter().any(|f| matches!(f, Formula::In(p, _) if matches!(p, Expr::Var(v) if v == n) || matches!(p, Expr::Tuple(v) if v.iter().any(|e| matches!(e, Expr::Var(m) if m == n)))));
    if !names.iter().all(held) {
        return None;
    }
    if let Some(v) = whole_line(&parts) {
        return Some(Err(format!("{v} ∈ ℝ の範囲には数が無限個あるので、{} の値を決められません（整数だけなら {v} ∈ ℤ と書いてください）", if sum { "Σ" } else { "Π" })));
    }
    let mut look = Look::default();
    parts.iter().for_each(|f| look.formula(f, 0));
    if look.whole || !(look.made || look.pinned && (look.line || look.fractions)) {
        return None;
    }
    let mut free = Vec::new();
    cond.collect_vars(&mut free);
    free.retain(|n| !names.contains(n) && !params.contains_key(n) && !crate::expand::is_defined(n));
    // 定義の引数は、数を入れてから決まる
    if free.iter().any(|n| crate::expand::is_argument(n)) {
        return None;
    }
    if !free.is_empty() {
        if let Some(e) = listed_cases(sum, vars, &names, cond, body, params) {
            return Some(Ok(e));
        }
        return branches(sum, &names, &parts, body, params);
    }
    let set = match parts.as_slice() {
        [Formula::In(p, s)] if p == vars => s.clone(),
        _ => SetE::Builder { point: vars.clone(), cond: Box::new(Formula::And(parts.clone())) },
    };
    let found = crate::expand::trial(|| crate::views::set_size::elements(&set, params));
    let Some(found) = found else {
        // 整数だけを並べた集合の上の条件なら、今までの道が 1 つずつ調べる
        return if look.line || look.fractions { Some(Err(unlisted(sum))) } else { None };
    };
    let put = |p: &[crate::views::SetNum]| -> Option<Expr> {
        let at = |n: &str| -> Option<Expr> {
            let k = names.iter().position(|m| m == n)?;
            if names.len() == 1 && p.len() > 1 {
                return Some(Expr::Tuple(p.iter().map(|v| v.expr()).collect()));
            }
            p.get(k).map(|v| v.expr())
        };
        (names.len() == 1 || names.len() == p.len()).then(|| body.substitute(&at))
    };
    let terms = found.iter().map(|p| put(p)).collect::<Option<Vec<Expr>>>()?;
    Some(Ok(joined(terms, sum)))
}

fn unlisted(sum: bool) -> String {
    format!("{} の番号になる実数の全部を並べられないので、値を決められません（等式が解けないか、無限個あります）", if sum { "Σ" } else { "Π" })
}

fn joined(terms: Vec<Expr>, sum: bool) -> Expr {
    if terms.is_empty() {
        return Expr::Num(if sum { 0.0 } else { 1.0 });
    }
    crate::expand::balanced(terms, if sum { BinOp::Add } else { BinOp::Mul })
}

/// 条件に、番号でもスライダーでも引数でもない文字（座標）が入るか
pub(crate) fn moving(names: &[String], cond: &Formula, params: &Params) -> bool {
    let mut free = Vec::new();
    cond.collect_vars(&mut free);
    free.retain(|n| !names.contains(n) && !params.contains_key(n) && !crate::expand::is_defined(n));
    !free.is_empty() && !free.iter().any(|n| crate::expand::is_argument(n))
}

/// 並べられる集合の上で、条件に外の文字 $y$ が入る $\sum_{x\in X,\,g(x)=y}f(x)$（$X=\{-3,\dots,3\}$）: 元ごとに、条件が成り立つときだけ足す
pub(crate) fn listed_cases(sum: bool, vars: &Expr, names: &[String], cond: &Formula, body: &Expr, params: &Params) -> Option<Expr> {
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let fixed = |s: &SetE| {
        let mut used = Vec::new();
        Formula::In(vars.clone(), s.clone()).collect_vars(&mut used);
        used.iter().all(|n| names.contains(n) || params.contains_key(n) || crate::expand::is_defined(n))
    };
    let at = parts.iter().position(|f| matches!(f, Formula::In(p, s) if p == vars && !matches!(s, SetE::Numbers(_) | SetE::Interval { .. }) && fixed(s)))?;
    let Formula::In(_, set) = parts.remove(at) else { return None };
    if parts.is_empty() {
        return None;
    }
    let points = crate::expand::trial(|| crate::views::set_size::elements(&set, params))?;
    let idle = Expr::Num(if sum { 0.0 } else { 1.0 });
    let case = |v: Vec<Expr>| Expr::Op { op: "case".into(), args: v };
    let terms = points
        .iter()
        .map(|p| {
            let put = |n: &str| names.iter().position(|m| m == n).and_then(|k| p.get(k)).map(|v| v.expr());
            let held = parts.iter().map(|f| crate::logic::substitute(f, &put)).collect();
            (p.len() == names.len()).then(|| Expr::Op { op: "cases".into(), args: vec![case(vec![body.substitute(&put), Expr::Cond(Box::new(Formula::And(held)))]), case(vec![idle.clone()])] })
        })
        .collect::<Option<Vec<Expr>>>()?;
    Some(joined(terms, sum))
}

/// 等式に外の文字が入る $\sum_{x\in[-1,3],\,x^2=y}f(x)$: 番号について解いた枝ごとの和
fn branches(sum: bool, names: &[String], parts: &[Formula], body: &Expr, params: &Params) -> Option<Result<Expr, String>> {
    let [v] = names else {
        return Some(Err(format!("{} の番号 ({}) の等式を解いた式には、まだできません（{OUTSIDE}、値が決まることがあります）", if sum { "Σ" } else { "Π" }, names.join(", "))));
    };
    let point = Expr::Var(v.clone());
    // 集合の条件を開いて、番号の条件だけにする
    let mut flat = Vec::new();
    for f in parts {
        match f {
            Formula::In(p, s) if *p == point && !matches!(s, SetE::Numbers('ℝ')) => {
                let opened = crate::logic::member(p, s, &|n: &str| set_def(n)).ok()?;
                crate::relation::conjuncts(&opened, &mut flat);
            }
            Formula::In(p, _) if *p == point => {}
            f => flat.push(f.clone()),
        }
    }
    flat.retain(|f| !matches!(f, Formula::True | Formula::In(_, SetE::Numbers('ℝ'))));
    let at = flat.iter().position(|f| matches!(f, Formula::Chain(c) if c.rels == [Rel::Eq] && c.exprs.iter().any(|e| crate::expand::expand(e, params).is_ok_and(|e| e.uses_var(v)))))?;
    let Formula::Chain(c) = flat.remove(at) else { return None };
    let open = |e: &Expr| crate::expand::expand(e, params).ok();
    let lit = Lit { l: open(&c.exprs[0])?, op: Op::Eq, r: open(&c.exprs[1])? };
    let Some(roots) = crate::logic::solve_for(&lit, v, params) else {
        return Some(Err(format!("{} の番号 {v} の等式を、{v} について解けないので、式にできません（{OUTSIDE}、値が決まることがあります）", if sum { "Σ" } else { "Π" })));
    };
    let zero = || Expr::Num(0.0);
    let chain = |a: &Expr, r: Rel, b: Expr| Formula::Chain(crate::parser::Chain { exprs: vec![a.clone(), b], rels: vec![r], pos: vec![0, 0] });
    let mut terms = Vec::new();
    let mut before: Vec<(Expr, Vec<Formula>)> = Vec::new();
    for r in &roots {
        // どの x でもよい枝（0 = 0）は、有限個でない
        let Some(value) = &r.value else { return Some(Err(unlisted(sum))) };
        let mut conds: Vec<Formula> = r
            .conds
            .iter()
            .map(|(e, c)| match c {
                RootCond::Ge0 => chain(e, Rel::Ge, zero()),
                RootCond::Gt0 => chain(e, Rel::Gt, zero()),
                RootCond::Ne0 => Formula::Ne(e.clone(), zero()),
                RootCond::Eq0 => chain(e, Rel::Eq, zero()),
            })
            .collect();
        let put = |n: &str| (n == v).then(|| value.clone());
        conds.extend(flat.iter().map(|f| crate::logic::substitute(f, &put)));
        // 前の枝と同じ点は、数えない
        let same = before.iter().map(|(e, c)| Formula::Not(Box::new(Formula::And(c.iter().cloned().chain([chain(value, Rel::Eq, e.clone())]).collect()))));
        let all: Vec<Formula> = conds.iter().cloned().chain(same).collect();
        before.push((value.clone(), conds));
        let case = |v: Vec<Expr>| Expr::Op { op: "case".into(), args: v };
        let term = body.substitute(&put);
        let none = Expr::Num(if sum { 0.0 } else { 1.0 });
        terms.push(if all.is_empty() { term } else { Expr::Op { op: "cases".into(), args: vec![case(vec![term, Expr::Cond(Box::new(Formula::And(all)))]), case(vec![none])] } });
    }
    Some(Ok(joined(terms, sum)))
}
