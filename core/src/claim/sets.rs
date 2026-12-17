//! 集合の包含の主張の行（文書 21 の RD14・D20）: `A ⊆ B`・`A ⊂ B`（⊆ と同じ。等しくてもよい）・`A ⊊ B`・`A ⊇ B`・`A ⊄ B`・`A ⊈ B` と、
//! 鎖 `A ⊆ B ⊆ C`・`=` と混ぜた鎖（`=` は集合どうしの等しさ）。カンマで並べた項目も、関係ごとに確かめる。
//!
//! - 有限集合・区間・数の集合（ℕ ⊆ ℤ ⊆ ℚ ⊆ ℝ ⊆ ℂ。ℕ は 1 から）・空集合は正確に、条件の集合は表示範囲の格子
//!   （1 次元は 1001 点、2 次元は 101 × 101、3 次元は 41³）で確かめる
//! - 偽なら説明に反例「4 は左にあって右にありません」、格子で確かめたときは「（表示範囲の格子で確かめました）」
//! - 定義の無い名前（$\mathcal O_X$・$P$・$I_1$）が片側にあれば確かめず、誤り「集合 O_X の定義がありません」

use crate::equation::{coord_index, Plot};
use crate::eval::{Params, Program};
use crate::parser::{parse_set, parse_system_with, Expr, SetE, SUBSET_CHARS};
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

/// 一方が他方に含まれるかの答え
struct Check {
    holds: bool,
    /// 含まれないときの、左にあって右に無い点の文
    witness: Option<String>,
    /// 表示範囲の格子で確かめた
    grid: bool,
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
    let mut grid = false;
    for (k, (c, a, b)) in relations.iter().enumerate() {
        let rel = SetRel::of(*c).unwrap();
        let (holds, why) = relation(rel, a, b, params, &mut grid)?;
        if !holds {
            let place = if total == 1 { String::new() } else { format!("{} つ目の {c} が成り立ちません", k + 1) };
            let detail = match (place.is_empty(), why) {
                (true, Some(w)) => format!(": {w}"),
                (true, None) => String::new(),
                (false, Some(w)) => format!(": {place}（{w}）"),
                (false, None) => format!(": {place}"),
            };
            let by = if grid { "（表示範囲の格子で確かめました）" } else { "" };
            crate::expand::set_kind(format!("成り立たない（偽）{detail}{by}"));
            return Ok(Plot::Multi(Vec::new()));
        }
    }
    crate::expand::set_kind(format!("成り立つ（真）{}", if grid { "（表示範囲の格子で確かめました）" } else { "" }));
    Ok(Plot::Multi(Vec::new()))
}

