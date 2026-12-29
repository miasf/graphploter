//! 群で割った商の行（文書 27 の NQ2）: ℝ/Lℤ は周の長さ L の円、ℝ²/Λ・ℂ/(ℤ+τℤ) はトーラス、1 方向だけで割れば円柱、ℤ/nℤ は円周の上の n 点、
//! ℤ²/Λ・ℤ/m×ℤ/n はトーラスの上の点。類 `[a]_(ℝ/ℤ)` と、2 つの類の比べ `[a]_(ℝ/ℤ)=[b]_(ℝ/ℤ)`。
//!
//! - 届く文（`latex.ts` の `quotientRow`）: `ℝ/2ℤ`・`ℝ^(2)/ℤ^(2)`・`ℝ^(2)/(ℤ×⦃0⦄)`・`ℂ/(ℤ+ tau ℤ)`・`ℝ^(2)/⟨(1,0),(0,1)⟩`・`ℤ/4ℤ×ℤ/5ℤ`・`T=ℝ/ℤ`・
//!   `[1/4]_(ℝ/ℤ)`・`@class(1/4,T)`。分数の形 `((ℝ)/(ℤ))`（入力欄で / を打つとこうなる）も同じ
//! - 全部を「軸の並び X（ℝ・ℤ・ℚ）と、格子 Λ の基底 1〜2 本」にそろえる（[`Quot`]）。点は基底の座標 $(s, t)$ で持ち、見方（[`View`]）が場所にする
//! - **同じ類かは、元の値で決める**: 数は厳密値の道の式（分数・π・根号）にして、$B^{-1}(p-q)$ が整数かを見る（[`Quot::same`]）。画面の近さは使わない。
//!   厳密に計算できない数だけは小数で比べ、そう書く
//! - 絵の座標・平らな距離・整数の格子は `fieldnum::lattice`
//! - ⚙: `view`（`domain`・`cover`。無ければ貼った形）・`a`（強調する点）・`step`（ℤ/nℤ の +k の矢印）・`q`（ℚ の分母の上限）。
//!   類の行には、画面が同じ図の商の行の見方を `follow`（`glued,domain`）で送る
//! - 同一視で割った商（辺の貼り合わせ・x ∼ −x・∂D^2 を 1 点に）と、S^n・D^n の行（NQ3）は、読むのが `quotient/identify.rs`、
//!   貼る途中の形が `quotient/shapes.rs`、絵が `quotient/glued.rs`。類の点をつまんで動かす所は `quotient/moves.rs`、平らな距離と最短の道
//!   `d([p]_X,[q]_X)` は `quotient/far.rs`、商の上の曲線 `[(t,kt)]_X` は `quotient/trace.rs`（NQ4）
//! - 割る側が詰まった商（ℝ/ℚ。NQ5）は `quotient/dense.rs`
//! - 関係 $\sim$ の類どうしの等しさ $[(1,3)]=[(2,4)]$（文書 34 の NS6）は `quotient/classes.rs`、数列どうしの関係は `quotient/sequences.rs`
//! - 有限集合の商 $A/R$（文書 36 の RG4）は `quotient/finite.rs`、整数の台を関係で割った商 $\mathbb Z/{\sim}$ は `quotient/integers.rs`
//! - 商の元としての類 $[a]\in X/{\sim}$（文書 42 の ST7）は `quotient/members.rs`
//! - 商の写像・商の上の写像 $\bar f([x])=f(x)$（文書 42 の ST7）は `quotient/descents.rs`
//! - 式の一覧を見て、ほかの段より先に開く行（商の間の写像・位数・$\mathbb C$ の商・射影直線・組から作る数・生成。担当 nq1）は `quotient/sheet.rs`
//! - 多項式の剰余環 $\mathbb R[X]/(X^2+1)$（文書 34 の NS7）は `quotient/ring.rs`

use std::f64::consts::{PI, TAU};
use std::rc::Rc;

use fieldnum::lattice::{self, wrap, V2};

use super::numbers::{fractions, letters};
use super::table::number_text;
use super::{split_args, split_outside, unwritten, Claim, Known, Row, Shaped};
use crate::exact::algebraic::of_term;
use crate::exact::num::{rat_of_literal, Int, Nat, Rat};
use crate::exact::term::{add, div, mul, neg, re_im, split_coeff, sub, Atom, Term};
use crate::exact::{ball, convert_source_with};
use crate::scene::{Act, Action, Arrow, Frames, Label, Layer, Palette, Part, Role, Scene, Target, Track, BREAK, P3};

/// 同一視の商の、曲面の分類（区間の両端をつないだ円なら Some(None)）。形が決まらなければ None
pub(crate) fn surface_of(text: &str, params: &crate::eval::Params) -> Option<Option<crate::topology::Glued>> {
    let sewn = identify::read(text)?.ok()?;
    let (space, settings) = (crate::equation::Space::standard(), super::Settings::default());
    let row = Row { source: text, params, space: &space, view: [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], flat: true, coarse: false, draw: false, settings: &settings };
    let identify::Found::Glue(g) = identify::Glue::new(&row, &sewn).ok()? else { return None };
    if matches!(g.kind, identify::Kind::Ring) {
        return Some(None);
    }
    g.surface().map(Some)
}

mod classes;
pub(super) mod dense;
mod far;
pub(super) mod finite;
mod glued;
mod groups;
mod identify;
pub(crate) mod integers;
pub(super) mod descents;
pub(super) mod members;
mod moves;
mod ring;
mod sequences;
mod shapes;
pub(crate) mod sheet;
mod trace;

pub use moves::answer;
pub(crate) use descents::PROJECTION;
pub(crate) use finite::FINITE;
pub(crate) use integers::{carrier as integer_carrier, inline as inline_relation};

/// はり合わせの宣言の行 `{gluing}(X/((0,t)∼(1,1-t)))` の頭（`textbook/gluings.rs` が作る）
pub(crate) const GLUING: &str = "{gluing}(";

/// 関係が同値関係か・対称律と推移律が成り立つか（示せたときだけ真、反例があるときだけ偽。[`classes::lawful`]）
pub(crate) fn lawful(r: &crate::relation::Relation, params: &crate::eval::Params) -> (Option<bool>, Option<bool>) {
    let l = classes::lawful(r, params);
    (l.whole, l.partial)
}

/// 画面に書く文
pub(crate) fn shown(text: &str) -> String {
    crate::generic::atoms::shown(&pretty(text))
}

/// 貼る動きのコマの数（スライダーで計算し直しても同じ数。変えると、進み具合が戻る）
const FRAMES: usize = 49;
/// トーラスの大きさ（ℝ³ の中では長さを保てないので、見やすい大きさに決める）: 真ん中の輪と管の半径・平らなときの長い辺
const RING: f64 = 2.2;
const TUBE: f64 = 0.8;
const SHEET: f64 = 5.0;
/// ▶ を付ける点の数（これより多いと、コマの全部の数が大きくなりすぎる）
const MOVING: usize = 20_000;
/// 類ごとに違う色を付けられる数（番号の色の表より少なく）
const COLORS: i128 = 8;
/// 番号の字を書く点の数
const NUMBERED: i128 = 40;
/// 数 1 つの厳密値に使う仕事の量
const WORK: u64 = 300_000;

// ---------------------------------------------------------------------------
// 行を読む（値は求めない）
// ---------------------------------------------------------------------------

/// 積の因子 1 つ: 左の集合の軸（ℝ・ℤ・ℚ・ℂ・ℕ）と、割る側の文
#[derive(Debug, Clone, PartialEq)]
struct Factor {
    left: Vec<char>,
    right: Option<String>,
}

/// 商の書き方（`ℝ^(2)/ℤ^(2)`・`ℤ/4ℤ×ℤ/5ℤ`）
#[derive(Debug, Clone, PartialEq)]
struct Written {
    text: String,
    factors: Vec<Factor>,
}

/// 行の形
#[derive(Debug, Clone, PartialEq)]
enum Line {
    Space(Quotient),
    /// 類の点の文（1 つか、`=` で比べる 2 つ）
    Class(Vec<(String, Quotient)>),
    /// 2 つの類の平らな距離 `d([p]_X,[q]_X)`
    Far(Vec<(String, Quotient)>),
}

/// 商の書き方: 群で割った商か、同一視で割った商（読めない同一視は、その理由）
#[derive(Debug, Clone, PartialEq)]
enum Quotient {
    Group(Written),
    Sewn(Box<Result<identify::Sewn, String>>),
}

fn quotient(text: &str) -> Option<Quotient> {
    identify::read(text).map(|s| Quotient::Sewn(Box::new(s))).or_else(|| written(text).map(Quotient::Group))
}

/// 全体が 1 組の括弧なら、その中身
fn unwrapped(text: &str) -> Option<&str> {
    let t = text.trim();
    let inner = t.strip_prefix('(')?.strip_suffix(')')?;
    // `(a)/(b)` は 1 組ではない
    split_outside(inner, '\u{0}').map(|_| inner.trim())
}

/// 冪 `X^(n)` の X と n
fn powered(text: &str) -> (&str, usize) {
    let found = text.strip_suffix(')').and_then(|t| t.rsplit_once("^(")).and_then(|(base, n)| Some((base.trim(), n.trim().parse::<usize>().ok()?)));
    match found {
        Some((base, n)) if n >= 1 && split_outside(base, '×').is_some() => (base, n),
        _ => (text, 1),
    }
}

fn factors(text: &str, out: &mut Vec<Factor>) -> Option<()> {
    for part in split_outside(text, '×')? {
        let sides = split_outside(&part.text, '/')?;
        let [first, second, ..] = sides.as_slice() else {
            // 割っていない因子（ℝ/ℤ×ℝ）か、括弧でくくった商と、その冪
            if let Some(left) = letters(&part.text) {
                out.push(Factor { left, right: None });
                continue;
            }
            let (base, n) = powered(&part.text);
            let inner = unwrapped(base)?;
            for _ in 0..n.min(4) {
                factors(inner, out)?;
            }
            continue;
        };
        let left = letters(&first.text)?;
        let right: String = part.text.chars().skip(second.at).collect();
        out.push(Factor { left, right: Some(right.trim().into()) });
    }
    Some(())
}

/// 左が数の集合の商か（全部の行で呼ばれるので、字の並びで早く返す）
fn written(text: &str) -> Option<Written> {
    if !text.contains('/') || !text.contains(['ℝ', 'ℤ', 'ℚ', 'ℂ', 'ℕ']) || text.contains(['∈', '∣', '=', '<', '>', '≤', '≥']) {
        return None;
    }
    let mut text = text.trim();
    // 分数の形 ((ℝ)/(ℤ))
    while let Some(inner) = unwrapped(text) {
        text = inner;
    }
    let mut list = Vec::new();
    factors(text, &mut list)?;
    list.iter().any(|f| f.right.is_some()).then(|| Written { text: text.into(), factors: list })
}

/// 行の初めの類 `[a]_(X)` と、残りの文
fn class_head(text: &str) -> Option<(String, Quotient, &str)> {
    let mut depth = 0;
    let end = text.char_indices().find(|(_, c)| {
        depth += match c {
            '[' | '(' => 1,
            ']' | ')' => -1,
            _ => 0,
        };
        depth == 0
    })?;
    let body = text.strip_prefix('[')?.get(..end.0.checked_sub(1)?)?;
    let rest = text[end.0 + 1..].trim_start().strip_prefix("_(")?;
    let mut depth = 1;
    let close = rest.char_indices().find(|(_, c)| {
        depth += match c {
            '(' => 1,
            ')' => -1,
            _ => 0,
        };
        depth == 0
    })?;
    Some((body.trim().into(), quotient(&rest[..close.0])?, rest[close.0 + 1..].trim()))
}

fn line(text: &str) -> Option<Line> {
    if text.starts_with('[') && text.contains("]_(") {
        let (a, space, rest) = class_head(text)?;
        if rest.is_empty() {
            return Some(Line::Class(vec![(a, space)]));
        }
        let (b, other, rest) = class_head(rest.strip_prefix(['=', '≠', '∼'])?.trim())?;
        return rest.is_empty().then(|| Line::Class(vec![(a, space), (b, other)]));
    }
    quotient(text).map(Line::Space)
}

/// 定義の行 `T=ℝ/ℤ` の名前と右辺
fn definition(text: &str) -> Option<(String, Quotient)> {
    let (left, right) = text.split_once('=')?;
    if !right.contains('/') {
        return None;
    }
    let name = crate::expand::set_def_name(left);
    (crate::expand::definable(&name) && name.chars().all(char::is_alphanumeric)).then_some(())?;
    quotient(right.trim()).map(|w| (name, w))
}

