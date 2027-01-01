//! 集合の包含の主張の行（文書 21 の RD14・D20）: `A ⊆ B`・`A ⊂ B`（⊆ と同じ。等しくてもよい）・`A ⊊ B`・`A ⊇ B`・`A ⊄ B`・`A ⊈ B` と、
//! 鎖 `A ⊆ B ⊆ C`・`=` と混ぜた鎖（`=` は集合どうしの等しさ）。カンマで並べた項目も、関係ごとに確かめる。
//!
//! - 有限集合・区間・数の集合（ℕ ⊆ ℤ ⊆ ℚ ⊆ ℝ ⊆ ℂ。ℕ は 1 から）・空集合は正確に、条件の集合は表示範囲の格子
//!   （1 次元は 1001 点、2 次元は 101 × 101、3 次元は 41³）と、条件の境目・角・孤立した点（[`points`]。#387）で確かめる
//! - 数直線の集合（文書 26 の SN12。[`line`]）は、点と区間の並びにして端の開閉まで比べる。数直線の全体で解けたら何も付けず、端が √2 のような
//!   丸めた数なら「（端は数値で確かめました）」、見えている範囲だけなら真と言わず「見えている範囲では成り立つ」。整数・有理数・像の点は所属の判定
//!   （[`crate::belongs`]）で確かめ、決まらなければ「真偽は決められません（理由）」
//! - 行の全体が「集合 = 集合」（[`equality_row`]）なら、2 つの包含で確かめる。「集合 ≠ 集合」はその反対（決められなければ、決められないまま）
//! - 式の形だけで分かる包含（$A \subseteq A \cup B$・$A \cap B \subseteq A$・$A \setminus B \subseteq A$・$A \subseteq A$）は正確。左の和集合は 1 つずつ調べる
//!   （$A \cup \{(2, 0)\} \subseteq A$ の孤立した点は、有限集合として正確に調べる）
//! - 文の使い分け: 正確に確かめた「成り立つ（真）」には何も付けない。標本に反例が無かっただけの「成り立つ（真）」には
//!   真と言わず「調べた点では成り立つ（表示範囲の格子で確かめました。反例は見つからなかったが、…）」。偽なら説明に反例「4 は左にあって右にありません」と、
//!   格子の点なら「（表示範囲の格子で確かめました）」、境目・角・孤立した点なら「（条件の境目の点で確かめました）」
//! - 定義の無い名前（$\mathcal O_X$・$P$・$I_1$）が片側にあれば確かめず、誤り「集合 O_X の定義がありません」

use crate::equation::{coord_index, Plot};
use crate::eval::{Params, Program};
use crate::parser::{parse_set, parse_system_with, Expr, SetE, SUBSET_CHARS};
use super::line::{self, Outcome, Reach};
use super::points::{self, Members};
use super::shapes;
use crate::views::complex_sets::statement::Tuples;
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
    /// 集合どうしの ≠
    NotEqual,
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
            '≠' => SetRel::NotEqual,
            _ => return None,
        })
    }
}

/// どうやって確かめたか
#[derive(Clone, Copy, PartialEq, Eq)]
enum How {
    /// 正確（有限集合・区間・数直線の集合・式の形）
    Exact,
    /// 数直線の集合で、端の値は数値で比べた
    Numeric,
    /// 数直線の集合の、見えている範囲
    Seen,
    /// 表示範囲の格子（整数）
    Grid,
    /// 条件の境目・角・孤立した点
    Edge,
}

impl How {
    /// 標本に反例が無かっただけ（真とは言わない）
    fn sampled(self) -> bool {
        matches!(self, How::Grid | How::Edge)
    }

    /// 2 つの「真」を合わせたときの確かめ方（弱いほう）
    fn weaker(self, o: How) -> How {
        let order = |h: How| match h {
            How::Exact => 0,
            How::Numeric => 1,
            How::Seen => 2,
            How::Grid | How::Edge => 3,
        };
        let h = if order(o) > order(self) { o } else { self };
        if h == How::Edge { How::Grid } else { h }
    }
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
    /// 決められない理由（`holds` は真にしておく: 反例は見つかっていない）
    unsure: Option<String>,
    /// 集合の形（[`shapes`]）で決めた
    shaped: bool,
}

impl Check {
    fn exact(holds: bool, witness: Option<String>) -> Check {
        Check { holds, witness: if holds { None } else { witness }, point: Vec::new(), how: How::Exact, empty: false, skipped: false, unsure: None, shaped: false }
    }

    fn unsure(why: String) -> Check {
        Check { unsure: Some(why), ..Check::exact(true, None) }
    }

    fn line(o: Outcome) -> Check {
        match o {
            Outcome::Holds { reach, empty } => {
                let how = match reach {
                    Reach::Exact => How::Exact,
                    Reach::Numeric => How::Numeric,
                    Reach::Seen => How::Seen,
                };
                Check { how, empty, ..Check::exact(true, None) }
            }
            Outcome::Fails(None) => Check::exact(false, Some("左の集合の無理数".into())),
            Outcome::Fails(Some(x)) => {
                let how = if crate::belongs::is_rounded(x) { How::Edge } else { How::Exact };
                Check { point: vec![x], how, ..Check::exact(false, Some(point_text(&[x]))) }
            }
            Outcome::Unsure(why) => Check::unsure(why),
        }
    }

    fn sampled(point: Option<Vec<f64>>, how: How) -> Check {
        Check { holds: point.is_none(), witness: point.as_deref().map(point_text), point: point.unwrap_or_default(), how, empty: false, skipped: false, unsure: None, shaped: false }
    }

