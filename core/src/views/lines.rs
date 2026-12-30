//! 数直線の集合の行（文書 26 の SN5）: 有限集合 {1, 2, 3}・区間 [0, 1) と、その ∪・∩・∖・△・補集合、退化した直積 {0, 2}×[0, 1]、
//! 要素ごとの計算 A + 1・2A。
//!
//! - **新しい行だけ**（文書 26 の D1）: 行の印（⚙ の値 `line`）か「区間」の選択（`read=interval`）のある行だけをここで描く。保存した行は今までの道
//! - 新しい定義の行は、画面（`latex.ts` の `latexToSetText`）が印の代わりに文の形を変えて送る: 集合は `A=(⦃1,2,3⦄)`、数 2 つの区間は
//!   `A=⦃x∣x∈([0,1])⦄`。[`claim`] が引き受けて、集合の位置では集合、式の位置では 1 要素の {2} は数 2、[a, b] は今までどおり並び、ほかは案内の誤りにする
//! - 1 次元の集合は、出てくる端と要素で数直線を切り、切った点と間を 1 つずつ集合に入るか調べる。端の比べ方は、有理数で読める値なら丸める前の値
//!   （$2$ と $2+10^{-18}$ は違う要素）。条件で書いた集合（{x | x² < 2}）が混ざる行は、{x | x ∈ …} に書き直して今までの道に渡す
//! - 数に上限は付けない。ℤ は見えている範囲だけを、画素より詰まるときは塗った線で描く
//! - 位相の演算 ∂A・$\overline A$・$A^\circ$（文書 26 の SN22）は、`topology.rs` が区間と点に直してから描く（前は誤りだったので、保存した行でも）
//! - ⚙「段に分けて見せる」（`stages`）は `lines/stages.rs`
//! - 等間隔の点 2ℤ・3ℤ+1（文書 27 の NQ5）は `lines/steps.rs`
//! - テストは `core/tests/set_reading.rs`・`core/tests/number_sets.rs`

use std::cmp::Ordering;
use std::rc::Rc;

use super::numbers::{paint, pixel, reaches, Look, Reach, Slot};
use super::table::number_text;
use super::{Claim, Known, Row, Settings, Shaped, Use};
use crate::expand::{Expander, Val};
use crate::groebner::Rat;
use crate::parser::{BinOp, Expr, Formula, SetE, Tok, LOGIC_CHARS};
use crate::scene::{Layer, Role, Scene, P3};

pub(super) mod steps;
mod stages;

/// 波括弧の並びを、ベクトルとして使う所に書いたとき（文書 26 の D2）
const GUIDE: &str = "波括弧は集合です。ベクトルは (1, 2, 3) と書いてください";
/// 集合の大きさ |A|（長さの記号としては使えない）
const SIZE: &str = "集合の大きさ |A|（要素の数）は、まだ計算できません。ベクトルの長さなら、ベクトルを (1, 2, 3) と書いてください";
/// 引き受けた行の種類
const LABEL: &str = "集合";
/// 種類の文に並べる、要素・区間の数
const SHOWN: usize = 6;

// ---------------------------------------------------------------------------
// 行を読む
// ---------------------------------------------------------------------------

/// 括弧の外にある記号（関係・論理）
fn outside(text: &str, any: &[char]) -> bool {
    let mut depth = 0i32;
    text.chars().any(|c| {
        match c {
            '(' | '[' | '⟦' | '⦃' => depth += 1,
            ')' | ']' | '⟧' | '⦄' => depth -= 1,
            _ => {}
        }
        depth == 0 && any.contains(&c)
    })
}

/// 関係・論理の記号: 1 つでも括弧の外にあれば、集合だけ・数だけの行ではない
const RELATIONS: [char; 28] =
    ['=', '<', '>', '≤', '≥', '≠', '∈', '∉', '∋', '⊂', '⊆', '⊊', '⊃', '⊇', '⊋', '⊄', '⊈', '⊅', '⊉', '∧', '∨', '¬', '⇒', '⇐', '⇔', '∼', '≈', ';'];

/// 括弧の外に、関係・論理の記号があるか
pub(super) fn related(text: &str) -> bool {
    outside(text, &RELATIONS)
}

/// 定義の行 `A=…` の名前と右辺（右辺に関係の無いもの）。`A=…` でなければ、名前なしの行の全体。どちらでもなければ None
pub(super) fn sides(text: &str) -> Option<(Option<String>, &str)> {
    if !outside(text, &RELATIONS) {
        return Some((None, text));
    }
    let (left, right) = text.split_once('=')?;
    let name = crate::expand::set_def_name(left);
    let simple = !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_') && crate::expand::definable(&name);
    (simple && !outside(right, &RELATIONS)).then(|| (Some(name), right.trim()))
}

/// 文に書いた波括弧の並び ⦃a, b⦄（縦線の無いもの）の、始まりと終わり（バイト）
fn lists(text: &str) -> Vec<(usize, usize)> {
    let mut open: Vec<(usize, i32, bool)> = Vec::new();
    let mut depth = 0i32;
    let mut out = Vec::new();
    for (k, c) in text.char_indices() {
        match c {
            '⦃' => {
                open.push((k, depth, false));
                depth += 1;
            }
            '⦄' => {
                depth -= 1;
                // ∈ の右の並び（Σ_{a ∈ {0,1}} など）は、いつも集合の位置（文書 32 の BA1。前は計算に使った集合と読んで誤りにした）
                if let Some((from, _, false)) = open.pop() {
                    if depth == 0 || !text[..from].trim_end().ends_with(['∈', '∉', '⊆', '⊂', '⊊']) {
                        out.push((from, k + c.len_utf8()));
                    }
                }
            }
            '(' | '[' | '⟦' => depth += 1,
            ')' | ']' | '⟧' => depth -= 1,
            '∣' => {
                if let Some(o) = open.last_mut().filter(|o| o.1 + 1 == depth) {
                    o.2 = true;
                }
            }
            _ => {}
        }
    }
    out
}

/// 波括弧の並びのうち、隣に計算の記号・数・文字があるもの（`⦃1,2⦄+1`・`2⦃1,2⦄`・`f(⦃1,2⦄)`）
fn counted(text: &str) -> Vec<(usize, usize)> {
    let sign = |c: char| matches!(c, '=' | '+' | '-' | '−' | '*' | '/' | '·' | '^' | '%' | '!' | '\'') || c.is_alphanumeric();
    lists(text)
        .into_iter()
        .filter(|&(a, b)| {
            let (before, after) = (text[..a].trim_end(), text[b..].trim_start());
            // 冪集合 𝒫({1,2}) の括弧の中は、集合の位置
            let power = |h: &str| ["_P}", "{wp}"].iter().any(|p| h.trim_end().ends_with(p));
            // 上限・最大 `@supof({1,2})` の引数も、集合の位置
            let ordered = |h: &str| crate::parser::ORDER_VALUES.iter().any(|n| h.trim_end().ends_with(n));
            let call = before.strip_suffix('(').is_some_and(|h| after.starts_with(')') && !power(h) && !ordered(h) && h.trim_end().ends_with(|c: char| c.is_ascii_alphabetic() || c == '}'));
            // ⋃・⋂ の中身 `@bigcup(p; p∈ℤ) ⦃p/q⦄` は、集合の位置（文書 34 の NS2）
            if indexed_by(before) && !after.starts_with(|c| sign(c) && !LOGIC_CHARS.contains(c) && c != '=') {
                return false;
            }
            // 直積の冪 v ∈ {0,1}^(3) は、集合の位置（文書 32 の BA1）
            if after.starts_with("^(") && before.ends_with(['∈', '∉', '×', '∣']) {
                return false;
            }
            call || before.ends_with(|c| (sign(c) && !LOGIC_CHARS.contains(c)) || c == ')') || after.starts_with(|c| (sign(c) && !LOGIC_CHARS.contains(c)) || c == '(')
        })
        .collect()
}

/// 文が、⋃・⋂ の番号の括弧 `@bigcup(…)` で終わるか
fn indexed_by(before: &str) -> bool {
    if !before.ends_with(')') {
        return false;
    }
    let mut depth = 0i32;
    let open = before.char_indices().rev().find_map(|(k, c)| {
        depth += i32::from(c == ')') - i32::from(c == '(');
        (depth == 0).then_some(k)
    });
    open.is_some_and(|k| before[..k].ends_with("@bigcup") || before[..k].ends_with("@bigcap"))
}