/// 名前つきの商 `T=ℝ/ℤ` を引き受ける（`T` の行と `[a]_T` に使う。式の中の値にはしない）
pub fn claim(text: &str, known: &Known) -> Option<Claim> {
    if let Some(c) = ring::claim(text, known) {
        return Some(c);
    }
    let (name, space) = definition(text)?;
    if known.params.contains_key(&name) {
        return None;
    }
    let mut c = Claim::new("商", text, &[&name]);
    c.data = Some(Rc::new(space));
    Some(c)
}

/// 名前つきの商
fn by_name(row: &Row, name: &str) -> Option<Quotient> {
    let name = unwritten(name);
    let defs = crate::expand::current_defs();
    let space = defs.views.get(&name)?.data.as_ref()?.downcast_ref::<Quotient>()?.clone();
    row.claim(&name);
    Some(space)
}

/// 群で割った商の書き方（ℝ/(x ∼ x+1) は ℝ/ℤ と同じ）。ほかの同一視の商なら誤り
fn group_of(row: &Row, space: &Quotient) -> Result<Written, String> {
    let sewn = match space {
        Quotient::Group(w) => return Ok(w.clone()),
        Quotient::Sewn(s) => s.as_ref().as_ref().map_err(String::clone)?,
    };
    match identify::Glue::new(row, sewn)? {
        identify::Found::Group(w) => Ok(w),
        identify::Found::Glue(g) => Err(format!("{} の平らな距離は、まだ求められません。群で割った商（ℝ/ℤ・ℝ^2/ℤ^2・ℝ^2/(ℤ×{{0}}) など）で書いてください", g.label)),
    }
}

/// 類の行・距離の行の、類の文と商
fn class_texts(row: &Row) -> Option<Vec<(String, Quotient)>> {
    match read_row(row)? {
        Line::Class(list) | Line::Far(list) => Some(list),
        Line::Space(_) => None,
    }
}

/// 行を読む（S^n・D^n の行と、読めない行は `None`）
fn read_row(row: &Row) -> Option<Line> {
    let text = row.source;
    if text.starts_with("d(") {
        return far::read(text, &|name| by_name(row, name)).filter(|_| !far::taken(row)).map(Line::Far);
    }
    let read = if text.contains('/') || text.starts_with('[') {
        line(text).or_else(|| definition(text).map(|d| Line::Space(d.1)))
    } else {
        None
    };
    read.or_else(|| {
        // 名前つきの商の類の比べ [a]_M = [b]_M・[a]_M ≠ [b]_M
        if let Some(((a, x), (b, y))) = named_pair(text) {
            return Some(Line::Class(vec![(a.into(), by_name(row, x)?), (b.into(), by_name(row, y)?)]));
        }
        let class = text.strip_prefix("@class(").and_then(|t| t.strip_suffix(')')).and_then(|t| t.rsplit_once(','));
        let name = class.map_or(text, |(_, name)| name);
        if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '}')) {
            return None;
        }
        let space = by_name(row, name)?;
        Some(match class {
            Some((a, _)) => Line::Class(vec![(a.trim().into(), space)]),
            None => Line::Space(space),
        })
    })
}

/// `@class(a,M)=@class(b,M)` の、点と名前
fn named_pair(text: &str) -> Option<((&str, &str), (&str, &str))> {
    let one = |t: &str| -> Option<usize> { super::set_of_sets::matching(t.strip_prefix("@class").filter(|r| r.starts_with('('))?).map(|e| e + "@class".len()) };
    let end = one(text)?;
    let rest = text[end + 1..].trim_start().strip_prefix(['=', '≠'])?.trim_start();
    let last = one(rest).filter(|e| e + 1 == rest.len())?;
    let (a, x) = text["@class(".len()..end].rsplit_once(',')?;
    let (b, y) = rest["@class(".len()..last].rsplit_once(',')?;
    let name = |n: &str| !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '}'));
    (name(x.trim()) && name(y.trim())).then_some(((a.trim(), x.trim()), (b.trim(), y.trim())))
}

/// 2 つの類の間の記号（`=`・`≠`・`∼`）
fn between(text: &str) -> char {
    let after = |end: usize| text[end..].trim_start().chars().next().filter(|c| "≠∼".contains(*c));
    let found = match class_head(text) {
        Some((_, _, rest)) => after(text.len() - rest.len()),
        None => text.strip_prefix("@class").and_then(super::set_of_sets::matching).and_then(|e| after("@class".len() + e + 1)),
    };
    found.unwrap_or('=')
}

/// ≠・∼ で書いた比べの答えに、真偽を付ける
fn judged(row: &Row, mut s: Shaped) -> Shaped {
    let sign = between(row.source);
    if let (Shaped::Scene(s), true) = (&mut s, sign != '=') {
        if s.kind.contains("同じ類（") || s.kind.contains("違う類（") {
            let truth = s.kind.contains("同じ類（") == (sign == '∼');
            s.kind = format!("{}: {}", if truth { "成り立つ（真）" } else { "成り立たない（偽）" }, s.kind);
        }
    }
    s
}

/// 商の行・類の行・その名前の行・距離の行
pub fn row(row: &Row) -> Result<Shaped, String> {
    // 関係 ∼ の類どうしの等しさ（群で割った商・名前つきの商の類は、下で）
    for read in [finite::row, ring::row, sequences::row, classes::row] {
        match read(row)? {
            Shaped::No => {}
            s => return Ok(s),
        }
    }
    let Some(read) = read_row(row) else {
        return glued::ball_row(row).map_or(Ok(Shaped::No), |ball| ball.map(Shaped::Scene));
    };
    // 割る側が詰まった商（ℝ/ℚ）
    if let Some(scene) = dense::row(row, &read) {
        return scene.map(Shaped::Scene).map(|s| judged(row, s));
    }
    let scene = match read {
        Line::Far(list) => far::far_row(row, &list),
        Line::Space(Quotient::Group(w)) => space_row(row, &w),
        Line::Space(Quotient::Sewn(w)) => glued::space_row(row, &(*w)?),
        Line::Class(list) => {
            let sewn = list.iter().filter_map(|(a, q)| if let Quotient::Sewn(s) = q { Some(s.as_ref().as_ref().map(|s| (a.as_str(), s))) } else { None });
            let sewn = sewn.collect::<Result<Vec<_>, _>>().map_err(String::clone)?;
            let group: Vec<(String, Written)> = list.iter().filter_map(|(a, q)| if let Quotient::Group(w) = q { Some((a.clone(), w.clone())) } else { None }).collect();
            match (sewn.is_empty(), group.is_empty()) {
                (true, _) => class_row(row, &group),
                (_, true) => glued::class_row(row, &sewn),
                _ => Err("違う商の類どうしは比べられません。下付きを同じ商にしてください".into()),
            }
        }
    };
    scene.map(Shaped::Scene).map(|s| judged(row, s))
}

/// 文の中の、同一視で割った商の類どうしの比べ `[p]_(X)∼[q]_(X)` を、真偽の決まった式に（行の全部が比べ 1 つなら None）
fn compared(row: &Row) -> Result<Option<String>, String> {
    let text = row.source;
    let (mut out, mut from) = (String::new(), 0);
    for (k, _) in text.match_indices('[') {
        if k < from {
            continue;
        }
        let one = || {
            let (p, x, rest) = class_head(&text[k..])?;
            let sign = rest.chars().next().filter(|c| "=≠∼".contains(*c))?;
            let (q, y, rest) = class_head(rest[sign.len_utf8()..].trim_start())?;
            Some((p, x, sign, q, y, text.len() - rest.len()))
        };
        let Some((p, x, sign, q, y, end)) = one() else { continue };
        if k == 0 && end >= text.len() {
            return Ok(None);
        }
        let (Quotient::Sewn(x), Quotient::Sewn(y)) = (x, y) else { continue };
        let (x, y) = ((*x)?, (*y)?);
        if x != y {
            return Err("違う商の類どうしは比べられません。下付きを同じ商にしてください".into());
        }
        let identify::Found::Glue(mut g) = identify::Glue::new(row, &x)? else { continue };
        let (a, b) = (g.point(row, &p)?, g.point(row, &q)?);
        out.push_str(&text[from..k]);
        out.push_str(if g.same(&a, &b) == (sign != '≠') { "(0=0)" } else { "(0=1)" });
        from = end;
    }
    out.push_str(&text[from..]);
    Ok((from > 0).then_some(out))
}

/// はり合わせの宣言の行
fn gluing(row: &Row) -> Option<Result<Shaped, String>> {
    let body = row.source.strip_prefix(GLUING)?.strip_suffix(')')?;
    let read = || {
        let sewn = identify::read(body).ok_or("はり合わせの行を読めません")??;
        identify::Glue::new(row, &sewn)?;
        let identify::Right::Items(items) = &sewn.right else { return Err("はり合わせの行を読めません".to_string()) };
        let list = items.iter().map(|[a, b]| format!("{} と {}", pretty(a), pretty(b))).collect::<Vec<_>>().join("、");
        Ok(Shaped::Scene(Scene::new(format!("はり合わせ: {} の点 {list} を同じ点にします（{}/∼ の ∼）", pretty(&sewn.set), pretty(&sewn.set)))))
    };
    Some(read())
}

// ---------------------------------------------------------------------------
// 数（元の値のまま）
// ---------------------------------------------------------------------------

/// 実部と虚部
type Pair = (Term, Term);

/// 小数で書いた（か、小数のスライダーを使った）文か。答えも小数で書く
fn decimal(row: &Row, text: &str) -> bool {
    let Ok(toks) = crate::parser::tokenize(text) else { return false };
    toks.iter().any(|t| match &t.tok {
        crate::parser::Tok::Num(v) => v.fract() != 0.0,
        crate::parser::Tok::Var(v) => row.params.get(v).is_some_and(|z| z.re.fract() != 0.0 || z.im.fract() != 0.0),
        _ => false,
    })
}

/// 式の文の値（組なら成分ごと）と、小数で代えたものがあるか
fn values(row: &Row, text: &str, what: &str) -> Result<(Vec<Pair>, bool), String> {
    let near: Vec<num_complex::Complex64> = row
        .exprs(text)?
        .iter()
        .map(|e| {
            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
            row.compile(e, &[])?.eval_batch(&[], &mut out);
            if out[0].is_finite() { Ok(out[0]) } else { Err(format!("{what}は、有限の数にしてください")) }
        })
        .collect::<Result<_, String>>()?;
    let exact = convert_source_with(text, row.params, WORK).0.ok().map(|c| match c.term {
        Term::Tuple(v) => v,
        t => vec![t],
    });
    let close = |a: f64, b: f64| (a - b).abs() <= 1e-6 * (1.0 + a.abs());
    let exact = exact
        .filter(|v| v.len() == near.len())
        .and_then(|v| v.iter().map(re_im).collect::<Option<Vec<Pair>>>())
        .filter(|v| v.iter().zip(&near).all(|((re, im), z)| close(float(re), z.re) && close(float(im), z.im)));
    if let Some(v) = exact {
        return Ok((v, false));
    }
    let literal = |v: f64| rat_of_literal(v).map(Term::Num).unwrap_or_else(Term::zero);
    Ok((near.iter().map(|z| (literal(z.re), literal(z.im))).collect(), true))
}

fn float(t: &Term) -> f64 {
    match t {
        Term::Num(q) => q.to_f64().value(),
        t => ball::value(t, 64).map_or(f64::NAN, |b| b.to_f64().0),
    }
}

fn zero(t: &Term) -> bool {
    t.is_zero() || (t.as_rat().is_none() && ball::is_zero(t, &mut Vec::new()).unwrap_or_else(|| float(t).abs() < 1e-9))
}

fn negative(t: &Term) -> bool {
    float(t) < 0.0
}

fn whole_term(v: f64) -> Term {
    rat_of_literal(v).map(Term::Num).unwrap_or_else(Term::zero)
}

/// 切り捨て $\lfloor t \rfloor$
fn floor(t: &Term) -> Term {
    if let Some(q) = t.as_rat() {
        return Term::Num(Rat::from(q.clone().floor()));
    }
    let v = float(t);
    let near = whole_term(v.round());
    if zero(&sub(t.clone(), near.clone())) { near } else { whole_term(v.floor()) }
}

/// 整数か
fn whole(t: &Term) -> bool {
    zero(&sub(t.clone(), floor(t)))
}

/// 整数の値（整数でなければ `None`、大きすぎても `None`）
fn int(t: &Term) -> Option<i128> {
    let v = float(t);
    (whole(t) && v.abs() < 9e15).then_some(v.round() as i128)
}

/// 有理数か（`Err` は、式の形から決められない）
fn rational(t: &Term) -> Result<Option<Rat>, ()> {
    if let Some(q) = t.as_rat() {
        return Ok(Some(q.clone()));
    }
    if let Some(q) = of_term(t) {
        return Ok(q.as_rational());
    }
    match split_coeff(t).1 {
        Term::Atom(Atom::Pi | Atom::E) => Ok(None),
        _ => Err(()),
    }
}

