//! 番号の付いた連立の微分方程式（教科書の書き方のまま）: `\dot x_i = x_{i+1} - x_{i-1}`・`i = 1, …, n`・`x_0 = x_n`・`x(0) = e_1`。行はいくつに分けてもよい。
//!
//! - 流れ: [`open`] が、式の一覧から番号つきの式の行と、その名前の条件の行を見つけて `@odesys(番号)` に替える（行の文は [`TEXTS`]。ほかの機能が
//!   `x_0 = …`・`x(0) = e_1` を数列・関数・座標として読まないように、いちばん先に）→ [`claim`] が名前 x を引き受ける →
//!   [`row`] が式の行を描き、[`value`] がほかの行の `x_2(1)`・`x_2(t)`・`Σ x_i(t)²` を値か関数にする
//! - 行の部分は [`items`] が読む: 番号つきの式・初めの条件・端の条件（`x_0 = x_{n+1} = 0`・`x_{i+n} = x_i`）・番号の範囲・時間の範囲
//! - 番号の範囲は、書いてあるもの → 初めの条件の範囲 → 端の番号の間 → 初めの値の並びの長さ、の順。どれも無ければ断る。端の外の番号は、
//!   条件が無ければ断る（0 で埋めない）。どう決めたかは注に書く
//! - 右辺は、番号を変数 [`INDEX`] にした 1 つの命令にして、全部の番号をまとめて計算する（n = 1000 でも 1 回の計算で済む）。番号で形の変わる式
//!   （$\sum_{j=1}^{i-1}$・行列の成分 $A_{ij}$）は、番号ごとの命令にする。どちらも、式の中の `x_(…)` は [`READ`] に集めて変数 `#r0, …` に替える
//! - 解くのは親（`states.rs`）の [`Run`]。決まった刻みのオイラー法なども、親の ⚙「解き方を比べる」のまま
//! - テストは `core/tests/view_states_numbered.rs`

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

use super::{num, power, pretty, primes, rough, solve, thin, time_range, Method, Pace, Path, Task, LOOSE, SPAN, TOL};
use crate::diff::diff;
use crate::eval::{as_real, Params, Program};
use crate::expand::{Expander, Val};
use crate::parser::Expr;
use crate::scene::{Follow, Frames, Layer, MiniSeries, Palette, Part, Role, Scene, Series, Target, Track, BREAK, P3};
use crate::timing;
use crate::views::{split_args, split_outside, unwritten, written, Claim, Row, Shaped, Use};

/// 替えた行の命令の名前
pub(crate) const COMMAND: &str = "odesys";
/// 右辺の命令の、番号の変数
const INDEX: &str = "#ni";
/// 導関数 $\dot x_i$ を式の中で書く、隠した名前の頭（`odeprime1x`）
const PRIMED: &str = "odeprime";
/// 一度に描く線の数（これより多ければ、番号の等間隔に間引いて描く。計算は全部）
const LINES: usize = 60;
/// ▶ のコマの数
const FRAMES: usize = 240;

// ---------------------------------------------------------------------------
// 行の部分を読む
// ---------------------------------------------------------------------------

/// 番号 1 つ: 動く文字か、数（とスライダー）の式
#[derive(Debug, Clone, PartialEq)]
enum Index {
    Letter(String),
    At(String),
}

/// 番号の範囲（端の文と、端を含まないか）
#[derive(Debug, Clone, Default, PartialEq)]
struct Span {
    letter: String,
    lo: Option<(String, bool)>,
    hi: Option<(String, bool)>,
    /// `i ≠ 1`
    except: Vec<String>,
    /// `i = 1, 2, 3`・`i = 1, 3, …, n`（並べて書いた番号。1 つずつでなければ断る）
    listed: Vec<String>,
}

/// 行の部分 1 つ
#[derive(Debug, Clone)]
enum Kind {
    /// `x_(i)''=式`
    Equation { name: String, index: Index, order: usize, rhs: String },
    /// `x_(i)'(0)=式`・`x(0)=(1,0,0)`（番号なし）
    Start { name: String, index: Option<Index>, order: usize, at: String, value: String },
    /// `x_0=x_(n+1)=0` の辺の並び
    Edge { name: String, sides: Vec<String> },
    /// `x_(i+n)=x_(i)` のずれ n と、番号の文字 i（番号の文字でなければ、端の条件 `x_(n+1)=x_(n)`）
    Period { name: String, shift: String, letter: String, sides: Vec<String> },
}

impl Kind {
    fn name(&self) -> &str {
        match self {
            Kind::Equation { name, .. } | Kind::Start { name, .. } | Kind::Edge { name, .. } | Kind::Period { name, .. } => name,
        }
    }

