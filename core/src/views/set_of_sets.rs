//! 集合の集合（文書 26 の SN21）: 冪集合 𝒫(A)・集合を並べた {∅, {0}}・集合を条件で選んだ {X ⊆ A ∣ |X| = 2}・集合の族 {{n, 2n} ∣ n ∈ A}。
//!
//! - 行・定義の行 `F=…` は、要素の並びと個数と、包含の図（ハッセ図。`set_of_sets/draw.rs`）になる
//! - `⦃0⦄∈{cal_P}(A)`・`F⊆{cal_P}(A)`・`F=…` の真偽と、個数 `abs({cal_P}(A))`（式の中のどこでも。字句の段で命令 `@setcount` に替える）
//! - 値は [`Set`]: 要素を並べたもの・区間などの無限の集合・冪集合（𝒫(ℝ) も。開かずに、部分集合かで所属を決める）。∈ と ⊆ は 3 値で、
//!   決められない組は「決められません」と答える
//! - ふつうの集合（数・点の集合）だけの行は、ここでは受けない（今までの道）。見分けは文の形だけで決める（[`is_family`]）
//! - 数に上限は付けない。𝒫(A) から選ぶ計算と図は時間で区切って続きを足す
//! - テストは `core/tests/set_of_sets.rs`

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::setmath::{Num, Seg};
use super::{Claim, Known, Row, Shaped};
use crate::expand::{Expander, Val};
use crate::parser::{Expr, SetE};
use crate::scene::Scene;

mod draw;
mod read;
mod value;

pub(super) use read::conjuncts;

pub(crate) use value::{Item, Set};

/// 引き受けた行の種類
const LABEL: &str = "集合の集合";

// ---------------------------------------------------------------------------
// 文を見る道具
// ---------------------------------------------------------------------------

/// 括弧の外の文字の位置（バイト）のうち、`at` に当たるもの
pub(super) fn outside(text: &str, at: impl Fn(char) -> bool) -> Vec<(usize, char)> {
    let mut depth = 0i32;
    let mut out = Vec::new();
    for (k, c) in text.char_indices() {
        match c {
            '(' | '[' | '⟦' | '⦃' | '{' => depth += 1,
            ')' | ']' | '⟧' | '⦄' | '}' => depth -= 1,
            c if depth == 0 && at(c) => out.push((k, c)),
            _ => {}
        }
    }
    out
}

/// 括弧の外の `at` で分ける
pub(super) fn split(text: &str, at: impl Fn(char) -> bool) -> Vec<&str> {
    let mut out = Vec::new();
    let mut from = 0;
    for (k, c) in outside(text, at) {
        out.push(text[from..k].trim());
        from = k + c.len_utf8();
    }
    out.push(text[from..].trim());
    out
}

/// `text` の頭の開き括弧に対応する閉じ括弧の位置（バイト）
fn matching(text: &str) -> Option<usize> {
    let mut depth = 0i32;
    text.char_indices().find_map(|(k, c)| {
        depth += i32::from(matches!(c, '(' | '[' | '⟦' | '⦃' | '{')) - i32::from(matches!(c, ')' | ']' | '⟧' | '⦄' | '}'));
        (depth == 0).then_some(k)
    })
}

/// 全体をくくる丸括弧を外す（組 `(0, 1)` はそのまま）
pub(super) fn bare(text: &str) -> &str {
    let mut t = text.trim();
    while t.starts_with('(') && matching(t) == Some(t.len() - 1) && split(&t[1..t.len() - 1], |c| c == ',').len() == 1 {
        t = t[1..t.len() - 1].trim();
    }
    t
}

/// `text` の全体が波括弧の集合なら、その中身
pub(super) fn braced(text: &str) -> Option<&str> {
    (text.starts_with('⦃') && matching(text) == Some(text.len() - '⦄'.len_utf8())).then(|| text['⦃'.len_utf8()..text.len() - '⦄'.len_utf8()].trim())
}

/// 冪集合の書き方の名前（𝒫・𝓟・𝔓・℘）
const POWERS: [&str; 4] = ["{cal_P}", "{scr_P}", "{frak_P}", "{wp}"];

