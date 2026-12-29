//! 名前の値の大きさを、値を求めて調べる（`S=QK^(T)`・`(R,U)=polar(F)`。成分 $S_{ij}$・$R_{12}$ の番号の範囲に使う）

use std::collections::BTreeSet;

use crate::eval::Params;
use crate::expand::linalg::Mat;
use crate::expand::{Defs, Expander, Val};
use crate::parser::Expr;

/// 行 `lines` の定義の下での、名前 `names` の値の行と列の数（数・関数・読めないものは入れない）
pub(crate) fn of_names(lines: &[String], names: &BTreeSet<String>, params: &Params) -> Vec<(String, (usize, usize))> {
    crate::expand::isolated(|| {
        let _defs = crate::expand::install(Defs::parse(&lines.join("\n"), params));
        let defs = crate::expand::current_defs();
        let mut x = Expander::new(&defs, params);
        names
            .iter()
            .filter_map(|n| match x.val(&Expr::Var(n.clone())).ok()? {
                Val::S(v) => Mat::of(&v).map(|m| (n.clone(), (m.rows, m.cols))).filter(|(_, (r, c))| r * c > 1),
                Val::Fn { .. } => None,
            })
            .collect()
    })
}
