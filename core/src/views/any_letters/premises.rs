//! 上の行を条件にした、中身を決めていない集合・写像の文: $A\subset B$ の下の $A\cap B=A$・$A\cap B=\emptyset$ の下の $|A\cup B|=|A|+|B|$・
//! $A\cap B=A\cap C,\ A\cup B=A\cup C$ の下の $B=C$。
//!
//! 文字でつながる上の行を「かつ」で結び、「上の行 ⇒ この行」を、いつもの判定（[`super::row`]・`unnamed_sets.rs`）に渡す。
//!
//! - 条件になる行は、決めていない集合の間の関係 $\subset,=,\ne$ と所属 $x\in A$ だけ。名前を決める行 $C=A\cup B$・$A=\{1,2\}$ は条件でない
//! - この行も $B\subset C$ のような短い関係なら、次の行の条件のつもりかもしれないので、上の行から真と言えるときだけ答える
//! - 条件があるのに決められないときは、条件を見ない「偽」を出さずに、決められないと答える

use std::cell::RefCell;

use super::super::{unnamed_sets, Row, Shaped};
use crate::scene::Scene;

thread_local! {
    /// 定義を入れる前の、上の行の関係（番号つきの名前 $A_1\subset A_2$ のある一覧では、関係の行は定義の一覧に残らない）
    static ABOVE: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// 定義を入れる前の一覧 `src` から、読む行より上の関係の行を覚える
pub(crate) fn remember(src: &str, rows: &[String]) {
    let own = rows.first().map(|r| r.trim()).unwrap_or_default();
    let found: Vec<String> = if src.contains(['⊂', '⊆', '⊃', '⊇', '∅', '=', '∈', '∉', '≠']) { src.lines().map(str::trim).take_while(|l| *l != own).map(spelt).filter(|l| premise(l)).collect() } else { Vec::new() };
    ABOVE.with(|a| *a.borrow_mut() = found);
}

/// 集合の文に使う字だけの行か
fn plain(line: &str) -> bool {
    let mut t = line.to_string();
    for w in ["@interior", "@cl", "conj", "{cal_P}", "{Omega}", "^(c)", "^(°)", "^(-1)", "abs", "{count}", "<=", ">="] {
        t = t.replace(w, " ");
    }
    t.contains(|c: char| c.is_ascii_uppercase()) && t.chars().all(|c| c.is_ascii_alphanumeric() || " _(),∪∩∖△ᶜ∅×∈∉⊆⊂⊈⊄⊇⊃⊊⊋=≠<>+-⇒⇔∧∨¬∂°∘".contains(c))
}

/// 文の大文字の名前（番号つき `A_1` も）
fn names(line: &str) -> Vec<String> {
    let c: Vec<char> = line.replace("{cal_P}", "").chars().collect();
    let mut out: Vec<String> = Vec::new();
    for k in (0..c.len()).filter(|k| c[*k].is_ascii_uppercase() && (*k == 0 || !c[k - 1].is_ascii_alphanumeric() && c[k - 1] != '_')) {
        let digits: String = if c.get(k + 1) == Some(&'_') { c[k + 2..].iter().filter(|x| **x != '(').take_while(|x| x.is_ascii_digit()).collect() } else { String::new() };
        let n = if digits.is_empty() { c[k].to_string() } else { format!("{}_{digits}", c[k]) };
        if !out.contains(&n) {
            out.push(n);
        }
    }
    out
}

/// 定義の一覧では番号つきの名前が `A1` なので、行と同じ `A_1` に
fn spelt(line: &str) -> String {
    let mut out = String::new();
    let mut last = ' ';
    // A_(1) も A_1 に
    let line = (0..10).fold(line.to_string(), |t, k| t.replace(&format!("_({k})"), &format!("_{k}")));
    for c in line.chars() {
        if c.is_ascii_digit() && last.is_ascii_uppercase() {
            out.push('_');
        }
        out.push(c);
        last = c;
    }
    out
}

/// 括弧の外の関係の字で分けた両側。関係が 1 つでなければ None
fn sides(line: &str) -> Option<(&str, char, &str)> {
    let mut depth = 0;
    let mut found = None;
    for (at, c) in line.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            '⇒' | '⇔' | '∧' | '∨' | '¬' | ',' if depth == 0 => return None,
            '⊂' | '⊆' | '⊃' | '⊇' | '⊊' | '⊋' | '=' | '≠' | '∈' | '∉' if depth == 0 => {
                if found.is_some() {
                    return None;
                }
                found = Some((at, c));
            }
            _ => {}
        }
    }
    found.map(|(at, c)| (line[..at].trim(), c, line[at + c.len_utf8()..].trim()))
}

