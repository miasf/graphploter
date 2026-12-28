//! 番号の最大・最小の値 `@indexmax(k,1,n) 項`・`@indexmin(k,1,n) 項`（`textbook/contracted.rs` が $\max_kP_kQ_{kj}$ などから作る）。
//!
//! 番号ごとの項を並べて、大きい（小さい）ものを取る。範囲を集合で書く `@max(k∈ℤ∩[1,n])` と違って集合の記号が無いので、組や行列の成分に並べても、
//! 区間・集合の行と取り違えない。
//!
//! - 項の $+\infty$（通れない所の費用）は、最小には関わらない。全部が $+\infty$ なら、答えも $+\infty$
//! - 番号が 1 つも無ければ、値なし（誤り）

use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::groebner::Rat;
use crate::parser::{BinOp, Expr};

pub(crate) const MOST: &str = "indexmax";
pub(crate) const LEAST: &str = "indexmin";

pub(crate) fn is_name(op: &str) -> bool {
    op == MOST || op == LEAST
}

/// 値が ±∞ に決まる式か（$c+\infty$ も）
fn endless(e: &Expr) -> Option<i32> {
    match e {
        Expr::Neg(a) => endless(a).map(|s| -s),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (a, b) = (endless(a), endless(b).map(|s| if *op == BinOp::Sub { -s } else { s }));
            match (a, b) {
                (Some(s), Some(t)) => (s == t).then_some(s),
                (s, t) => s.or(t),
            }
        }
        e => e.infinity_sign(),
    }
}

/// 2 つずつまとめる（項が多くても、式の入れ子が深くならないように）
fn joined(f: Func, items: &[Expr]) -> Expr {
    match items {
        [one] => one.clone(),
        _ => {
            let (a, b) = items.split_at(items.len() / 2);
            Expr::Call(f, vec![joined(f, a), joined(f, b)])
        }
    }
}

/// 引数 [文字, 下の端, 上の端, 項] の最大（`most`）・最小の式
pub(crate) fn extreme(x: &mut Expander, args: &[Expr], most: bool) -> Result<Expr, String> {
    let [Expr::Var(v), lo, hi, body] = args else { return Err("内部エラー: 番号の最大の形".into()) };
    let (lo, hi) = (x.integer(lo, "番号の下の端")?, x.integer(hi, "番号の上の端")?);
    if hi < lo {
        return Err(crate::textbook::contracted::nothing(most));
    }
    let mut items = Vec::new();
    let mut ends = 0;
    for k in lo..=hi {
        let e = x.scalar(&body.substitute(&|n: &str| (n == v).then_some(Expr::Num(k as f64))))?;
        if matches!(e, Expr::Matrix { .. } | Expr::Tuple(_)) {
            return Err(format!("{} の項が数でないので、大小を比べられません", if most { "max" } else { "min" }));
        }
        match endless(&e) {
            Some(s) if (s > 0) == most => return Ok(Expr::Num(f64::INFINITY * f64::from(s))),
            Some(_) => ends += 1,
            None => items.push(e),
        }
    }
    if items.is_empty() && ends > 0 {
        return Ok(Expr::Num(if most { f64::NEG_INFINITY } else { f64::INFINITY }));
    }
    // 全部が分数なら、答えの項だけにする
    let values: Option<Vec<Rat>> = items.iter().map(|e| crate::linalg::rational_value(e, x.params)).collect();
    if let Some(v) = values {
        let mut free = Vec::new();
        items.iter().for_each(|e| e.collect_vars(&mut free));
        free.retain(|n| x.params.contains_key(n));
        crate::expand::note_params(&free);
        // スライダーの入る項は、動かしたときに答えの項が替わるので、残しておく
        if free.is_empty() {
            let best = (0..v.len()).reduce(|a, b| if (v[b].0 > v[a].0) == most && v[b] != v[a] { b } else { a }).unwrap_or(0);
            return Ok(items.swap_remove(best));
        }
    }
    Ok(joined(if most { Func::Max } else { Func::Min }, &items))
}

pub(crate) fn indexmax(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    extreme(x, args, true).map(Val::S)
}

pub(crate) fn indexmin(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    extreme(x, args, false).map(Val::S)
}