    /// 左の和集合の 2 つの答えを合わせる（偽なら、原点に近い反例）
    fn both(self, other: Check) -> Check {
        let norm = |c: &Check| c.point.iter().map(|v| v * v).sum::<f64>();
        match (self.holds, other.holds) {
            (false, false) => if norm(&other) < norm(&self) { other } else { self },
            (false, true) => self,
            (true, false) => other,
            (true, true) => Check {
                how: self.how.weaker(other.how),
                empty: self.empty && other.empty,
                skipped: self.skipped || other.skipped || self.empty != other.empty,
                unsure: self.unsure.or(other.unsure),
                shaped: self.shaped || other.shaped,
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
    /// 決められない理由
    unsure: Option<String>,
    /// 「真」に付ける短い理由
    reason: Option<String>,
}

/// 括弧の外に包含の記号がある行なら、包含の主張として確かめた結果。そうでなければ None
pub(crate) fn subset_row(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    // 量化の中の ⊆（∀X ∈ 𝒫(S) (X ⊆ S)）は、集合どうしの主張の行ではない
    if ["@forall(", "@exists(", "@unique("].iter().any(|q| source.trim_start().starts_with(q)) {
        return None;
    }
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
    if !found && !equality_row(&chars, params) {
        return None;
    }
    crate::views::note_sliders(source, params);
    Some(subset_claim(&chars, source, params))
}

/// 行 `source` が、集合どうしの等しさの主張か（新しい行の波括弧を、集合の行の道 `views/lines.rs` より先に受けるため）
pub(crate) fn is_set_equality(source: &str, params: &Params) -> bool {
    source.contains(['=', '≠']) && equality_row(&source.chars().collect::<Vec<char>>(), params)
}

/// 行の全体が「集合 = 集合（= 集合 …）」か（文書 26 の SN12）。両辺が集合として読めて、どれかが集合の記号（`⦃`・`[`・∪・ℤ など）で
/// 書いてあるものか、どれも決めてある集合の名前だけのもの（`A = B`）。ほかで左辺が名前・数の集合の記号だけの行 `A = …`・`ℕ = …` は定義、座標などの文字のある `[x, y] = [1, 2]` は今までのまま
fn equality_row(chars: &[char], params: &Params) -> bool {
    let mut depth = 0i32;
    let mut sides = vec![String::new()];
    let mut signs = false;
    // 左辺が名前だけの行 A = … は定義だが、A ≠ … は主張
    let mut differs = false;
    for (k, &c) in chars.iter().enumerate() {
        let open = "([{⟦⦃".contains(c);
        if depth == 0 {
            signs |= "⦃[∪∩∖△∁ᶜ∅ℝℤℕℚℂ".contains(c);
            if matches!(c, '=' | '≠') {
                differs |= c == '≠' && sides.len() == 1;
                sides.push(String::new());
                continue;
            }
            // 閉包・内部 @cl(A)（文書 26 の SN22）は集合の演算
            let name: String = chars[k + 1..].iter().take_while(|c| c.is_ascii_alphabetic()).collect();
            let topology = c == '@' && (name == crate::parser::DERIVED || crate::parser::TOPOLOGY_OPS.contains(&name.as_str()) || crate::parser::RELATIVE_OPS.contains(&name.as_str()));
            // 集合の列の極限・上極限・下極限の等しさ lim A_n = [0, 1]（数の列なら、下で集合と読めない）
            let limit = c == '@' && matches!(name.as_str(), "limsup" | "liminf" | "limset");
            signs |= limit;
            // 集合の ⋃・⋂（文書 34 の NS4 と「集合の極限の書き方」）。集合と読めない辺は、下で外れる
            let joined = c == '@' && matches!(name.as_str(), "bigcup" | "bigcap");
            signs |= joined && sides.len() > 1;
            if ",;:<>≤≥≈≒∈∉∋∣∧∨¬⇒⇐⇔∼@".contains(c) && !topology && !limit && !joined {
                return false;
            }
        }
        depth += i32::from(open) - i32::from(")]}⟧⦄".contains(c));
        if let Some(s) = sides.last_mut() {
            s.push(c);
        }
    }
    if sides.len() < 2 {
        return false;
    }
    // S ≠ ∅ は「S の要素がある」（例も言う今までの道）
    if chars.contains(&'≠') && sides.iter().any(|s| s.trim() == "∅") {
        return false;
    }
    let names = crate::expand::names();
    // 辺ごとに 1 回だけ読む
    let parsed: Vec<(&str, Option<SetE>)> = sides.iter().map(|t| (t.trim(), parse_set(t.trim(), &names).ok())).collect();
    let read = |t: &str| parsed.iter().find(|p| p.0 == t.trim()).and_then(|p| p.1.as_ref());
    // 頭の関係の閉包 R⁺ = … も、定義ではない
    // 計算で決まる集合 supp f = [-1, 1] も
    let made = |t: &str| matches!(read(t), Some(SetE::Named(n)) if crate::views::setmath::is_made(n));
    let from = usize::from(!differs && crate::relation::closure::base(&sides[0]).is_none() && !made(&sides[0]));
    signs |= made(&sides[0]);
    // 集合の計算で決めた定義の行 `K=⟪…⟫`（文書 26 の SN18）は、主張ではなく K の図
    if let [left, right] = sides.as_slice() {
        if made(right) && crate::views::setmath::defined_as(left, right) {
            return false;
        }
    }
    // `A = B` は、どちらも（ほかの行で）集合と決めてあれば等しさの主張。A が決まっていなければ今までのまま
    // 番号・点ごとの集合の 1 つどうし F_1 = F_2 も（文書 26 の SN16）
    let all_named = sides.iter().all(|t| matches!(read(t), Some(SetE::Named(n)) if crate::expand::is_set_name(n)) || crate::views::families::alone(t).is_some());
    // ほかの行で ℂ でない集合と決めた名前の A = ℂ・ℂ = A は、主張（文書 34 の NS4）
    let is_plane = |t: &str| t.trim() == "ℂ";
    let other = |t: &str| matches!(read(t), Some(SetE::Named(n)) if crate::expand::set_def_written(n).is_some_and(|d| d != SetE::Numbers('ℂ')));
    if sides.iter().any(|t| is_plane(t)) && sides.iter().all(|t| is_plane(t) || other(t)) {
        return true;
    }
    // 閉包・内部の等しさ conj(A) = A（文書 26 の SN22）
    let topological = sides.iter().enumerate().all(|(k, t)| match read(t) {
        Some(SetE::Named(n)) => k >= from && crate::expand::is_set_name(n),
        Some(s) => crate::views::topology::on_line(s) || (crate::logic::set_has_topology(s, &crate::expand::set_def) && matches!(crate::logic::arity(s, &crate::expand::set_def), Ok(2 | 3))),
        None => false,
    });
    // 3 つ組と読める並び（保存した行のベクトル）か
    let vector = |p: &SetE| matches!(p, SetE::Named(n) if crate::expand::brace_list(n) && crate::relation::enumerate(p, params).is_none_or(|l| l.len() == 3));
    // 集合の名前だけの直積 A×A = B×A も（数の掛け算 a×b は、名前が集合でないので入らない）
    signs |= sides.iter().any(|t| {
        t.contains('×') && matches!(read(t), Some(SetE::Product(v)) if v.iter().all(|s| matches!(s, SetE::Named(n) if crate::expand::is_set_name(n)) && !vector(s)))
    });
    // 決めてある集合の直積どうし A × B ≠ B × A。3 つ組と読める並び（保存した行のベクトル）の × は外積
    let products = sides.iter().enumerate().all(|(k, t)| match read(t) {
        Some(SetE::Product(v)) => v.iter().all(|p| !matches!(p, SetE::Named(n) if !crate::expand::is_set_name(n)) && !vector(p)),
        // C = A × B は定義
        Some(SetE::Named(n)) => k >= from && crate::expand::is_set_name(n),
        _ => false,
    });
    if all_named || topological || products || !signs {
        return all_named || topological || products;
    }
    let known = |e: &Expr| {
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        vars.iter().all(|v| params.contains_key(v) || crate::expand::is_defined(v))
    };
    fn ends<'a>(s: &'a SetE, out: &mut Vec<&'a Expr>) {
        match s {
            SetE::Interval { lo, hi, .. } => out.extend([lo, hi]),
            SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => {
                ends(a, out);
                ends(b, out);
            }
            SetE::Complement(a) => ends(a, out),
            SetE::Product(v) => v.iter().for_each(|a| ends(a, out)),
            _ => {}
        }
    }
    sides.iter().enumerate().all(|(k, text)| match read(text) {
        Some(SetE::Named(n)) => k >= from && crate::expand::is_set_name(n),
        // ℕ = {0, 1, 2, …} は、記号の決め直し（今までの定義の行）。ほかの行で決めた集合との ℤ = A は主張（文書 34 の NS3）
        Some(SetE::Numbers(_)) => k >= from || sides[1..].iter().all(|t| read(t).is_some_and(of_names)),
        Some(s) => {
            let mut at = Vec::new();
            ends(s, &mut at);
            at.into_iter().all(known)
        }
        None => false,
    })
}

/// ほかの行で決めた集合の名前（と、名前・数の集合の演算）だけで書いた集合か
fn of_names(s: &SetE) -> bool {
    fn only(s: &SetE, named: &mut bool) -> bool {
        match s {
            SetE::Named(n) => {
                *named = true;
                crate::expand::is_set_name(n)
            }
            SetE::Numbers(_) => true,
            SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => only(a, named) && only(b, named),
            SetE::Complement(a) | SetE::Closure(a) | SetE::Interior(a) => only(a, named),
            _ => false,
        }
    }
    let mut named = false;
    only(s, &mut named) && named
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
    // 複素数の集合は、平面の集合に直す前の、書いたままの形も（文書 34 の NS4）
    let mut complex: Vec<Vec<Option<SetE>>> = Vec::new();
    for (sets, _) in &items {
        let mut row = Vec::new();
        complex.push(sets.iter().map(|t| crate::views::complex_sets::written(|| parse_set(t.trim(), &names)).ok()).collect());
        for text in sets {
            let text = text.trim();
            // 上極限・下極限は、決まれば区間の和にして比べる
            // 写像の像 f[A] は、要素を式で書いた像にして（文書 36 の RG4）
            let open = |s: SetE| {
                let s = super::images::spelled(&s, params);
                // 条件の中の ∀y ∈ ℝ の y は、座標でなく束縛した文字
                let s = match crate::bound::freshen(&crate::parser::Formula::Set(s.clone()), params, &[]) {
                    crate::parser::Formula::Set(s) => s,
                    _ => s,
                };
                // 点を 1 文字で書いた集合 {x ∈ ℝ² ∣ Ax = 0}・{a+b ∣ a ∈ A, b ∈ B} は、成分の組の集合に
                let s = crate::views::point_letters::in_components(s);
                // 番号で成分を引く集合 {k ∈ I ∣ u_k = 1} は、要素を並べた集合に
                let s = crate::views::picked::listed(&s, params).unwrap_or(s);
                // 余りの並び {3ᵏ mod 7 ∣ k ∈ ℕ} は、周期の 1 つ分の値を並べた集合に
                let s = crate::judge::residues::listed_image(&s, params).unwrap_or(s);
                // 条件が勾配の等式 {(x,y) ∣ ∇f(x,y) = (6,12)} なら、成分ごとの条件に
                let s = match crate::logic::vectors::opened(&crate::parser::Formula::Set(s.clone()), params) {
                    Some(crate::parser::Formula::Set(s)) => s,
                    _ => s,
                };
                crate::views::measure::open_endless(&s, params).unwrap_or(s)
            };
            let set = parse_set(text, &names).map_err(|e| e.message.clone()).and_then(|s| crate::views::topology::underived(&s)).map(open);
            if let Some(n) = undefined_name(text, set.as_ref().ok(), params) {
                return Err(format!("集合 {n} の定義がありません"));
            }
            row.push(set);
        }
        parsed.push(row);
    }
    let mut relations = Vec::new();
    for (((sets, rels), row), complex) in items.iter().zip(&parsed).zip(&complex) {
        if rels.is_empty() {
            return Err(format!("包含の行の項目「{}」に関係（⊆・⊂・=）がありません", sets[0].trim()));
        }
        for (k, &c) in rels.iter().enumerate() {
            let side = |j: usize| -> Result<SetE, String> {
                row[j].clone().map_err(|e| {
                    let t = sets[j].trim();
                    if t.contains('…') { "… を含む包含の鎖は確かめられません（集合をすべて書いてください）".to_string() } else { format!("集合「{t}」を読めません: {e}") }
                })
            };
            relations.push((c, side(k)?, side(k + 1)?, complex[k].clone().zip(complex[k + 1].clone())));
        }
    }
    if relations.iter().any(|(c, ..)| *c == '⊂' || *c == '⊃') {
        crate::ellipsis::record_note(r"\subset\ \text{を}\ \subseteq\ \text{（等しくてもよい）と読みました}".into());
    }
    let total = relations.len();
    let (mut grid, mut unproven, mut skipped) = (false, false, false);
    let (mut how, mut unsure) = (How::Exact, None);
    let mut reason = None;
    let note = |how: How, grid: bool, unproven: bool, skipped: bool| {
        let base = match how {
            How::Edge if !unproven => "条件の境目の点で確かめました",
            _ if grid || unproven => "表示範囲の格子で確かめました",
            How::Seen => "見えている範囲で確かめました",
            How::Numeric => "端は数値で確かめました",
            _ => return String::new(),
        };
        let doubt = if unproven { "。反例は見つからなかったが、すべての点で成り立つかは決められません" } else { "" };
        let part = if skipped { "。左の集合の一部は、表示範囲に点が見つからず調べていません" } else { "" };
        format!("（{base}{doubt}{part}）")
    };
    for (k, (c, a, b, complex)) in relations.iter().enumerate() {
        let rel = SetRel::of(*c).unwrap();
        // 有限個の点の組の集合は、点を並べて比べる（条件の境目の数値で調べると、違う答えになることがある）
        let v = match super::finite_points::both(a, b, false, params) {
            Some((p, q)) => relation(rel, &p, &q, None, params),
            None => relation(rel, a, b, complex.as_ref(), params),
        };
        let v = match v {
            Ok(v) if v.unsure.is_none() => Ok(v),
            // 2 つ以上の文字を動かす像は、∃ の条件にしても調べる
            v => match (super::images::projected(a), super::images::projected(b)) {
                (None, None) => v,
                (p, q) => match relation(rel, p.as_ref().unwrap_or(a), q.as_ref().unwrap_or(b), None, params) {
                    Ok(w) if w.unsure.is_none() => Ok(w),
                    _ => v,
                },
            },
        };
        let v = match v {
            Ok(v) if v.unsure.is_none() => v,
            // 決まらなければ、数の集合も点を並べて（条件が込み入ったもの）。絶対値どうしの大小は、2 乗の大小に直して
            v => match super::finite_points::both(a, b, true, params).or_else(|| Some((squared(a)?, squared(b)?)).filter(|p| p.0 != *a || p.1 != *b)) {
                Some((p, q)) => relation(rel, &p, &q, None, params).or(v)?,
                None => v?,
            },
        };
        if v.unsure.is_some() {
            unsure = unsure.or(v.unsure);
            continue;
        }
        reason = if total == 1 { v.reason.clone() } else { None };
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
        if matches!(v.how, How::Numeric | How::Seen) {
            how = how.weaker(v.how);
        }
    }
    crate::expand::set_kind(match unsure {
        Some(why) => format!("真偽は決められません（{why}）"),
        None => match reason.filter(|_| how == How::Exact && !grid && !unproven) {
            Some(why) => format!("成り立つ（真）（{why}）"),
            // 反例が見つからなかっただけ・見えている範囲だけの答えは、真とは言わない
            None if unproven => format!("調べた点では成り立つ{}", note(if grid { How::Grid } else { how }, grid, unproven, skipped)),
            None if how == How::Seen => "見えている範囲では成り立つ（範囲の外は決められません）".to_string(),
            None => format!("成り立つ（真）{}", note(if grid { How::Grid } else { how }, grid, unproven, skipped)),
        },
    });
    Ok(Plot::Multi(Vec::new()))
}

/// $\lvert u\rvert<\lvert v\rvert$ の形の条件を $u^2<v^2$ に直した集合（同じ集合。前は、共通部分の中で端が決まらなかった）。読まない形は None
fn squared(s: &SetE) -> Option<SetE> {
    use crate::functions::Func;
    use crate::parser::{BinOp, Formula as F};
    fn formula(f: &F) -> F {
        let all = |v: &[F]| v.iter().map(formula).collect();
        let bx = |f: &F| Box::new(formula(f));
        match f {
            F::Chain(c) if c.exprs.len() == 2 => match (&c.exprs[0], &c.exprs[1]) {
                (Expr::Call(Func::Abs, a), Expr::Call(Func::Abs, b)) if a.len() == 1 && b.len() == 1 => {
                    let two = |e: &Expr| Expr::Bin(BinOp::Pow, Box::new(e.clone()), Box::new(Expr::Num(2.0)));
                    F::Chain(crate::parser::Chain { exprs: vec![two(&a[0]), two(&b[0])], rels: c.rels.clone(), pos: c.pos.clone() })
                }
                _ => f.clone(),
            },
            F::Not(a) => F::Not(bx(a)),
            F::And(v) => F::And(all(v)),
            F::Or(v) => F::Or(all(v)),
            F::Xor(a, b) => F::Xor(bx(a), bx(b)),
            F::Iff(a, b) => F::Iff(bx(a), bx(b)),
            F::Implies(a, b) => F::Implies(bx(a), bx(b)),
            f => f.clone(),
        }
    }
    let two = |a: &SetE, b: &SetE| Some((Box::new(squared(a)?), Box::new(squared(b)?)));
    Some(match s {
        SetE::Named(n) => match crate::expand::set_def(n)? {
            SetE::Named(_) => s.clone(),
            d => squared(&d).filter(|t| *t != d).unwrap_or_else(|| s.clone()),
        },
        SetE::Builder { point: point @ Expr::Var(_), cond } => SetE::Builder { point: point.clone(), cond: Box::new(formula(cond)) },
        SetE::Union(a, b) => two(a, b).map(|(a, b)| SetE::Union(a, b))?,
        SetE::Inter(a, b) => two(a, b).map(|(a, b)| SetE::Inter(a, b))?,
        SetE::Diff(a, b) => two(a, b).map(|(a, b)| SetE::Diff(a, b))?,
        SetE::SymDiff(a, b) => two(a, b).map(|(a, b)| SetE::SymDiff(a, b))?,
        s => s.clone(),
    })
}

/// 有限個の整数の点を並べられる集合の、点の候補（真なら、その集合の点と分かっている）。共通部分・差は、並べられる側の点
fn candidates(s: &SetE) -> Option<Vec<(Vec<f64>, bool)>> {
    if let Some(v) = crate::views::set_of_sets::integer_members(s) {
        return Some(v.into_iter().map(|p| (p, true)).collect());
    }
    let unsure = |v: Vec<(Vec<f64>, bool)>| v.into_iter().map(|p| (p.0, false)).collect::<Vec<_>>();
    match super::sets::open(s) {
        SetE::Inter(a, b) => candidates(&a).or_else(|| candidates(&b)).map(unsure),
        SetE::Diff(a, _) => candidates(&a).map(unsure),
        SetE::Union(a, b) => Some([candidates(&a)?, candidates(&b)?].concat()),
        _ => None,
    }
}

/// 左が整数の点の有限集合 $\{d\in\mathbb N\mid d\mid45\}$ と分かるときの、包含（点を 1 つずつ、右に入るか）
fn by_integer_points(x: &SetE, y: &SetE, params: &Params) -> Option<Check> {
    for (p, sure) in crate::expand::isolated(|| candidates(x))? {
        let at = if let [v] = p.as_slice() { Expr::Num(*v) } else { Expr::Tuple(p.iter().map(|v| Expr::Num(*v)).collect()) };
        if !sure {
            match super::line::belongs(&at, x, params)? {
                (crate::belongs::Answer::Yes, false) => {}
                (crate::belongs::Answer::No, false) => continue,
                _ => return None,
            }
        }
        match super::line::belongs(&at, y, params)? {
            (crate::belongs::Answer::Yes, false) => {}
            (crate::belongs::Answer::No, false) => return Some(Check::exact(false, Some(point_text(&p)))),
            _ => return None,
        }
    }
    Some(Check::exact(true, None))
}

/// 関係 1 つの真偽と、偽のときの説明。`complex` は、両辺の書いたままの形
fn relation(rel: SetRel, a: &SetE, b: &SetE, complex: Option<&(SetE, SetE)>, params: &Params) -> Result<Verdict, String> {
    // 複素数の集合は、平面の集合どうしで比べる（文書 26 の SN19）
    // 指数・三角関数の方程式の解の全体と、等差に並ぶ点は、1 周期を比べる
    use crate::views::complex_sets::zeros::waves;
    let waves = complex.and_then(|(p, q)| Some((waves::subset(p, q, params)?, waves::subset(q, p, params)?)));
    let plane = if waves.is_some() { None } else { crate::views::complex_sets::pair(a, b, params) };
    let in_view = plane.is_some() && crate::views::complex_sets::only_in_view(a, b, params);
    let (a, b) = plane.as_ref().map_or((a, b), |(p, q)| (p, q));
    let sub = |x: &SetE, y: &SetE| -> Result<Check, String> {
        if let Some((there, back)) = &waves {
            let (holds, at) = if std::ptr::eq(x, a) { there } else { back };
            return Ok(Check::exact(*holds, at.clone()));
        }
        // 複素数の座標のある点の集合 {(z, w) ∈ ℂ² ∣ …}: 実数の点だけを調べて「含まれる」と言わない
        let (p, q) = complex.map_or((x, y), |(p, q)| if std::ptr::eq(x, a) { (p, q) } else { (q, p) });
        match crate::views::complex_sets::statement::subset_of_tuples(p, q, params) {
            Tuples::Known(holds, at) => return Ok(Check::exact(holds, at)),
            Tuples::Open => return Ok(Check::unsure("複素数の座標の条件に直しても、決まりません".into())),
            Tuples::Real => {}
        }
        // 複素数の集合は、まず実部と虚部の条件で正確に（文書 34 の NS4）。決まらなければ、平面の集合どうしの今までの道
        let whole = |(p, q): &&(SetE, SetE)| plane.is_some() || (*p == SetE::Numbers('ℂ')) != (*q == SetE::Numbers('ℂ'));
        if let Some((p, q)) = complex.filter(whole) {
            let (p, q) = if std::ptr::eq(x, a) { (p, q) } else { (q, p) };
            if let Some((holds, at)) = crate::views::complex_sets::statement::subset(p, q, params) {
                return Ok(Check::exact(holds, at));
            }
        }
        // 4 成分以上は格子で調べられないので、「どの点も」の文だけで
        if crate::logic::arity(x, &crate::expand::set_def).is_ok_and(|n| n > 3) {
            if let Some(t) = super::covered::everywhere(x, y, params) {
                return Ok(Check::exact(t, None));
            }
        }
        let mut c = subset(x, y, params)?;
        // 格子の点で反例が見つからなければ、ふつうの表示範囲の格子でも（usual_view.rs）
        if c.unsure.is_none() && !in_view && (c.empty || c.holds && c.how == How::Grid) {
            if let Some(Ok(usual)) = super::usual_view::again(|| subset(x, y, params)) {
                if usual.unsure.is_none() && !usual.empty && (c.empty || !usual.holds) {
                    c = usual;
                }
            }
        }
        if in_view && !c.holds {
            // 解は見えている範囲だけを並べたので、範囲の外の点は反例でない
            let [x0, x1, y0, y1, ..] = crate::expand::view_box();
            if c.point.len() == 2 && !(x0 <= c.point[0] && c.point[0] <= x1 && y0 <= c.point[1] && c.point[1] <= y1) {
                let side = |lo: f64, hi: f64| SetE::Interval { lo: Expr::Num(lo), hi: Expr::Num(hi), lo_open: false, hi_open: false };
                let seen = SetE::Inter(Box::new(x.clone()), Box::new(SetE::Product(vec![side(x0, x1), side(y0, y1)])));
                c = subset(&seen, y, params)?;
                c.how = c.how.weaker(How::Seen);
            }
        }
        // 条件の中に個数（`Expr::Cond` を持つ節）のある数直線の集合は、反例を点 1 つの所属でも確かめる（値を入れないと個数が決まらず、食い違うことがある）
        // 整数の反例も（$\{n\in\mathbb Z\mid n\mid6\}$ の境目の点 0。0 で割る余りは値が無いので、数値では「含まれる」になっていた）
        // 境目は二分法の値なので、−1.3e−13 のような整数のすぐそばの点は、その整数で
        let counted = || format!("{x:?}{y:?}").contains("Cond(");
        let whole = |v: f64| (v.abs() < 1e9 && (v - v.round()).abs() < 1e-11).then(|| v.round() + 0.0);
        // 境目の整数は、左に本当に入るかだけを見る（右の所属は、丸めた点 1+10⁻²⁰ で食い違い、整数の組合せの集合では重い）
        let edge = matches!(c.how, How::Edge) && c.point.first().is_some_and(|v| whole(*v).is_some());
        let counted = counted();
        if let (false, [v], true) = (c.holds, &c.point[..], edge || counted) {
            let at = Expr::Num(if edge { whole(*v).unwrap_or(*v) } else { *v });
            let says = |s: &SetE| line::belongs(&at, s, params).map(|a| a.0);
            if says(x) == Some(crate::belongs::Answer::No) || counted && says(y) == Some(crate::belongs::Answer::Yes) {
                if let Some(exact) = by_integer_points(x, y, params) {
                    return Ok(exact);
                }
                if let Some(true) = super::covered::everywhere(x, y, params) {
                    return Ok(Check::exact(true, None));
                }
                return Ok(Check::unsure("集合の条件を、点を入れない形では決められません".into()));
            }
        }
        // 見えている範囲だけで確かめた「含まれる」は、整数の点が有限個と分かれば、その全部で決め直す（検算 qa9。{d ∈ ℕ ∣ d∣45} の 45 は範囲の外）
        if c.empty || c.holds && matches!(c.how, How::Seen | How::Grid | How::Edge) {
            if let Some(exact) = by_integer_points(x, y, params) {
                return Ok(exact);
            }
        }
        // 標本・見えている範囲だけの「含まれる」と、点の見つからない集合は、「どの点も」の文で全部を覆えないか
        if c.unsure.is_none() && (c.empty || c.holds && matches!(c.how, How::Seen | How::Grid | How::Edge)) {
            if let Some(t) = super::covered::everywhere(x, y, params) {
                return Ok(Check::exact(t, None));
            }
        }
        if c.empty {
            return Err("左の集合に表示範囲の格子の点が無く、包含を確かめられません".into());
        }
        Ok(c)
    };
    let left_not_right = |c: &Check| c.witness.as_ref().map(|w| format!("{w} は左にあって右にありません"));
    let right_not_left = |c: &Check| c.witness.as_ref().map(|w| format!("{w} は右にあって左にありません"));
    // 「含まれる」という答え c を使った判定（標本だけなら証明ではない）
    let by = |holds: bool, why: Option<String>, c: &Check| Verdict { holds, why, how: c.how, unproven: c.holds && c.how.sampled(), skipped: c.skipped, unsure: c.unsure.clone(), reason: None };
    // 反例が見つからなかっただけの「含まれる」からは、⊄・⊊ が偽とは言えない
    let missed = |c: &Check| (c.holds && c.unsure.is_none() && (c.how.sampled() || c.how == How::Seen)).then(|| "調べた範囲では、含まれない点が見つかりません".to_string());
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
            if c.unsure.is_some() || back.unsure.is_some() {
                return Ok(by(true, None, &c.both(back)));
            }
            if back.holds {
                let mut both = c.both(back);
                both.unsure = missed(&both);
                return Ok(by(false, Some("左と右が等しい集合です（真部分集合ではありません）".to_string()), &both));
            }
            let sampled = c.how.sampled() || back.how == How::Grid;
            Verdict { how: if sampled { How::Grid } else { c.how }, ..by(true, None, &c) }
        }
        SetRel::NotSub => {
            let mut c = sub(a, b)?;
            c.unsure = c.unsure.take().or(missed(&c));
            by(!c.holds, c.holds.then(|| "左は右に含まれます".to_string()), &c)
        }
        SetRel::NotSup => {
            let mut c = sub(b, a)?;
            c.unsure = c.unsure.take().or(missed(&c));
            by(!c.holds, c.holds.then(|| "右は左に含まれます".to_string()), &c)
        }
        SetRel::Equal => {
            // 左に点が見つからなくても、右に「左に無い点」があれば偽（閉包 cl(A ∩ B) が空で、右は直線）
            let c = match sub(a, b) {
                Ok(c) => c,
                Err(e) => {
                    return match sub(b, a) {
                        Ok(d) if !d.holds && d.unsure.is_none() && d.witness.is_some() => Ok(by(false, right_not_left(&d), &d)),
                        _ => Err(e),
                    };
                }
            };
            if !c.holds {
                return Ok(by(false, left_not_right(&c), &c));
            }
            let d = sub(b, a)?;
            if !d.holds {
                return Ok(by(false, right_not_left(&d), &d));
            }
            let both = c.both(d);
            let reason = if both.shaped { shapes::shape_text(a, params) } else { None };
            Verdict { reason, ..by(true, None, &both) }
        }
        SetRel::NotEqual => {
            let same = relation(SetRel::Equal, a, b, complex, params)?;
            // 見つからなかっただけの「等しい」からは、≠ が偽とは言えない
            let doubt = (same.holds && (same.unproven || same.how == How::Seen) && same.unsure.is_none()).then(|| "見えている範囲では、違う点が見つかりません".to_string());
            let why = if same.holds { Some("左と右が等しい集合です".to_string()) } else { None };
            Verdict { holds: !same.holds, why, unsure: same.unsure.or(doubt), unproven: false, ..same }
        }
    })
}

