//! 集合の包含の主張の行（文書 21 の RD14・D20）: `A ⊆ B`・`A ⊂ B`（⊆ と同じ。等しくてもよい）・`A ⊊ B`・`A ⊇ B`・`A ⊄ B`・`A ⊈ B` と、
//! 鎖 `A ⊆ B ⊆ C`・`=` と混ぜた鎖（`=` は集合どうしの等しさ）。カンマで並べた項目も、関係ごとに確かめる。
//!
//! - 有限集合・区間・数の集合（ℕ ⊆ ℤ ⊆ ℚ ⊆ ℝ ⊆ ℂ。ℕ は 1 から）・空集合は正確に、条件の集合は表示範囲の格子
//!   （1 次元は 1001 点、2 次元は 101 × 101、3 次元は 41³）と、条件の境目・角・孤立した点（[`points`]。#387）で確かめる
//! - 式の形だけで分かる包含（$A \subseteq A \cup B$・$A \cap B \subseteq A$・$A \setminus B \subseteq A$・$A \subseteq A$）は正確。左の和集合は 1 つずつ調べる
//!   （$A \cup \{(2, 0)\} \subseteq A$ の孤立した点は、有限集合として正確に調べる）
//! - 文の使い分け: 正確に確かめた「成り立つ（真）」には何も付けない。標本に反例が無かっただけの「成り立つ（真）」には
//!   「（表示範囲の格子で確かめました。反例は見つからなかったが、証明ではない）」。偽なら説明に反例「4 は左にあって右にありません」と、
//!   格子の点なら「（表示範囲の格子で確かめました）」、境目・角・孤立した点なら「（条件の境目の点で確かめました）」
//! - 定義の無い名前（$\mathcal O_X$・$P$・$I_1$）が片側にあれば確かめず、誤り「集合 O_X の定義がありません」

use crate::equation::{coord_index, Plot};
use crate::eval::{Params, Program};
use crate::parser::{parse_set, parse_system_with, Expr, SetE, SUBSET_CHARS};
use super::points::{self, Members};
use num_complex::Complex64 as C;

/// 包含の関係
#[derive(Clone, Copy, PartialEq, Eq)]
enum SetRel {
    /// ⊆・⊂（D20: ⊂ は等しくてもよい）
    SubEq,
    /// ⊊
    Sub,
    /// ⊇・⊃
    SupEq,
    /// ⊋
    Sup,
    /// ⊄・⊈
    NotSub,
    /// ⊅・⊉
    NotSup,
    /// 集合どうしの =
    Equal,
}

impl SetRel {
    fn of(c: char) -> Option<SetRel> {
        Some(match c {
            '⊆' | '⊂' => SetRel::SubEq,
            '⊊' => SetRel::Sub,
            '⊇' | '⊃' => SetRel::SupEq,
            '⊋' => SetRel::Sup,
            '⊄' | '⊈' => SetRel::NotSub,
            '⊅' | '⊉' => SetRel::NotSup,
            '=' => SetRel::Equal,
            _ => return None,
        })
    }
}

/// どうやって確かめたか
#[derive(Clone, Copy, PartialEq, Eq)]
enum How {
    /// 正確（有限集合・区間・式の形）
    Exact,
    /// 表示範囲の格子（整数）
    Grid,
    /// 条件の境目・角・孤立した点
    Edge,
}

/// 一方が他方に含まれるかの答え
struct Check {
    holds: bool,
    /// 含まれないときの、左にあって右に無い点の文
    witness: Option<String>,
    /// その点（原点に近いものを選ぶため）
    point: Vec<f64>,
    how: How,
    /// 左の集合に、調べる点が 1 つも無かった
    empty: bool,
    /// 左の和集合の一部に、調べる点が無かった
    skipped: bool,
}

impl Check {
    fn exact(holds: bool, witness: Option<String>) -> Check {
        Check { holds, witness: if holds { None } else { witness }, point: Vec::new(), how: How::Exact, empty: false, skipped: false }
    }

