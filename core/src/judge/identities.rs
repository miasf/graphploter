//! 文を、同じ真偽のもっと簡単な文に書き直す。
//!
//! - [`numbers`]: 引数が数だけの整数の関数 $\varphi(15)$・$\binom52$ を、その値に（指数の $a^{\varphi(15)}$ が、数の指数になる）
//! - [`coefficients`]: 多項式の恒等式 $\forall x\in\mathbb R\ x^4+4=(x^2+ax+b)(x^2+cx+d)$ を、係数の等式の組に
//!   （限りなく多くの点で 0 になる多項式は、係数が全部 0）
//! - [`whole_system`]: 整数を動く ∃ の、多項式の等式の組。1 次の文字を消し、積が 0 でない数になる式からは約数を全部入れて、残らず調べる

use fieldnum::trees::CollectTree as _;
use std::cell::Cell;
use std::collections::BTreeMap;

use crate::eval::Params;
use crate::exact::num::{as_int, Int, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

/// [`coefficients`] の注
pub(super) const WHY: &str = "どの x でも等しい多項式は、係数が全部等しい（係数の等式の組に直して決めた）";
/// [`whole_system`] の注
pub(super) const WHOLE: &str = "係数の等式から、1 次の文字を消し、積が決まった数になる整数の組を全部調べた";

/// 引数が数だけの関数を値にした文。直す所が無ければ None
pub(super) fn numbers(f: &Formula, params: &Params) -> Option<Formula> {
    let hit = Cell::new(false);
    let g = f.rewrite_exprs(&|e| {
        Some(crate::expand::with_arithmetic(e, params).rewrite(&|x| {
            let Expr::Call(g @ (Func::Totient | Func::Moebius | Func::DivisorSigma | Func::PrimeOmega | Func::PrimeBigOmega | Func::LegendreSymbol | Func::Stirling2 | Func::Stirling1), args) = x else { return None };
            let at = args.iter().map(|a| super::residues::exact(a, params).filter(|q| q.1 == 1).and_then(|q| i64::try_from(q.0).ok()).map(Rat::from)).collect::<Option<Vec<_>>>()?;
            let v = crate::views::table::exact_call(*g, at)?;
            hit.set(true);
            Some(super::literal::written(&v))
        }))
    });
    hit.get().then_some(g)
}

fn endless(s: Option<&SetE>) -> bool {
    match s {
        None | Some(SetE::Numbers('ℝ' | 'ℚ' | 'ℤ' | 'ℕ')) => true,
        Some(SetE::Interval { lo, hi, .. }) => match (lo.infinity_sign(), hi.infinity_sign()) {
            (Some(_), _) | (_, Some(_)) => true,
            _ => matches!((lo, hi), (Expr::Num(a), Expr::Num(b)) if a < b),
        },
        _ => false,
    }
}

/// 中の $\forall x$（多項式の等式）を係数の等式にした文
pub(super) fn coefficients(f: &Formula, _: &Params) -> Option<Formula> {
    let hit = Cell::new(false);
    let g = walk(f, &mut Vec::new(), &hit);
    hit.get().then_some(g)
}

fn walk(f: &Formula, outer: &mut Vec<String>, hit: &Cell<bool>) -> Formula {
    match f {
        Formula::Quant { exists: false, var, range, body } if endless(range.as_deref()) => {
            if let Formula::Chain(c) = &**body {
                // 係数に、外側の動く文字があるときだけ（無ければ、今までの道が決める）
                let own = |e: &Expr| outer.iter().any(|n| n != var && e.uses_var(n));
                if c.rels.iter().all(|r| *r == Rel::Eq) && c.exprs.iter().any(own) {
                    let all: Option<Vec<Vec<Expr>>> = c.exprs.windows(2).map(|w| crate::expand::polynomial_coefficients(&crate::diff::sub(w[0].clone(), w[1].clone()), var)).collect();
                    if let Some(all) = all.filter(|v| v.iter().any(|c| c.len() > 1)) {
                        hit.set(true);
                        return Formula::And(all.into_iter().flatten().map(|e| Formula::Chain(Chain { exprs: vec![e, Expr::Num(0.0)], rels: vec![Rel::Eq], pos: vec![0; 2] })).collect());
                    }
                }
            }
            nested(f, outer, hit)
        }
        Formula::Quant { .. } => nested(f, outer, hit),
        Formula::Not(a) => Formula::Not(Box::new(walk(a, outer, hit))),
        Formula::And(v) => Formula::And(v.iter().map(|g| walk(g, outer, hit)).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(|g| walk(g, outer, hit)).collect()),
        Formula::Implies(a, b) => Formula::Implies(Box::new(walk(a, outer, hit)), Box::new(walk(b, outer, hit))),
        Formula::Iff(a, b) => Formula::Iff(Box::new(walk(a, outer, hit)), Box::new(walk(b, outer, hit))),
        f => f.clone(),
    }
}

fn nested(f: &Formula, outer: &mut Vec<String>, hit: &Cell<bool>) -> Formula {
    let Formula::Quant { exists, var, range, body } = f else { return f.clone() };
    outer.push(var.clone());
    let body = Box::new(walk(body, outer, hit));
    outer.pop();
    Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body }
}

