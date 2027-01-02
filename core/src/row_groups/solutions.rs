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

/// $\frac{d^2x}{dt^2}$ を $x''$ に（変数が解の式と同じとき。今までの段は、2 階の `@diff(t,2) x` を上の行の式に開かないことがある）
fn primed(row: &str, f: &str, variable: &str) -> String {
    let word = crate::generic::body::written(f);
    let mut out = row.to_string();
    for k in 1..=4 {
        let op = if k == 1 { format!("@diff({variable})") } else { format!("@diff({variable},{k})") };
        for gap in [" ", ""] {
            let from = format!("{op}{gap}{word}");
            let mut at = 0;
            while let Some(p) = out[at..].find(&from).map(|p| p + at) {
                at = p + from.len();
                if out[at..].starts_with(|c: char| c.is_alphanumeric() || "_'(".contains(c)) {
                    continue;
                }
                let to = format!("{word}{}", "'".repeat(k));
                out.replace_range(p..at, &to);
                at = p + to.len();
            }
        }
    }
    out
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
    // 残りの行は、式の文字の決め方 ω=√(k/m) か条件 ω²=k/m・k>0
    let rest: Vec<&String> = group.above.iter().filter(|l| !equations.contains(l) && !conditions.contains(l)).collect();
    lines.extend(rest.iter().map(|l| l.to_string()));
    // 文字の条件の等式があれば、それを使わない「偽」は言えない
    let tied = rest.iter().any(|l| l.contains('=') && !l.contains(['<', '>']) && l.split_once('=').and_then(|(h, _)| single(h)).is_none());
    let mut open = false;
    for (rows, what) in [(&equations, "微分方程式"), (&conditions, "初期条件")] {
        for row in rows {
            let said = ask(&lines, &primed(row, &f, &variable), group.params, group.space);
            // m・g・k への条件: 方程式にもある文字だけの式なら、どの値でも成り立つのでなければ、解ではない（C_1 のような決める前の定数なら、何も言わない）
            let limited = said.as_ref().is_some_and(|s| s.truth.is_none() && s.text.contains("への条件です"))
                && super::names(body).iter().all(|n| *n == variable || n == "e" || equations.iter().any(|l| super::names(l).contains(n)));
            match if limited { Some(false) } else { said.and_then(|s| s.truth) } {
                Some(true) => {}
                Some(false) if tied => return None,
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
        assert_eq!(primed("m @diff(t,2) x =-kx", "x", "t"), "m x'' =-kx");
        assert_eq!(primed("@diff(t) xy = @diff(t) x", "x", "t"), "@diff(t) xy = x'");
        assert_eq!(head("N(t)"), Some(("N".into(), Some("t".into()))));
        assert_eq!(head(" y "), Some(("y".into(), None)));
    }
}