/// 名前の定義を開く段の上限（輪は定義を読む所で止めてある。#387）
pub(super) const MAX_NAMES: usize = crate::expand::cycles::MAX_NESTING;

/// 集合の形（正確に比べられるもの）
enum Shape {
    Empty,
    Finite(Vec<Vec<f64>>),
    Interval { lo: f64, hi: f64, lo_open: bool, hi_open: bool, ends: Box<[Expr; 2]> },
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
        // 有限集合の直積 {0, 1} × {0, 1} も
        SetE::Finite(_) | SetE::Product(_) => match crate::relation::enumerate(s, params) {
            Some(v) => Shape::Finite(v),
            None => Shape::Other,
        },
        SetE::Interval { lo, hi, lo_open, hi_open } => match crate::expand::expand(lo, params)
            .ok()
            .zip(crate::expand::expand(hi, params).ok())
            .and_then(|(l, h)| numbers(&[l, h], params))
        {
            Some(v) => Shape::Interval { lo: v[0], hi: v[1], lo_open: *lo_open, hi_open: *hi_open, ends: Box::new([lo.clone(), hi.clone()]) },
            None => Shape::Other,
        },
        SetE::Numbers(c) => Shape::Numbers(*c),
        _ => Shape::Other,
    }
}

/// 式を展開し、残ったスライダーを「使った」に数える（動かしたら、画面が主張の行を計算し直すように）
pub(super) fn expanded(e: &Expr, params: &Params) -> Result<Expr, String> {
    let e = crate::expand::expand(e, params)?;
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    vars.retain(|v| params.contains_key(v));
    crate::expand::note_params(&vars);
    Ok(e)
}