/// 関係 1 つの真偽と、偽のときの説明
fn relation(rel: SetRel, a: &SetE, b: &SetE, params: &Params, grid: &mut bool) -> Result<(bool, Option<String>), String> {
    let mut sub = |x: &SetE, y: &SetE| -> Result<Check, String> {
        let c = subset(x, y, params)?;
        *grid |= c.grid;
        Ok(c)
    };
    let left_not_right = |c: &Check| c.witness.as_ref().map(|w| format!("{w} は左にあって右にありません"));
    let right_not_left = |c: &Check| c.witness.as_ref().map(|w| format!("{w} は右にあって左にありません"));
    Ok(match rel {
        SetRel::SubEq => {
            let c = sub(a, b)?;
            (c.holds, left_not_right(&c))
        }
        SetRel::SupEq => {
            let c = sub(b, a)?;
            (c.holds, right_not_left(&c))
        }
        SetRel::Sub | SetRel::Sup => {
            let (x, y) = if rel == SetRel::Sub { (a, b) } else { (b, a) };
            let c = sub(x, y)?;
            if !c.holds {
                return Ok((false, if rel == SetRel::Sub { left_not_right(&c) } else { right_not_left(&c) }));
            }
            let back = sub(y, x)?;
            (!back.holds, back.holds.then(|| "左と右が等しい集合です（真部分集合ではありません）".to_string()))
        }
        SetRel::NotSub => {
            let c = sub(a, b)?;
            (!c.holds, c.holds.then(|| "左は右に含まれます".to_string()))
        }
        SetRel::NotSup => {
            let c = sub(b, a)?;
            (!c.holds, c.holds.then(|| "右は左に含まれます".to_string()))
        }
        SetRel::Equal => {
            let c = sub(a, b)?;
            if !c.holds {
                return Ok((false, left_not_right(&c)));
            }
            let d = sub(b, a)?;
            (d.holds, right_not_left(&d))
        }
    })
}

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
        SetE::Named(n) if depth < 8 => match crate::expand::set_def(n) {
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

/// x ⊆ y か（偽なら、x にあって y に無い点）
fn subset(x: &SetE, y: &SetE, params: &Params) -> Result<Check, String> {
    let exact = |holds: bool, witness: Option<String>| Ok(Check { holds, witness: if holds { None } else { witness }, grid: false });
    match (shape(x, params, 0), shape(y, params, 0)) {
        (Shape::Empty, _) => exact(true, None),
        (Shape::Finite(items), _) => {
            for p in &items {
                if !point_in(p, y, params)? {
                    return exact(false, Some(point_text(p)));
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
                    return Ok(Check { holds: false, witness: Some(point_text(&[v])), grid: true });
                }
                v += 1.0;
            }
            Ok(Check { holds: true, witness: None, grid: true })
        }
        (Shape::Numbers('ℂ'), _) => Err("ℂ との包含は確かめられません".into()),
        _ => grid_subset(x, y, params),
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
    let in_x = members(x, da, &cols, params)?;
    if !in_x.iter().any(|&b| b) {
        return Err("左の集合に表示範囲の格子の点が無く、包含を確かめられません".into());
    }
    let in_y = members(y, da, &cols, params)?;
    // 反例は、原点にいちばん近いもの（表示範囲の端の点より分かりやすい）
    let norm = |i: usize| cols.iter().map(|c| c[i] * c[i]).sum::<f64>();
    let miss = (0..in_x.len()).filter(|&i| in_x[i] && !in_y[i]).min_by(|&i, &j| norm(i).total_cmp(&norm(j)));
    Ok(Check {
        holds: miss.is_none(),
        witness: miss.map(|i| point_text(&cols.iter().map(|c| c[i]).collect::<Vec<_>>())),
        grid: true,
    })
}

/// 表示範囲の格子の点（成分ごとの列）
fn grid(dim: usize) -> Vec<Vec<f64>> {
    let b = crate::expand::view_box();
    let n: usize = match dim {
        1 => 1001,
        2 => 101,
        _ => 41,
    };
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

/// 点の列（成分ごとの列 `cols`）が集合 s に属するか
fn members(s: &SetE, dim: usize, cols: &[Vec<f64>], params: &Params) -> Result<Vec<bool>, String> {
    use crate::logic::Op;
    let lookup = crate::expand::set_def;
    let vars: Vec<String> = (0..dim).map(|i| format!("#pt{i}")).collect();
    let point = if dim == 1 { Expr::Var(vars[0].clone()) } else { Expr::Tuple(vars.iter().map(|v| Expr::Var(v.clone())).collect()) };
    let cond = crate::logic::member(&point, s, &lookup)?;
    let clauses = crate::logic::clauses(&cond, &[], &lookup)?;
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
    let count = cols[0].len();
    let mut out = vec![false; count];
    for clause in clauses {
        let mut all = vec![true; count];
        for lit in clause {
            let side = |e: &Expr| -> Result<Vec<f64>, String> {
                let e = crate::expand::expand(e, params)?;
                let prog = Program::compile_with(&e, &names, params).map_err(|err| crate::eval::param_error(err.clone(), || err))?;
                let mut v = vec![C::new(0.0, 0.0); count];
                prog.eval_batch(&refs, &mut v);
                Ok(v.into_iter().map(|z| if z.im.abs() <= 1e-12 * z.re.abs().max(1.0) { z.re } else { f64::NAN }).collect())
            };
            let (l, r) = (side(&lit.l)?, side(&lit.r)?);
            for i in 0..count {
                let (a, b) = (l[i], r[i]);
                let tol = 1e-9 * (1.0 + a.abs().max(b.abs()));
                all[i] &= match lit.op {
                    Op::Lt => a < b - tol,
                    Op::Le => a <= b + tol,
                    Op::Eq => (a - b).abs() <= tol,
                    Op::Ne => (a - b).abs() > tol,
                };
            }
        }
        for i in 0..count {
            out[i] |= all[i];
        }
    }
    Ok(out)
}

/// 数の点 p が集合 s に属するか
fn point_in(p: &[f64], s: &SetE, params: &Params) -> Result<bool, String> {
    let cols: Vec<Vec<f64>> = p.iter().map(|&v| vec![v]).collect();
    let lookup = crate::expand::set_def;
    let dim = crate::logic::arity(s, &lookup).unwrap_or(p.len());
    if dim != p.len() {
        return Ok(false);
    }
    Ok(members(s, p.len(), &cols, params)?[0])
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
