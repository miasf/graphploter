//! 足し算の成り立たない集合関数 $\nu$（文書 41 の CG8）: $\nu(A)=\lambda(A)^2$・$\sqrt{\lambda(A)}$・$|A|^2$・$g(P(A))$ の行と、
//! 有限集合の表 $\nu(\varnothing)=0,\ \nu(\{1\})=0.3,\dots$。
//!
//! 測度の行（$\mu(A)=2\lambda(A)+\#(A\cap B)$ のように、大きさの和で書けるもの）は今までどおり `read.rs` が読む。ここは和で書けないものだけ。
//!
//! - 式の行は、大きさ（[`Leaf`]。どれも普通の測度）の所を文字に替えた式 $G(m_1,m_2,\dots)$ で持つ
//! - 値 $\nu(A)$（[`Capacity::size`]）と、高さの動く集合 $\nu(\{f\ge t\})$ の $t$ の式（[`Capacity::moving`]）は、どちらも $G$ に大きさを入れる
//! - 増えるだけか（$A\subseteq B\Rightarrow\nu(A)\le\nu(B)$）と $\nu(\varnothing)=0$ は [`Capacity::check`]。破れば、集合の組を実際に測って挙げる
//! - 積分は `capacity/integral.rs`、絵は `capacity/draw.rs`、足し算・凸の行の説明は `capacity/compare.rs`
//!
//! 積分の書き方 `(C) @lebint(…; nu)(f)`・`(S) @lebint(…)` は、解析器（`parser/notation.rs`）が測度の引数を `choquet(nu)`・`sugeno(nu)` で包む。
//! テストは `core/tests/nonadditive.rs`

use std::cmp::Ordering;

use super::exprs::{self, num, sub, var};
use super::mass::{Kind, Mass, Measure, Meter};
use super::sets::{self, Sets};
use super::{lebesgue, read, set_of, short, shown};
use crate::belongs::Answer;
use crate::exact::num::Rat;
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Rel, SetE};
use crate::views::darboux::shape::{rises, shape};
use crate::views::{split_outside, unwritten, written, Known};

mod compare;
mod draw;
mod integral;

pub(super) use compare::told;
pub(super) use draw::{definition, over};
pub(super) use integral::{by_levels, lettered, listed as points, mass, pointed};

/// 行の種類の名前
pub(super) const LABEL: &str = "集合関数";
/// 測度の引数を包む命令（ショケ積分・上限と最小の積分）
pub(super) const CHOQUET: &str = "choquet";
pub(super) const SUGENO: &str = "sugeno";
/// 端がこれより遠ければ ∞ とみなす
const FAR: f64 = crate::line_set::image::FAR;

/// 引き受けた行の中身（文のまま）
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Held {
    /// $\nu(A)=G(\lambda(A),\dots)$: 集合の文字・右辺・「$A\subseteq X$」の X
    Formula { set: String, body: String, within: Option<String> },
    /// 有限集合の表: 集合の文と値の文
    Table(Vec<(String, String)>),
}

// ---------------------------------------------------------------------------
// 行を読む
// ---------------------------------------------------------------------------

/// 集合関数の行なら、名前と中身（全部の行で呼ばれるので、文字の並びで早く返す）
pub(super) fn held(line: &str, known: &Known) -> Option<(String, Held)> {
    let (left, right) = line.split_once('=')?;
    let (head, inner) = left.trim().strip_suffix(')')?.split_once('(')?;
    let name = read::name_of(head).filter(|n| !known.params.contains_key(n))?;
    let inner = inner.trim();
    if inner == "∅" || inner.starts_with('⦃') {
        return table(line, &name, known).map(|t| (name, t));
    }
    let letter = inner.chars().count() == 1 && inner.chars().all(|c| c.is_ascii_uppercase());
    if !letter || known.params.contains_key(inner) || line.contains(['⇔', '⇒', '∣']) {
        return None;
    }
    if !(right.contains("abs(") || right.contains('{') || right.contains("P_(") || known.claims.iter().any(|c| c.label == super::LABEL && right.contains(&written(c.name())))) {
        return None;
    }
    let (body, within) = conditions(right, inner)?;
    let e = read::parse_body(&body, inner, names(known)).ok()?;
    let mut leaves = 0;
    let opened = opened(&e, inner, &mut |_| {
        leaves += 1;
        Some(var("capleafa"))
    })?;
    // 大きさのほかの所に集合の文字があれば、別の定義
    if leaves == 0 || mentions(&opened, inner) {
        return None;
    }
    let sized = {
        let mut found = false;
        self::opened(&e, inner, &mut |l| {
            found |= matches!(l, LeafText::Size(_));
            Some(num(0.0))
        });
        found
    };
    // 大きさの和は、今までどおり測度の行
    if !sized && linear(&opened) == Some(true) {
        return None;
    }
    Some((name, Held::Formula { set: inner.into(), body, within }))
}

