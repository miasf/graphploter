//! 双対基底の 1 本 $b_1^*$ を関数として使う行（文書 37 の LN9）: `b_1^(∗)(3,1)`・`f=2b_1^(∗)-b_2^(∗)` の `b_1^(∗)` を、隠れた関数
//! `{dual_b1}(x,y)=1/2x+1/2y` に替える。替えた後は、ふつうの関数の定義として今までの道が読む。
//!
//! どの基底の双対かが決まるのは、式の一覧に
//! - 名前 $b_1$ を 1 番目に並べた基底 $\mathcal B=(b_1,b_2)$ があるとき
//! - $b_1$ は決めていないが、同じ字の大文字の基底 $\mathcal B=((1,1),(1,-1))$ があるとき
//!
//! だけ。ほかの $b_1^*$ は、今までの共役転置のまま。後ろに括弧の無いベクトルが続く $b_1^*b_2$ も、行と列の積（共役転置）のまま

use fieldnum::multilinear::Rat;

use super::rewrite::fraction;
use super::{named_text, plain, shown_name, tidy, Kind, Space, World};
use crate::eval::Params;
use crate::views::split_args;

const MARK: &str = "^(∗)";
const LETTERS: [&str; 8] = ["x", "y", "z", "p", "q", "r", "s", "t"];

/// 行の中の `b_1^(∗)`: 始まりと終わり（字の番号）・字・番号
fn found(cs: &[char], from: usize) -> Option<(usize, usize, char, usize)> {
    let mark: Vec<char> = MARK.chars().collect();
    (from..cs.len()).find_map(|k| {
        let c = cs[k];
        if !c.is_ascii_lowercase() || k > 0 && (cs[k - 1].is_alphabetic() && cs[k - 1].is_ascii_lowercase() && k > 1 && cs[k - 2] == '@' || matches!(cs[k - 1], '@' | '{' | '_')) || cs.get(k + 1) != Some(&'_') {
            return None;
        }
        let digits: String = cs[k + 2..].iter().take_while(|c| c.is_ascii_digit()).collect();
        let end = k + 2 + digits.len();
        (!digits.is_empty() && cs[end..].starts_with(&mark)).then(|| (k, end + mark.len(), c, digits.parse().unwrap_or(0)))
    })
}

pub(super) struct Duals {
    /// 隠れた関数の定義の行
    pub lines: Vec<String>,
    /// 読み方の注と、使った名前
    pub notes: Vec<String>,
    pub uses: Vec<String>,
}

/// 基底の名前と、その並びの文
fn basis_of(w: &World, letter: char, k: usize) -> Option<(String, usize)> {
    let own = format!("{letter}{k}");
    let lists = || {
        w.defs.iter().filter_map(|(n, d)| {
            let super::Def::Value(t) = d else { return None };
            let inner = t.trim().strip_prefix(['(', '['])?.strip_suffix([')', ']'])?;
            let items: Vec<String> = split_args(inner)?.into_iter().map(|a| a.text.trim().to_string()).collect();
            (items.len() > 1).then(|| (n.clone(), items))
        })
    };
    if w.constant(&own).is_some() {
        let mut at = lists().filter_map(|(n, items)| items.iter().position(|t| named_text(t).as_deref() == Some(&own)).map(|j| (n, j)));
        let first = at.next()?;
        return at.next().is_none().then_some(first);
    }
    let upper = letter.to_ascii_uppercase();
    let (n, items) = lists().find(|(n, _)| *n == format!("cal_{upper}") || *n == upper.to_string())?;
    // 組の並びだけ（点の並び [P,Q] や数の組 (1,2) は、基底ではない）
    (items.iter().all(|t| t.starts_with('(')) && (1..=items.len()).contains(&k)).then_some((n, k - 1))
}

