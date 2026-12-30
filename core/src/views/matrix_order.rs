//! 行列の順序 $A\succ B$・$A\succeq B$ の、実数の小数では決められない所。
//!
//! - [`exact`]: 成分が根号・複素数の行列を、式のまま調べる。エルミート行列（$a_{ji}=\overline{a_{ij}}$）でなければ、順序は決まらない（偽とは言わない）
//! - [`chain`]: $2I\preceq A\preceq4I$ のように、順序の記号が 2 つ以上並ぶ行

use crate::eval::Params;
use crate::exact::matrix::EMat;
use crate::exact::term::{add, mul, neg, pow, Term};
use crate::exact::{ball, term_of};
use crate::functions::Func;
use crate::parser::Expr;

/// 対称・エルミートでない行列の順序の答え
pub(crate) const NOT_ORDERED: &str = "真偽が決まりません（対称行列ではないので、正定値の順序で比べられません）";

pub(crate) enum Order {
    Yes,
    /// 0 以下（半正定値の問いなら負）の向きがある
    No,
    /// エルミート行列でない
    Lopsided,
}

/// 0 か、正か負か
pub(crate) fn sign(t: &Term) -> Option<i32> {
    match ball::is_zero(t, &mut Vec::new())? {
        true => Some(0),
        false => {
            let (re, im) = ball::value(t, 64).ok()?.to_f64();
            (im.abs() <= 1e-12 * re.abs()).then_some(if re > 0.0 { 1 } else { -1 })
        }
    }
}

fn conjugate(t: &Term) -> Term {
    crate::exact::term::call(Func::Conj, vec![t.clone()])
}

/// 式 `d` の値の行列が正定値（`strict`）・半正定値か。成分に決まらない文字があれば None
pub(crate) fn exact(d: &Expr, strict: bool, params: &Params) -> Option<Order> {
    definite(EMat::of_term(&term_of(d, params)?)?, strict)
}

/// 数の行列が正定値（`strict`）・半正定値か
pub(crate) fn definite(m: EMat, strict: bool) -> Option<Order> {
    let n = m.rows;
    if n != m.cols || n < 2 || !m.a.iter().all(Term::is_number) {
        return None;
    }
    for i in 0..n {
        for j in 0..=i {
            if sign_zero(&add(vec![m.at(i, j).clone(), neg(conjugate(m.at(j, i)))]))? {
                continue;
            }
            return Some(Order::Lopsided);
        }
    }
    let mut a = m;
    for k in 0..n {
        let p = a.at(k, k).clone();
        match sign(&p)? {
            0 => {
                // 対角が 0 の半正定値の行列は、その行がすべて 0
                if strict {
                    return Some(Order::No);
                }
                for j in k + 1..n {
                    if !sign_zero(a.at(k, j))? {
                        return Some(Order::No);
                    }
                }
                continue;
            }
            s if s < 0 => return Some(Order::No),
            _ => {}
        }
        for i in k + 1..n {
            let f = mul(vec![a.at(i, k).clone(), pow(p.clone(), Term::int(-1))]);
            for j in k..n {
                a.a[i * n + j] = add(vec![a.at(i, j).clone(), neg(mul(vec![f.clone(), a.at(k, j).clone()]))]);
            }
        }
    }
    Some(Order::Yes)
}

fn sign_zero(t: &Term) -> Option<bool> {
    ball::is_zero(t, &mut Vec::new())
}

/// 成分が複素数の行列か（どちらの辺も、大きさは値から決まる）
pub(crate) fn complex(d: &Expr, params: &Params) -> bool {
    matches!(crate::expand::isolated(|| crate::expand::matrix_value(d, params)), Ok(Some((r, c, items))) if r == c && r > 1 && items.iter().any(crate::parser::uses_i))
}

/// エルミート行列（実数の固有値）の、最小の固有値（小数）。答えの理由に書く
pub(crate) fn least(d: &Expr, params: &Params) -> Option<f64> {
    let (n, _, items) = crate::expand::isolated(|| crate::expand::matrix_value(d, params)).ok()??;
    let z: Vec<(f64, f64)> = items
        .iter()
        .map(|e| {
            let p = crate::eval::Program::compile_with(e, &[], params).ok()?;
            let mut out = [num_complex::Complex64::default()];
            p.eval_batch(&[], &mut out);
            Some((out[0].re, out[0].im))
        })
        .collect::<Option<_>>()?;
    fieldnum::matrices::eigenvalues(n, &z)?.iter().map(|e| e.0).reduce(f64::min)
}