    fn sampled(point: Option<Vec<f64>>, how: How) -> Check {
        Check { holds: point.is_none(), witness: point.as_deref().map(point_text), point: point.unwrap_or_default(), how, empty: false, skipped: false }
    }

    /// 左の和集合の 2 つの答えを合わせる（偽なら、原点に近い反例）
    fn both(self, other: Check) -> Check {
        let norm = |c: &Check| c.point.iter().map(|v| v * v).sum::<f64>();
        match (self.holds, other.holds) {
            (false, false) => if norm(&other) < norm(&self) { other } else { self },
            (false, true) => self,
            (true, false) => other,
            (true, true) => Check {
                how: if self.how == How::Exact && other.how == How::Exact { How::Exact } else { How::Grid },
                empty: self.empty && other.empty,
                skipped: self.skipped || other.skipped || self.empty != other.empty,
                ..Check::exact(true, None)
            },
        }
    }
}

/// 関係 1 つの答え
struct Verdict {
    holds: bool,
    why: Option<String>,
    /// 決め手の確かめ方
    how: How,
    /// 標本に反例が無かったことだけが理由か（証明ではない）
    unproven: bool,
    skipped: bool,
}

/// 括弧の外に包含の記号がある行なら、包含の主張として確かめた結果。そうでなければ None
pub(crate) fn subset_row(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    let chars: Vec<char> = source.chars().collect();
    let mut depth = 0i32;
    let mut found = false;
    for &c in &chars {
        match c {
            '(' | '[' | '{' | '⟦' | '⦃' => depth += 1,
            ')' | ']' | '}' | '⟧' | '⦄' => depth -= 1,
            c if depth == 0 && SUBSET_CHARS.contains(c) => found = true,
            _ => {}
        }
    }
    if !found {
        return None;
    }
    Some(subset_claim(&chars, source, params))
}

fn subset_claim(chars: &[char], source: &str, params: &Params) -> Result<Plot, String> {
    // 項目（カンマ）と、関係で区切った集合の文字
    let mut items: Vec<(Vec<String>, Vec<char>)> = vec![(vec![String::new()], Vec::new())];
    let mut depth = 0i32;
    for &c in chars {
        match c {
            '(' | '[' | '{' | '⟦' | '⦃' => depth += 1,
            ')' | ']' | '}' | '⟧' | '⦄' => depth -= 1,
            _ => {}
        }
        let item = items.last_mut().unwrap();
        if depth == 0 && c == ',' {
            items.push((vec![String::new()], Vec::new()));
        } else if depth == 0 && SetRel::of(c).is_some() {
            item.1.push(c);
            item.0.push(String::new());
        } else {
            item.0.last_mut().unwrap().push(c);
        }
    }
    let _ = source;
    let names = crate::expand::names();
    // 全部の集合を読み、先に定義の無い名前を探す（読めない集合の誤りより先に）
    let mut parsed: Vec<Vec<Result<SetE, String>>> = Vec::new();
    for (sets, _) in &items {
        let mut row = Vec::new();
        for text in sets {
            let text = text.trim();
            let set = parse_set(text, &names).map_err(|e| e.message.clone());
            if let Some(n) = undefined_name(text, set.as_ref().ok(), params) {
                return Err(format!("集合 {n} の定義がありません"));
            }
            row.push(set);
        }
        parsed.push(row);
    }
    let mut relations = Vec::new();
    for ((sets, rels), row) in items.iter().zip(&parsed) {
        if rels.is_empty() {
            return Err(format!("包含の行の項目「{}」に関係（⊆・⊂・=）がありません", sets[0].trim()));
        }
        for (k, &c) in rels.iter().enumerate() {
            let side = |j: usize| -> Result<SetE, String> {
                row[j].clone().map_err(|e| {
                    let t = sets[j].trim();
                    if t.contains('…') { "… を含む包含の鎖は確かめられません（集合を全部書いてください）".to_string() } else { format!("集合「{t}」を読めません: {e}") }
                })
            };
            relations.push((c, side(k)?, side(k + 1)?));
        }
    }
    if relations.iter().any(|(c, ..)| *c == '⊂' || *c == '⊃') {
        crate::ellipsis::record_note(r"\subset\ \text{を}\ \subseteq\ \text{（等しくてもよい）と読みました}".into());
    }
    let total = relations.len();
    let (mut grid, mut unproven, mut skipped) = (false, false, false);
    let note = |how: How, grid: bool, unproven: bool, skipped: bool| {
        let base = match how {
            How::Edge if !unproven => "条件の境目の点で確かめました",
            _ if grid || unproven => "表示範囲の格子で確かめました",
            _ => return String::new(),
        };
        let doubt = if unproven { "。反例は見つからなかったが、証明ではない" } else { "" };
        let part = if skipped { "。左の集合の一部は、表示範囲に点が見つからず調べていません" } else { "" };
        format!("（{base}{doubt}{part}）")
    };
    for (k, (c, a, b)) in relations.iter().enumerate() {
        let rel = SetRel::of(*c).unwrap();
        let v = relation(rel, a, b, params)?;
        grid |= v.how == How::Grid;
        if !v.holds {
            let place = if total == 1 { String::new() } else { format!("{} つ目の {c} が成り立ちません", k + 1) };
            let detail = match (place.is_empty(), v.why) {
                (true, Some(w)) => format!(": {w}"),
                (true, None) => String::new(),
                (false, Some(w)) => format!(": {place}（{w}）"),
                (false, None) => format!(": {place}"),
            };
            crate::expand::set_kind(format!("成り立たない（偽）{detail}{}", note(v.how, grid, v.unproven, v.skipped)));
            return Ok(Plot::Multi(Vec::new()));
        }
        unproven |= v.unproven;
        skipped |= v.skipped;
    }
    crate::expand::set_kind(format!("成り立つ（真）{}", note(if grid { How::Grid } else { How::Exact }, grid, unproven, skipped)));
    Ok(Plot::Multi(Vec::new()))
}