/// `text` の頭が冪集合 `{cal_P} (…)` なら、括弧の中身と、その後ろ。同じ名前を利用者が決めていれば None
fn power_head(text: &str) -> Option<(&str, &str)> {
    let head = POWERS.iter().find(|p| text.starts_with(*p))?;
    let name = &head[1..head.len() - 1];
    if crate::expand::sliders().contains_key(name) || crate::expand::current_defs().get(name).is_some() {
        return None;
    }
    let rest = text[head.len()..].trim_start();
    let end = matching(rest).filter(|_| rest.starts_with('('))?;
    // 確率・多項式の空間 𝒫(x) と間違えない: 中が集合（大文字の名前・波括弧・区間・数の集合・冪集合）のときだけ
    let inner = rest[1..end].trim();
    set_like(inner).then(|| (inner, rest[end + 1..].trim_start()))
}

/// 冪集合の全体なら、もとの集合の文
fn power(text: &str) -> Option<&str> {
    power_head(text).filter(|(_, rest)| rest.is_empty()).map(|p| p.0)
}

/// 集合の演算の記号
pub(super) const OPERATIONS: [char; 4] = ['∪', '∩', '∖', '△'];

/// 名前（`A`・`A_1`・`{cal_F}`）だけの文なら、計算エンジンの名前
pub(super) fn name_of(text: &str) -> Option<String> {
    let name = crate::expand::set_def_name(text.trim());
    let plain = text.trim().chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '}'));
    (plain && !name.is_empty() && !name.starts_with(|c: char| c.is_ascii_digit())).then_some(name)
}

/// 集合に見える文（書いた形と、決めてある名前から。大文字の名前は、スライダーでなければ集合とみなす）
fn set_like(text: &str) -> bool {
    let t = bare(text);
    if let Some(n) = name_of(t) {
        let upper = t.trim_start_matches('{').starts_with(|c: char| c.is_uppercase());
        return !crate::expand::sliders().contains_key(&n) && (upper || is_set(&n) || is_family_name(&n));
    }
    t == "∅" || braced(t).is_some() || interval(t) || !outside(t, |c| OPERATIONS.contains(&c) || "ℝℤℕℚℂᶜ".contains(c)).is_empty() || power(t).is_some() || super::families::alone(t).is_some()
}

/// 区間の書き方 [a, b]・[a, b)・(a, b]（丸括弧だけの組は点）
fn interval(t: &str) -> bool {
    let ends = matches!((t.chars().next(), t.chars().last()), (Some('['), Some(']' | ')')) | (Some('('), Some(']')));
    ends && matching(t) == Some(t.len() - 1) && split(&t[1..t.len() - 1], |c| c == ',').len() == 2
}

/// 決めてある集合の名前か
fn is_set(name: &str) -> bool {
    crate::expand::is_set_name(name)
}

thread_local! {
    /// 定義を集めている間の、今までに分かった集合の集合の名前（[`claim`]）
    static FOUND: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// 定義を集めている間の、集合と決まっている名前
    static SETS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// 途中で時間を区切った結果があるか
    static PARTIAL: Cell<bool> = const { Cell::new(false) };
}

/// 集合の集合と決めた名前か
fn is_family_name(name: &str) -> bool {
    FOUND.with(|f| f.borrow().iter().any(|n| n == name)) || crate::expand::current_defs().views.get(name).is_some_and(|c| c.label == LABEL)
}

/// 新しい書き方の定義の行（`A=(⦃0,1⦄)` など）か、条件・演算で決めた集合の名前か。波括弧の並びを保存した行の名前は、式の中ではベクトル
fn settled(text: &str) -> bool {
    let Some(n) = name_of(text) else { return false };
    !crate::expand::sliders().contains_key(&n) && (SETS.with(|s| s.borrow().contains(&n)) || (is_set(&n) && !crate::expand::brace_list(&n)))
}