    /// 動く番号の文字
    fn letter(&self) -> Option<&str> {
        match self {
            Kind::Equation { index: Index::Letter(l), .. } | Kind::Start { index: Some(Index::Letter(l)), .. } => Some(l),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
struct Item {
    kind: Kind,
    span: Option<Span>,
}

/// 1 行を読んだもの
#[derive(Debug, Clone, Default)]
struct Line {
    items: Vec<Item>,
    /// 計算する時間 `0<=t<=10`
    time: Option<(String, String)>,
    odd: Vec<String>,
}

fn squeezed(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 番号に使える文字（t は時間、e は数）
fn index_letter(s: &str) -> bool {
    s.len() == 1 && s.bytes().all(|b| b.is_ascii_lowercase()) && !matches!(s, "t" | "e")
}

/// 成分の書き方 `x_(i)''(0)`・`@diff(t,2) x_(i)`・`{theta}_3` を読んだもの
#[derive(Debug, Clone, PartialEq)]
struct Head {
    name: String,
    index: Option<String>,
    order: usize,
    arg: Option<String>,
}

fn head(text: &str) -> Option<Head> {
    let t = squeezed(text);
    let (mut order, mut rest) = (0usize, t.as_str());
    if let Some(r) = rest.strip_prefix("@diff(t") {
        let (k, r) = r.split_once(')')?;
        order = if k.is_empty() { 1 } else { k.strip_prefix(',')?.parse().ok()? };
        rest = r;
    }
    let c: Vec<char> = rest.chars().collect();
    let mut k = 0;
    if c.first() == Some(&'{') {
        k = c.iter().position(|x| *x == '}')? + 1;
    } else {
        while c.get(k).is_some_and(|x| x.is_ascii_alphabetic()) {
            k += 1;
        }
    }
    let name: String = c[..k].iter().collect();
    if name.is_empty() || (!name.starts_with('{') && written(&name) != name) {
        return None;
    }
    let mut index = None;
    if c.get(k) == Some(&'_') {
        k += 1;
        let from = k;
        if c.get(k) == Some(&'(') {
            let end = crate::views::matching(&c, k)?;
            index = Some(c[k + 1..end].iter().collect::<String>());
            k = end + 1;
        } else {
            while c.get(k).is_some_and(char::is_ascii_digit) {
                k += 1;
            }
            index = (k > from).then(|| c[from..k].iter().collect::<String>());
            index.as_ref()?;
        }
    }
    while c.get(k).is_some_and(|x| matches!(x, '\'' | '′')) {
        order += 1;
        k += 1;
    }
    let mut arg = None;
    if c.get(k) == Some(&'(') {
        let end = crate::views::matching(&c, k)?;
        arg = Some(c[k + 1..end].iter().collect::<String>());
        k = end + 1;
    }
    (k == c.len()).then(|| Head { name: unwritten(&name), index, order, arg })
}

/// 外側の括弧を外す `(i=1,…,4)` → `i=1,…,4`
fn bare(t: &str) -> &str {
    let mut t = t.trim();
    while t.starts_with('(') && t.ends_with(')') {
        let c: Vec<char> = t.chars().collect();
        if crate::views::matching(&c, 0) != Some(c.len() - 1) {
            break;
        }
        t = t[1..t.len() - 1].trim();
    }
    t
}

/// 番号の範囲の書き方。`next` は次の部分（`i=1,\ldots,n` は `i=[1,…]` と `n` に分かれて届く）。答えの 2 つ目は、次の部分も使ったか
fn span(text: &str, next: Option<&str>) -> Option<(Span, bool)> {
    let t = squeezed(text);
    let t = bare(&t);
    // i ∈ {1, …, n} は (i∈ℤ)∧(1<=i<=n)
    if let Some((left, right)) = t.split_once(")∧(") {
        let letter = left.strip_prefix('(')?.strip_suffix("∈ℤ")?;
        return span(right.strip_suffix(')')?, None).filter(|s| s.0.letter == letter);
    }
    if let Some((letter, list)) = t.split_once('=').filter(|(l, _)| index_letter(l)) {
        let mut out = Span { letter: letter.into(), ..Default::default() };
        if let Some((a, b)) = list.split_once("..").filter(|(a, _)| !a.contains('.')) {
            (out.lo, out.hi) = (Some((a.into(), false)), Some((b.trim_start_matches('.').into(), false)));
            return Some((out, false));
        }
        let boxed = list.strip_prefix('[').and_then(|l| l.strip_suffix(']'));
        let parts: Vec<String> = split_args(boxed.unwrap_or(list))?.into_iter().map(|a| a.text).collect();
        let dots = parts.iter().position(|p| matches!(p.as_str(), "…" | "⋯"));
        return match dots {
            Some(k) if k > 0 => {
                let (end, more) = match parts.len() - k {
                    1 => (squeezed(next?), true),
                    2 => (parts[k + 1].clone(), false),
                    _ => return None,
                };
                out.listed = parts[..k].to_vec();
                (out.lo, out.hi) = (Some((parts[0].clone(), false)), Some((end, false)));
                Some((out, more))
            }
            None if !parts.is_empty() && !list.contains(['<', '>', '=', '≠']) => {
                out.listed = parts.clone();
                (out.lo, out.hi) = (Some((parts[0].clone(), false)), Some((parts[parts.len() - 1].clone(), false)));
                Some((out, false))
            }
            _ => None,
        };
    }
    // 1<=i<=n・i>=2・i≠1
    let t = t.replace('≤', "<=").replace('≥', ">=");
    let mut sides = vec![String::new()];
    let mut signs: Vec<String> = Vec::new();
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '<' | '>' => {
                let equal = chars.next_if_eq(&'=').is_some();
                signs.push(format!("{c}{}", if equal { "=" } else { "" }));
                sides.push(String::new());
            }
            '≠' => {
                signs.push("≠".into());
                sides.push(String::new());
            }
            '=' | ',' => return None,
            c => sides.last_mut()?.push(c),
        }
    }
    let at = sides.iter().position(|s| index_letter(s))?;
    if signs.is_empty() || sides.len() > 3 || sides.iter().any(String::is_empty) {
        return None;
    }
    let mut out = Span { letter: sides[at].clone(), ..Default::default() };
    for (k, sign) in signs.iter().enumerate() {
        // 文字の隣の不等号だけ（1 < i < n の真ん中）
        let (other, left) = if k + 1 == at { (&sides[k], true) } else if k == at { (&sides[k + 1], false) } else { return None };
        let strict = !sign.ends_with('=');
        match (sign.chars().next()?, left) {
            ('≠', _) => out.except.push(other.clone()),
            ('<', true) | ('>', false) => out.lo = Some((other.clone(), strict)),
            _ => out.hi = Some((other.clone(), strict)),
        }
    }
    Some((out, false))
}

/// 部分の終わりの括弧に書いた範囲 `1 (i=1,…,4)` を分ける
fn tail_span(text: &str) -> Option<(String, Span)> {
    let t = text.trim_end();
    let c: Vec<char> = t.chars().collect();
    if c.last() != Some(&')') {
        return None;
    }
    let mut depth = 0i32;
    let open = (0..c.len()).rev().find(|k| {
        depth += i32::from(c[*k] == ')') - i32::from(c[*k] == '(');
        depth == 0
    })?;
    let front: String = c[..open].iter().collect();
    let inside: String = c[open + 1..c.len() - 1].iter().collect();
    if front.trim().is_empty() || !inside.contains(['=', '<', '>', '≠', '≤', '≥', '∈']) {
        return None;
    }
    span(&inside, None).map(|s| (front.trim_end().to_string(), s.0))
}

/// 番号つきの微分の式がありそうな行か（文字の並びだけ）
fn maybe(line: &str) -> bool {
    line.contains("_(") && line.contains('=') && (line.contains('\'') || line.contains('′') || line.contains("@diff(t"))
}

/// 行を部分に分けて読む
fn items(text: &str) -> Option<Line> {
    let mut out = Line::default();
    let mut parts: Vec<String> = Vec::new();
    for p in split_args(text)? {
        match tail_span(&p.text).filter(|_| span(&p.text, None).is_none()) {
            Some((front, _)) => {
                let tail = p.text.trim_end()[front.len()..].trim().to_string();
                parts.extend([front, tail]);
            }
            None => parts.push(p.text),
        }
    }
    // 番号の範囲は、その前に書いた式に掛かる（`x_i(0)=1 (i≤2), x_i(0)=0 (i≥3)`）
    let mut last: BTreeMap<String, Span> = BTreeMap::new();
    let mut k = 0;
    while k < parts.len() {
        let part = parts[k].clone();
        k += 1;
        if let Some((s, more)) = span(&part, parts.get(k).map(String::as_str)) {
            k += usize::from(more);
            for i in out.items.iter_mut().filter(|i| i.span.is_none() && i.kind.letter() == Some(&s.letter)) {
                i.span = Some(s.clone());
            }
            last.insert(s.letter.clone(), s);
            continue;
        }
        if let Some(r) = time_range(&part) {
            if out.time.replace(r).is_some() {
                out.odd.push(part);
            }
            continue;
        }
        match kind(&part) {
            Some(kind) => out.items.push(Item { kind, span: None }),
            None => out.odd.push(part),
        }
    }
    for i in out.items.iter_mut().filter(|i| i.span.is_none()) {
        i.span = i.kind.letter().and_then(|l| last.get(l)).cloned();
    }
    Some(out)
}

/// 動く番号の文字を決める: スライダーの文字は、どこかに番号の範囲が書いてあるときだけ番号（`letters`）。そうでなければ、その値の番号 1 つ（x_n(0) = 1）。
/// `x_(n+1)=x_(n)` の n が番号の文字でなければ、くり返しでなく端の条件
fn settle(line: &mut Line, letters: &BTreeSet<String>, params: &Params) {
    let fixed = |l: &str| params.contains_key(l) && !letters.contains(l);
    for i in &mut line.items {
        let edge = match &mut i.kind {
            Kind::Equation { index, .. } | Kind::Start { index: Some(index), .. } => {
                if let Index::Letter(l) = index {
                    if fixed(l) {
                        *index = Index::At(l.clone());
                    }
                }
                None
            }
            Kind::Period { name, letter, sides, .. } if !letters.contains(letter.as_str()) => Some(Kind::Edge { name: name.clone(), sides: std::mem::take(sides) }),
            _ => None,
        };
        if let Some(e) = edge {
            i.kind = e;
        }
    }
}

/// 式 1 つの部分
fn kind(part: &str) -> Option<Kind> {
    if part.contains(['<', '>', '≤', '≥', '≠']) {
        return None;
    }
    let sides: Vec<String> = split_outside(part, '=')?.into_iter().map(|a| a.text).collect();
    if sides.len() < 2 || sides.iter().any(|s| s.trim().is_empty()) {
        return None;
    }
    let h = head(&sides[0])?;
    let index = h.index.as_deref().map(|i| if index_letter(i) { Index::Letter(i.into()) } else { Index::At(i.into()) });
    let timed = h.arg.as_deref().is_none_or(|a| a == "t");
    if h.order > 0 && timed {
        return match (index, sides.len()) {
            (Some(index), 2) => Some(Kind::Equation { name: h.name, index, order: h.order, rhs: sides[1].clone() }),
            _ => None,
        };
    }
    if !timed {
        let at = h.arg?;
        return (sides.len() == 2).then(|| Kind::Start { name: h.name, index, order: h.order, at, value: sides[1].clone() });
    }
    // 端の条件
    match index? {
        // x_(i)(t)=… は、解の式の主張で、端の条件ではない
        Index::Letter(_) => None,
        Index::At(i) => {
            // x_(i+n)=x_(i)
            if let (2, Some(other)) = (sides.len(), head(&sides[1])) {
                if let Some(l) = other.index.filter(|l| index_letter(l) && other.name == h.name && other.order == 0) {
                    let c: Vec<char> = i.chars().collect();
                    let at = (0..c.len()).find(|k| c[*k].to_string() == l && !(k.checked_sub(1).is_some_and(|p| c[p].is_alphanumeric()) || c.get(k + 1).is_some_and(|x| x.is_alphanumeric())));
                    if let Some(k) = at {
                        let shift: String = c[..k].iter().collect::<String>() + "0" + &c[k + 1..].iter().collect::<String>();
                        return Some(Kind::Period { name: h.name, shift, letter: l, sides });
                    }
                }
            }
            Some(Kind::Edge { name: h.name, sides })
        }
    }
}

// ---------------------------------------------------------------------------
// 式の一覧から、行を見つける
// ---------------------------------------------------------------------------

/// 替えた行 1 つ
#[derive(Debug, Clone)]
struct Member {
    text: String,
    line: Rc<Line>,
    /// 番号つきの式の行なら、その名前（書いた順）
    names: Vec<String>,
}

thread_local! {
    /// 替えた行（番号 → 行）
    static TEXTS: RefCell<HashMap<String, Member>> = RefCell::new(HashMap::new());
    /// 今の頼みの行の番号（式の一覧の順）
    static SHEET: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// 番号つきの式の名前（動く番号の文字の式を持つもの）
fn families(line: &Line) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for i in &line.items {
        if let Kind::Equation { name, index: Index::Letter(_), .. } = &i.kind {
            if !out.contains(name) {
                out.push(name.clone());
            }
        }
    }
    out
}

/// ベクトルの名前 `vec_x` は、番号の名前 x と同じもの
fn plain(name: &str) -> &str {
    name.strip_prefix("vec_").unwrap_or(name)
}

/// 式の一覧と読む行から、番号つきの連立の行を `@odesys(番号)` に替える。1 つも無ければ、何もせずに None
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    SHEET.with(|s| s.borrow_mut().clear());
    if !src.lines().chain(rows.iter().map(String::as_str)).any(maybe) {
        return None;
    }
    // 番号の文字: 範囲の書いてある文字と、スライダーでない式の番号の文字
    let read: Vec<Line> = src.lines().chain(rows.iter().map(String::as_str)).filter(|l| l.contains('=')).filter_map(items).collect();
    let mut letters: BTreeSet<String> = read.iter().flat_map(|l| &l.items).filter_map(|i| i.span.as_ref()).map(|s| s.letter.clone()).collect();
    letters.extend(read.iter().flat_map(|l| &l.items).filter(|i| matches!(i.kind, Kind::Equation { .. })).filter_map(|i| i.kind.letter()).filter(|l| !params.contains_key(*l)).map(String::from));
    let mut names: BTreeSet<String> = BTreeSet::new();
    // 初めの時刻: 全部の番号を決める条件の時刻。無ければ、番号 1 つの条件の時刻（0 があれば 0）
    let mut whole_times: BTreeSet<String> = BTreeSet::new();
    let mut single_times: BTreeSet<String> = BTreeSet::new();
    for mut l in read {
        settle(&mut l, &letters, params);
        names.extend(families(&l));
        for i in &l.items {
            match &i.kind {
                Kind::Start { index: Some(Index::At(_)), at, .. } => single_times.insert(at.clone()),
                Kind::Start { at, .. } => whole_times.insert(at.clone()),
                _ => false,
            };
        }
    }
    let times = if !whole_times.is_empty() {
        whole_times
    } else if single_times.contains("0") {
        ["0".to_string()].into()
    } else {
        single_times
    };
    if names.is_empty() {
        return None;
    }
    let mut ids: Vec<String> = Vec::new();
    let mut swap = |text: &str| -> Option<String> {
        let trimmed = text.trim();
        if !trimmed.contains('=') || trimmed.starts_with(['@', '⦃']) && !trimmed.starts_with("@diff(t") {
            return None;
        }
        let mut line = items(trimmed)?;
        settle(&mut line, &letters, params);
        let ours = |i: &Item| names.contains(plain(i.kind.name()));
        let own: Vec<String> = families(&line);
        // 式の行は、読めない部分があっても引き受けて、そう言う。条件の行は、全部が条件のときだけ
        let equation = line.items.iter().any(|i| matches!(i.kind, Kind::Equation { .. }) && ours(i));
        if line.items.is_empty() || !line.items.iter().all(ours) || (!equation && !line.odd.is_empty()) {
            return None;
        }
        // ほかの時刻の値 x_2(1) = 0.1 は、条件でなく、解の値を確かめる行
        if line.items.iter().all(|i| matches!(&i.kind, Kind::Start { index: Some(Index::At(_)), at, .. } if !times.contains(at))) {
            return None;
        }
        for i in &mut line.items {
            if let Kind::Start { name, .. } = &mut i.kind {
                *name = plain(name).to_string();
            }
        }
        let id = u64::from_str_radix(&timing::digest(&[&trimmed, &letters])[..12], 16).unwrap_or(0).to_string();
        TEXTS.with(|t| {
            let mut t = t.borrow_mut();
            if t.len() > 4096 {
                t.clear();
            }
            t.insert(id.clone(), Member { text: trimmed.into(), line: Rc::new(line), names: own });
        });
        if !ids.contains(&id) {
            ids.push(id.clone());
        }
        Some(format!("@{COMMAND}({id})"))
    };
    let mut changed = false;
    let lines: Vec<String> = src
        .lines()
        .map(|l| {
            swap(l).map_or_else(|| l.to_string(), |new| {
                changed = true;
                new
            })
        })
        .collect();
    for r in rows.iter_mut() {
        if let Some(new) = swap(r) {
            *r = new;
        }
    }
    SHEET.with(|s| *s.borrow_mut() = ids);
    changed.then(|| lines.join("\n"))
}

/// `@odesys(番号)` の行
fn member(source: &str) -> Option<Member> {
    let id = source.trim().strip_prefix('@')?.strip_prefix(COMMAND)?.strip_prefix('(')?.strip_suffix(')')?;
    TEXTS.with(|t| t.borrow().get(id).cloned())
}

/// 名前 `name` が、番号つきの連立の名前か（`x_2(1)` を座標の x₂ と読ませない）
pub(crate) fn owns(name: &str) -> bool {
    members().iter().any(|m| m.names.iter().any(|n| n == name))
}

/// 今の頼みの、番号つきの連立の行の全部
fn members() -> Vec<Member> {
    let ids = SHEET.with(|s| s.borrow().clone());
    TEXTS.with(|t| ids.iter().filter_map(|i| t.borrow().get(i).cloned()).collect())
}

/// 名前 x を引き受ける（条件の行は、ほかの行に見せない名前で）
pub(super) fn claim(line: &str) -> Option<Claim> {
    let m = member(line)?;
    if m.names.is_empty() {
        return Some(Claim::new("番号つきの連立の条件", line, &[&format!("#{line}")]));
    }
    let hidden: Vec<String> = m.names.iter().flat_map(|n| (1..=8).map(move |k| format!("{PRIMED}{k}{n}"))).collect();
    let all: Vec<&str> = m.names.iter().chain(&hidden).map(String::as_str).collect();
    let mut c = Claim::new("番号つきの連立の微分方程式", line, &all);
    c.indexed = true;
    c.value = Some(value);
    Some(c)
}

// ---------------------------------------------------------------------------
// 式の中の x_(…)
// ---------------------------------------------------------------------------

/// 式の中の成分 1 つ（変数 `#r0`・`#r1`・… に替えたもの）
#[derive(Debug, Clone, PartialEq)]
struct Ref {
    name: String,
    order: usize,
    index: Expr,
}

thread_local! {
    /// 系の行の式を展開している間に集めた成分（展開していなければ None）
    static READ: RefCell<Option<Vec<Ref>>> = const { RefCell::new(None) };
}

/// 名前と導関数の階数（`odeprime1x` → x, 1）
fn unprimed(name: &str) -> (&str, usize) {
    let Some(rest) = name.strip_prefix(PRIMED) else { return (name, 0) };
    (&rest[1..], rest.as_bytes().first().map_or(0, |b| usize::from(b - b'0')))
}

/// 番号つきの名前の値（[`crate::views::ValueFn`]）
fn value(x: &mut Expander, claim: &Claim, u: &Use) -> Result<Option<Val>, String> {
    let (name, order) = unprimed(u.name);
    let Some(index) = u.index else {
        // 番号の無い x は、座標・ほかの行の名前のまま。引数の付いた x(1) はベクトルなので、番号を書いてもらう
        return if u.args.is_empty() { Ok(None) } else { Err(format!("{0} は番号の付いた解です（{0}₁(…) のように、番号を付けて書いてください）", pretty(name))) };
    };
    let index = x.scalar(index)?;
    if READ.with(|r| r.borrow().is_some()) {
        if u.args.iter().any(|a| !matches!(a, Expr::Var(t) if t == "t")) {
            return Err(format!("式の右の {}(…) の括弧には、今の時刻 t だけを書けます（時刻のずれた式は、まだ解けません）", pretty(name)));
        }
        // Σ_j の j がまだ文字のとき: 展開できないと答えると、Σ は項ごとに数を入れてから展開する
        if !matches!(index, Expr::Num(_)) && Program::compile_with(&index, &[INDEX], x.params).is_err() {
            return Err(format!("{} の番号は、番号の文字・数・スライダーで書いてください", pretty(name)));
        }
        let r = Ref { name: name.into(), order, index };
        let k = READ.with(|v| {
            let mut v = v.borrow_mut();
            let list = v.get_or_insert_with(Vec::new);
            // Σ_j x_j の数の番号は、同じものが続けて出ることが多いので、後ろから見る
            list.iter().rposition(|o| *o == r).unwrap_or_else(|| {
                list.push(r);
                list.len() - 1
            })
        });
        return Ok(Some(Val::S(Expr::Var(format!("#r{k}")))));
    }
    let shown = pretty(name);
    let [at] = u.args else {
        return Err(format!("{shown} は時間で変わります（{shown}₂(1)・{shown}₂(t) のように、時刻を付けて書いてください）"));
    };
    let bad = || format!("{shown} の番号は、数かスライダーだけの整数の式にしてください");
    let k = constant(&index, x.params).ok_or_else(bad)?;
    let k = whole(k).ok_or_else(bad)?;
    let at = x.scalar(at)?;
    let sys = system(&[name.to_string()], x.params)?;
    let slot = sys.slot(name, order, k)?;
    crate::expand::mark_numeric();
    crate::expand::add_note(&format!("{} は数値解です", claim.names.iter().filter(|n| !n.starts_with(PRIMED)).map(|n| pretty(n)).collect::<Vec<_>>().join("・")));
    if let Some(t) = constant(&at, x.params) {
        return Ok(Some(Val::S(Expr::Num(sys.value_at(slot, t)?))));
    }
    Ok(Some(Val::S(sys.curve(slot, &at)?)))
}

/// 数とスライダーだけの式の値
fn constant(e: &Expr, params: &Params) -> Option<f64> {
    let p = Program::compile_with(e, &[], params).ok()?;
    crate::expand::note_params(p.used_params());
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    Some(as_real(out[0]))
}

/// 整数（丸めの誤差は許す）
fn whole(v: f64) -> Option<i64> {
    (v.is_finite() && v.abs() < 9e15 && (v - v.round()).abs() <= 1e-9 * v.abs().max(1.0)).then(|| v.round() as i64)
}

/// 計算エンジンの文での名前の書き方（`{theta}` と `theta` のどちらでも届く）
fn spellings(name: &str) -> Vec<String> {
    let own = written(name);
    if own.starts_with('{') || own.chars().count() == 1 { vec![own] } else { vec![format!("{{{name}}}"), own] }
}

/// 位置 k から始まる、番号の付いた名前 `name` の、名前の終わりの位置
fn named_at(c: &[char], k: usize, name: &str) -> Option<usize> {
    let end = spellings(name).iter().find_map(|w| {
        let w: Vec<char> = w.chars().collect();
        (c.len() > k + w.len() && c[k..k + w.len()] == w[..] && c[k + w.len()] == '_').then_some(k + w.len())
    })?;
    // theta_1 の a は、名前 a ではない。x の前の字は積（`ix_(i)`）
    if c[k] != '{' {
        let from = (0..k).rev().take_while(|j| c[*j].is_ascii_alphabetic()).last().unwrap_or(k);
        let run: String = c[from..end].iter().collect();
        if (from..k).any(|j| { let w: String = c[j..end].iter().collect(); written(&w) == w }) || run.starts_with('@') || (from > 0 && matches!(c[from - 1], '{' | '_' | '@')) {
            return None;
        }
    }
    Some(end)
}

/// 文の中に、番号の付いた名前 `name` があるか
fn mentions(text: &str, name: &str) -> bool {
    let c: Vec<char> = text.chars().collect();
    (0..c.len()).any(|k| named_at(&c, k, name).is_some())
}

/// 式の文を読む前の書き直し: `x_(i)(t)` → `x_(i)`、`x_(i)'` → `{odeprime1x}_(i)`
fn prepared(text: &str, names: &[String]) -> String {
    let c: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut k = 0;
    while k < c.len() {
        let found = names.iter().find_map(|n| named_at(&c, k, n).map(|e| (n, e)));
        let Some((name, from)) = found else {
            out.push(c[k]);
            k += 1;
            continue;
        };
        let mut j = from + 1;
        if c.get(j) == Some(&'(') {
            j = crate::views::matching(&c, j).map_or(c.len(), |e| e + 1);
        } else {
            while c.get(j).is_some_and(char::is_ascii_digit) {
                j += 1;
            }
        }
        let index: String = c[from..j].iter().collect();
        let mut order = 0;
        while c.get(j).is_some_and(|x| matches!(x, '\'' | '′')) {
            order += 1;
            j += 1;
        }
        let mut q = j;
        while c.get(q) == Some(&' ') {
            q += 1;
        }
        if c[q..].iter().take(3).collect::<String>() == "(t)" {
            j = q + 3;
        }
        if order == 0 {
            out.extend(&c[k..from]);
        } else {
            out.push_str(&format!(" {{{PRIMED}{order}{name}}}"));
        }
        out.push_str(&index);
        k = j;
    }
    out
}

/// クロネッカーのデルタ $\delta_{i1}$・$\delta_{ij}$（`@cdiff(i*1)`・`@cdiff(ij)` で届く）を、番号が等しいときだけ 1 の式に
fn deltas(text: &str, letter: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("@cdiff(") {
        let c: Vec<char> = after.chars().collect();
        let mut depth = 1;
        let end = c.iter().position(|x| {
            depth += i32::from(*x == '(') - i32::from(*x == ')');
            depth == 0
        });
        let inner: String = c[..end.unwrap_or(0)].iter().filter(|x| !x.is_whitespace()).collect();
        let pair = inner.split_once(['*', ',']).map(|(a, b)| (a.to_string(), b.to_string())).or_else(|| (inner.chars().count() == 2).then(|| inner.chars().map(String::from).collect::<Vec<_>>()).map(|v| (v[0].clone(), v[1].clone())));
        out.push_str(before);
        match (pair, end) {
            (Some((a, b)), Some(end)) if a == letter || b == letter => {
                out.push_str(&format!(" max(0,1-abs(({a})-({b}))) "));
                rest = &after[c[..=end].iter().map(|x| x.len_utf8()).sum::<usize>()..];
            }
            _ => {
                out.push_str("@cdiff(");
                rest = after;
            }
        }
    }
    out + rest
}

/// 番号の文字（虚数単位と同じ i も）を `to` にして、式を展開する。式の中の成分は変数 `#r0, …` になる
fn read_expr(text: &str, letter: Option<&str>, to: &Expr, names: &[String], params: &Params) -> Result<(Expr, Vec<Ref>), String> {
    let text = prepared(text, names);
    let text = letter.map_or(text.clone(), |l| deltas(&text, l));
    let known = crate::expand::names();
    let chains = if letter == Some("i") { crate::parser::parse_system_indexed(&text, &known) } else { crate::parser::parse_system_with(&text, &known) }.map_err(|e| e.to_string())?;
    let [chain] = chains.as_slice() else { return Err("式は、数 1 つの式にしてください".into()) };
    let ([e], []) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return Err("式の中に = や不等号があります".into()) };
    let e = match letter {
        Some(l) => e.substitute(&|v: &str| (v == l).then(|| to.clone())),
        None => e.clone(),
    };
    let outer = READ.with(|r| r.replace(Some(Vec::new())));
    let out = crate::expand::expand(&e, params);
    let refs = READ.with(|r| r.replace(outer)).unwrap_or_default();
    let out = out?;
    if matches!(out, Expr::List(..) | Expr::Matrix { .. } | Expr::Tuple(_)) {
        return Err("式は、数 1 つの式にしてください（ベクトル・行列・リストは、成分ごとに書いてください）".into());
    }
    Ok((out, refs))
}