/// 関係 1 つの真偽と、偽のときの説明
fn relation(rel: SetRel, a: &SetE, b: &SetE, params: &Params) -> Result<Verdict, String> {
    let sub = |x: &SetE, y: &SetE| -> Result<Check, String> {
        let c = subset(x, y, params)?;
        if c.empty {
            return Err("左の集合に表示範囲の格子の点が無く、包含を確かめられません".into());
        }
        Ok(c)
    };
    let left_not_right = |c: &Check| c.witness.as_ref().map(|w| format!("{w} は左にあって右にありません"));
    let right_not_left = |c: &Check| c.witness.as_ref().map(|w| format!("{w} は右にあって左にありません"));
    // 「含まれる」という答え c を使った判定（標本だけなら証明ではない）
    let by = |holds: bool, why: Option<String>, c: &Check| Verdict { holds, why, how: c.how, unproven: c.holds && c.how != How::Exact, skipped: c.skipped };
    Ok(match rel {
        SetRel::SubEq => {
            let c = sub(a, b)?;
            by(c.holds, left_not_right(&c), &c)
        }
        SetRel::SupEq => {
            let c = sub(b, a)?;
            by(c.holds, right_not_left(&c), &c)
        }
        SetRel::Sub | SetRel::Sup => {
            let (x, y) = if rel == SetRel::Sub { (a, b) } else { (b, a) };
            let c = sub(x, y)?;
            if !c.holds {
                let why = if rel == SetRel::Sub { left_not_right(&c) } else { right_not_left(&c) };
                return Ok(by(false, why, &c));
            }
            let back = sub(y, x)?;
            if back.holds {
                let both = c.both(back);
                return Ok(by(false, Some("左と右が等しい集合です（真部分集合ではありません）".to_string()), &both));
            }
            let sampled = c.how != How::Exact || back.how == How::Grid;
            Verdict { how: if sampled { How::Grid } else { How::Exact }, ..by(true, None, &c) }
        }
        SetRel::NotSub => {
            let c = sub(a, b)?;
            by(!c.holds, c.holds.then(|| "左は右に含まれます".to_string()), &c)
        }
        SetRel::NotSup => {
            let c = sub(b, a)?;
            by(!c.holds, c.holds.then(|| "右は左に含まれます".to_string()), &c)
        }
        SetRel::Equal => {
            let c = sub(a, b)?;
            if !c.holds {
                return Ok(by(false, left_not_right(&c), &c));
            }
            let d = sub(b, a)?;
            if !d.holds {
                return Ok(by(false, right_not_left(&d), &d));
            }
            let both = c.both(d);
            by(true, None, &both)
        }
    })
}