/// 名前つきの集合のまま、`v ∈ S` だけの条件 {v | v ∈ S} の S
fn plain(point: &Expr, cond: &Formula) -> Option<SetE> {
    let Formula::In(p, s) = cond else { return None };
    let mut names = Vec::new();
    point.collect_vars(&mut names);
    let distinct = match point {
        Expr::Var(_) => true,
        Expr::Tuple(items) => items.iter().all(|i| matches!(i, Expr::Var(_))) && names.len() == items.len(),
        _ => false,
    };
    let mut inner = Vec::new();
    Formula::Set(s.clone()).collect_vars(&mut inner);
    (distinct && p == point && !names.iter().any(|n| inner.contains(n))).then(|| s.clone())
}

/// 新しい行の印か「区間」の選択のある行か
pub fn marked(s: &Settings) -> bool {
    s.on("line", false) || s.text("read") == Some("interval")
}

/// 行の全体が集合の行・その定義の行・名前だけの行と、要素ごとの計算の行
pub fn row(row: &Row) -> Result<Shaped, String> {
    let is_set = |n: &str| !row.params.contains_key(n) && crate::expand::is_set_name(n);
    if let Some(text) = super::topology::rewritten(row.source, &is_set) {
        let new = Row { source: &text, params: row.params, space: row.space, view: row.view, flat: row.flat, coarse: row.coarse, draw: row.draw, settings: row.settings };
        return Ok(match read_row(&new, marked(row.settings))? {
            Shaped::No => Shaped::Rewrite(text),
            s => s,
        });
    }
    read_row(row, marked(row.settings))
}

/// 行を読む（`marked`: 新しい行の読みか。等間隔の点のある行は、前は誤りだったので、いつも新しい読み）
pub(super) fn read_row(row: &Row, marked: bool) -> Result<Shaped, String> {
    let text = row.source;
    // 印の無い行の波括弧は、今までの道が読む（⦃…⦄ は集合の位置にしか出てこない）
    let braces = marked && text.contains('⦃');
    let Some((name, body)) = sides(text) else {
        // 関係のある行（y = {1,2,3}x）・関数の定義（f(x) = {1,2}）の中の波括弧の並び
        // ∀a∈ℤ (A ∩ B = {a}) は文
        let stated = || ["@forall(", "@exists(", "@unique("].iter().any(|q| text.trim_start().starts_with(q)) && crate::parser::parse_formula(text, &crate::expand::names()).is_ok();
        let misplaced = braces && !counted(text).is_empty() && !stated();
        return if misplaced { Err(GUIDE.into()) } else { Ok(Shaped::No) };
    };
    if body.contains("{cal_P}") {
        power_set(row)?;
    }
    // 𝕋 = {1, 2, 4, 8} は時間尺度の行（文書 41 の CG4）
    if marked && name.as_ref().is_some_and(|n| n.starts_with("vec_") && n != "vec_T") && braces {
        return Err(GUIDE.into());
    }
    let head = head(text, body);
    let body = &*if marked { complemented(body) } else { body.into() };
    let written = if braces { lists(body) } else { Vec::new() };
    // 保存した行の `A^(2)` は、今までどおり要素ごとの 2 乗（直積と読むのは、新しい行の `A^( 2)`。[`crate::set_power`]）
    let power = |set: &SetE| matches!(set, SetE::Product(_)) && !body.contains(['×', '⦃', '[', '∈']) && body.contains("^(");
    if let Some(set) = crate::parser::parse_set(body, &crate::expand::names()).ok().filter(|s| !power(s)) {
        // 値が (a, b) の関数の呼び出し c(1) は、区間でなく点（書いた括弧 (a, b) ではないため。⚙ で「区間」を選べば区間）
        let point = matches!(set, SetE::Interval { lo_open: true, hi_open: true, .. }) && called(body);
        if point && row.settings.text("read") != Some("interval") {
            return Ok(Shaped::No);
        }
        // 名前だけの行は、定義の行の印に従う
        let marked = marked || matches!(&set, SetE::Named(n) if name.is_none() && by_name(row, n)) || super::topology::on_line(&set);
        return if marked { set_row(row, name, head, body, &set) } else { Ok(Shaped::No) };
    }
    // 中身の全部が括弧の中の文 `∀n∈{4,5} (…)` は、文の道が読む（文書 31）
    if ["@forall(", "@exists(", "@unique("].iter().any(|q| body.contains(q)) && crate::parser::parse_formula(body, &crate::expand::names()).is_ok() {
        return Ok(Shaped::No);
    }
    // 直積にできないもの（ベクトルとの ×）
    if !written.is_empty() && outside(body, &['×']) {
        return Err(GUIDE.into());
    }
    each(row, name, head, body, &written)
}

/// 関数の定義の呼び出し 1 つか
fn called(body: &str) -> bool {
    use crate::parser::Tok;
    let Ok(toks) = crate::parser::tokenize(body) else { return false };
    matches!(toks.first().map(|t| &t.tok), Some(Tok::Var(f)) if matches!(crate::expand::current_defs().get(f), Some(crate::expand::Def::Function { .. })))
}

/// 補集合 `A^(c)`・`⦃1,2⦄^(c)`・`[0,1]^(c)`（集合の肩の c）を `Aᶜ` に。集合でない名前の肩は、そのまま（累乗）。
/// 解析器は並び ⦃1,2⦄ のすぐ後ろの ᶜ を読まないので、丸括弧でくくる
fn complemented(body: &str) -> std::borrow::Cow<'_, str> {
    if !body.contains("^(c)") && !body.contains('ᶜ') {
        return body.into();
    }
    let defs = crate::expand::current_defs();
    let mut out = String::new();
    let mut rest = body;
    while let Some((at, mark)) = ["^(c)", "ᶜ"].iter().filter_map(|m| Some((rest.find(m)?, *m))).min() {
        out.push_str(&rest[..at]);
        rest = &rest[at + mark.len()..];
        let base = out.trim_end().len();
        if out[..base].ends_with('⦄') {
            // 対になる ⦃ から
            let mut depth = 0;
            let from = out[..base].char_indices().rev().find_map(|(k, c)| {
                depth += i32::from(c == '⦄') - i32::from(c == '⦃');
                (depth == 0).then_some(k)
            });
            out = format!("{}({})ᶜ", &out[..from.unwrap_or(0)], &out[from.unwrap_or(0)..base]);
            continue;
        }
        let name: String = out[..base].chars().rev().take_while(|c| c.is_alphanumeric() || *c == '_').collect::<Vec<_>>().into_iter().rev().collect();
        let set = mark == "ᶜ" || out[..base].ends_with(']') || matches!(defs.get(&crate::expand::set_def_name(&name)), Some(crate::expand::Def::Set(_)));
        if set {
            out.truncate(base);
        }
        out.push_str(if set { "ᶜ" } else { mark });
    }
    out.push_str(rest);
    out.into()
}

/// 名前だけの行の、定義の行に印があるか（画面が `@名前 line=true` で添える）
fn by_name(row: &Row, name: &str) -> bool {
    !row.params.contains_key(name) && (marked(&row.settings_of(name)) || super::numbers::scaled::defines(name))
}

/// 集合の集合 $\mathcal P(A)$ は、点の図にできない（`cal_P` を定義していなければ）
fn power_set(row: &Row) -> Result<(), String> {
    let known = row.params.contains_key("cal_P") || crate::expand::names().iter().any(|n| n == "cal_P") || crate::expand::current_defs().get("cal_P").is_some();
    let Some((_, right)) = row.source.split_once("{cal_P}") else { return Ok(()) };
    let inner = right.trim_start().strip_prefix('(').and_then(|r| Some(r[..close(r)?].trim()));
    let Some(inner) = inner.filter(|_| !known) else { return Ok(()) };
    // 確率・法線の P(x) と間違えない: 中が集合（名前・波括弧・区間・数の集合）のときだけ
    let is_set = match crate::parser::parse_set(inner, &crate::expand::names()) {
        Ok(SetE::Named(n)) => crate::expand::is_set_name(&n) || (n.chars().next().is_some_and(char::is_uppercase) && !row.params.contains_key(&n)),
        Ok(_) => true,
        Err(_) => false,
    };
    if is_set { Err("冪集合 𝒫(A) は、この書き方の中ではまだ使えません（𝒫(A) だけの行か、∪・∩・∖、∈・⊆・= と一緒に書いてください）".into()) } else { Ok(()) }
}

/// 開いた括弧の後の文の、閉じ括弧の位置
fn close(text: &str) -> Option<usize> {
    let mut depth = 0i32;
    text.char_indices().find_map(|(k, c)| {
        match c {
            '(' | '[' | '⦃' => depth += 1,
            ')' | ']' | '⦄' => depth -= 1,
            _ => {}
        }
        (depth < 0).then_some(k)
    })
}

