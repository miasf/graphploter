//! 成分を決めていないテンソル・場・形式の公式の行を、答えに替える（計算は [`crate::any_tensor`]）。
//!
//! ほかの段は、番号の文字を数・虚数単位と、`R_(ijkl)` を数列と読むので、いちばん先に読む（`generic::install` の頭）。自分の行でなければ何もしない

use crate::any_tensor::judge;
use crate::derivatives::{answer, answered, Answer};
use crate::eval::Params;

/// 読む行の長さの上限（長い並びの行は、字句に分けずに帰る）
const LONGEST: usize = 2_000;

/// 番号の無い、累乗のある式 $A^n\vec v=\lambda^n\vec v$・$z^{ab}=z^az^b$ か（右上の文字は、番号でなく累乗の指数）。
/// ギリシャ文字の番号 $T^{\mu\nu}$・共変微分・リー微分・右下の番号のある式は、テンソルの式
fn powers(own: &str) -> bool {
    // 1 の冪根 ζ_n^n
    if own.contains("{zeta}_(") || own.contains("{zeta}_n") {
        return true;
    }
    let tensor = own.contains("_(") || own.contains(['∇', '∂', '∧', '⊗']) || ["@d", "@bdiff", "{cal_"].iter().any(|w| own.contains(w));
    let raised: Vec<&str> = own.match_indices("^(").map(|(k, _)| own[k + 2..].split(')').next().unwrap_or_default().trim()).collect();
    let short = |t: &str| !t.is_empty() && t.split_whitespace().all(|w| w.chars().all(|c| c.is_ascii_lowercase()) && crate::views::choice::greek(w) == w);
    !tensor && raised.iter().any(|t| short(t)) && !raised.iter().any(|t| t.split_whitespace().any(|w| crate::views::choice::greek(w) != w))
}

/// 上の行の条件の下での、番号も微分も無い行列の式 $\det(B-\lambda E)=\det(A-\lambda E)$ か（E・I は単位行列。行列の段が読む）
fn matrices(own: &str) -> bool {
    !own.contains("_(") && !own.contains(['∇', '∂', '∧', '⊗']) && (["@det", "det", "@tr", "@rank"].iter().any(|w| own.contains(w)) || own.contains("abs(") && !own.contains("{vec_"))
}

/// これから読む行 `rows` を直す。`src` は式の一覧（読む行の自分も入っていることがある）。全部の行に答えたかを返す
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> bool {
    let lines: Vec<&str> = src.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let mut whole = !rows.is_empty();
    for row in rows.iter_mut() {
        let own = row.trim().to_string();
        // 複素数と決まる z_1・z_2（letter_kinds.rs）の 1 は、テンソルの番号ではない
        if own.len() > LONGEST || crate::letter_kinds::speaks_complex(&own) || powers(&own) || !own.contains(['=', '∈']) || answered(&own).is_some() {
            whole = false;
            continue;
        }
        // 上の行だけが条件になる
        let above = lines.iter().position(|l| *l == own).map_or(&lines[..], |k| &lines[..k]);
        let Some(told) = judge(&own, above, &|n| params.contains_key(n)) else {
            whole = false;
            continue;
        };
        if told.kind.contains("（偽）") && told.kind.contains("上の行の条件の下で") && matrices(&own) {
            whole = false;
            continue;
        }
        *row = answer(Answer { kind: told.kind, latex: String::new() });
        told.notes.iter().for_each(|n| super::tell(row, n));
        super::depends(row, told.names);
    }
    whole
}
