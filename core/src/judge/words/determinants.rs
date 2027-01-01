//! 和の行列式どうしの関係: 条件で正則と分かる文字を掛けた $\det X=\det F\,\det(F^{-1}X)$ と、積 $\det X\det Y=\det(XY)$。
//!
//! $A^\top A=E$ の下の $\det(A-B)=\det A\det(E-A^\top B)$ は、$A-B$ に $A^{-1}=A^\top$ を掛けた等式そのもの。$\det(A-B)$ は、どちらに
//! そろえるかが決まらないので、値は変えずに、文に出てくる行列式と、それに文字を 1 つ掛けた行列式の間の等式を、数の仮定に足す。
//! $\det A=-1$ の下の $\det(E+A)=0$ も、$\det(E+A)=\det A\det(A^\top+E)=-\det(E+A)$ から出る。

use super::{Base, Calc, Claim, Factor, Item, Scalar, Val, STEPS};
use crate::exact::num::Rat;
use crate::parser::Rel;

/// 調べる行列式の数（掛けて出てきたものも）
const MOST: usize = 10;

/// 文に出てくる、和の行列式
fn sums(c: &Claim, out: &mut Vec<Val>) {
    match c {
        Claim::Both(v) | Claim::Either(v) => v.iter().for_each(|c| sums(c, out)),
        Claim::Not(a) => sums(a, out),
        Claim::Given(a, b) => {
            sums(a, out);
            sums(b, out);
        }
        Claim::Compare(v, _) => v.visit(&mut |i| {
            if let Item::Scalar(Scalar::Det(d)) = i {
                if d.words.len() > 1 && !out.contains(d) {
                    out.push(d.clone());
                }
            }
        }),
    }
}

/// 同じ項に並ぶ、和の行列式の組
fn pairs(c: &Claim, out: &mut Vec<(Val, Val)>) {
    match c {
        Claim::Both(v) | Claim::Either(v) => v.iter().for_each(|c| pairs(c, out)),
        Claim::Not(a) => pairs(a, out),
        Claim::Given(a, b) => {
            pairs(a, out);
            pairs(b, out);
        }
        Claim::Compare(v, _) => {
            for (s, _) in v.words.keys() {
                let all: Vec<&Val> = s.iter().filter_map(|(s, k)| match s {
                    Scalar::Det(d) if *k > 0 && d.words.len() > 1 => Some(d),
                    _ => None,
                }).collect();
                for (k, a) in all.iter().enumerate() {
                    out.extend(all[k + 1..].iter().map(|b| ((*a).clone(), (*b).clone())));
                }
            }
        }
    }
}

fn longest(v: &Val) -> usize {
    v.words.keys().map(|k| k.1.len()).max().unwrap_or(0)
}

/// 結論 `goal` に出てくる行列式の間の等式
pub(super) fn facts(calc: &Calc, goal: &Claim) -> Vec<(Val, Option<Rel>)> {
    let mut all = Vec::new();
    sums(goal, &mut all);
    if all.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<(Val, Option<Rel>)> = Vec::new();
    let mut add = |left: Val, right: Option<Val>| {
        if let Some(d) = right.and_then(|r| left.minus(&r)).filter(|d| !d.is_zero()) {
            if !out.iter().any(|x| x.0 == d) {
                out.push((d, Some(Rel::Eq)));
            }
        }
    };
    let mut both = Vec::new();
    pairs(goal, &mut both);
    for (a, b) in both {
        calc.left.set(STEPS);
        if let (Some(x), Some(y)) = (calc.mul(&a, &b), calc.mul(&Val::scalar(Scalar::Det(a.clone())), &Val::scalar(Scalar::Det(b.clone())))) {
            add(y, calc.det(&x));
        }
    }
    // 正則と分かっている文字と、その転置・逆行列
    let letters: Vec<Factor> = calc.rules.regular.iter().filter_map(|v| match v.single() {
        Some(((s, f), c)) if s.is_empty() && *c == Rat::ONE && f.len() == 1 && matches!(f[0].base, Base::Letter(_)) => Some(f[0].clone()),
        _ => None,
    }).collect();
    let by: Vec<Factor> = letters.iter().flat_map(|f| [(false, false), (false, true), (true, false), (true, true)].map(|(turned, inverse)| Factor { base: f.base.clone(), turned, inverse })).collect();
    let mut k = 0;
    while k < all.len() && k < MOST {
        let v = all[k].clone();
        k += 1;
        let room = longest(&v).max(2) + 1;
        for g in &by {
            for left in [true, false] {
                calc.left.set(STEPS);
                let Some(g) = calc.reduce(&Val::factor(g.clone())) else { continue };
                let made = if left { calc.mul(&g, &v) } else { calc.mul(&v, &g) };
                let Some(made) = made.filter(|m| longest(m) <= room) else { continue };
                let (Some(own), Some(now)) = (calc.det(&g), calc.det(&made)) else { continue };
                add(now.clone(), calc.mul(&own, &Val::scalar(Scalar::Det(v.clone()))));
                // 出てきた行列式も、次に調べる
                sums(&Claim::Compare(now, None), &mut all);
            }
        }
    }
    out
}
