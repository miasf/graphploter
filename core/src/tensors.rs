//! 添字つきのテンソルを、式の一覧の値として扱う土台。
//!
//! | 書き方 | |
//! |---|---|
//! | $T_{ijk}=i-2j+3k,\ 1\le i\le2,\ \dots$・$T_{ij1}=A_{ij}$・$T_{::1}=A$ | 成分・断面で決める |
//! | $T=u\otimes v\otimes w$・$v^{\otimes3}$・$\sum_{r}a_r\otimes b_r\otimes c_r$・$2T-3S$ | 式で決める |
//! | $T=\{((i,j,k),ijk)\mid i,j,k\in\{1,2\}\}$ | 番号から値への対応が 1 つに決まり、抜けの無い集合 |
//! | $T_{231}$・$T_{ij2}$・$\sum_kT_{ijk}w_k$・$T(\cdot,v,w)$・$\lVert T\rVert_F$・$T_{(ijk)}$ | 使う |
//!
//! # ほかの機能から使う口
//!
//! - 値の型は [`Tensor`]（[`value`]）: 形 [`Tensor::shape`]（`&[usize]`）と、成分の入口 [`Tensor::at`]（番号は 1 から）。
//!   全部を行優先に並べるのは [`Tensor::cells`]。決めていない成分は [`Halt::Undecided`]（0 ではない）
//! - 行の中の名前・式の値は [`read`]（`tensors::read("T")`・`tensors::read("u⊗v⊗w")`）。式の一覧は、[`open`] が読んだもの
//! - 自分の行の見分けは、自分のファイルに置く。[`open`] は、下の形の行だけを書き換える
//!
//! # 行の読み方
//!
//! [`open`]（`generic::install` の、ほかの段より先）が、テンソルを決めた行と、使う行を見つける。軸 2 本までの答えは、今までの数・組・行列の文に書き換えて
//! 今までの道が描く。軸 3 本からの答えと、番号の付いた等式は `@tensor(番号)` に替えて `views/tensors.rs` が描く。
//! 範囲の書いてある $T_{ijk}=\dots$ は今までの族（`textbook/index_rows.rs`）のままで、範囲を別の行・右辺から補うだけにする。
//! 番号の文字は、その行の中だけの名前に替えて読む（虚数単位 $i$・スライダー $k$ と紛れず、行の外に漏れない）

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use crate::eval::Params;
use crate::exact::latex::to_engine;
use crate::exact::term::{self, Term};
use crate::exact::vanish::{self, Zero};
use crate::generic::Scan;
use crate::parser::{Expr, Rel, Tok};
use crate::textbook::{entries, index_rows};
use crate::views::set_of_sets::split;

mod branches;
mod calc;
mod claims;
pub(crate) mod networks;
mod sets;
pub(crate) mod shared;
mod text;
pub mod value;

use calc::{Env, Place, Rule, Sheet};
use text::{is_index, marked, own, plain, sealed, single, spread, symbols};
pub use value::{described, place, places, shape_text, Got, Halt, Tensor};

/// 行の答え（軸 3 本からのテンソル・番号の付いた等式）
#[derive(Clone, Default)]
pub(crate) struct Shown {
    pub kind: String,
    pub notes: Vec<String>,
    pub tensor: Option<Tensor>,
    /// 図の表の名前（その名前だけの行 `T`）
    pub label: Option<String>,
    /// 右下に出す式（軸 3 本からの表でない答え）
    pub value: Option<Term>,
    /// この行が決める名前
    pub name: Option<String>,
    /// 使った定義とスライダー
    pub uses: Vec<String>,
}

/// 和 $S_{ij}=\sum_kT_{ijk}w_k$ の行の、足す前の項（$T_{ijk}w_k$）
#[derive(Clone)]
pub(crate) struct Terms {
    /// 軸は、残る番号、足す番号の順
    pub tensor: Tensor,
    /// 軸の文字
    pub letters: Vec<String>,
    /// 後ろの何本が、足す番号か
    pub summed: usize,
    /// この行が決める名前
    pub name: Option<String>,
    pub uses: Vec<String>,
}

thread_local! {
    /// 直前に読んだ式の一覧（ほかの機能が [`read`] で使う）
    static SHEET: RefCell<Option<Rc<Sheet>>> = const { RefCell::new(None) };
    /// 行の番号の文 → 答え
    static SHOWN: RefCell<Vec<(String, Shown)>> = const { RefCell::new(Vec::new()) };
    /// 何番目の行か・読み終わった文（[`settle`]）・和の、足す前の項
    static TERMS: RefCell<Vec<(usize, String, Terms)>> = const { RefCell::new(Vec::new()) };
    /// 書き換えた行の文 → 注と、使った名前
    static NOTES: RefCell<Vec<(String, Vec<String>, Vec<String>)>> = const { RefCell::new(Vec::new()) };
    /// 前の一覧（答えの成分を、まだ計算するかもしれない）
    static OLD: RefCell<Vec<Rc<Sheet>>> = const { RefCell::new(Vec::new()) };
    /// 一覧を読む途中で、中からもう一度読んでいる間は、開かない
    static INSIDE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 一覧を読み終わるまで（[`INSIDE`]）
pub(crate) struct Within(bool);

impl Within {
    fn enter() -> Within {
        Within(INSIDE.with(|i| i.replace(true)))
    }
}

impl Drop for Within {
    fn drop(&mut self) {
        INSIDE.with(|i| i.set(self.0));
    }
}

/// 行 `@tensor(番号)` の答え
pub(crate) fn shown(source: &str) -> Option<Shown> {
    SHOWN.with(|s| s.borrow().iter().find(|x| x.0 == source.trim()).map(|x| x.1.clone()))
}

/// 和の行の、足す前の項（`source` は読んだ後の文）
pub(crate) fn terms(source: &str) -> Option<Terms> {
    TERMS.with(|s| s.borrow().iter().find(|x| x.1 == source.trim()).map(|x| x.2.clone()))
}

/// 行を全部読み終わった後の文を、足す前の項に結び付ける（ここの後の段も、行を書き換える）
pub(crate) fn settle(rows: &[String]) {
    if !INSIDE.with(|i| i.get()) {
        TERMS.with(|s| s.borrow_mut().iter_mut().for_each(|x| if let Some(r) = rows.get(x.0) { x.1 = r.trim().into() }));
    }
}

/// 書き換えた行に、読み方の注と、使った名前を足す
pub(crate) fn explain(source: &str) {
    let found = NOTES.with(|n| n.borrow().iter().find(|x| x.0 == source.trim()).cloned());
    let Some((_, notes, uses)) = found else { return };
    notes.iter().for_each(|n| crate::expand::add_note(n));
    crate::exterior::mark(&uses);
}

/// 式 `text`（`T`・`u⊗v⊗w`・`2T-S`・行列やベクトルの名前）の値。テンソルの行の無い一覧・テンソルにならない式は None
pub fn read(text: &str) -> Option<Got<Tensor>> {
    let sheet = SHEET.with(|s| s.borrow().clone())?;
    let e = compile(&sheet, text, &[]).ok()?;
    if !matches!(e, Expr::Var(_)) && !sheet.touches(&e) && !text.contains('⊗') {
        return None;
    }
    Some(sheet.value(&e, &Env::new()))
}

fn close() {
    // テンソルは一覧を持ち、一覧はテンソルを覚えるので、輪を切ってから捨てる
    retire();
    for s in OLD.with(|s| std::mem::take(&mut *s.borrow_mut())) {
        s.made.borrow_mut().clear();
        s.rules.borrow_mut().clear();
    }
    SHOWN.with(|s| s.borrow_mut().clear());
    NOTES.with(|n| n.borrow_mut().clear());
    TERMS.with(|n| n.borrow_mut().clear());
}

/// 今の一覧を、前の一覧にする
fn retire() {
    if let Some(s) = SHEET.with(|s| s.borrow_mut().take()) {
        OLD.with(|o| o.borrow_mut().push(s));
    }
}

/// 左辺の形
#[derive(Debug, Clone)]
struct Head {
    name: String,
    /// 左辺の番号（`T=…` なら None）。文字は書いたまま
    places: Option<Vec<Place>>,
    body: String,
    /// 右辺の後ろに書いた条件
    tail: Vec<String>,
}

/// 行 `T_(…)=…`・`T=…` の形
fn head(line: &str) -> Option<Head> {
    if line.starts_with('@') || !line.contains('=') {
        return None;
    }
    let s = Scan::new(line)?;
    let Tok::Var(name) = s.tok(0)? else { return None };
    let (places, at) = match text::subscript(&s, 0) {
        Some((list, end)) => {
            let one = |t: &String| {
                if t.as_str() == format!("{{{}}}", text::ALL) || t == text::ALL {
                    return Some(Place::All);
                }
                match t.parse::<usize>() {
                    Ok(0) => None,
                    Ok(n) => Some(Place::At(n)),
                    Err(_) => single(t).filter(|v| is_index(v)).map(Place::Letter),
                }
            };
            (Some(list.iter().map(one).collect::<Option<Vec<_>>>()?), end + 1)
        }
        None => (None, 1),
    };
    if s.tok(at) != Some(&Tok::Rel(Rel::Eq)) {
        return None;
    }
    let right = s.from(at + 1);
    let parts = split(&right, |c| c == ',');
    let body = parts.first()?.to_string();
    let b = Scan::new(&body)?;
    if body.is_empty() || b.outside(|t| matches!(t, Tok::Rel(_) | Tok::Sym('⇔' | '⇒' | '∈'))) {
        return None;
    }
    if let Some(p) = &places {
        let letters: Vec<&String> = p.iter().filter_map(|p| if let Place::Letter(v) = p { Some(v) } else { None }).collect();
        if letters.iter().enumerate().any(|(k, v)| letters[..k].contains(v)) {
            return None;
        }
    }
    Some(Head { name: name.clone(), places, body, tail: parts[1..].iter().map(|p| p.to_string()).collect() })
}

/// 左辺の番号の文字（数や : があれば None）
fn letters_of(h: &Head) -> Option<Vec<String>> {
    h.places.as_ref()?.iter().map(|p| if let Place::Letter(v) = p { Some(v.clone()) } else { None }).collect()
}

/// 番号を動かす最大・最小の命令か
fn is_extreme(op: &str) -> bool {
    matches!(op, "max" | "min" | "choicemax" | "choicemin")
}

/// $\max_{i,j,k}T_{ijk}$ は「実数 i を動かす最大」の文 `@max(i∈ℝ)` で届く。テンソルの番号の文字なら、番号の全部を動かす `@max(i,1,全部)` に
fn extremes(body: &str, sheet: &Rc<Sheet>) -> Option<String> {
    if !body.contains("max(") && !body.contains("min(") {
        return Some(body.into());
    }
    let s = Scan::new(body)?;
    let mut out = String::new();
    let mut at = 0;
    for k in 0..s.len_tokens() {
        let Some(Tok::Op(o)) = s.tok(k).filter(|t| matches!(t, Tok::Op(o) if is_extreme(o))) else { continue };
        let Some(end) = (s.tok(k + 1) == Some(&Tok::LParen)).then(|| s.close(k + 1)).flatten() else { continue };
        let inner = s.chars(s.start(k + 2), s.start(end));
        let (v, set) = inner.split_once('∈').map_or((inner.as_str(), None), |(v, set)| (v, Some(set.trim())));
        let Some(v) = single(v).filter(|v| is_index(v) && !sheet.params.contains_key(v)) else { continue };
        // 後ろの式で、番号として使っているか
        let numbered = (end + 1..s.len_tokens()).any(|j| s.around(j).iter().any(|&a| a > 0 && s.tok(a - 1) == Some(&Tok::Sub)) && entries::letter(s.tok(j)).as_ref() == Some(&v));
        if !numbered {
            continue;
        }
        let ends = match set {
            None | Some("ℝ" | "ℤ" | "ℕ") => format!("1,{{{}}}", text::ALL),
            Some(set) => {
                let Some(list) = members(set, sheet) else { continue };
                let (Some(a), Some(b)) = (list.first(), list.last()) else { continue };
                if (b - a) as usize + 1 != list.len() {
                    continue;
                }
                format!("{a},{b}")
            }
        };
        out += &s.chars(at, s.start(k));
        out += &format!("@{}({},{ends})", o.trim_start_matches("choice"), crate::views::written(&v));
        at = s.end(end);
    }
    Some(out + &s.chars(at, s.len()))
}

/// 文の中の Σ・Π・最大・最小が動かす文字
fn bound(s: &Scan) -> Vec<String> {
    let mut out = Vec::new();
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Op(o)) if matches!(o.as_str(), "sum" | "prod" | "sumset" | "prodset") || is_extreme(o)) || s.tok(k + 1) != Some(&Tok::LParen) {
            continue;
        }
        let end = s.close(k + 1).unwrap_or(0);
        for j in k + 2..end {
            match s.tok(j) {
                Some(Tok::LParen | Tok::RParen | Tok::Comma) if s.around(j).len() > 1 || s.tok(j) == Some(&Tok::LParen) => continue,
                t => match entries::letter(t) {
                    // 最大・最小は、番号になる文字だけ
                    Some(v) if !out.contains(&v) && (is_index(&v) || !matches!(s.tok(k), Some(Tok::Op(o)) if is_extreme(o))) => out.push(v),
                    Some(_) => {}
                    None => break,
                },
            }
            // `(r,1,R)` の後ろの端は、文字でない
            if s.around(j).len() == s.around(k).len() + 1 {
                break;
            }
        }
    }
    out
}