/// 印のある、集合だけの行
fn set_row(row: &Row, name: Option<String>, head: &str, body: &str, set: &SetE) -> Result<Shaped, String> {
    // 丸括弧の組 (0, 1) だけの行は、「区間」を選んだときだけ区間（文書 26 の D5）
    if matches!(set, SetE::Interval { lo_open: true, hi_open: true, .. }) && body.starts_with('(') && row.settings.text("read") != Some("interval") && !infinite(set) {
        return Ok(Shaped::No);
    }
    // 端が点の名前・点を返す関数 [A, B]・[P(s), P(2s)] は、区間でなく点の並び（文書 33 の TI12。区間の端は数だけ）
    if let SetE::Interval { lo, hi, .. } = set {
        if [lo, hi].iter().all(|e| row.expanded(e).is_ok_and(|parts| parts.len() > 1)) {
            return Ok(Shaped::No);
        }
    }
    // 書いたままの {(x, y) | (x, y) ∈ …} は、今までの道
    let builder = matches!(set, SetE::Builder { .. });
    if let Some(e) = mixed(set) {
        return Err(e);
    }
    let written = set;
    // 位相の演算のある数直線の集合は、区間と点に直して。⋃_k {4k²} は有限集合の和に
    if super::topology::on_line(set) {
        return line_topology(row, name, head, body, set);
    }
    let set = super::point_letters::open(open_builder(set));
    let flat = if builder && set.has_big() { super::topology::flattened(&set, row.params) } else { None };
    let (builder, set) = match flat.filter(|s| Tree::of(row, s, 0).is_some()) {
        Some(s) => (false, s),
        None => (builder, set),
    };
    if let Some(points) = tuples(row, &set).filter(|_| !builder) {
        return Ok(Shaped::Scene(finish(name, point_scene(row, &points))));
    }
    let Ok(dims) = crate::logic::arity(&set, &crate::expand::set_def) else { return Ok(Shaped::No) };
    if dims == 1 {
        // 条件に関数のある有限集合 {z ∈ D ∣ gcd(4,z) ∣ 2} は、要素を並べて調べられるので、符号の表を作らない（文書 32 の BA1。前は表に何十秒もかかった）
        if builder && crate::value_logic::finite::filtered(&set, row.params) {
            crate::expand::add_note("ℝ の閉集合・長さ 0");
            return Ok(Shaped::No);
        }
        if let Some(tree) = Tree::of(row, &set, 0) {
            let mut s = stages::scene(row, written, tree, &set)?;
            super::topology::facts(&set).into_iter().for_each(|n| s.note(n));
            return Ok(Shaped::Scene(finish(name, s)));
        }
        if row.settings.on("stages", false) && stages::parts(written).len() > 1 {
            if let Some((tree, seen)) = opened_tree(row, &set) {
                let mut s = stages::scene(row, written, tree, &set)?;
                super::topology::facts(&set).into_iter().for_each(|n| s.note(n));
                if seen {
                    only_seen(&mut s);
                }
                return Ok(Shaped::Scene(finish(name, s)));
            }
        }
        // {P ∣ |P| < 1} の P は、この後で平面の点と読まれる。数直線の開閉・長さは言わない
        let plane = matches!(crate::equation::named_point_set(&crate::parser::Formula::Set(set.clone()), row.params), crate::parser::Formula::Set(SetE::Builder { point: Expr::Tuple(_), .. }));
        if !plane {
            super::topology::facts(&set).iter().for_each(|n| crate::expand::add_note(n));
        }
        let combined = matches!(
            set,
            SetE::Union(..) | SetE::Inter(..) | SetE::Diff(..) | SetE::SymDiff(..) | SetE::Complement(_) | SetE::Interval { .. } | SetE::Numbers(_)
        );
        return Ok(if combined && !builder { Shaped::Rewrite(format!("{head}⦃x∣x∈({body})⦄")) } else { Shaped::No });
    }
    // A×{0}∪D のように、直積の入った演算は、式としては読めない（× が外積に見える）
    let joined = matches!(set, SetE::Union(..) | SetE::Inter(..) | SetE::Diff(..) | SetE::SymDiff(..));
    if joined && (2..=3).contains(&dims) && !builder && body.contains('×') && crate::parser::parse_formula(body, &crate::expand::names()).is_err() {
        let point = &"(x,y,z"[..2 * dims];
        return Ok(Shaped::Rewrite(format!("{head}⦃{point})∣{point})∈({body})⦄")));
    }
    // 直積: 点の混ざる退化した形（線・点）はここで、区間だけの長方形・直方体は今までの領域の道で
    let mut factors = Vec::new();
    if builder || !matches!(set, SetE::Product(_)) {
        return Ok(Shaped::No);
    }
    // 有限集合を 4 つ以上かけた {0,1}^5: 個数と、はじめの 3 つの成分の図
    if dims > 3 {
        let finite = |t: &Tree| !t.whole() && !t.solid() && t.pieces(None).0.iter().all(|p| matches!(p, Piece::Point(_)));
        if !factor(row, &set, &mut factors, 0) || !factors.iter().all(finite) {
            return Ok(Shaped::No);
        }
        let mut scene = line_scene(row, &factors, &set)?;
        scene.note(format!("図は、{} 個の成分のうち、はじめの 3 つ", factors.len()));
        return Ok(Shaped::Scene(finish(name, scene)));
    }
    if !factor(row, &set, &mut factors, 0) || factors.iter().all(Tree::solid) {
        let point = &"(x,y,z"[..2 * dims];
        let written = matches!(crate::parser::parse_set(body, &crate::expand::names()), Ok(SetE::Product(_)));
        return Ok(if written { Shaped::Rewrite(format!("{head}⦃{point})∣{point})∈{body}⦄")) } else { Shaped::No });
    }
    Ok(Shaped::Scene(finish(name, line_scene(row, &factors, &set)?)))
}

/// 位相の演算のある、数直線の集合の行
fn line_topology(row: &Row, name: Option<String>, head: &str, body: &str, set: &SetE) -> Result<Shaped, String> {
    let shown = super::topology::shown(set, (row.view[0], row.view[1]))?;
    let notes = super::topology::facts(set);
    let Some(tree) = Tree::of(row, &shown.set, 0) else {
        // 点の列 {1/n} の閉包は、集まる先の印のある今までの図（文書 11 の PT3）。ほかの点の列の入る集合は、点の多い集合の道で
        notes.iter().for_each(|n| crate::expand::add_note(n));
        if matches!(set, SetE::Closure(a) if matches!(open_builder(a), SetE::Builder { .. })) {
            return Ok(Shaped::No);
        }
        return Ok(Shaped::Rewrite(format!("{head}⦃x∣x∈{}⦄", super::setmath::wrapped(body, false))));
    };
    let mut s = stages::scene(row, set, tree, &shown.set)?;
    notes.into_iter().for_each(|n| s.note(n));
    if shown.seen {
        only_seen(&mut s);
    }
    Ok(Shaped::Scene(finish(name, s)))
}

/// 見えている範囲の中だけで決めた図: 端を並べた文は、範囲の端も集合の端に見えるので出さない
fn only_seen(s: &mut Scene) {
    s.kind = "数直線の集合".into();
    s.note("見えている範囲の中だけで決めた");
}

/// 条件で書いた集合・位相の演算も、区間と点に直した木（⚙「段に分けて見せる」の段）。2 つ目は、見えている範囲の中だけで決めたか
fn opened_tree(row: &Row, set: &SetE) -> Option<(Tree, bool)> {
    if let Some(t) = Tree::of(row, set, 0) {
        return Some((t, false));
    }
    let shown = super::topology::shown(set, (row.view[0], row.view[1])).ok()?;
    Some((Tree::of(row, &shown.set, 0)?, shown.seen))
}

/// 数直線の集合の、見えている範囲の線・点・端の印（値と、含まないか）
#[derive(Debug, Clone, Default)]
pub(super) struct OnLine {
    pub spans: Vec<(f64, f64)>,
    pub points: Vec<f64>,
    pub ends: Vec<(f64, bool)>,
}

/// 集合を、ほかの機能が自分の絵に描けるように線と点に直す（上限の証拠。文書 33 の TS1）。区間と点に直せなければ None
pub(super) fn on_line(row: &Row, set: &SetE) -> Option<OnLine> {
    let (tree, _) = opened_tree(row, &open_builder(set))?;
    steps::check(&tree).ok()?;
    let (lo, hi) = (row.view[0], row.view[1]);
    let mut out = OnLine::default();
    for p in tree.pieces(Some((lo, hi, pixel(row)))).0 {
        match p {
            Piece::Point(v) => out.points.extend((lo..=hi).contains(&v.v).then_some(v.v)),
            Piece::Span { lo: a, hi: b } => {
                out.ends.extend(a.iter().chain(&b).map(|(v, open)| (v.v, *open)).filter(|e| (lo..=hi).contains(&e.0)));
                let (from, to) = (a.map_or(lo, |e| e.0.v.max(lo)), b.map_or(hi, |e| e.0.v.min(hi)));
                out.spans.extend((from < to).then_some((from, to)));
            }
        }
    }
    Some(out)
}