/// 画面に書く数（分数・π・根号のまま。小数で書いた数は小数で）
fn term_text(t: &Term, decimal: bool) -> String {
    let short = t.as_rat().filter(|_| decimal).and_then(crate::exact::latex::decimal_text).filter(|t| t.len() <= 12);
    if let Some(text) = short {
        return text.replace('-', "−");
    }
    // 10⁻²⁰
    if let Some(q) = t.as_rat().filter(|q| !q.is_zero()) {
        let (n, d) = (q.numerator().to_string(), q.denominator().to_string());
        if n.trim_start_matches('-') == "1" && d.len() > 5 && d[1..].bytes().all(|b| b == b'0') && d.starts_with('1') {
            let up: String = (d.len() - 1).to_string().chars().filter_map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c.to_digit(10)? as usize)).collect();
            return format!("{}10⁻{up}", if n.starts_with('-') { "−" } else { "" });
        }
    }
    match t.as_rat() {
        Some(q) if *q.denominator() == Nat::ONE => format!("{}", q.numerator()).replace('-', "−"),
        Some(q) => format!("{}/{}", q.numerator(), q.denominator()).replace('-', "−"),
        None => pretty(&crate::exact::latex::to_engine(t)),
    }
}

// ---------------------------------------------------------------------------
// 商（値を求めたもの）
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
enum Axis {
    Real,
    Whole,
    Rational,
}

/// 割る側の生成元（軸の数だけの成分）の並びと、その軸の数
struct Block {
    size: usize,
    list: Vec<Vec<Term>>,
}

struct Quot {
    label: String,
    axes: Vec<Axis>,
    complex: bool,
    /// Λ の基底（1 か 2 本。1 次元では正の数 1 つ）
    basis: Vec<Vec<Term>>,
    /// 基底の近似（1 次元の 2 つ目の成分は 0）
    near: Vec<V2>,
    /// 軸が全部 ℤ のときの、整数の基底
    int: Vec<[i128; 2]>,
    /// 小数で代えた数がある
    rough: bool,
}

/// 割る側を読む
struct Reader<'a> {
    row: &'a Row<'a>,
    /// 左が ℂ（数 1 つが 2 つの成分）
    complex: bool,
    rough: bool,
}

impl Reader<'_> {
    /// 数か組の文 → 生成元 1 つ
    fn vector(&mut self, text: &str) -> Result<Vec<Term>, String> {
        let (v, rough) = values(self.row, text, "割る側の数")?;
        self.rough |= rough;
        let v = match (self.complex, v.as_slice()) {
            (true, [(re, im)]) => return Ok(vec![re.clone(), im.clone()]),
            _ => v,
        };
        if v.iter().any(|p| !zero(&p.1)) {
            return Err(format!("割る側の {} は実数ではありません。複素数の格子は ℂ/(ℤ+iℤ) のように、左を ℂ にしてください", pretty(text)));
        }
        Ok(v.into_iter().map(|p| p.0).collect())
    }

    fn group(&mut self, text: &str) -> Result<Block, String> {
        let text = text.trim();
        if text.contains('∼') || text.contains('∂') {
            return Err("同一視（∼）で割った商は、[0, 1]×[−1, 1]/((0, t) ∼ (1, −t)) や ℝ/(x ∼ −x) のように、1 つの集合を 1 つの同一視で割る形で書いてください".into());
        }
        // 生成元の並び ⟨a, b⟩（分数の形の中では、内積の読みで届く）
        let list = text.strip_prefix('⟨').and_then(|t| t.strip_suffix('⟩')).or_else(|| text.strip_prefix("@dot(").and_then(|t| t.strip_suffix(')')));
        if let Some(list) = list {
            let parts = split_args(list).filter(|p| !p.is_empty()).ok_or("⟨ ⟩ の中に、生成元を書いてください（例: ℝ^2/⟨(1, 0), (0, 1)⟩）")?;
            let list = parts.iter().map(|p| self.vector(&p.text)).collect::<Result<Vec<_>, _>>()?;
            let size = list[0].len();
            if list.iter().any(|v| v.len() != size) {
                return Err("⟨ ⟩ の中の生成元の、成分の数が違います".into());
            }
            return self.checked(Block { size, list }, text);
        }
        let sums: Vec<_> = split_outside(&text.replace('⊕', "+"), '+').unwrap_or_default();
        if sums.len() > 1 && sums.iter().all(|s| !s.text.is_empty()) {
            let mut out: Option<Block> = None;
            for s in &sums {
                let b = self.group(&s.text)?;
                match &mut out {
                    Some(o) if o.size == b.size => o.list.extend(b.list),
                    Some(_) => return Err(format!("割る側の {} の、足している群の次元が違います", pretty(text))),
                    None => out = Some(b),
                }
            }
            return out.ok_or_else(|| self.unreadable(text));
        }
        let products = split_outside(text, '×').unwrap_or_default();
        if products.len() > 1 {
            // 直積の成分は、ℂ の中でも実数の軸 1 本ずつ
            let complex = std::mem::replace(&mut self.complex, false);
            let blocks = products.iter().map(|p| self.group(&p.text)).collect::<Result<Vec<_>, _>>();
            self.complex = complex;
            return Ok(direct(blocks?));
        }
        if text == "0" || crate::textbook::braces::zero(text) {
            return Ok(Block { size: if self.complex { 2 } else { 1 }, list: Vec::new() });
        }
        if let Some(c) = ['ℝ', 'ℚ', 'ℂ', 'ℕ'].into_iter().find(|c| text.contains(*c)) {
            return Err(match c {
                'ℕ' => "ℕ は引き算ができないので、割る側に使えません（ℤ と書いてください）".into(),
                _ => format!("{c} で割った商は、割る側が左の集合の中に詰まっているので、まだ描けません（基本の領域がありません）"),
            });
        }
        if let Some(inner) = unwrapped(text) {
            return if inner.contains('ℤ') || inner.contains('⟨') { self.group(inner) } else { self.group(&format!("⟨{inner}⟩")) };
        }
        self.multiple(text)
    }

    /// `2ℤ`・`ℤ^(2)`・`2ℤ^(2)`・`ℤ(1,0)`・`ℤ b_1`・`ℤ[i]`・`2(ℤ×ℤ)`
    fn multiple(&mut self, text: &str) -> Result<Block, String> {
        let mut depth = 0;
        let mut found = None;
        for (k, c) in text.char_indices() {
            match c {
                '(' if depth == 0 && text.ends_with(')') && text[k..].contains('ℤ') && unwrapped(&text[k..]).is_some() => {
                    found = Some((k, true));
                    break;
                }
                '(' | '[' => depth += 1,
                ')' | ']' => depth -= 1,
                'ℤ' if depth == 0 => {
                    found = Some((k, false));
                    break;
                }
                _ => {}
            }
        }
        let Some((at, inner)) = found else { return Err(self.unreadable(text)) };
        let front = text[..at].trim().trim_end_matches(['*', '·']).trim();
        let mut block = if inner {
            self.group(&text[at..])?
        } else {
            let back = text[at + 'ℤ'.len_utf8()..].trim().trim_start_matches(['*', '·']).trim();
            match back {
                "" => Block { size: if self.complex { 2 } else { 1 }, list: vec![self.vector("1")?] },
                "[i]" | "@gauss(i)" if self.complex => Block { size: 2, list: vec![self.vector("1")?, self.vector("i")?] },
                _ if back.starts_with('^') => {
                    let (base, n) = powered(text[at..].trim());
                    if base != "ℤ" || n > 8 {
                        return Err(self.unreadable(text));
                    }
                    let complex = std::mem::replace(&mut self.complex, false);
                    let one = self.vector("1");
                    self.complex = complex;
                    let one = one?;
                    direct((0..n).map(|_| Block { size: 1, list: vec![one.clone()] }).collect())
                }
                _ => {
                    let v = self.vector(back)?;
                    Block { size: v.len(), list: vec![v] }
                }
            }
        };
        if !front.is_empty() {
            let front = if front == "-" { "-1" } else { front };
            let (c, rough) = values(self.row, front, "割る側の数")?;
            self.rough |= rough;
            let [(re, im)] = c.as_slice() else { return Err(self.unreadable(text)) };
            if !zero(im) && !self.complex {
                return Err(format!("割る側の {} は実数ではありません。複素数の格子は ℂ/(ℤ+iℤ) のように、左を ℂ にしてください", pretty(front)));
            }
            for v in &mut block.list {
                *v = match v.as_slice() {
                    // 複素数の掛け算
                    [x, y] if self.complex => vec![
                        sub(mul(vec![re.clone(), x.clone()]), mul(vec![im.clone(), y.clone()])),
                        add(vec![mul(vec![re.clone(), y.clone()]), mul(vec![im.clone(), x.clone()])]),
                    ],
                    v => v.iter().map(|x| mul(vec![re.clone(), x.clone()])).collect(),
                };
            }
        }
        self.checked(block, text)
    }

    /// 0 の生成元は誤り（L のスライダーが 0 のとき）
    fn checked(&self, b: Block, text: &str) -> Result<Block, String> {
        match b.list.iter().any(|v| v.iter().all(zero)) {
            true => Err(format!("割る側の {} に、0 の生成元があります。0 でない数で割ってください", pretty(text))),
            false => Ok(b),
        }
    }

    fn unreadable(&self, text: &str) -> String {
        let hint = if text.chars().all(|c| c.is_ascii_digit()) { format!("ℤ/{text}ℤ の {text}ℤ のように、ℤ を付けてください") } else { "2ℤ・ℤ^2・(ℤ+iℤ)・⟨(1, 0), (0, 1)⟩ のように、ℤ から作った群を書いてください".into() };
        format!("割る側の「{}」を読めません。{hint}", pretty(text))
    }
}

/// 直積
fn direct(blocks: Vec<Block>) -> Block {
    let size = blocks.iter().map(|b| b.size).sum();
    let mut list = Vec::new();
    let mut at = 0;
    for b in blocks {
        for v in b.list {
            let mut w = vec![Term::zero(); size];
            w.splice(at..at + b.size, v);
            list.push(w);
        }
        at += b.size;
    }
    Block { size, list }
}

fn cross(a: &[Term], b: &[Term]) -> Term {
    sub(mul(vec![a[0].clone(), b[1].clone()]), mul(vec![a[1].clone(), b[0].clone()]))
}

fn dot(a: &[Term], b: &[Term]) -> Term {
    add(a.iter().zip(b).map(|(x, y)| mul(vec![x.clone(), y.clone()])).collect())
}

/// $\sum c_i v_i$
fn combine(parts: &[(Term, &[Term])]) -> Vec<Term> {
    (0..parts[0].1.len()).map(|k| add(parts.iter().map(|(c, v)| mul(vec![c.clone(), v[k].clone()])).collect())).collect()
}

/// 有理数の並びを、同じ分母の整数に
fn over_one(list: &[Rat]) -> Option<(Vec<i128>, i128)> {
    let d = list.iter().fold(Int::ONE, |l, q| crate::exact::num::lcm(&l, &Int::from(q.denominator().clone())));
    let small = |n: &Int| i128::try_from(n).ok().filter(|v| v.abs() < 1 << 60);
    let v = list.iter().map(|q| small(&(q.numerator() * (&d / Int::from(q.denominator().clone()))))).collect::<Option<Vec<_>>>()?;
    Some((v, small(&d)?))
}

/// 基底の座標（円柱の 2 つ目は、基底に垂直な向きの成分の印。0 かだけを見る）
fn coords(basis: &[Vec<Term>], p: &[Term]) -> (Vec<Term>, Term) {
    match basis {
        [l] if p.len() == 1 => (vec![div(p[0].clone(), l[0].clone())], Term::zero()),
        [a] => (vec![div(dot(p, a), dot(a, a))], cross(a, p)),
        [a, b, ..] => {
            let d = cross(a, b);
            (vec![div(cross(p, b), d.clone()), div(cross(a, p), d)], Term::zero())
        }
        [] => (Vec::new(), Term::zero()),
    }
}

