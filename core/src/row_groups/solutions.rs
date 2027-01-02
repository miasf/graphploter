//! 微分方程式・初期条件の行の下に書いた、解の式 $y=3e^{x^2}$・$N(t)=N_0e^{-kt}$・$y=C_1e^{2x}+C_2e^{3x}$。
//!
//! 解の式を関数の定義の行にして、上の方程式と条件を 1 行ずつ今までの段に聞く（どれも「一覧の y はこの方程式の解か」「y(0)=3 か」と答える行）。
//! 1 つでも偽なら偽、全部が真なら真。どちらとも言えない行があれば、何も言わない

use super::{ask, single, squeezed, Group, Told};
use crate::generic::Scan;
use crate::parser::Tok;

/// 行が関数 `f` の導関数を使っているか（$y'$・$\frac{dN}{dt}$・$\frac{d^2x}{dt^2}$）
fn differentiates(row: &str, f: &str) -> bool {
    let Some(s) = Scan::new(row) else { return false };
    (0..s.len_tokens()).any(|k| {
        if !matches!(s.tok(k), Some(Tok::Var(n)) if n == f) {
            return false;
        }
        let before = squeezed(&s.chars(0, s.start(k)));
        let operator = before.rfind("@diff(").is_some_and(|at| before[at..].find(')') == Some(before.len() - at - 1));
        operator || s.tok(k + 1) == Some(&Tok::Prime) && s.tok(s.after_primes(k)) != Some(&Tok::LParen) || s.tok(k + 1) == Some(&Tok::Prime) && !at_number(&s, s.after_primes(k))
    })
}

/// 括弧の中が数だけの $y'(0)$
fn at_number(s: &Scan, open: usize) -> bool {
    s.close(open).is_some_and(|end| super::number(&s.chars(s.end(open), s.start(end))).is_some())
}

/// 左辺 $y$・$y(x)$・$N(t)$ の、名前と変数
fn head(left: &str) -> Option<(String, Option<String>)> {
    if let Some(n) = single(left) {
        return Some((n, None));
    }
    let t = left.trim();
    let (n, rest) = t.split_once('(')?;
    Some((single(n)?, Some(single(rest.strip_suffix(')')?)?)))
}

pub(super) fn read(group: &Group) -> Option<Told> {
    let (left, body) = group.row.split_once('=').filter(|(_, r)| !r.contains(['=', '<', '>', '≤', '≥', '⦃', '⟦', '∈']))?;
    let (f, variable) = head(left)?;
    let equations: Vec<&String> = group.above.iter().filter(|l| l.contains('=') && differentiates(l, &f)).collect();
    if equations.is_empty() || differentiates(body, &f) || super::names(body).contains(&f) {
        return None;
    }
    // 変数を書かない y=… は、微分する変数で
    let variable = variable.unwrap_or_else(|| {
        let from = |l: &&String| squeezed(l).split_once("@diff(").and_then(|(_, r)| r.split([',', ')']).next().map(String::from)).filter(|v| single(v).is_some());
        equations.iter().find_map(from).unwrap_or_else(|| "x".into())
    });
    let conditions: Vec<&String> = group.above.iter().filter(|l| l.contains('=') && !differentiates(l, &f) && super::names(l).contains(&f)).collect();
    let mut lines: Vec<String> = group.lines.iter().filter(|l| !l.split_once('=').and_then(|(h, _)| head(h)).is_some_and(|h| h.0 == f)).cloned().collect();
    let word = crate::generic::body::written(&f);
    lines.push(format!("{word}({variable})={}", body.trim()));
    let mut open = false;
    for (rows, what) in [(&equations, "微分方程式"), (&conditions, "初期条件")] {
        for row in rows {
            match ask(&lines, row, group.params, group.space).and_then(|s| s.truth) {
                Some(true) => {}
                Some(false) => return Some(Told::new(false, format!("上の行の{what}を満たしません（偽）"))),
                None => open = true,
            }
        }
    }
    (!open).then(|| Told::new(true, if conditions.is_empty() { "上の行の微分方程式を満たします（真）".into() } else { "上の行の微分方程式と初期条件を満たします（真）".into() }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equations_and_conditions() {
        for t in ["y'=2xy", "y''+4y=0", "@diff(x) y =2x", "x @diff(x,2) y +y=0", "y'(x)=y(x)"] {
            assert!(differentiates(t, "y"), "{t}");
        }
        for t in ["y(0)=3", "y'(0)=2", "y'(pi/2)=1", "y=x^(2)", "@diff(x) u =y"] {
            assert!(!differentiates(t, "y"), "{t}");
        }
        assert_eq!(head("N(t)"), Some(("N".into(), Some("t".into()))));
        assert_eq!(head(" y "), Some(("y".into(), None)));
    }
}