/// 名前の定義を開く段の上限（輪は定義を読む所で止めてある。#387）
const MAX_NAMES: usize = crate::expand::cycles::MAX_NESTING;

/// 集合の形（正確に比べられるもの）
enum Shape {
    Empty,
    Finite(Vec<Vec<f64>>),
    Interval { lo: f64, hi: f64, lo_open: bool, hi_open: bool },
    Numbers(char),
    Other,
}

fn shape(s: &SetE, params: &Params, depth: usize) -> Shape {
    match s {
        SetE::Empty => Shape::Empty,
        SetE::Named(n) if depth < MAX_NAMES => match crate::expand::set_def(n) {
            Some(d) => shape(&d, params, depth + 1),
            None => Shape::Other,
        },
        SetE::Finite(_) => match crate::relation::enumerate(s, params) {
            Some(v) => Shape::Finite(v),
            None => Shape::Other,
        },
        SetE::Interval { lo, hi, lo_open, hi_open } => match crate::expand::expand(lo, params)
            .ok()
            .zip(crate::expand::expand(hi, params).ok())
            .and_then(|(l, h)| numbers(&[l, h], params))
        {
            Some(v) => Shape::Interval { lo: v[0], hi: v[1], lo_open: *lo_open, hi_open: *hi_open },
            None => Shape::Other,
        },
        SetE::Numbers(c) => Shape::Numbers(*c),
        _ => Shape::Other,
    }
}

/// 数とパラメータの式の値（±∞ も）
fn numbers(items: &[Expr], params: &Params) -> Option<Vec<f64>> {
    items
        .iter()
        .map(|e| {
            let p = Program::compile_with(e, &[], params).ok()?;
            let mut out = [C::new(0.0, 0.0)];
            p.eval_batch(&[], &mut out);
            (out[0].im == 0.0 && !out[0].re.is_nan()).then_some(out[0].re)
        })
        .collect()
}

/// 数の集合の包含の順（ℕ ⊆ ℤ ⊆ ℚ ⊆ ℝ ⊆ ℂ）
fn rank(c: char) -> usize {
    "ℕℤℚℝℂ".chars().position(|x| x == c).unwrap_or(4)
}

/// 区間の中の点か
fn in_interval(x: f64, lo: f64, hi: f64, lo_open: bool, hi_open: bool) -> bool {
    (x > lo || (x == lo && !lo_open)) && (x < hi || (x == hi && !hi_open))
}

/// 名前だけの集合を、定義の中身に開く
fn open(s: &SetE) -> SetE {
    let mut s = s.clone();
    for _ in 0..MAX_NAMES {
        let SetE::Named(n) = &s else { break };
        let Some(d) = crate::expand::set_def(n) else { break };
        s = d;
    }
    s
}

/// 式の形と正確な比べ方だけで x ⊆ y と言えるか（言えなければ false。偽とは限らない）。`budget` は調べる組の数の残り
fn proves(x: &SetE, y: &SetE, params: &Params, budget: &mut usize) -> bool {
    if *budget == 0 {
        return false;
    }
    *budget -= 1;
    let (x, y) = (&open(x), &open(y));
    if x == y {
        return true;
    }
    if let Ok(Some(c)) = exact_subset(x, y, params) {
        return c.holds;
    }
    let mut go = |a: &SetE, b: &SetE| proves(a, b, params, budget);
    match x {
        SetE::Union(a, b) => return go(a, y) && go(b, y),
        SetE::Inter(a, b) if go(a, y) || go(b, y) => return true,
        SetE::Diff(a, _) if go(a, y) => return true,
        _ => {}
    }
    match y {
        SetE::Union(a, b) => go(x, a) || go(x, b),
        SetE::Inter(a, b) => go(x, a) && go(x, b),
        _ => false,
    }
}