impl Quot {
    fn new(row: &Row, w: &Written) -> Result<Quot, String> {
        let label = pretty(&w.text);
        let left: Vec<char> = w.factors.iter().flat_map(|f| f.left.iter().copied()).collect();
        if left.contains(&'ℕ') {
            return Err("ℕ は引き算ができないので、群で割った商を作れません（ℤ と書いてください）".into());
        }
        let size: usize = left.iter().map(|c| if *c == 'ℂ' { 2 } else { 1 }).sum();
        if size > 2 {
            return Err(format!("{label} は {size} 次元なので、そのままは描けません。ℝ/ℤ・ℝ^2/ℤ^2・ℂ/(ℤ+iℤ) のような 2 次元までの商にしてください"));
        }
        let complex = left == ['ℂ'];
        let mut rough = false;
        let mut blocks = Vec::new();
        for f in &w.factors {
            let n: usize = f.left.iter().map(|c| if *c == 'ℂ' { 2 } else { 1 }).sum();
            let Some(right) = &f.right else {
                blocks.push(Block { size: n, list: Vec::new() });
                continue;
            };
            // 分数の形では、2ℤ² と 2ℤ×ℤ が同じ文で届く
            if let Some([a, b]) = split_outside(unwrapped(right).unwrap_or(right), '×').as_deref() {
                if b.text == "ℤ" && a.text.ends_with('ℤ') && a.text != "ℤ" && row.source.trim().starts_with("((") {
                    return Err("分数の形では、割る側が 2ℤ^2 か (2ℤ)×ℤ かを決められません。ℝ^2/⟨(2, 0), (0, 2)⟩ のように、生成元を並べて書いてください".into());
                }
            }
            if n == 1 && f.left != ['ℝ'] && right == "ℝ" {
                return Err(format!("割る側の ℝ が、左の {} に入っていません。割る側は、左の集合の中の群（2ℤ など）にしてください", f.left[0]));
            }
            let mut r = Reader { row, complex: f.left == ['ℂ'], rough: false };
            let b = r.group(right)?;
            rough |= r.rough;
            if b.size != n {
                let sample = if n == 2 { "ℝ^2/ℤ^2・ℝ^2/(ℤ×{0})・ℝ^2/⟨(1, 0), (0, 1)⟩" } else { "ℝ/ℤ・ℤ/12ℤ" };
                return Err(format!("左は {n} 次元で、割る側の {} は {} 次元です。{sample} のように、次元をそろえてください", pretty(right), b.size));
            }
            blocks.push(b);
        }
        let axes: Vec<Axis> = left
            .iter()
            .flat_map(|c| match c {
                'ℤ' => vec![Axis::Whole],
                'ℚ' => vec![Axis::Rational],
                'ℂ' => vec![Axis::Real; 2],
                _ => vec![Axis::Real],
            })
            .collect();
        if axes.contains(&Axis::Rational) && axes.iter().any(|a| *a != Axis::Rational) {
            return Err("ℚ とほかの集合の積の商は、まだ描けません（ℚ/ℤ・ℚ^2/ℤ^2 は描けます）".into());
        }
        let list = direct(blocks).list;
        for v in &list {
            contained(v, &axes, "割る側の")?;
        }
        if list.is_empty() {
            return Err("割る側が 0 だけなので、どの点も貼り合わさりません。ℤ や ⟨(1, 0)⟩ のような群で割ってください".into());
        }
        let basis = if size == 1 { line_basis(&list, &label)? } else { plane_basis(&list, &label, complex)? };
        let near: Vec<V2> = basis.iter().map(|v| [float(&v[0]), v.get(1).map_or(0.0, float)]).collect();
        let whole_axes = axes.iter().all(|a| *a == Axis::Whole);
        let int = if whole_axes {
            basis.iter().map(|v| Some([int(&v[0])?, v.get(1).map_or(Some(0), int)?])).collect::<Option<Vec<_>>>().ok_or("割る側の整数が大きすぎます")?
        } else {
            Vec::new()
        };
        Ok(Quot { label, axes, complex, basis, near, int, rough })
    }

    fn all(&self, a: Axis) -> bool {
        self.axes.iter().all(|x| *x == a)
    }

    /// 平面の中を、1 方向だけ貼る（円柱）か
    fn tube(&self) -> bool {
        self.axes.len() == 2 && self.basis.len() == 1
    }

    fn torus(&self) -> bool {
        self.basis.len() == 2
    }

    /// 類の数（無限なら 0）
    fn count(&self) -> i128 {
        match self.int.as_slice() {
            [a] if self.axes.len() == 1 => a[0].abs(),
            [a, b] => (a[0] * b[1] - a[1] * b[0]).abs(),
            _ => 0,
        }
    }

    fn coords(&self, p: &[Term]) -> (Vec<Term>, Term) {
        coords(&self.basis, p)
    }

    /// $p - q \in \Lambda$ か
    fn same(&self, p: &[Term], q: &[Term]) -> bool {
        let d: Vec<Term> = p.iter().zip(q).map(|(a, b)| sub(a.clone(), b.clone())).collect();
        let (along, across) = self.coords(&d);
        zero(&across) && along.iter().all(whole)
    }

    /// 類の決まった代表（基底の座標が 0 以上 1 未満）
    fn representative(&self, p: &[Term]) -> Vec<Term> {
        let (along, _) = self.coords(p);
        let mut parts: Vec<(Term, &[Term])> = vec![(Term::one(), p)];
        parts.extend(along.iter().zip(&self.basis).map(|(c, b)| (neg(floor(c)), b.as_slice())));
        combine(&parts)
    }

    fn distance(&self, p: &[Term], q: &[Term]) -> f64 {
        let d: Vec<f64> = p.iter().zip(q).map(|(a, b)| float(&sub(a.clone(), b.clone()))).collect();
        let d = [d[0], d.get(1).copied().unwrap_or(0.0)];
        match self.near.as_slice() {
            [a] => lattice::distance_along(*a, d),
            [a, b, ..] => lattice::distance(*a, *b, d),
            [] => f64::NAN,
        }
    }

    /// 点の文（`1/4`・`(1/4, 0)`・`1/4, 0`。ℂ なら複素数 1 つでも）
    fn point(&self, row: &Row, text: &str) -> Result<(Vec<Term>, bool), String> {
        let text = text.trim();
        let wrapped = split_args(text).is_some_and(|p| p.len() > 1).then(|| format!("({text})"));
        let (v, rough) = values(row, wrapped.as_deref().unwrap_or(text), "類の点")?;
        let n = self.axes.len();
        let p = match v.as_slice() {
            [(re, im)] if self.complex => vec![re.clone(), im.clone()],
            v if v.len() != n => {
                let sample = if self.complex { "1/4+i/2" } else if n == 2 { "(1/4, 0)" } else { "1/4" };
                return Err(format!("{} の点は、{sample} のように{}で書いてください", self.label, if self.complex { "複素数" } else if n == 2 { "数 2 つの組" } else { "数 1 つ" }));
            }
            v if v.iter().any(|p| !zero(&p.1)) => return Err(format!("{} の点は、実数で書いてください", self.label)),
            v => v.iter().map(|p| p.0.clone()).collect(),
        };
        contained(&p, &self.axes, "点の")?;
        Ok((p, rough))
    }

    /// 点を画面に書く文
    fn text(&self, p: &[Term], decimal: bool) -> String {
        match p {
            [x] => term_text(x, decimal),
            [x, y] if self.complex => match (zero(x), zero(y)) {
                (_, true) => term_text(x, decimal),
                (true, _) => imaginary(y, decimal),
                _ => format!("{} + {}", term_text(x, decimal), imaginary(y, decimal)).replace("+ −", "− "),
            },
            p => format!("({})", p.iter().map(|x| term_text(x, decimal)).collect::<Vec<_>>().join(", ")),
        }
    }

    /// 円の周の長さ・円柱の周の長さ
    fn around(&self) -> f64 {
        self.near[0][0].hypot(self.near[0][1])
    }

    fn area(&self) -> f64 {
        lattice::det(self.near[0], self.near[1]).abs()
    }

    /// 円柱の軸の向き（大きい成分が正）
    fn up(&self) -> V2 {
        let ([x, y], l) = (self.near[0], self.around());
        let n = [-y / l, x / l];
        if (if n[0].abs() > n[1].abs() { n[0] } else { n[1] }) < 0.0 { [-n[0], -n[1]] } else { n }
    }

    /// 平面の点の、絵の座標 $(s, t)$（円柱の t は高さ。円の t は 0）
    fn spot(&self, p: V2) -> V2 {
        match self.near.as_slice() {
            [a, b, ..] => lattice::coords(*a, *b, p),
            [a] if self.tube() => {
                let u = self.up();
                [(p[0] * a[0] + p[1] * a[1]) / (a[0] * a[0] + a[1] * a[1]), p[0] * u[0] + p[1] * u[1]]
            }
            [a] => [p[0] / a[0], 0.0],
            [] => p,
        }
    }

    /// [`Quot::spot`] の逆
    fn plane(&self, [s, t]: V2) -> V2 {
        let a = self.near[0];
        let b = if self.torus() { self.near[1] } else if self.tube() { self.up() } else { [0.0; 2] };
        [s * a[0] + t * b[0], s * a[1] + t * b[1]]
    }

    /// 形の説明
    fn describe(&self) -> String {
        let n = self.count();
        let around = || number_text(self.around());
        match (self.axes.len(), self.torus()) {
            (1, _) if self.all(Axis::Whole) => format!("{n} 個の類。円周の上の点"),
            (1, _) if self.all(Axis::Rational) => format!("周の長さ {} の円の上の、有理数の点", around()),
            (1, _) => format!("周の長さ {} の円", around()),
            (_, true) if self.all(Axis::Whole) => format!("{n} 個の類。トーラスの上の点"),
            (_, true) if self.all(Axis::Real) => format!("トーラス。基本の平行四辺形の面積 {}", number_text(self.area())),
            (_, true) if self.all(Axis::Rational) => "トーラスの上の、有理数の点".into(),
            (_, true) => "トーラスの上の線".into(),
            _ if self.all(Axis::Real) => format!("円柱。周の長さ {}", around()),
            _ if self.all(Axis::Whole) => format!("円柱の上の点。周の長さ {}", around()),
            _ if self.all(Axis::Rational) => "円柱の上の、有理数の点".into(),
            _ => format!("円柱の上の線。周の長さ {}", around()),
        }
    }
}

fn imaginary(y: &Term, decimal: bool) -> String {
    match term_text(y, decimal).as_str() {
        "1" => "i".into(),
        "−1" => "−i".into(),
        t => match t.split_once('/') {
            Some(("1", d)) => format!("i/{d}"),
            Some(("−1", d)) => format!("−i/{d}"),
            Some((n, d)) => format!("{n}i/{d}"),
            None => format!("{t}i"),
        },
    }
}

/// 左の集合の点か
fn contained(p: &[Term], axes: &[Axis], what: &str) -> Result<(), String> {
    for (x, a) in p.iter().zip(axes) {
        match a {
            Axis::Whole if !whole(x) => return Err(format!("{what} {} が整数でないので、ℤ に入っていません", term_text(x, true))),
            Axis::Rational if rational(x) != Ok(rational(x).ok().flatten()) || rational(x).ok().flatten().is_none() => {
                return Err(format!("{what} {} が有理数でないので、ℚ に入っていません", term_text(x, true)));
            }
            _ => {}
        }
    }
    Ok(())
}

fn dense(label: &str) -> String {
    format!("{label} は、割る側が左の集合の中に詰まっているので、まだ描けません（基本の領域も、貼った形もありません）")
}
fn undecided(label: &str) -> String {
    format!("{label} は、割る側が詰まっているかを、式の形から判定できません。生成元を減らして書いてください")
}

/// 実数の生成元の並び → 正の数 1 つ（⟨2, 3⟩ は 1）
fn line_basis(list: &[Vec<Term>], label: &str) -> Result<Vec<Vec<Term>>, String> {
    let first = &list[0][0];
    let mut ratios = Vec::new();
    for v in list {
        match rational(&div(v[0].clone(), first.clone())) {
            Ok(Some(q)) => ratios.push(q),
            Ok(None) => return Err(dense(label)),
            Err(()) => return Err(undecided(label)),
        }
    }
    let (n, d) = over_one(&ratios).ok_or("割る側の数が大きすぎます")?;
    let g = n.iter().fold(0, |g, v| lattice::gcd_ext(g, *v).0);
    let l = mul(vec![Term::Num(Rat::from_parts(Int::from(g), Nat::try_from(d).unwrap_or(Nat::ONE))), first.clone()]);
    Ok(vec![vec![if negative(&l) { neg(l) } else { l }]])
}