/// 命令の名前 einsum の 1 つ目の引数に、引用符を補う（`\operatorname{einsum}(\text{ij,jk->ik},A,B)`）
fn quoted(line: &str) -> String {
    let Some(k) = line.find("einsum}") else { return line.into() };
    let Some(open) = line[k..].find('(').map(|o| k + o + 1) else { return line.into() };
    let rest = &line[open..];
    if rest.trim_start().starts_with('"') {
        return line.into();
    }
    let Some(arrow) = rest.find("->") else { return line.into() };
    let end = rest[arrow..].find([',', ')']).map_or(rest.len(), |e| arrow + e);
    let out = format!("{}\"{}\"{}", &line[..open], rest[..end].trim(), &rest[end..]);
    // 後ろにもう 1 つあれば、それも
    let next = open + end + 2;
    if out[next.min(out.len())..].contains("einsum}") { format!("{}{}", &out[..next], quoted(&out[next..])) } else { out }
}

/// 名前（`T`・`T_231` の T）
fn named_by(v: &str) -> &str {
    crate::expand::split_subscript(v).map_or(v, |x| x.0)
}

/// 式を読む。`letters` は、この行の番号の文字
fn compile(sheet: &Rc<Sheet>, body: &str, letters: &[String]) -> Result<Expr, String> {
    let body = symbols(body, !sheet.known("delta"), !sheet.known("varepsilon") && !sheet.known("epsilon")).ok_or("この行の字を読めません")?;
    let body = extremes(&body, sheet).ok_or("この行の字を読めません")?;
    let mut all = letters.to_vec();
    let s = Scan::new(&body).ok_or("この行の字を読めません")?;
    all.extend(bound(&s).into_iter().filter(|v| !letters.contains(v)));
    let body = sealed(&body, &all).ok_or("この行の字を読めません")?;
    let body = spread(&body, &|n| sheet.axes(n))?;
    let mut names: Vec<String> = sheet.rules.borrow().keys().cloned().collect();
    names.extend(calc::WORDS.iter().filter(|w| !sheet.known(w)).map(|w| w.to_string()));
    names.push(text::ENTRY.into());
    names.extend(sheet.shapes.keys().filter(|n| sheet.shaped_only(n)).cloned());
    if !sheet.sets.borrow().is_empty() {
        names.push("count".into());
    }
    names.extend(sheet.defs.names());
    crate::parser::parse_with(&body, &names).map_err(|e| text::restored(&e.to_string()))
}

/// 番号の文字ごとの範囲（1 から何まで）。1 から始まらない範囲・読めない条件があれば None
fn ranges(tail: &[String], letters: &[String], sheet: &Rc<Sheet>) -> Option<BTreeMap<String, usize>> {
    let whole = |list: &Vec<i64>| (!list.is_empty() && list.iter().zip(1..).all(|(a, k)| *a == k)).then_some(list.len());
    spans(tail, letters, sheet)?.into_iter().map(|(v, list)| Some((v, whole(&list)?))).collect()
}

/// 番号の文字ごとの、動く値（小さい順）。読めない条件があれば None
fn spans(tail: &[String], letters: &[String], sheet: &Rc<Sheet>) -> Option<BTreeMap<String, Vec<i64>>> {
    let mut out = BTreeMap::new();
    if tail.is_empty() {
        return Some(out);
    }
    // `{beta}, {gamma} ∈⦃1,2⦄` を、文字ごとの条件に（`{…}` の名前のまま写す。`1<=i, j, k<=3` の形は、下の関数が分ける）
    let mut parts: Vec<String> = Vec::new();
    let mut waiting: Vec<String> = Vec::new();
    for t in tail.iter().map(|t| t.trim()).filter(|t| !t.is_empty()) {
        if let Some(v) = single(t).filter(|v| letters.contains(v)) {
            waiting.push(v);
            continue;
        }
        let inside: Vec<&String> = letters.iter().filter(|v| index_rows::has_letter(t, v)).collect();
        if let ([v], true) = (inside.as_slice(), t.contains('∈') || t.contains("=[")) {
            for w in waiting.drain(..) {
                parts.push(index_rows::renamed(t, v, &crate::views::written(&w))?);
            }
        }
        parts.append(&mut waiting);
        parts.push(t.into());
    }
    parts.append(&mut waiting);
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
    let whole = |t: &str| compile(sheet, t, &[]).ok().and_then(|e| sheet.whole(&e, &Env::new()).ok());
    for c in index_rows::conditions(&parts, letters)? {
        let c = c.trim();
        let (v, list) = if let Some((v, (lo, hi))) = entries::condition(c) {
            let (lo, hi) = (whole(&lo)?, whole(&hi)?);
            // 並べるだけでメモリがあふれる範囲（0 ≤ i < 2^{31}）の成分は、テンソルとして持たない
            (hi.saturating_sub(lo) < 1 << 24).then_some(())?;
            (v, (lo..=hi).collect::<Vec<i64>>())
        } else {
            let (v, items) = match c.split_once('∈') {
                Some((_, set)) if matches!(set.trim(), "ℤ" | "ℕ") => continue,
                Some((v, set)) => (v, set.trim()),
                None => c.split_once('=')?,
            };
            (single(v)?, members(items, sheet)?)
        };
        if !letters.contains(&v) || out.get(&v).is_some_and(|m| *m != list) {
            return None;
        }
        out.insert(v, list);
    }
    Some(out)
}

/// 番号の集合 `⦃1,2⦄`・`[1,…,n]` の元（小さい順）
fn members(items: &str, sheet: &Rc<Sheet>) -> Option<Vec<i64>> {
    let whole = |t: &str| compile(sheet, t, &[]).ok().and_then(|e| sheet.whole(&e, &Env::new()).ok());
    let inner = items.trim().strip_prefix(['⦃', '[']).and_then(|t| t.strip_suffix(['⦄', ']']));
    let list: Option<Vec<i64>> = inner.filter(|t| !t.contains('∣')).and_then(|t| split(t, |c| c == ',').into_iter().map(whole).collect());
    let list = match list {
        Some(l) => l,
        None => crate::views::set_items(items, &sheet.params)?.iter().map(|t| t.parse().ok()).collect::<Option<_>>()?,
    };
    Some(list.into_iter().collect::<BTreeSet<i64>>().into_iter().collect())
}

/// 行の全部が番号の範囲なら、文字（`1<=i<=2,1<=j<=3`・`i,j∈⦃1,2⦄`・`i=[1,…,3]`）
fn only_ranges(line: &str) -> Option<Vec<String>> {
    if line.starts_with('@') || !(line.contains("<=") || line.contains('∈') || line.contains("=[")) || line.contains("_(") {
        return None;
    }
    let s = Scan::new(line)?;
    // 出てくる文字が、番号の文字と、範囲の端だけ
    let mut out: Vec<String> = Vec::new();
    for p in split(line, |c| c == ',') {
        let t = Scan::new(p)?;
        let v = if let Some((v, _)) = entries::condition(p) { v } else { entries::letter(t.tok(0))? };
        if !is_index(&v) {
            // `i=[1,…],m` の終わりの m は番号でない
            return None;
        }
        if !out.contains(&v) {
            out.push(v);
        }
    }
    (s.len_tokens() > 1 && !out.is_empty()).then_some(out)
}

/// `T∈ℝ^(2×3×3)` の名前と、軸の大きさの文
fn declared(line: &str) -> Option<(String, Vec<String>)> {
    let (name, space) = line.split_once('∈')?;
    let name = single(name.trim())?;
    let inner = space.trim().strip_prefix(['ℝ', 'ℂ', 'ℚ', 'ℤ'])?.trim().strip_prefix("^(")?.strip_suffix(')')?;
    let sizes = split(inner, |c| c == '×');
    (sizes.len() > 1 && !inner.contains('…')).then(|| (name, sizes.iter().map(|s| s.to_string()).collect()))
}

/// 決めた行 1 つ
struct Given {
    line: String,
    head: Head,
}

/// 名前の決め方の種類
#[derive(Clone, Copy, PartialEq)]
enum Way {
    /// 今までの族の行のまま（範囲がその行に書いてある）
    Family,
    /// 今までの族の行に、範囲を足した行
    Filled,
    /// ここだけで読む
    Own,
    /// ここで読むが、値は数・ベクトル・行列。行は値の文に書き換え、使う行は今までの道が名前で読む
    Plain,
    /// 今までの行のまま使う（V⊗V の元 `T=u⊗v`・`T=e_1⊗e_2⊗e_1`）。番号を付けた使い方だけ、ここで読む
    Beside,
    /// 番号 1 つか 2 つの行で、範囲も Σ の端も書いてあるもの。今までの道が（番号の表・行列として）読み、値だけをここでも使う
    Table,
}

struct Page<'a> {
    sheet: Rc<Sheet>,
    lines: Vec<String>,
    ways: BTreeMap<String, Way>,
    /// 決めた行（印を付けた文） → 名前
    owners: BTreeMap<String, String>,
    /// 範囲だけの行
    spans: Vec<(String, Vec<String>)>,
    params: &'a Params,
}

/// 行の行き先
enum Fate {
    Keep,
    /// 今までの道へ、この文で（注）
    Text(String, Vec<String>),
    Show(Box<Shown>),
    /// 定義の一覧から外す
    Drop,
}

fn hint(l: &str) -> bool {
    l.contains('⊗') || l.contains("einsum") || l.contains("_(") || l.contains("⦃((") || l.contains("@falling(") || l.contains("@dot(") || declared(l).is_some_and(|d| d.1.len() > 2)
}

/// 式の一覧の行 `src`（改行区切り）とこれから読む行 `rows` の、テンソルの行を読む。返すのは書き直した `src`（変わらなければ None）
/// 返す 2 つ目を捨てるまで、中からの読み直しでは開かない
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<(Option<String>, Within), String> {
    if INSIDE.with(|i| i.get()) {
        return Ok((None, Within::enter()));
    }
    let within = Within::enter();
    if !src.lines().chain(rows.iter().map(String::as_str)).any(hint) {
        retire();
        return Ok((None, within));
    }
    close();
    Ok((opened(src, rows, params)?, within))
}

