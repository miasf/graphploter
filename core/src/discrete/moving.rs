//! 式の中で動く文字（値を決める文字ではないもの）: 番号の条件で書いた Σ・Π の番号と、媒介変数で書いた経路の t。
//! 決めていない文字の入った等式の答えが、「どの t でも」とこれらの文字を数えないように

use crate::parser::Expr;
use std::cell::RefCell;

/// `e` の中で動く文字
pub(crate) fn letters(e: &Expr) -> Vec<String> {
    let found = RefCell::new(Vec::new());
    let _ = e.rewrite(&|x| {
        let Expr::Op { op, args } = x else { return None };
        match (op.as_str(), args.as_slice()) {
            // $\sum_{\zeta^5=1}\zeta$ の ζ
            ("sumset" | "prodset", [index, ..]) => index.collect_vars(&mut found.borrow_mut()),
            // `@intset(e^(it),0<=t<=pi; {absd_z})` の t
            ("intset", [point, Expr::Op { op: range, args: ends }, ..]) if range.starts_with("rel:") && !matches!(point, Expr::Var(_)) => {
                if let [_, Expr::Var(t), _] = ends.as_slice() {
                    found.borrow_mut().push(t.clone());
                }
            }
            // 番号つきの関数 $f_{a,1}(2)$ の名前 f
            (crate::parser::INDEXED, [Expr::Var(f), ..]) => found.borrow_mut().push(f.clone()),
            _ => {}
        }
        None
    });
    found.into_inner()
}