/// 数直線の集合と平面の集合を混ぜた演算の誤り（混ざっていなければ None）
fn mixed(set: &SetE) -> Option<String> {
    let (sign, a, b) = match set {
        SetE::Union(a, b) => ("∪", a, b),
        SetE::Inter(a, b) => ("∩", a, b),
        SetE::Diff(a, b) => ("∖", a, b),
        SetE::SymDiff(a, b) => ("△", a, b),
        SetE::Complement(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Boundary(a) | SetE::Exterior(a) => return mixed(a),
        _ => return None,
    };
    let dims = |s: &SetE| crate::logic::arity(s, &crate::expand::set_def).ok().filter(|k| *k > 0);
    let (Some(k), Some(l)) = (dims(a), dims(b)) else { return mixed(a).or_else(|| mixed(b)) };
    if k == l {
        return None;
    }
    let place = |k: usize| match k {
        1 => "数直線の集合".to_string(),
        2 => "平面の集合".into(),
        3 => "空間の集合".into(),
        k => format!("{k} 成分の点の集合"),
    };
    let (p, q) = (super::topology::name_of(a), super::topology::name_of(b));
    let small = if k < l { &p } else { &q }.as_deref().unwrap_or("S");
    let hint = if k.min(l) == 1 && k.max(l) == 2 { format!("。数直線の集合 {small} を平面に置くなら、x 軸の上は {small}×{{0}}、縦の帯は {small}×ℝ と書いてください") } else { String::new() };
    let (p, q) = (p.unwrap_or("左".into()), q.unwrap_or("右".into()));
    Some(format!("{p} は{}、{q} は{}なので、{sign} で組み合わせられません{hint}", place(k), place(l)))
}

/// 行の文の、右辺 `body` の前（`A=`）
fn head<'a>(text: &'a str, body: &str) -> &'a str {
    text.strip_suffix(body).unwrap_or("")
}

fn infinite(s: &SetE) -> bool {
    matches!(s, SetE::Interval { lo, hi, .. } if lo.infinity_sign().is_some() || hi.infinity_sign().is_some())
}

pub(super) fn finish(name: Option<String>, s: Scene) -> Scene {
    if let Some(name) = name {
        crate::expand::mark_def_line(&name, Some(s.kind.clone()));
    }
    s
}

/// {v | v ∈ S} と、名前を開いたもの
fn open_builder(set: &SetE) -> SetE {
    let mut set = set.clone();
    for _ in 0..16 {
        set = match &set {
            SetE::Builder { point, cond } => match plain(point, cond) {
                Some(s) => s,
                None => return set,
            },
            SetE::Named(n) => match crate::expand::set_def(n) {
                Some(s) => s,
                None => return set,
            },
            _ => return set,
        };
    }
    set
}

/// 直積の因子（1 次元の集合だけの積）
fn factor(row: &Row, set: &SetE, out: &mut Vec<Tree>, depth: usize) -> bool {
    match open_builder(set) {
        SetE::Product(parts) if depth < 16 => parts.iter().all(|p| factor(row, p, out, depth + 1)),
        s => match Tree::of(row, &s, 0) {
            Some(t) => {
                out.push(t);
                true
            }
            None => false,
        },
    }
}

// ---------------------------------------------------------------------------
// 値と、1 次元の集合
// ---------------------------------------------------------------------------

/// 実数の値。有理数で読めれば、丸める前の値も
#[derive(Debug, Clone)]
struct Value {
    v: f64,
    exact: Option<Rat>,
}

impl Value {
    fn of(row: &Row, e: &Expr) -> Option<Value> {
        let [e] = row.expanded(e).ok()?.try_into().ok()?;
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        row.compile(&e, &[]).ok()?.eval_batch(&[], &mut out);
        let v = crate::eval::as_real(out[0]);
        v.is_finite().then(|| Value { v, exact: crate::linalg::rational_value(&e, row.params) })
    }

    fn whole(v: f64) -> Value {
        Value { v, exact: Rat::new(v as i128, 1) }
    }

    fn cmp(&self, o: &Value) -> Ordering {
        // はっきり違えば、丸めた値で分かる（たくさんの要素を並べるとき、分数の計算をしない）
        if (self.v - o.v).abs() > 1e-9 * self.v.abs().max(o.v.abs()) {
            return self.v.total_cmp(&o.v);
        }
        if let Some(d) = self.exact.as_ref().zip(o.exact.as_ref()).and_then(|(a, b)| a.add(&b.neg())) {
            return if d.is_zero() { Ordering::Equal } else { d.f().total_cmp(&0.0) };
        }
        // 有理数で読めない値（√2 · √2 と 2）は、丸めの大きさの違いを同じとみなす
        if (self.v - o.v).abs() <= 1e-12 * self.v.abs().max(o.v.abs()) + 1e-15 { Ordering::Equal } else { self.v.total_cmp(&o.v) }
    }

    fn integral(&self) -> bool {
        match &self.exact {
            Some(q) => q.f().fract() == 0.0 && Rat::new(q.f() as i128, 1).as_ref() == Some(q),
            None => (self.v - self.v.round()).abs() <= 1e-12 * self.v.abs().max(1.0),
        }
    }

    fn text(&self) -> String {
        let decimal = number_text(self.v);
        // 1/3 は分数で（0.5 は小数のまま）
        let fraction = (2..=1000).map(|d| (d, self.v * f64::from(d))).find(|(d, n)| {
            self.exact.as_ref().is_some_and(|q| Rat::new(n.round() as i128, i128::from(*d)).as_ref() == Some(q))
        });
        match fraction {
            Some((d, n)) if format!("{}", self.v.abs()).len() > 6 => number_text(n.round()) + "/" + &d.to_string(),
            _ => decimal,
        }
    }
}

type End = Option<(Value, bool)>;

/// 有限集合・区間・ℤ だけでできた 1 次元の集合
#[derive(Debug, Clone)]
enum Tree {
    Items(Vec<Value>),
    /// 端（値と、含まないか。`None` は ∞）
    Span(End, End),
    Whole,
    /// 等間隔の点 aℤ+b
    Step(steps::Step),
    Union(Box<Tree>, Box<Tree>),
    Inter(Box<Tree>, Box<Tree>),
    Diff(Box<Tree>, Box<Tree>),
    Sym(Box<Tree>, Box<Tree>),
    Not(Box<Tree>),
}

/// 切った数直線の 1 かけら
#[derive(Debug, Clone)]
enum Piece {
    Point(Value),
    Span { lo: End, hi: End },
}

impl Tree {
    /// 読めない形（条件で書いた集合・ℚ・組）なら None
    fn of(row: &Row, set: &SetE, depth: usize) -> Option<Tree> {
        if depth > 64 {
            return None;
        }
        let two = |a: &SetE, b: &SetE| Some((Box::new(Tree::of(row, a, depth + 1)?), Box::new(Tree::of(row, b, depth + 1)?)));
        Some(match set {
            SetE::Finite(items) => Tree::Items(items.iter().map(|e| Value::of(row, e)).collect::<Option<_>>()?),
            SetE::Empty => Tree::Items(Vec::new()),
            SetE::Interval { lo, hi, lo_open, hi_open } => {
                // ∞ の端（向きが逆なら空）
                match (lo.infinity_sign(), hi.infinity_sign()) {
                    (Some(1), _) | (_, Some(-1)) => return Some(Tree::Items(Vec::new())),
                    _ => {}
                }
                let end = |e: &Expr, open: bool| if e.infinity_sign().is_some() { Some(None) } else { Value::of(row, e).map(|v| Some((v, open))) };
                Tree::Span(end(lo, *lo_open)?, end(hi, *hi_open)?)
            }
            SetE::Numbers('ℝ') => Tree::Span(None, None),
            SetE::Numbers('ℤ') => Tree::Whole,
            SetE::Numbers('ℕ') => Tree::Inter(Box::new(Tree::Whole), Box::new(Tree::Span(Some((Value::whole(1.0), false)), None))),
            SetE::Named(n) => Tree::of(row, &crate::expand::set_def(n)?, depth + 1)?,
            SetE::Builder { point, cond } => match plain(point, cond) {
                Some(s) => Tree::of(row, &s, depth + 1)?,
                // 有限集合の像 {t + 1 | t ∈ A}（定義 B = A + 1）
                None => match &**cond {
                    Formula::In(Expr::Bin(..), _) => steps::of_builder(row, point, cond)?,
                    Formula::In(Expr::Var(v), s) => {
                        let items = elements(row, &open_builder(s))?;
                        Tree::Items(items.iter().map(|i| Value::of(row, &point.substitute(&|n: &str| (n == v).then(|| i.clone())))).collect::<Option<_>>()?)
                    }
                    _ => return None,
                },
            },
            SetE::Union(a, b) => two(a, b).map(|(a, b)| Tree::Union(a, b))?,
            SetE::Inter(a, b) => two(a, b).map(|(a, b)| Tree::Inter(a, b))?,
            SetE::Diff(a, b) => two(a, b).map(|(a, b)| Tree::Diff(a, b))?,
            SetE::SymDiff(a, b) => two(a, b).map(|(a, b)| Tree::Sym(a, b))?,
            SetE::Complement(a) => Tree::Not(Box::new(Tree::of(row, a, depth + 1)?)),
            _ => return None,
        })
    }