fn opened(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    let Some(page) = gathered(src, rows, params) else { return Ok(None) };
    // これから読む行が使う行だけを開く
    let needed = page.reached(rows);
    let written: Vec<String> = rows.iter().map(|r| r.trim().to_string()).collect();
    let mut changed = false;
    // これから読む行の、一覧に入れる文（入れないなら None）
    let mut own: Vec<(String, Option<String>)> = Vec::new();
    for (k, (r, line)) in rows.iter_mut().zip(written).enumerate() {
        let listed = match page.fate(&line, true)? {
            Fate::Keep | Fate::Drop => Some(line.clone()),
            Fate::Text(t, notes) => {
                NOTES.with(|n| n.borrow_mut().push((t.clone(), notes, page.uses(&line))));
                *r = t.clone();
                changed = true;
                // 定義の行は、一覧にも同じ文で
                page.owners.contains_key(&quoted(&marked(&line))).then_some(t)
            }
            Fate::Show(s) => {
                *r = remember(&line, Shown { uses: page.uses(&line), ..*s });
                changed = true;
                None
            }
        };
        if let Some(t) = page.terms(&line) {
            TERMS.with(|s| s.borrow_mut().push((k, r.trim().to_string(), t)));
        }
        own.push((line, listed));
    }
    let mut out: Vec<String> = Vec::new();
    for l in src.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some((_, t)) = own.iter().find(|o| o.0 == l) {
            out.extend(t.clone());
            continue;
        }
        match if needed.contains(l) { page.fate(l, false).unwrap_or(Fate::Drop) } else if page.drops(l) { Fate::Drop } else { Fate::Keep } {
            Fate::Text(t, _) => {
                changed = true;
                out.push(t);
            }
            Fate::Drop | Fate::Show(_) => changed = true,
            Fate::Keep => out.push(l.into()),
        }
    }
    // 書き換えた定義の行が一覧に無ければ、足す
    out.extend(own.into_iter().filter(|(l, t)| t.as_ref().is_some_and(|t| t != l) && !src.lines().any(|x| x.trim() == l)).filter_map(|o| o.1));
    SHEET.with(|s| *s.borrow_mut() = Some(page.sheet.clone()));
    Ok(changed.then(|| out.join("\n")))
}

fn remember(line: &str, s: Shown) -> String {
    let n = format!("{line}{}{:?}", s.kind, s.notes).bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    let key = format!("@tensor({})", n % 1_000_000_007);
    SHOWN.with(|x| x.borrow_mut().push((key.clone(), s)));
    key
}

/// ベクトルの名前に使える字か（1 字の英字・ギリシャ文字）
fn is_vector(v: &str) -> bool {
    v != "i" && (v.chars().count() == 1 && v.chars().all(char::is_alphabetic) || crate::parser::is_greek_letter(v))
}

/// 文の中の名前（転置の印 `^(T)` の T は除く）
fn names(line: &str) -> Vec<String> {
    let Some(s) = Scan::new(line) else { return Vec::new() };
    let all: Vec<String> = s.names().into_iter().filter(|v| v != "T" || s.uses("T").any(|k| !transposing(&s, k))).collect();
    let mut out = all.clone();
    for v in all {
        let n = named_by(&v).to_string();
        if !out.contains(&n) {
            out.push(n);
        }
    }
    out
}

/// 字句 `k` が、転置の印 `^(T)`・`^T` の T か（テンソルの名前 T と見分ける）
fn transposing(s: &Scan, k: usize) -> bool {
    let before = |n: usize| k.checked_sub(n).and_then(|j| s.tok(j));
    matches!(s.tok(k), Some(Tok::Var(v)) if v == "T") && (before(1) == Some(&Tok::Caret) || before(1) == Some(&Tok::LParen) && before(2) == Some(&Tok::Caret) && s.tok(k + 1) == Some(&Tok::RParen))
}

/// 右辺が、ここで読む書き方か
fn special(body: &str) -> bool {
    // {Sym} は、括弧の前の命令だけ（対称微分 D_({sym})f の印ではない）
    let called = |w: &str| body.match_indices(w).any(|(k, _)| body[k + w.len()..].trim_start().starts_with('(') && !body[..k].trim_end().ends_with("_("));
    body.contains('⊗') || body.contains("einsum") || body.contains(text::ALL) || ["{Sym}", "{sym}", "{Alt}", "{alt}"].into_iter().any(called)
}

/// 一覧から、テンソルを決めた行を集める。1 つも無く、これから読む行にも書き方が無ければ None
fn gathered<'a>(src: &str, rows: &[String], params: &'a Params) -> Option<Page<'a>> {
    let mut lines: Vec<String> = src.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect();
    for r in rows.iter().map(|r| r.trim()) {
        if !lines.iter().any(|l| l == r) {
            lines.push(r.into());
        }
    }
    // 自分で決めた演算 (a,b)⊗(c,d)=… の ⊗ は、テンソル積ではない
    let mine = lines.iter().any(|l| l.split_once('=').is_some_and(|(left, _)| left.contains('⊗') && left.starts_with('(')));
    let read: Vec<(String, String)> = lines.iter().map(|l| (l.clone(), quoted(&marked(l)))).collect();
    let mut heads: Vec<Given> = Vec::new();
    for (l, m) in &read {
        let Some(h) = head(m).or_else(|| sets::head(m)) else { continue };
        // u_{ij}・t_i・ρ_{ij} の字は、番号が付いていれば（ρ は、テンソル積の式でも）座標・媒介変数ではない
        let lettered = h.places.is_some() && crate::expand::callable(&h.name) || h.body.contains('⊗') && matches!(h.name.as_str(), "rho" | "phi" | "theta");
        if !(crate::expand::definable(&h.name) || lettered) || params.contains_key(&h.name) || mine && h.body.contains('⊗') {
            continue;
        }
        heads.push(Given { line: l.clone(), head: h });
    }
    // 軸 3 本からの番号の行・ここで読む右辺の行と、それを使う行
    let mut taken: BTreeSet<String> = BTreeSet::new();
    let many = |h: &Head| h.places.as_ref().is_some_and(|p| p.len() > 2 || p.contains(&Place::All)) || special(&h.body) || h.body.starts_with("⦃((") && h.places.is_none() && sets::head(&format!("{}={}", crate::views::written(&h.name), h.body)).is_some() || h.places.is_some() && h.body.contains("@falling(") && h.body.contains("@sum");
    // これから読む行が、範囲を書かずに、もう決めてある番号の行と同じ左辺なら、確かめる等式
    let lettered = |h: &Head| h.places.as_ref().is_some_and(|p| p.len() > 1 && p.iter().all(|p| matches!(p, Place::Letter(_))));
    let again: BTreeSet<String> = heads
        .iter()
        .filter(|g| lettered(&g.head) && g.head.tail.is_empty() && rows.iter().any(|r| r.trim() == g.line) && !names(&g.head.body).contains(&g.head.name))
        .filter(|g| heads.iter().take_while(|f| f.line != g.line).any(|f| f.head.name == g.head.name && lettered(&f.head) && !names(&f.head.body).contains(&f.head.name)))
        .map(|g| g.head.name.clone())
        .collect();
    let plural = |h: &Head| h.body.contains("⊤)") && h.places.as_ref().is_some_and(|p| p.len() == 1);
    loop {
        let more: Vec<String> = heads
            .iter()
            .filter(|g| !taken.contains(&g.head.name) && (many(&g.head) || plural(&g.head) || again.contains(&g.head.name) || names(&g.head.body).iter().any(|n| n != &g.head.name && taken.contains(n))))
            .map(|g| g.head.name.clone())
            .collect();
        if more.is_empty() {
            break;
        }
        taken.extend(more);
    }
    // `T_231=…` は、T を決めた行があれば、名前の定義でなく成分の等式
    let digit = |h: &Head| h.places.is_none() && crate::expand::split_subscript(&h.name).is_some_and(|(n, d)| d.len() > 1 && taken.contains(n));
    heads.retain(|g| !digit(&g.head));
    // 名前ごとの、決める行。1 行目と同じ形の行は、確かめる等式
    let mut groups: BTreeMap<String, Vec<Given>> = BTreeMap::new();
    for g in heads.into_iter().filter(|g| taken.contains(&g.head.name)) {
        let list = groups.entry(g.head.name.clone()).or_default();
        let fixed = |h: &Head| h.places.as_ref().map(|p| p.iter().map(|p| if let Place::At(n) = p { *n } else { 0 }).collect::<Vec<_>>());
        let own = names(&g.head.body).contains(&g.head.name);
        let first = list.first().map(|f| (f.head.places.as_ref().map(Vec::len), fixed(&f.head)));
        let fits = match (&first, fixed(&g.head)) {
            (None, _) => true,
            (Some((_, None)), _) | (_, None) => false,
            // 断面で決める行の続き
            (Some((n, Some(f))), Some(p)) => *n == Some(p.len()) && f.iter().any(|i| *i > 0) && p.iter().any(|i| *i > 0) && !list.iter().any(|l| fixed(&l.head).as_ref() == Some(&p)),
        };
        if fits && !own {
            list.push(g);
        }
    }
    groups.retain(|_, g| !g.is_empty());
    let mut spans: Vec<(String, Vec<String>)> = Vec::new();
    for l in &lines {
        let Some(letters) = only_ranges(l) else { continue };
        let used = |g: &Given| g.head.places.iter().flatten().any(|p| matches!(p, Place::Letter(v) if letters.contains(v)));
        if groups.values().flatten().any(used) {
            spans.push((l.clone(), letters));
        }
    }
    // 番号の付いたテンソルの行が無くても、行列の番号の式・einsum・テンソル積の式はここで読む
    let loose = rows.iter().any(|r| {
        let m = marked(r);
        declared(&m).is_some_and(|d| d.1.len() > 2) || m.starts_with("⦃((") || ["@falling(", "@dot(", "@cdiff(", "epsilon}_("].iter().any(|w| m.contains(w)) || special(&m) && !mine || m.contains("⊤)") || Scan::new(&m).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(_))) && text::subscript(&s, k).is_some_and(|(l, _)| l.iter().any(|t| single(t).is_some_and(|v| is_index(&v))))))
    });
    // 形だけを書いたテンソルを、これから読む行が使う
    let sized = |l: &String| declared(l).is_some_and(|d| d.1.len() > 2 && rows.iter().any(|r| names(&marked(r)).contains(&d.0)));
    if groups.is_empty() && !loose && !lines.iter().any(sized) {
        return None;
    }
    // ほかの行の定義の表。テンソルを使う行は、ここで読むので入れない
    let ours: BTreeSet<&String> = groups.values().flatten().map(|g| &g.line).collect();
    // 形の行 T∈ℝ^(2×3×4) の下の size(T)=24 は、関数 size の定義でなく、確かめる等式
    let measured = |l: &String| {
        let t = marked(l);
        ["{shape}", "{size}", "{ndim}"].iter().any(|w| t.trim_start().starts_with(w)) && lines.iter().filter_map(|m| declared(m)).any(|d| names(&t).contains(&d.0))
    };
    let rest: Vec<&str> = lines
        .iter()
        .filter(|l| !measured(l) && !ours.contains(l) && !spans.iter().any(|s| s.0 == **l) && declared(l).is_none() && !names(&marked(l)).iter().any(|n| groups.contains_key(n)) && (l.contains('=') || l.contains('∈')))
        .map(String::as_str)
        .collect();
    let rest = rest.join("\n");
    let guard = crate::generic::install(&rest, &mut [], params).unwrap_or_else(|_| crate::expand::install(crate::expand::Defs::parse(&rest, params)));
    let mut sheet = Sheet::new(crate::expand::current_defs(), params);
    for l in &lines {
        let Some((name, sizes)) = declared(l) else { continue };
        let whole = |t: &String| t.trim().parse::<usize>().ok().or_else(|| crate::equation::eval_constant_with(t, params).ok().filter(|v| v.0.fract() == 0.0 && v.0 >= 1.0).map(|v| v.0 as usize)).filter(|n| *n > 0);
        if let Some(s) = sizes.iter().map(whole).collect::<Option<Vec<_>>>() {
            sheet.shapes.entry(name).or_insert(s);
        }
    }
    let mut sheet = Rc::new(sheet);
    let mut found = BTreeMap::new();
    for (l, letters) in &spans {
        let parts: Vec<String> = split(l, |c| c == ',').into_iter().map(String::from).collect();
        found.extend(ranges(&parts, letters, &sheet)?.into_iter().map(|(v, n)| (own(&v), n)));
    }
    if let Some(s) = Rc::get_mut(&mut sheet) {
        s.ranges = found;
    }
    let mut page = Page { sheet, lines, ways: BTreeMap::new(), owners: BTreeMap::new(), spans, params };
    page.settle(groups);
    let open: Vec<String> = page.sheet.shapes.keys().filter(|n| page.sheet.shaped_only(n)).cloned().collect();
    page.ways.extend(open.into_iter().map(|n| (n, Way::Own)));
    drop(guard);
    // 決まったものが無く、ばらの行も無ければ、今までの道へ
    (!page.ways.is_empty() || loose).then_some(page)
}