// ---------------------------------------------------------------------------
// 整数の等式の組
// ---------------------------------------------------------------------------

/// 文字（番号）のべきの積 → 整数の係数
type Poly = BTreeMap<Vec<u32>, Int>;

/// $\exists a,b,c,d\in\mathbb Z$（等式の組）の真偽と例。全部は調べきれない形なら None
pub(super) fn whole_system(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    let mut names: Vec<(String, bool)> = Vec::new();
    let mut now = f;
    while let Formula::Quant { exists: true, var, range: Some(range), body } = now {
        let natural = match **range {
            SetE::Numbers('ℤ') => false,
            SetE::Numbers('ℕ') => true,
            _ => return None,
        };
        if names.iter().any(|n| n.0 == *var) {
            return None;
        }
        names.push((var.clone(), natural));
        now = body;
    }
    if names.is_empty() {
        return None;
    }
    let mut parts = Vec::new();
    crate::relation::conjuncts(now, &mut parts);
    let mut all = Vec::new();
    for p in &parts {
        let Formula::Chain(c) = p else { return None };
        if c.rels.iter().any(|r| *r != Rel::Eq) {
            return None;
        }
        for w in c.exprs.windows(2) {
            all.push(read(&crate::diff::sub(w[0].clone(), w[1].clone()), &names, params)?);
        }
    }
    let mut left = 20_000usize;
    let found = solve(all, &mut vec![None; names.len()], &names, &mut left)?;
    Some(match found {
        Some(at) => (true, names.iter().zip(at).map(|((n, _), v)| (n.clone(), format!("= {}", v.to_string().replace('-', "−")))).collect()),
        None => (false, Vec::new()),
    })
}

fn read(e: &Expr, names: &[(String, bool)], params: &Params) -> Option<Poly> {
    fn go(e: &Expr, names: &[(String, bool)], params: &Params) -> Option<BTreeMap<Vec<u32>, Rat>> {
        let n = names.len();
        if !names.iter().any(|(v, _)| e.uses_var(v)) {
            let q = super::residues::exact(e, params)?;
            let q = Rat::from(i64::try_from(q.0).ok()?) / Rat::from(i64::try_from(q.1).ok()?);
            return Some(if q.is_zero() { BTreeMap::new() } else { [(vec![0; n], q)].into_iter().collect_tree() });
        }
        let join = |mut p: BTreeMap<Vec<u32>, Rat>, q: BTreeMap<Vec<u32>, Rat>, minus: bool| {
            for (m, c) in q {
                let e = p.entry(m).or_insert(Rat::ZERO);
                *e = if minus { &*e - &c } else { &*e + &c };
            }
            p.retain(|_, c| !c.is_zero());
            p
        };
        let times = |p: &BTreeMap<Vec<u32>, Rat>, q: &BTreeMap<Vec<u32>, Rat>| {
            let mut out: BTreeMap<Vec<u32>, Rat> = BTreeMap::new();
            for (a, c) in p {
                for (b, d) in q {
                    let m: Vec<u32> = a.iter().zip(b).map(|(x, y)| x + y).collect();
                    let e = out.entry(m).or_insert(Rat::ZERO);
                    *e = &*e + &(c * d);
                }
            }
            out.retain(|_, c| !c.is_zero());
            (out.len() <= 200).then_some(out)
        };
        match e {
            Expr::Var(v) => {
                let k = names.iter().position(|(m, _)| m == v)?;
                let mut m = vec![0; n];
                m[k] = 1;
                Some([(m, Rat::ONE)].into_iter().collect_tree())
            }
            Expr::Neg(a) => Some(go(a, names, params)?.into_iter().map(|(m, c)| (m, -c)).collect_tree()),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => Some(join(go(a, names, params)?, go(b, names, params)?, *op == BinOp::Sub)),
            Expr::Bin(BinOp::Mul, a, b) => times(&go(a, names, params)?, &go(b, names, params)?),
            Expr::Bin(BinOp::Div, a, b) if !names.iter().any(|(v, _)| b.uses_var(v)) => {
                let d = go(b, names, params)?.into_values().next()?;
                Some(go(a, names, params)?.into_iter().map(|(m, c)| (m, c / &d)).collect_tree())
            }
            Expr::Bin(BinOp::Pow, a, k) => {
                let Expr::Num(k) = **k else { return None };
                (k.fract() == 0.0 && (1.0..=8.0).contains(&k)).then_some(())?;
                let p = go(a, names, params)?;
                (1..k as u32).try_fold(p.clone(), |q, _| times(&q, &p))
            }
            _ => None,
        }
    }
    let p = go(e, names, params)?;
    // 分母を払う
    let common = p.values().fold(Int::ONE, |l, c| crate::exact::num::lcm(&l, &Int::from(c.denominator().clone())));
    p.into_iter().map(|(m, c)| Some((m, as_int(&(c * Rat::from(common.clone())))?))).collect()
}