/// 順序の記号が 2 つ以上並ぶ行 $2I\preceq A\preceq4I$ を、隣どうしの順序に分けて答える。`one` は 1 つの順序の答え（種類の文）
pub(crate) fn chain(source: &str, one: &dyn Fn(&str) -> Option<Result<String, String>>) -> Option<Result<(), String>> {
    let mut depth = 0i32;
    let mut cuts: Vec<(usize, char)> = Vec::new();
    for (at, c) in source.char_indices() {
        match c {
            '(' | '[' | '⟦' | '{' | '⦃' => depth += 1,
            ')' | ']' | '⟧' | '}' | '⦄' => depth -= 1,
            '≻' | '≽' | '≺' | '≼' if depth == 0 => cuts.push((at, c)),
            '=' | '≠' | '<' | '>' | ',' | ';' | '∧' | '∨' | '⇒' | '⇔' | '∈' | '⊆' | '∣' | '¬' | ':' if depth == 0 => return None,
            _ => {}
        }
    }
    if cuts.len() < 2 {
        return None;
    }
    let mut parts = Vec::new();
    let mut from = 0;
    for (at, c) in &cuts {
        parts.push(source[from..*at].trim());
        from = at + c.len_utf8();
    }
    parts.push(source[from..].trim());
    if parts.iter().any(|p| p.is_empty()) {
        return None;
    }
    let mut answers = Vec::new();
    for (k, (_, c)) in cuts.iter().enumerate() {
        let link = format!("{}{c}{}", parts[k], parts[k + 1]);
        match one(&link)? {
            Ok(kind) => answers.push((link, kind)),
            Err(e) => return Some(Err(e)),
        }
    }
    // 1 つでも偽なら偽。真偽の決まらない所があれば、偽の所があっても、その所を言う
    let kind = match answers.iter().find(|(_, a)| !a.starts_with("成り立")).or_else(|| answers.iter().find(|(_, a)| a.starts_with("成り立たない"))) {
        Some((link, a)) => {
            let (head, why) = a.split_once('（').map_or((a.as_str(), ""), |(h, w)| (h, w));
            match a.strip_prefix("成り立たない（偽）") {
                Some(why) => format!("成り立たない（偽）（{} の所{}）", shown(link), if why.is_empty() { String::new() } else { format!(": {}", why.trim_start_matches('（').trim_end_matches('）')) }),
                None => format!("{head}（{} の所: {}", shown(link), why),
            }
        }
        None if answers.iter().any(|(_, a)| a.contains("数値で")) => "成り立つ（真）（数値で確かめた）".into(),
        None => "成り立つ（真）".into(),
    };
    crate::expand::set_kind(kind);
    Some(Ok(()))
}

/// 論理の文 $\neg(B\succeq0)$・$H\succ0\land\det H=3$ の中の、行列の順序。成分が複素数の行列の順序は、真偽を先に決めて 1 = 1・1 = 2 に置き換えた文。
/// 真偽の決まらない順序（対称でない行列）があれば、その説明（`Err`）。どちらも無ければ None（今までの道）
pub(crate) fn in_logic(source: &str, params: &Params) -> Option<Result<String, String>> {
    if !source.contains(['≻', '≽', '≺', '≼']) || !source.contains(['∧', '∨', '¬', '⇒', '⇔']) || source.contains(['∈', '∣', '⦃', ';', ':']) || source.contains("@forall") || source.contains("@exists") {
        return None;
    }
    let cs: Vec<char> = source.chars().collect();
    let edge = |c: char| "∧∨¬⇒⇐⇔⊕,".contains(c);
    let mut out = String::new();
    let mut from = 0;
    let mut hit = false;
    for at in 0..cs.len() {
        if !matches!(cs[at], '≻' | '≽' | '≺' | '≼') || at < from {
            continue;
        }
        // この順序の両辺（同じ深さの論理の記号か、外側の括弧まで）
        let mut depth = 0;
        let left = (0..at).rev().find(|k| {
            match cs[*k] {
                ')' | ']' | '⟧' => depth += 1,
                '(' | '[' | '⟦' => depth -= 1,
                c if depth == 0 && edge(c) => return true,
                _ => {}
            }
            depth < 0
        }).map_or(0, |k| k + 1);
        depth = 0;
        let right = (at..cs.len()).find(|k| {
            match cs[*k] {
                '(' | '[' | '⟦' => depth += 1,
                ')' | ']' | '⟧' => depth -= 1,
                c if depth == 0 && edge(c) => return true,
                _ => {}
            }
            depth < 0
        }).unwrap_or(cs.len());
        let link: String = cs[left..right].iter().collect::<String>().trim().to_string();
        let kind = crate::expand::isolated(|| super::matrix_rows::row(&link, params).and_then(Result::ok).and_then(|()| crate::expand::kind_label()))?;
        if kind.starts_with("真偽が決まりません") {
            return Some(Err(kind.replacen('（', &format!("（{} の所: ", shown(&link)), 1)));
        }
        let sides: Vec<&str> = link.split(['≻', '≽', '≺', '≼']).collect();
        let names = crate::expand::names();
        let whole = sides.iter().any(|t| crate::parser::parse_with(t, &names).is_ok_and(|e| complex(&e, params)));
        out.extend(&cs[from..left]);
        match (whole, kind.starts_with("成り立つ（真）"), kind.starts_with("成り立たない（偽）")) {
            (true, true, _) => out.push_str("1=1"),
            (true, _, true) => out.push_str("1=2"),
            (true, ..) => return Some(Err(kind)),
            _ => out.extend(&cs[left..right]),
        }
        hit |= whole;
        from = right;
    }
    out.extend(&cs[from..]);
    hit.then_some(Ok(out))
}

fn shown(t: &str) -> String {
    t.replace('≽', "⪰").replace('≼', "⪯").replace(' ', "").replace('-', "−")
}