// ---------------------------------------------------------------------------
// 系
// ---------------------------------------------------------------------------

/// 番号つきの名前 1 つ
#[derive(Debug, Clone)]
struct Family {
    name: String,
    order: usize,
    lo: i64,
    hi: i64,
    /// 状態の並びの中の始まり
    base: usize,
}

impl Family {
    fn count(&self) -> usize {
        (self.hi - self.lo + 1) as usize
    }
}

/// 命令の変数 1 つに入れる値の場所（番号ごと。1 つだけなら全部の番号で同じ）
#[derive(Debug, Clone)]
struct Column(Vec<usize>);

/// まとめて計算する右辺 1 つ
struct Piece {
    /// 番号ごとの、書き込む先
    out: Vec<usize>,
    index: Vec<f64>,
    refs: Vec<Column>,
    program: Program,
    /// 実数だけで計算できるか（できなければ、複素数で計算して実数にする）
    real: bool,
}

/// 端の外の番号の値（状態の後ろの場所に置く）
struct Outside {
    refs: Vec<usize>,
    program: Program,
}

/// 連立の全体
pub(super) struct System {
    families: Vec<Family>,
    pieces: Vec<Piece>,
    outside: Vec<Outside>,
    /// 端の外の番号（名前, 階, 番号）→ 場所
    places: RefCell<HashMap<(String, usize, i64), usize>>,
    edges: Vec<Edge>,
    states: usize,
    start: Vec<f64>,
    t0: f64,
    /// 書いてある時間の範囲
    time: Option<(f64, f64)>,
    notes: Vec<String>,
    /// 半陰的オイラーの順と、2 つの組に分かれたか
    order: Vec<Vec<usize>>,
    split: bool,
    key: String,
    names: Vec<String>,
    params: Params,
    /// 使った定義（覚えた系を使うときも、使ったと数える）
    used: Vec<String>,
}

/// 端の条件 1 つ: 番号 `at` の成分は `value`（式の文。`None` は、ずれ `period` の番号と同じ）
#[derive(Debug, Clone)]
struct Edge {
    name: String,
    at: i64,
    value: String,
}

/// 途中の組み立て
struct Builder<'a> {
    names: Vec<String>,
    families: Vec<Family>,
    edges: Vec<Edge>,
    periods: Vec<(String, i64)>,
    outside: Vec<Outside>,
    places: HashMap<(String, usize, i64), usize>,
    states: usize,
    params: &'a Params,
    /// 値を決めている途中の番号（端の条件が輪になっていないか）
    open: Vec<(String, usize, i64)>,
}

fn component(name: &str, k: i64) -> String {
    format!("{}{}", pretty(name), subscript(k))
}

fn subscript(k: i64) -> String {
    k.to_string().chars().map(|c| if c == '-' { '₋' } else { char::from_u32(0x2080 + c.to_digit(10).unwrap_or(0)).unwrap_or(c) }).collect()
}