/// 右辺を、式と「A⊆X」の X に分ける
fn conditions(right: &str, set: &str) -> Option<(String, Option<String>)> {
    let within = |t: &str| {
        let t = t.trim();
        let t = t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(t).trim();
        ["⊆", "⊂"].iter().find_map(|s| t.strip_prefix(set)?.trim_start().strip_prefix(s)).map(|x| x.trim().to_string())
    };
    let parts = split_outside(right, ',')?;
    match parts.as_slice() {
        [body] => {
            // 式 (A⊆[0,1]) の、後ろの括弧
            let chars: Vec<char> = body.text.chars().collect();
            let open = (0..chars.len()).filter(|k| chars[*k] == '(').find(|k| crate::views::matching(&chars, *k) == Some(chars.len() - 1));
            if let Some(k) = open {
                let tail: String = chars[k..].iter().collect();
                if let Some(x) = within(&tail) {
                    return Some((chars[..k].iter().collect::<String>().trim().into(), Some(x)));
                }
            }
            Some((body.text.clone(), None))
        }
        [body, tail] => within(&tail.text).map(|x| (body.text.clone(), Some(x))),
        _ => None,
    }
}

/// 解析器に渡す名前: 測度の行の印と、ほかの行で決めた関数
fn names(known: &Known) -> Vec<String> {
    let mut out = known.claims.parser_names();
    for l in known.lines {
        let Some((h, inner)) = l.split_once('=').and_then(|(h, _)| h.trim().strip_suffix(')')).and_then(|h| h.split_once('(')) else { continue };
        let plain = inner.split(',').all(|v| v.trim().chars().all(char::is_alphanumeric));
        out.extend(read::name_of(h).filter(|n| plain && !known.params.contains_key(n)));
    }
    out
}

/// 行の中の大きさ 1 つ
enum LeafText<'e> {
    /// $|A|$・$|A\cap B|$
    Size(SetE),
    /// $\lambda(A)$・$P(A\cap B)$・$\int_Ag\,dx$
    Measure(&'e Expr),
}

/// 式の大きさの所を `leaf` の答えに替えたもの（`leaf` が None なら None）
fn opened(e: &Expr, set: &str, leaf: &mut dyn FnMut(LeafText) -> Option<Expr>) -> Option<Expr> {
    let found = std::cell::RefCell::new((leaf, true));
    let out = e.rewrite(&|n| {
        let l = match n {
            Expr::Call(Func::Abs, a) if matches!(a.as_slice(), [Expr::Var(v)] if v == set) => LeafText::Size(SetE::Named(set.into())),
            Expr::Op { op, args } if op == "size" => LeafText::Size(args.first().and_then(set_of).filter(|_| mentions(n, set))?.clone()),
            Expr::Op { op, .. } if matches!(op.as_str(), "measure" | "length" | "area" | "volume" | "intset") && mentions(n, set) => LeafText::Measure(n),
            _ => return None,
        };
        let mut f = found.borrow_mut();
        let r = (f.0)(l);
        f.1 &= r.is_some();
        r.or(Some(num(0.0)))
    });
    let ok = found.into_inner().1;
    ok.then_some(out)
}

/// 式に集合の文字が出てくるか
fn mentions(e: &Expr, set: &str) -> bool {
    format!("{e:?}").contains(&format!("\"{set}\""))
}

/// 大きさ（文字 `capleafa`）の、定数を足さない 1 次式か（大きさを使わない式なら `Some(false)`、和で書けなければ None）
fn linear(e: &Expr) -> Option<bool> {
    let own = |e: &Expr| e.uses_var("capleafa");
    match e {
        Expr::Var(v) if v == "capleafa" => Some(true),
        Expr::Neg(a) => linear(a),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => (linear(a)? && linear(b)?).then_some(true),
        Expr::Bin(BinOp::Mul, a, b) if !own(a) => linear(b),
        Expr::Bin(BinOp::Mul, a, b) if !own(b) => linear(a),
        Expr::Bin(BinOp::Div, a, b) if !own(b) => linear(a),
        e if !own(e) => Some(false),
        _ => None,
    }
}

/// 表の行 `nu(⦃1⦄)=0.3, …` の、名前 `name` の組。ほかの形の混じった行は None
fn entries(line: &str, name: &str) -> Option<Vec<(String, String)>> {
    if !line.contains('=') || !line.contains('(') {
        return None;
    }
    split_outside(line, ',')?
        .iter()
        .map(|part| {
            let (left, right) = part.text.split_once('=')?;
            let (head, inner) = left.trim().strip_suffix(')')?.split_once('(')?;
            let set = inner.trim();
            let finite = set == "∅" || set.starts_with('⦃') && set.ends_with('⦄') && !set.contains(['∣', '∪', '∩', '∖', '△']);
            let value = right.trim();
            (unwritten(head.trim()) == name && finite && !value.is_empty() && !value.contains(['=', '<', '>', '≤', '≥', '⦃'])).then(|| (set.to_string(), value.to_string()))
        })
        .collect()
}

/// 有限集合の表（1 行に並べても、何行に分けてもよい）
fn table(line: &str, name: &str, known: &Known) -> Option<Held> {
    entries(line, name)?;
    if read::taken(name, line, known) && known.lines.iter().any(|l| defines(l, name)) || known.claims.get(name).is_some() {
        return None;
    }
    let mut all: Vec<(String, String)> = Vec::new();
    for l in known.lines {
        all.extend(entries(l, name).unwrap_or_default());
    }
    if !known.lines.contains(&line) {
        all.extend(entries(line, name)?);
    }
    // 1 つだけの μ({1}) = 0 や、全部 0 の行は、今までどおり長さで測った文
    (all.len() >= 2 && all.iter().any(|(s, v)| s != "∅" && v.trim().parse::<f64>() != Ok(0.0))).then_some(Held::Table(all))
}