/// 数とパラメータの式の値（±∞ も）
pub(super) fn numbers(items: &[Expr], params: &Params) -> Option<Vec<f64>> {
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
pub(super) fn rank(c: char) -> usize {
    "ℕℤℚℝℂ".chars().position(|x| x == c).unwrap_or(4)
}

/// 端 a・b（値と式）の大小。はっきり違えば値で、近ければ式のまま（決められなければ None）
fn end_order(a: f64, b: f64, ea: &Expr, eb: &Expr, params: &Params) -> Option<i32> {
    if a.is_infinite() || b.is_infinite() || (a - b).abs() > 1e-9 * (1.0 + a.abs().max(b.abs())) {
        return Some(a.total_cmp(&b) as i32);
    }
    if ea == eb { Some(0) } else { crate::belongs::order(ea, eb, params) }
}

/// 区間の中の点か
fn in_interval(x: f64, lo: f64, hi: f64, lo_open: bool, hi_open: bool) -> bool {
    (x > lo || (x == lo && !lo_open)) && (x < hi || (x == hi && !hi_open))
}

/// 名前だけの集合を、定義の中身に開く
pub(super) fn open(s: &SetE) -> SetE {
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
        return c.holds && c.unsure.is_none();
    }
    let mut go = |a: &SetE, b: &SetE| proves(a, b, params, budget);
    match x {
        SetE::Union(a, b) => return go(a, y) && go(b, y),
        SetE::Inter(a, b) if go(a, y) || go(b, y) => return true,
        SetE::Diff(a, _) if go(a, y) => return true,
        // int A ⊆ A ⊆ cl A
        SetE::Interior(a) if go(a, y) => return true,
        _ => {}
    }
    match y {
        SetE::Union(a, b) => go(x, a) || go(x, b),
        SetE::Inter(a, b) => go(x, a) && go(x, b),
        SetE::Closure(a) => go(x, a),
        _ => false,
    }
}

