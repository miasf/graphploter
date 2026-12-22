//! 量が近づく極限 $\lim_{q(X) \to q_0} E(X)$（文書 28 の 2.4・RL3・RL6）: どんな $\varepsilon$ にも、$|q(X) - q_0| < \delta$ なら
//! $|E(X) - L| < \varepsilon$ となる $\delta$ があること。$X$ は数・点・数列の番号・分割。
//!
//! 届く文（どれも、→ の左が式の極限 `@mlim((左),(近づく先)[,向き]) 中身`。解析器は [`crate::parser::PLIM`] の節にする）:
//!
//! - `@mlim((abs({Delta})),(0)) R(f,{Delta},{zeta})`（`@norm({Delta})`・`d({Delta})`・`@mesh(x)`（$\max_k\Delta x_k$）も。節の中では `mesh` の命令）
//! - `@mlim((a_(n)),(0)) (1+a_(n))^(1/a_(n))`・`@mlim((x^(2)+y^(2)),(0)) …`・`@mlim((@norm(x)),(∞)) …`
//!
//! 差し込み口は 3 つ: 行 [`row`]（パネル・絵を自分で出すとき。`views::SHAPES` の `netlimit`）、式の中の値 [`value`]、
//! 今までの道へ入る手前の [`blocked`]（分割の極限を、変数の決まらない極限と言わないため）。テストは `core/tests/view_netlimit.rs`

use crate::expand::Expander;
use crate::parser::{unroll_mlim, Expr, PLIM_PAIR};
use crate::views::{soon, Row, Shaped};

/// → の左の式の並び
fn lefts<'a>(var: &str, body: &'a Expr) -> &'a [Expr] {
    match unroll_mlim(var, body).1 {
        Expr::Op { op, args } if op == PLIM_PAIR => args.split_last().map_or(&[], |(_, l)| l),
        _ => &[],
    }
}

/// 分割の幅 $|\Delta|$ が近づく極限か
fn over_partitions(var: &str, body: &Expr) -> bool {
    lefts(var, body).iter().any(|l| matches!(l, Expr::Op { op, .. } if op == "mesh"))
}

/// 極限だけの行。中身は RL3（数・点・番号）・RL6（分割）。今は、どの行も今までの道
pub fn row(_: &Row) -> Result<Shaped, String> {
    Ok(Shaped::No)
}

/// 式の中の極限の値（`args` は [近づく先…, 向き]、`body` は [`PLIM_PAIR`] の節を包んだもの）。自分の形でなければ `None`
pub(crate) fn value(_: &mut Expander, _: &str, _: &[Expr], _: &Expr) -> Result<Option<Expr>, String> {
    Ok(None)
}

/// 今までの「→ の左が式の極限」へ入る手前: 分割の極限なら、まだ計算できないと言う
pub(crate) fn blocked(_: &mut Expander, var: &str, _: &[Expr], body: &Expr) -> Result<(), String> {
    if over_partitions(var, body) { Err(soon("分割の幅が 0 に近づく極限 lim_{|Δ|→0}")) } else { Ok(()) }
}
