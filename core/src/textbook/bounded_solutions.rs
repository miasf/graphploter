//! 0 以上の整数の組の、1 次方程式の解の個数 $|\{(a,b,c)\in\mathbb N_0^3\mid a+2b+3c=6\}|=7$（分割数・硬貨の問題）。
//!
//! 係数がどれも 1 以上の整数なら、どの成分も右辺以下なので、動く範囲 $\mathbb N_0$ を $\{0,\dots,6\}$ に縮めて、有限集合として数える。
//! $\mathbb N$ も同じ。右辺が集合の文字を使わない式なら、スライダーのままでよい

use super::{Read, Sheet};
use crate::parser::{BinOp, Chain, Expr, Formula, Rel};
use crate::views::set_of_sets::{bare, matching, split};

/// 1 次式 `e` の、`names` の係数（ほかの項は無い）。足し算と、正の整数の倍だけ
fn weights(e: &Expr, names: &[&str], out: &mut [f64]) -> Option<()> {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            weights(a, names, out)?;
            weights(b, names, out)
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let (Expr::Num(c), Expr::Var(v)) = (&**a, &**b) else { return None };
            (c.fract() == 0.0 && *c >= 1.0).then_some(())?;
            out[names.iter().position(|n| n == v)?] += c;
            Some(())
        }
        Expr::Var(v) => {
            out[names.iter().position(|n| n == v)?] += 1.0;
            Some(())
        }
        _ => None,
    }
}

/// 集合の中身 `(a,b,c)∣((a,b,c)∈ℕ^(3))∧(a+2b+3c=6)` の、範囲を縮めたもの
fn shrunk(inner: &str) -> Option<String> {
    let [point, cond] = split(inner, |c| c == '∣')[..] else { return None };
    let names: Vec<&str> = split(bare_tuple(point)?, |c| c == ',');
    let parts = split(cond, |c| c == '∧');
    let (at, open) = parts.iter().enumerate().find_map(|(k, p)| {
        let (l, r) = bare(p).split_once('∈')?;
        let r = r.trim();
        // ℕ^2 は、画面が ℕ×ℕ に開く
        let from = if r.starts_with("(ℤ∩[0,∞))^(") { "0" } else if r.starts_with("ℕ^(") || r.split('×').all(|f| f.trim() == "ℕ") { "1" } else { return None };
        (l.trim() == point.trim()).then_some((k, from))
    })?;
    // 文字の全部に正の係数のある 1 次式が、決まった数に等しい（か、以下）
    let end = parts.iter().find_map(|p| {
        let Ok(Formula::Chain(Chain { exprs, rels, .. })) = crate::parser::parse_formula(bare(p), &crate::expand::names()) else { return None };
        let ([l, r], [rel]) = (exprs.as_slice(), rels.as_slice()) else { return None };
        let (sum, _, right) = match rel {
            Rel::Eq | Rel::Le | Rel::Lt => (l, r, 1),
            Rel::Ge | Rel::Gt => (r, l, 0),
        };
        let mut w = vec![0.0; names.len()];
        weights(sum, &names, &mut w)?;
        let sides = split(bare(p), |c| "=≤<≥>".contains(c));
        let text = sides.get(right).filter(|_| sides.len() == 2)?.trim_start_matches('=').trim();
        let far = if right == 1 { r } else { l };
        (w.iter().all(|c| *c >= 1.0) && !names.iter().any(|n| far.uses_var(n))).then(|| text.to_string())
    })?;
    let mut parts: Vec<String> = parts.iter().map(|p| p.trim().to_string()).collect();
    parts[at] = format!("({}∈(ℤ∩[{open},{end}])^({}))", point.trim(), names.len());
    Some(format!("{}∣{}", point.trim(), parts.join("∧")))
}

/// `(a,b,c)` の中身
fn bare_tuple(point: &str) -> Option<&str> {
    let p = point.trim();
    (p.starts_with('(') && matching(p) == Some(p.len() - 1)).then(|| &p[1..p.len() - 1])
}

pub(super) fn read(line: &str, _: &Sheet, _: &mut Vec<String>) -> Read {
    if !(line.contains("abs(") || line.contains("{count}")) || !(line.contains("∈(ℤ∩[0,∞))^(") || line.contains("∈ℕ^(") || line.contains("∈ℕ×ℕ")) {
        return Ok(None);
    }
    let (mut out, mut rest, mut hit) = (String::new(), line, false);
    while let Some(k) = rest.find('⦃') {
        let Some(end) = matching(&rest[k..]).map(|e| k + e) else { break };
        let open = k + '⦃'.len_utf8();
        out.push_str(&rest[..open]);
        match shrunk(&rest[open..end]) {
            Some(new) => {
                out.push_str(&new);
                hit = true;
            }
            None => out.push_str(&rest[open..end]),
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    Ok(hit.then_some(out))
}
