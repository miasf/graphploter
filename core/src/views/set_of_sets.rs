//! 集合の集合（文書 26 の SN21）: 冪集合 𝒫(A)・集合を並べた {∅, {0}}・集合を条件で選んだ {X ⊆ A ∣ |X| = 2}・集合の族 {{n, 2n} ∣ n ∈ A}。
//!
//! - 行・定義の行 `F=…` は、要素の並びと個数と、包含の図（ハッセ図。`set_of_sets/draw.rs`）になる
//! - `⦃0⦄∈{cal_P}(A)`・`F⊆{cal_P}(A)`・`F=…` の真偽と、個数 `abs({cal_P}(A))`（式の中のどこでも。字句の段で命令 `@setcount` に替える）
//! - 値は [`Set`]: 要素を並べたもの・区間などの無限の集合・冪集合（𝒫(ℝ) も。開かずに、部分集合かで所属を決める）。∈ と ⊆ は 3 値で、
//!   決められない組は「決められません」と答える
//! - 無限個の部分集合から選んだ集まり {A ⊆ ℚ ∣ …}（デデキントの切断。文書 34 の NS6）は、条件のまま持つ（`set_of_sets/chosen.rs`）
//! - ふつうの集合（数・点の集合）だけの行は、ここでは受けない（今までの道）。見分けは文の形だけで決める（[`is_family`]）
//! - 集合だけで作る世界（文書 31 の LF7）: ∈ の図と階数は `set_of_sets/universe.rs`、`0=∅` と書いたグラフの数字は `set_of_sets/digits.rs`、
//!   小さい世界 (M, ∈) の公理の文は `set_of_sets/axioms.rs`
//! - 数に上限は付けない。𝒫(A) から選ぶ計算と図は時間で区切って続きを足す
//! - テストは `core/tests/set_of_sets.rs`

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::setmath::{Num, Seg};
use super::{Claim, Known, Row, Shaped};
use crate::expand::{Expander, Val};
use crate::parser::{Expr, Formula, SetE};
use crate::scene::Scene;

mod axioms;
mod chosen;
mod digits;
mod draw;
mod edges;
mod listing;
mod numerals;
mod open_letters;
mod order;
pub(crate) mod perms;
mod read;
mod sentence;
mod tails;
mod universe;
mod value;

pub(crate) use chosen::shown as condition_text;
pub(crate) use read::{conjuncts, point_of, quoted};

pub(crate) use draw::Place;
pub(crate) use value::{Item, Set, SHOWN};

/// 引き受けた行の種類
pub(crate) const LABEL: &str = "集合の集合";

// ---------------------------------------------------------------------------
// 文を見る道具
// ---------------------------------------------------------------------------

/// 括弧の外の文字の位置（バイト）のうち、`at` に当たるもの
pub(crate) fn outside(text: &str, at: impl Fn(char) -> bool) -> Vec<(usize, char)> {
    outside_by(text, &at)
}

/// [`outside`] の中身（呼ぶ所ごとに写しを作らないように、総称でない関数にする）
fn outside_by(text: &str, at: &dyn Fn(char) -> bool) -> Vec<(usize, char)> {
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
pub(crate) fn split(text: &str, at: impl Fn(char) -> bool) -> Vec<&str> {
    split_by(text, &at)
}

fn split_by<'a>(text: &'a str, at: &dyn Fn(char) -> bool) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut from = 0;
    for (k, c) in outside_by(text, at) {
        out.push(text[from..k].trim());
        from = k + c.len_utf8();
    }
    out.push(text[from..].trim());
    out
}

/// `text` の頭の開き括弧に対応する閉じ括弧の位置（バイト）。丸括弧・角括弧は半開区間のように混ざってよく、ほかは同じ種類で閉じるときだけ
/// （閉じ忘れの `abs(∣…⦄` で、`⦄` を `)` の幅と数えない）
pub(crate) fn matching(text: &str) -> Option<usize> {
    let mut depth = 0i32;
    let (end, close) = text.char_indices().find_map(|(k, c)| {
        depth += i32::from(matches!(c, '(' | '[' | '⟦' | '⦃' | '{')) - i32::from(matches!(c, ')' | ']' | '⟧' | '⦄' | '}'));
        (depth == 0).then_some((k, c))
    })?;
    let paired = match text.chars().next()? {
        '(' | '[' => matches!(close, ')' | ']'),
        '⟦' => close == '⟧',
        '⦃' => close == '⦄',
        '{' => close == '}',
        // 開き括弧で始まらない文に、組の閉じ括弧は無い（1 字目を「閉じ括弧」と答えると、中身 [1..0] を取り出す所で落ちる）
        _ => false,
    };
    paired.then_some(end)
}

/// [`matching`] のうち、1 バイトの括弧 `( [ {` で始まる文だけ。中身 `[1..e]` を取り出す所はこちら（`@lim⟦n,∞⟧ …` のような書き間違いで、字の途中を切って落ちない）
pub(crate) fn thin(text: &str) -> Option<usize> {
    matching(text).filter(|_| text.starts_with(['(', '[', '{']))
}

/// 丸・角括弧で始まる文の、組の閉じ括弧の位置。どちらの括弧も 1 バイトなので、中身 `[1..e]`・その後ろ `[e + 1..]` を取り出してよい
/// （[`matching`] は `⦃…⦄` の組も答える。書き間違いの行 `@forall⦃…⦄` では、同じ取り出しが字の途中で切れて落ちる）
pub(crate) fn round(text: &str) -> Option<usize> {
    matching(text).filter(|_| text.starts_with(['(', '[']))
}

/// 全体をくくる丸括弧を外す（組 `(0, 1)` はそのまま）
pub(crate) fn bare(text: &str) -> &str {
    let mut t = text.trim();
    while t.starts_with('(') && matching(t) == Some(t.len() - 1) && split(&t[1..t.len() - 1], |c| c == ',').len() == 1 {
        t = t[1..t.len() - 1].trim();
    }
    t
}

/// `text` の全体が波括弧の集合なら、その中身
pub(crate) fn braced(text: &str) -> Option<&str> {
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
    (set_like(inner) || own_stage(inner) || numerals::is_stage(inner) || name_of(inner).is_some_and(|n| LETTERS.with(|l| l.borrow().contains(&n)))).then(|| (inner, rest[end + 1..].trim_start()))
}

/// 代数から決まる集まり `{ideals}(K)` の全体か
fn from_algebra(text: &str) -> bool {
    text.starts_with('{') && super::set_algebra::is_family(text)
}

/// 集合の集合の図（種類の文つき）
pub(crate) fn picture(row: &Row, set: &Set) -> Result<Scene, String> {
    draw::scene(row, set)
}

/// 冪集合の全体なら、もとの集合の文
fn power(text: &str) -> Option<&str> {
    power_head(text).filter(|(_, rest)| rest.is_empty()).map(|p| p.0)
}

/// 集合の演算の記号
pub(super) const OPERATIONS: [char; 4] = ['∪', '∩', '∖', '△'];