/// 文字 `k` に、多項式 `q`（文字 k を含まない）を入れる
fn put(p: &Poly, k: usize, q: &Poly) -> Option<Poly> {
    let mut out = Poly::new();
    for (m, c) in p {
        let mut rest = m.clone();
        let e = std::mem::take(&mut rest[k]);
        let mut term: Poly = [(rest, c.clone())].into_iter().collect_tree();
        for _ in 0..e {
            let mut next = Poly::new();
            for (a, c) in &term {
                for (b, d) in q {
                    let m: Vec<u32> = a.iter().zip(b).map(|(x, y)| x + y).collect();
                    let e = next.entry(m).or_insert(Int::ZERO);
                    *e = &*e + c * d;
                }
            }
            term = next;
        }
        for (m, c) in term {
            let e = out.entry(m).or_insert(Int::ZERO);
            *e = &*e + &c;
        }
        if out.len() > 400 {
            return None;
        }
    }
    out.retain(|_, c| *c != Int::ZERO);
    Some(out)
}

/// 決めた文字の値（ほかの文字の式か）
type Known = Vec<Option<Poly>>;

fn number(n: usize, v: Int) -> Poly {
    if v == Int::ZERO { Poly::new() } else { [(vec![0; n], v)].into_iter().collect_tree() }
}