/// 要素の文が、書いた形だけで集合と分かるか
fn sure_set(text: &str) -> bool {
    let t = bare(text);
    t == "∅" || braced(t).is_some() || interval(t) || power(t).is_some() || name_of(t).is_some_and(|n| is_family_name(&n)) || !outside(t, |c| OPERATIONS.contains(&c)).is_empty()
}

/// 文が、集合の集合か（集合の位置の文の形から）
fn is_family(text: &str) -> bool {
    let t = bare(text);
    let ops = split(t, |c| OPERATIONS.contains(&c));
    if ops.len() > 1 {
        return ops.iter().any(|o| is_family(o));
    }
    if power(t).is_some() || name_of(t).is_some_and(|n| is_family_name(&n)) {
        return true;
    }
    let Some(inner) = braced(t) else { return false };
    let sides = split(inner, |c| c == '∣');
    match sides.as_slice() {
        [list] => {
            let items = split(list, |c| c == ',');
            items.iter().any(|i| sure_set(i)) || items.iter().all(|i| settled(i))
        }
        [head, cond] => {
            // {X ⊆ A ∣ …}・{X ∈ 𝒫(A) ∣ …}
            if let [(k, c)] = outside(head, |c| matches!(c, '∈' | '⊆' | '⊂')).as_slice() {
                return *c != '∈' || is_family(&head[k + c.len_utf8()..]);
            }
            sure_set(head) || read::conjuncts(cond).iter().any(|p| match outside(p, |c| matches!(c, '∈' | '⊆' | '⊂')).as_slice() {
                [(k, c)] => p[..*k].trim() == *head && (*c != '∈' || is_family(&p[k + c.len_utf8()..])),
                _ => false,
            })
        }
        _ => false,
    }
}

/// 全部の行・式で呼ばれるので、字の並びだけで早く返す: 集合の集合が出てくるかもしれない文か
fn maybe(text: &str) -> bool {
    text.contains("_P}") || text.contains("{wp}") || text.contains(['∅', '⦃']) || crate::expand::current_defs().views.iter().any(|c| c.label == LABEL)
}

// ---------------------------------------------------------------------------
// 行
// ---------------------------------------------------------------------------

/// 定義の行 `F=右辺`
fn definition(line: &str) -> Option<(String, &str)> {
    let (left, right) = line.split_once('=')?;
    let name = name_of(left)?;
    let right = right.trim();
    (crate::expand::definable(&name) && outside(right, |c| RELATIONS.contains(&c)).is_empty()).then_some((name, right))
}

/// 主張の関係
const RELATIONS: [char; 14] = ['∈', '∉', '∋', '⊆', '⊂', '⊊', '⊇', '⊃', '⊋', '⊄', '⊈', '⊉', '=', '≠'];

/// 行を見る
pub fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    if !maybe(text) {
        return Ok(Shaped::No);
    }
    PARTIAL.with(|p| p.set(false));
    // ほかの行で決めた族どうしの `F=G` は、定義でなく等しさの主張
    let twice = |name: &str, right: &str| crate::expand::current_defs().views.get(name).is_some_and(|c| c.label == LABEL && c.line != text) && name_of(right).is_some();
    if let Some((name, right)) = definition(text).filter(|(n, r)| !twice(n, r)) {
        if row.params.contains_key(&name) || !is_family(right) {
            return counted(text).map_or(Ok(Shaped::No), |t| Ok(Shaped::Rewrite(t)));
        }
        return draw::scene(row, &read::set(right)?).map(Shaped::Scene);
    }
    let relations = outside(text, |c| RELATIONS.contains(&c));
    if relations.is_empty() {
        if is_family(text) && outside(text, |c| "<>≤≥∧∨¬⇒⇔,;∣".contains(c)).is_empty() {
            return draw::scene(row, &read::set(text)?).map(Shaped::Scene);
        }
        return Ok(counted(text).map_or(Shaped::No, Shaped::Rewrite));
    }
    // 主張: どれかの辺が集合の集合か、集合が何かの要素か
    let sides = split(text, |c| RELATIONS.contains(&c));
    let family = sides.iter().any(|s| is_family(s));
    let inside = relations.iter().enumerate().any(|(k, r)| match r.1 {
        '∈' | '∉' => braced(bare(sides[k])).is_some() || bare(sides[k]) == "∅",
        '∋' => braced(bare(sides[k + 1])).is_some() || bare(sides[k + 1]) == "∅",
        _ => false,
    });
    if !(family || inside) || !outside(text, |c| "<>≤≥∧∨¬⇒⇔,;∣+-−".contains(c)).is_empty() {
        return Ok(counted(text).map_or(Shaped::No, Shaped::Rewrite));
    }
    let kind = read::claim(&sides, &relations.iter().map(|r| r.1).collect::<Vec<_>>())?;
    Ok(Shaped::Scene(Scene::new(kind)))
}