/// 行が、名前 `name` の定義（表のほか）か
fn defines(line: &str, name: &str) -> bool {
    let Some((left, _)) = line.split_once('=') else { return false };
    let left = left.trim();
    let left = left.strip_prefix("d ").unwrap_or(left);
    entries(line, name).is_none() && (unwritten(left) == name || left.split_once('(').is_some_and(|(h, a)| unwritten(h) == name && !a.contains(['⦃', '∅', '∪'])))
}

// ---------------------------------------------------------------------------
// 集合関数の値
// ---------------------------------------------------------------------------

/// 大きさ 1 つ
#[derive(Debug, Clone)]
pub(super) enum Leaf {
    Measure(Measure),
    /// $|A|$（有限集合なら個数、ほかは長さ・面積）。制限の集合
    Size(Option<SetE>),
}

/// 表の値
#[derive(Debug, Clone)]
pub(super) struct Entry {
    pub expr: Expr,
    pub value: f64,
    exact: Option<Rat>,
}

#[derive(Debug, Clone)]
pub(super) enum Rule {
    /// 大きさ（文字 [`letter`]）の式
    Formula { leaves: Vec<Leaf>, g: Expr },
    /// 点（小さい順）と、部分集合（点の番号のビット）ごとの値
    Table { points: Vec<(f64, Expr)>, values: Vec<Entry> },
}

/// 集合関数 1 つ
#[derive(Debug, Clone)]
pub(super) struct Capacity {
    /// 画面に出す名前
    pub name: String,
    pub rule: Rule,
    /// 全体の集合（「A⊆X」の X・表の点の全部）
    pub whole: Option<SetE>,
    /// 足し算の成り立つ測度をそのまま包んだもの（$(C)\int f\,d\mu$ の $\mu$）
    pub measure: Option<Measure>,
}

/// 増えるだけか
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Check {
    Proven,
    /// 確かめきれない
    Unsure,
    /// 破れる集合の組（説明の文）
    Broken(String),
}

/// k 番目の大きさの文字
fn letter(k: usize) -> String {
    format!("capleaf{}", (b'a' + (k % 26) as u8) as char) + &"z".repeat(k / 26)
}

/// 式を、使う文字を残したまま展開する
fn unfold(x: &mut Expander, e: &Expr) -> Result<Expr, String> {
    x.scalar(e)
}

/// 名前が集合関数か
pub(super) fn is_capacity(x: &Expander, e: &Expr) -> bool {
    matches!(e, Expr::Var(n) if !x.params.contains_key(n) && x.defs.views.get(n).is_some_and(|c| c.label == LABEL))
}

/// 行で決めた集合関数
pub(super) fn of_name(x: &mut Expander, name: &str) -> Result<Capacity, String> {
    let claim = x.defs.views.used(name, x.params).ok_or("内部エラー: 集合関数の名前")?;
    let held = claim.data.as_ref().and_then(|d| d.downcast_ref::<Held>()).ok_or("内部エラー: 集合関数の行")?;
    of_held(x, name, held)
}

pub(super) fn of_held(x: &mut Expander, name: &str, held: &Held) -> Result<Capacity, String> {
    match held {
        Held::Formula { set, body, within } => {
            let e = read::parse_body(body, set, crate::expand::names())?;
            let mut leaves: Vec<Leaf> = Vec::new();
            // 同じ大きさが何度出てきても、文字は 1 つ
            let mut seen: Vec<String> = Vec::new();
            let mut wrong = None;
            let g = opened(&e, set, &mut |l| {
                let key = match &l {
                    LeafText::Size(s) => format!("{s:?}"),
                    LeafText::Measure(e) => format!("{e:?}"),
                };
                if let Some(k) = seen.iter().position(|s| *s == key) {
                    return Some(var(&letter(k)));
                }
                let leaf = match l {
                    LeafText::Size(SetE::Named(n)) if n == *set => Ok(Leaf::Size(None)),
                    LeafText::Size(SetE::Inter(a, b)) if matches!(&*a, SetE::Named(n) if n == set) => Ok(Leaf::Size(Some(*b))),
                    LeafText::Size(SetE::Inter(a, b)) if matches!(&*b, SetE::Named(n) if n == set) => Ok(Leaf::Size(Some(*a))),
                    LeafText::Size(_) => Err(format!("集合関数の決め方は、|{set}|・|{set} ∩ B| の式で書いてください")),
                    LeafText::Measure(e) => read::of_set_function(x, set, e).map(Leaf::Measure),
                };
                match leaf {
                    Ok(l) => {
                        leaves.push(l);
                        seen.push(key);
                    }
                    Err(e) => wrong = Some(e),
                }
                Some(var(&letter(leaves.len().max(1) - 1)))
            });
            if let Some(e) = wrong {
                return Err(e);
            }
            let g = unfold(x, &g.ok_or("内部エラー: 集合関数の式")?)?;
            let letters: Vec<String> = (0..leaves.len()).map(letter).collect();
            let known: Vec<&str> = letters.iter().map(String::as_str).collect();
            if let Some(e) = crate::eval::param_error_in(&g, &known, x.params) {
                return Err(e);
            }
            super::note_sliders(&g, x.params);
            let whole = match within {
                Some(t) => Some(lebesgue::named(&crate::parser::parse_set(t, &crate::expand::names()).map_err(|e| e.to_string())?)),
                None => None,
            };
            Ok(Capacity { name: shown(name), rule: Rule::Formula { leaves, g }, whole, measure: None })
        }
        Held::Table(rows) => of_table(x, name, rows),
    }
}

