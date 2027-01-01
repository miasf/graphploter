//! 図を描いた行に、図の種類は変えずに足す注（[`crate::high_rows::settle`] が、答えの出た行ごとに呼ぶ）。
//!
//! | 行 | 注 |
//! |---|---|
//! | $2\sin x\ge1\ (0\le x\le2\pi)$ | この範囲の解 |
//! | $\log_3x^2=2\log_3x\Leftrightarrow x\ne0$ | 両側を満たす $x$ が同じか |
//! | $F(x)=\int_0^x\sin t\,dt$ の下の $F(x)=1-\cos x$ | 上の行の $F$ と同じか |
//! | 3 辺を決めた $\triangle ABC$ の下の $A=120^\circ$ | 上の行で決まる三角形で成り立つか |
//!
//! 描くたびに通るので、どれも字の並びを見てすぐ帰る

use super::{equivalences, ranged_inequalities, triangle_values};
use crate::eval::Params;

pub(crate) fn notes(source: &str, params: &Params) {
    let line = source.trim();
    if line.len() > 300 || !line.contains(['=', '<', '>']) {
        return;
    }
    let found = if line.contains(['⇔', '⇒']) {
        let told = crate::expand::kind_label().is_some_and(|k| k.contains(['真', '偽'])) || crate::expand::noted(&|n| n.contains(['真', '偽']));
        if told { None } else { equivalences::note(line, params) }
    } else if line.contains(['<', '>']) {
        line.contains(',').then(|| ranged_inequalities::note(line, params)).flatten()
    } else {
        let told = crate::expand::noted(&|n| n.contains(['真', '偽']));
        let logs = || ["log", "ln", "("].iter().any(|w| line.contains(w)).then(|| equivalences::logarithms(line, params)).flatten();
        triangle(line, params).or_else(|| same_integral(line, params)).or_else(|| if told { None } else { logs() })
    };
    if let Some(n) = found {
        crate::expand::add_note(&n);
    }
}

/// 上の行で $F(x)=\int_0^x\sin t\,dt$ と決めた $F$ の、2 つ目の式 $F(x)=1-\cos x$
fn same_integral(line: &str, params: &Params) -> Option<String> {
    let (name, args) = crate::parser::definition_head(line)?;
    let [x] = args.as_slice() else { return None };
    let others = crate::high_rows::others(line);
    let mut rows = others.iter().filter(|l| crate::parser::definition_head(l).is_some_and(|h| h.0 == name && h.1 == args));
    let first = rows.next().filter(|_| rows.next().is_none())?;
    let (a, b) = (first.split_once('=')?.1, line.split_once('=')?.1);
    if !a.contains("@int(") && !b.contains("@int(") || params.contains_key(x) || [a, b].iter().any(|t| t.contains(['⦃', ';', '<', '>', ',']) && !t.contains("@int(")) {
        return None;
    }
    let names = crate::expand::names();
    let term = |t: &str| crate::exact::term_in(&crate::parser::parse_with(t, &names).ok()?, params, std::slice::from_ref(x));
    let gap = crate::exact::term::sub(term(a)?, term(b)?);
    let mut used = Vec::new();
    crate::exact::solve::collect_syms(&gap, &mut used);
    if used.iter().any(|v| v != x) {
        return None;
    }
    let head = format!("{}({})", crate::expand::screen_name(&name), crate::expand::screen_name(x));
    if gap.is_zero() || crate::discrete::letters::vanishes(&gap, std::slice::from_ref(x)) {
        return Some(format!("上の行の {head} と、どの {x} でも同じ（真）"));
    }
    // 値のはっきり違う点があるときだけ
    [1, 2].into_iter().find_map(|k| {
        let at = crate::exact::diff::subst_checked(&gap, x, &crate::exact::term::Term::int(k)).ok()?;
        let d = crate::exact::solve::approx(&at).filter(|d| d.abs() > 1e-6)?;
        Some(format!("上の行の {head} とは違う（偽）。反例: {x} = {k} で差 {}", crate::critical::num_text(d)))
    })
}

fn triangle(line: &str, params: &Params) -> Option<String> {
    // 辺・角の 1 文字を決める行だけ（ほかの主張は [`triangle_values::read`]）
    let head = line.split_once('=')?.0.trim();
    if head.len() != 1 || !"abcABCRSr".contains(head) {
        return None;
    }
    let others = crate::high_rows::others(line);
    others.iter().any(|l| l.starts_with('△')).then_some(())?;
    let above: Vec<&str> = others.iter().map(String::as_str).collect();
    triangle_values::note(line, &above, params)
}