    fn visit(&self, f: &mut impl FnMut(&Tree)) {
        f(self);
        match self {
            Tree::Union(a, b) | Tree::Inter(a, b) | Tree::Diff(a, b) | Tree::Sym(a, b) => {
                a.visit(f);
                b.visit(f);
            }
            Tree::Not(a) => a.visit(f),
            _ => {}
        }
    }

    fn whole(&self) -> bool {
        let mut found = false;
        self.visit(&mut |t| found |= matches!(t, Tree::Whole | Tree::Step(_)));
        found
    }

    /// 点の混ざらない区間 1 つか（直積にすると領域になる）
    fn solid(&self) -> bool {
        !self.whole() && matches!(self.pieces(None).0.as_slice(), [Piece::Span { .. }])
    }

    /// 切った点の並び `cuts` の、点 k（番号 2k + 1）と間（番号 2k）が入るか。`dense` は、間に整数があるとみなすか
    fn holds(&self, cuts: &[Value], dense: bool) -> Vec<bool> {
        let n = 2 * cuts.len() + 1;
        let at = |v: &Value| cuts.binary_search_by(|c| c.cmp(v)).map_or(n, |k| 2 * k + 1);
        let both = |a: &Tree, b: &Tree, f: fn(bool, bool) -> bool| a.holds(cuts, dense).into_iter().zip(b.holds(cuts, dense)).map(|(a, b)| f(a, b)).collect();
        match self {
            Tree::Items(items) => {
                let mut out = vec![false; n];
                items.iter().map(at).filter(|&k| k < n).for_each(|k| out[k] = true);
                out
            }
            Tree::Span(lo, hi) => {
                let from = lo.as_ref().map_or(0, |(v, open)| at(v) + usize::from(*open));
                let to = hi.as_ref().map_or(n - 1, |(v, open)| at(v) - usize::from(*open));
                (0..n).map(|k| (from..=to).contains(&k)).collect()
            }
            Tree::Whole => (0..n).map(|k| if k % 2 == 1 { cuts[k / 2].integral() } else { dense }).collect(),
            // 等間隔の点のある木は、steps.rs が調べる
            Tree::Step(_) => vec![false; n],
            Tree::Union(a, b) => both(a, b, |a, b| a || b),
            Tree::Inter(a, b) => both(a, b, |a, b| a && b),
            Tree::Diff(a, b) => both(a, b, |a, b| a && !b),
            Tree::Sym(a, b) => both(a, b, |a, b| a != b),
            Tree::Not(a) => a.holds(cuts, dense).into_iter().map(|a| !a).collect(),
        }
    }

    /// 点と区間の並び（小さい順）。ℤ のある集合は `view`（範囲と、画素の幅）の中の整数で切る。
    /// 2 つ目は、整数が画素より詰まっていて 1 つずつに分けていないか
    fn pieces(&self, view: Option<(f64, f64, f64)>) -> (Vec<Piece>, bool) {
        if steps::has(self) {
            return steps::pieces(self, view);
        }
        let mut cuts: Vec<Value> = Vec::new();
        self.visit(&mut |t| match t {
            Tree::Items(v) => cuts.extend(v.iter().cloned()),
            Tree::Span(a, b) => cuts.extend(a.iter().chain(b).map(|e| e.0.clone())),
            _ => {}
        });
        let mut dense = false;
        if let (true, Some((lo, hi, px))) = (self.whole(), view) {
            let n = (hi.floor() - lo.ceil() + 1.0).max(0.0);
            dense = n > ((hi - lo) / (2.0 * px) + 1.0).max(2.0);
            if !dense {
                cuts.extend((0..n as usize).map(|k| Value::whole(lo.ceil() + k as f64)));
            }
        }
        cuts.sort_by(Value::cmp);
        cuts.dedup_by(|a, b| a.cmp(b) == Ordering::Equal);
        let real = self.holds(&cuts, false);
        let filled = if dense { self.holds(&cuts, true) } else { real.clone() };
        (assemble(&cuts, &real, &filled), dense)
    }
}

/// 切った点の並び `cuts` の、点（番号 2k + 1）と間（番号 2k）が、本当に入るか（`real`）・塗るか（`filled`）から、点と区間の並びに
fn assemble(cuts: &[Value], real: &[bool], filled: &[bool]) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    // 続いている区間（下の端と、整数の線か）
    let mut open: Option<(End, bool)> = None;
    for k in 0..real.len() {
        let gap = k % 2 == 0;
        let inside = real[k] || filled[k];
        let kind = gap && !real[k];
        if let Some((lo, was)) = open.take() {
            if inside && (!gap || kind == was) {
                open = Some((lo, was));
                continue;
            }
            // 点 k で切れるなら含まない端、間 k で切れるなら前の点までの含む端
            let hi = if gap { Some((cuts[k / 2 - 1].clone(), false)) } else { Some((cuts[k / 2].clone(), true)) };
            out.push(Piece::Span { lo, hi });
            if gap && inside {
                open = Some((Some((cuts[k / 2 - 1].clone(), false)), kind));
            }
            continue;
        }
        if !inside {
            continue;
        }
        if gap {
            open = Some(((k > 0).then(|| (cuts[k / 2 - 1].clone(), true)), kind));
        } else if real[k + 1] || filled[k + 1] {
            open = Some((Some((cuts[k / 2].clone(), false)), !real[k + 1]));
        } else {
            out.push(Piece::Point(cuts[k / 2].clone()));
        }
    }
    if let Some((lo, _)) = open {
        out.push(Piece::Span { lo, hi: None });
    }
    out
}

