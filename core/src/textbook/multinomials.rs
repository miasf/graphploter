//! 多項定理 $(a+b+c)^n=\sum_{i+j+k=n}\frac{n!}{i!\,j!\,k!}a^ib^jc^k$（番号は 0 以上の整数）。
//!
//! 和の中身が $C\prod_j\frac{c_j^{k_j}}{k_j!}$（$C$ は番号 $k_j$ によらない）なら、和は $C\,\frac{(\sum_jc_j)^n}{n!}$。この式に置き換えた等式を、いつもの判定に渡す。
//! 形が合わないときは、小さい $n$ と文字の値を入れて分数で計算し、違えば反例を答える

use std::cell::Cell;
use std::collections::BTreeMap;

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::{as_int, rat_of_literal, Rat};
use crate::functions::Func;
use crate::parser::{parse, BinOp, Chain, Constant, Expr, Formula, Rel};
use crate::views::set_of_sets::split;

/// $\sum_{k_1+\dots+k_m=n}$ の番号・n・中身
fn compositions(e: &Expr) -> Option<(Vec<String>, String, &Expr)> {
    let Expr::Op { op, args } = e else { return None };
    let ([Expr::Tuple(v), Expr::Cond(c), body], "sumset") = (args.as_slice(), op.as_str()) else { return None };
    let names: Vec<String> = v.iter().map(|x| if let Expr::Var(n) = x { Some(n.clone()) } else { None }).collect::<Option<_>>()?;
    let Formula::Chain(Chain { exprs, rels, .. }) = &**c else { return None };
    let ([sum, Expr::Var(n)], [Rel::Eq]) = (exprs.as_slice(), rels.as_slice()) else { return None };
    fn terms(e: &Expr, out: &mut Vec<String>) -> bool {
        match e {
            Expr::Var(n) => {
                out.push(n.clone());
                true
            }
            Expr::Bin(BinOp::Add, a, b) => terms(a, out) && terms(b, out),
            _ => false,
        }
    }
    let mut all = Vec::new();
    (terms(sum, &mut all) && all.len() == names.len() && names.iter().all(|m| all.contains(m)) && !names.contains(n)).then(|| (names, n.clone(), body))
}