/// 行 `rows` と一覧 `src` の `b_1^(∗)` を隠れた関数に替える。返すのは足す定義。双対基底の行が無ければ None
pub(super) fn open(src: &mut Vec<String>, rows: &mut [String], params: &Params) -> Result<Option<Duals>, String> {
    let any = |l: &String| l.contains(MARK) && found(&l.chars().collect::<Vec<_>>(), 0).is_some();
    if !src.iter().any(any) && !rows.iter().any(any) {
        return Ok(None);
    }
    let w = World::new(src.iter().chain(rows.iter()).map(|l| l.trim().to_string()).collect(), params);
    let mut out = Duals { lines: Vec::new(), notes: Vec::new(), uses: Vec::new() };
    let mut made: Vec<(String, usize)> = Vec::new();
    let mut put = |line: &str, own: bool| -> Result<Option<String>, String> {
        let mut cs: Vec<char> = line.trim().chars().collect();
        let (mut at, mut changed) = (0, false);
        while let Some((from, end, letter, k)) = found(&cs, at) {
            at = end;
            let next = cs[end..].iter().find(|c| **c != ' ');
            // b_1^* b_2 は、行と列の積
            if next.is_some_and(|c| c.is_alphabetic() || matches!(c, '{' | '⟦')) {
                continue;
            }
            let Some((name, j)) = basis_of(&w, letter, k) else { continue };
            let hidden = format!("{{dual_{letter}{k}}}");
            let n = match made.iter().find(|m| m.0 == hidden) {
                Some(m) => m.1,
                None => {
                    let one = match define(&w, &name, j, &hidden, letter, k) {
                        Ok(v) => v,
                        Err(e) if own => return Err(e),
                        Err(_) => continue,
                    };
                    out.lines.push(one.0);
                    out.notes.push(one.1);
                    out.uses.push(name.clone());
                    out.uses.extend(w.reach(&crate::views::written(&name)));
                    made.push((hidden.clone(), one.2));
                    one.2
                }
            };
            // その 1 本だけの行は、座標の式として描く
            let alone = from == 0 && end == cs.len();
            // b_1^*(v)=1 は、関数の定義でなく等式
            let head = from == 0 && cs[end..].iter().find(|c| **c != ' ') == Some(&'(');
            let new = if alone { format!("{hidden}({})", LETTERS[..n].join(",")) } else if head { format!("1{hidden}") } else { hidden };
            let new: Vec<char> = new.chars().collect();
            at = from + new.len();
            cs.splice(from..end, new);
            changed = true;
        }
        Ok(changed.then(|| cs.into_iter().collect()))
    };
    let mut changed = false;
    for l in src.iter_mut() {
        if let Some(t) = put(l, false)? {
            (*l, changed) = (t, true);
        }
    }
    for r in rows.iter_mut() {
        if let Some(t) = put(r, true)? {
            (*r, changed) = (t, true);
        }
    }
    src.extend(out.lines.iter().cloned());
    out.uses.sort();
    out.uses.dedup();
    Ok(changed.then_some(out))
}

/// 隠れた関数の定義の行・注・引数の数
fn define(w: &World, name: &str, j: usize, hidden: &str, letter: char, k: usize) -> Result<(String, String, usize), String> {
    let text = w.constant(name).unwrap_or_default();
    let inner = text.trim().strip_prefix(['(', '[']).and_then(|t| t.strip_suffix([')', ']'])).unwrap_or(&text).to_string();
    let shown = format!("{letter}{}*", "₀₁₂₃₄₅₆₇₈₉".chars().nth(k).map_or(k.to_string(), String::from));
    let s = w.space(&format!("@span({inner})"))?.ok_or_else(|| format!("{} を、基底の並びとして読めません", shown_name(name)))?;
    let Kind::Tuple(n) = s.kind else { return Err(format!("{shown} は、ℝⁿ の基底のときだけ関数として使えます")) };
    if n > LETTERS.len() {
        return Err(super::BIG.into());
    }
    let b = w.basis(&crate::views::written(name), s.field, &s.kind)?;
    let rows = super::read::big(fieldnum::subspace::dual_basis(&s.field, &b))?.filter(|_| Space::is_whole(&s));
    let row = rows.ok_or_else(|| format!("{} は {} の基底ではないので、{shown} は決まりません", plain(&tidy(&text)), super::say::kind_text(&s.kind, s.field)))?;
    let row = &row[j];
    let terms: Vec<String> = row.iter().zip(LETTERS).filter(|(c, _)| !c.is_zero()).map(|(c, x)| if *c == Rat::ONE { x.to_string() } else { format!("{}{x}", fraction(c)) }).collect();
    let args = LETTERS[..n].join(",");
    let note = format!("{shown} は基底 {} の双対基底の {} 本目（{} 番目の基底の元で 1、ほかの元で 0）: {shown}({args}) = {}", shown_name(name), j + 1, j + 1, super::say::linear_form(row, &LETTERS[..n]));
    Ok((format!("{hidden}({args})={}", terms.join("+")), note, n))
}
