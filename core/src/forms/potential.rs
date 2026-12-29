//! 1 次形式の不定積分 $\int\omega=\{F\mid dF=\omega\}$ の口（読む側は [`crate::antiderivatives`]）。
//!
//! $F$ があるかは、完全形式かの調べ（[`super::closed`]）と同じ。$d\omega\ne0$ なら無い。$d\omega=0$ でも、穴を回る積分が 0 でなければ、
//! 係数の決まる所の全部では無い（$\frac{x\,dy-y\,dx}{x^2+y^2}$）

use super::closed::{Closed, Eta, Exact};
use super::{Book, Coord};
use crate::eval::Params;
use crate::exact::term::Term;
use crate::views::forms::{plain, term_words, value_words};

/// 1 次以上の微分形式か
pub(crate) fn is_form(text: &str, lines: &[&str], params: &Params) -> bool {
    Book::new(lines.to_vec(), params).is_form(text)
}

/// d の無い中身の、積む文字（1 つに決まるときだけ）と、引数を書かない関数 f を f(x) に直した中身
pub(crate) fn letter(body: &str, lines: &[&str], params: &Params) -> Option<(String, String)> {
    let book = Book::new(lines.to_vec(), params);
    let v = book.variable(body).ok()?;
    let t = super::Text::read(body)?;
    Some((v, book.coefficient(&t, 0, t.toks.len())))
}

/// 1 次形式が 1 変数の $f(x)\,dx$ なら、文字と係数。変数が 2 つ以上なら None、1 次形式でなければ理由。
/// $dx$ を 1 つだけ式に書いた $\int(2xy\,dx)$ は、$\int2xy\,dx$ と同じ（名前の形式 $\omega=2xy\,dx$ は、平面の 1 次形式）
pub(crate) fn single(text: &str, lines: &[&str], params: &Params) -> Result<Option<(String, String)>, String> {
    let book = Book::new(lines.to_vec(), params);
    let f = book.read(text)?;
    if f.degree != 1 || f.tensor || f.mixed {
        return Err(format!("範囲の無い積分 ∫ω は、dF = ω となる関数 F の集まりなので、ω は 1 次形式だけです（被積分形式は {} 次）", f.degree));
    }
    let mut used: Vec<Coord> = f.terms.iter().flat_map(|(k, c)| k.iter().cloned().chain(book.letters(c, 0))).collect();
    used.sort();
    used.dedup();
    let keys: Vec<(&Vec<Coord>, &String)> = f.terms.iter().collect();
    let [(key, c)] = keys[..] else { return Ok(None) };
    let written = super::Text::read(text).is_some_and(|t| (0..t.toks.len()).any(|k| t.var(k).is_some_and(|v| v == "d" || v == format!("d{}", key[0].name()))));
    Ok((used.len() == 1 || written).then(|| (key[0].name(), c.clone())))
}

/// 1 次形式に出る座標の名前（並びの順）
pub(crate) fn coordinates(text: &str, lines: &[&str], params: &Params) -> Vec<String> {
    let book = Book::new(lines.to_vec(), params);
    let Ok(f) = book.read(text) else { return Vec::new() };
    let mut used: Vec<Coord> = f.terms.iter().flat_map(|(k, c)| k.iter().cloned().chain(book.letters(c, 0))).collect();
    used.sort();
    used.dedup();
    used.iter().map(Coord::name).collect()
}

/// [`potential`] の答え
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Potential {
    /// $F$（$C=0$ の 1 つ）。無い・決められないなら None
    pub found: Option<Term>,
    /// 種類の文（あるときは空）
    pub why: String,
    pub notes: Vec<String>,
    /// 座標
    pub names: Vec<String>,
    /// 無いと示せたか
    pub none: bool,
}

/// $dF=\omega$ となる $F$ を、係数の決まる所の全部で探す（定義の表を入れてから呼ぶ）
pub(crate) fn potential(text: &str, lines: &[&str], params: &Params) -> Result<Potential, String> {
    let book = Book::new(lines.to_vec(), params);
    let f = book.read(text)?;
    let study = book.study(&f, None, true)?;
    let omega = "ω";
    let now = if study.now { book.when(text) } else { String::new() };
    let mut out = Potential { found: None, why: String::new(), notes: vec![format!("ω は被積分形式。範囲: {}", study.place)], names: study.names.clone(), none: false };
    match (&study.closed, &study.exact) {
        (Closed::No { shown, .. }, _) => {
            let d = plain(shown, false);
            let d = if d.chars().count() > 60 { "0 でない 2 次形式".into() } else { format!("{d}（0 でない）") };
            out.none = true;
            out.why = format!("そのような関数はありません。dF = {omega} なら d(dF) = 0 のはずですが、外微分 dω が {d}{now}");
        }
        (_, Exact::Yes(Eta::Found(items))) => match items.as_slice() {
            [] => out.found = Some(Term::zero()),
            [(key, t)] if key.is_empty() => out.found = Some(t.clone()),
            _ => out.why = "関数の形に書けません".into(),
        },
        (_, Exact::Yes(_)) => out.why = format!("dF = {omega} となる関数はありますが、式で書けません（穴の無い範囲で dω = 0）"),
        (_, Exact::Periods) => {
            let p = study.periods.iter().find(|p| p.value.as_ref().is_some_and(|t| !t.is_zero()));
            let turn = p.map_or(String::new(), |p| format!("{}のまわりの{} を 1 周した積分が {} で、0 になりません。", p.hole, p.path, p.value.as_ref().map(value_words).unwrap_or_default()));
            out.none = true;
            out.why = format!("範囲の全部では、そのような関数はありません。{turn}F があれば、1 周して同じ点に戻る積分は 0 です{now}");
            out.notes.push(format!("dω = 0 なので、穴のまわりを回れない範囲（右半平面 x > 0 など）に限れば、F があります"));
        }
        (_, Exact::Unknown(w)) => out.why = format!("dF = {omega} となる関数があるかは、決められません。{w}"),
        (_, Exact::NotClosed) => out.why = "そのような関数はありません".into(),
    }
    Ok(out)
}

/// 式の文
pub(crate) fn shown(t: &Term) -> String {
    crate::views::closed_forms::spaced(&term_words(t))
}