/// 解の 1 つ（`Some(None)` なら、解は無い）
#[allow(clippy::option_option)]
fn solve(mut all: Vec<Poly>, known: &mut Known, names: &[(String, bool)], left: &mut usize) -> Option<Option<Vec<i64>>> {
    let n = names.len();
    *left = left.checked_sub(1)?;
    all.retain(|p| !p.is_empty());
    let constant = |p: &Poly| p.keys().all(|m| m.iter().all(|e| *e == 0));
    if all.iter().any(constant) {
        return Some(None);
    }
    let with = |all: &[Poly], known: &Known, k: usize, q: &Poly| -> Option<(Vec<Poly>, Known)> {
        let all = all.iter().map(|p| put(p, k, q)).collect::<Option<Vec<_>>>()?;
        let mut known: Known = known.iter().map(|o| match o {
            Some(p) => put(p, k, q).map(Some),
            None => Some(None),
        }).collect::<Option<_>>()?;
        known[k] = Some(q.clone());
        Some((all, known))
    };
    if all.is_empty() {
        // 残った文字は何でもよい
        let mut now = known.clone();
        for k in 0..n {
            if now[k].is_none() {
                let v = number(n, if names[k].1 { Int::ONE } else { Int::ZERO });
                now = with(&[], &now, k, &v)?.1;
            }
        }
        let at: Vec<i64> = now.iter().map(|p| {
            let p = p.as_ref()?;
            i64::try_from(p.values().next().cloned().unwrap_or(Int::ZERO)).ok()
        }).collect::<Option<_>>()?;
        if at.iter().zip(names).all(|(v, (_, natural))| !natural || *v >= 1) {
            return Some(Some(at));
        }
        // 自然数の条件が残ったとき、文字が全部決まっていなければ分からない
        return known.iter().all(|p| p.as_ref().is_some_and(&constant)).then_some(None);
    }
    // 係数が ±1 で、1 つの項にだけ 1 次で出る文字を消す
    for i in 0..all.len() {
        for k in 0..n {
            let of: Vec<(&Vec<u32>, &Int)> = all[i].iter().filter(|(m, _)| m[k] > 0).collect();
            let [(m, c)] = of.as_slice() else { continue };
            if m.iter().sum::<u32>() != 1 || !(**c == Int::ONE || **c == -Int::ONE) {
                continue;
            }
            let minus = **c == Int::ONE;
            let q: Poly = all[i].iter().filter(|(m, _)| m[k] == 0).map(|(m, c)| (m.clone(), if minus { -c.clone() } else { c.clone() })).collect_tree();
            let rest: Vec<Poly> = all.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, p)| p.clone()).collect();
            let (all, mut known) = with(&rest, known, k, &q)?;
            return solve(all, &mut known, names, left);
        }
    }
    let size = |v: &Int| i64::try_from(v.clone()).ok().map(i64::abs).filter(|v| *v < 1_000_000_000_000);
    // 文字 k が割り切る数があれば、約数を全部: 定数項のほかの項が、どれも k を含む式
    let mut best: Option<(usize, i64)> = None;
    for p in &all {
        let Some(c) = p.get(&vec![0; n]).and_then(size) else { continue };
        for k in 0..n {
            if p.iter().all(|(m, _)| m[k] > 0 || m.iter().all(|e| *e == 0)) && best.is_none_or(|b| c < b.1) {
                best = Some((k, c));
            }
        }
    }
    if let Some((k, c)) = best {
        let mut divisors = Vec::new();
        let mut d = 1i64;
        while d * d <= c {
            if c % d == 0 {
                divisors.extend([d, c / d]);
            }
            d += 1;
        }
        divisors.sort_unstable();
        divisors.dedup();
        for v in divisors.into_iter().flat_map(|d| [d, -d]) {
            let (next, mut known) = with(&all, known, k, &number(n, Int::from(v)))?;
            if let Some(at) = solve(next, &mut known, names, left)? {
                return Some(Some(at));
            }
        }
        return Some(None);
    }
    // 積 = 0: どれかの文字が 0（共通の文字の因子）
    for p in &all {
        for k in 0..n {
            if !p.keys().all(|m| m[k] > 0) {
                continue;
            }
            let (next, mut now) = with(&all, known, k, &Poly::new())?;
            if let Some(at) = solve(next, &mut now, names, left)? {
                return Some(Some(at));
            }
            // k が 0 でないときは、その因子を割る
            let less: Vec<Poly> = all.iter().map(|q| if q == p { q.iter().map(|(m, c)| { let mut m = m.clone(); m[k] -= 1; (m, c.clone()) }).collect_tree() } else { q.clone() }).collect();
            return solve(less, known, names, left);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn system(text: &str) -> Option<bool> {
        let f = crate::parser::parse_formula(text, &[]).unwrap_or_else(|e| panic!("{text}: {}", e.message));
        whole_system(&f, &Params::new()).map(|d| d.0)
    }

    #[test]
    fn products_of_whole_numbers() {
        for (text, want) in [
            // x⁴ + 1 は ℤ の 2 次式の積でない（b + d = a²・bd = 1・a(d − b) = 0 から 2b = a², b = ±1）
            ("@exists(a∈ℤ) @exists(b∈ℤ) @exists(c∈ℤ) @exists(d∈ℤ) (a+c=0∧b+a*c+d=0∧a*d+b*c=0∧b*d=1)", Some(false)),
            ("@exists(a∈ℤ) @exists(b∈ℤ) @exists(c∈ℤ) @exists(d∈ℤ) (a+c=0∧b+a*c+d=0∧a*d+b*c=0∧b*d=4)", Some(true)),
            ("@exists(a∈ℕ) @exists(b∈ℕ) a*b=-6", Some(false)),
            ("@exists(a∈ℕ) @exists(b∈ℕ) (a*b=12∧a-b=1)", Some(true)),
            ("@exists(a∈ℕ) @exists(b∈ℕ) (a*b=12∧a-b=2)", Some(false)),
            // 限りの無い形は、答えない
            ("@exists(a∈ℤ) @exists(b∈ℤ) a^(2)-2b^(2)=3", None),
        ] {
            assert_eq!(system(text), want, "{text}");
        }
    }
}