impl Page<'_> {
    /// 使う名前が全部そろった順に、行を読んで登録する。読めない名前は、今までの道に任せる
    fn settle(&mut self, mut groups: BTreeMap<String, Vec<Given>>) {
        let mut failed: BTreeSet<String> = BTreeSet::new();
        loop {
            let ready: Vec<String> = groups.iter().filter(|(n, g)| !g.iter().any(|g| names(&g.head.body).iter().any(|m| m != *n && groups.contains_key(m)))).map(|x| x.0.clone()).collect();
            if ready.is_empty() {
                break;
            }
            for name in ready {
                let Some(list) = groups.remove(&name) else { continue };
                let borrowed = list.iter().any(|g| names(&g.head.body).iter().any(|n| failed.contains(n)));
                let Some((rules, way)) = self.rules(&name, &list).filter(|_| !borrowed) else {
                    failed.insert(name);
                    continue;
                };
                self.sheet.rules.borrow_mut().insert(name.clone(), Rc::new(rules));
                self.sheet.made.borrow_mut().remove(&name);
                let beside = way == Way::Own && list.len() == 1 && list[0].head.places.is_none() && list[0].head.body.contains('⊗');
                if beside {
                    // 行列だけの ⊗・数にならない式は、今までのまま
                    let t = self.sheet.named(&name);
                    let two = |t: &Tensor| t.axes() < 3;
                    let units = names(&list[0].head.body).iter().any(|n| text::unit(n).is_some() && !self.sheet.known(n));
                    match t {
                        Some(Ok(t)) if t.axes() > 1 && (two(&t) || units && !self.kronecker(&list[0].head.body)) => {
                            self.ways.insert(name.clone(), Way::Beside);
                        }
                        Some(Ok(t)) if t.axes() > 2 => {
                            self.ways.insert(name.clone(), Way::Own);
                        }
                        _ => {
                            self.sheet.rules.borrow_mut().remove(&name);
                            self.sheet.made.borrow_mut().remove(&name);
                            continue;
                        }
                    }
                } else {
                    let small = way == Way::Own && matches!(self.sheet.named(&name), Some(Ok(t)) if (1..=2).contains(&t.axes()));
                    self.ways.insert(name.clone(), if small { Way::Plain } else { way });
                }
                for g in &list {
                    self.owners.insert(quoted(&marked(&g.line)), name.clone());
                    self.owners.insert(marked(&g.line), name.clone());
                }
            }
        }
    }

    /// 式の ⊗ が、行列どうしのクロネッカー積か
    fn kronecker(&self, body: &str) -> bool {
        names(body).iter().any(|n| self.sheet.axes(n) == Some(2)) || body.contains('⟦')
    }

    /// 名前を決める行を読む
    fn rules(&self, name: &str, list: &[Given]) -> Option<(Vec<Rule>, Way)> {
        let mut out = Vec::new();
        let mut way = Way::Own;
        for g in list {
            if let Some(r) = sets::rule(&g.head, &self.sheet) {
                self.sheet.sets.borrow_mut().insert(name.into());
                out.push(r);
                continue;
            }
            let letters: Vec<String> = g.head.places.iter().flatten().filter_map(|p| if let Place::Letter(v) = p { Some(v.clone()) } else { None }).collect();
            if g.head.body.contains(['⦃', '→', '↦', '"']) && !g.head.body.contains("einsum") {
                return None;
            }
            let ranges = ranges(&g.head.tail, &letters, &self.sheet)?;
            if g.head.places.is_none() && !g.head.tail.is_empty() {
                return None;
            }
            // e_1 の空間の次元
            let top = names(&g.head.body).iter().filter(|n| text::unit(n).is_some() && !self.sheet.known(n)).filter_map(|n| text::unit(n)).max();
            if let Some(k) = top {
                let own = self.sheet.shapes.get(name).map(|s| s.iter().copied().max().unwrap_or(k));
                let space = self.lines.iter().find_map(|l| l.split_once('=')?.1.trim().strip_prefix("ℝ^(")?.strip_suffix(')')?.parse::<usize>().ok());
                self.sheet.guessed.set(own.or(space).unwrap_or(0).max(k).max(self.sheet.guessed.get()));
            }
            let body = compile(&self.sheet, &g.head.body, &letters).ok()?;
            let places = g.head.places.as_ref().map(|p| p.iter().map(|p| if let Place::Letter(v) = p { Place::Letter(own(v)) } else { p.clone() }).collect::<Vec<_>>());
            let plainly = list.len() == 1 && places.as_ref().is_some_and(|p| p.len() > 2 && p.iter().all(|p| matches!(p, Place::Letter(_))));
            // ギリシャ文字の番号は、今までの族では読めない
            let plainly = plainly && letters.iter().all(|v| v.chars().count() == 1);
            if plainly && !special(&g.head.body) {
                // `i=[1,2]` の形の範囲は、今までの族では読めない
                let full = letters.iter().all(|v| ranges.contains_key(v)) && !g.head.tail.iter().any(|t| t.contains("=[") && !t.contains('…'));
                let theirs = names(&g.head.body).iter().all(|n| !matches!(self.ways.get(n), Some(Way::Own | Way::Beside | Way::Plain))) && !g.head.body.contains("⊤)") && !g.head.body.contains("lpnorm") && !g.head.body.contains("@dot");
                way = if !theirs { Way::Own } else if full { Way::Family } else { Way::Filled };
            }
            // 範囲も Σ の端も書いてある、番号 2 つまでの行は、今までの道が読める（大きければ番号の表の図になる）
            let short = list.len() == 1 && places.as_ref().is_some_and(|p| p.len() < 3 && p.iter().all(|p| matches!(p, Place::Letter(_))));
            if short && letters.iter().all(|v| ranges.contains_key(v)) && !g.head.tail.iter().any(|t| t.contains("=[") && !t.contains('…')) && self.theirs(&g.head.body, &letters) {
                way = Way::Table;
            }
            // 範囲を省いた行 R_j=Σ_kP_kQ_{kj} も、行列とベクトルだけなら同じ（数に直すと、番号ごとの項を開いて見る図が描けない）
            let flat = names(&g.head.body).iter().all(|n| !matches!(self.ways.get(n), Some(Way::Own | Way::Beside | Way::Family | Way::Filled)));
            if short && flat && self.opens(&g.line) {
                way = Way::Table;
            }
            out.push(Rule { places, body, ranges: ranges.into_iter().map(|(v, n)| (own(&v), n)).collect_tree() });
        }
        Some((out, way))
    }

    /// 行列・ベクトルだけの、範囲を省いた和・最大・残った番号の行として、今までの道が開くか
    fn opens(&self, line: &str) -> bool {
        crate::textbook::contracted::reads(line, &self.lines, self.params)
    }

    /// テンソルを決めた行のうち、定義の一覧から外す行
    fn drops(&self, line: &str) -> bool {
        self.owners.get(&marked(line)).is_some_and(|n| matches!(self.ways.get(n), Some(Way::Own | Way::Plain))) || self.spans.iter().any(|s| s.0 == line) || declared(line).is_some_and(|d| d.1.len() > 2)
    }

    /// これから読む行が（ほかの行を通して）使う行
    fn reached(&self, rows: &[String]) -> BTreeSet<String> {
        let mut out: BTreeSet<String> = BTreeSet::new();
        let mut wanted: Vec<String> = rows.iter().flat_map(|r| names(&marked(r))).collect();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        while let Some(n) = wanted.pop() {
            if !seen.insert(n.clone()) {
                continue;
            }
            for l in &self.lines {
                let Some(s) = Scan::new(&marked(l)) else { continue };
                if matches!(s.tok(0), Some(Tok::Var(v)) if *v == n || named_by(v) == n) && out.insert(l.clone()) {
                    wanted.extend(s.names().iter().flat_map(|v| [v.clone(), named_by(v).to_string()]));
                }
            }
        }
        out
    }

    /// 行が（ほかの行を通して）使う定義とスライダー
    fn uses(&self, line: &str) -> Vec<String> {
        let own = self.owners.get(&marked(line));
        let mut out: Vec<String> = Vec::new();
        for l in self.reached(&[line.to_string()]).iter().map(String::as_str).chain([line]) {
            for n in names(&marked(l)) {
                let known = self.sheet.known(&n) || self.lines.iter().any(|l| l.starts_with(&format!("{}_", crate::views::written(&n))) || l.starts_with(&format!("{}=", crate::views::written(&n))));
                if known && Some(&n) != own && !out.contains(&n) {
                    out.push(n);
                }
            }
        }
        out
    }

    /// 番号と値の組の集合だけの行と、その元 `((1,2,2),4)∈T` の行
    fn set_row(&self, m: &str, row: bool) -> Option<Fate> {
        if !row {
            return None;
        }
        if m.starts_with("⦃((") {
            let r = sets::rule(&Head { name: String::new(), places: None, body: m.into(), tail: Vec::new() }, &self.sheet)?;
            let t = self.sheet.unnamed(&r).ok()?;
            let mut s = self.tensor(&t, format!("番号と値の組 {} 個の集合。", t.count()), "").ok()?;
            s.notes.insert(0, "番号ごとに値が 1 つに決まり、抜けが無いので、名前を付ければテンソルとしても使えます".into());
            return Some(Fate::Show(Box::new(s)));
        }
        let (pair, name, inside) = [('∈', true), ('∉', false)].into_iter().find_map(|(c, yes)| m.split_once(c).map(|(a, b)| (a, b.trim(), yes)))?;
        if !self.lines.iter().any(|l| sets::head(&quoted(&marked(l))).is_some_and(|h| h.name == name)) {
            return None;
        }
        let (at, value) = sets::pair(pair)?;
        let t = self.sheet.named(name)?.ok()?;
        let at: Vec<usize> = at.iter().map(|x| x.parse().ok()).collect::<Option<_>>()?;
        let fits = at.len() == t.axes() && at.iter().zip(t.shape()).all(|(i, n)| (1..=*n).contains(i));
        let (found, why) = if fits {
            let (x, y) = (self.valued(&value, &[], &BTreeMap::new()).ok()??, t.at(&at).ok()?);
            let same = self.pair(&x, &Tensor::scalar(y.clone()), &[]).0?;
            (same, format!("番号 {} の値は {}", place(&at), number(&y)))
        } else {
            (false, format!("番号 {} の組はありません", place(&at)))
        };
        let kind = if found == inside { "成り立つ（真）" } else { "成り立たない（偽）" };
        Some(Fate::Show(Box::new(Shown { kind: format!("{kind}。{why}"), ..Default::default() })))
    }

    /// 行に、ここで読む書き方があるか
    fn mentions(&self, m: &str) -> bool {
        if special(m) && self.lines.iter().any(|l| marked(l) == m) && !m.contains('⊗') || m.contains("einsum") && !self.sheet.known("einsum") {
            return true;
        }
        let Some(s) = Scan::new(m) else { return false };
        let sums = bound(&s);
        let known = |v: &str| self.params.contains_key(v) || self.sheet.known(v);
        let free = |list: &[String]| list.iter().any(|t| t.contains(text::ALL) || single(t).is_some_and(|v| is_index(&v) && !sums.contains(&v) && !known(&v)));
        (0..s.len_tokens()).any(|k| {
            let Some(Tok::Var(v)) = s.tok(k).filter(|_| !transposing(&s, k)) else { return false };
            let digits = named_by(v) != v && !self.ways.contains_key(v);
            match self.ways.get(if digits { named_by(v) } else { v }) {
                Some(Way::Filled) => true,
                Some(Way::Family) if digits => false,
                Some(Way::Beside) => digits || s.tok(k + 1) == Some(&Tok::Sub) || s.tok(k + 1) == Some(&Tok::LParen),
                // 範囲の書いてある Σ も、ここなら式のまま足せる（足せなければ、今までの道）
                Some(Way::Family) => text::subscript(&s, k).is_none_or(|(l, _)| free(&l) || l.iter().any(|t| sums.iter().any(|v| index_rows::has_letter(t, v)))),
                Some(Way::Own) => true,
                // M_{ij}=3ij（M の大きさは、もう決まっている）
                Some(Way::Plain | Way::Table) => m.contains('=') && text::subscript(&s, k).is_some_and(|(l, _)| free(&l)),
                None => false,
            }
        })
    }

    /// 今までの道でも読める行か: 使うテンソルは今までの族だけで、番号は全部、数か、範囲の書いてある Σ の文字
    /// （`letters` は、行の左辺が動かす番号）
    fn theirs(&self, m: &str, letters: &[String]) -> bool {
        let Some(s) = Scan::new(m) else { return false };
        let ours = (0..s.len_tokens()).any(|k| {
            let Some(Tok::Var(v)) = s.tok(k) else { return false };
            match self.ways.get(v) {
                // ほかの機能の命令 {parts}(T) に入れた族は、その機能が読む
                Some(Way::Family | Way::Filled) => {
                    let call = s.around(k).last().filter(|&&a| a > 0).map(|&a| s.tok(a - 1));
                    let foreign = matches!(call, Some(Some(Tok::Var(w))) if w.chars().count() > 1 && !calc::WORDS.contains(&w.as_str()) && !self.ways.contains_key(w));
                    !matches!(s.tok(k + 1), Some(Tok::Sub)) && !foreign
                }
                Some(Way::Plain | Way::Table) => false,
                Some(_) => true,
                None => matches!(self.ways.get(named_by(v)), Some(Way::Own | Way::Beside)),
            }
        });
        !ours && !special(m) && self.free(m).iter().all(|v| letters.contains(v)) && !(m.contains("@sumset((") && m.contains("⊤)"))
    }

    /// 行列・ベクトルの番号だけの行 `A_(ij)`・`@sumset(j; ⊤) A_(ij)B_(jk)`（等号の無い行だけ。等式は今までの道が読む）
    fn lettered(&self, m: &str) -> bool {
        let Some(s) = Scan::new(m) else { return false };
        // 左辺の名前を決めるのがこの行だけなら、確かめる等式でなく定義（今までの道が、行列・ベクトルの定義として読む）
        let given = |l: &str| head(&quoted(&marked(l))).map(|h| h.name);
        if let Some(h) = head(m).filter(|h| h.places.as_ref().is_some_and(|p| p.iter().all(|p| matches!(p, Place::Letter(_))))) {
            let symbol = h.name == "delta" || h.name.ends_with("epsilon") && h.places.as_ref().is_some_and(|p| p.len() > 2);
            if !symbol && !self.lines.iter().any(|l| quoted(&marked(l)) != m && given(l).as_ref() == Some(&h.name)) || h.body.contains("@slope(") {
                return false;
            }
        }
        // (u⊗v⊗w)_{121}・⟨A,B⟩（行列どうし）
        let axes = |n: &str| self.sheet.axes(n);
        let of_product = |k: usize| text::entry_of_expression(&s, k, &axes).is_some_and(|(base, ..)| base.contains('⊗'));
        let paired = |k: usize| matches!(s.tok(k), Some(Tok::Op(o)) if o == "dot") && s.tok(k + 1) == Some(&Tok::LParen) && s.close(k + 1).is_some_and(|e| s.arguments(k + 1, e).iter().all(|a| single(a).is_some_and(|n| axes(&n) == Some(2))));
        if (0..s.len_tokens()).any(|k| of_product(k) || paired(k)) {
            return true;
        }
        // max_{i,j}A_{ij}
        let largest = (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Op(o)) if is_extreme(o)) && (k + 1..s.len_tokens()).any(|j| matches!(s.tok(j), Some(Tok::Var(v)) if axes(v).is_some_and(|n| n > 0)) && text::subscript(&s, j).is_some_and(|(l, _)| l.iter().filter_map(|t| single(t)).any(|v| bound(&s).contains(&v)))));
        if largest {
            return true;
        }
        // {k ∣ u_k=1} の k は、集合の中だけの文字
        if self.free(m).is_empty() || m.contains('∣') {
            return false;
        }
        if claims::looks(m) {
            return true;
        }
        if !s.outside(|t| matches!(t, Tok::Rel(_) | Tok::Sym('≠'))) {
            return !s.outside(|t| matches!(t, Tok::Comma) || matches!(t, Tok::Sym(c) if *c != '⊗'));
        }
        // 番号の付いた等式のうち、今までの道が番号の範囲を知らずに読む形: 式の成分 (AB)_{ik}・δ・ε・左辺が Σ
        let entry = (0..s.len_tokens()).any(|k| text::entry_of_expression(&s, k, &axes).is_some());
        let known = (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if axes(v).is_some_and(|n| n > 0)));
        let symbol = m.contains("@cdiff(") || m.contains("epsilon}_(");
        s.outside(|t| *t == Tok::Rel(Rel::Eq)) && (entry || symbol && (known || m.contains("epsilon}_(")) || m.starts_with("@sum") && known)
    }

    /// 文の中の、動かす Σ の無い番号の文字（出てくる順）
    fn free(&self, m: &str) -> Vec<String> {
        let m = symbols(m, true, true).unwrap_or_else(|| m.into());
        let Some(s) = Scan::new(&m) else { return Vec::new() };
        let sums = bound(&s);
        let mut out: Vec<String> = Vec::new();
        for k in 0..s.len_tokens() {
            let mut add = |v: String| {
                if is_index(&v) && !sums.contains(&v) && !self.params.contains_key(&v) && !self.sheet.known(&v) && !out.contains(&v) {
                    out.push(v);
                }
            };
            if let Some((_, list, _)) = text::entry_of_expression(&s, k, &|n| self.sheet.axes(n)) {
                list.iter().filter_map(|t| single(t)).for_each(&mut add);
                continue;
            }
            let Some(Tok::Var(v)) = s.tok(k) else { continue };
            if !matches!(v.as_str(), text::DELTA | text::SIGN) && self.sheet.axes(v).is_none_or(|n| n == 0) {
                continue;
            }
            // T_{(ij)k} のかっこの中も
            let Some(end) = (s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen)).then(|| s.close(k + 2)).flatten() else { continue };
            (k + 3..end).filter_map(|j| entries::letter(s.tok(j))).for_each(&mut add);
        }
        out
    }

    /// 行の中の $T(u,v,w)$ に入れた、決めていない名前を、成分が文字のベクトルにする
    fn unknown_vectors(&self, m: &str) {
        self.sheet.generic.borrow_mut().clear();
        self.sheet.scalars.borrow_mut().clear();
        let Some(s) = Scan::new(m) else { return };
        for k in 0..s.len_tokens() {
            let (Some(Tok::Var(t)), Some(Tok::LParen)) = (s.tok(k), s.tok(k + 1)) else { continue };
            if !self.sheet.tensor(t) {
                continue;
            }
            let (Some(Ok(t)), Some(end)) = (self.sheet.named(t), s.close(k + 1)) else { continue };
            let args = s.arguments(k + 1, end);
            if args.len() != t.axes() {
                continue;
            }
            for (a, n) in args.iter().zip(t.shape()) {
                // 2p・ap+bq の p, q も（掛けている a, b は数の文字）
                let mut inside = Vec::new();
                if let Ok(e) = compile(&self.sheet, a, &[]) {
                    self.vectors(&e, &mut inside);
                }
                let scalar = |v: &String| v.chars().count() == 1 && is_vector(v) && !matches!(v.as_str(), "x" | "y" | "z" | "t") && !inside.contains(v) && !self.sheet.known(v);
                self.sheet.scalars.borrow_mut().extend(names(a).into_iter().filter(scalar));
                for v in inside.into_iter().filter(|v| is_vector(v) && !self.sheet.known(v) && !self.sheet.known(named_by(v))) {
                    self.sheet.generic.borrow_mut().entry(v).or_insert(*n);
                }
            }
        }
    }

    /// 式がベクトルになるときの、ベクトルの名前（和は両方、積は後ろ。前が決まったベクトルなら前）
    fn vectors(&self, e: &Expr, out: &mut Vec<String>) {
        use crate::parser::BinOp;
        match e {
            Expr::Var(v) => out.push(v.clone()),
            Expr::Neg(a) | Expr::Bin(BinOp::Div, a, _) => self.vectors(a, out),
            Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => {
                self.vectors(a, out);
                self.vectors(b, out);
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let given = |e: &Expr| matches!(e, Expr::Tuple(_)) || matches!(e, Expr::Var(v) if self.sheet.axes(v) == Some(1));
                if !given(a) {
                    self.vectors(if matches!(**b, Expr::Num(_)) { a } else { b }, out);
                }
            }
            _ => {}
        }
    }

    fn fate(&self, line: &str, row: bool) -> Result<Fate, String> {
        self.unknown_vectors(&quoted(&marked(line)));
        let out = self.decided(line, row);
        self.sheet.generic.borrow_mut().clear();
        self.sheet.scalars.borrow_mut().clear();
        out
    }

    fn decided(&self, line: &str, row: bool) -> Result<Fate, String> {
        if let Some((_, letters)) = self.spans.iter().find(|s| s.0 == line) {
            if !row {
                return Ok(Fate::Drop);
            }
            let list: Vec<String> = letters.iter().filter_map(|v| self.sheet.ranges.get(&own(v)).map(|n| format!("{v} は 1 から {n}"))).collect();
            return Ok(Fate::Show(Box::new(Shown { kind: format!("番号の範囲（{}）", list.join("、")), notes: vec!["範囲の書いていない、番号の付いた式の行で使います".into()], ..Default::default() })));
        }
        let m = quoted(&marked(line));
        if let Some(name) = self.owners.get(&m) {
            return self.definition(name, line, row);
        }
        if let Some(f) = self.set_row(&m, row) {
            return Ok(f);
        }
        if let Some((name, _)) = declared(line) {
            return Ok(if row { self.shaped(&name).map_or(Fate::Keep, |s| Fate::Show(Box::new(s))) } else if declared(line).is_some_and(|d| d.1.len() > 2) { Fate::Drop } else { Fate::Keep });
        }
        if self.defines(&m) || row && self.lone_family(&m) {
            return Ok(Fate::Keep);
        }
        // 名前を決めた、ただ 1 つの行は主張でない（その行から決まる値どうしを比べると、いつも真になる）
        let defines = |h: &Head| {
            let own = |l: &String| head(&quoted(&marked(l))).is_some_and(|g| g.name == h.name);
            h.places.iter().flatten().any(|p| matches!(p, Place::Letter(_))) && self.sheet.known(&h.name) && self.sheet.rule(&h.name).is_none() && self.lines.iter().filter(|l| own(l)).count() == 1
        };
        if row && head(&m).is_some_and(|h| defines(&h)) {
            return Ok(Fate::Keep);
        }
        if self.mentions(&m) {
            return self.answered(&m, row).or_else(|e| if !row && self.theirs(&m, &self.free(&m)) { Ok(Fate::Keep) } else { Err(e) });
        }
        if !row || !self.lettered(&m) {
            return Ok(Fate::Keep);
        }
        // 等号の無い Σ_kP_kQ_{kj}・Σ_j max_iM_{ij} は、項を開いて見られる今までの道へ
        if !Scan::new(&m).is_some_and(|s| s.outside(|t| matches!(t, Tok::Rel(_) | Tok::Sym('≠')))) && self.opens(line) {
            return Ok(Fate::Keep);
        }
        // テンソルの無い行（行列・ベクトルだけ）は、ここで答えられなければ今までの道へ
        Ok(match self.answered(&m, row) {
            Err(_) if !m.contains("norm(") => Fate::Keep,
            Ok(Fate::Show(s)) if s.kind.starts_with("真か偽か") => Fate::Keep,
            done => done?,
        })
    }

    /// 範囲を付けた番号の族 `T_(ij)=i+j,1<=i<=2,1<=j<=2` で、その名前を決めるただ 1 つの行か（自分自身と比べて「真」と言わない）
    fn lone_family(&self, m: &str) -> bool {
        let Some(h) = head(m).filter(|h| !h.tail.is_empty() && !self.ways.contains_key(&h.name)) else { return false };
        let ranged = letters_of(&h).is_some_and(|l| spans(&h.tail, &l, &self.sheet).is_some());
        let lines = self.lines.iter().filter(|l| head(&quoted(&marked(l))).is_some_and(|o| o.name == h.name)).count();
        ranged && lines < 2 && self.theirs(&h.body, &letters_of(&h).unwrap_or_default())
    }

    /// 今までの道で読める式で、まだ決めていない名前を決める行か（`Q_(ij)=…`・`M_(ij)(a)=…`・`f(x)=…`）
    fn defines(&self, m: &str) -> bool {
        // 後ろの 1≤i≤2, 1≤j≤3 は、番号の範囲
        let cut = head(m).filter(|h| !h.tail.is_empty()).and_then(|h| {
            let letters = letters_of(&h)?;
            ranges(&h.tail, &letters, &self.sheet).map(|_| format!("{}_({})={}", crate::views::written(&h.name), letters.join(","), h.body))
        });
        let m = cut.as_deref().unwrap_or(m);
        let Some(s) = Scan::new(m) else { return false };
        let Some(Tok::Var(v)) = s.tok(0) else { return false };
        let equals = (0..s.len_tokens()).filter(|&k| s.around(k).is_empty() && matches!(s.tok(k), Some(Tok::Rel(_)))).collect::<Vec<_>>();
        let [at] = equals.as_slice() else { return false };
        let end = match s.tok(1) {
            Some(Tok::Sub) => s.close(2),
            Some(Tok::LParen) => s.close(1),
            _ => return false,
        };
        let end = end.map(|e| if s.tok(e + 1) == Some(&Tok::LParen) { s.close(e + 1).unwrap_or(e) } else { e });
        let new = !self.sheet.known(v) && !self.ways.contains_key(v) && !self.sheet.shapes.contains_key(v) && !matches!(v.as_str(), "varepsilon" | "epsilon");
        new && s.tok(*at) == Some(&Tok::Rel(Rel::Eq)) && end.is_some_and(|e| e + 1 == *at) && self.theirs(m, &self.free(m))
    }

    /// テンソル・番号の付いた行列のある行の答え
    fn answered(&self, m: &str, row: bool) -> Result<Fate, String> {
        // 番号を ∀・∃ で動かした主張と、成分ごとの不等式
        if row && claims::looks(m) {
            match self.claimed(m) {
                Ok(Some(s)) => return Ok(Fate::Show(Box::new(s))),
                Ok(None) => {}
                Err(_) if self.theirs(m, &[]) => return Ok(Fate::Keep),
                Err(e) => return Err(e),
            }
        }
        let s = Scan::new(m).ok_or("この行の字を読めません")?;
        // ほかの行の関数の中の成分・座標の入った式は、値に置き換える
        let sides: Vec<usize> = (0..s.len_tokens()).filter(|&k| s.around(k).is_empty() && matches!(s.tok(k), Some(Tok::Rel(_) | Tok::Sym('≠' | '∈' | '⇔' | '⇒' | '∧' | '∨' | '≈')))).collect();
        let equal = |k: &usize| matches!(s.tok(*k), Some(Tok::Rel(Rel::Eq) | Tok::Sym('≠')));
        let of_tensor = |n: &str| crate::expand::split_subscript(n).is_some_and(|(n, d)| self.sheet.axes(n) == Some(d.len()) && d.len() > 1 && self.sheet.rule(n).is_some());
        let head = head(m).filter(|h| h.places.is_none() && !of_tensor(&h.name) && !self.sheet.known(&h.name) && crate::expand::definable(&h.name));
        if head.is_none() && !sides.is_empty() && sides.iter().all(equal) {
            let mut parts = Vec::new();
            let mut from = 0;
            for k in sides.iter().copied().chain([s.len_tokens()]) {
                parts.push(s.chars(if from == 0 { 0 } else { s.start(from) }, if k < s.len_tokens() { s.start(k) } else { s.len() }));
                from = k + 1;
            }
            let signs: Vec<bool> = sides.iter().map(|&k| matches!(s.tok(k), Some(Tok::Rel(Rel::Eq)))).collect();
            if let Some(shown) = self.equality(&parts, &signs)? {
                return Ok(Fate::Show(Box::new(shown)));
            }
        } else if sides.is_empty() && !s.outside(|t| *t == Tok::Comma) {
            match self.bare(m) {
                Ok(Some(f)) => return Ok(f),
                Ok(None) => {}
                Err(_) if self.theirs(m, &[]) => return Ok(Fate::Keep),
                Err(e) => return Err(e),
            }
        }
        if self.theirs(m, &[]) {
            return Ok(Fate::Keep);
        }
        self.replaced(m)
    }

    /// 決めた行そのもの
    fn definition(&self, name: &str, line: &str, row: bool) -> Result<Fate, String> {
        let Some(way) = self.ways.get(name) else { return Ok(Fate::Keep) };
        let named = || self.sheet.named(name).unwrap_or_else(|| value::say("テンソルになりません"));
        match way {
            Way::Family | Way::Beside | Way::Table => return Ok(Fate::Keep),
            Way::Filled => {
                // 範囲を足して、今までの族の行に。範囲が決まらなければ、今までのまま
                let Ok(t) = named() else { return if row && self.sure(name) { named().map(|_| Fate::Keep).map_err(|e| e.text()) } else { Ok(Fate::Keep) } };
                let letters: Vec<String> = self.sheet.rule(name).and_then(|r| r[0].places.clone()).unwrap_or_default().iter().filter_map(|p| if let Place::Letter(v) = p { plain(v).map(String::from) } else { None }).collect();
                let h = head(&marked(line)).ok_or("左辺を読めません")?;
                let conditions: Vec<String> = letters.iter().zip(t.shape()).map(|(v, n)| format!("1<={v}<={n}")).collect();
                return Ok(Fate::Text(format!("{}_({})={},{}", crate::views::written(name), letters.join(","), h.body, conditions.join(",")), Vec::new()));
            }
            Way::Own | Way::Plain => {}
        }
        if !row {
            // 使う行は、もう値に置き換えてある。軸 2 本までの値は、今までの名前としても使える
            let Ok(t) = named() else { return Ok(Fate::Drop) };
            return Ok(if t.axes() > 2 { Fate::Drop } else { literal(&t).map_or(Fate::Drop, |v| Fate::Text(format!("{}={v}", crate::views::written(name)), Vec::new())) });
        }
        let t = named().map_err(|e| e.text())?;
        if t.axes() <= 2 {
            let v = literal(&t).map_err(|e| e.text())?;
            return Ok(Fate::Text(format!("{}={v}", crate::views::written(name)), Vec::new()));
        }
        let shown = crate::expand::screen_name(name);
        // 断面を決める行は、どの断面かも言う
        let part = head(&quoted(&marked(line))).and_then(|h| h.places).filter(|p| p.iter().any(|p| matches!(p, Place::At(_))));
        let part = part.map_or(String::new(), |p| format!("断面 ({}) を決める行。", p.iter().map(|p| if let Place::At(n) = p { n.to_string() } else { ":".into() }).collect::<Vec<_>>().join(", ")));
        let mut s = self.tensor(&t, format!("{shown} の定義。{part}"), &shown)?;
        s.name = Some(name.into());
        if let Some(note) = sets::note(line) {
            s.notes.insert(0, note);
        }
        Ok(Fate::Show(Box::new(s)))
    }

    /// 右辺（等号の無い行なら全体）が 1 つの和なら、足す前の項
    fn terms(&self, line: &str) -> Option<Terms> {
        if !["@sum(", "@sumset(", "einsum"].iter().any(|w| line.contains(w)) {
            return None;
        }
        let m = quoted(&marked(line));
        let mut name = self.owners.get(&m).cloned();
        let (e, letters, shape) = if let Some(name) = &name {
            let rules = self.sheet.rule(name)?;
            let [r] = rules.as_slice() else { return None };
            let letters = r.places.iter().flatten().map(|p| if let Place::Letter(v) = p { Some(v.clone()) } else { None }).collect::<Option<Vec<_>>>()?;
            // 答えの軸の大きさは、決めた名前の形
            let shape = if letters.is_empty() { Vec::new() } else { self.sheet.named(name)?.ok()?.shape().to_vec() };
            (r.body.clone(), letters, shape)
        } else {
            // 今までの道が読む定義 C_{ik}=Σ_j…・C=Σ… は、右辺を
            let (m, free, given) = match head(&m) {
                Some(h) => {
                    let letters = if h.places.is_some() { letters_of(&h)? } else { Vec::new() };
                    let given = ranges(&h.tail, &letters, &self.sheet)?;
                    name = Some(h.name);
                    (h.body, letters, given)
                }
                None => {
                    let free = self.free(&m);
                    (m, free, BTreeMap::new())
                }
            };
            let s = Scan::new(&m)?;
            if s.outside(|t| matches!(t, Tok::Rel(_) | Tok::Comma | Tok::Sym('≠' | '∈' | '⇔' | '⇒' | '∧' | '∨' | '≈'))) {
                return None;
            }
            let e = compile(&self.sheet, &m, &free).ok()?;
            if self.open_letters(&e) {
                return None;
            }
            let sizes = self.extents(&[m.clone()], &free.iter().filter(|v| !given.contains_key(*v)).cloned().collect::<Vec<_>>()).ok()?;
            let shape = free.iter().map(|v| given.get(v).or_else(|| sizes.get(&own(v))).copied()).collect::<Option<Vec<_>>>()?;
            let letters: Vec<String> = free.iter().map(|v| own(v)).collect();
            (e, letters, shape)
        };
        if letters.len() != shape.len() {
            return None;
        }
        let (tensor, summed) = self.sheet.summands(&e, letters.clone(), shape).ok()??;
        // 項が数にならない和（Σ a_r⊗b_r など）は、内訳を並べられない
        if matches!(tensor.at(&vec![1; tensor.axes()]), Err(Halt::Say(_))) {
            return None;
        }
        let kept = tensor.axes() - summed.len();
        // einsum は、残る番号の名前を書かない行では i, j, k, …
        let letters: Vec<String> = if letters.len() == kept { letters } else { (0..kept).map(|k| format!("{}", k + 1)).collect() };
        let shown = |v: &String| crate::expand::screen_name(plain(v).unwrap_or(v));
        Some(Terms { letters: letters.iter().chain(&summed).map(shown).collect(), summed: summed.len(), tensor, name, uses: self.uses(line) })
    }

    /// 範囲が決まらないことを、誤りにしてよいか（右辺が、大きさの決まった名前を使っている）
    fn sure(&self, name: &str) -> bool {
        self.sheet.rule(name).is_some_and(|r| {
            let mut vars = Vec::new();
            r[0].body.rewrite(&|e| {
                if let Expr::Index { name, .. } = e {
                    return self.sheet.named(name).map(|_| Expr::Var("tnsized".into()));
                }
                None
            }).collect_vars(&mut vars);
            vars.iter().any(|v| v == "tnsized") && !self.lines.iter().any(|l| l.contains('@') && l.contains("indexed"))
        })
    }

    /// 形の行 `T∈ℝ^(2×3×3)`
    fn shaped(&self, name: &str) -> Option<Shown> {
        let shape = self.sheet.shapes.get(name)?;
        let text = shape_text(shape);
        let Some(t) = self.sheet.named(name).filter(|_| !self.sheet.shaped_only(name)) else {
            if shape.len() < 3 || self.sheet.known(name) {
                return None;
            }
            return Some(Shown { kind: format!("{} の形の宣言。{text}（軸 {} 本、成分 {} 個）", crate::expand::screen_name(name), shape.len(), value::count(shape)), notes: vec!["成分は、まだ決めていません".into()], ..Default::default() });
        };
        if self.sheet.rule(name).is_none() {
            return None;
        }
        let kind = match t {
            Ok(t) if t.shape() == shape.as_slice() => format!("成り立つ（真）。{} の形は {text}（軸 {} 本、成分 {} 個）", crate::expand::screen_name(name), t.axes(), t.count()),
            Ok(t) => format!("成り立たない（偽）。{} の形は {}", crate::expand::screen_name(name), shape_text(t.shape())),
            Err(e) => format!("真か偽か決められません。{}", e.text()),
        };
        Some(Shown { kind, ..Default::default() })
    }

    /// 座標などの、決めていない文字が残っているか
    fn open_letters(&self, e: &Expr) -> bool {
        let mut vars = Vec::new();
        // σ などの、番号の付いた名前は別
        e.rewrite(&|n| match n {
            Expr::Op { op, args } if op == "lpnorm" => Some(args[0].clone()),
            Expr::Index { index, .. } => Some((**index).clone()),
            _ => None,
        })
        .collect_vars(&mut vars);
        vars.iter().any(|v| plain(v).is_none() && !self.sheet.known(v) && v != text::ALL && !calc::WORDS.contains(&v.as_str()) && !text::unit(v).is_some() && !self.sheet.generic.borrow().contains_key(v) && matches!(v.as_str(), "x" | "y" | "z" | "t" | "w"))
    }

    /// 番号の文字の範囲（どれかの式で使っているテンソルの大きさから）
    fn extents(&self, parts: &[String], letters: &[String]) -> Result<BTreeMap<String, usize>, String> {
        let mut out = BTreeMap::new();
        if letters.is_empty() {
            return Ok(out);
        }
        let read = parts.iter().map(|p| compile(&self.sheet, p, letters)).collect::<Result<Vec<_>, _>>()?;
        for v in letters {
            for e in &read {
                match self.sheet.extent(e, &own(v)).map_err(|e| e.text())? {
                    Some(n) if out.get(&own(v)).is_some_and(|m| *m != n) => {
                        return Err(format!("番号 {} の動く範囲が、{APART}（1 から {} と、1 から {n}）", crate::expand::screen_name(v), out[&own(v)]));
                    }
                    Some(n) => {
                        out.insert(own(v), n);
                    }
                    None => {}
                }
            }
            if !out.contains_key(&own(v)) {
                let n = self.sheet.ranges.get(&own(v)).ok_or_else(|| format!("番号 {v} の範囲が決まりません。1 ≤ {v} ≤ 3 のように、別の行に書いてください"))?;
                out.insert(own(v), *n);
            }
        }
        Ok(out)
    }

    /// 式 1 つの値（番号の文字が残れば、それを軸に）
    fn valued(&self, m: &str, letters: &[String], ranges: &BTreeMap<String, usize>) -> Result<Option<Tensor>, String> {
        let e = compile(&self.sheet, m, letters)?;
        if self.open_letters(&e) {
            return Ok(None);
        }
        if letters.is_empty() {
            return self.sheet.value(&e, &Env::new()).map(Some).map_err(|e| e.text());
        }
        let places = Some(letters.iter().map(|v| Place::Letter(own(v))).collect());
        self.sheet.unnamed(&Rule { places, body: e, ranges: ranges.clone() }).map(Some).map_err(|e| e.text())
    }

    /// 等号の無い行
    fn bare(&self, m: &str) -> Result<Option<Fate>, String> {
        let letters = self.free(m);
        let ranges = self.extents(&[m.to_string()], &letters)?;
        let Some(t) = self.valued(m, &letters, &ranges)? else { return Ok(None) };
        // 決めていないベクトルを入れた T(u,v,w) は、成分の式
        if !self.sheet.generic.borrow().is_empty() {
            if t.axes() > 2 {
                return Ok(Some(Fate::Show(Box::new(self.tensor(&t, String::new(), "")?))));
            }
            let vectors = self.sheet.generic.borrow().keys().cloned().collect::<Vec<_>>().join(", ");
            let v = t.term().map_err(|e| e.text())?;
            return Ok(Some(Fate::Show(Box::new(Shown { kind: format!("多重線形の値 {}", number(&v)), notes: vec![format!("{vectors} の成分の式（{vectors} を決めると、数になります）")], value: Some(v), ..Default::default() }))));
        }
        // 同じ番号が 2 回出ても、Σ が無ければ足さない
        let read = compile(&self.sheet, m, &letters).ok();
        let twice = letters.iter().filter(|v| read.as_ref().is_some_and(|e| Sheet::repeats(e, &own(v)) > 1)).cloned().collect::<Vec<_>>();
        let unsummed = (!twice.is_empty()).then(|| format!("番号 {0} は 2 回出ますが、足していません（足すときは Σ を付けて書いてください）", twice.join(", ")));
        if t.axes() > 2 {
            let name = single(m).filter(|n| self.ways.contains_key(n));
            let mut s = self.tensor(&t, String::new(), "")?;
            s.name = None;
            s.label = name;
            s.notes.splice(0..0, unsummed.into_iter().chain(norm_note(m, &t)));
            return Ok(Some(Fate::Show(Box::new(s))));
        }
        // 4 成分からのベクトルは、点として描けない
        if t.axes() == 1 && t.shape()[0] > 3 {
            let v = t.term().map_err(|e| e.text())?;
            let Term::Tuple(cells) = &v else { return Ok(None) };
            let mut notes: Vec<String> = letters.iter().map(|a| format!("{} の順に並べた成分", crate::expand::screen_name(a))).collect();
            notes.extend(unsummed);
            return Ok(Some(Fate::Show(Box::new(Shown { kind: format!("{} 成分のベクトル ({})", cells.len(), cells.iter().map(number).collect::<Vec<_>>().join(", ")), notes, value: Some(v), ..Default::default() }))));
        }
        let v = literal(&t).map_err(|e| e.text())?;
        let mut notes = match letters.as_slice() {
            [a, b] => vec![format!("行は {}、列は {}", crate::expand::screen_name(a), crate::expand::screen_name(b))],
            [a] => vec![format!("{} の順に並べた成分", crate::expand::screen_name(a))],
            _ => Vec::new(),
        };
        notes.extend(unsummed);
        notes.extend(norm_note(m, &t));
        Ok(Some(Fate::Text(v, notes)))
    }

    /// 等式（`signs` は = か、≠ か）
    fn equality(&self, parts: &[String], signs: &[bool]) -> Result<Option<Shown>, String> {
        let mut letters: Vec<String> = Vec::new();
        let each: Vec<Vec<String>> = parts.iter().map(|p| self.free(p)).collect();
        each.iter().flatten().for_each(|v| {
            if !letters.contains(v) {
                letters.push(v.clone());
            }
        });
        // 右辺の i+j+k の番号も。番号の無い側 `T_{ijk}=0` は、全部の番号で同じ数
        let each: Vec<Vec<String>> = parts.iter().map(|p| letters.iter().filter(|v| index_rows::has_letter(p, v)).cloned().collect()).collect();
        if let Some((own, v)) = each.iter().filter(|e| !e.is_empty()).find_map(|e| letters.iter().find(|v| !e.contains(v)).map(|v| (e, v))) {
            return Err(format!("番号 {v} が、等式の片側（番号 {} の側）にありません。両側に残る番号をそろえてください", own.join(", ")));
        }
        let ranges = match self.extents(parts, &letters) {
            Ok(r) => r,
            // 番号の範囲が左右で違えば、同じテンソルではない
            Err(e) if e.contains(APART) => {
                let kind = if signs == [false] { "成り立つ（真）" } else { "成り立たない（偽）" };
                return Ok(Some(Shown { kind: format!("{kind}。{e}"), ..Default::default() }));
            }
            Err(e) => return Err(e),
        };
        let whole = parts.iter().any(|p| p.contains("⊤)") || self.whole_tensor(p));
        let mut values = Vec::new();
        let mut shape: Option<Vec<usize>> = None;
        for (p, own) in parts.iter().zip(&each) {
            if own.is_empty() && !letters.is_empty() {
                values.push(None);
                continue;
            }
            let Some(t) = self.valued(p, &letters, &ranges)? else { return Ok(None) };
            // T=0 の 0 は、同じ形の 0
            if t.axes() == 0 && letters.is_empty() && t.at(&[]).is_ok_and(|x| x.is_zero()) {
                values.push(None);
                continue;
            }
            match &shape {
                Some(s) if s != t.shape() && (t.axes() == 0 || s.is_empty()) => {
                    return Err(format!("等式の片側は {}、もう片側は {} です", described(s), described(t.shape())));
                }
                Some(s) if s != t.shape() => {
                    let kind = if signs == [false] { "成り立つ（真）" } else { "成り立たない（偽）" };
                    return Ok(Some(Shown { kind: format!("{kind}。形が違います（{} と {}）", described(s), described(t.shape())), ..Default::default() }));
                }
                _ => shape = Some(t.shape().to_vec()),
            }
            values.push(Some(t));
        }
        let shape = shape.unwrap_or_default();
        // 数だけの等式は、値を入れて今までの道で
        if shape.is_empty() && !whole {
            return Ok(None);
        }
        let values: Vec<Tensor> = parts
            .iter()
            .zip(values)
            .map(|(p, t)| match t {
                Some(t) => Ok(t),
                None => {
                    let c = self.valued(p, &[], &BTreeMap::new())?.ok_or("この等式は読めません")?;
                    let c = c.at(&[]).map_err(|e| e.text())?;
                    Ok(Tensor::new(shape.clone(), move |_| Ok(c.clone())))
                }
            })
            .collect::<Result<_, String>>()?;
        Ok(Some(self.compared(&values, signs, &letters)))
    }

    /// 番号の付いていないテンソルの名前がある（`T(u,v,w)`・`‖T‖_F`）
    fn whole_tensor(&self, p: &str) -> bool {
        let Some(s) = Scan::new(p) else { return false };
        (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if self.ways.get(v).is_some_and(|w| !matches!(w, Way::Plain | Way::Table))) && s.tok(k + 1) != Some(&Tok::Sub)) || special(p)
    }

    fn compared(&self, values: &[Tensor], signs: &[bool], letters: &[String]) -> Shown {
        let mut kinds = Vec::new();
        for (k, equal) in signs.iter().enumerate() {
            kinds.push((self.pair(&values[k], &values[k + 1], letters), *equal));
        }
        // どれかが成り立たなければ偽
        let wrong = kinds.iter().find(|((v, _), equal)| *v == Some(!equal));
        let unknown = kinds.iter().find(|((v, _), _)| v.is_none());
        let kind = match (wrong, unknown) {
            (Some(((_, why), _)), _) => format!("成り立たない（偽）。{why}"),
            (None, Some(((_, why), _))) => why.clone(),
            (None, None) => format!("成り立つ（真）。{}", kinds[0].0 .1),
        };
        Shown { kind, ..Default::default() }
    }

    /// 数の字に、スライダーの今の値を添える
    fn valued_now(&self, t: &Term) -> String {
        let now = vanish::at_sliders(t, self.params).filter(|n| n != t);
        now.map_or_else(|| number(t), |n| format!("{}（今は {}）", number(t), number(&n)))
    }

    /// 2 つのテンソルが同じか（分からなければ None）と、その理由
    fn pair(&self, a: &Tensor, b: &Tensor, letters: &[String]) -> (Option<bool>, String) {
        let job = crate::timing::job();
        let mut open: Option<String> = None;
        let mut now = false;
        for (k, at) in places(a.shape()).enumerate() {
            if k % 64 == 63 && job.out_of_time() {
                crate::timing::note_unfinished(&format!("成分 {} 個まで", crate::timing::count_text(k as f64)));
                return (None, format!("真か偽か、まだ決められません（{k} 個の成分を比べた所では、違いがありません）"));
            }
            let spot = match (letters, at.as_slice()) {
                (_, []) => String::new(),
                ([_, _, ..], _) if letters.len() == at.len() => format!("({}) = {} の成分は、", letters.iter().map(|v| crate::expand::screen_name(v)).collect::<Vec<_>>().join(", "), place(&at)),
                ([v], [i]) => format!("{v} = {i} の成分は、"),
                _ => format!("番号 {} の成分は、", place(&at)),
            };
            let (x, y) = match (a.at(&at), b.at(&at)) {
                (Ok(x), Ok(y)) => (x, y),
                (Err(e), _) | (_, Err(e)) => {
                    open.get_or_insert(format!("真か偽か決められません。{}", e.text()));
                    continue;
                }
            };
            let d = term::sub(x.clone(), y.clone());
            match vanish::decide(&d, &Default::default(), &[], self.params) {
                Zero::Always(by) => now |= by,
                Zero::Never(p, v) => {
                    let when = if p.is_empty() { String::new() } else { format!("（{} のとき、差は {}）", lowered(&vanish::point_text(&p)), crate::critical::num_text(v)) };
                    return (Some(false), format!("{spot}左が {}、右が {}{when}", self.valued_now(&x), self.valued_now(&y)));
                }
                Zero::Unknown => {
                    open.get_or_insert(format!("真か偽か、この方法では決められません（{spot}差が 0 かどうかを示せません）"));
                }
            }
        }
        match open {
            Some(why) => (None, why),
            None => {
                let by = if now { "スライダーの今の値で、" } else { "" };
                (Some(true), if a.axes() == 0 { format!("{by}どちらも {}", a.at(&[]).map_or(String::new(), |t| number(&t))) } else { format!("{by}{} 個の成分がすべて同じ", a.count()) })
            }
        }
    }

    /// テンソルの答え
    fn tensor(&self, t: &Tensor, head: String, name: &str) -> Result<Shown, String> {
        // 並べる成分の中に計算できないものがあれば、その理由（未定は、未定と書く）
        if t.count() <= crate::exact::num::Int::from(TABLE) {
            for at in places(t.shape()) {
                if let Err(e @ (Halt::Say(_) | Halt::Late)) = t.at(&at) {
                    return Err(e.text());
                }
            }
        }
        let kind = format!("{head}{} のテンソル（軸 {} 本、成分 {} 個）", shape_text(t.shape()), t.axes(), t.count());
        Ok(Shown { kind, notes: slices(t, name), tensor: Some(t.clone()), ..Default::default() })
    }

    /// 文の中の成分・値だけを、数に置き換える
    fn replaced(&self, m: &str) -> Result<Fate, String> {
        let s = Scan::new(m).ok_or("この行の字を読めません")?;
        let sums = bound(&s);
        let mut out = String::new();
        let mut at = 0;
        let mut k = 0;
        while k < s.len_tokens() {
            let owned = |v: &str| self.ways.get(v).is_some_and(|w| !matches!(w, Way::Plain | Way::Table));
            let end = match s.tok(k).filter(|_| !transposing(&s, k)) {
                Some(Tok::Op(o)) if matches!(o.as_str(), "lpnorm" | "dot") && s.tok(k + 1) == Some(&Tok::LParen) => {
                    s.close(k + 1).filter(|e| (k..*e).any(|j| matches!(s.tok(j), Some(Tok::Var(v)) if owned(v))))
                }
                Some(Tok::Op(o)) if (matches!(o.as_str(), "sum" | "sumset") || is_extreme(o)) && s.tok(k + 1) == Some(&Tok::LParen) => {
                    // Σ は、次の + − = まで
                    let after = s.close(k + 1).unwrap_or(k + 1);
                    let depth = s.around(k).len();
                    let stop = (after + 1..s.len_tokens()).find(|&j| s.around(j).len() < depth || s.around(j).len() == depth && matches!(s.tok(j), Some(Tok::Plus | Tok::Minus | Tok::Rel(_) | Tok::Comma | Tok::Semi | Tok::RParen | Tok::RBracket)) && j > after + 1).unwrap_or(s.len_tokens());
                    let body = s.chars(s.start(k), s.end(stop - 1));
                    (self.mentions(&body) && !compile(&self.sheet, &body, &[]).is_ok_and(|e| self.open_letters(&e))).then_some(stop - 1)
                }
                Some(Tok::Var(v)) if owned(v) => match s.tok(k + 1) {
                    Some(Tok::Sub) => s.close(k + 2),
                    Some(Tok::LParen) => s.close(k + 1),
                    _ => Some(k),
                },
                Some(Tok::Var(v)) if owned(named_by(v)) => Some(k),
                Some(Tok::Var(v)) if calc::WORDS.contains(&v.as_str()) && !self.sheet.known(v) && s.tok(k + 1) == Some(&Tok::LParen) => s.close(k + 1),
                _ => None,
            };
            if let Some(end) = end {
                let span = s.chars(s.start(k), s.end(end));
                let moving = Scan::new(&span).is_some_and(|x| (0..x.len_tokens()).any(|j| entries::letter(x.tok(j)).is_some_and(|v| sums.contains(&v)))) && !span.starts_with('@');
                if moving {
                    return Err("Σ の中のテンソルと座標の式が混じった、この書き方はまだ読めません。Σ の値を別の行で決めてください".into());
                }
                if !self.free(&span).is_empty() {
                    return Err(format!("番号の文字 {} が残っているので、数になりません。数の番号を入れるか、両側に同じ番号を付けた等式にしてください", self.free(&span).join(", ")));
                }
                let t = self.valued(&span, &[], &BTreeMap::new())?.ok_or("この書き方はまだ読めません")?;
                if t.axes() > 2 {
                    return Err(format!("{span} は {} のテンソルなので、この式には使えません", shape_text(t.shape())));
                }
                out += &s.chars(at, s.start(k));
                out += &literal(&t).map_err(|e| e.text())?;
                at = s.end(end);
                k = end;
            }
            k += 1;
        }
        if at == 0 {
            return Ok(Fate::Keep);
        }
        Ok(Fate::Text(out + &s.chars(at, s.len()), Vec::new()))
    }
}