impl Builder<'_> {
    /// 番号の式の値
    fn index(&self, text: &str, what: &str) -> Result<i64, String> {
        let v = self.number(text, what)?;
        whole(v).ok_or_else(|| format!("{what}は、整数にしてください（今は {}）", num(v)))
    }

    fn number(&self, text: &str, what: &str) -> Result<f64, String> {
        let (e, refs) = read_expr(text, None, &Expr::Num(0.0), &self.names, self.params).map_err(|m| format!("{what}: {m}"))?;
        if !refs.is_empty() {
            return Err(format!("{what}は、数とスライダーだけで書いてください"));
        }
        let p = Program::compile_with(&e, &[], self.params).map_err(|m| if m.starts_with("変数 '") { m } else { format!("{what}: {m}") })?;
        crate::expand::note_params(p.used_params());
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        p.eval_batch(&[], &mut out);
        let v = as_real(out[0]);
        if v.is_finite() { Ok(v) } else { Err(format!("{what}は、有限の実数にしてください")) }
    }

    /// 書いた範囲の番号の端（書いていない端は `None`）と、除く番号
    fn ends(&self, s: &Span) -> Result<(Option<i64>, Option<i64>, Vec<i64>), String> {
        let what = format!("番号 {} の範囲", s.letter);
        let mut listed = Vec::new();
        for l in &s.listed {
            listed.push(self.index(l, &what)?);
        }
        if listed.windows(2).any(|w| w[1] != w[0] + 1) {
            return Err(format!("{what}は、1 つずつ増える番号にしてください（今は {} と並んでいます）", s.listed.join(", ")));
        }
        let end = |e: &Option<(String, bool)>, step: i64| e.as_ref().map(|(t, strict)| Ok::<_, String>(self.index(t, &what)? + if *strict { step } else { 0 })).transpose();
        let (lo, hi) = (end(&s.lo, 1)?, end(&s.hi, -1)?);
        if let (Some(a), Some(b)) = (lo, hi) {
            if b < a {
                return Err(format!("{what}に、番号が 1 つもありません（{a} から {b}）"));
            }
        }
        Ok((lo, hi, s.except.iter().map(|t| self.index(t, &what)).collect::<Result<_, _>>()?))
    }

    fn family(&self, name: &str) -> Option<&Family> {
        self.families.iter().find(|f| f.name == name)
    }

    /// 成分の場所: 範囲の中は状態、外は端の条件で決まる値
    fn place(&mut self, name: &str, order: usize, k: i64, from: &str) -> Result<usize, String> {
        let Some(f) = self.family(name).cloned() else { return Err(format!("{} の式がありません（{0}′ = … の行を足してください）", pretty(name))) };
        if (f.lo..=f.hi).contains(&k) {
            if order >= f.order {
                return Err(format!("{}{} は、式の右には書けません（{} 階の式なので、使えるのは {} 階より低い導関数です）", component(name, k), primes(order), f.order, f.order));
            }
            return Ok(f.base + order * f.count() + (k - f.lo) as usize);
        }
        let key = (name.to_string(), order, k);
        if let Some(p) = self.places.get(&key) {
            return Ok(*p);
        }
        if self.open.contains(&key) || self.open.len() > 64 {
            return Err(format!("端の条件が輪になっていて、{} の値が決まりません", component(name, k)));
        }
        // くり返し x_{i+n} = x_i
        if let Some(p) = self.periods.iter().find(|p| p.0 == name).map(|p| p.1) {
            if p as usize != f.count() {
                return Err(format!("くり返しの幅 {p} と、番号の数 {} が合いません（x_{{i+n}} = x_i の n を、番号の数と同じにしてください）", f.count()));
            }
            return self.place(name, order, f.lo + (k - f.lo).rem_euclid(p), from);
        }
        let Some(edge) = self.edges.iter().find(|e| e.name == name && e.at == k).cloned() else {
            // x_0 = 1 は、画面ではスライダーの行
            if let Some(v) = self.params.get(&format!("{name}{k}")).filter(|_| k >= 0) {
                crate::expand::note_params(&[format!("{name}{k}")]);
                let v = if order == 0 { as_real(*v) } else { 0.0 };
                return self.put(key, Outside { refs: Vec::new(), program: Program::compile_with(&Expr::Num(v), &["t"], self.params)? });
            }
            return Err(format!(
                "{0} の値が決まっていません（{from}で使います。番号の範囲は {1} から {2} です。{0} = 0 や {0} = {3} のように、端の条件の行を足してください）",
                component(name, k),
                f.lo,
                f.hi,
                component(name, if k < f.lo { f.hi } else { f.lo })
            ));
        };
        self.open.push(key.clone());
        let what = format!("端の条件 {}", component(name, k));
        let (e, refs) = read_expr(&edge.value, None, &Expr::Num(0.0), &self.names, self.params).map_err(|m| format!("{what}: {m}"))?;
        let mut slots = Vec::new();
        for r in &refs {
            let j = constant(&r.index, self.params).and_then(whole).ok_or_else(|| format!("{what}: 番号は整数にしてください"))?;
            // 導関数は、同じ端の条件の両辺を微分したもの
            slots.push((r.clone(), j));
        }
        let e = if order == 0 {
            e
        } else if let (Expr::Var(v), [r]) = (&e, refs.as_slice()) {
            debug_assert_eq!(v, "#r0");
            let _ = r;
            e
        } else if refs.is_empty() {
            (0..order).try_fold(e, |e, _| diff(&e, "t")).map_err(|m| format!("{what}: {m}"))?
        } else {
            return Err(format!("{what} の導関数は、まだ求められません（端の値を、1 つの成分か、時間の式にしてください）"));
        };
        let mut places = Vec::new();
        for (r, j) in &slots {
            places.push(self.place(&r.name, r.order + order, *j, &what)?);
        }
        self.open.pop();
        if matches!(&e, Expr::Var(v) if v == "#r0") {
            // ほかの成分そのものなら、同じ場所
            self.places.insert(key, places[0]);
            return Ok(places[0]);
        }
        let vars: Vec<String> = ["t".to_string()].into_iter().chain((0..refs.len()).map(|k| format!("#r{k}"))).collect();
        let program = compile(&e, &vars, self.params, &what, &self.names)?;
        self.put(key, Outside { refs: places, program })
    }

    fn put(&mut self, key: (String, usize, i64), o: Outside) -> Result<usize, String> {
        let p = self.states + self.outside.len();
        self.outside.push(o);
        self.places.insert(key, p);
        Ok(p)
    }

    /// 集めた成分の、番号ごとの場所
    fn columns(&mut self, refs: &[Ref], index: &[f64], letter: &str, from: &str) -> Result<Vec<Column>, String> {
        let mut out = Vec::new();
        for r in refs {
            let moving = r.index.uses_var(INDEX);
            let p = Program::compile_with(&r.index, &[INDEX], self.params).map_err(|m| format!("{from}: 番号の式: {m}"))?;
            crate::expand::note_params(p.used_params());
            let at: Vec<f64> = if moving { index.to_vec() } else { vec![index.first().copied().unwrap_or(0.0)] };
            let mut ks = vec![0.0; at.len()];
            p.eval_batch_real(&[&at], &mut ks);
            let mut places = Vec::with_capacity(ks.len());
            for (v, i) in ks.iter().zip(&at) {
                let k = whole(*v).ok_or_else(|| format!("{from}: {} の番号が整数になりません（{letter} = {i} で {}）", pretty(&r.name), num(*v)))?;
                let whence = if moving { format!("{from}の {letter} = {i} ") } else { from.to_string() };
                places.push(self.place(&r.name, r.order, k, &whence)?);
            }
            out.push(Column(places));
        }
        Ok(out)
    }

    /// 番号 `ks` の式 1 つを、まとめて計算する命令（だめなら番号ごとの命令）にする。`out` は番号ごとの書き込む先
    fn pieces(&mut self, text: &str, letter: &str, ks: &[i64], out: &[usize], what: &str) -> Result<Vec<Piece>, String> {
        let index: Vec<f64> = ks.iter().map(|k| *k as f64).collect();
        let whole_piece = |b: &mut Self| -> Result<Piece, String> {
            let (e, refs) = read_expr(text, Some(letter), &Expr::Var(INDEX.into()), &b.names, b.params)?;
            let program = compile(&e, &piece_vars(refs.len()), b.params, what, &b.names)?;
            let refs = b.columns(&refs, &index, letter, what)?;
            Ok(Piece { out: out.to_vec(), index: index.clone(), refs, program, real: true })
        };
        let one = |b: &mut Self, j: usize| -> Result<Piece, String> {
            let (e, refs) = read_expr(text, Some(letter), &Expr::Num(index[j]), &b.names, b.params).map_err(|m| format!("{what}: {m}"))?;
            let program = compile(&e, &piece_vars(refs.len()), b.params, what, &b.names)?;
            let whence = if letter == INDEX { what.to_string() } else { format!("{what}の {letter} = {} ", index[j]) };
            let refs = b.columns(&refs, &index[j..=j], letter, &whence)?;
            Ok(Piece { out: vec![out[j]], index: vec![index[j]], refs, program, real: false })
        };
        // 1 つ目の番号で読めない式は、その誤りを言う
        let first = one(self, 0)?;
        if ks.len() == 1 {
            return Ok(vec![first]);
        }
        if let Ok(mut p) = whole_piece(self) {
            // 番号を変数にした式と、数にした式が、同じ値になるか（とびとびの 8 か所と、両端）
            let state: Vec<f64> = (0..self.states + self.outside.len() + 1).map(|k| 0.3 + 0.61 * ((k as f64 * 1.618).sin())).collect();
            let mut got = vec![0.0; ks.len()];
            p.eval(0.37, &state, &mut Vec::new(), &mut got);
            let picks: BTreeSet<usize> = (0..=8).map(|k| k * (ks.len() - 1) / 8).collect();
            let mut same = true;
            for j in picks {
                let q = one(self, j)?;
                let mut want = [0.0];
                let state: Vec<f64> = (0..self.states + self.outside.len() + 1).map(|k| 0.3 + 0.61 * ((k as f64 * 1.618).sin())).collect();
                q.eval(0.37, &state, &mut Vec::new(), &mut want);
                same &= (got[j] - want[0]).abs() <= 1e-9 * want[0].abs().max(1.0);
            }
            if !same {
                p.real = false;
                p.eval(0.37, &state, &mut Vec::new(), &mut got);
                same = got.iter().all(|v| v.is_finite());
                for j in [0, ks.len() / 2, ks.len() - 1] {
                    let mut want = [0.0];
                    one(self, j)?.eval(0.37, &state, &mut Vec::new(), &mut want);
                    same &= (got[j] - want[0]).abs() <= 1e-9 * want[0].abs().max(1.0);
                }
            }
            if same {
                return Ok(vec![p]);
            }
        }
        let mut all = vec![first];
        for j in 1..ks.len() {
            all.push(one(self, j)?);
        }
        Ok(all)
    }
}

/// 右辺の命令の変数（番号・時間・成分）
fn piece_vars(refs: usize) -> Vec<String> {
    [INDEX.to_string(), "t".into()].into_iter().chain((0..refs).map(|k| format!("#r{k}"))).collect()
}

fn compile(e: &Expr, vars: &[String], params: &Params, what: &str, names: &[String]) -> Result<Program, String> {
    let list: Vec<&str> = vars.iter().map(String::as_str).collect();
    let p = Program::compile_with(e, &list, params).map_err(|m| match m.split_once("（使える変数") {
        // 頭の「変数 'k' はここでは使えません」は、画面がスライダーを足すボタンに使う
        Some((head, _)) => {
            let shown = names.iter().map(|n| format!("{}ᵢ", pretty(n))).collect::<Vec<_>>().join(", ");
            format!("{head}（{what}: 使えるのは、{shown}・番号・時間 t・スライダーです）")
        }
        None if m.starts_with("変数 '") => m,
        None => format!("{what}: {m}"),
    })?;
    crate::expand::note_params(p.used_params());
    Ok(p)
}

impl Piece {
    /// 全部の番号の値を `out` に
    fn eval(&self, t: f64, state: &[f64], room: &mut Vec<f64>, out: &mut [f64]) {
        let m = self.index.len();
        let used = self.program.vars().len().saturating_sub(1);
        room.clear();
        room.resize(m * used, t);
        for (c, col) in self.refs.iter().zip(room.chunks_mut(m.max(1)).skip(1)) {
            match c.0.as_slice() {
                [one] => col.fill(state[*one]),
                many => col.iter_mut().zip(many).for_each(|(v, k)| *v = state[*k]),
            }
        }
        let cols: Vec<&[f64]> = std::iter::once(self.index.as_slice()).chain(room.chunks(m.max(1))).take(used + 1).collect();
        if self.real {
            self.program.eval_batch_real(&cols, out);
        } else {
            let mut c = vec![num_complex::Complex64::new(0.0, 0.0); m];
            self.program.eval_batch(&cols, &mut c);
            out.iter_mut().zip(c).for_each(|(o, c)| *o = as_real(c));
        }
    }
}

/// 名前から、式の中で使っている名前をたどった全部（書いた順）
fn reached(roots: &[String], all: &[Member]) -> Vec<String> {
    let known: Vec<String> = all.iter().flat_map(|m| m.names.clone()).collect();
    let mut out = roots.to_vec();
    let mut k = 0;
    while k < out.len() {
        let now = out[k].clone();
        for i in all.iter().flat_map(|m| &m.line.items).filter(|i| i.kind.name() == now) {
            let texts: Vec<&str> = match &i.kind {
                Kind::Equation { rhs, .. } => vec![rhs],
                Kind::Edge { sides, .. } => sides.iter().map(String::as_str).collect(),
                _ => Vec::new(),
            };
            let found: Vec<String> = known.iter().filter(|n| !out.contains(n) && texts.iter().any(|t| mentions(t, n))).cloned().collect();
            for n in found {
                if !out.contains(&n) {
                    out.push(n);
                }
            }
        }
        k += 1;
    }
    out
}

thread_local! {
    static SYSTEMS: RefCell<Vec<(String, Result<Rc<System>, String>)>> = const { RefCell::new(Vec::new()) };
    /// 値だけを求めた解（系の鍵と時刻 → 状態と、端の外の値）
    static VALUES: RefCell<Vec<(String, f64, Rc<Vec<f64>>)>> = const { RefCell::new(Vec::new()) };
}

/// 名前 `name` の番号つきの連立（同じ式・スライダーなら、前に組み立てたもの）
fn system(roots: &[String], params: &Params) -> Result<Rc<System>, String> {
    let all = members();
    let texts: Vec<&str> = all.iter().map(|m| m.text.as_str()).collect();
    texts.iter().for_each(|t| crate::views::note_sliders(t, params));
    let key = timing::digest(&[&"numbered", &roots, &texts, params, &crate::expand::current_defs()]);
    let found = SYSTEMS.with(|s| s.borrow().iter().find(|s| s.0 == key).map(|s| s.1.clone()));
    if let Some(s) = found {
        if let Ok(s) = &s {
            s.used.iter().for_each(|n| crate::expand::note_used(n));
        }
        return s;
    }
    let made = build(roots, &all, params, &key).map(Rc::new);
    SYSTEMS.with(|s| {
        let mut s = s.borrow_mut();
        if s.len() >= 8 {
            s.drain(..1);
        }
        s.push((key, made.clone()));
    });
    made
}

