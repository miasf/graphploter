//! 宣言の、短い書き方を 1 つずつの文字に開く。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $Z\in\mathbb C^3$ | $(Z_1,Z_2,Z_3)\in\mathbb C^3$ |
//! | $\sum_{j=1}^3Z_j^2=1$ | $Z_1^2+Z_2^2+Z_3^2=1$ |
//! | $\lVert Z\rVert$・$\lvert Z\rvert$ | $\sqrt{\lvert Z_1\rvert^2+\cdots}$ |
//! | $(a,b,c,d,e,f)\in\mathbb R^6$ | 組に書いた $e$ は、ネイピア数でなく文字 |

use super::{base, squeezed, unmarked, unwrapped, Field};
use crate::eval::Params;
use crate::functions::Func;
use crate::generic::body::Scan;
use crate::parser::{Constant, Tok};

/// ベクトルの成分の数の上限（和を書き並べる長さ）
const MOST: usize = 100;

/// ベクトルの宣言 `Z∈ℂ^(n)` の、名前と成分の数
fn vector(line: &str, params: &Params) -> Option<(String, usize)> {
    let t = squeezed(unmarked(line).1);
    let (left, right) = t.split_once('∈')?;
    let mut c = left.chars();
    let name = c.next().filter(|c| c.is_ascii_alphabetic() && !matches!(c, 'x' | 'y' | 'z' | 'w' | 'e' | 'i'))?;
    let fields = base(right, params).filter(|f| c.next().is_none() && (2..=MOST).contains(&f.len()) && f.iter().all(|f| *f == Field::Complex))?;
    Some((name.to_string(), fields.len()))
}

/// 組の宣言 `(a,…,e,…)∈ℝ^(6)` に、文字 $e$ があるか
fn has_e(line: &str) -> bool {
    let t = squeezed(unmarked(line).1);
    t.split_once('∈').and_then(|(l, _)| unwrapped(l)).is_some_and(|inner| inner.contains(',') && inner.split(',').any(|n| n == "e"))
}

/// 文の字句を順に替える。`new` は、字句の番号 → （終わりの次の番号, 替えた文）
fn replaced(text: &str, new: impl Fn(&Scan, usize) -> Option<(usize, String)>) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from, mut k, mut any) = (String::new(), 0, 0, false);
    while k < s.len_tokens() {
        let Some((next, t)) = new(&s, k) else {
            k += 1;
            continue;
        };
        out += &s.chars(from, s.start(k));
        out += &t;
        from = s.end(next - 1);
        k = next;
        any = true;
    }
    any.then(|| out + &s.chars(from, s.len()))
}