/// 名前（`A`・`A_1`・`{cal_F}`）だけの文なら、計算エンジンの名前
pub(crate) fn name_of(text: &str) -> Option<String> {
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

/// 区間の書き方 [a, b]・[a, b)・(a, b]（丸括弧だけの組は点。端が ∞ の (0, ∞) は区間）
pub(crate) fn interval(t: &str) -> bool {
    let ends = match (t.chars().next(), t.chars().last()) {
        (Some('['), Some(']' | ')')) | (Some('('), Some(']')) => true,
        (Some('('), Some(')')) => t.contains('∞'),
        _ => false,
    };
    if !ends || matching(t) != Some(t.len() - 1) {
        return false;
    }
    let parts = split(&t[1..t.len() - 1], |c| c == ',');
    parts.len() == 2 && (!(t.starts_with('(') && t.ends_with(')')) || parts.iter().any(|p| matches!(p.trim(), "∞" | "+∞" | "-∞")))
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
    /// 読んでいる間だけ、集合と決まっている文字（段の右辺の前の段・自作の定義の引数）
    static LETTERS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// 段の行か見ている間の、その段の名前（[`numerals::of`]）
    static STAGE: RefCell<Option<String>> = const { RefCell::new(None) };
    /// 定義を集めている間の、式の一覧の行
    static ROWS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// 右辺を見ている途中の、自作の定義の名前（自分を使う定義 `F(n)=F(n-1)∪⦃n⦄`・`F_(a)=F_(a)∪…` で、たどり続けない。[`call`]）
    static CALLS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// 今読んでいる行の文（部分集合のもとの集合の文字を探す。[`letter`]）
    static TEXT: RefCell<String> = const { RefCell::new(String::new()) };
    /// 途中で時間を区切った結果があるか
    static PARTIAL: Cell<bool> = const { Cell::new(false) };
}

/// `letters` を集合の文字とみなして `f` をする
fn with_letters<T>(letters: &[String], f: impl FnOnce() -> T) -> T {
    let before = LETTERS.with(|l| l.borrow().len());
    LETTERS.with(|l| l.borrow_mut().extend_from_slice(letters));
    let out = f();
    LETTERS.with(|l| l.borrow_mut().truncate(before));
    out
}

/// 段 `name_(…)` を集合とみなして `f` をする
fn with_stage<T>(name: &str, f: impl FnOnce() -> T) -> T {
    let before = STAGE.with(|s| s.replace(Some(name.into())));
    let out = f();
    STAGE.with(|s| *s.borrow_mut() = before);
    out
}

/// 今見ている段の行の、前の段か
fn own_stage(text: &str) -> bool {
    STAGE.with(|s| s.borrow().as_ref().is_some_and(|n| text.strip_prefix(n.as_str()).or_else(|| text.strip_prefix(&format!("{{{n}}}"))).is_some_and(|r| r.starts_with("_(") && matching(&r[1..]) == Some(r.len() - 2))))
}

/// 式の一覧の行を見る
fn rows<T>(f: impl FnOnce(&[&str]) -> T) -> T {
    let own: Vec<String> = ROWS.with(|r| r.borrow().clone());
    if own.is_empty() {
        let defs = crate::expand::current_defs();
        return f(&defs.views.lines());
    }
    f(&own.iter().map(String::as_str).collect::<Vec<_>>())
}

/// 文の全体が、集合の集合か（ほかの機能が見る）
pub(crate) fn holds_sets(text: &str) -> bool {
    is_family(text)
}

/// 集合の集合が出てくる条件か
pub(crate) fn mentions_families(cond: &str) -> bool {
    about_families(cond)
}

/// 条件の中に集合の集合が出てくる、元の集合 `⦃x∣(x∈X)∧(@forall(U∈T) …)⦄` か
pub(crate) fn over_families(text: &str) -> bool {
    let t = bare(text);
    braced(t).is_some_and(|i| matches!(split(i, |c| c == '∣')[..], [_, cond] if about_families(cond))) && !is_family(t)
}

/// 集合の集合を返す自作の定義 `p(a,b)=⦃⦃a⦄,⦃a,b⦄⦄` の行なら、引数の名前
fn maker(line: &str) -> Option<Vec<String>> {
    let (head, body) = line.split_once('=')?;
    let head = head.trim();
    let k = head.find('(').filter(|_| body.contains(['⦃', '∪', '∅']) || body.contains("_P}"))?;
    let name = name_of(&head[..k]).filter(|n| !head[..k].ends_with('_') && n != "Top" && !POWERS.contains(&head[..k].trim()) && crate::expand::definable(n))?;
    (matching(&head[k..]) == Some(head.len() - 1 - k) && !CALLS.with(|c| c.borrow().contains(&name))).then_some(())?;
    let params: Vec<String> = split(&head[k + 1..head.len() - 1], |c| c == ',').into_iter().map(name_of).collect::<Option<_>>()?;
    CALLS.with(|c| c.borrow_mut().push(name));
    // 引数は数かもしれない（`R(n)=⦃1,2,n⦄` は数の集合）ので、何を渡しても集合の集合になるものだけ
    let family = is_family(body);
    CALLS.with(|c| c.borrow_mut().pop());
    family.then_some(params)
}

/// 自作の定義 `s(A)=A∪⦃A⦄` の呼び出し `s(v_(n))` なら、引数の名前・渡した文・右辺の文（右辺が集合の集合になるものだけ）
fn call(text: &str) -> Option<(Vec<String>, Vec<String>, String)> {
    let t = bare(text);
    let open = t.find('(').filter(|_| matching(&t[t.find('(').unwrap_or(0)..]) == Some(t.len() - 1 - t.find('(').unwrap_or(0)))?;
    let name = name_of(&t[..open])?;
    // 添字 F_(a) は、関数の呼び出しではない。見ている途中の名前は、集合の集合とは言えない
    if t[..open].ends_with('_') || CALLS.with(|c| c.borrow().contains(&name)) {
        return None;
    }
    let args: Vec<String> = split(&t[open + 1..t.len() - 1], |c| c == ',').into_iter().map(String::from).collect();
    CALLS.with(|c| c.borrow_mut().push(name.clone()));
    let found = rows(|rows| rows.iter().find_map(|l| {
        let (head, body) = l.split_once('=')?;
        let head = head.trim();
        let k = head.find('(')?;
        (name_of(&head[..k])? == name && matching(&head[k..]) == Some(head.len() - 1 - k)).then_some(())?;
        let params: Vec<String> = split(&head[k + 1..head.len() - 1], |c| c == ',').into_iter().map(name_of).collect::<Option<_>>()?;
        (params.len() == args.len() && with_letters(&params, || is_family(body))).then(|| (params, args.clone(), body.trim().to_string()))
    }));
    CALLS.with(|c| c.borrow_mut().pop());
    found
}

/// 集合の集まりの和・共通部分 `@cupof F`・`@capof(F)`
fn big(text: &str) -> Option<(char, &str)> {
    let (sign, rest) = [('∪', "@cupof"), ('∩', "@capof")].into_iter().find_map(|(c, h)| Some((c, text.strip_prefix(h)?.trim_start())))?;
    let whole = braced(rest).is_some() || rest.starts_with('(') && matching(rest) == Some(rest.len() - 1) || name_of(rest).is_some() || numerals::is_stage(rest);
    whole.then(|| (sign, bare(rest)))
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
    let letter = |n: &String| LETTERS.with(|l| l.borrow().contains(n));
    t == "∅" || digits::is(t) || matches!(t, "ℕ" | "ℤ" | "ℚ" | "ℝ" | "ℂ") || braced(t).is_some() || interval(t) || power(t).is_some() || name_of(t).is_some_and(|n| is_family_name(&n) || letter(&n)) || own_stage(t) || numerals::is_stage(t) || call(t).is_some() || big(t).is_some() || product(t) || !outside(t, |c| OPERATIONS.contains(&c)).is_empty()
}

/// 組 `(A,B)` の成分のうち、数でないもの（集合・置換・その組）と分かる文か
fn component(text: &str, scope: &[String]) -> bool {
    let t = bare(text);
    sure_set(t) || settled(t) && !scope.contains(&name_of(t).unwrap_or_default()) || perms::read(text.trim(), scope, 0).is_some() || t.starts_with('(') && perms::parts(t).is_some_and(|v| v.iter().any(|p| component(p, scope)))
}

/// 内包 `{頭 ∣ 条件}` の頭が、集合・置換を成分に持つ組か
fn pairs(head: &str, cond: &str) -> bool {
    if perms::heads(head, cond, &perms::is_group) {
        return true;
    }
    let bound = outside(head, |c| c == '∈');
    let own = bound.first().map_or(head, |b| &head[..b.0]).trim();
    let Some(parts) = perms::parts(own).filter(|_| own.starts_with('(')) else { return false };
    let conds: Vec<&str> = if bound.is_empty() { vec![cond] } else { vec![head, cond] };
    let letters = perms::letters_over(&conds, &is_family);
    with_letters(&letters, || parts.iter().any(|p| name_of(p).is_some_and(|n| letters.contains(&n)) || !letters.is_empty() && component(p, &letters)))
}

/// 集合どうしの直積 `U×V` か（ベクトルの外積 a×b は違う）
fn product(t: &str) -> bool {
    let parts = split(t, |c| c == '×');
    parts.len() > 1 && parts.iter().all(|p| sure_set(p) || settled(p) || name_of(p).is_some_and(|n| is_set(&n)))
}

/// 条件の中で、集合の集合を動く文字 `U∈T`・`U⊆X` の名前
fn moving_sets(cond: &str) -> Vec<String> {
    read::conjuncts(cond).iter().filter_map(|p| match outside(p, |c| matches!(c, '∈' | '⊆' | '⊂')).as_slice() {
        [(k, c)] if *c != '∈' || is_family(&p[k + c.len_utf8()..]) => name_of(&p[..*k]),
        _ => None,
    }).collect()
}

/// 文が、集合の集合か（集合の位置の文の形から）
fn is_family(text: &str) -> bool {
    let t = bare(text);
    // 有限集合の商 A/R（quotient/finite.rs）
    if super::quotient::finite::is_quotient(t) {
        return true;
    }
    let ops = split(t, |c| OPERATIONS.contains(&c));
    if ops.len() > 1 {
        return ops.iter().any(|o| is_family(o));
    }
    if super::finite_topology::tops_of(t).is_some() || power(t).is_some() || digits::is(t) || from_algebra(t) || name_of(t).is_some_and(|n| is_family_name(&n)) {
        return true;
    }
    if numerals::is_stage(t) || call(t).is_some() || big(t).is_some() || t.strip_prefix("@bigcup").is_some_and(numerals::endless) {
        return true;
    }
    let factors = read::factors(t);
    if factors.len() > 1 {
        return factors.iter().any(|f| is_family(f));
    }
    let Some(inner) = braced(t) else { return false };
    let sides = split(inner, |c| c == '∣');
    match sides.as_slice() {
        [list] => {
            let items = split(list, |c| c == ',');
            items.iter().any(|i| sure_set(i)) || items.iter().all(|i| settled(i))
        }
        [head, cond] if pairs(head, cond) => true,
        [head, cond] => {
            // {X ⊆ A ∣ …}・{X ∈ 𝒫(A) ∣ …}
            if let [(k, c)] = outside(head, |c| matches!(c, '∈' | '⊆' | '⊂')).as_slice() {
                return *c != '∈' || is_family(&head[k + c.len_utf8()..]);
            }
            sure_set(head) || head.contains('×') && with_letters(&moving_sets(cond), || product(head)) || read::conjuncts(cond).iter().any(|p| match outside(p, |c| matches!(c, '∈' | '⊆' | '⊂')).as_slice() {
                [(k, c)] => p[..*k].trim() == *head && (*c != '∈' || is_family(&p[k + c.len_utf8()..])),
                _ => false,
            })
        }
        _ => false,
    }
}

/// 全部の行・式で呼ばれるので、字の並びだけで早く返す: 集合の集合が出てくるかもしれない文か
fn maybe(text: &str) -> bool {
    text.contains("_P}") || text.contains(super::quotient::FINITE) || text.contains("{Top}") || text.contains("{ideals}") || text.contains("filters}") || text.contains("@cupof") || text.contains("@capof") || text.contains("{wp}") || text.contains(['∅', '⦃']) || crate::expand::current_defs().views.iter().any(|c| c.label == LABEL) || text.contains(|c: char| c.is_ascii_digit()) && digits::on() || made(text)
}

/// 集合の集合を返す自作の定義を呼んでいるかもしれない文か（`p(1,2)=p(2,1)`）
fn made(text: &str) -> bool {
    text.contains('(')
        && rows(|lines| lines.iter().filter(|l| l.contains(['⦃', '∪'])).any(|l| {
            let head = l.split_once('=').map_or("", |p| p.0.trim());
            head.ends_with(')') && head.find('(').is_some_and(|k| k > 0 && !head[..k].ends_with('_') && text.contains(&head[..=k])) && maker(l).is_some()
        }))
}

/// 集合の集合か、∀・∃ が集合の集合を動く文か（段 `V_3` も）
fn about_families(text: &str) -> bool {
    let over = |q: &str| {
        text.match_indices(q).any(|(k, _)| {
            let rest = text[k + q.len()..].trim_start();
            matching(rest).filter(|_| rest.starts_with('(')).and_then(|e| rest[1..e].split_once('∈')).is_some_and(|(_, over)| is_family(over))
        })
    };
    read::words(text).any(|w| is_family_name(&w)) || ["@forall", "@exists", "@unique"].into_iter().any(over)
}

// ---------------------------------------------------------------------------
// 行
// ---------------------------------------------------------------------------

/// 定義を集めている間だけ、式の一覧の行を覚える
struct Rows;

impl Rows {
    fn set(lines: &[&str]) -> Rows {
        ROWS.with(|r| *r.borrow_mut() = lines.iter().map(|l| l.to_string()).collect());
        Rows
    }
}

impl Drop for Rows {
    fn drop(&mut self) {
        ROWS.with(|r| r.borrow_mut().clear());
    }
}

/// 定義の行 `F=右辺`
fn definition(line: &str) -> Option<(String, &str)> {
    let (left, right) = line.split_once('=')?;
    let name = name_of(left)?;
    let right = right.trim();
    (crate::expand::definable(&name) && outside(right, |c| RELATIONS.contains(&c)).is_empty()).then_some((name, right))
}

/// 集合の式の答えが数の有限集合なら、要素の分数の文
pub(crate) fn number_items(text: &str) -> Option<Vec<String>> {
    let set = read::set(text).ok()?;
    let one = |i: &Item| if let Item::Point(p) = i { p[0].q.as_ref().filter(|_| p.len() == 1).map(|q| q.0.to_string()) } else { None };
    set.items()?.iter().map(one).collect()
}

/// 区間の並びか、並べられる要素に決まる集合の文（決まらなければ None）
pub(crate) fn described(text: &str) -> Option<String> {
    let set = read::set(text).ok()?;
    let Set::Region(r) = &set else { return matches!(&set, Set::List(_)).then(|| set.text()) };
    let ends = || {
        let end = |e: &(f64, Expr, bool)| if e.0.is_finite() { super::setmath::number(&e.1).map(|n| Some((n, e.2))) } else { Some(None) };
        let spans = super::line_ends(&r.set, &crate::expand::sliders())?;
        let segs = spans.iter().map(|(a, b)| Some(Seg { lo: end(a)?, hi: end(b)? })).collect::<Option<Vec<_>>>()?;
        Some(value::segments_text(&segs))
    };
    r.text.clone().or_else(ends)
}

/// 集合の文の値（写像の両側。`views/mappings.rs`）
pub(crate) fn set_of(text: &str) -> Result<Set, String> {
    read::set(text)
}

/// 元の文の値（数・点・文字・集合）
pub(crate) fn member_of(text: &str) -> Result<Item, String> {
    crate::views::note_sliders(text, &crate::expand::sliders());
    read::item(text)
}

/// 数か点の式の値
pub(crate) fn item_at(e: &Expr) -> Result<Item, String> {
    read::point(e, "").map_err(|_| "値が決まりません".to_string())
}

/// 区間の並びの文
pub(crate) fn segments_text(segs: &[Seg]) -> String {
    value::segments_text(segs)
}

/// 数の文（分数は分数で）
pub(crate) fn number_text(n: &Num) -> String {
    value::num_text(n)
}

pub(crate) fn whole_item(k: i32) -> Item {
    Item::Point(vec![Num::whole(k)])
}

pub(crate) fn real_item(v: f64) -> Item {
    Item::Point(vec![Num::of(v)])
}

/// 読んだ集合の式の値
pub(crate) fn set_value(s: &SetE) -> Result<Set, String> {
    plain(s)
}

/// a にあって b に無い数（決まらないか、無ければ None）
pub(crate) fn missing(a: &SetE, b: &SetE) -> Option<Num> {
    order::includes(a, b)?.err()
}

/// 関数 `name` の値が、集合の全部の数で決まるか（決められなければ None）
pub(crate) fn defined_on(name: &str, on: &SetE) -> Option<bool> {
    let own = super::setmath::domain(&format!("({})", super::written(name))).ok()?;
    crate::claim::includes(on, &own, &crate::expand::sliders())
}

/// 要素が全部、数の有限集合の集合の集合なら、要素の文 `⦃1,2⦄`・`∅` の並び（代数の台に使う）
pub(crate) fn member_texts(text: &str) -> Result<Vec<String>, String> {
    let set = read::set(text)?;
    let Some(items) = set.items() else { return Err("有限個の集合の集まりにしてください".into()) };
    let fraction = |p: &[Num]| {
        let q = p[0].q.as_ref().filter(|_| p.len() == 1)?;
        Some(format!("(({})/({}))", q.0.numerator(), q.0.denominator()))
    };
    let one = |i: &Item| -> Option<String> {
        let Item::Set(s) = i else { return None };
        let v = s.items()?;
        if v.is_empty() {
            return Some("∅".into());
        }
        let texts = v.iter().map(|p| if let Item::Point(p) = p { fraction(p) } else { None }).collect::<Option<Vec<_>>>()?;
        Some(format!("⦃{}⦄", texts.join(",")))
    };
    items.iter().map(|i| one(i).ok_or_else(|| "元は、数を並べた有限集合にしてください".to_string())).collect()
}

/// 主張の関係
const RELATIONS: [char; 14] = ['∈', '∉', '∋', '⊆', '⊂', '⊊', '⊇', '⊃', '⊋', '⊄', '⊈', '⊉', '=', '≠'];

/// 行を見る
pub fn row(row: &Row) -> Result<Shaped, String> {
    // 頭の `1*` は、自作の定義の呼び出しを書き換えた行の、定義に見えないための印（`generic.rs`）
    let text = row.source.strip_prefix("1*").filter(|t| t.contains(crate::generic::MARK)).unwrap_or(row.source);
    TEXT.with(|t| *t.borrow_mut() = text.into());
    if let Some(t) = image_alone(text) {
        return Ok(Shaped::Rewrite(t));
    }
    if let Some(s) = image_claim(text, row.source)? {
        return Ok(Shaped::Scene(s));
    }
    if !maybe(text) {
        return Ok(Shaped::No);
    }
    // 関係の定義 x∼y⇔x△y∈I は、真偽を調べる文ではない
    if let Some((name, l, r, cond)) = text.contains('⇔').then(|| crate::parser::relation_head(text)).flatten() {
        // 数の関係としては読めないが、集合どうしの条件としては読めるもの（商 P/∼ で使う）
        let scope = [l, r].concat();
        let over_sets = crate::expand::relation_line(&name).is_none() || read::words(&cond).any(|w| is_family_name(&w));
        if over_sets && read::condition(&cond, &scope, 0).is_ok() {
            crate::expand::mark_def_line(&name, None);
            return Ok(Shaped::Scene(Scene::new(format!("{name} の定義"))));
        }
        return Ok(Shaped::No);
    }
    // 有限集合の商だけの行 A/R・Q=A/R の図は、quotient/finite.rs が描く
    let whole = |t: &str| super::quotient::finite::is_quotient(t);
    if whole(text) || definition(text).is_some_and(|d| whole(d.1)) {
        return Ok(Shaped::No);
    }
    // 整数の台を関係で割った商の、類の数 |ℤ/∼|
    if let Some(s) = super::quotient::integers::count(row, text) {
        return s;
    }
    PARTIAL.with(|p| p.set(false));
    let defs = crate::expand::current_defs();
    if let Some(t) = defs.views.iter().filter(|c| c.label == LABEL && c.line == text).find_map(|c| c.data.clone()?.downcast::<numerals::Tower>().ok()) {
        return t.row().map(Shaped::Scene);
    }
    if let Some(s) = digits::row(text) {
        return s.map(Shaped::Scene);
    }
    // 自作の定義 p(a,b)=⦃⦃a⦄,⦃a,b⦄⦄ の行（使い方の説明。集合だけを受ける s(A)=A∪⦃A⦄ は `generic.rs` が説明する）
    if let Some(params) = maker(text).filter(|_| crate::generic::definition(text).is_none() && text == row.source) {
        return Ok(Shaped::Scene(Scene::new(format!("{} の定義（集合の集合。{} に集合か数を渡して使います）", crate::expand::pretty_name(text.split('=').next().unwrap_or_default().trim()), params.join("・")))));
    }
    if ["@forall", "@exists", "@unique"].iter().any(|q| text.starts_with(q)) || !outside(text, |c| "∧∨¬⇒⇔".contains(c)).is_empty() {
        return logical(row, text);
    }
    // ほかの行で決めた族どうしの `F=G` は、定義でなく等しさの主張
    let own = |line: &str| line == text || crate::set_power::flat(line) == crate::set_power::flat(text);
    let twice = |name: &str, right: &str| crate::expand::current_defs().views.get(name).is_some_and(|c| c.label == LABEL && !own(&c.line)) && (name_of(right).is_some() || is_family(right));
    if let Some((name, right)) = definition(text).filter(|(n, r)| !twice(n, r) && text == row.source && numerals::stage(text.split('=').next().unwrap_or_default()).is_none()) {
        if row.params.contains_key(&name) || digits::is(right) || !is_family(right) {
            return counted(text).map_or(Ok(Shaped::No), |t| Ok(Shaped::Rewrite(t)));
        }
        let s = draw::scene(row, &read::set(right)?)?;
        // 一覧の文が A^2 を開いた形に変わっていても、この行の定義
        if crate::expand::current_defs().views.get(&name).is_some_and(|c| c.line != text) {
            crate::expand::mark_def_line(&name, Some(s.kind.clone()));
        }
        return Ok(Shaped::Scene(s));
    }
    let relations = outside(text, |c| RELATIONS.contains(&c));
    if relations.is_empty() {
        if (is_family(text) || tagged(text)) && outside(text, |c| "<>≤≥∧∨¬⇒⇔,;∣".contains(c)).is_empty() {
            return draw::scene(row, &read::set(text)?).map(Shaped::Scene);
        }
        return Ok(counted(text).map_or(Shaped::No, Shaped::Rewrite));
    }
    // 主張: どれかの辺が集合の集合か、集合が何かの要素か
    let sides = split(text, |c| RELATIONS.contains(&c));
    // 数字だけの 2 = 3・x = 3 は数の式のまま。2 ∈ 3・2 ⊆ 3 は、両側が数字か ∅ なら集合の文
    let bare_digit = |s: &&str| digits::is(s);
    let only = sides.iter().all(|s| bare_digit(s) || bare(s) == "∅") && sides.iter().any(|s| bare_digit(s));
    if only && relations.iter().all(|r| r.1 == '=') && sides.first().is_some_and(|s| bare(s) == "0") && bare(sides[sides.len() - 1]) == "∅" {
        return Ok(Shaped::No);
    }
    // 条件で書いた集合と数字 ⦃k∣1≤k≤3⦄ = 3（2 ∈ ⦃x∣0<x<5⦄ は、数の所属のまま）
    let mixed = relations.iter().enumerate().any(|(k, r)| {
        let set = |s: &str| braced(bare(s)).is_some();
        let (a, b) = (sides[k], sides[k + 1]);
        bare_digit(&b) && set(a) && r.1 != '∋' || bare_digit(&a) && set(b) && r.1 != '∈' && r.1 != '∉'
    });
    let family = mixed || sides.iter().any(|s| is_family(s) && !bare_digit(s)) || only && (relations.iter().any(|r| !matches!(r.1, '=' | '≠')) || sides.iter().any(|s| bare(s) == "∅")) || tagged(text);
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

/// 集合を値に持つ関数 $h(S)=S\cap\{1,2\}$ を使う文と等式・包含（[`sentence`]）。ほかの行なら None
fn image_claim(text: &str, source: &str) -> Result<Option<Scene>, String> {
    let known = |v: bool| if v { "成り立つ（真）" } else { "成り立たない（偽）" };
    if let Some(v) = sentence::endless(text) {
        return Ok(Some(Scene::new(known(v))));
    }
    if text.starts_with("@forall") || text.starts_with("@exists") {
        if !sentence::takes(text) {
            return Ok(None);
        }
        PARTIAL.with(|p| p.set(false));
        // ここで計算できない文は、今までの道へ
        let Ok(answer) = sentence::answer(text) else { return Ok(None) };
        return Ok(Some(match answer {
            sentence::Answer::Partial(k, n) => {
                let count = crate::timing::count_text;
                crate::timing::note_unfinished(&format!("外側の文字の元 {} 個のうち {} 個まで", count(n as f64), count(k as f64)));
                Scene::new("真偽は、まだ調べている途中です")
            }
            sentence::Answer::Known(v, at) if at.is_empty() => Scene::new(known(v)),
            sentence::Answer::Known(v, at) => Scene::new(format!("{}。{}: {}", known(v), if v { "例" } else { "反例" }, sentence::shown(&at))),
        }));
    }
    let relations = outside(text, |c| RELATIONS.contains(&c));
    // 具体化した集合の名前 `{hǀ…ǀ}` か、呼び出し
    let made = |s: &str| name_of(bare(s)).is_some_and(|n| n.contains(crate::generic::MARK) && is_set(&n)) || sentence::calls(s);
    if relations.is_empty() || !(text.contains(crate::generic::MARK) || text.contains('(')) || !outside(text, |c| "<>≤≥∧∨¬⇒⇔,;∣+-−".contains(c)).is_empty() {
        return Ok(None);
    }
    let sides = split(text, |c| RELATIONS.contains(&c));
    // k(S)=h(S) は、k の定義の行
    let head = sides[0].find('(').and_then(|k| name_of(&sides[0][..k]));
    if text == source && head.is_some_and(|n| crate::expand::current_defs().views.lines().iter().any(|l| *l == source && l.trim_start_matches('{').starts_with(n.as_str()))) && !sentence::closed(sides[0]) {
        return Ok(None);
    }
    // 1 要素の波括弧は、小数部分と同じ字で届く
    let sides: Vec<String> = sides.iter().map(|s| crate::textbook::braces::as_set(s).unwrap_or_else(|| s.to_string())).collect();
    if !sides.iter().flat_map(|s| split(s, |c| OPERATIONS.contains(&c))).any(made) {
        return Ok(None);
    }
    let sets = sides.iter().enumerate().all(|(k, s)| sentence::set_side(s) || matches!(relations.get(k), Some((_, '∈' | '∉'))));
    if !sets {
        return Ok(None);
    }
    PARTIAL.with(|p| p.set(false));
    let sides: Vec<&str> = sides.iter().map(String::as_str).collect();
    Ok(read::claim(&sides, &relations.iter().map(|r| r.1).collect::<Vec<_>>()).ok().map(Scene::new))
}

/// 具体化した集合の名前だけの行 `{hǀ…ǀ}`（$h(\varnothing)$ の行）を、集合と分かる文に（保存した行でも、数の並びと読まないように）
fn image_alone(text: &str) -> Option<String> {
    name_of(text).filter(|n| n.contains(crate::generic::MARK) && is_set(n))?;
    let point = match read::set(text).ok()?.items()?.first()? {
        Item::Point(p) if p.len() == 1 => "q",
        Item::Point(p) if p.len() == 2 => "(p,q)",
        _ => return None,
    };
    Some(format!("⦃{point}∣{point}∈{text}⦄"))
}

/// ∀・∃・かつ・またはの入った文。段か集合の集合が出てくるものだけ
fn logical(row: &Row, text: &str) -> Result<Shaped, String> {
    // フォン・ノイマンの自然数の文は、数の文に直して、数の判定に渡す（終わりの無い範囲も決まる）
    if let Some(t) = numerals::sentence(text) {
        return Ok(Shaped::Rewrite(t));
    }
    if !about_families(text) {
        return Ok(counted(text).map_or(Shaped::No, Shaped::Rewrite));
    }
    axioms::row(row, text).map(Shaped::Scene)
}

/// 定義の行 `F=⦃∅,⦃0⦄⦄`・`Q={cal_P}(A)`・段の行 `v_(n+1)=v_(n)∪⦃v_(n)⦄`
pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    if !line.contains(['∅', '⦃', '⊆']) && !line.contains(super::quotient::FINITE) && !line.contains("{Top}") && !line.contains("{ideals}") && !line.contains("filters}") && !line.contains("_(") && !line.contains("pof") && !line.contains("_P}") && !line.contains("{wp}") && known.claims.is_empty() {
        return None;
    }
    let found = known.claims.iter().filter(|c| c.label == LABEL).map(|c| c.name().to_string()).collect::<Vec<_>>();
    let _rows = Rows::set(known.lines);
    if line.contains("_(") {
        let before = FOUND.with(|f| f.replace(found.clone()));
        let tower = numerals::of(line, known.lines);
        FOUND.with(|f| *f.borrow_mut() = before);
        if let Some(t) = tower.filter(|t| !known.params.contains_key(&t.name) && !found.contains(&t.name)) {
            let mut c = Claim::new(LABEL, line, &[&t.name.clone()]);
            c.value = Some(|_, _, u| Err(format!("{0} の段は集合の集合なので、式の中では使えません（{0}_3 だけの行・A ∈ {0}_3・個数 |{0}_3| で使ってください）", u.name)));
            c.data = Some(Rc::new(t));
            return Some(c);
        }
    }
    let (name, right) = definition(line)?;
    if known.params.contains_key(&name) {
        return None;
    }
    // 集合と決まっている名前: 新しい書き方の定義と、条件・演算で決めた集合
    let sets = || {
        let new = |r: &str| r.trim() == "∅" || r.starts_with("(⦃") || r.starts_with("([") || braced(r).is_some_and(|i| i.contains('∣')) || !outside(r, |c| OPERATIONS.contains(&c)).is_empty();
        known.lines.iter().filter_map(|l| definition(l)).filter(|(_, r)| new(r)).map(|d| d.0).collect::<Vec<_>>()
    };
    let list = split(bare(right), |c| OPERATIONS.contains(&c)).iter().any(|r| braced(bare(r)).is_some_and(|i| outside(i, |c| c == '∣').is_empty()));
    let before = (FOUND.with(|f| f.replace(found)), SETS.with(|s| s.replace(if list { sets() } else { Vec::new() })));
    let hit = !digits::is(right) && is_family(right);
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

/// `{Top}(X)` で始まる文の、その後ろ
fn tops_rest(text: &str) -> Option<&str> {
    let rest = text.strip_prefix("{Top}")?.trim_start();
    let end = matching(rest).filter(|_| rest.starts_with('('))?;
    super::finite_topology::tops_of(&text[..text.len() - rest.len() + end + 1]).map(|_| &rest[end + 1..])
}

/// 個数の書き方（[`counted`]）が出てくる文か。出てこなければ、定義の表によらず、いつも替えない
pub(crate) fn counts(text: &str) -> bool {
    text.contains("abs(") || text.contains("{count}") || text.contains("@rank")
}

/// 式の文の中の、集合の集合の個数 `abs({cal_P}(A))`・`{count}(F)`・`{count} {cal_P}(A)` を、命令 `@setcount(…)` に替えた文（無ければ None）。
/// 解析器の字句の頭で呼ぶので、値の計算・定義・主張のどこに書いても同じ値になる
pub(crate) fn counted(text: &str) -> Option<String> {
    if !counts(text) || !maybe(text) && !super::mappings::functions::maybe(text) {
        return None;
    }
    let mut out = String::new();
    let mut rest = text;
    let mut hit = false;
    while let Some((at, head)) = ["abs(", "{count}", "@rank"].iter().filter_map(|h| Some((rest.find(h)?, *h))).min() {
        out.push_str(&rest[..at]);
        let after = rest[at + head.len() - usize::from(head == "abs(")..].trim_start();
        let found = if after.starts_with('(') {
            matching(after).map(|end| (after[1..end].trim(), &after[end + 1..]))
        } else {
            power_head(after).map(|p| p.1).or_else(|| tops_rest(after)).or_else(|| super::set_algebra::family_rest(after)).map(|r| (after[..after.len() - r.len()].trim(), r))
        };
        match found.filter(|(inner, _)| is_family(inner) || super::mappings::functions::is(inner)) {
            Some((inner, r)) => {
                hit = true;
                // フォン・ノイマンの自然数の段の個数 |v_n| は n
                let command = if head == "@rank" { "setrank" } else { "setcount" };
                let size = numerals::size(inner).unwrap_or_else(|| format!("@{command}({})", super::setmath::hidden(inner)));
                out.push_str(&size);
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
    TEXT.with(|t| *t.borrow_mut() = text.clone());
    // 写像の集まり Y^X の個数（文書 42 の ST3）
    if let Some(n) = super::mappings::functions::count(&text) {
        return n.map(|n| Val::S(Expr::Num(n)));
    }
    let set = crate::timing::whole(|| read::set(&text))?;
    count_of(&set).map(Val::S).ok_or_else(|| match open_letters::of(&set) {
        Some(n) => format!("{n} の値が決まっていないので、{} の要素の個数を決められません", set.text()),
        None => format!("{} の要素は無限個です", set.text()),
    })
}

/// 要素の数の式。f64 で正確に書けない大きさの冪集合は、2 の累乗のまま（|𝒫(A)| = 2¹⁰⁰ を厳密に比べられるように）
fn count_of(set: &Set) -> Option<Expr> {
    match set {
        Set::Power(b) if b.count()? >= 53.0 => Some(Expr::Bin(crate::parser::BinOp::Pow, Box::new(Expr::Num(2.0)), Box::new(count_of(b)?))),
        _ => set.count().map(Expr::Num),
    }
}

/// 命令 `@setrank(…)` の値: 集合の階数（元の階数 + 1 のうち、いちばん大きいもの。文書 31 の LF7）
pub(super) fn rank(_: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [Expr::Var(name)] = args else { return Err("階数の書き方が読めません".into()) };
    let text = super::setmath::shown_text(name).ok_or("階数の書き方が読めません")?;
    read::rank(&crate::timing::whole(|| read::set(&text))?).map(|n| Val::S(Expr::Num(n)))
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
    let points = |l: crate::line_set::LineSet| l.spans.iter().map(|s| Seg::of_span(s).as_point().cloned()).collect::<Option<Vec<Num>>>();
    let values = match super::setmath::solved(cond, &var).ok().flatten().filter(|l| l.complete).and_then(points) {
        Some(v) => v,
        None => integers(cond, std::slice::from_ref(&var))?.into_iter().filter_map(|v| v.first().copied()).map(Num::of).collect(),
    };
    let at = |v: &Num| {
        let e = crate::expand::expand(&point.substitute(&|n: &str| (n == var).then(|| v.expr())), &sliders).ok()?;
        crate::logic::components(&e).iter().map(super::setmath::number).collect::<Option<Vec<_>>>().map(Item::Point)
    };
    values.iter().map(at).collect()
}

/// 整数の点の集合
enum Whole {
    /// 有限個
    Points(Vec<Vec<f64>>),
    /// 無限個（どこまで遠くへ行っても入る箱がある）
    Infinite,
    /// 決められない（無限個かもしれない・範囲が広すぎる・時間が足りない）
    Unknown,
}

/// [`whole_points`] が有限個と分かるときの点
pub(crate) fn integers(cond: &Formula, vars: &[String]) -> Option<Vec<Vec<f64>>> {
    if let Whole::Points(p) = whole_points(cond, vars)? { Some(p) } else { None }
}

/// 整数の点の集合 $\{(a,b)\in\mathbb Z^2\mid a^2+b^2=48\}$ が有限個と分かるときの、点の全部
pub(crate) fn integer_members(s: &SetE) -> Option<Vec<Vec<f64>>> {
    let mut s = super::terms::open(s.clone());
    for _ in 0..32 {
        let SetE::Named(n) = &s else { break };
        s = crate::expand::set_def(n)?;
    }
    let SetE::Builder { point, cond } = &s else { return None };
    let vars: Vec<String> = crate::bound::distinct_names(point)?.into_iter().map(String::from).collect();
    integers(cond, &vars)
}

/// 整数の点の集合 {(x, y) ∈ ℤ² ∣ 条件} の個数（無限個なら ∞、決められなければ誤り、整数の点の集合でなければ None）
pub(super) fn whole_count(s: &SetE) -> Option<Result<f64, String>> {
    let mut s = super::terms::open(s.clone());
    for _ in 0..32 {
        let SetE::Named(n) = &s else { break };
        s = crate::expand::set_def(n)?;
    }
    let SetE::Builder { point, cond } = &s else { return None };
    let vars: Vec<String> = crate::bound::distinct_names(point)?.into_iter().map(String::from).collect();
    Some(match whole_points(cond, &vars)? {
        Whole::Points(p) => Ok(p.len() as f64),
        Whole::Infinite => Ok(f64::INFINITY),
        Whole::Unknown => Err("整数の点の個数を決められません（無限個あるか、範囲が広すぎます）".into()),
    })
}

/// 整数の点の集合の条件を、文字ごとの所属（ℕ か）と、そのほかの条件に分ける。どれかの文字の所属が無ければ None
pub(super) fn integer_conditions(cond: &Formula, vars: &[String]) -> Option<(Vec<bool>, Vec<Formula>)> {
    let point = if let [v] = vars { Expr::Var(v.clone()) } else { Expr::Tuple(vars.iter().map(|v| Expr::Var(v.clone())).collect()) };
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let natural = |s: &SetE| if let SetE::Numbers(c @ ('ℤ' | 'ℕ')) = s { Some(*c == 'ℕ') } else { None };
    let mut kinds: Vec<Option<bool>> = vec![None; vars.len()];
    let mut rest = Vec::new();
    for f in &parts {
        match f {
            Formula::In(p, SetE::Product(v)) if *p == point && v.len() == vars.len() && v.iter().all(|s| natural(s).is_some()) => {
                kinds.iter_mut().zip(v).for_each(|(k, s)| *k = Some(k.unwrap_or(false) || natural(s) == Some(true)));
            }
            Formula::In(Expr::Var(n), s) if natural(s).is_some() && vars.contains(n) => {
                let k = &mut kinds[vars.iter().position(|v| v == n)?];
                *k = Some(k.unwrap_or(false) || natural(s) == Some(true));
            }
            f => rest.push(f.clone()),
        }
    }
    Some((kinds.into_iter().collect::<Option<_>>()?, rest))
}

/// 1 次の不等式だけで決まる、2 つ以上の文字の整数の点の個数。点を並べないので、多くてもよい
pub(super) fn polygon_count(s: &SetE) -> Option<f64> {
    use crate::logic::Op;
    let mut s = s.clone();
    for _ in 0..32 {
        let SetE::Named(n) = &s else { break };
        s = crate::expand::set_def(n)?;
    }
    let SetE::Builder { point, cond } = &s else { return None };
    let vars: Vec<String> = crate::bound::distinct_names(point)?.into_iter().map(String::from).collect();
    let vars = vars.as_slice();
    if vars.len() < 2 {
        return None;
    }
    let (natural, rest) = integer_conditions(cond, vars)?;
    let params = crate::expand::sliders();
    let clauses = crate::logic::clauses(&Formula::And(rest), vars, &crate::expand::set_def).ok()?;
    let [lits] = clauses.as_slice() else { return None };
    let mut list = Vec::new();
    for l in lits {
        let gap = crate::expand::expand(&crate::diff::sub(l.l.clone(), l.r.clone()), &params).ok()?;
        let half = crate::integer_ranges::halves(&gap, l.op, vars, &|n| params.get(n).filter(|v| v.im == 0.0).map(|v| v.re));
        if half.is_empty() || l.op == Op::Ne {
            return None;
        }
        list.extend(half);
    }
    for (v, _) in vars.iter().zip(&natural).filter(|x| *x.1) {
        list.extend(crate::integer_ranges::halves(&crate::diff::sub(Expr::Num(1.0), Expr::Var(v.clone())), Op::Le, vars, &|_| None));
    }
    crate::integer_ranges::count(&list, vars.len())
}

/// 整数の条件 {n ∈ ℤ ∣ n² < 10}・{(x, y) ∈ ℤ² ∣ x² + y² ≤ 4} に入る点の全部。整数という条件を外した式を、箱の上の区間演算で調べ、
/// 入らないと言える箱を捨てながら半分に割っていき、残った整数の点を 1 つずつ条件で確かめる。整数の条件でなければ None
fn whole_points(cond: &Formula, vars: &[String]) -> Option<Whole> {
    use crate::interval::{Interval, Range};
    use crate::logic::Op;
    const FAR: f64 = 1048576.0;
    /// 残す点の数と時間 [ms] の限り（超えたら答えない）
    const MOST: usize = 50_000;
    const TIME: f64 = 1500.0;
    let point = if let [v] = vars { Expr::Var(v.clone()) } else { Expr::Tuple(vars.iter().map(|v| Expr::Var(v.clone())).collect()) };
    let (natural, rest) = integer_conditions(cond, vars)?;
    // ∃・∀ のある条件は、ほかの条件で並べた点を入れて、1 つずつ決める
    let (hard, mut rest): (Vec<Formula>, Vec<Formula>) = rest.into_iter().partition(crate::judge::quantified);
    if !hard.is_empty() && rest.is_empty() {
        return None;
    }
    // ℕ は 1 から（式の条件に足し、調べる箱も 1 から始める）
    let at_least_one = |v: &String| Formula::Chain(crate::parser::Chain { exprs: vec![Expr::Var(v.clone()), Expr::Num(1.0)], rels: vec![crate::parser::Rel::Ge], pos: vec![0, 0] });
    rest.extend(vars.iter().zip(&natural).filter(|p| *p.1).map(|p| at_least_one(p.0)));
    let rest = Formula::And(rest);
    let params = crate::expand::sliders();
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    let clauses = crate::logic::clauses(&rest, vars, &crate::expand::set_def).ok()?;
    let mut tests = Vec::new();
    // 1 次の不等式から決まる、文字ごとの端（「または」の全部を覆う箱）
    let mut frame: Option<Vec<(f64, f64)>> = None;
    for c in &clauses {
        let mut lits = Vec::new();
        let mut linear = Vec::new();
        let mut gaps = Vec::new();
        for l in c {
            let gap = Expr::Bin(crate::parser::BinOp::Sub, Box::new(l.l.clone()), Box::new(l.r.clone()));
            // 同じ式どうしの積は 2 乗に（区間演算で負にならないように。ノルムの √ の中）
            let square = |e: &Expr| match e {
                Expr::Bin(crate::parser::BinOp::Mul, a, b) if a == b => Some(Expr::Bin(crate::parser::BinOp::Pow, a.clone(), Box::new(Expr::Num(2.0)))),
                _ => None,
            };
            // |a + bi| は √(a² + b²) に（展開は |z|² を z·conj z にするので、その前に）
            let gap = crate::expand::lattice::real_sizes(&gap, vars, &params);
            let gap = crate::expand::expand(&gap, &params).ok()?.rewrite(&square);
            linear.extend(crate::integer_ranges::halves(&gap, l.op, vars, &|n| params.get(n).filter(|v| v.im == 0.0).map(|v| v.re)));
            gaps.push((gap.clone(), l.op));
            // 割り切る v ∣ N（N は 0 でない数）なら |v| ≤ |N|
            let most = match (&l.l, l.op, &l.r) {
                (Expr::Call(crate::functions::Func::Mod, a), Op::Eq, Expr::Num(0.0)) => match a.as_slice() {
                    // 割る側が 1 つの項 cxᵃyᵇ なら |x|ᵃ ≤ |N/c|（d² ∣ 87・ab ∣ 60）
                    [n, m] => super::setmath::number(n).map(|n| n.v.abs()).filter(|n| *n > 0.0).map(|n| crate::integer_bounds::divisor_ends(m, n, vars, &|v| params.get(v).filter(|v| v.im == 0.0).map(|v| v.re))),
                    _ => None,
                },
                _ => None,
            }
            .unwrap_or_default();
            lits.push((crate::eval::Program::compile_with(&gap, &names, &params).ok()?, l.op, most));
        }
        // 文字が 2 つ以上のときだけ（1 つなら、区間演算でそのまま端が分かる）
        match crate::integer_ranges::bounds(if vars.len() > 1 { &linear } else { &[] }, vars.len()) {
            crate::integer_ranges::Bounds::Empty => continue,
            crate::integer_ranges::Bounds::Box(mut b) => {
                b.iter_mut().zip(&natural).filter(|x| *x.1).for_each(|(b, _)| b.0 = b.0.max(1.0));
                crate::integer_bounds::tighten(&gaps, vars, &|n| params.get(n).filter(|v| v.im == 0.0).map(|v| v.re), &mut b);
                frame = Some(match frame.take() {
                    Some(f) => f.iter().zip(&b).map(|(p, q)| (p.0.min(q.0), p.1.max(q.1))).collect(),
                    None => b,
                })
            }
        }
        tests.push(lits);
    }
    let Some(frame) = frame else { return Some(Whole::Points(Vec::new())) };
    // 余り・床のある式（割り切る d ∣ n）は、跳びのある式の区間演算で
    let range = |p: &crate::eval::Program, b: &[Interval]| match p.eval_interval(b) {
        Range::Unknown => {
            let d = p.eval_interval_dec(b);
            if d.dec == crate::interval::Dec::Trv || d.lo > d.hi { Range::Unknown } else { Range::Known(Interval::new(d.lo, d.hi)) }
        }
        known => known,
    };
    // 箱の中に入る点があるかもしれないか
    let may = |b: &[Interval]| {
        tests.iter().any(|c| {
            c.iter().all(|(p, op, most)| !most.iter().any(|(k, n)| b[*k].lo > *n || b[*k].hi < -*n) && match (range(p, b), op) {
                (Range::Unknown, _) | (_, Op::Ne) => true,
                (Range::Known(i), Op::Lt | Op::Le) => i.lo <= 0.0,
                (Range::Known(i), Op::Eq) => i.lo <= 0.0 && i.hi >= 0.0,
            })
        })
    };
    // 箱の中の点が全部入るか
    let all = |b: &[Interval]| {
        tests.iter().any(|c| {
            c.iter().all(|(p, op, _)| match (range(p, b), op) {
                (Range::Known(i), Op::Lt) => i.hi < 0.0,
                (Range::Known(i), Op::Le) => i.hi <= 0.0,
                (Range::Known(i), Op::Ne) => i.lo > 0.0 || i.hi < 0.0,
                _ => false,
            })
        })
    };
    // 外側: 座標 1 つが遠く、ほかは何でもよい所（4 乗しても桁あふれしない大きさまで）
    let any: Vec<Interval> = natural.iter().zip(&frame).map(|(n, f)| Interval::new(f.0.max(if *n { 1.0 } else { -1e70 }), f.1.min(1e70))).collect();
    let mut unknown = false;
    for k in 0..vars.len() {
        for far in [Interval::new(FAR, 1e70), Interval::new(-1e70, -FAR)] {
            if natural[k] && far.hi < 0.0 || any[k].hi < far.lo || any[k].lo > far.hi {
                continue;
            }
            let mut b = any.clone();
            b[k] = Interval::new(far.lo.max(any[k].lo), far.hi.min(any[k].hi));
            if may(&b) {
                // 遠くの箱（ほかの座標は、原点の近くのどれか 1 点か、同じ側の遠く）が丸ごと入れば、無限個
                let near = [-2.0, -1.0, 0.0, 1.0, 2.0].map(|v| Interval::new(v, v));
                let endless = near.iter().chain([&far]).any(|o| {
                    let mut c = vec![*o; vars.len()];
                    c[k] = far;
                    all(&c)
                });
                if endless && hard.is_empty() {
                    return Some(Whole::Infinite);
                }
                unknown = true;
            }
        }
    }
    if unknown {
        return Some(Whole::Unknown);
    }
    let start = crate::timing::now_ms();
    let (mut stack, mut near, mut seen) = (vec![any.iter().map(|i| (i.lo.max(-FAR), i.hi.min(FAR))).collect::<Vec<_>>()], Vec::new(), 0usize);
    while let Some(b) = stack.pop() {
        seen += 1;
        let late = seen % 256 == 0 && crate::timing::now_ms() - start > TIME;
        if late {
            crate::timing::note_cut();
        }
        if near.len() > MOST || late {
            return Some(Whole::Unknown);
        }
        // 範囲の空の箱（3y = 1 の y ∈ ℕ は 1 ≤ y ≤ 0）に点は無い。分けても空のままなので、時間切れまで終わらなかった
        if b.iter().any(|(l, h)| l > h) {
            continue;
        }
        if !may(&b.iter().map(|(l, h)| Interval::new(*l, *h)).collect::<Vec<_>>()) {
            continue;
        }
        let (k, width) = b.iter().map(|(l, h)| h - l).enumerate().fold((0, -1.0), |a, c| if c.1 > a.1 { c } else { a });
        if width == 0.0 {
            near.push(b.iter().map(|p| p.0).collect::<Vec<f64>>());
            continue;
        }
        // 端が整数の箱を、重ならない 2 つに
        let half = ((b[k].0 + b[k].1) / 2.0).floor();
        let (mut lower, mut upper) = (b.clone(), b);
        lower[k].1 = half;
        upper[k].0 = half + 1.0;
        stack.push(lower);
        stack.push(upper);
    }
    near.sort_by(|a, b| a.iter().zip(b).map(|(a, b)| a.total_cmp(b)).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal));
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, &params);
    let mut found = Vec::new();
    let put = |f: &Formula, v: &[f64]| crate::logic::substitute(f, &|n: &str| vars.iter().position(|m| m == n).map(|k| Expr::Num(v[k])));
    let folds = std::cell::Cell::new(false);
    let _ = rest.rewrite_exprs(&|e| {
        folds.set(folds.get() || matches!(e, Expr::Binder { op, .. } if matches!(op.as_str(), "sum" | "prod")) || matches!(e, Expr::Index { name, .. } if crate::expand::seq_def(name).is_some()));
        None
    });
    let summed = folds.get();
    for (k, v) in near.into_iter().enumerate() {
        if k % 256 == 255 && crate::timing::now_ms() - start > 2.0 * TIME {
            return Some(Whole::Unknown);
        }
        let inside = match x.satisfies(vars, &rest, &v) {
            // 和・漸化式の項は f64 で足すと最後の桁がずれる（Σ 9!/j! = 986410.000000004）ので、番号を入れた文を正確に
            Ok(_) if summed => crate::expand::isolated(|| crate::judge::truth(&put(&rest, &v), &params))?,
            Ok(b) => b,
            // 値の無い条件（mod(10, 0) など）のある点は、所属の判定で
            Err(_) => {
                let at = if let [v] = v.as_slice() { Expr::Num(*v) } else { Expr::Tuple(v.iter().map(|v| Expr::Num(*v)).collect()) };
                match crate::claim::line::belongs(&at, &SetE::Builder { point: point.clone(), cond: Box::new(rest.clone()) }, &params)? {
                    (crate::belongs::Answer::Yes, false) => true,
                    (crate::belongs::Answer::No, false) => false,
                    _ => return None,
                }
            }
        };
        let mut kept = inside;
        for f in hard.iter().filter(|_| inside) {
            kept &= crate::expand::isolated(|| crate::judge::truth(&put(f, &v), &params))?;
        }
        if kept {
            found.push(v);
        }
    }
    Some(Whole::Points(found))
}

/// 数の有限集合の値の式（有限個に決まらなければ None）
pub(super) fn finite_values(s: &SetE) -> Option<Vec<Expr>> {
    plain(s).ok()?.items()?.iter().map(|i| if let Item::Point(p) = i { Some(p.first()?.expr()).filter(|_| p.len() == 1) } else { None }).collect()
}

/// 有限集合の直積から、条件で選んだ点
fn chosen(s: &SetE, params: &crate::eval::Params) -> Option<Vec<Vec<f64>>> {
    let mut s = s.clone();
    for _ in 0..32 {
        let SetE::Named(n) = &s else { break };
        s = crate::expand::set_def(n)?;
    }
    let SetE::Builder { point, cond } = &s else { return None };
    let Some(m) = crate::relation::finite::members(point, cond, params) else {
        let vars: Vec<String> = crate::bound::distinct_names(point)?.into_iter().map(String::from).collect();
        return if vars.len() > 1 { integers(cond, &vars) } else { None };
    };
    (m.checked == m.total && m.edges == 0).then_some(m.inside)
}

/// 有限個の点に決まる集合の、要素の個数（無限個・決まらないものは None）
pub(crate) fn finite_count(s: &SetE) -> Option<f64> {
    elements(s).map(|v| v.len() as f64)
}

/// 計算の丸めで少しずれた、同じ点 $(\cos2\pi,\sin2\pi)$・$(1,0)$ を 1 つにする。近いのに同じかどうかを式から決められない点があれば None
/// （個数を言わない）
fn merged(mut points: Vec<Vec<Num>>) -> Option<Vec<Vec<Num>>> {
    const NEAR: f64 = 1e-9;
    points.sort_by(|a, b| a.iter().zip(b).map(|(a, b)| a.v.total_cmp(&b.v)).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal));
    let defs = crate::expand::current_defs();
    let params = crate::expand::sliders();
    let close = |a: &Num, b: &Num| (a.v - b.v).abs() <= NEAR * (1.0 + a.v.abs());
    let same = |a: &Num, b: &Num| -> Option<bool> {
        if let (Some(p), Some(q)) = (&a.q, &b.q) {
            return Some(p == q);
        }
        let gap = crate::diff::sub(a.expr(), b.expr());
        let t = crate::exact::convert::Converter::new(&defs, &params).term(&gap).ok()?;
        crate::exact::ball::is_zero(&t, &mut Vec::new())
    };
    let mut out: Vec<Vec<Num>> = Vec::with_capacity(points.len());
    for p in points {
        let mut again = false;
        for o in out.iter().rev().take_while(|o| p.first().zip(o.first()).is_none_or(|(a, b)| close(a, b))) {
            if o.len() != p.len() || !o.iter().zip(&p).all(|(a, b)| close(a, b)) {
                continue;
            }
            let equal: Vec<Option<bool>> = o.iter().zip(&p).map(|(a, b)| same(a, b)).collect();
            if equal.contains(&Some(false)) {
                continue;
            }
            if equal.contains(&None) {
                return None;
            }
            again = true;
            break;
        }
        if !again {
            out.push(p);
        }
    }
    Some(out)
}

/// 関係の合成 $S\circ R$・逆関係 $R^{-1}$（名前の付いたもの・$\{(x,z)\mid(x,z)\in S\circ R\}$ も）の、組すべて。合成・逆関係でなければ None、
/// 有限個と分からなければ Some(None)
#[allow(clippy::option_option)]
fn related(s: &SetE) -> Option<Option<Vec<Vec<Num>>>> {
    let mut s = s.clone();
    for _ in 0..32 {
        s = match &s {
            SetE::Named(n) => crate::expand::set_def(n)?,
            SetE::Builder { point, cond } if crate::bound::distinct_names(point).is_some() => match &**cond {
                Formula::In(p, inner) if p == point => inner.clone(),
                _ => return None,
            },
            SetE::Compose(..) | SetE::Inverse(_) => {
                let points = crate::claim::finite_points(&s, &crate::expand::sliders());
                return Some(points.map(|v| v.iter().map(|p| p.iter().map(|x| Num::of(*x)).collect()).collect()));
            }
            _ => return None,
        };
    }
    None
}

/// 数・点の有限集合の要素の全部（小さい順。文書 33 の TI13）。有限個に決まらなければ None
pub(crate) fn elements(s: &SetE) -> Option<Vec<Vec<Num>>> {
    if let Some(found) = related(s) {
        return found;
    }
    merged(plain(s).ok()?.items()?.iter().map(|i| if let Item::Point(p) = i { Some(p.clone()) } else { None }).collect::<Option<_>>()?)
}

/// 約数の集合 {d ∈ ℕ ∣ d ∣ 12}・{d ∈ ℕ ∣ ∃k ∈ ℕ, 12 = dk}: 候補は約数だけなので、1 つずつ条件を調べれば全部（文書 33 の TI13）
pub(crate) fn divided(s: &SetE, params: &crate::eval::Params) -> Option<Vec<Vec<f64>>> {
    let mut s = s.clone();
    for _ in 0..32 {
        let SetE::Named(n) = &s else { break };
        s = crate::expand::set_def(n)?;
    }
    let SetE::Builder { point: Expr::Var(v), cond } = &s else { return None };
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    // 整数と書いてある d だけ（実数の d は mod(12, d) = 0 の分数の解も持つ）
    let given = |c: char| parts.iter().any(|f| matches!(f, Formula::In(Expr::Var(w), SetE::Numbers(d)) if w == v && *d == c));
    if !given('ℕ') && !given('ℤ') {
        return None;
    }
    let mut out = Vec::new();
    for d in crate::judge::divisors(cond, v, params)? {
        let at = crate::logic::substitute(cond, &|w: &str| (w == v).then_some(Expr::Num(d)));
        if crate::judge::holds(&at, params)? {
            out.push(vec![d]);
        }
    }
    out.sort_by(|a, b| a[0].total_cmp(&b[0]));
    // d ∣ n は d ≥ 1 で割り切れること（文書 26 の D8）。ℤ の中の約数でも負の数を数えていないので、そう言う
    if !given('ℕ') && !out.iter().any(|d| d[0] < 0.0) {
        crate::expand::add_note("d ∣ n は正の約数 d ≥ 1 だけ");
    }
    Some(out)
}

/// 有限集合の点の、式のままの並び（重なりは 1 つに。有限個と分からなければ None）
pub(crate) fn exact_points(s: &SetE, params: &crate::eval::Params) -> Option<Vec<Vec<Num>>> {
    let all = Set::of(listing::points(s, params)?.into_iter().map(Item::Point).collect());
    all.items()?.iter().map(|i| if let Item::Point(p) = i { Some(p.clone()) } else { None }).collect()
}

/// スライダーにも定義にも無い、小文字の名前か
fn free_letter(n: &str) -> bool {
    n.starts_with(char::is_lowercase) && !crate::expand::sliders().contains_key(n) && !crate::expand::is_defined(n) && crate::expand::defined_point(n).is_none()
}

/// 値を決めていない文字 `n` を、数でなく元の名前（札）と読んでよいか: 式の一覧か今の行のどこかで、部分集合を取るもとの集合
/// $\mathcal P(\{a,b,c\})$・$X\subseteq\{a,b,c\}$・$\mathcal P(A)$ に並べてある小文字だけ（ほかは、スライダーの付け忘れとして誤りにする）
fn letter(n: &str) -> bool {
    if !free_letter(n) {
        return false;
    }
    let defs = crate::expand::current_defs();
    let own = TEXT.with(|t| t.borrow().clone());
    let carriers = crate::algebra::carriers();
    let lines: Vec<&str> = defs.views.lines().into_iter().chain([own.as_str()]).chain(carriers.iter().map(String::as_str)).collect();
    let named = |t: &str| -> Option<String> {
        let name = name_of(t)?;
        lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| name_of(h).is_some_and(|x| x == name)).map(|p| bare(p.1).to_string()))
    };
    let lists = |t: &str| {
        let t = bare(t).to_string();
        let t = if braced(&t).is_some() { t } else { named(&t).unwrap_or_default() };
        braced(&t).is_some_and(|i| split(i, |c| c == ',').iter().any(|e| name_of(e).is_some_and(|x| x == n) || (*e == n)))
    };
    lines.iter().any(|l| {
        POWERS.iter().flat_map(|p| l.match_indices(p).map(|(k, m)| k + m.len())).chain(l.match_indices('⊆').map(|(k, m)| k + m.len())).any(|k| {
            let rest = l[k..].trim_start();
            match rest.chars().next() {
                Some('(' | '⦃') => matching(rest).is_some_and(|e| lists(&rest[..e + rest[e..].chars().next().map_or(1, char::len_utf8)])),
                _ => lists(&rest[..rest.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(rest.len())]),
            }
        })
    })
}