/// 平面の生成元の並び → 基底 1 本か 2 本。2 本までは書いた順と向きのまま
fn plane_basis(list: &[Vec<Term>], label: &str, complex: bool) -> Result<Vec<Vec<Term>>, String> {
    let a = &list[0];
    if list.len() == 1 {
        return Ok(vec![a.clone()]);
    }
    let Some(b) = list.iter().find(|v| !zero(&cross(a, v))) else {
        let how = if complex { "ℂ/(ℤ+τℤ) では Im τ を 0 でない数に" } else { "2 本目を違う向きに" };
        return Err(format!("割る側の生成元がすべて同じ向きなので、2 次元の格子になりません（平行四辺形の面積が 0）。{how}してください。1 方向だけで割るなら、生成元を 1 つだけ書きます"));
    };
    if list.len() == 2 {
        return Ok(vec![a.clone(), b.clone()]);
    }
    // 3 本からは、a, b の有理数倍の和にそろえて、整数の基底にする
    let d = cross(a, b);
    let mut flat = Vec::new();
    for v in list {
        for c in [div(cross(v, b), d.clone()), div(cross(a, v), d.clone())] {
            match rational(&c) {
                Ok(Some(q)) => flat.push(q),
                Ok(None) => return Err(dense(label)),
                Err(()) => return Err(undecided(label)),
            }
        }
    }
    let (n, d) = over_one(&flat).ok_or("割る側の数が大きすぎます")?;
    let rows: Vec<[i128; 2]> = n.chunks_exact(2).map(|c| [c[0], c[1]]).collect();
    let h = lattice::whole(&rows);
    let part = |n: i128| Term::Num(Rat::from_parts(Int::from(n), Nat::try_from(d).unwrap_or(Nat::ONE)));
    Ok(vec![combine(&[(part(h.a), a), (part(h.b), b)]), combine(&[(part(h.d), b)])])
}

/// 計算エンジンの文を、読みやすい字に（ℝ^(2)/⟨(1,0),(0,1)⟩ → ℝ²/⟨(1, 0), (0, 1)⟩）
fn pretty(text: &str) -> String {
    let mut t = format!(" {text} ");
    for (from, to) in [("sqrt", "√"), ("tau", "τ"), ("pi", "π"), ("theta", "θ"), ("omega", "ω"), ("alpha", "α"), ("lambda", "λ"), ("@dot", ""), ("@fracpart(0)", "{0}"), ("⦃", "{"), ("⦄", "}"), ("*", "·"), ("{τ}", "τ"), ("{ω}", "ω"), ("{α}", "α"), ("{λ}", "λ")] {
        t = t.replace(from, to);
    }
    let mut c: Vec<char> = t.chars().filter(|c| *c != ' ').collect();
    // 冪の数字を上付きに、1 つの数・文字だけの括弧 (1)/(2) を外す（外すと、外側も 1 つの文字になることがあるので 2 回）
    unwrap_words(&mut c);
    unwrap_words(&mut c);
    let mut t: String = c.into_iter().collect();
    // ((1/2)) → (1/2)
    while t.contains("((") && t.contains("))") {
        let next = double_parens(&t);
        if next == t {
            break;
        }
        t = next;
    }
    fractions_in_tuples(&t).replace("(ℤ×ℤ)", "ℤ²").replace(',', ", ").replace('-', "−")
}

/// 組の成分の、分数だけの括弧を外す: ((1/2),(3/2)) → (1/2,3/2)
fn fractions_in_tuples(t: &str) -> String {
    let c: Vec<char> = t.chars().collect();
    let mut drop = vec![false; c.len()];
    for k in 1..c.len() {
        if c[k] != '(' || !matches!(c[k - 1], '(' | ',' | '[') {
            continue;
        }
        if let Some(end) = (k + 1..c.len()).find(|&j| !(c[j].is_alphanumeric() || c[j] == '/')) {
            if c[end] == ')' && c.get(end + 1).is_some_and(|n| matches!(n, ')' | ',' | ']')) && c[k + 1..end].contains(&'/') {
                (drop[k], drop[end]) = (true, true);
            }
        }
    }
    c.iter().zip(drop).filter(|(_, d)| !d).map(|(c, _)| c).collect()
}

fn unwrap_words(c: &mut Vec<char>) {
    let mut k = 0;
    while k < c.len() {
        if c[k] == '(' {
            let end = (k + 1..c.len()).find(|&j| !(c[j].is_alphanumeric() || c[j] == '.')).filter(|&j| c[j] == ')' && j > k + 1);
            let before = k.checked_sub(1).map(|j| c[j]);
            if let Some(end) = end {
                if before == Some('^') && c[k + 1..end].iter().all(char::is_ascii_digit) {
                    let up: Vec<char> = c[k + 1..end].iter().filter_map(|d| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(d.to_digit(10)? as usize)).collect();
                    c.splice(k - 1..=end, up);
                    continue;
                }
                if !before.is_some_and(|b| b.is_alphanumeric() || matches!(b, '^' | '√')) {
                    let inner: Vec<char> = c[k + 1..end].to_vec();
                    c.splice(k..=end, inner);
                    continue;
                }
            }
        }
        k += 1;
    }
}

/// 二重の括弧を 1 つ外す
fn double_parens(t: &str) -> String {
    let c: Vec<char> = t.chars().collect();
    for k in 0..c.len().saturating_sub(1) {
        if c[k] == '(' && c[k + 1] == '(' {
            if let (Some(outer), Some(inner)) = (super::matching(&c, k), super::matching(&c, k + 1)) {
                if outer == inner + 1 {
                    return c.iter().enumerate().filter(|(j, _)| *j != k && *j != outer).map(|(_, c)| c).collect();
                }
            }
        }
    }
    t.into()
}

// ---------------------------------------------------------------------------
// 見方と場所
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
enum View {
    /// 貼った形（円・円柱・トーラス）
    Glued,
    /// 基本の領域（区間・平行四辺形・帯）
    Domain,
    /// 元の点（割る前の数直線・平面）
    Cover,
}

impl View {
    fn read(text: Option<&str>) -> View {
        match text.map(str::trim) {
            Some("domain") => View::Domain,
            Some("cover") => View::Cover,
            _ => View::Glued,
        }
    }
}

/// なめらかに始まって止まる 0〜1
fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 長さ l の線分 [0, l] を、中心が原点の円に巻く途中（q = 0 で線分、1 で円。どの q でも長さは l）
fn arc(l: f64, s: f64, q: f64) -> V2 {
    let r = l / TAU;
    let phi = TAU * (s - 0.5);
    let (x, y) = if q < 1e-6 { (r * phi, 0.0) } else { (r * (q * phi).sin() / q, r * (1.0 - (q * phi).cos()) / q) };
    let (sin, cos) = (-0.5 * PI * q).sin_cos();
    let mid = [0.5 * l * (1.0 - q) - r * q, 0.0];
    [mid[0] + x * cos - y * sin, mid[1] + x * sin + y * cos]
}

/// 平行四辺形（a, b）→ 筒 → トーラス。q = 0 で平ら（実際の形を見やすい大きさにしたもの）、1 でトーラス
fn torus(a: V2, b: V2, [s, t]: V2, q: f64) -> P3 {
    let (roll, bend) = (ease(2.0 * q), ease(2.0 * q - 1.0));
    let mix = |x: f64, y: f64, k: f64| x + (y - x) * k;
    let (la, lb) = (a[0].hypot(a[1]), b[0].hypot(b[1]));
    let scale = SHEET / la.max(lb);
    let height = lattice::det(a, b) / la;
    let shift = (a[0] * b[0] + a[1] * b[1]) / la;
    // 筒の軸の向きの長さと位置・巻く向きの長さ
    let w = mix(scale * la, TAU * RING, bend);
    let h = mix(scale * height.abs(), TAU * TUBE, roll);
    let x = (s - 0.5) * w + (t - 0.5) * scale * shift * (1.0 - roll);
    let phi = TAU * (t - 0.5);
    let r = h / TAU;
    let (y, z) = if roll < 1e-6 { (r * phi, 0.0) } else { (r * (roll * phi).sin() / roll, r * (1.0 - (roll * phi).cos()) / roll - roll * r) };
    let y = y * height.signum();
    // 筒を曲げる
    let (x, y) = if bend < 1e-6 {
        (x, y)
    } else {
        let p = w / (TAU * bend);
        let (sin, cos) = (x / p).sin_cos();
        ((p - y) * sin, p - (p - y) * cos - bend * RING)
    };
    let (sin, cos) = (a[1].atan2(a[0]) * (1.0 - ease(q))).sin_cos();
    [x * cos - y * sin, x * sin + y * cos, z]
}

/// 層 1 つ: 見た目と、座標 $(s, t)$ の点（`None` は切れ目）と、どの見方の場所に置くか
struct Piece {
    view: View,
    layer: Layer,
    at: Vec<Option<V2>>,
}

/// 絵の座標 $(s, t)$ を場所にするもの
trait Body {
    /// 見方 view の、貼る進み具合 q（0 で平ら、1 で貼り終わり）の場所
    fn stage<'s>(&'s self, view: View, q: f64) -> Box<dyn Fn(V2) -> P3 + 's>;
}

impl Body for Quot {
    fn stage<'s>(&'s self, view: View, q: f64) -> Box<dyn Fn(V2) -> P3 + 's> {
        match view {
            View::Glued if self.torus() => Box::new(move |at| torus(self.near[0], self.near[1], at, q)),
            View::Glued => Box::new(move |at| {
                let [x, y] = arc(self.around(), at[0], q);
                [x, y, at[1]]
            }),
            _ => Box::new(|at| {
                let [x, y] = self.plane(at);
                [x, y, 0.0]
            }),
        }
    }
}

/// 組み立て中の絵
struct Drawing<'a, G = Quot> {
    row: &'a Row<'a>,
    quot: &'a G,
    lines: Vec<Piece>,
    points: Vec<Piece>,
    fills: Vec<Piece>,
    arrows: Vec<(View, Arrow, V2, V2)>,
}

impl<'a, G: Body> Drawing<'a, G> {
    fn new(row: &'a Row<'a>, quot: &'a G) -> Self {
        Drawing { row, quot, lines: Vec::new(), points: Vec::new(), fills: Vec::new(), arrows: Vec::new() }
    }

    fn place(&self, view: View, at: V2, q: f64) -> P3 {
        self.row.place(&self.quot.stage(view, q)(at))
    }

    fn line(&mut self, view: View, layer: Layer, at: Vec<Option<V2>>) {
        self.lines.push(Piece { view, layer, at });
    }

    fn point(&mut self, view: View, layer: Layer, at: impl IntoIterator<Item = V2>) {
        self.points.push(Piece { view, layer, at: at.into_iter().map(Some).collect() });
    }

    /// 場所を決めて絵に入れる。貼った形の層には、▶ のコマを付ける
    fn finish(mut self, s: &mut Scene, stages: &dyn Fn(f64) -> String) {
        let moving = |list: &[Piece]| list.iter().filter(|p| p.view == View::Glued && !p.at.is_empty()).map(|p| p.at.len()).sum::<usize>();
        let glued = moving(&self.lines) + moving(&self.points) + moving(&self.fills);
        let play = glued > 0 && glued <= 4 * MOVING;
        let steps: Vec<f64> = (0..FRAMES).map(|k| k as f64 / (FRAMES - 1) as f64).collect();
        let mut tracks = Vec::new();
        let (lines, points, fills) = (std::mem::take(&mut self.lines), std::mem::take(&mut self.points), std::mem::take(&mut self.fills));
        for (list, kind) in [(lines, 0), (points, 1), (fills, 2)] {
            for p in list.into_iter().filter(|p| !p.at.is_empty()) {
                let put = |q: f64| {
                    let stage = self.quot.stage(p.view, q);
                    p.at.iter().flat_map(|a| a.map_or(BREAK, |a| self.row.place(&stage(a)))).collect::<Vec<f64>>()
                };
                let layer = Layer { points: put(1.0), ..p.layer.clone() };
                let target = match kind {
                    0 => Target::Lines(s.line(layer)),
                    1 => Target::Points(s.point(layer)),
                    _ => Target::Fills(s.fill(layer)),
                };
                if play && p.view == View::Glued {
                    tracks.push(Track { target, part: Part::All, data: steps.iter().flat_map(|q| put(*q)).collect() });
                }
            }
        }
        if !self.arrows.is_empty() {
            let put = |q: f64| self.arrows.iter().map(|(v, _, a, b)| (self.place(*v, *a, q), self.place(*v, *b, q))).collect::<Vec<_>>();
            s.arrows.extend(put(1.0).into_iter().zip(&self.arrows).map(|((from, to), a)| Arrow { from, to, ..a.1.clone() }));
            if play && self.arrows.iter().any(|a| a.0 == View::Glued) {
                let data = steps.iter().flat_map(|q| put(*q)).flat_map(|(a, b)| [a, b]).flatten().collect();
                tracks.push(Track { target: Target::Arrows, part: Part::All, data });
            }
        }
        if !tracks.is_empty() {
            let texts = steps.iter().map(|q| stages(*q)).collect();
            s.frames = Some(Frames { name: "貼る".into(), times: steps, at: FRAMES - 1, tracks, texts });
        }
    }
}

/// 1 画素の幅（元の座標）と、画面の画素の数（`numbers.rs` と同じ見積もり）
fn pixel(row: &Row) -> (f64, f64) {
    let wide = |a: usize| row.view[2 * a + 1] - row.view[2 * a];
    let largest = wide(0).max(wide(1)).max(wide(2));
    let px = row.settings.number("px", 0.0);
    let px = if px > 0.0 { px } else if row.flat { wide(0) / 1350.0 } else { largest / 400.0 };
    (px, if row.flat { wide(0) / px * (wide(1) / px) } else { (largest / px).powi(2) })
}