/// 番号の範囲を決める: 式に書いたもの → 初めの条件の範囲 → 端の番号の間 → 初めの値の並びの長さ
fn ranges(b: &mut Builder, name: &str, all: &[&Item], letter: &str, notes: &mut Vec<String>) -> Result<Option<(i64, i64)>, String> {
    let shown = |lo: i64, hi: i64| format!("{letter} = {lo}, …, {hi}");
    let mut from_start: Vec<(i64, i64)> = Vec::new();
    for i in all {
        if let (Kind::Start { index: Some(Index::Letter(_)), .. }, Some(s)) = (&i.kind, &i.span) {
            if let (Some(lo), Some(hi), _) = b.ends(s)? {
                from_start.push((lo, hi));
            }
        }
    }
    from_start.sort_unstable();
    from_start.dedup();
    if let (Some(lo), Some(hi)) = (from_start.iter().map(|r| r.0).min(), from_start.iter().map(|r| r.1).max()) {
        let mut reach = lo;
        for r in &from_start {
            if r.0 > reach + 1 {
                return Err(format!("番号 {letter} の範囲が決まりません（初めの条件の範囲が、{reach} と {} の間で切れています。式の後ろに {letter} = 1, …, n のように書いてください）", r.0));
            }
            reach = reach.max(r.1);
        }
        notes.push(format!("式に番号の範囲が書いてないので、初めの条件の {} と読みました", shown(lo, hi)));
        return Ok(Some((lo, hi)));
    }
    let mut outer: Vec<i64> = b.edges.iter().filter(|e| e.name == name).map(|e| e.at).collect();
    outer.sort_unstable();
    outer.dedup();
    if let [a, c] = outer.as_slice() {
        if c - a >= 2 {
            notes.push(format!("式に番号の範囲が書いてないので、端の {} と {} の間の {} と読みました", component(name, *a), component(name, *c), shown(a + 1, c - 1)));
            return Ok(Some((a + 1, c - 1)));
        }
    }
    for i in all {
        if let Kind::Start { index: None, value, .. } = &i.kind {
            if let Vector::Listed(v) = vector(value) {
                let n = v.len() as i64;
                notes.push(format!("式に番号の範囲が書いてないので、初めの値の並びの長さから {} と読みました", shown(1, n)));
                return Ok(Some((1, n)));
            }
        }
    }
    Ok(None)
}

/// ベクトルで書いた初めの値
enum Vector {
    /// $(1, 0, 0)$
    Listed(Vec<String>),
    /// $(1, 0, \dots, 0)$: 点の前まで・点の後ろ
    Dotted(Vec<String>, Vec<String>),
    /// $e_k$・$2e_1 - ae_3$（係数の文と番号の文）
    Units(Vec<(String, String)>),
    Zero,
    No,
}

/// 単位ベクトルの 1 次の式 $2e_1 - ae_3$ の、項ごとの係数と番号（係数は $e_k$ の前だけ）
fn units(t: &str) -> Option<Vec<(String, String)>> {
    let c: Vec<char> = t.chars().collect();
    let (mut depth, mut from) = (0i32, 0);
    let mut terms: Vec<String> = Vec::new();
    for (k, x) in c.iter().enumerate() {
        depth += i32::from("([⟦{".contains(*x)) - i32::from(")]⟧}".contains(*x));
        if depth == 0 && matches!(x, '+' | '-' | '−') && k > from {
            terms.push(c[from..k].iter().collect());
            from = k;
        }
    }
    terms.push(c[from..].iter().collect());
    terms
        .iter()
        .map(|term| {
            let (at, len) = term.rfind("{vec_e}_").map(|k| (k, "{vec_e}_".len())).or_else(|| term.rfind("e_").map(|k| (k, 2)))?;
            let sub = &term[at + len..];
            let inner = sub.strip_prefix('(').and_then(|s| s.strip_suffix(')')).unwrap_or(sub);
            let index = !inner.is_empty() && (inner != sub || inner.bytes().all(|b| b.is_ascii_digit())) && !inner.contains(['(', ')']);
            let coef = term[..at].trim_start_matches('+').trim_end_matches('*');
            // 単位ベクトルが 2 つある項・ほかの名前の終わりの e（`{same}_1`）は読まない
            (index && !coef.contains("e_") && !coef.ends_with(['{', '_', '/', '^'])).then(|| (match coef {
                "" => "1".to_string(),
                "-" | "−" => "-1".to_string(),
                c => c.to_string(),
            }, inner.to_string()))
        })
        .collect()
}

fn vector(text: &str) -> Vector {
    let t = squeezed(text);
    let t = t.strip_suffix("^(T)").unwrap_or(&t);
    if matches!(t, "0" | "{vec_0}") {
        return Vector::Zero;
    }
    if let Some(u) = units(t) {
        return Vector::Units(u);
    }
    // 縦に書いた ⟦1;0;0⟧ も
    let column = t.strip_prefix('⟦').and_then(|s| s.strip_suffix('⟧')).map(|s| s.replace(';', ","));
    let inner = column.as_deref().or_else(|| t.strip_prefix('(').and_then(|s| s.strip_suffix(')')));
    let Some(parts) = inner.and_then(split_args).filter(|p| p.len() > 1) else { return Vector::No };
    let parts: Vec<String> = parts.into_iter().map(|a| a.text).collect();
    match parts.iter().position(|p| matches!(p.as_str(), "…" | "⋯")) {
        None => Vector::Listed(parts),
        Some(k) if k > 0 && k + 1 < parts.len() && parts[k - 1] == parts[k + 1] => Vector::Dotted(parts[..k].to_vec(), parts[k + 1..].to_vec()),
        Some(_) => Vector::No,
    }
}

/// 1 つの番号で並べる式の数の上限（メモリの守り。1 つに 100 バイトほど使う）
const MOST: i64 = 1 << 22;