/// 1 つの名前か ∅ だけか
fn single(t: &str) -> bool {
    t == "∅" || names(t).first().is_some_and(|n| n == &t.replace(['(', ')'], ""))
}

/// 条件になる行か。名前を決める行（$C=\dots$）・個数の式は違う
fn premise(line: &str) -> bool {
    if !plain(line) || line.contains("abs") || line.contains("{count}") || line.replace("^(-1)", "").contains(['<', '>', '+', '-']) {
        return false;
    }
    match sides(line) {
        // R = R⁻¹ は、R を決める行でない
        Some((l, '=', r)) => !single(l) || names(r).iter().any(|n| n == l) && r != l,
        Some((l, '∈' | '∉', r)) => l.len() == 1 && l.starts_with(|c: char| c.is_ascii_lowercase()) && !r.is_empty(),
        Some((l, _, r)) => !l.is_empty() && !r.is_empty(),
        None => false,
    }
}

/// 条件のつもりかもしれない、短い関係か（$A\subset B$・$A\cap B=\emptyset$・$B=C$・$x\in A$）
fn short(line: &str) -> bool {
    match sides(line) {
        Some((l, '=' | '≠', r)) => single(l) && single(r) || r == "∅",
        Some((l, '∈' | '∉', r)) => l.len() == 1 && single(r),
        Some((l, _, r)) => single(l) && single(r),
        None => false,
    }
}

/// 上の行を条件にした答え。条件が無い・この行の話でないなら None
pub(super) fn row(row: &Row) -> Result<Option<Shaped>, String> {
    let s = row.source;
    if !s.contains(['∪', '∩', '∖', '△', '⊂', '⊆', '⊃', '⊇', '=', '≠', '<', '>', '∈', '∉']) || !plain(s) {
        return Ok(None);
    }
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    let end = lines.iter().position(|l| *l == s).unwrap_or(lines.len());
    let settled = |n: &str| row.params.contains_key(n) || crate::expand::is_defined(n) || lines.iter().any(|l| *l != s && unnamed_sets::settles(l, n));
    let mut letters = names(s);
    if letters.is_empty() || letters.iter().any(|n| settled(n)) {
        return Ok(None);
    }
    let mut spelt: Vec<String> = lines[..end].iter().map(|l| spelt(l)).collect();
    for l in ABOVE.with(|a| a.borrow().clone()) {
        if !spelt.contains(&l) && l != s {
            spelt.push(l);
        }
    }
    let rows: Vec<&str> = spelt.iter().map(String::as_str).filter(|l| premise(l) && names(l).iter().all(|n| !settled(n))).collect();
    let mut used = vec![false; rows.len()];
    while let Some(k) = (0..rows.len()).find(|&k| !used[k] && names(rows[k]).iter().any(|n| letters.contains(n))) {
        used[k] = true;
        letters.extend(names(rows[k]));
    }
    let given: Vec<&str> = rows.iter().zip(&used).filter(|(_, u)| **u).map(|(r, _)| *r).collect();
    if given.is_empty() {
        return Ok(None);
    }
    let text = format!("{}⇒({s})", given.iter().map(|g| format!("({g})")).collect::<Vec<_>>().join("∧"));
    let whole = Row { source: &text, draw: false, ..*row };
    let scene = match super::free(&whole)? {
        Shaped::Scene(s) => Some(s),
        _ => match unnamed_sets::row(&whole) {
            Ok(Shaped::Scene(s)) => Some(s),
            _ => None,
        },
    };
    let count = if given.len() == 1 { "上の行を条件にしました".to_string() } else { format!("上の {} 行を条件にしました", given.len()) };
    let told = scene.filter(|s| s.kind.starts_with("成り立つ（真）") || s.kind.starts_with("成り立たない（偽）"));
    Ok(match told {
        Some(mut scene) => {
            if short(s) && !scene.kind.starts_with("成り立つ（真）") {
                return Ok(None);
            }
            scene.notes.insert(0, count);
            Some(Shaped::Scene(scene))
        }
        None if short(s) => None,
        // 条件を見ない答えが「偽」なら、それは言わない
        None => {
            let alone = match super::free(row)? {
                Shaped::Scene(s) => Some(s.kind),
                _ => match unnamed_sets::row(&Row { draw: false, ..*row }) {
                    Ok(Shaped::Scene(s)) => Some(s.kind),
                    _ => None,
                },
            };
            alone.filter(|k| k.starts_with("成り立たない（偽）")).map(|_| {
                let mut out = Scene::new("真か偽か、この方法では決められません".to_string());
                out.note(count);
                Shaped::Scene(out)
            })
        }
    })
}
