//! 式を開く間に写されたリストを、1 つのリストとして数える。
//!
//! ∫₀^{[1,2]} x dx を積分の点の和に開くと、書いたリスト [1,2] が点の数だけ写される。出どころの無いリスト（[`crate::parser::Origin`]）は
//! 1 つずつ別に動くので、組み合わせが 2¹⁰⁰ 通りになって終わらない（答えも、下の端と上の端で違う数を入れたものになる）。
//! 開く前に、書いたリストの 1 つずつに番号の出どころを付けておけば、写しは番号どうしで動く。書いた 2 つのリスト [1,2]x+[1,2] は今までどおり 4 通り。

use crate::parser::Expr;

/// 出どころの印の頭（利用者の名前と重ならない）
const MARK: &str = "·";

/// 写しを作る演算子（束縛する変数のあるもの・微分など）の中に、出どころの無いリストがあれば、番号の出どころを付けた式
pub(super) fn numbered(e: &Expr) -> Option<Expr> {
    if !anonymous(e, false) {
        return None;
    }
    let k = std::cell::Cell::new(0);
    Some(e.rewrite(&|x| match x {
        Expr::List(items, None) => {
            k.set(k.get() + 1);
            Some(Expr::List(items.clone(), Some(format!("{MARK}{}", k.get()).into())))
        }
        _ => None,
    }))
}

/// 束縛する演算子の中に、出どころの無いリストがあるか
fn anonymous(e: &Expr, inside: bool) -> bool {
    let any = |v: &[Expr], inside| v.iter().any(|a| anonymous(a, inside));
    match e {
        Expr::List(_, from) => inside && from.is_none(),
        Expr::Neg(a) => anonymous(a, inside),
        Expr::Bin(_, a, b) => anonymous(a, inside) || anonymous(b, inside),
        Expr::Call(_, v) | Expr::Tuple(v) | Expr::Matrix { items: v, .. } | Expr::Apply { args: v, .. } | Expr::Op { args: v, .. } => any(v, inside),
        Expr::Index { index, .. } => anonymous(index, inside),
        Expr::Binder { args, body, .. } => any(args, true) || anonymous(body, true),
        _ => false,
    }
}

/// 開いた後の式の、1 回しか出てこない番号の印を外す（写されなかったリストは、今までと同じ節に）
pub(super) fn settled(e: Expr) -> Expr {
    let mut seen = std::collections::HashMap::new();
    crate::equation::map_lists(&e, &mut |items, from| {
        if let Some(n) = from.as_ref().filter(|n| n.starts_with(MARK)) {
            *seen.entry(n.clone()).or_insert(0) += 1;
        }
        Expr::List(items.clone(), from.clone())
    });
    crate::equation::map_lists(&e, &mut |items, from| Expr::List(items.clone(), from.clone().filter(|n| seen.get(n).is_none_or(|k| *k > 1))))
}