/// x ⊆ y か（偽なら、x にあって y に無い点）
fn subset(x: &SetE, y: &SetE, params: &Params) -> Result<Check, String> {
    // 自分自身を使う定義（#387）は、式の形で「同じ集合」と答える前に止める
    if let Some(e) = [x, y].into_iter().find_map(crate::expand::broken_use) {
        return Err(e);
    }
    let lookup = crate::expand::set_def;
    // 成分の数の違う集合は、式の形で答える前に今までの誤りへ（空集合は 0 成分）
    let same_size = match (crate::logic::arity(x, &lookup), crate::logic::arity(y, &lookup)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    };
    if same_size && proves(x, y, params, &mut 400) {
        return Ok(Check::exact(true, None));
    }
    if let Some(c) = exact_subset(x, y, params)? {
        return Ok(c);
    }
    // 左の和集合は 1 つずつ（孤立した点・曲線だけの部分を、それぞれの調べ方で見る）
    if let SetE::Union(a, b) = open(x) {
        let sizes = (crate::logic::arity(&a, &lookup)?, crate::logic::arity(&b, &lookup)?);
        if sizes.0 == sizes.1 {
            return Ok(subset(&a, y, params)?.both(subset(&b, y, params)?));
        }
    }
    grid_subset(x, y, params)
}

/// 有限集合・区間・数の集合の正確な答え（正確に比べられない組は None）
fn exact_subset(x: &SetE, y: &SetE, params: &Params) -> Result<Option<Check>, String> {
    let exact = |holds: bool, witness: Option<String>| Ok(Some(Check::exact(holds, witness)));
    match (shape(x, params, 0), shape(y, params, 0)) {
        (Shape::Empty, _) => exact(true, None),
        (Shape::Finite(items), _) => {
            for p in &items {
                if !point_in(p, y, params)? {
                    return Ok(Some(Check { point: p.clone(), ..Check::exact(false, Some(point_text(p))) }));
                }
            }
            exact(true, None)
        }
        (Shape::Interval { lo, hi, lo_open, hi_open }, _) if !(lo < hi || (lo == hi && !lo_open && !hi_open)) => {
            let _ = (lo_open, hi_open);
            exact(true, None)
        }
        (Shape::Interval { lo, hi, lo_open, hi_open }, Shape::Interval { lo: l2, hi: h2, lo_open: lo2, hi_open: ho2 }) => {
            let inside = |v: f64| in_interval(v, l2, h2, lo2, ho2);
            let lo_ok = lo > l2 || (lo == l2 && (lo_open || !lo2));
            let hi_ok = hi < h2 || (hi == h2 && (hi_open || !ho2));
            if lo_ok && hi_ok {
                return exact(true, None);
            }
            // 左の区間にあって右の区間に無い点: 端か、端と右の区間の端の中ほど
            let mut candidates = vec![lo, hi, 0.5 * (lo + l2.max(lo).min(hi)), 0.5 * (hi + h2.min(hi).max(lo)), 0.5 * (lo + hi)];
            if lo.is_infinite() || hi.is_infinite() {
                candidates.extend([l2 - 1.0, h2 + 1.0]);
            }
            let w = candidates.into_iter().find(|&v| v.is_finite() && in_interval(v, lo, hi, lo_open, hi_open) && !inside(v));
            exact(false, w.map(|v| point_text(&[v])))
        }
        (Shape::Interval { lo, hi, .. }, Shape::Numbers(c)) => {
            if rank(c) >= 3 {
                return exact(true, None);
            }
            // 長さのある区間は、整数でない数（ℚ には無理数）を含む
            if lo == hi {
                let p = [lo];
                return exact(point_in(&p, y, params)?, Some(point_text(&p)));
            }
            let w = if c == 'ℚ' { "左の区間の無理数".to_string() } else { point_text(&[non_integer_in(lo, hi)]) };
            exact(false, Some(w))
        }
        (Shape::Numbers(a), Shape::Numbers(b)) => {
            let w = match b {
                'ℕ' => "0",
                'ℤ' => "1/2",
                'ℚ' => "√2",
                _ => "i",
            };
            exact(rank(a) <= rank(b), Some(w.into()))
        }
        (Shape::Numbers(a), Shape::Interval { lo, hi, lo_open, hi_open }) => {
            let holds = hi == f64::INFINITY && if a == 'ℕ' { in_interval(1.0, lo, hi, lo_open, hi_open) } else { lo == f64::NEG_INFINITY };
            let w = if a == 'ℂ' {
                "i".to_string()
            } else if hi.is_finite() {
                point_text(&[hi.floor() + 1.0])
            } else {
                point_text(&[if a == 'ℕ' { 1.0 } else { lo.ceil() - 1.0 }])
            };
            exact(holds && a != 'ℂ', Some(w))
        }
        (Shape::Numbers(a), Shape::Finite(items)) => {
            let w = (1..).map(f64::from).find(|v| !items.iter().any(|p| p.as_slice() == [*v])).unwrap_or(0.0);
            let _ = a;
            exact(false, Some(point_text(&[w])))
        }
        (Shape::Numbers(a), _) if a == 'ℕ' || a == 'ℤ' => {
            // 表示範囲の整数で確かめる
            let [x0, x1, ..] = crate::expand::view_box();
            let from = if a == 'ℕ' { 1.0f64.max(x0.ceil()) } else { x0.ceil() };
            let mut v = from;
            while v <= x1 {
                if !point_in(&[v], y, params)? {
                    return Ok(Some(Check::sampled(Some(vec![v]), How::Grid)));
                }
                v += 1.0;
            }
            Ok(Some(Check::sampled(None, How::Grid)))
        }
        (Shape::Numbers('ℂ'), _) => Err("ℂ との包含は確かめられません".into()),
        _ => Ok(None),
    }
}