/// 定義の行 `F=⦃∅,⦃0⦄⦄`・`Q={cal_P}(A)`
pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    if !line.contains(['∅', '⦃', '⊆']) && !line.contains("_P}") && !line.contains("{wp}") && known.claims.is_empty() {
        return None;
    }
    let (name, right) = definition(line)?;
    if known.params.contains_key(&name) {
        return None;
    }
    let found = known.claims.iter().filter(|c| c.label == LABEL).map(|c| c.name().to_string()).collect();
    // 集合と決まっている名前: 新しい書き方の定義と、条件・演算で決めた集合
    let sets = || {
        let new = |r: &str| r.starts_with("(⦃") || r.starts_with("([") || braced(r).is_some_and(|i| i.contains('∣')) || !outside(r, |c| OPERATIONS.contains(&c)).is_empty();
        known.lines.iter().filter_map(|l| definition(l)).filter(|(_, r)| new(r)).map(|d| d.0).collect::<Vec<_>>()
    };
    let list = braced(bare(right)).is_some_and(|i| outside(i, |c| c == '∣').is_empty());
    let before = (FOUND.with(|f| f.replace(found)), SETS.with(|s| s.replace(if list { sets() } else { Vec::new() })));
    let hit = is_family(right);
    FOUND.with(|f| *f.borrow_mut() = before.0);
    SETS.with(|s| *s.borrow_mut() = before.1);
    hit.then(|| {
        let mut c = Claim::new(LABEL, line, &[&name]);
        c.value = Some(|_, _, u| Err(format!("{0} は集合の集合なので、式の中では使えません（{0} だけの行・A ∈ {0}・個数 |{0}| で使ってください）", u.name)));
        c
    })
}

// ---------------------------------------------------------------------------
// 個数
// ---------------------------------------------------------------------------

/// 式の文の中の、集合の集合の個数 `abs({cal_P}(A))`・`{count}(F)`・`{count} {cal_P}(A)` を、命令 `@setcount(…)` に替えた文（無ければ None）。
/// 解析器の字句の頭で呼ぶので、値の計算・定義・主張のどこに書いても同じ値になる
pub(crate) fn counted(text: &str) -> Option<String> {
    if !(text.contains("abs(") || text.contains("{count}")) || !maybe(text) {
        return None;
    }
    let mut out = String::new();
    let mut rest = text;
    let mut hit = false;
    while let Some((at, head)) = ["abs(", "{count}"].iter().filter_map(|h| Some((rest.find(h)?, *h))).min() {
        out.push_str(&rest[..at]);
        let after = rest[at + head.len() - usize::from(head == "abs(")..].trim_start();
        let found = if after.starts_with('(') {
            matching(after).map(|end| (after[1..end].trim(), &after[end + 1..]))
        } else {
            power_head(after).map(|(_, r)| (after[..after.len() - r.len()].trim(), r))
        };
        match found.filter(|(inner, _)| is_family(inner)) {
            Some((inner, r)) => {
                hit = true;
                out.push_str(&format!("@setcount({})", super::setmath::hidden(inner)));
                rest = r;
            }
            None => {
                out.push_str(head);
                rest = &rest[at + head.len()..];
            }
        }
    }
    out.push_str(rest);
    hit.then_some(out)
}