fn of_table(x: &mut Expander, name: &str, rows: &[(String, String)]) -> Result<Capacity, String> {
    let label = shown(name);
    let mut read: Vec<(Vec<(f64, Expr)>, Entry, String)> = Vec::new();
    for (set, value) in rows {
        let items = match crate::parser::parse_set(set, &crate::expand::names()).map_err(|e| e.to_string())? {
            SetE::Empty => Vec::new(),
            SetE::Finite(v) => v,
            _ => return Err(format!("{label} の表の集合は、{{1, 2}} のように要素を並べて書いてください")),
        };
        let mut at = Vec::new();
        for e in items {
            let v = exprs::value(&e, x.params).filter(|v| v.is_finite()).ok_or_else(|| format!("{label} の表の集合の要素は、数にしてください"))?;
            at.push((v, e));
        }
        let e = crate::parser::parse_with(value, &crate::expand::names()).map_err(|e| e.to_string())?;
        let v = exprs::value(&e, x.params).filter(|v| v.is_finite()).ok_or_else(|| format!("{label} の表の値 {value} は、数にしてください"))?;
        read.push((at, Entry { exact: exprs::rational(&e, x.params), expr: e, value: v }, pretty(set)));
    }
    let mut points: Vec<(f64, Expr)> = Vec::new();
    for (v, e) in read.iter().flat_map(|r| &r.0) {
        if !points.iter().any(|p| p.0 == *v) {
            points.push((*v, e.clone()));
        }
    }
    points.sort_by(|a, b| a.0.total_cmp(&b.0));
    if points.len() > 40 {
        return Err("計算が大きすぎます（表の点の数）".into());
    }
    let full = (1u64 << points.len()) - 1;
    let mut values: std::collections::BTreeMap<u64, Entry> = std::collections::BTreeMap::new();
    for (at, entry, text) in read {
        let mask = at.iter().filter_map(|(v, _)| points.iter().position(|p| p.0 == *v)).fold(0u64, |m, k| m | 1 << k);
        if let Some(old) = values.get(&mask) {
            if compare_entries(old, &entry) != Ordering::Equal {
                return Err(format!("{label}({text}) の値が 2 つあります（{} と {}）", short(old.value), short(entry.value)));
            }
        }
        values.insert(mask, entry);
    }
    values.entry(0).or_insert(Entry { expr: num(0.0), value: 0.0, exact: Some(Rat::from(crate::exact::num::Int::from(0))) });
    let lost: Vec<u64> = (0..=full).filter(|m| !values.contains_key(m)).take(4).collect();
    if !lost.is_empty() {
        let list = lost.iter().take(3).map(|m| format!("{label}({})", subset(&points, *m))).collect::<Vec<_>>().join("・");
        return Err(format!("{list}{} の値がありません（集合関数の表には、全体の集合 {} の部分集合の全部の値が要ります）", if lost.len() > 3 { " など" } else { "" }, subset(&points, full)));
    }
    let whole = SetE::Finite(points.iter().map(|p| p.1.clone()).collect());
    Ok(Capacity { name: label, rule: Rule::Table { points, values: values.into_values().collect() }, whole: Some(whole), measure: None })
}

fn pretty(set: &str) -> String {
    set.replace('⦃', "{").replace('⦄', "}")
}

/// 部分集合の文 {1, 3}
fn subset(points: &[(f64, Expr)], mask: u64) -> String {
    if mask == 0 {
        return "∅".into();
    }
    let v: Vec<String> = points.iter().enumerate().filter(|(k, _)| mask >> k & 1 == 1).map(|(_, p)| short(p.0)).collect();
    format!("{{{}}}", v.join(", "))
}

/// 値の大小（分数なら丸めずに。丸めの差だけなら等しいとみなす）
fn order(a: f64, b: f64) -> Ordering {
    // −∞ と 1 の差は ∞ なので、丸めの幅では比べない
    if a.is_infinite() || b.is_infinite() {
        return a.total_cmp(&b);
    }
    if (a - b).abs() <= 1e-11 * (1.0 + a.abs().max(b.abs())) { Ordering::Equal } else { a.total_cmp(&b) }
}

fn compare_entries(a: &Entry, b: &Entry) -> Ordering {
    match (&a.exact, &b.exact) {
        (Some(p), Some(q)) => p.cmp(q),
        _ => order(a.value, b.value),
    }
}

/// 有限個か、離れた点の並びの集合か（$|A|$ を個数と読む）
pub(super) fn scattered(x: &mut Expander, s: &SetE) -> bool {
    let sets = Sets::new(x.params);
    sets.countable(s) || sets.discrete(s) || points(x, s).is_some()
}

impl Capacity {
    /// $|A|$ だけの式か（$d(A)=2|A|+1$ のような、積分に使わない定義にもある形）
    pub fn only_sizes(&self) -> bool {
        matches!(&self.rule, Rule::Formula { leaves, .. } if leaves.iter().all(|l| matches!(l, Leaf::Size(_))))
    }

    /// 測度を包む（層で切る計算を、同じ道で）
    pub fn of_measure(m: Measure, name: String) -> Capacity {
        Capacity { name, rule: Rule::Formula { leaves: vec![Leaf::Measure(m.clone())], g: var(&letter(0)) }, whole: None, measure: Some(m) }
    }

