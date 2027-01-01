//! 行で決めた有限群・剰余環の元の文: $G=S_3$、$a,b\in G$ の下の $ab=ba$、$R=\mathbb Z/2\mathbb Z$、$a,b\in R$ の下の $(a+b)^2=a^2+b^2$。
//!
//! 「$a,b\in G$」の行は、どの元でもという意味なので、`∀a∈S_3 ∀b∈S_3 (条件 ⇒ この行)` に直して、後の段といつもの判定に渡す
//! （積と和を、数の積と和で計算しない）。$a\in S_3$・$a\in\mathbb Z/5\mathbb Z$ のように、集合をそのまま書いた行も読む。
//!
//! 読むのは、宣言した文字と単位元 e・数・四則と累乗だけの等式の文。ほかの文字・関数・言葉のある行は、今までの道が読む。
//! 決めていない群・環の元は [`super::any_group`]・[`super::any_ring`]

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::Tok;

/// 有限群・剰余環の書き方か: `S_3`・`A_(4)`・`D_4`・`V_4`・`Q_8`・`{frak_S}_3`・`ℤ/6ℤ`・`(ℤ/5ℤ)^(×)`
fn finite(r: &str) -> bool {
    let r = r.replace(' ', "");
    let number = |t: &str| !t.is_empty() && t.bytes().all(|c| c.is_ascii_digit());
    let plain = |t: &str| t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(t).to_string();
    if let Some((head, n)) = r.split_once('_').filter(|_| !r.starts_with('{')).or_else(|| r.split_once("}_")) {
        return ["S", "A", "D", "V", "Q", "{frak_S", "{frak_A"].contains(&head) && number(&plain(n));
    }
    let r = r.strip_suffix("^(×)").map_or(r.clone(), plain);
    r.strip_prefix("ℤ/").and_then(|t| t.strip_suffix('ℤ')).is_some_and(number)
}

/// 宣言の行 `a,b∈G` の、文字・集合の書き方・その中身 `S_3`
struct Declared<'a> {
    names: Vec<&'a str>,
    place: &'a str,
    inside: String,
}

fn members<'a>(line: &'a str, sheet: &Sheet) -> Option<Declared<'a>> {
    let (l, r) = line.split_once('∈')?;
    let names: Vec<&str> = l.split(',').map(str::trim).collect();
    if !names.iter().all(|n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(*n, "e" | "i")) {
        return None;
    }
    let place = r.trim();
    let named = || sheet.lines.iter().filter_map(|o| o.split_once('=')).find(|(h, v)| place.len() == 1 && h.trim() == place && finite(v)).map(|x| x.1.trim().to_string());
    let inside = if finite(place) { place.to_string() } else { named()? };
    Some(Declared { names, place, inside })
}

/// 元の文字の等式の文なら、その文字
fn letters(t: &str) -> Option<Vec<String>> {
    if !t.contains(['=', '≠']) || !t.chars().all(|c| c.is_ascii_alphanumeric() || " +-*^()=≠∧∨⇒⇔".contains(c)) || t.contains("==") {
        return None;
    }
    let s = Scan::new(t)?;
    let mut out = Vec::new();
    for k in 0..s.len_tokens() {
        match s.tok(k)? {
            Tok::Var(v) if v.len() == 1 && v.starts_with(|c: char| c.is_ascii_lowercase()) => out.push(v.clone()),
            Tok::Var(_) => return None,
            _ => {}
        }
    }
    Some(out)
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let own = letters(t).filter(|v| !v.is_empty())?;
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    let above: Vec<&str> = sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
    let declared: Vec<Declared> = above.iter().filter_map(|l| members(l, sheet)).collect();
    let home = |n: &str| declared.iter().rev().find(|d| d.names.contains(&n));
    let given = |n: &str| home(n).is_some() && !sheet.params.contains_key(n);
    if !own.iter().all(|n| given(n)) {
        return None;
    }
    // 同じ文字の条件の行。読めない条件があれば、答えない
    let mut all = own;
    let mut used: Vec<&str> = Vec::new();
    while let Some(row) = above.iter().find(|r| !used.contains(r) && members(r, sheet).is_none() && all.iter().any(|n| crate::generic::uses(r, n))) {
        let more = letters(row).filter(|v| v.iter().all(|n| given(n)))?;
        used.push(row);
        all.extend(more);
    }
    all.sort();
    all.dedup();
    let claim = if used.is_empty() { t.to_string() } else { format!("({})⇒({t})", used.iter().map(|r| format!("({r})")).collect::<Vec<_>>().join("∧")) };
    // 1 文字だけの宣言 a∈G は「選んだ元」でもあり、∀ の a にその元が入ってしまうので、一覧に無い字に替える
    let single = |n: &str| home(n).is_some_and(|d| d.names.len() == 1);
    let mut free = "bcdghkpqrsuvmnlxyz".chars().map(String::from).filter(|c| !sheet.params.contains_key(c) && !all.contains(c) && !sheet.lines.iter().any(|l| crate::generic::uses(l, c)));
    let mut text = claim;
    let mut heads = String::new();
    for n in &all {
        let inside = &home(n)?.inside;
        let name = if single(n) { free.next()? } else { n.clone() };
        if name != *n {
            text = renamed(&text, n, &name)?;
            notes.push(format!("答えの文では、{n} を {name} と書きました"));
        }
        heads += &format!("@forall({name}∈{inside}) ");
    }
    let places: Vec<&str> = all.iter().filter_map(|n| home(n)).fold(Vec::new(), |mut v, d| {
        if !v.contains(&d.place) {
            v.push(d.place);
        }
        v
    });
    let count = match used.len() {
        0 => String::new(),
        1 => "。上の行を条件にしました".into(),
        n => format!("。上の {n} 行を条件にしました"),
    };
    notes.push(format!("{} のどの元 {} でもと読みました{count}", places.join("・"), all.join("、")));
    Some(heads + &text)
}

/// 文の中の文字 `n` を `to` に
fn renamed(text: &str, n: &str, to: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in (0..s.len_tokens()).filter(|k| matches!(s.tok(*k), Some(Tok::Var(v)) if v == n)) {
        out += &s.chars(from, s.start(k));
        out += to;
        from = s.end(k);
    }
    out += &s.chars(from, s.len());
    Some(out)
}