/// 命令 `@setcount(…)` の値
pub(super) fn count(_: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [Expr::Var(name)] = args else { return Err("集合の個数の書き方が読めません".into()) };
    let text = super::setmath::shown_text(name).ok_or("集合の個数の書き方が読めません")?;
    let set = crate::timing::whole(|| read::set(&text))?;
    match set.count() {
        Some(n) => Ok(Val::S(Expr::Num(n))),
        None => Err(format!("{} の要素は無限個です", set.text())),
    }
}

/// 条件が有限個の値に解ける集合 {k ∈ ℤ ∣ 1 ≤ k ≤ n}・{x ∣ x² = 1}・{2k + 1 ∣ k ∈ ℤ, 0 ≤ k < 5} の要素
fn solved(s: &SetE) -> Option<Vec<Item>> {
    let mut s = s.clone();
    for _ in 0..32 {
        let SetE::Named(n) = &s else { break };
        s = crate::expand::set_def(n)?;
    }
    let SetE::Builder { point, cond } = &s else { return None };
    let sliders = crate::expand::sliders();
    let var = match point {
        Expr::Var(v) => v.clone(),
        _ => {
            let known = |e: &Expr| crate::expand::expand(e, &sliders).is_ok_and(|e| crate::eval::Program::compile_with(&e, &[], &sliders).is_ok());
            let mut names = Vec::new();
            crate::bound::declared(cond, &known, &mut names);
            names.dedup();
            let [v] = names.as_slice() else { return None };
            v.clone()
        }
    };
    let found = super::setmath::solved(cond, &var).ok().flatten().filter(|l| l.complete)?;
    let values = found.spans.iter().map(|s| Seg::of_span(s).as_point().cloned()).collect::<Option<Vec<Num>>>()?;
    let at = |v: &Num| {
        let e = crate::expand::expand(&point.substitute(&|n: &str| (n == var).then(|| v.expr())), &sliders).ok()?;
        crate::logic::components(&e).iter().map(super::setmath::number).collect::<Option<Vec<_>>>().map(Item::Point)
    };
    values.iter().map(at).collect()
}

/// 数の有限集合の値の式（有限個に決まらなければ None）
pub(super) fn finite_values(s: &SetE) -> Option<Vec<Expr>> {
    plain(s).ok()?.items()?.iter().map(|i| if let Item::Point(p) = i { Some(p.first()?.expr()).filter(|_| p.len() == 1) } else { None }).collect()
}

/// ふつうの集合の値（区間・条件の集合は、有限個の点なら並べる）
fn plain(s: &SetE) -> Result<Set, String> {
    let params = crate::expand::sliders();
    if let Some(e) = crate::expand::broken_use(s) {
        return Err(e);
    }
    let dims = crate::logic::arity(s, &crate::expand::set_def)?;
    if let Some(p) = super::setmath::points(s) {
        return Ok(Set::of(p.into_iter().map(Item::Point).collect()));
    }
    if let Some(p) = crate::relation::enumerate(s, &params) {
        return Ok(Set::of(p.into_iter().map(|p| Item::Point(p.into_iter().map(Num::of).collect())).collect()));
    }
    let segs = if dims <= 1 { super::setmath::segments(s) } else { None };
    if let Some(p) = segs.as_ref().and_then(|v| v.iter().map(Seg::as_point).collect::<Option<Vec<_>>>()) {
        return Ok(Set::of(p.into_iter().map(|v| Item::Point(vec![v.clone()])).collect()));
    }
    if let Some(items) = solved(s) {
        return Ok(Set::of(items));
    }
    // 複素数の方程式の解 {z ∈ ℂ ∣ z³ = 1}（文書 26 の SN19）
    if let Some(found) = super::complex_sets::roots(s, &params) {
        if let Some(p) = super::setmath::points(&found) {
            return Ok(Set::of(p.into_iter().map(Item::Point).collect()));
        }
    }
    Ok(Set::Region(Rc::new(value::Region { text: segs.map(|v| value::segments_text(&v)), set: s.clone() })))
}