fn build(roots: &[String], all: &[Member], params: &Params, key: &str) -> Result<System, String> {
    let names = reached(roots, all);
    let mut lines: Vec<&Member> = all.iter().filter(|m| m.line.items.iter().any(|i| names.iter().any(|n| n == i.kind.name()))).collect();
    lines.sort_by_key(|m| m.names.is_empty());
    for m in &lines {
        if let Some(p) = m.line.odd.first() {
            return Err(format!("「{}」は、番号つきの式（x_i′ = …）でも、初めの条件（x_i(0) = …）でも、端の条件（x_0 = …）でも、番号か時間の範囲でもありません", p.trim()));
        }
    }
    let items: Vec<&Item> = lines.iter().flat_map(|m| &m.line.items).filter(|i| names.iter().any(|n| n == i.kind.name())).collect();
    let mut b = Builder { names: names.clone(), families: Vec::new(), edges: Vec::new(), periods: Vec::new(), outside: Vec::new(), places: HashMap::new(), states: 0, params, open: Vec::new() };
    let mut notes: Vec<String> = Vec::new();

    // 端の条件: 左から見て、後ろの辺で決まる
    for i in &items {
        match &i.kind {
            Kind::Edge { sides, .. } => {
                for (k, s) in sides[..sides.len() - 1].iter().enumerate() {
                    let Some(Head { name, index: Some(index), order: 0, .. }) = head(s) else {
                        return Err(format!("端の条件「{}」の {s} は、x_0 のような成分ではありません", sides.join(" = ")));
                    };
                    let at = b.index(&index, &format!("端の条件の {} の番号", pretty(&name)))?;
                    let _ = k;
                    if b.edges.iter().any(|e| e.name == name && e.at == at) {
                        return Err(format!("端の条件 {} が 2 つあります（1 つにしてください）", component(&name, at)));
                    }
                    b.edges.push(Edge { name, at, value: sides[sides.len() - 1].clone() });
                }
            }
            Kind::Period { name, shift, .. } => {
                let p = b.index(shift, "くり返しの幅")?.abs();
                if p == 0 {
                    return Err("くり返し x_{i+n} = x_i の n は、0 でない整数にしてください".into());
                }
                b.periods.push((name.clone(), p));
            }
            _ => {}
        }
    }

    // 名前ごとの、番号の範囲と階数
    struct Rule<'a> {
        name: String,
        letter: String,
        rhs: &'a str,
        order: usize,
        ks: Option<Vec<i64>>,
    }
    let mut rules: Vec<Rule> = Vec::new();
    for i in &items {
        let Kind::Equation { name, index, order, rhs } = &i.kind else { continue };
        let (letter, ks) = match (index, &i.span) {
            (Index::At(t), _) => (String::new(), Some(vec![b.index(t, &format!("{} の番号", pretty(name)))?])),
            (Index::Letter(l), Some(s)) => match b.ends(s)? {
                (Some(lo), Some(hi), _) if hi.saturating_sub(lo) > MOST => return Err(format!("式の数が多すぎて、メモリに入りません（番号 {l} は {} 個あります）", crate::timing::count_text(hi as f64 - lo as f64 + 1.0))),
                (Some(lo), Some(hi), except) => (l.clone(), Some((lo..=hi).filter(|k| !except.contains(k)).collect())),
                _ => return Err(format!("番号 {l} の範囲の端が、片方しか決まっていません（{l} = 1, …, n のように、両方の端を書いてください）")),
            },
            (Index::Letter(l), None) => (l.clone(), None),
        };
        rules.push(Rule { name: name.clone(), letter, rhs, order: *order, ks });
    }
    let mut spans: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    let mut waiting: Vec<(String, String)> = Vec::new();
    for n in &names {
        let own: Vec<&Item> = items.iter().filter(|i| i.kind.name() == n).copied().collect();
        let open = rules.iter().find(|r| r.name == *n && r.ks.is_none()).map(|r| r.letter.clone());
        if rules.iter().filter(|r| r.name == *n && r.ks.is_none()).count() > 1 {
            return Err(format!("{} の式が 2 つあります（1 つにするか、番号の範囲を分けて書いてください）", pretty(n)));
        }
        let mut listed: Vec<i64> = rules.iter().filter(|r| r.name == *n).flat_map(|r| r.ks.clone().unwrap_or_default()).collect();
        match open {
            None => {
                listed.sort_unstable();
                if let Some(w) = listed.windows(2).find(|w| w[0] == w[1]) {
                    return Err(format!("{} の式が 2 つあります（番号の範囲が重なっています）", component(n, w[0])));
                }
                if let Some(w) = listed.windows(2).find(|w| w[1] != w[0] + 1) {
                    return Err(format!("{} の式がありません（{} と {} の間の番号です）", component(n, w[0] + 1), component(n, w[0]), component(n, w[1])));
                }
                let (Some(lo), Some(hi)) = (listed.first(), listed.last()) else { return Err(format!("{} の式がありません", pretty(n))) };
                spans.insert(n.clone(), (*lo, *hi));
            }
            Some(letter) => match ranges(&mut b, n, &own, &letter, &mut notes)? {
                Some((lo, hi)) => {
                    spans.insert(n.clone(), (lo.min(listed.iter().copied().min().unwrap_or(lo)), hi.max(listed.iter().copied().max().unwrap_or(hi))));
                }
                None => waiting.push((n.clone(), letter)),
            },
        }
    }
    // 一緒に解くほかの名前の範囲が 1 通りなら、それ
    let others: BTreeSet<(i64, i64)> = spans.values().copied().collect();
    for (n, letter) in waiting {
        let Some(only) = others.first().filter(|_| others.len() == 1) else {
            return Err(format!("番号 {letter} の範囲が決まっていません（{0}_{letter} の式の後ろに「{letter} = 1, …, n」のように書いてください）", pretty(&n)));
        };
        notes.push(format!("{} の番号の範囲が書いてないので、一緒に解く名前と同じ {letter} = {}, …, {} と読みました", pretty(&n), only.0, only.1));
        spans.insert(n, *only);
    }
    for n in &names {
        let order = rules.iter().filter(|r| r.name == *n).map(|r| r.order).max().unwrap_or(1);
        if rules.iter().any(|r| r.name == *n && r.order != order) {
            return Err(format!("{} の式の階数が、番号で違います（同じ階数にそろえてください）", pretty(n)));
        }
        let (lo, hi) = spans[n];
        let f = Family { name: n.clone(), order, lo, hi, base: b.states };
        b.states = f.count().checked_mul(order).and_then(|c| c.checked_add(b.states)).ok_or("番号の数が多すぎて、覚えておく場所が足りません")?;
        b.families.push(f);
        if let Some(e) = b.edges.iter().find(|e| e.name == *n && (lo..=hi).contains(&e.at)) {
            return Err(format!("{} は、式でも端の条件でも決まっています（番号の範囲 {lo} から {hi} の中です。どちらかを直してください）", component(n, e.at)));
        }
        if let Some(k) = (lo..=hi.min(lo.saturating_add(100_000))).find(|k| *k >= 0 && params.contains_key(&format!("{n}{k}"))) {
            return Err(format!("{} は、スライダーでも、連立の式でも決まっています（スライダーの行を消すか、名前を変えてください）", component(n, k)));
        }
    }
    let mut start: Vec<f64> = Vec::new();
    start.try_reserve(b.states).map_err(|_| "番号の数が多すぎて、覚えておく場所が足りません".to_string())?;
    start.resize(b.states, f64::NAN);

    // 右辺
    let mut pieces = Vec::new();
    for r in &rules {
        let f = b.family(&r.name).cloned().ok_or("内部エラー: 番号つきの名前")?;
        // 範囲の書いてない式は、番号ごとの式の残り
        let fixed: BTreeSet<i64> = rules.iter().filter(|o| o.name == r.name).flat_map(|o| o.ks.clone().unwrap_or_default()).collect();
        let ks: Vec<i64> = r.ks.clone().unwrap_or_else(|| (f.lo..=f.hi).filter(|k| !fixed.contains(k)).collect());
        if ks.is_empty() {
            continue;
        }
        let out: Vec<usize> = ks.iter().map(|k| f.base + (f.order - 1) * f.count() + (k - f.lo) as usize).collect();
        let shown = if r.letter.is_empty() { component(&r.name, ks[0]) } else { format!("{}_{}", pretty(&r.name), r.letter) };
        let what = format!("{shown}{} の式", primes(f.order));
        pieces.extend(b.pieces(r.rhs, if r.letter.is_empty() { INDEX } else { &r.letter }, &ks, &out, &what)?);
    }

    // 初めの条件
    let mut t0: Option<f64> = None;
    let mut given: BTreeSet<(usize, usize)> = BTreeSet::new();
    for i in &items {
        let Kind::Start { name, index, order, at, value } = &i.kind else { continue };
        let f = b.family(name).cloned().ok_or("内部エラー: 番号つきの名前")?;
        let label = format!("{}{}", pretty(name), primes(*order));
        if *order >= f.order {
            return Err(format!("条件 {label}(…) は書けません（{} 階の式なので、条件に書けるのは {} 階より低い導関数です）", f.order, f.order));
        }
        let when = b.number(at, &format!("条件 {label}(…) の時刻"))?;
        if t0.is_some_and(|t| t != when) {
            return Err(format!("初めの条件の時刻をそろえてください（{} と {} があります）", num(t0.unwrap_or(0.0)), num(when)));
        }
        t0 = Some(when);
        let base = f.base + order * f.count();
        let what = format!("{label} の初めの値");
        let mut values: Vec<(i64, f64)> = Vec::new();
        match index {
            None => {
                let n = f.count();
                let list = |b: &Builder, v: &[String]| v.iter().map(|t| b.number(t, &what)).collect::<Result<Vec<_>, _>>();
                let v = match vector(value) {
                    Vector::Zero => vec![0.0; n],
                    Vector::Units(us) => {
                        let mut v = vec![0.0; n];
                        for (c, k) in &us {
                            let k = b.index(k, "単位ベクトル e の番号")?;
                            let slot = usize::try_from(k - 1).ok().filter(|j| *j < n).ok_or_else(|| format!("e{} は、{n} 個の成分のベクトルにありません（1 から {n} まで）", subscript(k)))?;
                            v[slot] += b.number(c, &what)?;
                        }
                        v
                    }
                    Vector::Listed(v) => list(&b, &v)?,
                    Vector::Dotted(a, c) => {
                        let (a, c) = (list(&b, &a)?, list(&b, &c)?);
                        let fill = n.checked_sub(a.len() + c.len()).ok_or_else(|| format!("{what}の並びが、番号の数 {n} より長いです"))?;
                        a.iter().copied().chain(std::iter::repeat_n(c[0], fill)).chain(c.iter().copied()).collect()
                    }
                    Vector::No => return Err(format!("{what}「{}」は、(1, 0, 0) のような {n} 個の並びか、e_1・0 で書いてください", value.trim())),
                };
                if v.len() != n {
                    return Err(format!("{what}は {} 個ありますが、番号は {} から {} の {n} 個です", v.len(), f.lo, f.hi));
                }
                values.extend((f.lo..=f.hi).zip(v));
            }
            Some(Index::At(t)) => values.push((b.index(t, &format!("条件 {label} の番号"))?, b.number(value, &what)?)),
            Some(Index::Letter(l)) => {
                let ks: Vec<i64> = match &i.span {
                    None => (f.lo..=f.hi).collect(),
                    Some(s) => {
                        let (lo, hi, except) = b.ends(s)?;
                        (lo.unwrap_or(f.lo)..=hi.unwrap_or(f.hi)).filter(|k| !except.contains(k)).collect()
                    }
                };
                if let Some(k) = ks.iter().find(|k| !(f.lo..=f.hi).contains(k)) {
                    return Err(format!("条件 {}{}({}) の番号は、式の番号の範囲 {} から {} の外です", component(name, *k), primes(*order), num(when), f.lo, f.hi));
                }
                if ks.is_empty() {
                    continue;
                }
                let slots: Vec<usize> = (0..ks.len()).collect();
                let mut v = vec![0.0; ks.len()];
                for p in b.pieces(value, l, &ks, &slots, &what)? {
                    if !p.refs.is_empty() {
                        return Err(format!("{what}は、番号・数・スライダーだけで書いてください"));
                    }
                    let mut out = vec![0.0; p.out.len()];
                    // 時間の入った値は、初めの時刻での値
                    p.eval(when, &[], &mut Vec::new(), &mut out);
                    p.out.iter().zip(out).for_each(|(k, x)| v[*k] = x);
                }
                values.extend(ks.into_iter().zip(v));
            }
        }
        for (k, v) in values {
            if !(f.lo..=f.hi).contains(&k) {
                return Err(format!("条件 {}{}({}) の番号は、式の番号の範囲 {} から {} の外です", component(name, k), primes(*order), num(when), f.lo, f.hi));
            }
            if !v.is_finite() {
                return Err(format!("{}{} の初めの値が、有限の実数になりません", component(name, k), primes(*order)));
            }
            let slot = base + (k - f.lo) as usize;
            if !start[slot].is_nan() && start[slot] != v {
                return Err(format!("{}{}({}) が 2 通りに決まっています（{} と {}。番号の範囲を分けて書いてください）", component(name, k), primes(*order), num(when), num(start[slot]), num(v)));
            }
            start[slot] = v;
        }
        given.insert((f.base, *order));
    }
    let t_start = t0.unwrap_or(0.0);
    for f in &b.families {
        for m in 0..f.order {
            let own = f.base + m * f.count()..f.base + (m + 1) * f.count();
            if given.contains(&(f.base, m)) {
                if let Some(j) = start[own].iter().position(|v| v.is_nan()) {
                    return Err(format!("{}{}({}) が決まっていません（初めの条件の番号の範囲に入っていません）", component(&f.name, f.lo + j as i64), primes(m), num(t_start)));
                }
                continue;
            }
            // 親と同じ既定: 状態は 1、その導関数は 0
            let v = if m == 0 { 1.0 } else { 0.0 };
            start[own].fill(v);
            notes.push(format!("初めの条件が書いてないので、仮に {0}_i{1}({2}) = {3} としました（{0}_i{1}({2}) = … の行を足してください）", pretty(&f.name), primes(m), num(t_start), num(v)));
        }
    }
    let mut time: Option<(f64, f64)> = None;
    for (a, c) in lines.iter().filter_map(|m| m.line.time.as_ref()) {
        let r = (b.number(a, "時間の範囲の始まり")?, b.number(c, "時間の範囲の終わり")?);
        if r.1 <= r.0 {
            return Err(format!("時間の範囲は、始まりを終わりより小さくしてください（今は {} から {}）", num(r.0), num(r.1)));
        }
        if time.is_some_and(|t| t != r) {
            return Err("計算する時間の範囲が 2 通りに書いてあります（1 つにしてください）".into());
        }
        time = Some(r);
    }
    // 条件の無い行の初めの時刻は 0（範囲の外なら、範囲の始まり）
    let t_start = t0.unwrap_or_else(|| time.map_or(0.0, |(a, c)| if a > 0.0 || c < 0.0 { a } else { 0.0 }));

    // 半陰的オイラーの順: 2 階の式で、右辺に速さが無ければ、速さ → 位置（同じ組はまとめて）。ほかは番号の順
    let split = b.families.iter().all(|f| f.order == 2) && pieces.iter().all(|p| p.refs.iter().flat_map(|c| &c.0).all(|s| b.families.iter().any(|f| (f.base..f.base + f.count()).contains(s))));
    let order: Vec<Vec<usize>> = if split {
        let part = |m: usize| b.families.iter().flat_map(|f| f.base + m * f.count()..f.base + (m + 1) * f.count()).collect::<Vec<_>>();
        vec![part(1), part(0)]
    } else {
        (0..b.states).map(|k| vec![k]).collect()
    };
    Ok(System {
        families: b.families,
        pieces,
        outside: b.outside,
        places: RefCell::new(b.places),
        edges: b.edges,
        states: b.states,
        start,
        t0: t_start,
        time,
        notes,
        order,
        split,
        key: key.into(),
        names,
        params: params.clone(),
        used: crate::expand::used(),
    })
}