    /// 大きさごとの測度（$|A|$ は、測る集合 `on` が離れた点なら個数）と、測る集合
    fn leaves(&self, x: &mut Expander, on: &SetE) -> Vec<Measure> {
        let Rule::Formula { leaves, .. } = &self.rule else { return Vec::new() };
        leaves
            .iter()
            .map(|l| match l {
                Leaf::Measure(m) => m.clone(),
                Leaf::Size(cut) => {
                    let m = if scattered(x, on) { Measure::of(Kind::Count, 0) } else { Measure::lebesgue() };
                    if let Some(s) = cut { m.on(s) } else { m }
                }
            })
            .collect()
    }

    /// 大きさを入れた値
    fn put(&self, x: &mut Expander, sizes: Vec<Mass>) -> Result<Mass, String> {
        let Rule::Formula { g, .. } = &self.rule else { return Err("内部エラー: 表の集合関数".into()) };
        let exact = sizes.iter().all(|m| m.exact);
        let notes: Vec<String> = Vec::new();
        let mut e = g.clone();
        for (k, m) in sizes.iter().enumerate().filter(|(_, m)| !m.value.is_infinite()) {
            e = exprs::put(&e, &letter(k), &m.expr);
        }
        // ∞ は極限で（√∞ = ∞・1 − e^{−∞} = 1）
        for (k, _) in sizes.iter().enumerate().filter(|(_, m)| m.value.is_infinite()) {
            let n = letter(k);
            if !e.uses_var(&n) {
                continue;
            }
            e = match exprs::limit_at_infinity(&e, &n, x.params) {
                Some(Ok(e)) => e,
                Some(Err(s)) => return Ok(Mass { expr: num(f64::from(s) * f64::INFINITY), value: f64::from(s) * f64::INFINITY, exact: true, notes }),
                None => return Err(format!("{} の値は、大きさが ∞ の集合では決められません", self.name)),
            };
        }
        let mut out = Meter { x }.mass(e, exact)?;
        out.notes = notes;
        Ok(out)
    }

    /// $\nu(A)$
    pub fn size(&self, x: &mut Expander, s: &SetE) -> Result<Mass, String> {
        match &self.rule {
            Rule::Formula { .. } => {
                self.inside(x, s)?;
                let mut sizes = Vec::new();
                for m in self.leaves(x, s) {
                    sizes.push(Meter { x }.measure(&m, s)?);
                }
                self.put(x, sizes)
            }
            Rule::Table { points, values } => {
                self.inside(x, s)?;
                let mut mask = 0u64;
                for (k, p) in points.iter().enumerate() {
                    if (Meter { x }).inside(std::slice::from_ref(&p.1), s)? {
                        mask |= 1 << k;
                    }
                }
                let v = &values[mask as usize];
                Ok(Mass { expr: v.expr.clone(), value: v.value, exact: true, notes: Vec::new() })
            }
        }
    }

    /// 並べた集合が、全体の集合に入っているか
    fn inside(&self, x: &mut Expander, s: &SetE) -> Result<(), String> {
        let Some(whole) = &self.whole else { return Ok(()) };
        let listed = match sets::resolved(s, x.params) {
            SetE::Finite(v) => v,
            _ => Vec::new(),
        };
        for e in &listed {
            if !(Meter { x }).inside(std::slice::from_ref(e), whole)? {
                let v = exprs::value(e, x.params).map_or("?".into(), short);
                return Err(format!("{v} は、{} を決めた全体の集合に入っていません", self.name));
            }
        }
        // 区間は、全体からはみ出す長さが無いこと
        if listed.is_empty() && matches!(self.rule, Rule::Formula { .. }) {
            let out = SetE::Diff(Box::new(s.clone()), Box::new(whole.clone()));
            if crate::expand::isolated(|| super::size_of(x, &out)).is_ok_and(|m| m.value > 0.0) {
                return Err(format!("{} を決めた全体の集合から、はみ出しています", self.name));
            }
        }
        Ok(())
    }

    /// 高さの動く集合 $\{u\in A\mid f(u)\mathrel rc\}$ の $\nu$ を、$c$ の式に。動かない集合なら None
    pub fn moving(&self, x: &mut Expander, s: &SetE) -> Option<Result<Expr, String>> {
        let level = lebesgue::layers::read(x, s)?;
        Some(match &self.rule {
            Rule::Table { points, .. } => {
                let on = level.on.clone();
                self.steps_of(x, points, &level, &on)
            }
            Rule::Formula { g, .. } => {
                let mut e = g.clone();
                for (k, m) in self.leaves(x, &level.on).into_iter().enumerate() {
                    match lebesgue::layers::moving(x, &m, s)? {
                        Ok(size) => e = exprs::put(&e, &letter(k), &size),
                        Err(why) => return Some(Err(why)),
                    }
                }
                unfold(x, &e)
            }
        })
    }