/// [lo, hi] の中の整数でない数
fn non_integer_in(lo: f64, hi: f64) -> f64 {
    let (l, h) = (if lo.is_finite() { lo } else { hi.min(0.0) - 1.0 }, if hi.is_finite() { hi } else { lo.max(0.0) + 1.0 });
    let m = 0.5 * (l + h);
    if m.fract() != 0.0 { m } else { m + 0.25 * (h - l).min(1.0) }
}

/// 表示範囲の格子で x ⊆ y を確かめる
fn grid_subset(x: &SetE, y: &SetE, params: &Params) -> Result<Check, String> {
    let lookup = crate::expand::set_def;
    let (da, db) = (crate::logic::arity(x, &lookup)?, crate::logic::arity(y, &lookup)?);
    if da != db {
        return Err(format!("左右の集合の点の成分の数が違います（{da} と {db}）"));
    }
    if !(1..=3).contains(&da) {
        return Err(format!("{da} 成分の点の集合の包含は確かめられません（3 成分まで）"));
    }
    let cols = grid(da);
    let (left, right) = (Members::new(x, da, params)?, Members::new(y, da, params)?);
    let in_x = left.contains(&cols);
    let in_y = right.contains(&cols);
    // 反例は、原点にいちばん近いもの（表示範囲の端の点より分かりやすい）
    let norm = |i: usize| cols.iter().map(|c| c[i] * c[i]).sum::<f64>();
    let miss = (0..in_x.len()).filter(|&i| in_x[i] && !in_y[i]).min_by(|&i, &j| norm(i).total_cmp(&norm(j)));
    if let Some(i) = miss {
        return Ok(Check::sampled(Some(cols.iter().map(|c| c[i]).collect()), How::Grid));
    }
    // 格子に反例が無ければ、条件の境目・角・孤立した点（#387）
    let (found, any) = points::search(&left, &right, &cols, grid_size(da));
    if found.is_some() {
        return Ok(Check::sampled(found, How::Edge));
    }
    Ok(Check { empty: !any && !in_x.contains(&true), ..Check::sampled(None, How::Grid) })
}