/// 数・組・行列の文（計算エンジンの形）
fn literal(t: &Tensor) -> Got<String> {
    let v = t.term()?;
    let text = to_engine(&v);
    if text.contains('?') {
        return value::say("この値は、式に書けません");
    }
    Ok(match &v {
        Term::Num(_) | Term::Matrix(..) => text,
        Term::Tuple(v) if v.len() > 1 => text,
        _ => format!("({text})"),
    })
}

/// ‖T‖ の読み方の注
fn norm_note(m: &str, t: &Tensor) -> Option<String> {
    (m.contains("@norm(") && t.axes() == 0).then(|| "軸が 3 本からのテンソルの ‖T‖ は、成分の 2 乗の和の平方根 ‖T‖_F と読みました".into())
}

/// 数の字（文の中に書く形）
pub(crate) fn number(t: &Term) -> String {
    let text = crate::exact::plain::text(t).unwrap_or_else(|| {
        let latex = crate::exact::latex::to_latex(t, &crate::exact::latex::Style { decimal: false, input: false });
        crate::views::forms::words(&latex)
    });
    lowered(&text)
}

/// 成分の文字 `p_{1}`・`p_1` を p₁ に
fn lowered(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(k) = rest.find('_') {
        let braced = rest[k + 1..].starts_with('{');
        let from = k + 1 + usize::from(braced);
        let digits: String = rest[from..].chars().take_while(char::is_ascii_digit).collect();
        let end = from + digits.len();
        out += &rest[..k];
        if digits.is_empty() || braced && !rest[end..].starts_with('}') {
            out.push('_');
            rest = &rest[k + 1..];
            continue;
        }
        out.extend(digits.bytes().filter_map(|b| char::from_u32(0x2080 + u32::from(b - b'0'))));
        rest = &rest[end + usize::from(braced)..];
    }
    out + rest
}

