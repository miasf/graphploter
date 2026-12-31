//! 有限個の和・積の中に、その番号で決まる範囲の積・和が入った等式 $\sum_{i=0}^2\prod_{j\ne i}\frac{x-j}{i-j}=1$（ラグランジュ補間）を、
//! 外の番号について書き並べた文に。中の範囲 $j\ne i$ は番号ごとに違うので、外の番号を文字のまま残すと、どの式とも比べられない。
//!
//! 範囲の書かれていない $j\ne i$ の $j$ は、外の番号と同じ範囲を動く（[`crate::expand::same_range`]）。外の番号の端が数のときだけ

use crate::eval::Params;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel};

/// 書き並べる項の数の上限
const TERMS: i64 = 12;
/// 答えの注
pub(super) const WHY: &str = "有限個の和・積を、番号ごとの項に書き並べて比べました";

/// 番号 `v` で範囲の決まる和・積が中にあるか
fn depends(e: &Expr, v: &str) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        if let Expr::Op { op, args } = x {
            if let ("sumset" | "prodset", Some(cond @ Expr::Cond(_))) = (op.as_str(), args.get(1)) {
                hit.set(hit.get() || cond.uses_var(v));
            }
        }
        None
    });
    hit.get()
}

/// 1 つの和・積 `Binder` を書き並べた式
fn listed(e: &Expr, params: &Params) -> Option<Expr> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    let ("sum" | "prod", [lo, hi]) = (op.as_str(), args.as_slice()) else { return None };
    if !depends(body, var) {
        return None;
    }
    let whole = |e: &Expr| match e {
        Expr::Num(v) => Some(*v),
        Expr::Var(n) => params.get(n).filter(|c| c.im == 0.0).map(|c| c.re),
        _ => None,
    }
    .filter(|v| v.fract() == 0.0 && v.abs() < 1e6)
    .map(|v| v as i64);
    let (lo, hi) = (whole(lo)?, whole(hi)?);
    if hi < lo || hi - lo >= TERMS {
        return None;
    }
    let num = |k: i64| Expr::Num(k as f64);
    let range = Formula::Chain(Chain { exprs: vec![num(lo), Expr::Var(var.clone()), num(hi)], rels: vec![Rel::Le, Rel::Le], pos: vec![0; 3] });
    let body = crate::expand::same_range(var, &range, body).unwrap_or_else(|| (**body).clone());
    let join = if op == "sum" { BinOp::Add } else { BinOp::Mul };
    (lo..=hi).map(|k| crate::bound::put(&body, var, &num(k))).reduce(|a, b| Expr::Bin(join, Box::new(a), Box::new(b)))
}

/// 書き並べる和・積のある文を、書き並べた文に
pub(super) fn opened(f: &Formula, params: &Params) -> Option<Formula> {
    let hit = std::cell::Cell::new(false);
    let g = f.rewrite_exprs(&|e| {
        let out = listed(e, params);
        hit.set(hit.get() || out.is_some());
        out
    });
    hit.get().then_some(g)
}