/// 線分 p → q（$(s, t)$ の座標）を、基本の領域の枠で切って、領域の中に移したもの。円柱（`tube`）は s だけで切る
fn cut(p: V2, q: V2, tube: bool) -> Vec<(V2, V2)> {
    let at = |u: f64| [p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u];
    let mut us = vec![0.0, 1.0];
    for k in 0..if tube { 1 } else { 2 } {
        let (a, b) = (p[k].min(q[k]), p[k].max(q[k]));
        if b - a > 1e-12 {
            let mut n = a.floor() + 1.0;
            while n < b {
                us.push((n - p[k]) / (q[k] - p[k]));
                n += 1.0;
            }
        }
    }
    us.sort_by(f64::total_cmp);
    us.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    us.windows(2)
        .map(|w| {
            let (a, b, m) = (at(w[0]), at(w[1]), at(0.5 * (w[0] + w[1])));
            let base = [m[0].floor(), if tube { 0.0 } else { m[1].floor() }];
            ([a[0] - base[0], a[1] - base[1]], [b[0] - base[0], b[1] - base[1]])
        })
        .collect()
}

/// 線分を細かく分けて、切れ目を足す（貼った形では曲がるので）
fn fine(out: &mut Vec<Option<V2>>, (p, q): (V2, V2), view: View, tube: bool) {
    let long = if tube { (q[0] - p[0]).abs() } else { (q[0] - p[0]).hypot(q[1] - p[1]) };
    let n = if view == View::Glued { (96.0 * long).ceil().max(1.0) as usize } else { 1 };
    out.extend((0..=n).map(|k| k as f64 / n as f64).map(|u| Some([p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u])));
    out.push(None);
}

/// 類の点の、基本の領域の中の座標。貼る前は違う所にある（端・辺・角の）点は、全部
fn copies(g: &Quot, p: &[Term]) -> Vec<V2> {
    let (along, _) = g.coords(p);
    let parts: Vec<Vec<f64>> = along
        .iter()
        .map(|c| {
            let rest = sub(c.clone(), floor(c));
            if zero(&rest) { vec![0.0, 1.0] } else { vec![float(&rest)] }
        })
        .collect();
    match parts.as_slice() {
        [s, t] => t.iter().flat_map(|t| s.iter().map(move |s| [*s, *t])).collect(),
        [s] => {
            let h = if g.tube() { g.spot([float(&p[0]), float(&p[1])])[1] } else { 0.0 };
            s.iter().map(|s| [*s, h]).collect()
        }
        _ => Vec::new(),
    }
}

/// 表示範囲の中の、$p + \Lambda$ の点（詰まりすぎなら `None`）
fn translates(row: &Row, g: &Quot, p: V2) -> Option<Vec<V2>> {
    let v = &row.view;
    let corners = [[v[0], v[2]], [v[1], v[2]], [v[1], v[3]], [v[0], v[3]]].map(|c| [c[0] - p[0], c[1] - p[1]]);
    let inside = |q: V2| (v[0] - 1e-9..=v[1] + 1e-9).contains(&q[0]) && (g.axes.len() == 1 || (v[2] - 1e-9..=v[3] + 1e-9).contains(&q[1]));
    let (px, pixels) = pixel(row);
    let range = |k: usize| {
        let c = corners.map(|c| g.spot(c)[k]);
        (c.iter().copied().fold(f64::INFINITY, f64::min).ceil(), c.iter().copied().fold(f64::NEG_INFINITY, f64::max).floor())
    };
    let a = g.near[0];
    if g.torus() {
        let b = g.near[1];
        let ((i0, i1), (j0, j1)) = (range(0), range(1));
        if g.area() < 4.0 * px * px || (i1 - i0 + 1.0) * (j1 - j0 + 1.0) > 4.0 * pixels {
            return None;
        }
        let mut out = Vec::new();
        for j in j0 as i64..=j1 as i64 {
            for i in i0 as i64..=i1 as i64 {
                let (i, j) = (i as f64, j as f64);
                let q = [p[0] + i * a[0] + j * b[0], p[1] + i * a[1] + j * b[1]];
                if inside(q) {
                    out.push(q);
                }
            }
        }
        return Some(out);
    }
    if g.around() < 2.0 * px {
        return None;
    }
    let (i0, i1) = range(0);
    Some((i0 as i64..=i1 as i64).map(|i| [p[0] + i as f64 * a[0], p[1] + i as f64 * a[1]]).filter(|q| inside(*q)).collect())
}

/// 類 1 つを、見方の全部に描く
fn mark(d: &mut Drawing, views: &[View], p: &[Term], look: &Layer) -> bool {
    let g = d.quot;
    let mut shown = true;
    for v in views {
        if *v == View::Cover {
            let near = [float(&p[0]), p.get(1).map_or(0.0, float)];
            match translates(d.row, g, near) {
                Some(all) => {
                    let at: Vec<V2> = all.into_iter().map(|q| g.spot(q)).collect();
                    d.point(*v, look.clone(), at);
                }
                None => shown = false,
            }
        } else {
            d.point(*v, look.clone(), copies(g, p));
        }
    }
    shown
}

// ---------------------------------------------------------------------------
// 商の行
// ---------------------------------------------------------------------------

/// 表示で使える見方（2D では、立体の貼った形の代わりに基本の領域）
fn usable(row: &Row, g: &Quot, v: View) -> View {
    if v == View::Glued && row.flat && g.axes.len() == 2 { View::Domain } else { v }
}

fn stages(g: &Quot) -> Box<dyn Fn(f64) -> String> {
    let (flat, end) = match (g.axes.len(), g.torus()) {
        (1, _) => ("線分の両端が離れている", "両端が 1 点になった円"),
        (_, false) => ("平らな帯", "円柱"),
        _ => ("平らな平行四辺形（大きさは見やすく変えている）", "トーラス"),
    };
    let torus = g.torus();
    Box::new(move |q| {
        match q {
            _ if q == 0.0 => flat,
            _ if q >= 1.0 => end,
            _ if torus && q < 0.5 => "辺 a どうしを貼って、筒にする",
            _ if torus => "辺 b どうしを貼って、筒の両端をつなぐ",
            _ => "端どうしを近づける",
        }
        .into()
    })
}

fn space_row(row: &Row, w: &Written) -> Result<Scene, String> {
    let g = Quot::new(row, w)?;
    let mut s = Scene::new(format!("{}（{}）", g.label, g.describe()));
    if !row.draw {
        return Ok(s);
    }
    let asked = View::read(row.settings.text("view"));
    let view = usable(row, &g, asked);
    if view != asked {
        let shape = if g.torus() { "トーラス" } else { "円柱" };
        s.note(format!("2D 表示なので、貼った形（{shape}）の代わりに基本の領域を出しています。3D にすると、{shape}が出ます"));
    }
    let mut d = Drawing::new(row, &g);
    match view {
        View::Cover => cover(&mut d, &mut s),
        _ => shape(&mut d, &mut s, view)?,
    }
    let a = row.settings.text("a").map(str::trim).filter(|t| !t.is_empty());
    if let Some(text) = a {
        match g.point(row, text) {
            Ok((p, rough)) => {
                let dec = decimal(row, text);
                if !mark(&mut d, &[view], &p, &Layer { role: Role::Result, name: format!("[{}] の類", g.text(&p, dec)), ..Default::default() }) {
                    s.note("類の点の間隔が画面より細かいので、点は描いていません（拡大すると出ます）");
                }
                s.note(format!("点 a = {} の類の代表は {}{}", g.text(&p, dec), g.text(&g.representative(&p), dec), rough_note(rough || g.rough)));
            }
            Err(e) => s.note(format!("点 a: {e}")),
        }
    }
    explain(&g, view, &mut s);
    let texts = stages(&g);
    d.finish(&mut s, &*texts);
    offer_zoom(row, &mut s);
    Ok(s)
}

/// 図の大きさが表示範囲の 1/20 より小さければ、「図に合わせて拡大」のボタンを付ける（ℝ/ℤ の円は直径 0.32 で、はじめの表示範囲では点に見える）
fn offer_zoom(row: &Row, s: &mut Scene) {
    let mut ends = [[f64::INFINITY, f64::NEG_INFINITY]; 3];
    for p in s.lines.iter().chain(&s.fills).chain(&s.points).flat_map(|l| l.points.chunks_exact(3)).filter(|p| p[0].is_finite()) {
        for (e, v) in ends.iter_mut().zip(p) {
            *e = [e[0].min(*v), e[1].max(*v)];
        }
    }
    let axes = if row.flat { 2 } else { 3 };
    let long = ends[..axes].iter().map(|e| e[1] - e[0]).fold(0.0, f64::max);
    let small = (0..axes).all(|k| ends[k][1] - ends[k][0] < 0.05 * (row.view[2 * k + 1] - row.view[2 * k]));
    if long > 0.0 && long.is_finite() && small {
        let mid = |k: usize| 0.5 * (ends[k][0] + ends[k][1]);
        s.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom([mid(0), mid(1), mid(2), 0.65 * long]) });
    }
}

fn rough_note(rough: bool) -> &'static str {
    if rough { "（小数で計算したので、誤差の範囲で）" } else { "" }
}

/// 式の下の読み方
fn explain(g: &Quot, view: View, s: &mut Scene) {
    let l = number_text(g.around());
    match (g.axes.len(), view) {
        (1, View::Glued) if g.all(Axis::Real) => s.note(format!("数 x の類は、角 2πx{} の所。x と x + {l} は同じ点", if l == "1" { String::new() } else { format!("/{l}") })),
        (1, View::Domain) if g.all(Axis::Real) => s.note(format!("区間 [0, {l})。右の端 {l} は 0 と同じ点")),
        (1, View::Cover) => s.note(format!("{l} ずつ離れた点が、同じ類")),
        (2, View::Glued) if g.torus() => s.note("トーラスの大きさは見やすく決めたもの。長さは、平らな平行四辺形で測ります"),
        (2, View::Domain) => s.note("同じ色の辺どうしが、矢印の向きに貼り合わさって 1 本になります"),
        _ => {}
    }
    if g.torus() && g.all(Axis::Real) {
        s.note("オイラー標数 χ = 0・向き付け可能");
    }
    if g.axes.len() == 2 && g.all(Axis::Whole) {
        let (m, n) = lattice::whole(&g.int).shape();
        let part = |k: i128| if k == 0 { "ℤ".into() } else { format!("ℤ/{k}ℤ") };
        s.note(format!("{}{} と同じ形の群", if m == 1 { String::new() } else { format!("{}×", part(m)) }, part(n)));
    }
}

/// 高さの範囲（円柱の軸の向き）: 貼った形は z の表示範囲、平らな帯は表示範囲の四隅を軸に写したもの
fn heights(row: &Row, g: &Quot, view: View) -> (f64, f64) {
    let v = &row.view;
    if view == View::Glued {
        return (v[4], v[5]);
    }
    let h = [[v[0], v[2]], [v[1], v[2]], [v[1], v[3]], [v[0], v[3]]].map(|c| g.spot(c)[1]);
    (h.iter().copied().fold(f64::INFINITY, f64::min), h.iter().copied().fold(f64::NEG_INFINITY, f64::max))
}