fn has(e: &Expr, names: &[String]) -> bool {
    names.iter().any(|n| e.uses_var(n))
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// 和の値 $C(\sum c_j)^n/n!$
fn closed(names: &[String], n: &str, body: &Expr) -> Option<Expr> {
    let mut bases: BTreeMap<String, Expr> = BTreeMap::new();
    let mut facts: Vec<String> = Vec::new();
    let mut rest = Expr::Num(1.0);
    fn walk(e: &Expr, up: bool, names: &[String], bases: &mut BTreeMap<String, Expr>, facts: &mut Vec<String>, rest: &mut Expr) -> Option<()> {
        match e {
            e if !has(e, names) => *rest = bin(if up { BinOp::Mul } else { BinOp::Div }, rest.clone(), e.clone()),
            Expr::Bin(BinOp::Mul, a, b) => {
                walk(a, up, names, bases, facts, rest)?;
                walk(b, up, names, bases, facts, rest)?;
            }
            Expr::Bin(BinOp::Div, a, b) => {
                walk(a, up, names, bases, facts, rest)?;
                walk(b, !up, names, bases, facts, rest)?;
            }
            Expr::Bin(BinOp::Pow, c, k) if !has(c, names) => match &**k {
                Expr::Var(k) => {
                    let old = bases.remove(k).unwrap_or(Expr::Num(1.0));
                    bases.insert(k.clone(), bin(if up { BinOp::Mul } else { BinOp::Div }, old, (**c).clone()));
                }
                _ => return None,
            },
            // k! は Γ(k+1)
            Expr::Call(Func::Gamma, v) if !up => match v.as_slice() {
                [Expr::Bin(BinOp::Add, k, one)] if matches!(**one, Expr::Num(o) if o == 1.0) => match &**k {
                    Expr::Var(k) if !facts.contains(k) => facts.push(k.clone()),
                    _ => return None,
                },
                _ => return None,
            },
            _ => return None,
        }
        Some(())
    }
    walk(body, true, names, &mut bases, &mut facts, &mut rest)?;
    if !names.iter().all(|k| facts.contains(k)) {
        return None;
    }
    let sum = names.iter().map(|k| bases.get(k).cloned().unwrap_or(Expr::Num(1.0))).reduce(|a, b| bin(BinOp::Add, a, b))?;
    let n = Expr::Var(n.into());
    let fact = Expr::Call(Func::Gamma, vec![bin(BinOp::Add, n.clone(), Expr::Num(1.0))]);
    Some(bin(BinOp::Div, bin(BinOp::Mul, rest, bin(BinOp::Pow, sum, n)), fact))
}

/// 分数の値
fn value(e: &Expr, at: &BTreeMap<String, i64>) -> Option<Rat> {
    let go = |e: &Expr| value(e, at);
    Some(match e {
        Expr::Num(v) => rat_of_literal(*v)?,
        Expr::Var(n) => Rat::from(*at.get(n)?),
        Expr::Neg(a) => -go(a)?,
        Expr::Bin(BinOp::Add, a, b) => go(a)? + go(b)?,
        Expr::Bin(BinOp::Sub, a, b) => go(a)? - go(b)?,
        Expr::Bin(BinOp::Mul, a, b) => go(a)? * go(b)?,
        Expr::Bin(BinOp::Div, a, b) => go(a)? / go(b).filter(|v| *v != Rat::ZERO)?,
        Expr::Bin(BinOp::Pow, a, b) => {
            let n: i64 = as_int(&go(b)?)?.try_into().ok().filter(|n: &i64| (0..=40).contains(n))?;
            let a = go(a)?;
            (0..n).fold(Rat::ONE, |p, _| p * a.clone())
        }
        Expr::Call(Func::Gamma, v) => {
            let n: i64 = as_int(&go(v.first()?)?)?.try_into().ok().filter(|n: &i64| (1..=40).contains(n))?;
            (1..n).fold(Rat::ONE, |p, k| p * Rat::from(k))
        }
        e => {
            let (names, n, body) = compositions(e)?;
            let n = *at.get(&n)?;
            let mut sum = Rat::ZERO;
            let total = (n + 1).checked_pow(names.len() as u32 - 1).filter(|t| *t <= 2_000)?;
            for k in 0..total {
                let mut at = at.clone();
                let (mut k, mut left) = (k, n);
                for m in &names[1..] {
                    at.insert(m.clone(), k % (n + 1));
                    left -= k % (n + 1);
                    k /= n + 1;
                }
                if left >= 0 {
                    at.insert(names[0].clone(), left);
                    sum += value(body, &at)?;
                }
            }
            sum
        }
    })
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(if line.contains("@sumset((") { told(line.trim(), sheet, notes) } else { None })
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let sides = split(t, |c| c == '=');
    let [l, r] = sides.as_slice() else { return None };
    // 番号の i は虚数単位でない
    let plain = |e: Expr| e.rewrite(&|x| (*x == Expr::Const(Constant::I)).then(|| Expr::Var("i".into())));
    let index = t.contains("(i,") || t.contains(",i,") || t.contains(",i)");
    let read = |t: &str| parse(t).ok().map(|e| if index { conditions(&plain(e)) } else { e });
    let (l, r) = (read(l)?, read(r)?);
    let mut free = Vec::new();
    for e in [&l, &r] {
        outside(e, &mut free);
    }
    free.sort();
    free.dedup();
    if free.iter().any(|n| sheet.params.contains_key(n) || crate::expand::is_defined(n) || n.len() > 1) || free.is_empty() {
        return None;
    }
    let (done, found) = (Cell::new(true), Cell::new(0));
    let open = |e: &Expr| {
        e.rewrite(&|x| {
            let (names, n, body) = compositions(x)?;
            found.set(found.get() + 1);
            let new = closed(&names, &n, body);
            done.set(done.get() && new.is_some());
            new
        })
    };
    let (a, b) = (open(&l), open(&r));
    if found.get() == 0 {
        return None;
    }
    // 小さい n での値
    let counted: Vec<&String> = free.iter().filter(|n| matches!(n.as_str(), "n" | "m" | "N")).collect();
    for n in 0..=3i64 {
        for s in 0..2 {
            let at: BTreeMap<String, i64> = free.iter().enumerate().map(|(k, m)| (m.clone(), if counted.contains(&m) { n } else { (k as i64 + s) % 3 + 1 })).collect();
            let (p, q) = (value(&l, &at)?, value(&r, &at)?);
            if p != q {
                let shown = at.iter().map(|(n, v)| format!("{} = {v}", crate::expand::screen_name(n))).collect::<Vec<_>>().join("、");
                return Some(answer(Answer { kind: format!("成り立たない（偽）。反例: {shown} のとき、左辺 {p}、右辺 {q}"), latex: String::new() }));
            }
        }
    }
    if !done.get() {
        return None;
    }
    // 両辺が同じ式か
    let same = crate::exact::vanish::expr_with(&bin(BinOp::Sub, a, b), &Default::default(), &free).ok()?;
    let positive = {
        use crate::exact::vanish::{decide, Zero};
        matches!(decide(&same.0, &same.1, &[], &Default::default()), Zero::Always(_)) || same.0.is_zero()
    };
    positive.then(|| {
        notes.push("番号の和が n の組を動く和を、多項定理で 1 つの累乗に直しました".into());
        let list = free.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
        answer(Answer { kind: format!("成り立つ（真）。どの {list} でも（番号は 0 以上の整数。多項定理）"), latex: String::new() })
    })
}

/// 和の番号のほかの文字
fn outside(e: &Expr, out: &mut Vec<String>) {
    let hidden = std::cell::RefCell::new(Vec::new());
    e.rewrite(&|x| {
        if let Some((names, n, body)) = compositions(x) {
            let mut v = Vec::new();
            body.collect_vars(&mut v);
            v.retain(|m| !names.contains(m));
            v.push(n);
            hidden.borrow_mut().extend(v);
            return Some(Expr::Num(0.0));
        }
        if let Expr::Var(n) = x {
            hidden.borrow_mut().push(n.clone());
        }
        None
    });
    out.extend(hidden.into_inner());
}

/// 条件の中の番号 i も、文字に
fn conditions(e: &Expr) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Op { op, args } if op == "sumset" => {
            let letter = |e: &Expr| e.rewrite(&|x| (*x == Expr::Const(Constant::I)).then(|| Expr::Var("i".into())));
            let args = args.iter().map(|a| match a {
                Expr::Cond(c) => Expr::Cond(Box::new(c.rewrite_exprs(&|e| Some(letter(e))))),
                a => letter(a),
            }).collect();
            Some(Expr::Op { op: op.clone(), args })
        }
        _ => None,
    })
}