/// 種類の文（1 次元）
fn describe(tree: &Tree) -> String {
    if steps::has(tree) {
        return steps::describe(tree);
    }
    if tree.whole() {
        return "数直線の集合（整数の条件つき）".into();
    }
    let pieces = tree.pieces(None).0;
    if pieces.is_empty() {
        return "空集合".into();
    }
    let points: Vec<String> = pieces.iter().filter_map(|p| if let Piece::Point(v) = p { Some(v.text()) } else { None }).collect();
    let tail = |n: usize| if n > SHOWN { ", …" } else { "" };
    if points.len() == pieces.len() {
        return format!("有限集合（{} 個: {}{}）", points.len(), points[..points.len().min(SHOWN)].join(", "), tail(points.len()));
    }
    let end = |e: &End, inf: &str| e.as_ref().map_or(inf.to_string(), |(v, _)| v.text());
    let texts: Vec<String> = pieces
        .iter()
        .take(SHOWN)
        .map(|p| match p {
            Piece::Point(v) => format!("{{{}}}", v.text()),
            Piece::Span { lo, hi } => format!(
                "{}{}, {}{}",
                if lo.as_ref().is_some_and(|e| !e.1) { '[' } else { '(' },
                end(lo, "−∞"),
                end(hi, "∞"),
                if hi.as_ref().is_some_and(|e| !e.1) { ']' } else { ')' }
            ),
        })
        .collect();
    format!("数直線の集合 {}{}", texts.join(" ∪ "), if pieces.len() > SHOWN { " ∪ …" } else { "" })
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

/// 1 次元の集合の積を、軸 x, y, z の上に描く
fn line_scene(row: &Row, factors: &[Tree], set: &SetE) -> Result<Scene, String> {
    factors.iter().try_for_each(steps::check)?;
    let mut s = Scene::new(match factors {
        [one] => describe(one),
        _ => {
            let counts: Vec<Vec<Piece>> = factors.iter().map(|f| f.pieces(None).0).collect();
            let finite = !factors.iter().any(Tree::whole) && counts.iter().flatten().all(|p| matches!(p, Piece::Point(_)));
            if finite {
                format!("有限集合（直積。{} 個）", counts.iter().map(Vec::len).product::<usize>())
            } else {
                "直積".into()
            }
        }
    });
    if let (SetE::Interval { .. }, [Tree::Span(Some(a), Some(b))], "空集合") = (set, factors, s.kind.as_str()) {
        // 説明の行数が変わらないように（「点｜区間」を押した前後で、下の行が動かない）、注でなく種類の文に入れる
        s.kind = format!("空集合（左の端 {} ≥ 右の端 {}）", a.0.text(), b.0.text());
    }
    if !row.draw {
        return Ok(s);
    }
    let px = pixel(row);
    // 因子ごとの、描くものの選び方（点の全部・区間 1 つずつ）と、含まない端
    let mut choices: Vec<Vec<(Slot, Vec<f64>)>> = Vec::new();
    let (mut dense, mut merged) = (false, false);
    for (k, reach) in reaches(row).into_iter().enumerate() {
        let Some(tree) = factors.get(k) else {
            choices.push(vec![(Slot::At(0.0), Vec::new())]);
            continue;
        };
        let (lo, hi) = match reach {
            Reach::Range(lo, hi) => (lo, hi),
            Reach::Slice(v) => (v, v),
        };
        let (pieces, thick) = tree.pieces(Some((lo, hi, px)));
        dense |= thick;
        let mut points: Vec<f64> = Vec::new();
        let mut options = Vec::new();
        for p in pieces {
            match p {
                Piece::Point(v) if (lo..=hi).contains(&v.v) => {
                    // 丸めると同じ点になる要素（2 と 2 + 10⁻¹⁸）は、1 回だけ描く
                    if points.last() == Some(&v.v) {
                        merged = true;
                    } else {
                        points.push(v.v);
                    }
                }
                Piece::Span { lo: a, hi: b } => {
                    let ends: Vec<(f64, bool)> = a.iter().chain(&b).map(|(v, open)| (v.v, *open)).filter(|(v, _)| (lo..=hi).contains(v)).collect();
                    let (from, to) = (a.as_ref().map_or(lo, |e| e.0.v.max(lo)), b.as_ref().map_or(hi, |e| e.0.v.min(hi)));
                    let holes = ends.iter().filter(|e| e.1).map(|e| e.0).collect();
                    if from < to {
                        options.push((Slot::Span { lo: from, hi: to, ends }, holes));
                    } else if from == to && !ends.iter().any(|e| e.1) {
                        points.push(from);
                    }
                }
                _ => {}
            }
        }
        if let Reach::Slice(v) = reach {
            if points.is_empty() {
                s.note(format!("2D 表示の切り口 {} = {} には、この集合の点がありません", ["x", "y", "z"][k], number_text(v)));
                return Ok(s);
            }
            choices.push(vec![(Slot::At(v), Vec::new())]);
            continue;
        }
        if !points.is_empty() {
            let span = (points[0], points[points.len() - 1]);
            options.push((Slot::List { values: points, rational: false, span, ends: Vec::new() }, Vec::new()));
        }
        choices.push(options);
    }
    if choices.iter().any(Vec::is_empty) {
        if !factors.iter().any(|f| !f.whole() && f.pieces(None).0.is_empty()) {
            s.note("表示範囲には、この集合の点がありません");
        }
        return Ok(s);
    }
    let mut holes: Vec<P3> = Vec::new();
    let look = Look { fill: Role::Aux, line: Role::Main, name: String::new(), ends: true };
    let total: usize = choices.iter().map(Vec::len).product();
    for mut k in 0..total {
        let mut slots = Vec::new();
        // 軸ごとの、○ を置く値（線の軸は含まない端、ほかは並んだ値）
        let mut marks: Vec<&[f64]> = Vec::new();
        for c in &choices {
            let (slot, open) = &c[k % c.len()];
            k /= c.len();
            slots.push(slot.clone());
            marks.push(match slot {
                Slot::Span { .. } => open,
                Slot::List { values, .. } => values,
                Slot::At(v) => std::slice::from_ref(v),
            });
        }
        if slots.iter().filter(|s| matches!(s, Slot::Span { .. })).count() == 1 {
            // 線の端は、含まない端の ○ だけ（含む端には印を付けない。{x | 0 ≤ x ≤ 1} の図と同じ）
            for x in marks[0] {
                for y in marks[1] {
                    holes.extend(marks[2].iter().map(|z| [*x, *y, *z]));
                }
            }
            for slot in &mut slots {
                if let Slot::Span { ends, .. } = slot {
                    ends.clear();
                }
            }
        }
        paint(row, &mut s, &slots, px, &look);
    }
    holes.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    holes.dedup();
    if !holes.is_empty() {
        let placed: Vec<P3> = holes.iter().map(|p| row.place(p)).collect();
        s.point(Layer::new(Role::Open, &placed));
    }
    if merged {
        s.note("近すぎる要素は、図では 1 つの点に重なっています");
    }
    if dense {
        let what = if factors.iter().any(steps::has) { "点" } else { "整数" };
        s.note(format!("{what}の間隔が画面より細かいので、1 つずつ描く代わりに線で描きました（拡大すると分かれます）"));
    }
    Ok(s)
}

/// 成分 2 つか 3 つの点を並べた有限集合の点（要素ごと。同じ点は 1 つ）
fn tuples(row: &Row, set: &SetE) -> Option<Vec<Vec<Value>>> {
    let mut out: Vec<Vec<Value>> = Vec::new();
    let mut add = |p: Vec<Value>| {
        if !out.iter().any(|q| q.len() == p.len() && q.iter().zip(&p).all(|(a, b)| a.cmp(b) == Ordering::Equal)) {
            out.push(p);
        }
    };
    if let SetE::Finite(items) = set {
        // 数の並びは、点の集合ではない（1 つ目だけ見て返す）
        if row.expanded(items.first()?).ok()?.len() == 1 {
            return None;
        }
        for item in items {
            let parts = row.expanded(item).ok()?;
            add(parts.iter().map(|e| Value::of(row, e)).collect::<Option<_>>()?);
        }
    } else {
        // 2 つ以上の点の集合の ∪・∩・∖
        if !matches!(set, SetE::Union(..) | SetE::Inter(..) | SetE::Diff(..)) {
            return None;
        }
        for p in crate::relation::enumerate(set, row.params)? {
            add(p.into_iter().map(|v| Value { v, exact: None }).collect());
        }
    }
    let k = out.first()?.len();
    ((2..=3).contains(&k) && out.iter().all(|p| p.len() == k)).then_some(out)
}

fn point_scene(row: &Row, points: &[Vec<Value>]) -> Scene {
    let text = |p: &Vec<Value>| format!("({})", p.iter().map(Value::text).collect::<Vec<_>>().join(", "));
    let shown = points.iter().take(SHOWN).map(text).collect::<Vec<_>>().join(", ");
    let mut s = Scene::new(format!("有限集合（{} 個: {shown}{}）", points.len(), if points.len() > SHOWN { ", …" } else { "" }));
    if row.draw {
        let slices: Vec<(usize, f64)> = reaches(row).into_iter().enumerate().filter_map(|(k, r)| if let Reach::Slice(v) = r { Some((k, v)) } else { None }).collect();
        let at: Vec<P3> = points.iter().map(|p| [0, 1, 2].map(|k| p.get(k).map_or(0.0, |v| v.v))).collect();
        let on: Vec<P3> = at.iter().filter(|p| slices.iter().all(|(k, v)| p[*k] == *v)).map(|p| row.place(p)).collect();
        if on.len() < at.len() {
            s.note(format!("2D 表示では、切り口の上の {} 個だけ", on.len()));
        }
        if !on.is_empty() {
            s.point(Layer::new(Role::Main, &on));
        }
    }
    s
}

// ---------------------------------------------------------------------------
// 要素ごとの計算 A + 1
// ---------------------------------------------------------------------------

/// 式の中の集合 1 つ
struct Used {
    /// 集合の文（`A`・`⦃1,2⦄`）と、`body` の中の始まり・終わり（バイト）
    text: String,
    from: usize,
    to: usize,
}

/// 式 `body` に出てくる集合（`is_set` の名前と、書いた波括弧）
fn sets_in(body: &str, written: &[(usize, usize)], is_set: &dyn Fn(&str) -> bool) -> Option<Vec<Used>> {
    let mut out: Vec<Used> = written.iter().map(|&(a, b)| Used { text: body[a..b].into(), from: a, to: b }).collect();
    let toks = crate::parser::tokenize(body).ok()?;
    let bytes: Vec<usize> = body.char_indices().map(|(b, _)| b).chain([body.len()]).collect();
    for (k, t) in toks.iter().enumerate() {
        let Tok::Var(n) = &t.tok else { continue };
        let (from, to) = (*bytes.get(t.pos)?, *bytes.get(toks.get(k + 1)?.pos)?);
        if written.iter().any(|&(a, b)| (a..b).contains(&from)) || !is_set(n) {
            continue;
        }
        let text = body[from..to].trim_end();
        out.push(Used { text: text.into(), from, to: from + text.len() });
    }
    Some(out)
}

/// 式の中の集合を変数に替えた文と、その変数（式に無い文字）
fn opened(body: &str, u: &Used) -> Option<(String, &'static str)> {
    let used: Vec<String> = crate::parser::tokenize(body).ok()?.into_iter().filter_map(|t| if let Tok::Var(v) = t.tok { Some(v) } else { None }).collect();
    let var = ["t", "u", "v", "s", "p", "q", "k", "m", "n"].into_iter().find(|v| !used.iter().any(|n| n == v))?;
    Some((format!("{} {var} {}", &body[..u.from], &body[u.to..]), var))
}

/// |A| のように、集合そのものの大きさを聞いている所があるか
fn measured(e: &Expr, var: &str) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x: &Expr| {
        let whole = |args: &[Expr]| matches!(args, [Expr::Var(v)] if v == var);
        if matches!(x, Expr::Call(crate::functions::Func::Abs, a) if whole(a)) || matches!(x, Expr::Op { op, args } if op == "norm" && whole(args)) {
            found.set(true);
        }
        None
    });
    found.get()
}