/// 和 `@sum(j,a,b) 項` を書き並べる（項の中で、ベクトルの番号に j を使うとき）
fn unrolled(text: &str, vectors: &[(String, usize)]) -> Option<String> {
    let whole = |t: &str| t.trim().parse::<i64>().ok();
    replaced(text, |s, k| {
        if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "sum") {
            return None;
        }
        let close = s.close(k + 1)?;
        let args = s.arguments(k + 1, close);
        let [j, a, b] = args.as_slice() else { return None };
        let (a, b) = (whole(a)?, whole(b)?);
        ((0..MOST as i64).contains(&(b - a))).then_some(())?;
        let mut depth = 0i32;
        let end = (close + 1..s.len_tokens())
            .find(|&i| {
                let t = s.tok(i);
                depth += i32::from(matches!(t, Some(Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃'))));
                depth -= i32::from(matches!(t, Some(Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄'))));
                depth < 0 || depth == 0 && i > close + 1 && matches!(t, Some(Tok::Plus | Tok::Minus | Tok::Comma | Tok::Rel(_)))
            })
            .unwrap_or(s.len_tokens());
        let body = s.chars(s.start(close + 1), s.end(end - 1));
        let uses = Scan::new(&body)?;
        let named = |i: usize| matches!(uses.tok(i), Some(Tok::Var(v)) if vectors.iter().any(|x| x.0 == *v)) && uses.tok(i + 1) == Some(&Tok::Sub);
        (0..uses.len_tokens()).any(named).then_some(())?;
        let one = |n: i64| replaced(&body, |b, i| matches!(b.tok(i), Some(Tok::Var(v)) if v == j).then(|| (i + 1, if i > 1 && b.tok(i - 1) == Some(&Tok::LParen) && b.tok(i - 2) == Some(&Tok::Sub) { n.to_string() } else { format!("({n})") })));
        let terms: Option<Vec<String>> = (a..=b).map(|n| one(n).map(|t| format!("({t})"))).collect();
        Some((end, format!("({})", terms?.join("+"))))
    })
}

/// 成分 `Z_(k)`・大きさ `abs(Z)`・宣言の行
fn components(text: &str, vectors: &[(String, usize)]) -> Option<String> {
    let size = |s: &Scan, k: usize| if let Some(Tok::Var(v)) = s.tok(k) { vectors.iter().find(|x| x.0 == *v) } else { None };
    replaced(text, |s, k| {
        let norm = s.tok(k) == Some(&Tok::Func(Func::Abs)) || matches!(s.tok(k), Some(Tok::Op(o)) if o == "norm");
        if norm && s.tok(k + 1) == Some(&Tok::LParen) && s.tok(k + 3) == Some(&Tok::RParen) {
            let (z, n) = size(s, k + 2)?;
            return Some((k + 4, format!("sqrt({})", (1..=*n).map(|j| format!("abs({z}_{j})^(2)")).collect::<Vec<_>>().join("+"))));
        }
        let (z, n) = size(s, k)?;
        if s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) && s.tok(k + 4) == Some(&Tok::RParen) {
            let Some(Tok::Num(j)) = s.tok(k + 3) else { return None };
            return (j.fract() == 0.0 && (1.0..=*n as f64).contains(j)).then(|| (k + 5, format!(" {z}_{j} ")));
        }
        (s.tok(k + 1) == Some(&Tok::Sym('∈'))).then(|| (k + 1, format!("({})", (1..=*n).map(|j| format!("{z}_{j}")).collect::<Vec<_>>().join(","))))
    })
}

/// 一覧と行を開く。短い書き方の宣言が無ければ None
pub(super) fn open(src: &str, given: &[String], rows: &mut [String], params: &Params) -> Option<(String, Vec<String>)> {
    let lines = || src.lines().chain(given.iter().map(String::as_str)).filter(|l| l.contains('∈'));
    let vectors: Vec<(String, usize)> = lines().filter_map(|l| vector(l, params)).filter(|v| !params.contains_key(&v.0)).collect();
    let letter_e = lines().any(has_e);
    if vectors.is_empty() && !letter_e {
        return None;
    }
    let one = |text: &str| -> String {
        // 画面が付けた印は、そのまま
        let (mark, rest) = text.split_at(text.len() - unmarked(text).1.len());
        let mut t = rest.to_string();
        if !vectors.is_empty() {
            t = unrolled(&t, &vectors).unwrap_or(t);
            t = components(&t, &vectors).unwrap_or(t);
        }
        if letter_e {
            t = replaced(&t, |s, k| (s.tok(k) == Some(&Tok::Const(Constant::E))).then(|| (k + 1, " {e} ".into()))).unwrap_or(t);
        }
        format!("{mark}{t}")
    };
    if letter_e && rows.first().is_some_and(|r| !r.contains('∈') && one(r) != **r) {
        crate::expand::add_note("e は、組に宣言した文字と読みました（ネイピア数は exp(1) と書けます）");
    }
    rows.iter_mut().for_each(|r| *r = one(r));
    Some((src.lines().map(one).collect::<Vec<_>>().join("\n"), given.iter().map(|g| one(g)).collect()))
}
