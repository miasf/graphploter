//! 「$d$ は距離」の下の、点の間の距離の 1 次の等式・不等式 $d(x,z)\le d(x,y)+d(y,z)$・$|d(x,z)-d(y,z)|\le d(x,y)$。
//!
//! 点が 4 個までの距離は、点を 2 つの組に分けて「同じ組なら 0、違う組なら 1」とした距離（切断）の、正の数の倍の和で書ける。
//! だから距離についての 1 次の不等式は、切断の全部で成り立てば、どの距離でも成り立つ。成り立たない切断があれば、それに
//! 小さい距離を足したもの（違う点の距離は正）が反例になる

use super::Page;
use crate::functions::Func;
use crate::parser::{parse_with, BinOp, Expr, Rel};

/// 式の値: 切断の下の `d(a,b)` は 0 か 1
fn value(e: &Expr, d: &str, of: &dyn Fn(&str, &str) -> f64) -> Option<f64> {
    Some(match e {
        Expr::Num(v) => *v,
        Expr::Neg(a) => -value(a, d, of)?,
        Expr::Bin(BinOp::Add, a, b) => value(a, d, of)? + value(b, d, of)?,
        Expr::Bin(BinOp::Sub, a, b) => value(a, d, of)? - value(b, d, of)?,
        // 数の倍だけ（距離どうしの積は 1 次でない）
        Expr::Bin(BinOp::Mul, a, b) => match (&**a, &**b) {
            (Expr::Num(c), e) | (e, Expr::Num(c)) => c * value(e, d, of)?,
            _ => return None,
        },
        Expr::Apply { name, primes: 0, args } if name == d => match args.as_slice() {
            [Expr::Var(a), Expr::Var(b)] => of(a, b),
            _ => return None,
        },
        _ => return None,
    })
}

/// 行の両側と関係。絶対値だけの辺は、符号の両方に分ける
fn sides(e: &Expr) -> Vec<Expr> {
    match e {
        Expr::Call(Func::Abs, v) if v.len() == 1 => vec![v[0].clone(), Expr::Neg(Box::new(v[0].clone()))],
        e => vec![e.clone()],
    }
}

fn points(e: &Expr, d: &str, out: &mut Vec<String>) {
    let found = std::cell::RefCell::new(Vec::new());
    let _ = e.rewrite(&|x| {
        if let Expr::Apply { name, args, .. } = x {
            if name == d {
                for a in args {
                    if let Expr::Var(v) = a {
                        found.borrow_mut().push(v.clone());
                    }
                }
            }
        }
        None
    });
    for v in found.into_inner() {
        if !out.contains(&v) {
            out.push(v);
        }
    }
}

pub(super) fn read(p: &mut Page) {
    let word = |l: &String| l.split_once('は').filter(|(_, w)| ["距離", "距離関数", "計量"].contains(&w.trim().trim_end_matches('。'))).and_then(|(n, _)| super::name(n));
    let Some(d) = p.above().iter().find_map(word) else { return };
    if p.others().any(|l| l.split_once('=').is_some_and(|(h, _)| super::tight(h).starts_with(&format!("{d}(")))) || p.params.contains_key(&d) {
        return;
    }
    let signs = crate::views::set_of_sets::outside(&p.row, |c| "=<>≤≥".contains(c));
    let (rel, at, end) = match signs.as_slice() {
        [(k, '=')] => (Rel::Eq, *k, k + 1),
        [(k, '≤')] => (Rel::Le, *k, k + '≤'.len_utf8()),
        [(k, '≥')] => (Rel::Ge, *k, k + '≥'.len_utf8()),
        [(k, '<'), (j, '=')] if *j == k + 1 => (Rel::Le, *k, j + 1),
        [(k, '>'), (j, '=')] if *j == k + 1 => (Rel::Ge, *k, j + 1),
        _ => return,
    };
    let names = [d.clone()];
    let (Ok(l), Ok(r)) = (parse_with(&p.row[..at], &names), parse_with(&p.row[end..], &names)) else { return };
    let (small, large) = if rel == Rel::Ge { (r, l) } else { (l, r) };
    let mut names = Vec::new();
    points(&small, &d, &mut names);
    points(&large, &d, &mut names);
    if names.is_empty() || names.len() > 4 {
        return;
    }
    // 大きいほうの絶対値は、分けられない（|a| ≥ b は「または」）
    if matches!(large, Expr::Call(Func::Abs, _)) {
        return;
    }
    let left = sides(&small);
    for cut in 0..1u32 << (names.len() - 1) {
        let side = |n: &str| names.iter().position(|v| v == n).map_or(0, |k| cut >> k & 1);
        let of = |a: &str, b: &str| f64::from(side(a) != side(b));
        let Some(y) = value(&large, &d, &of) else { return };
        for x in &left {
            let Some(x) = value(x, &d, &of) else { return };
            // 定数の項のある文は、倍にすると変わるので、値の小さいもの・大きいものの両方が要る。ここでは読まない
            let none = |_: &str, _: &str| 0.0;
            if value(&large, &d, &none) != Some(0.0) || value(&small_of(&small), &d, &none).is_none_or(|v| v != 0.0) {
                return;
            }
            if if rel == Rel::Eq { x != y } else { x > y } {
                let pairs: Vec<String> = (0..names.len()).flat_map(|i| (i + 1..names.len()).map(move |j| (i, j))).map(|(i, j)| {
                    let far = of(&names[i], &names[j]) == 1.0;
                    format!("{d}({}, {}) = {}", names[i], names[j], if far { "1" } else { "0.01" })
                }).collect();
                p.answer(format!("成り立たない（偽）。反例: {}（同じ点どうしの距離は 0）", pairs.join("、")));
                return;
            }
        }
    }
    p.answer(format!("成り立つ（真）。どの距離 {d} でも（対称・三角不等式・{d}(x, x) = 0 から出ます。点が {} 個なので、点を 2 組に分けた距離の全部で確かめれば足ります）", names.len()));
}

fn small_of(e: &Expr) -> Expr {
    sides(e).remove(0)
}
