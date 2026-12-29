//! 番号の範囲を書いていないべき級数 $\sum_n\frac{(x-1)^n}{3^n}$ を、$\sum_{n=0}^\infty$ と読む。
//!
//! - べき級数だけ: 中身に、番号の冪で、底に番号でも数でもない文字のある所（$x^n$・$(z-a)^{2n}$）が要る。成分の番号の縮約 $\sum_kP_kQ_{kj}$ は
//!   前の段（[`super::contracted`]・[`super::components`]）が先に読む。添字 $a_n$ のある級数は、始まりの番号が分からないので読まない
//! - 始まりは 0。番号だけの分母が $n=0$ で 0 になる（$\frac{x^n}n$）なら 1。読んだ範囲は行の注に書く
//! - 収束する範囲は、始まりの番号によらない。値はよるので、注に書く

use super::{Read, Sheet};
use crate::parser::{BinOp, Expr};

const HEAD: &str = "@sumset(";

/// 番号の冪で、底に決めていない文字のある所があるか
fn power(body: &Expr, n: &str, sheet: &Sheet) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = body.rewrite(&|e| {
        if let Expr::Bin(BinOp::Pow, base, up) = e {
            let mut names = Vec::new();
            base.collect_vars(&mut names);
            let free = names.iter().any(|v| v != n && !sheet.params.contains_key(v));
            found.set(found.get() || up.uses_var(n) && !base.uses_var(n) && free);
        }
        None
    });
    found.get()
}

/// 番号だけの分母が、番号 0 で 0 になるか
fn starts_late(body: &Expr, n: &str, sheet: &Sheet) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = body.rewrite(&|e| {
        if let Expr::Bin(BinOp::Div, _, below) = e {
            let zero = below.uses_var(n) && {
                let at = below.substitute(&|v| (v == n).then_some(Expr::Num(0.0)));
                crate::expand::expand(&at, sheet.params).ok().and_then(|e| crate::eval::Program::compile_with(&e, &[], sheet.params).ok()).is_some_and(|p| {
                    let mut out = [f64::NAN];
                    p.eval_batch_real(&[], &mut out);
                    out[0] == 0.0
                })
            };
            found.set(found.get() || zero);
        }
        None
    });
    found.get()
}

/// 和の中身の文: 囲みの閉じる所・等号などの関係・「が収束」の手前まで
fn summand(rest: &str) -> &str {
    let mut depth = 0i32;
    for (at, c) in rest.char_indices() {
        match c {
            '(' | '[' | '⟦' | '⦃' => depth += 1,
            ')' | ']' | '⟧' | '⦄' => depth -= 1,
            '=' | '<' | '>' | '≠' | '≤' | '≥' | ',' | '∈' | '∧' | '∨' | '⇒' | '⇔' | 'が' | 'は' if depth == 0 => return &rest[..at],
            _ if depth == 0 && rest[at..].starts_with("converges") => return &rest[..at],
            _ => {}
        }
        if depth < 0 {
            return &rest[..at];
        }
    }
    rest
}

/// `n; ⊤) 中身…` の、番号・始まり・括弧の後ろの文
fn series<'l>(rest: &'l str, sheet: &Sheet) -> Option<(String, i64, &'l str)> {
    let (inside, after) = rest.split_once(')')?;
    let (n, range) = inside.split_once(';')?;
    let body = summand(after);
    if range.trim() != "⊤" || body.contains(HEAD) || body.contains("_(") || body.contains(['⟦', '⦃']) {
        return None;
    }
    let n = n.trim();
    let Ok(Expr::Binder { op, var, body: inner, .. }) = crate::parser::parse(&format!("@sum({n},0,∞){body}")) else { return None };
    (op == "sum" && power(&inner, &var, sheet)).then(|| (n.to_string(), i64::from(starts_late(&inner, &var, sheet)), after))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let (mut out, mut left, mut changed) = (String::new(), line, false);
    while let Some(at) = left.find(HEAD) {
        let rest = &left[at + HEAD.len()..];
        out.push_str(&left[..at]);
        left = match series(rest, sheet) {
            Some((n, from, after)) => {
                let note = format!("{n} の範囲が書かれていないので、Σ は {n} = {from} から ∞ までと読みました（収束する範囲は、始まりの番号によりません）");
                if !notes.contains(&note) {
                    notes.push(note);
                }
                out.push_str(&format!("@sum({n},{from},∞)"));
                changed = true;
                after
            }
            None => {
                out.push_str(HEAD);
                rest
            }
        };
    }
    out.push_str(left);
    Ok(changed.then_some(out))
}
