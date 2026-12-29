//! 0 か 1 の乱数の排他的論理和 $Z=X\oplus Y$（命令 `@xorof(X,Y)`）。
//!
//! 文の `X⊕Y` を、どちらかに決めた乱数があるときだけ命令に直す（[`opened`]。ほかの ⊕ は、論理式・直和のまま）。
//! 値は、どちらも 0 か 1 のときに限り $|X-Y|$。±1 などの値の乱数では、同じ記号でも値の決め方が決まらないので断る

use super::expect::{atoms_of, nodes};
use super::*;

/// `⊕` の左右を命令に入れた文。直す所が無ければ `None`
pub(super) fn opened(text: &str, claims: &crate::views::Claims) -> Option<String> {
    if !text.contains('⊕') || claims.is_empty() {
        return None;
    }
    let mut c: Vec<char> = text.chars().collect();
    let mut changed = false;
    let mut from = 0;
    while let Some(at) = (from..c.len()).find(|k| c[*k] == '⊕') {
        let stop = |x: char| matches!(x, '+' | '-' | '=' | ',' | ';' | '<' | '>' | '≤' | '≥' | '≠' | '∣' | '∧' | '∨' | '⇒' | '⇔' | '⟂' | '∈' | '∼');
        let mut depth = 0;
        let mut a = at;
        while a > 0 {
            match c[a - 1] {
                ')' | ']' | '}' => depth += 1,
                '(' | '[' | '{' if depth == 0 => break,
                '(' | '[' | '{' => depth -= 1,
                x if depth == 0 && stop(x) => break,
                _ => {}
            }
            a -= 1;
        }
        let mut b = at + 1;
        while b < c.len() {
            match c[b] {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' if depth == 0 => break,
                ')' | ']' | '}' => depth -= 1,
                x if depth == 0 && (stop(x) || x == '⊕') => break,
                _ => {}
            }
            b += 1;
        }
        let part = |r: std::ops::Range<usize>| c[r].iter().collect::<String>().trim().to_string();
        let (left, right) = (part(a..at), part(at + 1..b));
        let random = |t: &str| crate::parser::tokenize(t).is_ok_and(|v| v.iter().any(|t| matches!(&t.tok, Tok::Var(v) if random_claim(claims, v))));
        if left.is_empty() || right.is_empty() || !(random(&left) || random(&right)) {
            from = at + 1;
            continue;
        }
        let call: Vec<char> = format!(" @xorof({left},{right})").chars().collect();
        from = a;
        c.splice(a..b, call);
        changed = true;
    }
    changed.then(|| c.into_iter().collect())
}

/// 取りうる値がどれも 0 か 1 か。違えば、その値
fn other_value(e: &Expr, params: &Params) -> Result<Option<f64>, String> {
    let fine = |v: f64| v == 0.0 || v == 1.0;
    if let Some(v) = constant(e, params) {
        return Ok((!fine(v)).then_some(v));
    }
    let unknown = || "⊕（排他的論理和）は、値が 0 か 1 だけと分かる乱数で使えます（X ∼ {0, 1}・X ∼ Ber(p) など）".to_string();
    let own = nodes(e).ok_or_else(unknown)?;
    let lists: Vec<Vec<(f64, f64)>> = own.iter().map(atoms_of).collect::<Option<_>>().ok_or_else(unknown)?;
    let size = lists.iter().map(Vec::len).fold(1, usize::saturating_mul);
    if size > 65_536 {
        return Err(unknown());
    }
    let names: Vec<String> = (0..own.len()).map(|k| format!("#bit{k}")).collect();
    let body = e.rewrite(&|n: &Expr| own.iter().position(|m| m == n).map(|k| Expr::Var(names[k].clone())));
    let prog = Program::compile_with(&body, &names.iter().map(String::as_str).collect::<Vec<_>>(), params)?;
    let mut step = 1;
    let columns: Vec<Vec<f64>> = lists
        .iter()
        .map(|l| {
            let c = (0..size).map(|k| l[k / step % l.len()].0).collect();
            step *= l.len();
            c
        })
        .collect();
    let mut out = vec![0.0; size];
    prog.eval_batch_real(&columns.iter().map(Vec::as_slice).collect::<Vec<_>>(), &mut out);
    Ok(out.into_iter().find(|v| !fine(*v)))
}

/// `@xorof(X,Y)`: 0 か 1 の値の排他的論理和
pub(crate) fn xor(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [a, b] = args else { return Err("⊕ は、2 つの間に書いてください".into()) };
    for e in [a, b] {
        // どの標本を見ているときも、取りうる値の全部で確かめる
        let whole = all(|| x.scalar(e))?;
        if let Some(v) = other_value(&whole, x.params)? {
            return Err(format!("⊕（排他的論理和）は、値が 0 か 1 の乱数で使えます（値 {} を取る量があります。±1 の値なら、積 XY が同じ役目をします）", short(v)));
        }
    }
    Ok(Val::S(call(Func::Abs, vec![sub(x.scalar(a)?, x.scalar(b)?)])))
}
