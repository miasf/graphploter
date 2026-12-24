//! 数字を集合として読む（文書 31 の LF7・決めごと D1）: 式の一覧に `0=∅` と書いた行があるときだけ、集合の位置の数字 $0,1,2,\dots$ を
//! その定義の集合として扱う。無ければ、$2\in3$ は今までどおりの読み。
//!
//! - 次の数は $n\cup\{n\}$（フォン・ノイマンの自然数。$3=\{0,1,2\}$）。`n+1=…` の行があれば、その決め方（ツェルメロの $n+1=\{n\}$ など）
//! - 替えるのは、集合の集合の行（∈・⊆・波括弧の元・=）の中だけ。$y=3$・スライダー・添字 $V_3$・個数 $\lvert V_3\rvert=4$ の 4 は数のまま
//! - 集合の中に数として出てきた元（$\{k\in\mathbb Z\mid1\le k\le3\}$）も、0 以上の整数なら同じ集合にそろえる（[`lift`]）

use super::value::{Item, Set};
use super::{bare, braced, is_family, name_of, rows};
use crate::scene::Scene;

/// 0 以上の整数の数字だけの文なら、その数
fn number(text: &str) -> Option<usize> {
    let t = bare(text);
    (!t.is_empty() && t.len() <= 6 && t.bytes().all(|b| b.is_ascii_digit())).then(|| t.parse().ok()).flatten()
}

/// `0=∅` の行か
fn is_zero_row(line: &str) -> bool {
    line.split_once('=').is_some_and(|(l, r)| l.trim() == "0" && (bare(r) == "∅" || braced(bare(r)) == Some("")))
}

/// 式の一覧に `0=∅` があるか
pub(super) fn on() -> bool {
    rows(|lines| lines.iter().any(|l| is_zero_row(l)))
}

/// 集合として読む数字か
pub(super) fn is(text: &str) -> bool {
    number(text).is_some() && on()
}

/// 次の数を決める行 `n+1=n∪⦃n⦄` の、文字と右辺
fn step(line: &str) -> Option<(String, String)> {
    let (left, right) = line.split_once('=')?;
    let left: String = left.chars().filter(|c| !c.is_whitespace()).collect();
    let letter = name_of(left.strip_suffix("+1")?)?;
    let known = crate::expand::sliders().contains_key(&letter) || crate::expand::is_set_name(&letter);
    (!known && super::with_letters(std::slice::from_ref(&letter), || is_family(right))).then(|| (letter, right.trim().to_string()))
}

/// 数字 `text` の集合
pub(super) fn set(text: &str) -> Result<Set, String> {
    value(number(text).ok_or("数字が読めません")?)
}

fn value(n: usize) -> Result<Set, String> {
    let next = rows(|lines| lines.iter().find_map(|l| step(l)));
    // 決めている行が変わったら、使う行を計算し直す（名前は画面の `params.ts` の `digitDefinitionName` と同じ）
    crate::expand::note_used("0");
    if let Some((letter, _)) = &next {
        crate::expand::note_used(&format!("{letter}+1"));
    }
    let mut at = Set::empty();
    match next {
        Some((letter, right)) => {
            for _ in 0..n {
                at = super::read::successor(&right, &letter, at)?;
            }
        }
        None => {
            crate::ellipsis::record_note(r"0=\varnothing\ \text{の行により、数は集合 }n=\{0,\dots,n-1\}".into());
            let mut items: Vec<Item> = Vec::new();
            for _ in 0..n {
                items.push(Item::Set(at));
                at = Set::of(items.clone());
            }
        }
    }
    Ok(at)
}

/// 数として出てきた 0 以上の整数を、集合に（`0=∅` のあるグラフだけ）
pub(super) fn lift(i: Item) -> Result<Item, String> {
    match &i {
        Item::Point(p) if p.len() == 1 && p[0].v.fract() == 0.0 && (0.0..1e6).contains(&p[0].v) && on() => value(p[0].v as usize).map(Item::Set),
        _ => Ok(i),
    }
}

/// [`lift`] を、並べた集合の元の全部に
pub(super) fn lift_all(s: Set) -> Result<Set, String> {
    match s.items() {
        Some(v) if v.iter().any(|i| matches!(i, Item::Point(_))) && on() => Ok(Set::of(v.iter().cloned().map(lift).collect::<Result<_, _>>()?)),
        _ => Ok(s),
    }
}

/// `n+1=…` の行の説明（`0=∅` のあるグラフだけ）
pub(super) fn row(text: &str) -> Option<Result<Scene, String>> {
    let (letter, _) = step(text).filter(|_| on())?;
    let made = (0..4).map(|n| value(n).map(|s| format!("{n} = {}", s.text()))).collect::<Result<Vec<_>, _>>();
    Some(made.map(|m| {
        let mut s = Scene::new(format!("{letter} + 1 の定義（数を集合で）"));
        s.note(m.join("、"));
        s
    }))
}