/// 数・点の集合の x ⊆ y が、はっきり決まるか（標本や見えている範囲だけで調べた「真」は None。集合の集合の包含。文書 26 の SN21）
pub(crate) fn includes(x: &SetE, y: &SetE, params: &Params) -> Option<bool> {
    let lookup = crate::expand::set_def;
    let (a, b) = (crate::logic::arity(x, &lookup).ok()?, crate::logic::arity(y, &lookup).ok()?);
    // 成分の数が違えば、空でない限り含まれない
    if a != b && a != 0 && b != 0 {
        return includes(x, &SetE::Empty, params);
    }
    let c = subset(x, y, params).ok()?;
    let sure = c.unsure.is_none() && if c.holds { matches!(c.how, How::Exact | How::Numeric) } else { !c.empty };
    sure.then_some(c.holds)
}

/// 形を計算する道（[`shapes`]）で、どちら向きの包含も決まるか
pub(crate) fn shaped(x: &SetE, y: &SetE, params: &Params) -> bool {
    shapes::subset(x, y, params).is_some() && shapes::subset(y, x, params).is_some()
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
    let one_dim = |s: &SetE| matches!(crate::logic::arity(s, &lookup), Ok(0 | 1));
    if one_dim(x) && one_dim(y) {
        // 区間・等間隔の点・分数の格子の形に直せれば、数直線の全体でちょうど決まる
        match shapes::subset(x, y, params) {
            Some(shapes::Inclusion::Holds) => return Ok(Check { shaped: true, ..Check::exact(true, None) }),
            Some(shapes::Inclusion::Fails(None)) => return Ok(Check { shaped: true, ..Check::exact(false, None) }),
            Some(shapes::Inclusion::Fails(Some((text, v)))) => return Ok(Check { shaped: true, point: vec![v], ..Check::exact(false, Some(text)) }),
            None => {}
        }
        if let Some(o) = line::subset(x, y, params) {
            // 端を数値で比べただけの「含まれる」と、近すぎて決まらなかった端は、端の式で確かめ直す（√3 と 1.7320508075688）
            if matches!(o, Outcome::Holds { reach: Reach::Numeric, .. } | Outcome::Unsure(_)) && past_an_end(x, y, params) {
                return Ok(Check { how: How::Numeric, ..Check::exact(false, None) });
            }
            return Ok(Check::line(o));
        }
        if let Some(c) = visible_integers(x, y, params) {
            return Ok(c);
        }
        if let Some(c) = no_span(x, y, params) {
            return Ok(c);
        }
    }
    // 平面の集合と空集合: 空集合を、左と同じ成分の数の空の集合に
    if matches!(shape(y, params, 0), Shape::Empty) && !one_dim(x) {
        return subset(x, &SetE::Diff(Box::new(x.clone()), Box::new(x.clone())), params);
    }
    // 左の和集合は 1 つずつ（孤立した点・曲線だけの部分を、それぞれの調べ方で見る）
    if let SetE::Union(a, b) = open(x) {
        let sizes = (crate::logic::arity(&a, &lookup)?, crate::logic::arity(&b, &lookup)?);
        if sizes.0 == sizes.1 {
            return Ok(subset(&a, y, params)?.both(subset(&b, y, params)?));
        }
    }
    // ℚ の入った集合は、格子の点では調べられない（どの格子の点も有理数）
    if one_dim(x) && one_dim(y) && (rational_inside(x, 0) || rational_inside(y, 0)) {
        return Ok(Check::unsure(NO_SHAPE.into()));
    }
    grid_subset(x, y, params)
}