    /// 表の集合関数の、高さごとの段
    fn steps_of(&self, x: &mut Expander, points: &[(f64, Expr)], level: &lebesgue::layers::Level, on: &SetE) -> Result<Expr, String> {
        let Rule::Table { values, .. } = &self.rule else { return Err("内部エラー: 集合関数の表".into()) };
        let c = x.scalar(&level.c)?;
        let q = lebesgue::Ask::of(x, &level.f, &level.v, on, Measure::of(Kind::Count, 0))?;
        let mut at: Vec<(usize, Mass)> = Vec::new();
        for (k, p) in points.iter().enumerate() {
            if (Meter { x }).inside(std::slice::from_ref(&p.1), &q.on)? {
                at.push((k, Meter { x }.value_at(&q.f, std::slice::from_ref(&p.1))?));
            }
        }
        let up = matches!(level.r, Rel::Gt | Rel::Ge);
        at.sort_by(|a, b| if up { a.1.value.total_cmp(&b.1.value) } else { b.1.value.total_cmp(&a.1.value) });
        let strict = matches!(level.r, Rel::Gt | Rel::Lt);
        let mut list = Vec::new();
        for j in 0..at.len() {
            if j > 0 && at[j].1.value == at[j - 1].1.value {
                continue;
            }
            let v = at[j].1.expr.clone();
            let margin = if up { sub(v, c.clone()) } else { sub(c.clone(), v) };
            let mask = at[j..].iter().fold(0u64, |m, p| m | 1 << p.0);
            list.push((vec![(margin, strict)], values[mask as usize].expr.clone()));
        }
        x.scalar(&lebesgue::layers::cases(list, values[0].expr.clone()))
    }

    // -------------------------------------------------------- 増えるだけか

    /// $\nu(\varnothing)=0$ と、増えるだけか（全体は `on` か、行に書いた X か、数直線）
    pub fn check(&self, x: &mut Expander, on: Option<&SetE>) -> Result<Check, String> {
        if let Some(m) = &self.measure {
            // 符号つき測度は、増えるだけではない
            let negative = crate::expand::isolated(|| self.falls(x, on));
            return Ok(match negative {
                Some(t) => Check::Broken(t),
                None if m.parts.iter().all(|p| matches!(&p.kind, Kind::Density(Expr::Num(v)) if *v >= 0.0) && matches!(p.scale, Expr::Num(c) if c >= 0.0)) => Check::Proven,
                None => Check::Unsure,
            });
        }
        let empty = self.size(x, &SetE::Empty)?;
        if order(empty.value, 0.0) != Ordering::Equal {
            return Ok(Check::Broken(format!("{}(∅) = {} です。∅ での値は 0 にしてください", self.name, short(empty.value))));
        }
        if let Rule::Table { points, values } = &self.rule {
            for mask in 0..values.len() as u64 {
                for k in (0..points.len()).filter(|k| mask >> k & 1 == 0) {
                    let more = mask | 1 << k;
                    if compare_entries(&values[mask as usize], &values[more as usize]) == Ordering::Greater {
                        return Ok(Check::Broken(self.pair(&subset(points, mask), &subset(points, more), values[mask as usize].value, values[more as usize].value)));
                    }
                }
            }
            return Ok(Check::Proven);
        }
        if self.rises(x, on) {
            return Ok(Check::Proven);
        }
        Ok(crate::expand::isolated(|| self.falls(x, on)).map_or(Check::Unsure, Check::Broken))
    }

    fn pair(&self, a: &str, b: &str, p: f64, q: f64) -> String {
        let n = &self.name;
        format!("{a} ⊆ {b} なのに、{n}({a}) = {} > {n}({b}) = {} です", short(p), short(q))
    }

    /// $G$ が、取りうる大きさの範囲で、どの大きさについても減らないか
    fn rises(&self, x: &mut Expander, on: Option<&SetE>) -> bool {
        let Rule::Formula { leaves, g } = &self.rule else { return false };
        let whole = on.or(self.whole.as_ref()).cloned().unwrap_or(SetE::Numbers('ℝ'));
        let measures = self.leaves(x, &whole);
        let mut tops = Vec::new();
        for m in &measures {
            // 負の重みのある大きさは、増えるだけと言えない
            let fine = m.parts.iter().all(|p| exprs::value(&p.scale, x.params).is_some_and(|c| c >= 0.0) && nonnegative(&p.kind, x));
            if !fine {
                return false;
            }
            tops.push(crate::expand::isolated(|| Meter { x }.measure(m, &whole)).map_or(f64::INFINITY, |m| m.value));
        }
        let counted = leaves.len() == 1 && measures[0].parts.iter().all(|p| matches!(p.kind, Kind::Count));
        if let ([_], [top]) = (leaves.as_slice(), tops.as_slice()) {
            if self.rises_alone(x, g, *top, counted) {
                return true;
            }
        }
        let ranges: Vec<(String, f64)> = tops.iter().enumerate().map(|(k, t)| (letter(k), *t)).collect();
        ranges.iter().all(|(n, _)| crate::diff::diff(g, n).is_ok_and(|d| lowest(&d, &ranges, x).is_some_and(|v| v >= 0.0)))
    }

