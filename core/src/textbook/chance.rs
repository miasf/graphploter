//! 確率と期待値の、教科書の公式（どの事象・どの確率変数でも成り立つか）。
//!
//! | 書き方 | 決め方 |
//! |---|---|
//! | $P(A\cup B)=P(A)+P(B)-P(A\cap B)$・$P(A^c)=1-P(A)$・$P(A\mid B)=\frac{P(A\cap B)}{P(B)}$ | [`events`]: 事象を、互いに重ならない細かい部分に分ける |
//! | $V[aX+b]=a^2V[X]$・$V[X]=E[X^2]-(E[X])^2$・$\operatorname{Cov}(X,Y)=E[XY]-E[X]E[Y]$ | [`moments`]: 平均の線形性で、積の平均の式にそろえる |
//! | $X\sim\mathrm{Exp}(\lambda)$ の下の $P(X>t)=e^{-\lambda t}$（母数が文字） | [`density`]: 分布の式を入れた ∀ の文に |
//! | $X\sim B(n,p)$ の下の $E[X]=np$・$V[X]=np(1-p)$（母数が文字） | [`moments`]: 分布の積率の式（[`laws`]） |
//!
//! 事象・確率変数に中身を決めた行があるときと、確率・平均の値を与えた行があるときは、今までの道（`views/random`）が答える

mod density;
pub(super) mod events;
mod laws;
mod moments;
pub(crate) mod poly;

use super::{depends, Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::Rat;
use crate::views::set_of_sets::outside;

/// 答え: 種類の文と、使った行の名前
type Told = Option<(String, Vec<String>)>;

/// 答えの出なかった主張
const UNSURE: &str = "真か偽か、この方法では決められません";

#[derive(Clone, Copy, PartialEq, Debug)]
enum Sign {
    Eq,
    /// 左 ≤ 右
    Le,
    /// 左 < 右
    Lt,
}

/// 関係 1 つだけの文 `左 = 右`（≥・> は左右を入れ替え、入れ替えたかも返す）
fn relation(text: &str) -> Option<(String, Sign, String, bool)> {
    let signs = outside(text, |c| "=<>≤≥≠≈".contains(c));
    let (at, c) = *signs.first()?;
    let (sign, swap, end) = match (c, signs.len()) {
        ('=', 1) => (Sign::Eq, false, at + 1),
        ('<', 1) => (Sign::Lt, false, at + 1),
        ('>', 1) => (Sign::Lt, true, at + 1),
        ('≤', 1) => (Sign::Le, false, at + c.len_utf8()),
        ('≥', 1) => (Sign::Le, true, at + c.len_utf8()),
        ('<' | '>', 2) if signs[1] == (at + 1, '=') => (Sign::Le, c == '>', at + 2),
        _ => return None,
    };
    let (l, r) = (text[..at].trim().to_string(), text[end..].trim().to_string());
    (!l.is_empty() && !r.is_empty()).then_some(if swap { (r, sign, l, true) } else { (l, sign, r, false) })
}

/// 同じ向きの不等号 2 つの文 `a<=b<=c` を、2 つの文に
fn chain(text: &str) -> Option<(String, String)> {
    let signs: Vec<(usize, char)> = outside(text, |c| "=<>≤≥≠≈⇒".contains(c));
    let heads: Vec<(usize, char)> = signs.iter().filter(|(k, c)| !(*c == '=' && signs.contains(&(k.wrapping_sub(1), '<')) || *c == '=' && signs.contains(&(k.wrapping_sub(1), '>')))).copied().collect();
    let [(a, x), (b, y)] = heads.as_slice() else { return None };
    let up = |c: char| matches!(c, '<' | '≤');
    let down = |c: char| matches!(c, '>' | '≥');
    let after = |k: usize, c: char| k + c.len_utf8() + usize::from(text[k + c.len_utf8()..].starts_with('='));
    (up(*x) && up(*y) || down(*x) && down(*y)).then(|| (text[..*b].trim().to_string(), text[after(*a, *x)..].trim().to_string()))
}

/// `頭(中身)`・`頭[中身]` を、決まった名前に置き換えた文と、頭の番号・中身の並び
fn lifted(text: &str, heads: &[&str]) -> Option<(String, Vec<(usize, String)>)> {
    let (mut out, mut found, mut at) = (String::new(), Vec::new(), 0);
    'next: while at < text.len() {
        let rest = &text[at..];
        let before = text[..at].chars().next_back();
        for (k, h) in heads.iter().enumerate() {
            let Some(after) = rest.strip_prefix(h) else { continue };
            // 名前の途中（`_E`・`{hat_E}`・大文字の並び）は、頭でない
            if h.len() == 1 && before.is_some_and(|c| c == '_' || c == '\\' || c == '{' || c.is_uppercase()) {
                continue;
            }
            let gap = after.len() - after.trim_start().len();
            let body = &after[gap..];
            if !body.starts_with(['(', '[']) {
                continue;
            }
            let end = crate::views::set_of_sets::thin(body)?;
            out += &format!(" {} ", placeholder(found.len()));
            found.push((k, body[1..end].trim().to_string()));
            at += h.len() + gap + end + 1;
            continue 'next;
        }
        let c = rest.chars().next()?;
        out.push(c);
        at += c.len_utf8();
    }
    Some((out, found))
}

/// k 番目の値の、式の中での名前
fn placeholder(k: usize) -> String {
    format!("{{hat_q{}}}", 9000 + k)
}