/// 貼った形・基本の領域
fn shape(d: &mut Drawing, s: &mut Scene, view: View) -> Result<(), String> {
    let (row, g) = (d.row, d.quot);
    let real = g.all(Axis::Real);
    let main = || Layer { role: Role::Main, ..Default::default() };
    let faint = |name: &str| Layer { role: Role::Faint, name: name.into(), ..Default::default() };
    if g.axes.len() == 1 {
        let mut round = Vec::new();
        fine(&mut round, ([0.0, 0.0], [1.0, 0.0]), view, false);
        round.pop();
        if real {
            d.line(view, main(), round);
            let end = |role| Layer { role, tone: 1, ..Default::default() };
            if view == View::Glued {
                // 貼る前は両端の 2 点、貼ると 1 点
                d.point(view, end(Role::Aux).named("貼る点"), [[0.0, 0.0], [1.0, 0.0]]);
            } else {
                d.point(view, end(Role::Closed).named("同じ点"), [[0.0, 0.0]]);
                d.point(view, end(Role::Open), [[1.0, 0.0]]);
                s.labels.push(Label { at: d.place(view, [1.0, 0.0], 1.0), text: "0 と同じ点".into(), role: Role::Aux });
            }
        } else if g.all(Axis::Rational) {
            d.line(view, faint("閉包"), round);
            let (px, _) = pixel(row);
            let (q, list) = rationals(row, 0.0, g.around(), 5.0 * px);
            let (list, l) = (list.into_iter().filter(|x| *x < g.around()), g.around());
            let at: Vec<V2> = list.map(|x| [x / l, 0.0]).collect();
            s.note(format!("分母 {q} 以下の {} 個の類。有理数の類は、円周のどの弧にも詰まっています", at.len()));
            d.point(view, main().named(&format!("分母 {q} 以下")), at);
        } else {
            clock(d, s, view, round);
        }
        return Ok(());
    }
    let (lo, hi) = if g.torus() { (0.0, 1.0) } else { heights(row, g, view) };
    // 面（点・線だけの商では、その土台としてごく薄く）
    let (ns, nt) = match (view, g.torus(), row.coarse) {
        (View::Glued, true, false) => (48, 24),
        (View::Glued, true, true) => (24, 12),
        (View::Glued, false, _) => (64, 1),
        _ => (1, 1),
    };
    let corner = |i: usize, j: usize| Some([i as f64 / ns as f64, lo + (hi - lo) * j as f64 / nt as f64]);
    let mut at = Vec::with_capacity(6 * ns * nt);
    for i in 0..ns {
        for j in 0..nt {
            at.extend([corner(i, j), corner(i + 1, j), corner(i + 1, j + 1), corner(i, j), corner(i + 1, j + 1), corner(i, j + 1)]);
        }
    }
    let role = match (real, view) {
        (true, View::Domain) => Role::Main,
        (true, _) => Role::Aux,
        _ => Role::Faint,
    };
    d.fills.push(Piece { view, layer: Layer { role, ..Default::default() }, at });
    if real && view == View::Glued {
        // 平らなときの升目（貼ると、曲がり方が見える）
        let mut at = Vec::new();
        for k in 1..8 {
            let u = f64::from(k) / 8.0;
            fine(&mut at, ([u, lo], [u, hi]), view, g.tube());
            fine(&mut at, ([0.0, lo + (hi - lo) * u], [1.0, lo + (hi - lo) * u]), view, g.tube());
        }
        d.line(view, faint(""), at);
    }
    edges(d, view, (lo, hi));
    if g.all(Axis::Whole) {
        grid_points(d, s, view, (lo, hi));
    } else if g.all(Axis::Rational) {
        rational_points(d, s, view, (lo, hi));
    } else if !real {
        let mut at = Vec::new();
        for (p, q) in strands(row, g, (lo, hi)).ok_or("割る側の整数が大きすぎます")? {
            for piece in cut(p, q, g.tube()) {
                fine(&mut at, piece, view, g.tube());
            }
        }
        d.line(view, main(), at);
    }
    Ok(())
}

/// 貼り合わせる辺（向かい合う辺は同じ色・同じ向きの矢印）
fn edges(d: &mut Drawing, view: View, (lo, hi): (f64, f64)) {
    let g = d.quot;
    // (初めの点, 終わりの点) の組: a は t = 0 と 1、b は s = 0 と 1
    let across = [([0.0, lo], [0.0, hi]), ([1.0, lo], [1.0, hi])];
    let along = [([0.0, 0.0], [1.0, 0.0]), ([0.0, 1.0], [1.0, 1.0])];
    let list: &[(&str, u8, [(V2, V2); 2])] = if g.torus() { &[("a", 1, along), ("b", 2, across)] } else { &[("a", 1, across)] };
    for (tag, tone, pair) in list {
        let mut at = Vec::new();
        for (p, q) in pair {
            fine(&mut at, (*p, *q), view, g.tube());
            // 平らなときだけ、真ん中に矢印（貼った形では、色で分かる）
            if view == View::Domain {
                let on = |u: f64| [p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u];
                d.arrows.push((view, Arrow { tone: *tone, tag: tag.to_string(), ..Default::default() }, on(0.35), on(0.58)));
            }
        }
        d.line(view, Layer { role: Role::Main, tone: *tone, name: format!("貼る辺 {tag}"), ..Default::default() }, at);
    }
}

/// ℤ/nℤ: 円周の上の n 点（時計）
fn clock(d: &mut Drawing, s: &mut Scene, view: View, round: Vec<Option<V2>>) {
    let (row, g) = (d.row, d.quot);
    let n = g.count();
    let (px, _) = pixel(row);
    let faint = Layer { role: Role::Faint, ..Default::default() };
    if px > 0.5 {
        d.line(view, Layer { role: Role::Main, ..Default::default() }, round);
        return s.note("点の間隔が画面より細かいので、1 つずつ描く代わりに線にしました（拡大すると分かれます）");
    }
    if view == View::Glued {
        d.line(view, faint, round);
    }
    // 画面の外の点は、▶ で動かさないほど多いときには作らない
    let many = n > MOVING as i128;
    let job = crate::timing::job();
    let mut at: Vec<V2> = Vec::new();
    let v = row.view;
    for j in 0..n {
        let p = [j as f64 / n as f64, 0.0];
        if many {
            if j % 4096 == 0 && job.out_of_time() {
                crate::timing::note_unfinished(&format!("{j} 個目の点まで"));
                break;
            }
            let q = d.place(view, p, 1.0);
            if (0..2).any(|k| q[k] < v[2 * k] || q[k] > v[2 * k + 1]) {
                continue;
            }
        }
        at.push(p);
    }
    let mut layer = Layer::new(Role::Main, &[]);
    if n <= COLORS {
        layer = layer.colored((0..n).map(|j| j as f32).collect(), Palette::Class);
    }
    if n <= NUMBERED {
        // 長さ 0 の矢印の字は、▶ で点と一緒に動く
        for (j, p) in at.iter().enumerate() {
            d.arrows.push((view, Arrow { tag: j.to_string(), ..Default::default() }, *p, *p));
        }
    }
    d.point(view, layer, at);
    let Some(text) = row.settings.text("step").map(str::trim).filter(|t| !t.is_empty()) else { return };
    let k = match row.number(text, "+k の k") {
        Ok(k) if k.fract() == 0.0 && k.abs() < 9e15 => k as i128,
        Ok(_) => return s.note("+k の k は、整数にしてください"),
        Err(e) => return s.note(e),
    };
    let turns = lattice::gcd_ext(n, k).0;
    if k.rem_euclid(n) == 0 {
        return s.note(format!("+{k} は、どの点も動かしません"));
    }
    if n <= 2000 {
        for j in 0..n {
            let on = |j: i128| [j.rem_euclid(n) as f64 / n as f64, 0.0];
            d.arrows.push((view, Arrow { role: Role::Aux, tone: 1, ..Default::default() }, on(j), on(j + k)));
        }
    }
    s.note(match turns {
        1 => format!("+{k} を繰り返すと、{n} 個すべてを 1 つの輪で回ります"),
        g => format!("+{k} を繰り返すと、{g} 個の輪に分かれます（1 つの輪に {} 個。gcd({n}, {k}) = {g}）", n / g),
    });
}

/// ℤ² の商の点と、隣（+ (1, 0)・+ (0, 1)）を結ぶ線
fn grid_points(d: &mut Drawing, s: &mut Scene, view: View, (lo, hi): (f64, f64)) {
    let (row, g) = (d.row, d.quot);
    let (px, pixels) = pixel(row);
    let mut at: Vec<V2> = Vec::new();
    let mut classes = 0;
    let crowded;
    if g.torus() {
        let n = g.count();
        classes = n;
        let area = if view == View::Glued { TAU * TAU * RING * TUBE } else { g.area() };
        crowded = (area / n as f64).sqrt() < 2.0 * px || n as f64 > pixels;
        if !crowded {
            let h = lattice::whole(&g.int);
            for x in 0..h.a {
                for y in 0..h.d {
                    let (c, n) = lattice::cell(g.int[0], g.int[1], [x, y]);
                    at.push(c.map(|c| c as f64 / n as f64));
                }
            }
        }
    } else {
        // 1 方向だけで割る: 高さは gcd の倍数の列で、1 つの高さに gcd 個
        let [p, q] = g.int[0];
        let (e, u, v) = lattice::gcd_ext(p, q);
        let l = g.around();
        let gap = e as f64 / l;
        let rows = ((hi - lo) / gap).max(0.0) + 1.0;
        crowded = gap < 2.0 * px || l / e as f64 <= 2.0 * px || rows * e as f64 > pixels;
        if !crowded {
            // 高さ 1 段分の移動 (−v, u): p·u − q·(−v) = e
            let up = g.spot([-v as f64, u as f64])[1];
            let (k0, k1) = (lo / up, hi / up);
            for k in k0.min(k1).ceil() as i64..=k0.max(k1).floor() as i64 {
                let base = g.spot([(-v * i128::from(k)) as f64, (u * i128::from(k)) as f64]);
                at.extend((0..e).map(|i| [wrap(base[0] + i as f64 / e as f64), base[1]]));
            }
        }
    }
    if crowded {
        if let Some(f) = d.fills.last_mut() {
            f.layer.role = Role::Aux;
        }
        return s.note("点の間隔が画面より細かいので、1 つずつ描く代わりに塗りつぶしました");
    }
    if at.len() <= MOVING / 4 {
        let mut lines = Vec::new();
        for p in &at {
            for e in [[1.0, 0.0], [0.0, 1.0]] {
                let step = g.spot(e);
                for piece in cut(*p, [p[0] + step[0], p[1] + step[1]], g.tube()) {
                    fine(&mut lines, piece, view, g.tube());
                }
            }
        }
        d.line(view, Layer { role: Role::Faint, name: "隣".into(), ..Default::default() }, lines);
    }
    let mut layer = Layer::new(Role::Main, &[]);
    if (1..=COLORS).contains(&classes) {
        layer = layer.colored((0..classes).map(|j| j as f32).collect(), Palette::Class);
    }
    d.point(view, layer, at);
}

/// ℚ の分母の上限（⚙ `q`。無ければ、平均の間隔が gap ほどになる数）と、[lo, hi] の分数
fn rationals(row: &Row, lo: f64, hi: f64, gap: f64) -> (i64, Vec<f64>) {
    let q = row.settings.number("q", 0.0);
    // 分母 q 以下の分数の間隔は平均 π²/(3q²)
    let mut q = if q >= 1.0 { q } else { (3.29 / gap).sqrt() }.clamp(1.0, 1e9) as i64;
    let most = ((hi - lo) / (0.25 * gap)).clamp(64.0, 1e6) as usize;
    loop {
        match fractions(lo, hi, q, most) {
            Some(v) => return (q, v),
            None if q <= 1 => return (q, Vec::new()),
            None => q = (q / 2).max(1),
        }
    }
}

fn rational_points(d: &mut Drawing, s: &mut Scene, view: View, (lo, hi): (f64, f64)) {
    let (row, g) = (d.row, d.quot);
    // 領域を囲む長方形
    let corners = [[0.0, lo], [1.0, lo], [1.0, hi], [0.0, hi]].map(|c| g.plane(c));
    let range = |k: usize| corners.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), c| (a.min(c[k]), b.max(c[k])));
    let (x, y) = (range(0), range(1));
    let gap = ((x.1 - x.0).max(y.1 - y.0) / 24.0).max(9.0 * pixel(row).0);
    let (q, xs) = rationals(row, x.0, x.1, gap);
    let (_, ys) = rationals(row, y.0, y.1, gap);
    let mut at = Vec::new();
    for y in &ys {
        for x in &xs {
            let [s, t] = g.spot([*x, *y]);
            let inside = |v: f64| (-1e-9..1.0 - 1e-9).contains(&v);
            if inside(s) && (g.tube() || inside(t)) {
                at.push([s, t]);
            }
        }
    }
    s.note(format!("描いたのは、2 つの座標の分母が {q} 以下の {} 個の類。どの場所にも詰まっています", at.len()));
    d.point(view, Layer { name: format!("分母 {q} 以下"), ..Default::default() }, at);
}

/// ℤ×ℝ・ℝ×ℤ の商の線（$(s, t)$ の座標の線分）。整数の軸の値 j ごとに 1 本
fn strands(row: &Row, g: &Quot, (lo, hi): (f64, f64)) -> Option<Vec<(V2, V2)>> {
    let (w, r) = if g.axes[0] == Axis::Whole { (0, 1) } else { (1, 0) };
    let at = |j: f64, u: f64| {
        let mut p = [0.0; 2];
        (p[w], p[r]) = (j, u);
        g.spot(p)
    };
    let jump = g.basis.iter().map(|v| int(&v[w])).collect::<Option<Vec<_>>>()?;
    let near = |k: usize| g.near[k][r];
    if g.torus() {
        // 整数の軸の成分が gcd と 0 の基底に直す: 線は gcd 本で、1 本の長さは |det| / gcd
        let (m, ..) = lattice::gcd_ext(jump[0], jump[1]);
        let long = g.area() / m as f64;
        return Some((0..m).map(|j| (at(j as f64, 0.0), at(j as f64, long))).collect());
    }
    if jump[0] == 0 {
        // 実数の軸に沿って貼る: 輪の列（高さは整数の軸の値）
        let up = g.up()[w];
        let (a, b) = ((lo * up).min(hi * up), (lo * up).max(hi * up));
        if b - a > 0.5 * pixel(row).1.sqrt() {
            return Some(Vec::new());
        }
        return Some((a.ceil() as i64..=b.floor() as i64).map(|j| (at(j as f64, 0.0), at(j as f64, near(0).abs()))).collect());
    }
    // 線は |m| 本。高さ lo から hi まで
    let height = |j: f64, u: f64| at(j, u)[1];
    Some(
        (0..jump[0].abs())
            .map(|j| {
                let j = j as f64;
                let (h0, slope) = (height(j, 0.0), height(j, 1.0) - height(j, 0.0));
                (at(j, (lo - h0) / slope), at(j, (hi - h0) / slope))
            })
            .collect(),
    )
}