/// 番号の範囲が左右で違うことの文
const APART: &str = "等式の両側で違います";

/// 断面の表に並べる成分の数（これより多ければ、式の下には形だけを書く。計算はいつでも、聞かれた成分だけ）
const TABLE: usize = 64;

/// 断面ごとの成分の文「$T_{::1}$ = [1 2; 3 4]」
fn slices(t: &Tensor, name: &str) -> Vec<String> {
    let shape = t.shape();
    if t.count() > crate::exact::num::Int::from(TABLE) {
        return vec!["成分が多いので、一部だけを表示します。T_{2,1,…} のように番号を入れると、その成分を計算します".into()];
    }
    let (r, c) = (shape[0], shape[1]);
    let mut out = Vec::new();
    for rest in places(&shape[2..]) {
        let cell = |i: usize, j: usize| match t.at(&[&[i, j], rest.as_slice()].concat()) {
            Ok(x) => number(&x),
            Err(Halt::Undecided(_)) => "未定".into(),
            Err(_) => "?".into(),
        };
        let rows: Vec<String> = (1..=r).map(|i| (1..=c).map(|j| cell(i, j)).collect::<Vec<_>>().join(", ")).collect();
        out.push(format!("{}断面 (:, :, {}) = [{}]", if name.is_empty() { String::new() } else { format!("{name} の") }, rest.iter().map(usize::to_string).collect::<Vec<_>>().join(", "), rows.join("; ")));
    }
    out
}