/// 式の文を、値の名前ごとの式を使って比に
fn value(text: &str, found: &[poly::Frac], leaf: &dyn Fn(&str) -> Option<poly::Frac>) -> Option<poly::Frac> {
    let e = crate::parser::parse(text).ok()?;
    poly::read(&e, &|n| {
        let k = n.strip_prefix("hat_q").and_then(|t| t.parse::<usize>().ok()).and_then(|k| k.checked_sub(9000));
        k.map_or_else(|| leaf(n), |k| found.get(k).cloned())
    })
}

fn shown(r: &Rat) -> String {
    r.to_string()
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    if let Some((new, note, name)) = density::read(t, sheet) {
        notes.push(note);
        depends(&new, vec![name]);
        return Ok(Some(new));
    }
    if t.starts_with("@derived") || t.contains(['∀', '∃', '⦃', '⟦', ';']) || t.contains("@forall") || t.contains("@exists") {
        return Ok(None);
    }
    // $\operatorname{Var}(X)=E[(X-E[X])^2]$ の行を、ほかの行が $\operatorname{Var}(Y)$ と使っていれば、名前の定義のまま
    if let Some((name, args)) = crate::parser::definition_head(t) {
        let head = crate::views::written(&name);
        let used = |l: &String| {
            l.match_indices(head.as_str()).any(|(at, _)| {
                let rest = l[at + head.len()..].trim_start();
                let inside = rest.starts_with('(').then(|| crate::views::set_of_sets::matching(rest)).flatten().map(|end| rest[1..end].replace(' ', ""));
                inside.is_some_and(|i| i != args.join(","))
            })
        };
        let plain = args.iter().all(|a| !sheet.others.iter().filter_map(|l| l.split_once('∼')).any(|(h, _)| h.split(',').any(|h| crate::views::set_of_sets::name_of(h).as_ref() == Some(a))));
        if plain && name != "P" && sheet.others.iter().any(|l| l.trim() != t && used(l)) {
            return Ok(None);
        }
    }
    // 条件だけの行 $X\perp Y$（ほかの行の公式が使う）
    if let Some((a, b)) = t.split_once(['⟂', '⊥']).and_then(|(a, b)| Some((crate::views::set_of_sets::name_of(a)?, crate::views::set_of_sets::name_of(b)?))) {
        // $P_X\perp P_Y$ は測度の関係
        let letter = |n: &str| n.starts_with(|c: char| c.is_ascii_uppercase()) && n[1..].bytes().all(|b| b.is_ascii_digit());
        let free = |n: &str| !sheet.params.contains_key(n) && !crate::expand::is_defined(n) && !sheet.others.iter().any(|l| l.trim() != t && l.split_once('=').is_some_and(|(h, _)| crate::views::set_of_sets::name_of(h).as_deref() == Some(n)));
        // 分布・密度の行があれば、独立かを聞く文
        let about = |l: &String| crate::generic::Scan::new(l).is_none_or(|s| s.names().iter().any(|n| *n == a || *n == b));
        let told = sheet.others.iter().filter(|l| about(l)).any(|l| l.trim() != t && ["∼", "f_(", "F_(", "p_(", "@prob(", "P(", "@givenlaw", "@lawc"].iter().any(|w| l.contains(w)));
        if letter(&a) && letter(&b) && free(&a) && free(&b) && !told {
            let kind = format!("条件: {} と {} は独立（確率・期待値の公式の行が使います）", crate::expand::screen_name(&a), crate::expand::screen_name(&b));
            return Ok(Some(answer(Answer { kind, latex: String::new() })));
        }
    }
    let one = |p: &str| events::read(p, t, sheet).or_else(|| moments::read(p, t, sheet));
    // 並べた公式 $E[X]=np,\ V[X]=np(1-p)$ は「かつ」。数だけの分布の値を並べた行は、文にして値の道へ
    let parts = crate::views::set_of_sets::split(t, |c| c == ',' || c == '∧');
    if parts.len() > 1 && parts.iter().all(|p| relation(p).is_some() && moments::told(p)) {
        let known = |p: &&str| sheet.others.iter().filter_map(|l| l.split_once('∼')).any(|(h, _)| h.split(',').any(|h| moments::about(p, h.trim())));
        let all: Option<Vec<(String, Vec<String>)>> = parts.iter().map(|p| one(p)).collect();
        if let Some(all) = all {
            let used = all.iter().flat_map(|a| a.1.clone()).collect();
            let kind = all.iter().find(|a| !a.0.starts_with("成り立つ")).or(all.last()).map(|a| a.0.clone()).unwrap_or_default();
            let out = answer(Answer { kind, latex: String::new() });
            depends(&out, used);
            return Ok(Some(out));
        }
        if !t.contains('∧') && parts.iter().all(known) {
            return Ok(Some(parts.iter().map(|p| format!("({})", p.trim())).collect::<Vec<_>>().join("∧")));
        }
        return Ok(None);
    }
    // $0\le P(A)\le1$ は、2 つの不等式の「かつ」
    let told = match chain(t) {
        Some((a, b)) => match (one(&a), one(&b)) {
            (Some(a), Some(b)) => Some(if a.0.starts_with("成り立つ") { b } else { a }),
            _ => None,
        },
        None => one(t),
    };
    Ok(told.map(|(kind, used)| {
        let out = answer(Answer { kind, latex: String::new() });
        depends(&out, used);
        out
    }))
}