/// 元の点の見方: 割る前の集合と、貼り合わせで移り合う領域の境目
fn cover(d: &mut Drawing, s: &mut Scene) {
    let (row, g) = (d.row, d.quot);
    let v = row.view;
    let spot = |x: f64, y: f64| Some(g.spot([x, y]));
    let main = || Layer { role: Role::Main, ..Default::default() };
    let (px, pixels) = pixel(row);
    if g.axes.len() == 1 {
        let ends = translates(row, g, [0.0; 2]);
        if g.all(Axis::Whole) && px <= 0.5 {
            let list: Vec<f64> = (v[0].ceil() as i64..=v[1].floor() as i64).map(|x| x as f64).collect();
            let n = g.count();
            let mut layer = main();
            if n <= COLORS {
                layer = layer.colored(list.iter().map(|x| (*x as i128).rem_euclid(n) as f32).collect(), Palette::Class);
            }
            d.point(View::Cover, layer, list.iter().map(|x| g.spot([*x, 0.0])));
        } else {
            d.line(View::Cover, Layer { role: if g.all(Axis::Real) { Role::Main } else { Role::Faint }, ..Default::default() }, vec![spot(v[0], 0.0), spot(v[1], 0.0)]);
            if let Some(ends) = ends {
                d.point(View::Cover, Layer { role: Role::Aux, tone: 1, name: "0 の類".into(), ..Default::default() }, ends.into_iter().map(|p| g.spot(p)).collect::<Vec<_>>());
            }
        }
        return;
    }
    // 領域の 1 つを塗り、境目の線を全部に引く
    let far = 2.0 * v[..4].iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let (lo, hi) = if g.torus() { (0.0, 1.0) } else { heights(row, g, View::Domain) };
    let [p, q, r, t] = [[0.0, lo], [1.0, lo], [1.0, hi], [0.0, hi]].map(Some);
    d.fills.push(Piece { view: View::Cover, layer: Layer { role: Role::Aux, name: "基本の領域".into(), ..Default::default() }, at: vec![p, q, r, p, r, t] });
    let corners = [[v[0], v[2]], [v[1], v[2]], [v[1], v[3]], [v[0], v[3]]].map(|c| g.spot(c));
    let range = |k: usize| corners.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), c| (a.min(c[k]), b.max(c[k])));
    let (cs, ct) = (range(0), range(1));
    // 隣の境目との幅が画素より詰まれば、線は引かない
    let wide = |k: usize| if g.torus() { g.area() / g.near[1 - k][0].hypot(g.near[1 - k][1]) } else { g.around() };
    let mut at = Vec::new();
    if wide(0) > 3.0 * px {
        let t = if g.torus() { ct } else { (-far, far) };
        for k in cs.0.ceil() as i64..=cs.1.floor() as i64 {
            at.extend([Some([k as f64, t.0]), Some([k as f64, t.1]), None]);
        }
    }
    if g.torus() && wide(1) > 3.0 * px {
        for k in ct.0.ceil() as i64..=ct.1.floor() as i64 {
            at.extend([Some([cs.0, k as f64]), Some([cs.1, k as f64]), None]);
        }
    }
    d.line(View::Cover, Layer { role: Role::Aux, name: "移り合う領域の境目".into(), ..Default::default() }, at);
    if g.all(Axis::Whole) && px <= 0.5 && (v[1] - v[0]) * (v[3] - v[2]) <= pixels {
        let mut list = Vec::new();
        let mut class = Vec::new();
        let h = lattice::whole(&g.int);
        for y in v[2].ceil() as i64..=v[3].floor() as i64 {
            for x in v[0].ceil() as i64..=v[1].floor() as i64 {
                list.push(g.spot([x as f64, y as f64]));
                let c = h.class([i128::from(x), i128::from(y)]);
                class.push((c[0] * h.d + c[1]) as f32);
            }
        }
        let layer = if g.torus() && g.count() <= COLORS { main().colored(class, Palette::Class) } else { main() };
        d.point(View::Cover, layer, list);
    } else if !g.all(Axis::Real) && !g.all(Axis::Rational) {
        let w = usize::from(g.axes[0] != Axis::Whole);
        let mut at = Vec::new();
        if px <= 0.5 {
            for j in v[2 * w].ceil() as i64..=v[2 * w + 1].floor() as i64 {
                let on = |u: f64| if w == 0 { spot(j as f64, u) } else { spot(u, j as f64) };
                let r = 2 * (1 - w);
                at.extend([on(v[r]), on(v[r + 1]), None]);
            }
        }
        d.line(View::Cover, main(), at);
    }
    s.note("どの領域も、同じ類の点を 1 つずつ持っています");
}

// ---------------------------------------------------------------------------
// 類の行
// ---------------------------------------------------------------------------

fn class_row(row: &Row, list: &[(String, Written)]) -> Result<Scene, String> {
    let g = Quot::new(row, &list[0].1)?;
    if list.iter().any(|c| c.1.factors != list[0].1.factors) {
        return Err("違う商の類どうしは比べられません。下付きを同じ商にしてください".into());
    }
    if let [(text, _)] = list {
        if trace::moves(row, text) {
            return trace::curve_row(row, &g, text);
        }
    }
    let mut points = Vec::new();
    let mut rough = g.rough;
    for (text, _) in list {
        let (p, r) = g.point(row, text)?;
        rough |= r;
        points.push(p);
    }
    let dec = list.iter().any(|c| decimal(row, &c.0));
    let name = |p: &[Term]| format!("[{}]", g.text(p, dec));
    let mut s = match points.as_slice() {
        [p, q] => {
            let same = g.same(p, q);
            let sign = if same { "=" } else { "≠" };
            let far = if !same && g.all(Axis::Real) { format!("。平らな距離 {}", number_text(g.distance(p, q))) } else { String::new() };
            Scene::new(format!("{}（{} {sign} {}{far}）{}", if same { "同じ類" } else { "違う類" }, name(p), name(q), rough_note(rough)))
        }
        _ => Scene::new(format!("{} の類（{} の点。代表 {}）{}", name(&points[0]), g.label, g.text(&g.representative(&points[0]), dec), rough_note(rough))),
    };
    if !row.draw {
        return Ok(s);
    }
    if let [p] = points.as_slice() {
        s.note(from_representative(&g, p, dec));
    }
    let views = moves::followed(row, &g);
    let mut d = Drawing::new(row, &g);
    for (k, p) in points.iter().enumerate() {
        // 同じ類なら 1 つだけ。画面で重なる違う類は、大きい点の中に小さい点
        if k > 0 && g.same(&points[0], p) {
            break;
        }
        let look = Layer { role: if k == 0 { Role::Closed } else { Role::Aux }, tone: k as u8, name: if points.len() > 1 { name(p) } else { String::new() }, ..Default::default() };
        if !mark(&mut d, &views, p, &look) {
            s.note("類の点の間隔が画面より細かいので、点は描いていません（拡大すると出ます）");
        }
        s.handles.extend(moves::handles(&d, &views, &list[k].0, p));
    }
    d.finish(&mut s, &|_| String::new());
    // 商の行と一緒に動くので、文は出さない
    if let Some(f) = &mut s.frames {
        f.texts.clear();
    }
    Ok(s)
}

/// 元の値と代表の差（足した格子の元）: `7/4 − 3/4 = 1`・`(9/4, −1/2) − (1/4, 1/2) = (2, −1)`。基底が 2 本なら、その何倍ずつの和かも
fn from_representative(g: &Quot, p: &[Term], decimal: bool) -> String {
    let base = g.representative(p);
    let gap: Vec<Term> = p.iter().zip(&base).map(|(a, b)| sub(a.clone(), b.clone())).collect();
    let bracket = |p: &[Term]| Some(g.text(p, decimal)).map(|t| if g.complex && t.contains(' ') { format!("({t})") } else { t }).unwrap_or_default();
    let times: Vec<String> = g.coords(p).0.iter().map(|c| term_text(&floor(c), false)).collect();
    // 基底が (1, 0)・(0, 1) なら、差の成分がそのまま何倍か
    let plain = g.near == [[1.0, 0.0], [0.0, 1.0]] || gap.iter().all(zero);
    let sum = if times.len() == 2 && !plain { format!("（割る側の生成元の {} 倍の和）", times.join(" と ")) } else { String::new() };
    format!("代表との差: {} − {} = {}{sum}", bracket(p), bracket(&base), g.text(&gap, decimal))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_read() {
        let left = |t: &str| written(t).map(|w| w.factors.iter().map(|f| (f.left.iter().collect::<String>(), f.right.clone().unwrap_or_default())).collect::<Vec<_>>());
        let one = |a: &str, b: &str| Some(vec![(a.to_string(), b.to_string())]);
        assert_eq!(left("ℝ/ℤ"), one("ℝ", "ℤ"));
        assert_eq!(left("ℝ/((1)/(2))ℤ"), one("ℝ", "((1)/(2))ℤ"));
        assert_eq!(left("((ℝ^(2))/(ℤ×ℤ))"), one("ℝℝ", "(ℤ×ℤ)"));
        assert_eq!(left("(ℤ/2ℤ)^(2)").map(|v| v.len()), Some(2));
        assert_eq!(left("ℤ/4ℤ×ℤ/5ℤ").map(|v| v.len()), Some(2));
        for no in ["x/2", "ℝ", "f/g", "x∈ℝ/2", "ℝ×ℤ", "((x)/(ℤ))", "ℝ∖ℤ/2", "1/ℤ"] {
            assert_eq!(left(no), None, "{no}");
        }
    }

    #[test]
    fn texts_are_easy_to_read() {
        assert_eq!(pretty("ℝ^(2)/⟨(1,0),(((1)/(2)),1)⟩"), "ℝ²/⟨(1, 0), (1/2, 1)⟩");
        assert_eq!(pretty("ℝ/2 pi ℤ"), "ℝ/2πℤ");
        assert_eq!(pretty("ℝ/((1)/(2))ℤ"), "ℝ/(1/2)ℤ");
        assert_eq!(pretty("ℝ^(2)/⟨(2,0),(((1)/(2)),((3)/(2)))⟩"), "ℝ²/⟨(2, 0), (1/2, 3/2)⟩");
        assert_eq!(pretty("(ℝ^(2))/(ℤ×ℤ)"), "ℝ²/ℤ²");
        assert_eq!(pretty("ℝ/ sqrt(2)ℤ"), "ℝ/√(2)ℤ");
    }

    #[test]
    fn segments_are_cut_at_the_seams() {
        // (0.5, 0.5) → (1.5, 1.0): s = 1 で切れる
        let v = cut([0.5, 0.5], [1.5, 1.0], false);
        assert_eq!(v, vec![([0.5, 0.5], [1.0, 0.75]), ([0.0, 0.75], [0.5, 1.0])]);
        // 端が枠の上なら切らない
        assert_eq!(cut([0.75, 0.0], [1.0, 0.0], false).len(), 1);
        assert_eq!(cut([0.75, 0.0], [0.75, 3.5], true).len(), 1);
    }

    #[test]
    fn the_torus_closes_up() {
        let (a, b) = ([1.0, 0.0], [0.5, 1.5]);
        for q in [0.5, 1.0] {
            for s in [0.0, 0.3] {
                let (p, r) = (torus(a, b, [s, 0.0], q), torus(a, b, [s, 1.0], q));
                assert!((0..3).all(|k| (p[k] - r[k]).abs() < 1e-9), "{p:?} {r:?}");
            }
        }
        let (p, r) = (torus(a, b, [0.0, 0.3], 1.0), torus(a, b, [1.0, 0.3], 1.0));
        assert!((0..3).all(|k| (p[k] - r[k]).abs() < 1e-9), "{p:?} {r:?}");
        let ring = p[0].hypot(p[1]) - RING;
        assert!((ring.hypot(p[2]) - TUBE).abs() < 1e-9);
    }
}