/// 集合が、測度の名前の引数か（`{lambda}(A)`・`m(A)`。変数に替えると積 `{lambda}·(t)` に見えるので、文で見る）
fn sized(body: &str, u: &Used, known: &Known) -> bool {
    let Some(head) = body[..u.from].trim_end().strip_suffix('(').filter(|_| body[u.to..].trim_start().starts_with(')')) else { return false };
    let name: String = head.trim_end().chars().rev().take_while(|c| c.is_alphanumeric() || matches!(c, '{' | '}')).collect::<Vec<_>>().into_iter().rev().collect();
    let name = super::unwritten(&name);
    crate::parser::notation::MEASURE_NAMES.contains(&name.as_str()) && !known.params.contains_key(&name)
}

/// 集合が、数の計算の中だけにあるか。集合を引数に取る命令（sup S・Σ_{n ∈ S}・mean(S)）は、要素ごとの計算ではない
fn arithmetic(e: &Expr, var: &str) -> bool {
    let all = |items: &[Expr]| items.iter().all(|x| arithmetic(x, var));
    !e.uses_var(var)
        || match e {
            Expr::Var(_) => true,
            Expr::Neg(a) => arithmetic(a, var),
            Expr::Bin(_, a, b) => arithmetic(a, var) && arithmetic(b, var),
            Expr::Call(_, args) | Expr::Tuple(args) | Expr::Apply { args, .. } => all(args),
            Expr::Op { op, args } => matches!(op.as_str(), "dot" | "cross" | "norm") && all(args),
            _ => false,
        }
}

/// 要素ごとの計算の行 `A+1`・`2A`・`⦃1,2,3⦄+1`・`B=A+1`: 式に集合がちょうど 1 つあるとき、像 {式 | t ∈ A}
fn each(row: &Row, name: Option<String>, head: &str, body: &str, written: &[(usize, usize)]) -> Result<Shaped, String> {
    let stop = || if written.is_empty() { Ok(Shaped::No) } else { Err(GUIDE.to_string()) };
    let defs = crate::expand::current_defs();
    if written.is_empty() && !defs.views.iter().any(|c| c.label == LABEL) && defs.is_empty() {
        return Ok(Shaped::No);
    }
    let is_set = |n: &str| !row.params.contains_key(n) && matches!(defs.get(n), Some(crate::expand::Def::Set(_)));
    let Some(used) = sets_in(body, written, &is_set) else { return stop() };
    let [one] = used.as_slice() else { return stop() };
    let names = crate::expand::names();
    let Ok(set) = crate::parser::parse_set(&one.text, &names) else { return stop() };
    let Some((text, var)) = opened(body, one) else { return stop() };
    let Ok(e) = crate::parser::parse_with(&text, &names) else { return stop() };
    let resolved = open_builder(&set);
    // 1 要素の集合の名前は、式の位置では数（`A = {2}` の A + 1 は 3。値の行のまま）
    let single = written.is_empty() && matches!(&resolved, SetE::Finite(v) if v.len() == 1);
    // 座標を使う式（y = Ax の右辺など）は、点の集合にならない
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    if single || vars.iter().any(|v| v != var && (crate::equation::coord_index(v).is_some() || crate::equation::is_param_var(v))) {
        return stop();
    }
    if !e.uses_var(var) || !arithmetic(&e, var) {
        return stop();
    }
    if measured(&e, var) {
        let new = !written.is_empty() || matches!(&set, SetE::Named(n) if defs.views.get(n).is_some_and(|c| c.label == LABEL));
        return if new { Err(SIZE.into()) } else { Ok(Shaped::No) };
    }
    let Some(items) = elements(row, &resolved) else {
        // 区間・ℤ・条件で書いた集合は、今までの像集合の道で
        return Ok(match crate::logic::arity(&resolved, &crate::expand::set_def) {
            Ok(1) => Shaped::Rewrite(format!("{head}⦃{text}∣{var}∈{}⦄", one.text)),
            _ => Shaped::No,
        });
    };
    let mut results: Vec<Vec<Value>> = Vec::new();
    let mut lost = 0;
    for item in &items {
        let scalar = !matches!(item, Expr::Tuple(_));
        let parts = row.expanded(&e.substitute(&|v: &str| (v == var).then(|| item.clone()))).map_err(|err| if scalar { GUIDE.to_string() } else { err })?;
        if scalar && parts.len() != 1 || parts.iter().any(|p| matches!(p, Expr::List(..) | Expr::Matrix { .. })) {
            return Err(GUIDE.into());
        }
        // 決めていない名前の誤りは、その名前のまま出す
        for p in &parts {
            row.compile(p, &[])?;
        }
        match parts.iter().map(|p| Value::of(row, p)).collect::<Option<Vec<_>>>() {
            Some(p) => results.push(p),
            None => lost += 1,
        }
    }
    let k = results.first().map_or(1, Vec::len);
    if k > 3 || results.iter().any(|p| p.len() != k) {
        return stop();
    }
    let mut s = if k == 1 {
        let tree = Tree::Items(results.into_iter().flatten().collect());
        line_scene(row, &[tree], &SetE::Empty)?
    } else {
        let mut points: Vec<Vec<Value>> = Vec::new();
        for p in results {
            if !points.iter().any(|q| q.iter().zip(&p).all(|(a, b)| a.cmp(b) == Ordering::Equal)) {
                points.push(p);
            }
        }
        point_scene(row, &points)
    };
    s.note("要素ごとの計算");
    if lost > 0 {
        s.note(format!("値の無い要素 {lost} 個を除いた"));
    }
    Ok(Shaped::Scene(finish(name, s)))
}

/// 有限集合の要素の式（区間・ℤ があれば None）
fn elements(row: &Row, set: &SetE) -> Option<Vec<Expr>> {
    if let SetE::Finite(items) = set {
        return items
            .iter()
            .map(|e| {
                let mut parts = row.expanded(e).ok()?;
                Some(if parts.len() == 1 { parts.remove(0) } else { Expr::Tuple(parts) })
            })
            .collect();
    }
    if let Some(tree) = Tree::of(row, set, 0).filter(|t| !t.whole()) {
        let number = |v: &Value| match &v.exact {
            // 1/3 は、丸める前の値のまま計算できるように分数で
            Some(q) if v.v.fract() != 0.0 => (2..=1000)
                .find(|d| Rat::new((v.v * f64::from(*d)).round() as i128, i128::from(*d)).as_ref() == Some(q))
                .map_or(Expr::Num(v.v), |d| Expr::Bin(BinOp::Div, Box::new(Expr::Num((v.v * f64::from(d)).round())), Box::new(Expr::Num(f64::from(d))))),
            _ => Expr::Num(v.v),
        };
        return tree.pieces(None).0.iter().map(|p| if let Piece::Point(v) = p { Some(number(v)) } else { None }).collect();
    }
    let points = crate::relation::enumerate(set, row.params)?;
    Some(points.into_iter().map(|p| Expr::Tuple(p.into_iter().map(Expr::Num).collect())).collect())
}

// ---------------------------------------------------------------------------
// 新しい定義の行
// ---------------------------------------------------------------------------

/// 引き受けた定義の中身
enum Held {
    /// 数 2 つの区間 [a, b]。式の位置では今までどおり並び [a, b]（`y = Ax`・`A_1`）
    Pair(Expr, Expr),
    /// 1 要素の集合 {2}。式の位置では数 2
    One(Expr),
    /// ほかの集合（波括弧の並びだけか）
    Many(bool),
}

/// 書いてある部分だけで分かる、集合の成分の数。まだ中身の分からない名前（`C∪[3,4]` の C）は、相手の側で決める
fn written_dims(s: &SetE) -> Option<usize> {
    match s {
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => written_dims(a).or_else(|| written_dims(b)),
        SetE::Complement(a) => written_dims(a),
        s => crate::logic::arity(s, &|_| None).ok(),
    }
}