    /// 大きさが 1 つのときは、上がるだけ・下がるだけの区間に分けて見る（個数なら、整数の所だけ）
    fn rises_alone(&self, x: &mut Expander, g: &Expr, top: f64, counted: bool) -> bool {
        let n = letter(0);
        if !g.uses_var(&n) {
            return true;
        }
        let Ok(form) = shape(g, &n, x.params, 0.0, if top >= FAR { FAR } else { top }) else { return false };
        if top == 0.0 {
            return true;
        }
        if !form.complete() || !form.holes.is_empty() {
            return false;
        }
        let at = |v: f64| exprs::value(&exprs::put(g, &n, &num(v)), x.params);
        // 区間の間の値も、増える向きに並ぶか
        let mut last = f64::NEG_INFINITY;
        for node in &form.nodes {
            for v in [node.before, node.v, node.after].into_iter().flatten() {
                if !counted && order(v, last) == Ordering::Less {
                    return false;
                }
                last = last.max(v);
            }
        }
        for gap in &form.gaps {
            let near = if gap.b >= FAR { 32.0 } else { 10f64.max(2.0 * gap.b) };
            let (runs, stuck) = rises(gap, &n, x.params, near);
            if !stuck.is_empty() {
                return false;
            }
            for r in runs.iter().filter(|r| order(r.to, r.from) == Ordering::Less) {
                // 個数は整数だけを取るので、下がる所の前後の整数で比べる
                let (a, b) = (r.a.floor(), r.b.ceil());
                if !counted || b - a > 1000.0 {
                    return false;
                }
                let v: Vec<Option<f64>> = (a as i64..=b as i64).map(|k| at(k as f64)).collect();
                if v.windows(2).any(|w| !matches!(w, [Some(p), Some(q)] if order(*p, *q) != Ordering::Greater)) {
                    return false;
                }
            }
        }
        true
    }

    /// 減る集合の組を、全体の中の区間・点の列の上で、実際に測って探す（見つかれば、その説明）
    fn falls(&self, x: &mut Expander, on: Option<&SetE>) -> Option<String> {
        let whole = on.or(self.whole.as_ref()).cloned();
        let mut chains: Vec<Vec<(SetE, String)>> = Vec::new();
        let listed = whole.as_ref().and_then(|w| crate::relation::enumerate(&sets::opened(w, x.params), x.params));
        let finite = |v: &[f64]| (SetE::Finite(v.iter().map(|v| lebesgue::exactly(*v)).collect()), format!("{{{}}}", v.iter().map(|v| short(*v)).collect::<Vec<_>>().join(", ")));
        if let Some(points) = listed {
            let points: Vec<f64> = points.into_iter().filter_map(|p| p.first().copied()).collect();
            let up = (1..=points.len()).map(|k| finite(&points[..k])).collect();
            let down = (0..points.len()).rev().map(|k| finite(&points[k..])).collect();
            chains.extend([up, down]);
        } else {
            let span = |a: f64, b: f64| (SetE::closed(lebesgue::exactly(a), lebesgue::exactly(b)), format!("[{}, {}]", short(a), short(b)));
            let line = whole.as_ref().and_then(|w| Sets::new(x.params).line(w)).and_then(|c| c.reach());
            let (a, b) = line.unwrap_or((f64::NEG_INFINITY, f64::INFINITY));
            if a.is_finite() && b.is_finite() {
                chains.push((1..=8).map(|k| span(a, a + (b - a) * f64::from(k) / 8.0)).collect());
                chains.push((0..8).rev().map(|k| span(a + (b - a) * f64::from(k) / 8.0, b)).collect());
            } else {
                let a = if a.is_finite() { a } else if b.is_finite() { b - 16.0 } else { 0.0 };
                chains.push([0.25, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 16.0].iter().map(|k| span(a, a + k)).collect());
            }
            if whole.is_none() {
                chains.push((1..=8).map(|k| finite(&(1..=k).map(f64::from).collect::<Vec<_>>())).collect());
            }
        }
        for chain in chains {
            let mut last: Option<(String, f64)> = Some(("∅".into(), 0.0));
            for (s, text) in chain {
                let Ok(m) = self.size(x, &s) else {
                    last = None;
                    continue;
                };
                if let Some((t, v)) = &last {
                    if order(*v, m.value) == Ordering::Greater {
                        return Some(self.pair(t, &text, *v, m.value));
                    }
                }
                last = Some((text, m.value));
            }
        }
        None
    }
}

/// 測度の部分が、負の重みを持たないと分かるか
fn nonnegative(k: &Kind, x: &mut Expander) -> bool {
    let params = x.params;
    let at_least = |e: &Expr, n: &str| {
        let Ok(e) = crate::expand::expand(e, params) else { return false };
        if !e.uses_var(n) {
            return exprs::value(&e, params).is_some_and(|v| v >= 0.0);
        }
        low(&e, &[(n.to_string(), (f64::NEG_INFINITY, f64::INFINITY))], params).is_some_and(|r| r.0 >= 0.0)
    };
    match k {
        Kind::Density(g) => at_least(g, "x"),
        Kind::Point(_) | Kind::Count | Kind::Cdf { .. } => true,
        Kind::Points { weight, n, .. } => at_least(weight, n),
        Kind::Similar { weight, .. } => matches!(weight, Expr::Num(v) if *v >= 0.0),
        Kind::Image { of, .. } => of.parts.iter().all(|p| exprs::value(&p.scale, x.params).is_some_and(|c| c >= 0.0) && nonnegative(&p.kind, x)),
        _ => false,
    }
}

/// 式の、大きさの範囲（0 から上端）の上での下限（区間の計算で。分からなければ None）
fn lowest(e: &Expr, ranges: &[(String, f64)], x: &Expander) -> Option<f64> {
    let box_: Vec<(String, (f64, f64))> = ranges.iter().map(|(n, t)| (n.clone(), (0.0, *t))).collect();
    low(e, &box_, x.params).map(|r| r.0)
}