/// 元の名前（札）を並べた集合と、その演算・等式だけの文 $\{a\}\triangle\{a,b\}=\{b\}$ か
fn tagged(text: &str) -> bool {
    // (読める部品だけか, 札を並べた集合があるか)
    fn seen(s: &str) -> (bool, bool) {
        let parts = split(bare(s), |c| OPERATIONS.contains(&c));
        if parts.len() > 1 {
            return parts.iter().map(|p| seen(p)).fold((true, false), |a, b| (a.0 && b.0, a.1 || b.1));
        }
        let t = bare(s);
        let listed = braced(t).is_some_and(|i| !i.is_empty() && split(i, |c| c == ',').iter().all(|e| name_of(e).is_some_and(|n| letter(&n))));
        (listed || t == "∅" || name_of(t).is_some_and(|n| is_set(&n)), listed)
    }
    let sides = split(text, |c| RELATIONS.contains(&c));
    sides.iter().map(|s| seen(s)).fold((true, false), |a, b| (a.0 && b.0, a.1 || b.1)) == (true, true)
}

/// 札を並べた集合が入った、集合の演算の文か（1 つずつの集合に分けて計算する。数の集合の道は、札を知らない）
fn labelled(text: &str) -> bool {
    let parts = split(text, |c| OPERATIONS.contains(&c));
    parts.len() > 1 && parts.iter().any(|p| labelled(bare(p)) || braced(bare(p)).is_some_and(|i| split(i, |c| c == ',').iter().any(|e| name_of(e).is_some_and(|n| letter(&n)))))
}

