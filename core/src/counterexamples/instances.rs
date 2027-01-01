//! 決めていない関数 $f$ の公式: 具体的な $f$ を 1 つ決めて、いつもの道で読み直す。
//!
//! 偽になる $f$ が 1 つあれば「どんな $f$ でも成り立つ等式」ではない。$f$ を決める方程式とも読めるので、偽とは言わず、
//! $\int_0^1f(x)\,dx=1$ のような行（`derivatives/any_function.rs`）と同じ「$f$ への条件」の文に、満たさない例を添える

use super::{Asked, Found};
use crate::equation::Space;
use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::Tok;

const BODIES: [&str; 3] = ["x+1", "x^(2)+1", "e^(x)"];

/// 引数を付けて書いてあるのに、どこでも決めていない関数
fn unknown(row: &str) -> Vec<String> {
    let Some(s) = Scan::new(row) else { return Vec::new() };
    let mut out: Vec<String> = (0..s.len_tokens())
        .filter(|k| s.tok(k + 1) == Some(&Tok::LParen))
        .filter_map(|k| if let Some(Tok::Var(n)) = s.tok(k) { Some(n.clone()) } else { None })
        .filter(|n| matches!(n.as_str(), "f" | "g" | "h" | "P" | "Q" | "R") && !crate::expand::is_defined(n))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// 行の種類の文
pub(super) fn kind(src: &str, row: &str, params: &Params, space: &Space) -> Option<String> {
    crate::expand::isolated(|| {
        let mut own = [row.to_string()];
        let _defs = crate::generic::install(src, &mut own, params).ok()?;
        let plot = crate::equation::compile_with(&own[0], params, space).ok()?;
        Some(crate::expand::kind_label().unwrap_or_else(|| plot.kind_label()))
    })
}

/// 段ごとの「今の行」の記録を、読んでいる行のものに戻す
pub(super) fn restored(asked: &Asked, params: &Params) {
    let mut own = [asked.row.clone()];
    crate::expand::isolated(|| drop(crate::generic::install(&asked.src, &mut own, params)));
}

pub(super) fn refuted(asked: &Asked, err: &str, params: &Params, space: &Space) -> Option<Found> {
    // 1 つの等式・不等式だけ。条件の式 f(1)=2 と分かれるように、極限・積分・和のある公式だけ
    let row = &asked.row;
    if !err.contains("決まっていません") || !["@int(", "@sum("].iter().any(|w| row.contains(w)) || row.contains(['⇒', '⇔', '∧', '∨', '\'']) || row.contains("^(-") && row.contains("f^(") {
        return None;
    }
    let lacking = unknown(row);
    let [f] = lacking.as_slice() else { return None };
    // 両辺に f があるか（片側だけなら、f を求める方程式かもしれない）
    let (l, r) = row.split_once('=').filter(|(_, r)| !r.contains('='))?;
    if ![l, r].iter().all(|t| crate::generic::uses(t, f)) || asked.above.iter().any(|t| crate::generic::uses(t, f)) {
        return None;
    }
    let found = BODIES.iter().find_map(|body| {
        let src = format!("{f}(x)={body}\n{}", asked.above.join("\n"));
        let said = kind(&src, row, params, space)?;
        said.starts_with("成り立たない（偽）").then(|| Found { kind: format!("{f} への条件です。どんな {f} でも成り立つ等式ではなく、この等式を満たす {f} だけで成り立ちます（満たさない例: {f}(x) = {}）", body.replace("^(2)", "²").replace("e^(x)", "eˣ")), used: Vec::new() })
    });
    restored(asked, params);
    found
}