/// 括弧の中が、集合の記号の無い区間の直積 `([0,1]×[0,2))` か。角括弧の無い `((1,2)×(3,4))` は、ベクトルの外積と同じ字なので数えない
fn boxed(right: &str) -> bool {
    let Some(inner) = right.strip_prefix('(').and_then(|r| r.strip_suffix(')')).filter(|r| r.contains('×') && r.contains(['[', ']'])) else { return false };
    matches!(crate::parser::parse_set(inner, &[]), Ok(SetE::Product(v)) if v.iter().all(|p| matches!(p, SetE::Interval { .. })))
}

/// ほかの行が、その名前を集合に決めているか（集合の記号のある行・それらの直積）
fn names_set(name: &str, known: &Known, depth: usize) -> bool {
    known.lines.iter().any(|l| {
        l.split_once('=').is_some_and(|(n, r)| {
            crate::expand::set_def_name(n) == name
                && (r.contains(|c| LOGIC_CHARS.contains(c)) && crate::parser::parse_formula(r.trim(), &[]).is_ok_and(|f| crate::logic::as_set(&f).is_some())
                    || depth > 0 && crate::expand::product_of_sets(r, &[], &|m| m != name && names_set(m, known, depth - 1)).is_some())
        })
    })
}

/// 新しい行の印のある定義の行（`A=(⦃1,2,3⦄)`・`A=⦃x∣x∈([0,1])⦄`。`latex.ts` の `latexToSetText`）と、それを使う要素ごとの計算の定義 `B=A+1`
pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    let (left, right) = line.split_once('=')?;
    let right = right.trim();
    // 全部の行で呼ばれるので、字の並びで早く返す
    let form = right.starts_with("(") && right.ends_with(')') && (right.contains(|c| LOGIC_CHARS.contains(c)) || boxed(right)) || right.starts_with("⦃x∣x∈(") && right.ends_with(")⦄");
    let uses = !known.claims.is_empty() && !right.contains(|c| LOGIC_CHARS.contains(c));
    if !form && !uses {
        return None;
    }
    let name = crate::expand::set_def_name(left);
    if !crate::expand::set_name_form(&name) || !crate::expand::definable(&name) || known.params.contains_key(&name) || outside(right, &RELATIONS) {
        return None;
    }
    let mut c = Claim::new(LABEL, line, &[&name]);
    c.value = Some(value);
    if form {
        let inner = right.strip_prefix("⦃x∣x∈").and_then(|r| r.strip_suffix('⦄')).unwrap_or(right);
        // 括弧が全体を 1 組でくくるときだけ（`(A∪B)∩(C∪D)` は今までの道）
        let inner = inner.strip_prefix('(').filter(|r| close(r) == Some(r.len() - 1)).map(|r| &r[..r.len() - 1])?;
        let set = crate::parser::parse_set(inner, &[]).ok();
        // 中で集合を使うだけの数 I=(∫_{⦃…⦄} x dλ+λ(⦃…⦄)) は、集合でない
        if set.is_none() && crate::parser::parse(inner).is_ok() {
            return None;
        }
        // 区間で始まる集合・直積は、集合の定義の行の書き方 {点 | 点 ∈ …} にする
        let plain = crate::parser::parse_formula(right, &[]).is_ok_and(|f| crate::logic::as_set(&f).is_some());
        let dims = if plain { None } else { set.as_ref().and_then(written_dims).filter(|k| (1..=9).contains(k)) };
        c.instead = Some(match dims {
            Some(1) => format!("{left}=⦃x∣x∈({inner})⦄"),
            Some(k @ 2..=3) => format!("{left}=⦃{0})∣{0})∈{inner}⦄", &"(x,y,z"[..2 * k]),
            Some(k) => {
                // 右辺に出てこない 1 文字の名前で
                let letters: Vec<String> = ('a'..='z').filter(|c| !matches!(c, 'e' | 'i') && !inner.contains(*c)).take(k).map(String::from).collect();
                if letters.len() < k {
                    return None;
                }
                let point = letters.join(",");
                format!("{left}=⦃({point})∣({point})∈{inner}⦄")
            }
            None => line.into(),
        });
        c.data = Some(Rc::new(match set {
            Some(SetE::Interval { lo, hi, lo_open: false, hi_open: false }) if lo.infinity_sign().is_none() && hi.infinity_sign().is_none() => Held::Pair(lo, hi),
            Some(SetE::Finite(mut v)) if v.len() == 1 && !matches!(v[0], Expr::Tuple(_)) => Held::One(v.remove(0)),
            s => Held::Many(matches!(s, Some(SetE::Finite(_)))),
        }));
        return Some(c);
    }
    // 閉包 `B=conj(A)`・内部 `B=A^(°)` は、要素ごとの計算ではない（文書 26 の SN22）
    if right.contains("conj") || right.contains('°') {
        let topological = |s: &SetE| matches!(s, SetE::Closure(_) | SetE::Interior(_) | SetE::Boundary(_) | SetE::Exterior(_));
        if crate::parser::parse_set(right, &[]).is_ok_and(|s| topological(&s)) {
            return None;
        }
    }
    // 集合どうしの直積 `P=A×Q`・`B=A×[0,1]`（ベクトルとの外積 `A×v` は要素ごと）は、集合の定義（expand.rs）
    if crate::expand::product_of_sets(right, &[], &|n| n != name && names_set(n, known, 6)).is_some() {
        return None;
    }
    let is_set = |n: &str| known.claims.get(n).is_some_and(|c| c.label == LABEL && matches!(c.data.as_ref().and_then(|d| d.downcast_ref::<Held>()), Some(Held::Many(_) | Held::Pair(..))));
    let used = sets_in(right, &[], &is_set)?;
    let [one] = used.as_slice() else { return None };
    // 補集合 `B=A^(c)`
    if right.strip_suffix("^(c)").map(str::trim) == Some(&one.text) {
        c.instead = Some(format!("{left}={}ᶜ", one.text));
        c.data = Some(Rc::new(Held::Many(false)));
        return Some(c);
    }
    let (text, var) = opened(right, one)?;
    let coordinate = |v: &String| crate::equation::coord_index(v).is_some() || crate::equation::is_param_var(v);
    // 集合を引数に取る命令（制限 `nu=@restrict(mu,A)`・大きさ `k={lambda}(A)`）は、要素ごとの計算ではない
    let inside = crate::parser::parse_with(&text, &known.claims.parser_names()).ok()?;
    if !inside.uses_var(var) || !arithmetic(&inside, var) || sized(right, one, known) {
        return None;
    }
    let mut vars = Vec::new();
    crate::parser::parse_with(right, &[]).ok()?.collect_vars(&mut vars);
    // ほかの名前も、引き受けていない集合の定義 `B=⦃x∣x∈⦃0,2⦄⦄` なら、集合の計算 A+B（views/setmath.rs）
    let braces = |v: &String| known.lines.iter().any(|l| l.split_once('=').is_some_and(|(n, r)| r.trim_start().starts_with('⦃') && crate::expand::set_def_name(n) == *v));
    if vars.iter().any(|v| *v != one.text && braces(v)) {
        return None;
    }
    // 名前だけの `B=A` は集合の別名、座標を使う式は式の定義
    if one.text == right || vars.iter().any(coordinate) {
        return None;
    }
    c.instead = Some(format!("{left}=⦃{text}∣{var}∈{}⦄", one.text));
    c.data = Some(Rc::new(Held::Many(false)));
    Some(c)
}

/// 引き受けた集合の名前の、式の中での値
fn value(x: &mut Expander, c: &Claim, u: &Use) -> Result<Option<Val>, String> {
    let held = c.data.as_ref().and_then(|d| d.downcast_ref::<Held>());
    match held {
        Some(Held::One(e)) if u.index.is_none() && u.args.is_empty() => x.val(e).map(Some),
        Some(Held::Pair(a, b)) if u.args.is_empty() => {
            let items = vec![a.clone(), b.clone()];
            match u.index {
                None => x.val(&Expr::list(items)).map(Some),
                Some(Expr::Num(k)) if *k == 1.0 || *k == 2.0 => x.val(&items[*k as usize - 1]).map(Some),
                Some(_) => Err(format!("{} は 2 個の並びなので、番号は 1 か 2 です", u.name)),
            }
        }
        _ => {
            let guide = if matches!(held, Some(Held::Many(true) | Held::One(_))) { format!("。{GUIDE}") } else { String::new() };
            Err(format!("集合 {0} は式の中では使えません（x ∈ {0} や、{0} だけの行で使ってください）{guide}", u.name))
        }
    }
}
