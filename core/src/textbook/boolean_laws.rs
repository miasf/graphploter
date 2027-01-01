//! 上線・和・積・⊕ で書いたブール代数の等式 $\overline{A\cdot B}=\overline A+\overline B$・$A+\overline AB=A+B$・$A\overline B+\overline AB=A\oplus B$。
//!
//! 大文字だけの等式は、複素数（上線は共役）の式とも読める。0 と 1 のどの組でも成り立ち、数の式としては成り立たないときに、ブール代数の等式と読む。
//! どちらの読みでも成り立つか、どちらでも成り立たない行は、今までの道で。⊕ のある行は、ブール代数の等式だけ

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::open_letters::{formula, guarded};
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use crate::views::set_of_sets::{bare, matching, split};

fn letter(n: &str) -> bool {
    n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase())
}

/// 0・1 の値
fn truth(e: &Expr, at: &BTreeMap<String, bool>, inner: &[Vec<Expr>]) -> Option<bool> {
    let truth = |e: &Expr, at: &BTreeMap<String, bool>| truth(e, at, inner);
    Some(match e {
        // ⊕ のある括弧の中
        Expr::Var(n) if n.starts_with("hat_q") => inner.get(n[5..].parse::<usize>().ok()?)?.iter().try_fold(false, |s, e| Some(s ^ truth(e, at)?))?,
        Expr::Num(v) if *v == 0.0 || *v == 1.0 => *v == 1.0,
        Expr::Var(n) => *at.get(n)?,
        Expr::Bin(BinOp::Add, a, b) => truth(a, at)? | truth(b, at)?,
        Expr::Bin(BinOp::Mul, a, b) => truth(a, at)? & truth(b, at)?,
        Expr::Call(Func::Conj, v) => !truth(v.first()?, at)?,
        _ => return None,
    })
}

/// 実数の値（共役は、そのまま）
fn number(e: &Expr, at: &dyn Fn(&str) -> f64) -> Option<f64> {
    Some(match e {
        Expr::Num(v) => *v,
        Expr::Var(n) => at(n),
        Expr::Bin(BinOp::Add, a, b) => number(a, at)? + number(b, at)?,
        Expr::Bin(BinOp::Mul, a, b) => number(a, at)? * number(b, at)?,
        Expr::Call(Func::Conj, v) => number(v.first()?, at)?,
        _ => return None,
    })
}

/// ⊕ で分けた項。⊕ のある括弧の中は、番号の付いた名前に
fn side(x: &str, inner: &mut Vec<Vec<Expr>>) -> Option<Vec<Expr>> {
    split(bare(x), |c| c == '⊕')
        .into_iter()
        .map(|p| {
            let mut now = p.to_string();
            let mut from = 0;
            while let Some(k) = now[from..].find('(').map(|k| k + from) {
                let end = k + matching(&now[k..])?;
                if now[k..end].contains('⊕') && !split(&now[k + 1..end], |c| c == '⊕').is_empty() && split(&now[k + 1..end], |c| c == '⊕').len() > 1 {
                    let v = side(&now[k + 1..end].to_string(), inner)?;
                    inner.push(v);
                    now = format!("{}({{hat_q{}}}){}", &now[..k], inner.len() - 1, &now[end + 1..]);
                }
                from = k + 1;
            }
            crate::parser::parse(&now).ok()
        })
        .collect()
}

pub(crate) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    Ok(guarded(told(line.trim(), sheet), line.trim(), sheet, &|l| formula(told(l, sheet))))
}

fn told(t: &str, sheet: &Sheet) -> Option<String> {
    if !t.contains("conj(") && !t.contains('⊕') || t.contains(['@', '⦃', '⟦', ';', '∣', '<', '>', '≤', '≥', '≠', '∈', '⇒', '⇔', ',']) {
        return None;
    }
    let sides = split(t, |c| c == '=');
    let [l, r] = sides.as_slice() else { return None };
    // ⊕ で分けた項
    let mut inner: Vec<Vec<Expr>> = Vec::new();
    let (l, r) = (side(l, &mut inner)?, side(r, &mut inner)?);
    let mut names = Vec::new();
    l.iter().chain(&r).chain(inner.iter().flatten()).for_each(|e| e.collect_vars(&mut names));
    names.retain(|n| !n.starts_with("hat_q"));
    names.sort();
    if names.is_empty() || names.len() > 8 || !names.iter().all(|n| letter(n) && !crate::derivatives::taken(sheet, n)) || sheet.others.iter().any(|x| names.iter().any(|n| x.trim() != t && x.contains('∈') && x.trim_start().starts_with(n.as_str()))) {
        return None;
    }
    // $U\oplus W=V$ は部分空間の直和。上線の無い ⊕ の行は、論理によく使う文字で、両辺に同じ文字のある等式だけ
    let used = |v: &[Expr]| {
        let mut n = Vec::new();
        v.iter().for_each(|e| e.collect_vars(&mut n));
        n.sort();
        n
    };
    let numbers = t.contains(" 0") || t.ends_with("=0") || t.contains('1');
    if !t.contains("conj(") && (names.iter().any(|n| !"ABCDEFGHPQRS".contains(n.as_str())) || used(&l) != used(&r) && !numbers) {
        return None;
    }
    let value = |v: &[Expr], at: &BTreeMap<String, bool>| v.iter().try_fold(false, |s, e| Some(s ^ truth(e, at, &inner)?));
    let mut bad = None;
    for code in 0..1u32 << names.len() {
        let at: BTreeMap<String, bool> = names.iter().enumerate().map(|(k, n)| (n.clone(), code >> k & 1 == 1)).collect_tree();
        if value(&l, &at)? != value(&r, &at)? {
            bad = bad.or(Some(at));
        }
    }
    let xor = l.len() > 1 || r.len() > 1 || !inner.is_empty();
    if !xor {
        let (p, q) = (l.first()?, r.first()?);
        let at = |n: &str| 0.7 + 1.5 * names.iter().position(|m| m == n).unwrap_or(0) as f64;
        let apart = (number(p, &at)? - number(q, &at)?).abs() > 1e-9;
        if bad.is_some() || !apart {
            return None;
        }
    }
    let list = names.join("、");
    let kind = match bad {
        None => format!("成り立つ（真）。ブール代数の等式と読みました（{list} は 0 か 1、+ は「または」、積は「かつ」、上線は否定）{}", if xor { "" } else { "。数の式と読むと、いつでも成り立つ式ではありません" }),
        Some(at) => {
            let with = at.iter().map(|(n, v)| format!("{n} = {}", u8::from(*v))).collect::<Vec<_>>().join("、");
            format!("成り立たない（偽）。反例: {with}（ブール代数の等式と読みました）")
        }
    };
    Some(answer(Answer { kind, latex: String::new() }))
}
