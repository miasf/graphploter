//! 太字・矢印の名前のベクトルの成分: $\vec a=(1,2,3)$ の行があるときの $a_1$・$a_i$ を、`{vec_a}_(1)`・`{vec_a}_(i)` と読む。
//!
//! 教科書では、ベクトル $\vec a$・$\mathbf a$ の成分を細字の $a_1,a_2,a_3$ と書く: $|\vec a|^2=a_1^2+a_2^2+a_3^2$・$\vec u\cdot\vec v=\sum_iu_iv_i$。
//!
//! - 細字の a を決めた行（a・$a_n$・$a_1$・a の関数）も、スライダー a・$a_1$ も無いときだけ。ベクトルを決める右辺そのものに $a_1$ があれば
//!   （$\vec a=(a_1,a_2)$）、$a_1$ は決めていない文字のまま
//! - 数字の番号は、書き並べた成分の数まで。座標の文字 x・y・z と、標準基底 e・時間 t・虚数 i は読まない（$x_1$ は座標、$e_1$ は基底ベクトル）

use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 成分と読まない文字
const APART: &[&str] = &["x", "y", "z", "w", "e", "t", "i"];

/// 成分を書き並べて決めたベクトル `{vec_a}=(1,2,3)` の、文字と成分の数
fn vector(line: &str) -> Option<(String, usize)> {
    let s = Scan::new(line)?;
    let Tok::Var(v) = s.tok(0)? else { return None };
    let letter = v.strip_prefix("vec_").filter(|a| a.chars().count() == 1 && !APART.contains(a))?;
    let whole = s.tok(1) == Some(&Tok::Rel(Rel::Eq)) && s.tok(2) == Some(&Tok::LParen) && s.close(2) == Some(s.len_tokens() - 1);
    let n = whole.then(|| s.arguments(2, s.len_tokens() - 1).len())?;
    (n >= 2 && parts(&s, letter).is_empty()).then(|| (letter.to_string(), n))
}

/// 成分の番号
enum Part {
    /// 数字の番号 $a_2$
    Number(usize),
    /// 式の番号 $a_{i+1}$（括弧から後ろは、書いたまま）
    Written,
}

/// 文の中の `a_2`・`a_(i)` の、字句の位置と番号
fn parts(s: &Scan, letter: &str) -> Vec<(usize, Part)> {
    (0..s.len_tokens())
        .filter_map(|k| {
            let Tok::Var(v) = s.tok(k)? else { return None };
            if v == letter && s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) {
                return Some((k, Part::Written));
            }
            let (head, digits) = crate::expand::split_subscript(v)?;
            (head == letter).then(|| digits.parse().ok()).flatten().map(|n| (k, Part::Number(n)))
        })
        .collect()
}

/// 行の頭が、細字の文字そのもの・関数・数列を決めているか（$a_2=2$ は、成分についての主張）
fn settles(line: &str, letter: &str) -> bool {
    let Some(s) = Scan::new(line) else { return false };
    if !matches!(s.tok(0), Some(Tok::Var(v)) if v == letter) {
        return false;
    }
    match s.tok(1) {
        Some(Tok::Rel(Rel::Eq) | Tok::Sym('∈')) => true,
        Some(Tok::LParen) => s.close(1).is_some_and(|c| s.tok(c + 1) == Some(&Tok::Rel(Rel::Eq))),
        Some(Tok::Sub) => s.close(2).is_some_and(|c| s.tok(c + 1) == Some(&Tok::Rel(Rel::Eq))),
        _ => false,
    }
}

fn rewritten(line: &str, vectors: &[(String, usize)]) -> Option<String> {
    if !line.contains('_') {
        return None;
    }
    let s = Scan::new(line)?;
    let mut at: Vec<(usize, String)> = Vec::new();
    for (letter, n) in vectors {
        let found = parts(&s, letter);
        // $c_1\vec a+c_2\vec b+c_3\vec c$ の c₁, c₂ は、$\vec c$ の成分でなく係数
        if found.iter().filter(|(k, _)| matches!(s.tok(k + 1), Some(Tok::Var(v)) if v.starts_with("vec_"))).count() > 1 {
            continue;
        }
        for (k, part) in found {
            match part {
                Part::Number(i) if (1..=*n).contains(&i) => at.push((k, format!("{{vec_{letter}}}_({i})"))),
                Part::Number(_) => {}
                Part::Written => at.push((k, format!("{{vec_{letter}}}"))),
            }
        }
    }
    if at.is_empty() {
        return None;
    }
    at.sort();
    let (mut out, mut from) = (String::new(), 0);
    for (k, text) in at {
        out += &s.chars(from, s.start(k));
        out += &text;
        from = s.end(k);
    }
    Some(out + &s.chars(from, s.len()))
}

/// 式の一覧の行 `src` と、これから読む行 `rows` を直す（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    if !src.contains("{vec_") {
        return None;
    }
    let lines: Vec<&str> = src.lines().collect();
    let mut vectors: Vec<(String, usize)> = lines.iter().filter_map(|l| vector(l)).collect();
    vectors.retain(|(a, _)| {
        let numbered = |k: &String| crate::expand::split_subscript(k).is_some_and(|(h, _)| h == a);
        !params.keys().any(|k| k == a || numbered(k)) && !lines.iter().any(|l| settles(l, a))
    });
    if vectors.is_empty() {
        return None;
    }
    let mut changed = false;
    let out: Vec<String> = lines.iter().map(|l| rewritten(l, &vectors).inspect(|_| changed = true).unwrap_or_else(|| l.to_string())).collect();
    for r in rows.iter_mut() {
        if let Some(t) = rewritten(r, &vectors) {
            *r = t;
        }
    }
    changed.then(|| out.join("\n"))
}