/// 数・点・集合の文の値（文字の無い式）
pub(crate) fn item_of(text: &str) -> Result<Item, String> {
    read::elem(text, &[], 0)?.value(&mut Vec::new())
}

/// 集合の文の値
pub(crate) fn value_of(text: &str) -> Result<Set, String> {
    read::set(text)
}

/// 集合の文の、文字を並べた元の名前（数だけの集合・並べられない集合は None）
pub(crate) fn letters_of(text: &str) -> Option<Vec<String>> {
    let set = read::set(text).ok()?;
    let items = set.items()?;
    items.iter().any(|i| matches!(i, Item::Tag(_))).then(|| items.iter().map(Item::text).collect())
}

/// ふつうの集合の値（区間・条件の集合は、有限個の点なら並べる）
fn plain(s: &SetE) -> Result<Set, String> {
    let params = crate::expand::sliders();
    if let Some(e) = crate::expand::broken_use(s) {
        return Err(e);
    }
    let s = &super::set_size::lettered(super::terms::open(s.clone()));
    let dims = crate::logic::arity(s, &crate::expand::set_def)?;
    if let Some(p) = super::setmath::points(s) {
        return Ok(Set::of(p.into_iter().map(Item::Point).collect()));
    }
    // 丸めた値どうしは、同じかを等号で決められない（0.1 + 0.2 と 0.3）ので、整数だけ
    if let Some(p) = crate::relation::enumerate(s, &params).filter(|l| l.iter().flatten().all(|v| v.fract() == 0.0 && v.abs() < 9e15)) {
        return Ok(Set::of(p.into_iter().map(|p| Item::Point(p.into_iter().map(Num::of).collect())).collect()));
    }
    // 条件で選んだ有限集合の点 {(a,b) ∈ F×F ∣ a+b = 4}（すべての点を調べ終わり、境目の点が無いときだけ）
    if let Some(p) = chosen(s, &params) {
        return Ok(Set::of(p.into_iter().map(|p| Item::Point(p.into_iter().map(Num::of).collect())).collect()));
    }
    if let Some(p) = if dims == 1 { divided(s, &params) } else { None } {
        return Ok(Set::of(p.into_iter().map(|p| Item::Point(p.into_iter().map(Num::of).collect())).collect()));
    }
    let segs = if dims <= 1 { super::setmath::segments(s) } else { None };
    if let Some(p) = segs.as_ref().and_then(|v| v.iter().map(Seg::as_point).collect::<Option<Vec<_>>>()) {
        return Ok(Set::of(p.into_iter().map(|v| Item::Point(vec![v.clone()])).collect()));
    }
    if let Some(items) = solved(s) {
        return Ok(Set::of(items));
    }
    if let Some(p) = listing::points(s, &params) {
        return Ok(Set::of(p.into_iter().map(Item::Point).collect()));
    }
    // 複素数の方程式の解 {z ∈ ℂ ∣ z³ = 1}（文書 26 の SN19）
    if let Some(found) = super::complex_sets::roots(s, &params) {
        if found == SetE::Empty {
            return Ok(Set::of(Vec::new()));
        }
        if let Some(p) = super::setmath::points(&found) {
            return Ok(Set::of(p.into_iter().map(Item::Point).collect()));
        }
    }
    Ok(Set::Region(Rc::new(value::Region { text: segs.map(|v| value::segments_text(&v)), set: s.clone() })))
}