/// 式の値の範囲（四則・べき・指数・根号・最小と最大だけの、区間の計算）
fn low(e: &Expr, box_: &[(String, (f64, f64))], params: &crate::eval::Params) -> Option<(f64, f64)> {
    let go = |e: &Expr| low(e, box_, params);
    // 0·∞ = 0
    let times = |a: f64, b: f64| if a == 0.0 || b == 0.0 { 0.0 } else { a * b };
    if !box_.iter().any(|(n, _)| e.uses_var(n)) {
        return exprs::value(e, params).filter(|v| !v.is_nan()).map(|v| (v, v));
    }
    let out = match e {
        Expr::Var(v) => box_.iter().find(|(n, _)| n == v)?.1,
        Expr::Neg(a) => go(a).map(|(p, q)| (-q, -p))?,
        Expr::Bin(BinOp::Add, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            (a.0 + b.0, a.1 + b.1)
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            (a.0 - b.1, a.1 - b.0)
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            let v = [times(a.0, b.0), times(a.0, b.1), times(a.1, b.0), times(a.1, b.1)];
            (v.iter().copied().fold(f64::INFINITY, f64::min), v.iter().copied().fold(f64::NEG_INFINITY, f64::max))
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            if b.0 < 0.0 || a.0 < 0.0 {
                return None;
            }
            (if b.1.is_infinite() { 0.0 } else { a.0 / b.1 }, if b.0 == 0.0 { f64::INFINITY } else { a.1 / b.0 })
        }
        Expr::Bin(BinOp::Pow, a, b) => {
            let k = exprs::value(b, params).filter(|_| !box_.iter().any(|(n, _)| b.uses_var(n)));
            match k {
                Some(k) => {
                    let a = go(a)?;
                    if a.0 >= 0.0 {
                        if k >= 0.0 { (a.0.powf(k), a.1.powf(k)) } else { (a.1.powf(k), a.0.powf(k)) }
                    } else if k.fract() == 0.0 && k > 0.0 && k % 2.0 == 0.0 {
                        (if a.1 >= 0.0 { 0.0 } else { a.1.powf(k) }, a.0.abs().max(a.1.abs()).powf(k))
                    } else if k.fract() == 0.0 && k > 0.0 {
                        (a.0.powf(k), a.1.powf(k))
                    } else {
                        return None;
                    }
                }
                None => {
                    let base = exprs::value(a, params).filter(|v| *v > 0.0 && !box_.iter().any(|(n, _)| a.uses_var(n)))?;
                    let b = go(b)?;
                    let v = [base.powf(b.0), base.powf(b.1)];
                    (v[0].min(v[1]), v[0].max(v[1]))
                }
            }
        }
        Expr::Call(Func::Exp, a) => go(&a[0]).map(|(p, q)| (p.exp(), q.exp()))?,
        Expr::Call(Func::Sqrt, a) => go(&a[0]).filter(|r| r.0 >= 0.0).map(|(p, q)| (p.sqrt(), q.sqrt()))?,
        Expr::Call(Func::Abs, a) => {
            let (p, q) = go(&a[0])?;
            (if p <= 0.0 && q >= 0.0 { 0.0 } else { p.abs().min(q.abs()) }, p.abs().max(q.abs()))
        }
        _ => return None,
    };
    (!out.0.is_nan() && !out.1.is_nan()).then_some(out)
}

// ---------------------------------------------------------------------------
// 命令の入口
// ---------------------------------------------------------------------------

/// 式の中の集合関数の名前だけの所
pub(super) fn not_a_number(name: &str) -> String {
    format!("{} は集合関数で、数ではありません。{0}({{1, 2}}) のように、集合を入れて使ってください", shown(name))
}

/// 測度の式の中で使ったとき
pub(super) fn not_a_measure(name: &str) -> String {
    format!("{} は足し算の成り立たない集合関数なので、測度としては使えません（積分なら (C)∫ f d{0}・(S)∫ f d{0}）", shown(name))
}

/// $\nu(A)$。集合関数の名前でなければ None
pub(super) fn value(x: &mut Expander, m: &Expr, set: &SetE) -> Option<Result<Mass, String>> {
    let Expr::Var(n) = m else { return None };
    if !is_capacity(x, m) {
        return None;
    }
    Some(of_name(x, n).and_then(|c| c.size(x, set)))
}

/// 高さの動く集合の $\nu$。集合関数でないか、動かない集合なら None
pub(super) fn moving(x: &mut Expander, m: &Expr, set: &SetE) -> Option<Result<Expr, String>> {
    let Expr::Var(n) = m else { return None };
    if !is_capacity(x, m) {
        return None;
    }
    match of_name(x, n) {
        Ok(c) => c.moving(x, set),
        Err(e) => Some(Err(e)),
    }
}

/// 条件の無い集合の数直線の点が、集合に入るか（図で使う）
fn holds(x: &Expander, v: &Expr, s: &SetE) -> bool {
    matches!(crate::claim::line::belongs(v, &sets::opened(s, x.params), x.params), Some((Answer::Yes, _)))
}

/// 名前の行を使うとき（式の中で値にはならない）
pub(super) fn no_value(_: &mut Expander, c: &crate::views::Claim, _: &crate::views::Use) -> Result<Option<Val>, String> {
    Err(not_a_number(c.name()))
}

/// 行の値の欄の外で、測度の名前を画面の字に
fn label_of(m: &Expr) -> String {
    if let Expr::Var(n) = m { shown(n) } else { "測度".into() }
}