impl System {
    /// 右辺を計算する関数
    fn rhs(&self) -> impl FnMut(f64, &[f64], &mut [f64]) + '_ {
        let mut state: Vec<f64> = Vec::new();
        let mut room: Vec<f64> = Vec::new();
        let mut out: Vec<f64> = Vec::new();
        move |t, y, dy| {
            self.extend(t, y, &mut state);
            for f in &self.families {
                let (n, top) = (f.count(), f.base + (f.order - 1) * f.count());
                dy[f.base..top].copy_from_slice(&y[f.base + n..top + n]);
            }
            for p in &self.pieces {
                out.resize(p.out.len(), 0.0);
                p.eval(t, &state, &mut room, &mut out);
                p.out.iter().zip(&out).for_each(|(k, v)| dy[*k] = *v);
            }
        }
    }

    /// 状態の後ろに、端の外の番号の値を足す
    fn extend(&self, t: f64, y: &[f64], state: &mut Vec<f64>) {
        state.clear();
        state.extend_from_slice(y);
        for o in &self.outside {
            let args: Vec<[f64; 1]> = std::iter::once([t]).chain(o.refs.iter().map(|k| [state[*k]])).collect();
            let cols: Vec<&[f64]> = args.iter().map(|c| &c[..]).take(o.program.vars().len()).collect();
            let mut v = [num_complex::Complex64::new(0.0, 0.0)];
            o.program.eval_batch(&cols, &mut v);
            state.push(as_real(v[0]));
        }
    }

    /// 成分の場所（端の外の番号は、右辺で使ったものだけ）
    fn slot(&self, name: &str, order: usize, k: i64) -> Result<usize, String> {
        let f = self.families.iter().find(|f| f.name == name).ok_or_else(|| format!("{} の式がありません", pretty(name)))?;
        if (f.lo..=f.hi).contains(&k) && order < f.order {
            return Ok(f.base + order * f.count() + (k - f.lo) as usize);
        }
        if let Some(p) = self.places.borrow().get(&(name.to_string(), order, k)) {
            return Ok(*p);
        }
        // 右辺で使わない端も、条件が数か成分 1 つなら分かる
        if let Some(Head { name: n, index: Some(i), order: 0, .. }) = self.edges.iter().find(|e| e.name == name && e.at == k).and_then(|e| head(&e.value)) {
            if let Some(j) = i.parse::<i64>().ok().or_else(|| constant(&crate::parser::parse_with(&i, &[]).ok()?, &self.params).and_then(whole)) {
                if self.families.iter().any(|f| f.name == n && (f.lo..=f.hi).contains(&j)) {
                    return self.slot(&n, order, j);
                }
            }
        }
        Err(if order >= f.order && (f.lo..=f.hi).contains(&k) {
            format!("{}{} の値は、まだ使えません（使えるのは {} 階より低い導関数です）", component(name, k), primes(order), f.order)
        } else {
            format!("{} はありません（番号は {} から {} です）", component(name, k), f.lo, f.hi)
        })
    }

    /// 計算する時間の範囲（行に書いたもの → ⚙ → 初めの時刻から 30）。初めの時刻を必ず含む
    fn range(&self, from: Option<f64>, to: Option<f64>) -> Result<(f64, f64), String> {
        let (lo, hi) = self.time.unwrap_or_else(|| {
            let lo = from.unwrap_or(self.t0);
            (lo, to.unwrap_or(lo.max(self.t0) + SPAN))
        });
        if hi <= lo {
            return Err(format!("時間の範囲は、始まりを終わりより小さくしてください（今は {} から {}）", num(lo), num(hi)));
        }
        Ok((lo.min(self.t0), hi.max(self.t0)))
    }

    /// 続けて進める歩数（成分が多いほど少なく。時間の守りを見る間が空きすぎないように）
    fn pace(&self) -> Pace {
        Pace { chunk: (6400 / self.states.max(1)).clamp(8, 128), even: true }
    }

    fn solve(&self, methods: &[Method], h: f64, range: (f64, f64), what: &str) -> Result<Vec<Path>, String> {
        let inits = [self.start.clone()];
        let task = Task { order: &self.order, inits: &inits, t0: self.t0, range, methods, h, pace: self.pace() };
        let key = timing::digest(&[&"numbered", &what, &self.key, &range, &methods, &h]);
        solve(&mut self.rhs(), &task, &key)
    }

    /// ほかの行の ⚙ の時間の範囲も入れた、ふだんの解（描く行と同じもの）
    fn main(&self) -> Result<(Path, (f64, f64)), String> {
        let own = crate::views::settings().of(&self.names[0]);
        let end = |key: &str| own.text(key).and_then(|t| t.trim().parse::<f64>().ok()).filter(|v| v.is_finite());
        let range = self.range(end("from"), end("to"))?;
        Ok((self.solve(&[Method::Auto(TOL)], 0.1, range, "解")?.remove(0), range))
    }

    /// 時刻 `t` の値
    fn value_at(&self, slot: usize, t: f64) -> Result<f64, String> {
        if !t.is_finite() {
            return Err("解の時刻は、有限の実数にしてください".into());
        }
        if let Some((a, c)) = self.time.filter(|(a, c)| t < a.min(self.t0) || t > c.max(self.t0)) {
            return Err(format!("t = {} は、計算する時間の範囲 {} から {} の外です", num(t), num(a), num(c)));
        }
        let found = VALUES.with(|v| v.borrow().iter().find(|v| v.0 == self.key && v.1 == t).map(|v| v.2.clone()));
        let state = match found {
            Some(s) => s,
            None => {
                let mut full = Vec::new();
                if t == self.t0 {
                    self.extend(t, &self.start, &mut full);
                } else {
                    let path = self.solve(&[Method::Auto(TOL)], 0.1, (t.min(self.t0), t.max(self.t0)), "値")?.remove(0);
                    let end = if t > self.t0 { path.ts.len() - 1 } else { 0 };
                    if path.ts[end] != t {
                        // 途中（時間で区切った）なら、続きの頼みで求める。止まった解には、その時刻の値が無い
                        if path.stops.is_empty() {
                            return Ok(f64::NAN);
                        }
                        return Err(format!("t = {} の値はありません（解は t = {} で止まります）", num(t), num(path.ts[end])));
                    }
                    let y: Vec<f64> = path.ys.iter().map(|c| c[end]).collect();
                    self.extend(t, &y, &mut full);
                }
                let full = Rc::new(full);
                VALUES.with(|v| {
                    let mut v = v.borrow_mut();
                    if v.len() >= 64 {
                        v.remove(0);
                    }
                    v.push((self.key.clone(), t, full.clone()));
                });
                full
            }
        };
        Ok(state[slot])
    }

    /// 時間の式 `at` での値を表す式（計算した時間の外は、値なし）
    fn curve(&self, slot: usize, at: &Expr) -> Result<Expr, String> {
        let (path, _) = self.main()?;
        let last = path.ts.len() - 1;
        if last == 0 {
            return Ok(Expr::Num(f64::NAN));
        }
        let sample = |t: f64| -> f64 {
            if slot < self.states {
                return path.dense(slot, t);
            }
            let y: Vec<f64> = (0..self.states).map(|k| path.dense(k, t)).collect();
            let mut full = Vec::new();
            self.extend(t, &y, &mut full);
            full[slot]
        };
        crate::expand::add_note(&format!("{} ≤ t ≤ {} で計算しました", num(path.ts[0]), num(path.ts[last])));
        Ok(crate::views::signal::fitted(&sample, path.ts[0], path.ts[last], at))
    }

    fn label(&self) -> String {
        self.families.iter().map(|f| if f.count() == 1 { component(&f.name, f.lo) } else { format!("{} 〜 {}", component(&f.name, f.lo), component(&f.name, f.hi)) }).collect::<Vec<_>>().join("、")
    }

    /// 成分から作った量の式（⚙ の「見張る量」「軸に出す量」・`Σ x_i(t)²` だけの行）
    fn quantity(&self, text: &str, what: &str) -> Result<Quantity, String> {
        let (e, refs) = read_expr(text, None, &Expr::Num(0.0), &self.names, &self.params).map_err(|m| format!("{what}: {m}"))?;
        let mut slots = Vec::new();
        for r in &refs {
            let k = constant(&r.index, &self.params).and_then(whole).ok_or_else(|| format!("{what}: {} の番号は、整数にしてください", pretty(&r.name)))?;
            slots.push(self.slot(&r.name, r.order, k)?);
        }
        let vars: Vec<String> = ["t".to_string()].into_iter().chain((0..refs.len()).map(|k| format!("#r{k}"))).collect();
        Ok(Quantity { slots, program: compile(&e, &vars, &self.params, what, &self.names)? })
    }

    /// 解の全体の点での、量の値
    fn along(&self, q: &Quantity, path: &Path) -> Vec<f64> {
        let mut outer: HashMap<usize, Vec<f64>> = q.slots.iter().filter(|s| **s >= self.states).map(|s| (*s, Vec::with_capacity(path.ts.len()))).collect();
        if !outer.is_empty() {
            let (mut y, mut full) = (vec![0.0; self.states], Vec::new());
            for (j, t) in path.ts.iter().enumerate() {
                y.iter_mut().zip(&path.ys).for_each(|(v, c)| *v = c[j]);
                self.extend(*t, &y, &mut full);
                outer.iter_mut().for_each(|(s, v)| v.push(full[*s]));
            }
        }
        let cols: Vec<&[f64]> = std::iter::once(path.ts.as_slice()).chain(q.slots.iter().map(|s| if *s < self.states { path.ys[*s].as_slice() } else { outer[s].as_slice() })).collect();
        let mut out = vec![0.0; path.ts.len()];
        q.program.eval_batch_real(&cols[..q.program.vars().len().min(cols.len())], &mut out);
        out
    }
}

/// 成分から作った量
struct Quantity {
    slots: Vec<usize>,
    program: Program,
}

// ---------------------------------------------------------------------------
// 描く
// ---------------------------------------------------------------------------

/// 番号つきの連立の行（`@odesys(番号)`）を描く
pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    let Some(m) = member(row.source) else { return over_time(row) };
    if m.names.is_empty() {
        crate::views::note_sliders(&m.text, row.params);
        // 番号 1 つだけの式の行（x_1′ = …）も、絵は番号つきの式の行
        let name = m.line.items.first().map_or("", |i| i.kind.name()).to_string();
        crate::expand::note_used(&name);
        let what = if m.line.items.iter().any(|i| matches!(i.kind, Kind::Equation { .. })) { "式" } else if m.line.items.iter().all(|i| matches!(i.kind, Kind::Start { .. })) { "初めの条件" } else { "条件" };
        let kind = format!("{0} の連立の{what}（絵は、{0} の番号つきの式の行）", pretty(&name));
        crate::expand::mark_def_line(&name, Some(kind.clone()));
        return Ok(Shaped::Scene(Scene::new(kind)));
    }
    m.names.iter().for_each(|n| crate::expand::note_used(n));
    let sys = system(&m.names, row.params)?;
    let end = |key: &str, what: &str| row.settings.text(key).filter(|t| !t.trim().is_empty()).map(|t| row.number(t, what)).transpose();
    let range = sys.range(end("from", "時間の範囲の始まり")?, end("to", "時間の範囲の終わり")?)?;
    let kind = format!("番号つきの連立の微分方程式: {}（{} ≤ t ≤ {}）", sys.label(), num(range.0), num(range.1));
    if !row.draw {
        return Ok(Shaped::Scene(Scene::new(kind)));
    }
    let on = |key: &str| row.settings.on(key, false);
    let h = match row.settings.text("h") {
        Some(t) => row.number(t, "解き方を比べる刻み h")?,
        None => 0.1,
    };
    let rivals: Vec<Method> = [("euler", Method::Euler), ("symplectic", Method::Symplectic), ("leapfrog", Method::Leapfrog), ("midpoint", Method::Midpoint), ("rk4", Method::Rk4)].into_iter().filter(|m| on(m.0)).map(|m| m.1).collect();
    if !rivals.is_empty() && h <= 0.0 {
        return Err("解き方を比べる刻み h は、正の数にしてください（例: 0.1）".into());
    }
    let mut paths = sys.solve(&[Method::Auto(TOL)], 0.1, range, "解")?;
    for m in &rivals {
        paths.extend(sys.solve(&[*m], h, range, "比べる解き方")?);
    }
    let check = if row.coarse { None } else { Some(sys.solve(&[Method::Auto(LOOSE)], 0.1, range, "確かめ")?.remove(0)) };
    let mut s = Scene::new(kind);
    sys.notes.iter().for_each(|n| s.note(n.clone()));

    let axes = row.settings.text("axes").map(str::trim).filter(|t| !t.is_empty());
    findings(&mut s, &sys, &paths, check.as_ref(), h);
    paths[0] = refined(&paths[0]);
    match axes {
        Some(text) => orbit(row, &mut s, &sys, &paths, text)?,
        None => curves(row, &mut s, &sys, &paths),
    }
    watches(row, &mut s, &sys, &paths, h)?;
    Ok(Shaped::Scene(s))
}

/// 成分と時間 t だけの式の行 $\sum_{i=1}^n x_i(t)^2$・$x_2(t)$・$y = x_2(t)$ を、横が t のグラフに。ほかの行は `No`
fn over_time(row: &Row) -> Result<Shaped, String> {
    let all = members();
    if all.is_empty() || !squeezed(row.source).contains("(t)") {
        return Ok(Shaped::No);
    }
    let sides = split_outside(row.source, '=').unwrap_or_default();
    let text = match sides.as_slice() {
        [e] => e.text.as_str(),
        [y, e] if y.text == "y" => e.text.as_str(),
        _ => return Ok(Shaped::No),
    };
    let names: Vec<String> = all.iter().flat_map(|m| m.names.clone()).filter(|n| mentions(text, n)).collect();
    // 組・不等式・座標の入った式は、今までの道
    if names.is_empty() || split_args(text).is_none_or(|a| a.len() != 1) || text.contains(['<', '>', '≤', '≥', '≠', '∈', '⇒', '∧', '∣']) {
        return Ok(Shaped::No);
    }
    let Ok((e, refs)) = read_expr(text, None, &Expr::Num(0.0), &names, row.params) else { return Ok(Shaped::No) };
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    if refs.is_empty() || vars.iter().any(|v| v != "t" && !v.starts_with("#r") && !row.params.contains_key(v)) {
        return Ok(Shaped::No);
    }
    names.iter().for_each(|n| crate::expand::note_used(n));
    let sys = system(&names, row.params)?;
    let q = sys.quantity(text, "グラフの式")?;
    let kind = "番号つきの連立の解のグラフ（横 t）".to_string();
    if !row.draw {
        return Ok(Shaped::Scene(Scene::new(kind)));
    }
    let (path, _) = sys.main()?;
    let path = refined(&path);
    let mut s = Scene::new(kind);
    let vs = sys.along(&q, &path);
    let points: Vec<P3> = thin(&[&vs], path.ts.len()).into_iter().map(|k| if drawable(vs[k]) { row.place(&[path.ts[k], vs[k]]) } else { BREAK }).collect();
    s.line(Layer::new(Role::Main, &points));
    let (lo, hi) = vs.iter().filter(|v| v.is_finite()).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
    let n = path.ts.len() - 1;
    let far = spread(&vs, path.origin);
    s.note(if far <= 1e-8 * hi.abs().max(lo.abs()) {
        format!("数値解（{} ≤ t ≤ {}）。値は {} のまま（ずれは {} まで）", num(path.ts[0]), num(path.ts[n]), num(vs[path.origin]), rough(far, 0))
    } else {
        format!("数値解（{} ≤ t ≤ {}）。値は {} から {} まで", num(path.ts[0]), num(path.ts[n]), num(lo), num(hi))
    });
    Ok(Shaped::Scene(s))
}

/// 描くための解: 1 歩が長い（点が少ない）と折れ線の角が見えるので、点の間を密な出力で埋める
fn refined(path: &Path) -> Path {
    let more = 800usize.div_ceil(path.ts.len());
    let mut out = path.clone();
    if more < 2 || path.ts.len() < 2 {
        return out;
    }
    out.ts = path.ts.windows(2).flat_map(|w| (0..more).map(move |j| w[0] + (w[1] - w[0]) * j as f64 / more as f64)).chain(path.ts.last().copied()).collect();
    out.ys = (0..path.ys.len()).map(|k| out.ts.iter().map(|t| path.dense(k, *t)).collect()).collect();
    out.origin *= more;
    out.stops.iter_mut().for_each(|k| *k *= more);
    out
}

/// コマの時刻
fn frame_times(row: &Row, paths: &[Path]) -> Vec<f64> {
    let lo = paths.iter().map(|p| p.ts[0]).fold(f64::INFINITY, f64::min);
    let hi = paths.iter().map(|p| p.ts[p.ts.len() - 1]).fold(f64::NEG_INFINITY, f64::max);
    let frames = if hi > lo { if row.coarse { FRAMES / 4 } else { FRAMES } } else { 0 };
    (0..=frames).map(|k| if k == frames { hi } else { lo + (hi - lo) * k as f64 / frames as f64 }).collect()
}

/// 描ける大きさの数か（単精度で渡すので、それより大きい値は線を切る）
fn drawable(v: f64) -> bool {
    v.is_finite() && v.abs() < 1e30
}