/// 数直線の集合 x が空か（y が空集合のとき）。点と区間の並びに直せれば、並びが無いことで決める
fn no_span(x: &SetE, y: &SetE, params: &Params) -> Option<Check> {
    if !matches!(shape(y, params, 0), Shape::Empty) {
        return None;
    }
    let spans = crate::views::line_ends(x, params)?;
    let Some((low, high)) = spans.first() else { return Some(Check { how: How::Numeric, ..Check::exact(true, None) }) };
    let at = match (low.0.is_finite(), high.0.is_finite()) {
        (true, true) => 0.5 * (low.0 + high.0),
        (true, false) => low.0 + 1.0,
        (false, true) => high.0 - 1.0,
        (false, false) => 0.0,
    };
    // 丸めの幅の区間は、空かどうか分からない
    if low.0 != high.0 && high.0 - low.0 <= 1e-9 * (1.0 + at.abs()) {
        return Some(Check::unsure("区間の端の大小が、数値では分かりません".into()));
    }
    Some(Check { point: vec![at], ..Check::exact(false, Some(point_text(&[at]))) })
}

const NO_SHAPE: &str = "有理数を条件に使う集合の片方が、区間・等間隔の点・分数の格子に直せません";

/// ℚ を（定義の中も）使うか
fn rational_inside(s: &SetE, depth: usize) -> bool {
    let go = |s: &SetE| rational_inside(s, depth + 1);
    fn formula(f: &crate::parser::Formula, go: &dyn Fn(&SetE) -> bool) -> bool {
        use crate::parser::Formula as F;
        match f {
            F::In(_, s) | F::Set(s) => go(s),
            F::Not(a) => formula(a, go),
            F::And(v) | F::Or(v) => v.iter().any(|f| formula(f, go)),
            F::Xor(a, b) | F::Iff(a, b) | F::Implies(a, b) | F::Nand(a, b) | F::Nor(a, b) => formula(a, go) || formula(b, go),
            F::Quant { range, body, .. } => range.as_deref().is_some_and(go) || formula(body, go),
            F::Big { cond, body, .. } => formula(cond, go) || formula(body, go),
            F::True | F::False | F::Chain(_) | F::Ne(..) => false,
        }
    }
    depth <= MAX_NAMES
        && match s {
            SetE::Numbers(c) => *c == 'ℚ',
            SetE::Named(n) => crate::expand::set_def(n).is_some_and(|d| go(&d)),
            SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => go(a) || go(b),
            SetE::Complement(a) | SetE::Boundary(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Exterior(a) => go(a),
            SetE::Builder { cond, .. } => formula(cond, &go),
            _ => false,
        }
}

/// 数直線の集合 x の点か区間の端が、y の端を（丸めの幅の中で）はみ出しているか。端を式に直せて、大小がはっきり決まるときだけ真
fn past_an_end(x: &SetE, y: &SetE, params: &Params) -> bool {
    let of = |s: &SetE| crate::views::line_ends(s, params);
    let (Some(p), Some(q)) = (of(x), of(y)) else { return false };
    // ∞ の端は、有限の端と近くない（∞ − 1 ≤ 10⁻⁹·∞ なので、比べると「近い」になる。検算 qa6）
    let near = |a: f64, b: f64| a.is_finite() && b.is_finite() && (a - b).abs() <= 1e-9 * (1.0 + a.abs().max(b.abs()));
    let out = |e: &(f64, Expr, bool), low: bool| {
        // 同じ側の端で、丸めの幅の中にあるもの
        q.iter().filter(|(l, h)| near(if low { l.0 } else { h.0 }, e.0)).any(|(l, h)| {
            let t = if low { l } else { h };
            crate::belongs::order(&e.1, &t.1, params).is_some_and(|s| if low { s < 0 || s == 0 && t.2 && !e.2 } else { s > 0 || s == 0 && t.2 && !e.2 })
        })
    };
    p.iter().any(|(l, h)| out(l, true) || out(h, false))
}

/// 有限集合・区間・数の集合の正確な答え（正確に比べられない組は None）
fn exact_subset(x: &SetE, y: &SetE, params: &Params) -> Result<Option<Check>, String> {
    let exact = |holds: bool, witness: Option<String>| Ok(Some(Check::exact(holds, witness)));
    // 点の並びの凸包どうし（文書 25 の FV12）: 頂点が全部入るか
    if let Some(out) = crate::views::data::plane::outside(x, y) {
        return Ok(Some(match out {
            None => Check::exact(true, None),
            Some(p) => Check { point: p.to_vec(), ..Check::exact(false, Some(point_text(&p))) },
        }));
    }
    match (shape(x, params, 0), shape(y, params, 0)) {
        (Shape::Empty, _) => exact(true, None),
        (Shape::Finite(items), _) => {
            // 小数では同じになる要素（1 と 1 + 10⁻²⁰）があれば、書いた式ごとに
            let whole = |v: &Vec<Expr>| -> Option<Vec<Vec<f64>>> {
                v.iter().map(|e| crate::relation::enumerate(&SetE::Finite(vec![e.clone()]), params).filter(|l| l.len() == 1).map(|mut l| l.remove(0))).collect()
            };
            let (written, items) = match open(x) {
                SetE::Finite(v) if v.len() == items.len() => (Some(v), items),
                SetE::Finite(v) => match whole(&v) {
                    Some(each) => (Some(v), each),
                    None => (None, items),
                },
                _ => (None, items),
            };
            let mut unsure = None;
            for (k, p) in items.iter().enumerate() {
                match element_in(p, written.as_ref().map(|v| &v[k]), y, params)? {
                    Ok(true) => {}
                    Ok(false) => return Ok(Some(Check { point: p.clone(), ..Check::exact(false, Some(point_text(p))) })),
                    Err(why) => unsure = Some(why),
                }
            }
            Ok(Some(unsure.map_or_else(|| Check::exact(true, None), Check::unsure)))
        }
        (Shape::Interval { lo, hi, lo_open, hi_open, ends }, _) if !(lo < hi || (lo == hi && !lo_open && !hi_open)) && end_order(lo, hi, &ends[0], &ends[1], params).is_some_and(|s| s > 0 || s == 0 && (lo_open || hi_open)) => {
            exact(true, None)
        }
        (Shape::Interval { lo, hi, lo_open, hi_open, ends }, Shape::Interval { lo: l2, hi: h2, lo_open: lo2, hi_open: ho2, ends: other }) => {
            // 丸めると同じ端（1 と 1 + 10⁻²⁰）は、式のまま比べる
            let (Some(low), Some(high)) = (end_order(lo, l2, &ends[0], &other[0], params), end_order(hi, h2, &ends[1], &other[1], params)) else {
                return Ok(Some(Check::unsure("区間の端の大小が、数値では分かりません".into())));
            };
            if (lo == l2 && low < 0) || (hi == h2 && high > 0) {
                return exact(false, None);
            }
            let inside = |v: f64| in_interval(v, l2, h2, lo2, ho2);
            let lo_ok = low > 0 || (low == 0 && (lo_open || !lo2));
            let hi_ok = high < 0 || (high == 0 && (hi_open || !ho2));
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
        (Shape::Numbers(a), Shape::Interval { lo, hi, lo_open, hi_open, .. }) => {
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
        (Shape::Numbers('ℂ'), _) => Err("ℂ との包含は確かめられません".into()),
        _ => Ok(None),
    }
}

/// 数 p が数直線の集合 s に入るか。所属の判定が、数値の近さで「入る」と答えたか決められなかったときに、
/// 集合の端が取られるかを数直線の計算で見る（$1\in\{\tanh t\mid t\in\mathbb R\}$ は、上限が取られないので偽）。決まらなければ None
pub(crate) fn number_in(p: &Expr, s: &SetE, params: &Params) -> Option<bool> {
    if !matches!(crate::logic::arity(s, &crate::expand::set_def), Ok(1)) {
        return None;
    }
    crate::expand::isolated(|| match line::subset(&SetE::Finite(vec![p.clone()]), s, params) {
        Some(Outcome::Fails(_)) => Some(false),
        Some(Outcome::Holds { reach: Reach::Exact, .. }) => Some(true),
        _ => None,
    })
}

/// 有限集合の要素が y に入るか。中の Err は、決められない理由
fn element_in(p: &[f64], written: Option<&Expr>, y: &SetE, params: &Params) -> Result<Result<bool, String>, String> {
    use crate::belongs::Answer;
    let num = |v: &f64| Expr::Num(*v);
    let value = || if let [v] = p { num(v) } else { Expr::Tuple(p.iter().map(num).collect()) };
    let at = written.cloned().unwrap_or_else(value);
    if crate::logic::arity(y, &crate::expand::set_def).is_ok_and(|k| k == p.len()) {
        match line::belongs(&at, y, params) {
            // 数値の近さで「入る」と答えた数は、数直線の計算で取られない端でないかを見る（1 と t/√(1+t²)）
            Some((Answer::Yes, true)) if p.len() == 1 => match line::subset(&SetE::Finite(vec![at]), y, params) {
                Some(Outcome::Fails(_)) => return Ok(Ok(false)),
                Some(Outcome::Unsure(why)) => return Ok(Err(why)),
                _ => return Ok(Ok(true)),
            },
            Some((Answer::Yes, _)) => return Ok(Ok(true)),
            Some((Answer::No, _)) => return Ok(Ok(false)),
            // 所属の判定で決められなくても、数直線の計算（像の取られない端）で決まることがある
            Some((Answer::Unsure(why), _)) => {
                return Ok(match if p.len() == 1 { line::subset(&SetE::Finite(vec![at]), y, params) } else { None } {
                    Some(Outcome::Fails(_)) => Ok(false),
                    // 同じ f64 になっただけの数（erf(10) と 1）は、数直線の計算でも同じ
                    Some(Outcome::Holds { reach: Reach::Exact, .. }) if why != crate::belongs::CLOSE => Ok(true),
                    _ => Err(why),
                })
            }
            None => {}
        }
    }
    point_in(p, y, params).map(Ok)
}

/// 左が ℕ・ℤ で、右が数直線の計算で読めないとき（分母に限りの無い分数など）: 表示範囲の整数を、所属の判定で 1 つずつ
fn visible_integers(x: &SetE, y: &SetE, params: &Params) -> Option<Check> {
    let Shape::Numbers(a @ ('ℕ' | 'ℤ')) = shape(x, params, 0) else { return None };
    let [x0, x1, ..] = crate::expand::view_box();
    let from = if a == 'ℕ' { 1.0f64.max(x0.ceil()) } else { x0.ceil() };
    let until = crate::timing::now_ms() + 1000.0;
    let mut all: Vec<f64> = Vec::new();
    let mut v = from;
    while v <= x1 && all.len() < 1_000_000 {
        all.push(v);
        v += 1.0;
    }
    let mut cut = v <= x1;
    all.sort_by(|a, b| a.abs().total_cmp(&b.abs()).then(b.total_cmp(a)));
    for v in all {
        if !crate::mesh::fixed_timing() && crate::timing::now_ms() > until {
            cut = true;
            break;
        }
        match element_in(&[v], None, y, params).ok()? {
            Ok(true) => {}
            Ok(false) => return Some(Check { point: vec![v], ..Check::exact(false, Some(point_text(&[v]))) }),
            Err(why) => return Some(Check::unsure(why)),
        }
    }
    if cut { Some(Check::unsure("表示範囲の整数が多く、すべては調べきれません".into())) } else { Some(Check::sampled(None, How::Grid)) }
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
    // ∅ の点の成分の数は決まっていない（0 と数える）
    let db = if *y == SetE::Empty { da } else { db };
    if da != db {
        return Err(format!("左右の集合の点の成分の数が違います（{da} と {db}）"));
    }
    if !(1..=3).contains(&da) {
        return Err(format!("{da} 成分の点の集合の包含は確かめられません（3 成分まで）"));
    }
    let cols = grid(da);
    // 平面・空間の集合の閉包・内部・境界・外部は、点の近くの様子で（文書 26 の SN22）
    if da >= 2 && (crate::logic::set_has_topology(x, &lookup) || crate::logic::set_has_topology(y, &lookup)) {
        use crate::belongs::regions::Compared;
        return Ok(match crate::belongs::regions::compare(x, y, &cols, grid_size(da), params)? {
            Compared::Missing { point, exact: true } => Check { point: point.clone(), ..Check::exact(false, Some(point_text(&point))) },
            Compared::Missing { point, exact: false } => Check::sampled(Some(point), How::Edge),
            Compared::None { empty } => Check { empty, ..Check::sampled(None, How::Grid) },
            Compared::Unsure(why) => Check::unsure(why),
        });
    }
    let right = match Members::new(y, da, params) {
        Ok(m) => m,
        // 右の像の条件が解けない: 確かめる道が無い
        Err(_) if super::images::has_image(y) => return Ok(Check::unsure("右の集合の条件を解けません".into())),
        Err(e) => return Err(e),
    };
    // 像の点・書いてある有限集合の点（文書 26 の SN12）
    let written = super::images::points(x, y, da, params);
    let left = match Members::new(x, da, params) {
        Ok(m) => m,
        Err(_) if !written.image.is_empty() => {
            let found = points::first_missing(None, &right, written.image);
            return Ok(Check::sampled(found, How::Edge));
        }
        Err(e) => return Err(e),
    };
    // 多項式の不等式のように、式のまま決まるもの。左が空のときも（格子に点が無いこととは別）
    let decided = left.decided(&right, da, params);
    if decided == Some(true) {
        return Ok(Check::exact(true, None));
    }
    let in_x = left.contains(&cols);
    let in_y = right.contains(&cols);
    // 反例は、原点に最も近いもの（表示範囲の端の点より分かりやすい）
    let norm = |i: usize| cols.iter().map(|c| c[i] * c[i]).sum::<f64>();
    let mut miss: Vec<usize> = (0..in_x.len()).filter(|&i| in_x[i] && !in_y[i]).collect();
    miss.sort_by(|&i, &j| norm(i).total_cmp(&norm(j)));
    // 小数で比べただけの点は、式のまま確かめ直してから反例にする
    let mut open = miss.len() > CHECKED;
    for &i in miss.iter().take(CHECKED) {
        let p: Vec<f64> = cols.iter().map(|c| c[i]).collect();
        match (left.settled(&p, params), right.settled(&p, params)) {
            (Some(true), Some(false)) => return Ok(Check::sampled(Some(p), How::Grid)),
            (Some(false), _) | (_, Some(true)) => {}
            _ => open = true,
        }
    }
    // 格子に反例が無ければ、条件の境目・角・孤立した点（#387）
    let (found, any) = points::search(&left, &right, &cols, grid_size(da));
    if found.is_some() {
        return Ok(Check::sampled(found, How::Edge));
    }
    let more = points::first_missing(Some(&left), &right, written.listed).or_else(|| points::first_missing(None, &right, written.image));
    if more.is_some() {
        return Ok(Check::sampled(more, How::Edge));
    }
    // 反例の点は見つからなくても、式のまま偽と決まるもの（格子の目よりずっと細いはみ出し）
    if decided == Some(false) {
        return Ok(Check::exact(false, None));
    }
    if open {
        return Ok(Check::unsure("境目のすぐそばの点が、入るかどうかを決められません".into()));
    }
    Ok(Check { empty: !any && !in_x.contains(&true), ..Check::sampled(None, How::Grid) })
}

/// 反例の候補の格子の点を、式のまま確かめ直す個数
const CHECKED: usize = 40;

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
pub(crate) fn undefined_name(text: &str, set: Option<&SetE>, params: &Params) -> Option<String> {
    let known = |n: &str| {
        crate::expand::is_set_name(n)
            || crate::expand::names().iter().any(|m| m == n)
            || params.contains_key(n)
            || coord_index(n).is_some()
            || crate::expand::seq_def(n).is_some()
            || crate::views::data::plane::known(n)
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