/// 格子の 1 つの軸の点の数
fn grid_size(dim: usize) -> usize {
    match dim {
        1 => 1001,
        2 => 101,
        _ => 41,
    }
}

/// 表示範囲の格子の点（成分ごとの列）
fn grid(dim: usize) -> Vec<Vec<f64>> {
    let b = crate::expand::view_box();
    let n = grid_size(dim);
    let at = |axis: usize, k: usize| b[2 * axis] + (b[2 * axis + 1] - b[2 * axis]) * k as f64 / (n - 1) as f64;
    let total = n.pow(dim as u32);
    (0..dim)
        .map(|axis| {
            (0..total)
                .map(|i| {
                    let k = (i / n.pow((dim - 1 - axis) as u32)) % n;
                    // 格子の値の丸めの誤差を消す（0.1 刻みの 0.30000000000000004 を 0.3 に）
                    (at(axis, k) * 1e9).round() / 1e9
                })
                .collect()
        })
        .collect()
}

/// 数の点 p が集合 s に属するか
fn point_in(p: &[f64], s: &SetE, params: &Params) -> Result<bool, String> {
    let cols: Vec<Vec<f64>> = p.iter().map(|&v| vec![v]).collect();
    let lookup = crate::expand::set_def;
    let dim = crate::logic::arity(s, &lookup).unwrap_or(p.len());
    if dim != p.len() {
        return Ok(false);
    }
    Ok(Members::new(s, p.len(), params)?.contains(&cols)[0])
}

/// 点の文（1 成分は数、2 成分以上は組）
fn point_text(p: &[f64]) -> String {
    let t: Vec<String> = p.iter().map(|&v| crate::limit::number_text(v)).collect();
    if t.len() == 1 { t[0].clone() } else { format!("({})", t.join(", ")) }
}

/// 集合の文字（と読んだ集合）の中の、定義の無い名前（集合の位置の名前・添字の付いた名前・関数の頭）
fn undefined_name(text: &str, set: Option<&SetE>, params: &Params) -> Option<String> {
    let known = |n: &str| {
        crate::expand::is_set_name(n)
            || crate::expand::names().iter().any(|m| m == n)
            || params.contains_key(n)
            || coord_index(n).is_some()
            || crate::expand::seq_def(n).is_some()
    };
    if let Some(s) = set {
        let debug = format!("{s:?}");
        for key in ["Named(\"", "Image(\"", "Preimage(\""] {
            let mut rest = debug.as_str();
            while let Some(at) = rest.find(key) {
                rest = &rest[at + key.len()..];
                let name = &rest[..rest.find('"').unwrap_or(0)];
                if !name.is_empty() && !known(name) {
                    return Some(crate::expand::pretty_name(name));
                }
            }
        }
        return None;
    }
    // 集合として読めない文字: 式として読み、添字の付いた名前・関数の頭・名前を見る
    let chains = parse_system_with(text, &crate::expand::names()).ok()?;
    let mut found = None;
    for e in chains.iter().flat_map(|c| &c.exprs) {
        // (名前, 文に出す形)。添字の付いた名前は添字も出す（O_X・I_n）
        let heads = std::cell::RefCell::new(Vec::new());
        e.rewrite(&|x| {
            match x {
                Expr::Index { name, index } => {
                    let sub = match &**index {
                        Expr::Var(v) => crate::expand::pretty_name(v),
                        Expr::Num(v) => crate::limit::number_text(*v),
                        _ => "n".into(),
                    };
                    heads.borrow_mut().push((name.clone(), format!("{}_{sub}", crate::expand::pretty_name(name))));
                }
                Expr::Apply { name, .. } => heads.borrow_mut().push((name.clone(), crate::expand::pretty_name(name))),
                _ => {}
            }
            None
        });
        let mut names = heads.into_inner();
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        names.extend(vars.into_iter().map(|v| (v.clone(), crate::expand::pretty_name(&v))));
        if let Some((_, shown)) = names.into_iter().find(|(n, _)| !known(n) && !n.starts_with('#')) {
            found.get_or_insert(shown);
        }
    }
    found
}