/// 横が t、縦が成分の折れ線
fn curves(row: &Row, s: &mut Scene, sys: &System, paths: &[Path]) {
    // 描く成分（名前の順, 番号の等間隔。両端は必ず）
    let total: usize = sys.families.iter().map(Family::count).sum();
    let mut shown: Vec<(usize, usize, i64)> = Vec::new();
    for (g, f) in sys.families.iter().enumerate() {
        let n = f.count();
        let room = (LINES / sys.families.len()).max(2);
        let mut picks: Vec<usize> = if n <= room { (0..n).collect() } else { (0..room).map(|k| ((k as u128 * (n - 1) as u128) / (room - 1) as u128) as usize).collect() };
        picks.dedup();
        shown.extend(picks.into_iter().map(|j| (g, f.base + j, f.lo + j as i64)));
    }
    if shown.len() < total {
        s.note(format!("線が多いので、{total} 本のうち {} 本を、番号の等間隔に間引いて描いています（計算は {total} 本の全部）", shown.len()));
    }
    s.note(format!("横 t・縦 {}。色は番号の小さい順", sys.families.iter().map(|f| format!("{}_i", pretty(&f.name))).collect::<Vec<_>>().join("・")));
    let times = frame_times(row, paths);
    let last = times.len() - 1;
    let mut tracks = Vec::new();
    for (j, path) in paths.iter().enumerate() {
        let series: Vec<&[f64]> = shown.iter().map(|c| path.ys[c.1].as_slice()).collect();
        let keep = thin(&series, path.ts.len());
        for (g, f) in sys.families.iter().enumerate() {
            let own: Vec<&(usize, usize, i64)> = shown.iter().filter(|c| c.0 == g).collect();
            let mut points: Vec<P3> = Vec::new();
            let mut values: Vec<f32> = Vec::new();
            for (_, slot, k) in own.iter().map(|c| **c) {
                for i in &keep {
                    let v = path.ys[slot][*i];
                    points.push(if drawable(v) { row.place(&[path.ts[*i], v]) } else { BREAK });
                    values.push(k as f32);
                }
                points.push(BREAK);
                values.push(k as f32);
            }
            let mut layer = Layer::new(Role::Main, &points);
            let many = sys.families.len() > 1;
            if j == 0 {
                if f.count() > 1 {
                    layer = layer.colored(values, Palette::Value);
                    layer.range = Some((f.lo as f64, f.hi as f64));
                }
                layer.tone = g as u8;
                if many || paths.len() > 1 {
                    layer.name = if paths.len() > 1 { format!("{}（ふだんの解き方）", pretty(&f.name)) } else { pretty(&f.name) };
                }
            } else {
                layer.role = Role::Aux;
                layer.tone = (sys.families.len() - 1 + j) as u8;
                layer.name = if g == 0 { path.method.name().into() } else { String::new() };
            }
            s.line(layer);
            if j > 0 {
                continue;
            }
            // ▶: 今の時刻の点
            let spots: Vec<P3> = times
                .iter()
                .flat_map(|t| {
                    let t = t.clamp(path.ts[0], path.ts[path.ts.len() - 1]);
                    own.iter().map(move |c| {
                        let v = path.at(&path.ys[c.1], t).unwrap_or(f64::NAN);
                        if drawable(v) { row.place(&[t, v]) } else { BREAK }
                    })
                })
                .collect();
            let mut dots = Layer::new(Role::Main, &spots[last * own.len()..]).tone(g as u8);
            if f.count() > 1 {
                dots = dots.colored(own.iter().map(|c| c.2 as f32).collect(), Palette::Value);
                dots.range = Some((f.lo as f64, f.hi as f64));
            }
            let at = s.point(dots);
            tracks.push(Track { target: Target::Points(at), part: Part::All, data: spots.into_iter().flatten().collect() });
            for &k in &path.stops {
                let ends: Vec<P3> = own.iter().map(|c| path.ys[c.1][k]).filter(|v| drawable(*v)).map(|v| row.place(&[path.ts[k], v])).collect();
                s.point(Layer::new(Role::Warn, &ends).named("ここで止まった点"));
            }
        }
    }
    let first: Vec<(String, &[f64])> = shown.iter().take(4).map(|c| (component(&sys.families[c.0].name, c.2), paths[0].ys[c.1].as_slice())).collect();
    let more = if shown.len() > first.len() { ", …" } else { "" };
    s.frames = Some(Frames {
        name: "t".into(),
        at: last,
        tracks,
        texts: times.iter().map(|t| format!("t = {}: {}{more}", num(*t), first.iter().map(|(n, y)| format!("{n} = {}", paths[0].at(y, *t).map_or("値なし".into(), num))).collect::<Vec<_>>().join(", "))).collect(),
        times,
    });
}

/// ⚙「軸に出す量」: 横・縦（3D は高さも）に、成分の式を出す
fn orbit(row: &Row, s: &mut Scene, sys: &System, paths: &[Path], text: &str) -> Result<(), String> {
    let dims = if row.flat { 2 } else { 3 };
    let mut parts: Vec<String> = split_args(text).unwrap_or_default().into_iter().map(|a| a.text).collect();
    if parts.is_empty() || parts.len() > dims || text.contains(';') {
        return Err(format!("軸に出す量「{text}」は、x_1, x_2 のように {dims} つまでの式をカンマで並べてください"));
    }
    if parts.len() == 1 {
        parts.insert(0, "t".into());
    }
    let qs = parts.iter().map(|p| sys.quantity(p, "軸に出す量")).collect::<Result<Vec<_>, _>>()?;
    s.note(["横 ", "縦 ", "高さ "].iter().zip(&parts).map(|(a, p)| format!("{a}{}", super::shown(p))).collect::<Vec<_>>().join("・"));
    let times = frame_times(row, paths);
    let last = times.len() - 1;
    let mut tracks = Vec::new();
    for (j, path) in paths.iter().enumerate() {
        let cols: Vec<Vec<f64>> = qs.iter().map(|q| sys.along(q, path)).collect();
        let put = |v: Vec<f64>| if v.iter().all(|c| drawable(*c)) { row.place(&v) } else { BREAK };
        let points: Vec<P3> = (0..path.ts.len()).map(|k| put(cols.iter().map(|c| c[k]).collect())).collect();
        let name = if paths.len() > 1 { path.method.name() } else { "" };
        s.line(Layer::new(Role::Main, &points).tone(j as u8).named(name));
        let spots: Vec<P3> = times.iter().map(|t| t.clamp(path.ts[0], path.ts[path.ts.len() - 1])).map(|t| put(cols.iter().map(|c| path.at(c, t).unwrap_or(f64::NAN)).collect())).collect();
        let dot = s.point(Layer::new(Role::Main, &spots[last..]).tone(j as u8));
        tracks.push(Track { target: Target::Points(dot), part: Part::All, data: spots.into_iter().flatten().collect() });
    }
    s.frames = Some(Frames { name: "t".into(), at: last, tracks, texts: times.iter().map(|t| format!("t = {}", num(*t))).collect(), times });
    Ok(())
}

/// 初めからの最大のずれと、値の大きさ
fn spread(vs: &[f64], origin: usize) -> f64 {
    vs.iter().fold(0.0f64, |m, v| m.max((v - vs[origin]).abs()))
}

/// 分かったこと: 数値の誤差の大きさ・変わらない和・止まった所・解き方のずれ
fn findings(s: &mut Scene, sys: &System, paths: &[Path], check: Option<&Path>, h: f64) {
    let main = &paths[0];
    let mut dy = vec![0.0; sys.states];
    sys.rhs()(sys.t0, &sys.start, &mut dy);
    if dy.iter().any(|v| !v.is_finite()) {
        s.note("初めの点で、式の値がありません（0 での割り算・負の数の平方根など。初めの値を変えてください）");
    } else {
        for &k in &main.stops {
            s.note(format!("t = {} で止まりました（値が発散したか、式の値がなくなりました）", num(main.ts[k])));
        }
    }
    if let Some(c) = check {
        if let Some(t) = super::unsure(main, c) {
            s.note(format!("t = {} あたりから先は、計算の誤差が大きく育って、値は当てになりません（許す誤差を 1000 倍にした計算と 1 % 以上違います）", num(t)));
        } else if main.ts.len() > 1 && main.stops.is_empty() {
            let gap = c.ts.iter().enumerate().step_by((c.ts.len() / 200).max(1)).filter(|(_, t)| **t >= main.ts[0] && **t <= main.ts[main.ts.len() - 1]).fold(0.0f64, |m, (j, t)| {
                (0..sys.states).fold(m, |m, k| m.max((main.dense(k, *t) - c.ys[k][j]).abs()))
            });
            s.note(format!("数値解です。誤差の目安は {}（許容誤差を 1000 倍にした計算との差の最大値）", if gap == 0.0 { "0（丸めの範囲）".into() } else { power(gap, 0) }));
        }
    }
    // 1 階で名前が 1 つなら、和と 2 乗の和が変わらないか
    if let ([f], true) = (sys.families.as_slice(), main.ts.len() > 1) {
        if f.order == 1 && f.count() > 1 {
            let n = pretty(&f.name);
            for (label, square) in [(format!("Σ {n}_i"), false), (format!("Σ {n}_i²"), true)] {
                let mut sum = vec![0.0; main.ts.len()];
                let mut size = 0.0f64;
                for c in &main.ys {
                    for (o, v) in sum.iter_mut().zip(c) {
                        *o += if square { v * v } else { *v };
                    }
                    size = size.max(c.iter().fold(0.0f64, |m, v| m.max(if square { v * v } else { v.abs() })));
                }
                let far = spread(&sum, main.origin);
                if far <= 1e-9 * size && size > 0.0 {
                    let v = sum[main.origin];
                    s.note(format!("{label} は {} のまま変わりません（ずれは {} まで。数値解での確かめ）", num(if v.abs() <= 1e-13 * size { 0.0 } else { v }), rough(far, 0)));
                }
            }
        }
    }
    if paths.len() < 2 {
        return;
    }
    s.note(format!("解き方の比べ: うすい色の違う線は、刻み h = {} のわざと粗い計算です（ずれは解き方のもので、式の性質ではありません）", num(h)));
    if paths.iter().any(|p| p.method == Method::Symplectic) && !sys.split {
        s.note("半陰的オイラーは、番号の順に、新しい値を使って進めます（状態が 2 つの組に分かれないので、保存量を保つ性質は期待できません）");
    }
    for p in &paths[1..] {
        if p.ts.len() < 2 {
            continue;
        }
        // いちばん離れた時刻と成分（どちらにもある時刻の中で）
        let (lo, hi) = (main.ts[0].max(p.ts[0]), main.ts[main.ts.len() - 1].min(p.ts[p.ts.len() - 1]));
        let (mut far, mut when) = (0.0f64, lo);
        for (j, t) in p.ts.iter().enumerate().filter(|(_, t)| **t >= lo && **t <= hi).step_by((p.ts.len() / 1000).max(1)) {
            for k in 0..sys.states {
                let d = (main.dense(k, *t) - p.ys[k][j]).abs();
                if d > far {
                    (far, when) = (d, *t);
                }
            }
        }
        let stop = if p.stops.is_empty() { String::new() } else { format!("。t = {} で発散しました", num(hi)) };
        s.note(format!("{}（h = {}）は、ふだんの解き方から、最大で {} ずれています（t = {}）{stop}", p.method.name(), num(h), rough(far, 1), num(when)));
    }
}

/// ⚙「見張る量」のグラフ
fn watches(row: &Row, s: &mut Scene, sys: &System, paths: &[Path], h: f64) -> Result<(), String> {
    let Some(text) = row.settings.text("watch") else { return Ok(()) };
    let main = &paths[0];
    for a in split_args(text).ok_or("見張る量の括弧が合っていません")?.into_iter().filter(|a| !a.text.is_empty()) {
        let q = sys.quantity(&a.text, "見張る量")?;
        let name = super::shown(&a.text);
        let own = sys.along(&q, main);
        let keep = thin(&[&own], main.ts.len());
        let xs: Vec<f64> = keep.iter().map(|k| main.ts[*k]).collect();
        let mut series = vec![Series { name: if paths.len() > 1 { main.method.name().into() } else { name.clone() }, ys: keep.iter().map(|k| own[*k]).collect() }];
        let mut gaps = vec![Series { name: main.method.name().into(), ys: keep.iter().map(|k| (own[*k] - own[main.origin]).abs().max(1e-17)).collect() }];
        s.note(format!("見張る量 {name}: 初めは {}、初めからのずれは {} まで", num(own[main.origin]), rough(spread(&own, main.origin), 1)));
        for p in &paths[1..] {
            let vs = sys.along(&q, p);
            let ys: Vec<f64> = xs.iter().map(|t| p.at(&vs, *t).unwrap_or(f64::NAN)).collect();
            s.note(format!("{}（h = {}）では、{name} のずれは {} まで", p.method.name(), num(h), rough(spread(&vs, p.origin), 1)));
            gaps.push(Series { name: p.method.name().into(), ys: ys.iter().map(|v| (v - vs[p.origin]).abs().max(1e-17)).collect() });
            series.push(Series { name: p.method.name().into(), ys });
        }
        s.graphs.push(MiniSeries { title: format!("見張る量 {name}"), xs: xs.clone(), series, log: [false, false], follow: Follow::Frames });
        if row.settings.on("drift", false) {
            s.graphs.push(MiniSeries { title: format!("{name} の、初めからのずれ"), xs, series: gaps, log: [false, true], follow: Follow::Frames });
        }
    }
    Ok(())
}