/// 右下の式（断面の行列）
pub(crate) fn latex(s: &Shown, params: &Params) -> Option<String> {
    let style = crate::exact::latex::Style { decimal: false, input: false };
    if let Some(v) = &s.value {
        return Some(crate::exact::latex::to_latex(v, &style));
    }
    let t = s.tensor.as_ref()?;
    if t.count() > crate::exact::num::Int::from(TABLE) || t.axes() < 3 {
        return None;
    }
    // 名前の無い式は、断面を最後の番号の順に並べるだけ
    let name = s.name.as_deref().or(s.label.as_deref()).map(crate::axioms::latex_name);
    let mut out = Vec::new();
    for rest in places(&t.shape()[2..]) {
        let fixed: Vec<Option<usize>> = [None, None].into_iter().chain(rest.iter().map(|k| Some(*k))).collect();
        let part = t.sliced(&fixed).ok()?;
        let cells: Vec<Vec<String>> = (1..=t.shape()[0])
            .map(|i| {
                (1..=t.shape()[1])
                    .map(|j| match part.at(&[i, j]) {
                        // ほかの行列の値と同じく、スライダーの今の値で
                        Ok(x) => crate::exact::latex::to_latex(&vanish::at_sliders(&x, params).unwrap_or(x), &style),
                        Err(_) => "\\text{未定}".into(),
                    })
                    .collect()
            })
            .collect();
        let rows: Vec<String> = cells.iter().map(|r| r.join(" & ")).collect();
        let tail = rest.iter().map(usize::to_string).collect::<Vec<_>>().join(",");
        let head = name.as_ref().map_or(String::new(), |n| format!("{n}_{{:,:,{tail}}}="));
        out.push(format!("{head}\\begin{{pmatrix}}{}\\end{{pmatrix}}", rows.join("\\\\")));
    }
    Some(out.join(",\\ "))
}
