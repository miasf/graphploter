//! 集合の計算（文書 26 の SN18）: 定義域 $\operatorname{dom}f$・値域 $\operatorname{ran}f$、和 $A+B=\{a+b\}$・差・倍・ずらし、
//! 点と集合の距離 $d(p,A)$、$\operatorname{argmin}$・$\operatorname{argmax}$、有限個の点の凸包 $\operatorname{conv}$。
//!
//! - 行と定義の文の中の計算を、`setmath/mark.rs` が名前 1 つ `⟪A+B⟫` に包む（距離は `@setdist(p,⟪A⟫)`）。包んだ名前は、集合の名前の
//!   来る所ならどこでも使え（∈・∩・∂・測度）、中身は使う所で [`calc`] が今の定義とスライダーから計算する
//! - 数直線の区間と有限集合は端どうしの和（開閉も）。平面は、凸多角形を円板の幅だけ太らせた形（`setmath/convex.rs`）の合併どうしなら閉じた形、
//!   どちらかが有限集合ならずらした写しの合併（どんな集合でも正確）、1 つの文字で書いた曲線があれば ∃ を消す道。ほかは計算しない
//!   （2 文字の ∃ の近似は粗く、違う図になる）
//! - 倍とずらしは、どんな集合でも、所属の式の代入（曲線は像の式）で正確
//! - テストは `core/tests/set_math.rs`

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::{topology, Row, Shaped};
use crate::expand::{Def, Expander, Val};
use crate::functions::Func;
use crate::logic::{Lit, Op};
use crate::parser::{BinOp, Expr, Formula, SetE};

mod argmin;
pub(crate) mod quadratic;
pub(crate) mod convex;
mod dist;
pub(super) mod extent;
mod image;
mod mark;
pub(super) mod shape;

use convex::Body;
pub(crate) use convex::Num;
use mark::{Kind, Names, Place, Term};
pub(super) use argmin::{one_period, solved};
pub(super) use shape::{points, segments, Seg};
pub(crate) use dist::paired;

/// 集合の計算を包む括弧（解析器は、中身ごと名前 1 つと読む）。中の字は、行の文を字の並びで見る所（= や ∣ で分けるなど）に
/// 見えないように、使わない字の番号（[`HIDDEN`] だけずらしたもの）で書く
const OPEN: char = '⟪';
const CLOSE: char = '⟫';
/// 距離の相手の集合を包む括弧。名前は ⟪…⟫ と同じになる（数の行 $d(p,A)$ が、集合の記号のある行と読まれないように、文字だけ変える）
const OPEN_VALUE: char = '⟬';
const CLOSE_VALUE: char = '⟭';

/// `chars[at]` が集合の計算の開き括弧なら、その名前と、閉じ括弧の位置（解析器の字句から）
pub(crate) fn token(chars: &[char], at: usize) -> Option<(String, usize)> {
    let mut depth = 0;
    let end = (at..chars.len()).find(|&k| {
        depth += i32::from(matches!(chars[k], OPEN | OPEN_VALUE)) - i32::from(matches!(chars[k], CLOSE | CLOSE_VALUE));
        depth == 0
    })?;
    let inner = chars[at + 1..end].iter().map(|c| (*c as u32).checked_sub(HIDDEN).and_then(char::from_u32).unwrap_or(*c));
    (end > at).then(|| (format!("{OPEN}{}{CLOSE}", inner.collect::<String>()), end))
}

/// 包んだ中の字のずらし（私用の面）
const HIDDEN: u32 = 0xF0000;

/// 文を包む（`value` なら、式の中の距離の相手）
pub(super) fn wrapped(text: &str, value: bool) -> String {
    let inner: String = text.chars().map(|c| char::from_u32(c as u32 + HIDDEN).unwrap_or(c)).collect();
    if value { format!("{OPEN_VALUE}{inner}{CLOSE_VALUE}") } else { format!("{OPEN}{inner}{CLOSE}") }
}

/// 命令の引数にする文を、名前 1 つに包む（`@setcount(⟬…⟭)`。文書 26 の SN21）
pub(crate) fn hidden(text: &str) -> String {
    wrapped(text, true)
}

/// 集合の位置に置く文を、名前 1 つに包む（`⟪…⟫`。中身は [`evaluate`] が読む）
pub(crate) fn carried(text: &str) -> String {
    wrapped(text, false)
}

/// [`hidden`] で包んだ名前の、もとの文
pub(super) fn shown_text(name: &str) -> Option<String> {
    content(name).map(String::from)
}

/// 包んだ名前（集合の計算）か
pub(crate) fn is_made(name: &str) -> bool {
    content(name).is_some()
}

/// 名前 `left` の定義が、包んだ文 `right` そのものか
pub(crate) fn defined_as(left: &str, right: &str) -> bool {
    let Some(Def::Set(SetE::Named(n))) = crate::expand::current_defs().get(&crate::expand::set_def_name(left)).cloned() else { return false };
    matches!(crate::parser::parse_set(right.trim(), &[]), Ok(SetE::Named(m)) if m == n)
}

/// 包んだ中身が名前 1 つなら、その名前
fn shown_name(name: &str) -> Option<String> {
    content(name).and_then(super::set_of_sets::name_of)
}

/// 包んだ名前の中身
fn content(name: &str) -> Option<&str> {
    name.strip_prefix(OPEN)?.strip_suffix(CLOSE)
}

thread_local! {
    /// 計算の入れ子の深さ（自分自身を使う定義で終わらなくなるのを止める）
    static DEPTH: Cell<u32> = const { Cell::new(0) };
    /// 計算できなかった名前と、その理由
    static REASON: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
    /// 今の定義での答え（行を描く間に、同じ名前を何度も引くので）
    static KNOWN: RefCell<Answers> = RefCell::new(Answers::default());
}

/// 答えの覚え: この定義の表のときだけ使える
#[derive(Default)]
struct Answers {
    defs: Option<Rc<crate::expand::Defs>>,
    list: Vec<Answer>,
}

/// 中身の文・表示範囲と、その集合・計算したときに足した注記
struct Answer {
    text: String,
    view: [f64; 6],
    set: SetE,
    notes: Vec<String>,
}

/// 包んだ名前の集合（[`crate::expand::set_def`] から）。計算できなければ None（理由は [`reason`]）
pub(crate) fn named_set(name: &str) -> Option<SetE> {
    match calc(content(name)?) {
        Ok(s) => Some(s),
        Err(e) => {
            REASON.with(|r| *r.borrow_mut() = Some((name.into(), e)));
            None
        }
    }
}

/// 包んだ名前が計算できなかった理由
pub(crate) fn reason(name: &str) -> Option<String> {
    content(name)?;
    let known = REASON.with(|r| r.borrow().as_ref().filter(|r| r.0 == name).map(|r| r.1.clone()));
    known.or_else(|| Some(format!("{} を計算できません", mark::shown(content(name)?))))
}

// ---------------------------------------------------------------------------
// 文を見る
// ---------------------------------------------------------------------------

/// 引き受けた集合の行 `A={hull}(P)`・`B=F_2` の右辺
fn claimed(views: &super::Claims, name: &str) -> Option<SetE> {
    crate::parser::parse_set(&super::measure::text_of(views.get(name)?)?, &[]).ok()
}

/// 今の定義での、名前の見分け
fn with_names<T>(marked: bool, f: impl FnOnce(&Names) -> T) -> T {
    let defs = crate::expand::current_defs();
    let sliders = crate::expand::sliders();
    let set = |n: &str| match defs.get(n) {
        Some(Def::Set(s)) => Some(s.clone()),
        _ => defs.lists.get(n).cloned().or_else(|| claimed(&defs.views, n)),
    };
    let listed = |n: &str| defs.lists.contains_key(n);
    let known = |n: &str| sliders.contains_key(n) || matches!(defs.get(n), Some(Def::Value(_)));
    let function = |n: &str| match defs.get(n) {
        Some(Def::Function { args, .. }) => Some(args.len()),
        // 合成 h=g∘f
        Some(Def::Value(Expr::Op { op, .. })) if op == "compose" => crate::expand::function_arity(n),
        // 矢印で決めた写像 g:ℝ→ℝ, x↦x²−1 の g([0,2])
        _ if defs.views.lines().iter().any(|l| super::mappings::arrow_rule(l, n).is_some()) => Some(1),
        _ => None,
    };
    let whole = |t: &str| {
        let value = crate::parser::parse_with(t, &crate::expand::names()).ok().and_then(|e| crate::expand::expand(&e, &sliders).ok());
        // 値が数か点に決まらなければ、点を受ける関数ではない
        // 値が座標・媒介変数の式（リストの数だけ曲線を描く c(a)=(a cos t,a sin t) の c([2,5])）なら、並びのまま
        let moving = |v: &Expr| {
            let mut names = Vec::new();
            v.collect_vars(&mut names);
            names.iter().any(|n| !sliders.contains_key(n))
        };
        value.is_none_or(|v| if has_list(&v) { !moving(&v) } else { !crate::logic::components(&v).iter().all(|c| number(c).is_some()) })
    };
    f(&Names { set: &set, known: &known, function: &function, listed: &listed, marked, hulls: false, whole: &whole, domain: &|n| super::mappings::domain(n, defs.views.lines().into_iter()), kinds: &Default::default() })
}

/// 集合の計算・距離のある行
pub fn row(row: &Row) -> Result<Shaped, String> {
    // 計算で決めた集合の名前だけの行（`C=A+B` の C）も、集合の行の道で
    let made = |n: &str| matches!(crate::expand::current_defs().get(n), Some(Def::Set(SetE::Named(c))) if content(c).is_some());
    if made(&super::unwritten(row.source)) {
        return super::lines::read_row(row, true);
    }
    if let Some(drawn) = extent::row(row) {
        return drawn;
    }
    if !mark::maybe(row.source) && !image::maybe(row.source) {
        return Ok(Shaped::No);
    }
    let marked = super::lines::marked(row.settings);
    // 像 f(A∩B)・f([0,2])=[0,4] は、角括弧の形に（文書 36 の RG4）
    let imaged = if image::maybe(row.source) { with_names(marked, |n| image::line(row.source, n)) } else { None };
    let source = imaged.as_deref().unwrap_or(row.source);
    let read = if mark::maybe(row.source) || imaged.is_some() { with_names(marked, |n| mark::line(source, n))? } else { None };
    if let Some(t) = imaged.as_deref().filter(|t| read.is_none() && image::alone(t)) {
        if let Some(value) = super::set_of_sets::described(t) {
            crate::expand::add_note(&format!("{} = {value}", image::shown(row.source)));
        }
    }
    let (text, set) = match (read, &imaged) {
        (Some(read), _) => read,
        (None, Some(t)) => (t.clone(), crate::parser::parse_set(t, &[]).is_ok()),
        (None, None) => return Ok(Shaped::No),
    };
    // 誤りは、書いた式の言葉で先に出す
    let chars: Vec<char> = text.chars().collect();
    let mut k = 0;
    while let Some(at) = (k..chars.len()).find(|&j| matches!(chars[j], OPEN | OPEN_VALUE)) {
        let Some((name, end)) = token(&chars, at) else { break };
        // 支持関数 @supportof(向き,⟬A+B⟭) は、和が閉じた形にならなくても、足せばよい（views/convexity.rs）
        let before: String = chars[..at].iter().collect();
        let supported = before.rfind('@').is_some_and(|p| before[p..].starts_with("@supportof(") || before[p..].starts_with("@widthof("));
        let made = calc(content(&name).unwrap_or_default());
        if !(made.is_err() && supported && added(&name).is_some()) {
            made?;
        }
        k = end + 1;
    }
    if !set {
        return Ok(Shaped::Rewrite(text));
    }
    let new = Row { source: &text, params: row.params, space: row.space, view: row.view, flat: row.flat, coarse: row.coarse, draw: row.draw, settings: row.settings };
    // 数直線の集合・点の集合は、集合の行の道（views/lines.rs）で
    Ok(match super::lines::read_row(&new, true)? {
        Shaped::No => Shaped::Rewrite(text),
        s => s,
    })
}

/// 定義の行の中の集合の計算・距離を書き直す（[`crate::expand::Defs::parse`] から）。`C=A+B` は `C=⟪A+B⟫`（集合の定義）になる
pub(crate) fn definitions(lines: Vec<String>, views: &super::Claims, params: &crate::eval::Params) -> Vec<String> {
    if !lines.iter().any(|l| mark::maybe(l) || image::defines(l)) {
        return lines;
    }
    let heads: Vec<(String, usize)> = lines.iter().filter_map(|l| crate::parser::definition_head(l)).map(|(n, a)| (n, a.len())).collect();
    // 定義の行の名前と右辺（集合でない行も）
    let parts = |l: &str| -> Option<(String, String)> {
        let (left, right) = l.split_once('=')?;
        let name = crate::expand::set_def_name(left);
        (!name.is_empty() && name.chars().all(char::is_alphanumeric) && crate::expand::definable(&name) && !params.contains_key(&name)).then(|| (name, right.trim().to_string()))
    };
    let mut lines = lines;
    let mut sets: std::collections::BTreeMap<String, SetE> = Default::default();
    let mut lists: std::collections::BTreeSet<String> = Default::default();
    for round in 0.. {
        let before = sets.len();
        let mut values: Vec<String> = Vec::new();
        // 後の行で決めた集合を使う直積もあるので、増えなくなるまで
        loop {
            let found = sets.len();
            values.clear();
            for l in &lines {
                let Some((name, right)) = parts(l) else { continue };
                let list = crate::expand::brace_list_line(l).is_some();
                if list {
                    lists.insert(name.clone());
                }
                if right.chars().any(|c| crate::parser::LOGIC_CHARS.contains(c)) {
                    if let Some(s) = crate::parser::parse_formula(&right, &[]).ok().as_ref().and_then(crate::logic::as_set) {
                        sets.entry(name).or_insert(s);
                        continue;
                    }
                }
                // 記号の無い直積 Q=[0,1]×[0,2] も集合（値と見ると、A×Q を要素ごとの計算と読む）
                if let Some(s) = crate::expand::product_of_sets(&right, &[], &|n| n != name && sets.contains_key(n)) {
                    sets.entry(name).or_insert(s);
                    continue;
                }
                values.push(name);
            }
            if sets.len() == found {
                break;
            }
        }
        if round > 0 && sets.len() == before {
            break;
        }
        let set = |n: &str| sets.get(n).cloned().or_else(|| claimed(views, n));
        let known = |n: &str| params.contains_key(n) || values.iter().any(|v| v == n);
        let function = |n: &str| heads.iter().find(|h| h.0 == n).map(|h| h.1);
        let listed = |n: &str| lists.contains(n);
        let kinds = mark::Kinds::default();
        let names = Names { set: &set, known: &known, function: &function, listed: &listed, marked: false, hulls: false, whole: &|t| !gathers(&lines, t), domain: &|n| super::mappings::domain(n, lines.iter().map(String::as_str)), kinds: &kinds };
        let new: Vec<String> = lines
            .iter()
            .map(|l| {
                let imaged = if image::defines(l) { image::line(l, &names) } else { None };
                if imaged.is_none() && !mark::maybe(l) {
                    return l.clone();
                }
                let l = imaged.unwrap_or_else(|| l.clone());
                mark::line(&l, &names).ok().flatten().map_or(l, |(t, _)| t)
            })
            .collect();
        if new == lines {
            break;
        }
        lines = new;
    }
    lines
}

// ---------------------------------------------------------------------------
// 計算
// ---------------------------------------------------------------------------

/// 集合の計算の入った文（`((1)/(3))C_(2)∪[0,1]`）を集合に（`recursion.rs` の段の右辺）
pub(super) fn read(text: &str) -> Result<SetE, String> {
    with_names(true, |n| operand(text, n))
}

/// [`read`] に、像 $f(\{1\})$ の書き直しも掛けたもの
pub(super) fn read_with_images(text: &str) -> Result<SetE, String> {
    with_names(true, |n| operand(image::line(text, n).as_deref().unwrap_or(text), n))
}

/// 値が並びの入った式か
fn has_list(e: &Expr) -> bool {
    let found = Cell::new(false);
    e.rewrite(&|e| {
        found.set(found.get() || matches!(e, Expr::List(..)));
        None
    });
    found.get()
}

/// 呼び出し `f(…)` の f が、並びを集めて数にする関数 `f(L)={total}(L)` か（定義を集めている間。行の文だけで決める）
fn gathers(lines: &[String], call: &str) -> bool {
    let Some(name) = call.split('(').next() else { return false };
    lines.iter().filter_map(|l| crate::parser::definition_head(l).filter(|h| h.0 == name.trim()).and_then(|h| Some((h.1, l.split_once('=')?.1)))).any(|(args, body)| {
        let body: String = body.chars().filter(|c| !c.is_whitespace()).collect();
        matches!(args.as_slice(), [x] if ["{total}", "total", "{length}", "mean", "median", "std", "var", "max", "min"].iter().any(|h| body.contains(&format!("{h}({x})"))) || body.contains(&format!("{x}_(")))
    })
}

/// 数とスライダーだけの式の値
pub(crate) fn number(e: &Expr) -> Option<Num> {
    // 数だけの端（たくさんの区間を並べた集合）は、展開しなくても分かる
    let plain = match e {
        Expr::Num(v) => Some(*v),
        Expr::Bin(BinOp::Div, a, b) => match (&**a, &**b) {
            (Expr::Num(a), Expr::Num(b)) => Some(a / b),
            _ => None,
        },
        _ => None,
    };
    if let Some(v) = plain.filter(|v| v.is_finite()) {
        return Some(Num::new(e.clone(), v, crate::linalg::rational_value(e, &Default::default())));
    }
    let sliders = crate::expand::sliders();
    // 展開は 1 + 10⁻²⁰ を 1 に丸めるので、有理数の値は書いた式から
    let exact = crate::belongs::exact_rational(e, &sliders);
    let written = e;
    let e = crate::expand::expand(e, &sliders).ok()?;
    let p = crate::eval::Program::compile_with(&e, &[], &sliders).ok()?;
    crate::expand::note_params(p.used_params());
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    let v = crate::eval::as_real(out[0]);
    let q = crate::linalg::rational_value(&e, &sliders);
    let e = e.substitute(&|n: &str| sliders.get(n).map(|c| Expr::Num(c.re)));
    if let Some(r) = exact.map(crate::groebner::Rat).filter(|r| q.as_ref() != Some(r)) {
        return v.is_finite().then(|| Num::new(written.clone(), v, Some(r)));
    }
    v.is_finite().then(|| Num::new(e, v, q))
}

/// 点か数の文の、成分の値
fn point(text: &str) -> Result<Vec<Num>, String> {
    let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
    let sliders = crate::expand::sliders();
    let e = crate::expand::expand(&e, &sliders)?;
    let parts = match e {
        Expr::Tuple(v) => v,
        e => vec![e],
    };
    parts
        .iter()
        .map(|e| {
            if let Some(e) = crate::eval::param_error_in(e, &[], &sliders) {
                return Err(e);
            }
            number(e).ok_or_else(|| format!("{} の値が決まりません", mark::shown(text)))
        })
        .collect()
}

/// 包んだ中身の集合
fn calc(text: &str) -> Result<SetE, String> {
    if DEPTH.with(Cell::get) > 32 {
        return Err("集合の計算が、自分自身を使っています".into());
    }
    let (defs, view) = (crate::expand::current_defs(), crate::expand::view_box());
    let known = KNOWN.with(|k| {
        let mut k = k.borrow_mut();
        if !k.defs.as_ref().is_some_and(|d| Rc::ptr_eq(d, &defs)) {
            *k = Answers { defs: Some(defs.clone()), list: Vec::new() };
        }
        k.list.iter().find(|a| a.text == text && a.view == view).map(|a| (a.set.clone(), a.notes.clone()))
    });
    if let Some((set, notes)) = known {
        notes.iter().for_each(|n| crate::expand::add_note(n));
        return Ok(set);
    }
    let before = crate::expand::notes();
    DEPTH.with(|d| d.set(d.get() + 1));
    let out = with_names(true, |n| evaluate(text, n));
    DEPTH.with(|d| d.set(d.get() - 1));
    let s = super::terms::open(out?);
    // 区間の並びに読めれば、端のはっきりした区間に（dom √(x − 1) は [1, ∞)）
    let set = match &s {
        SetE::Builder { .. } if dims(&s)? == 1 => shape::segments(&s).map_or(s, shape::line_set),
        _ => s,
    };
    let notes = crate::expand::notes().into_iter().filter(|n| !before.contains(n)).collect();
    KNOWN.with(|k| k.borrow_mut().list.push(Answer { text: text.into(), view, set: set.clone(), notes }));
    Ok(set)
}

fn dims(s: &SetE) -> Result<usize, String> {
    crate::logic::arity(s, &crate::expand::set_def)
}

fn evaluate(text: &str, names: &Names) -> Result<SetE, String> {
    // 行列の集合の、動く成分だけの集合（views/matrix_sets.rs。文書 26 の SN21）
    if let Some(text) = text.strip_prefix(super::matrix_sets::MARK) {
        return super::matrix_sets::plane(text);
    }
    if let Some(text) = text.strip_prefix(super::matrix_sets::PAIR) {
        return super::matrix_sets::side(text);
    }
    let chars: Vec<char> = text.chars().collect();
    let Some(terms) = names.arithmetic(&chars, Place::Set) else { return operand(text, names) };
    let single = matches!(terms.as_slice(), [Term::Set { .. }]);
    let mut total: Option<SetE> = None;
    let mut shift: Vec<(bool, String)> = Vec::new();
    // 点の成分の数は集合に合わせるので、(0,1) は集合の成分の数で点か区間かを決める
    let mut unsure: Vec<Term> = Vec::new();
    for t in terms {
        match &t {
            Term::Point { minus, text } => shift.push((*minus, text.clone())),
            Term::Set { set, .. } if !single && set.starts_with('(') && mark::listed_points(&set.chars().collect::<Vec<_>>()).is_none() && names.kind(&set.chars().collect::<Vec<_>>()) == Kind::Maybe => unsure.push(t),
            Term::Set { minus, by, set } => {
                let s = scaled(operand(set, names)?, *minus, by)?;
                total = Some(match total {
                    Some(a) => sum(&a, &s, text)?,
                    None => s,
                });
            }
        }
    }
    let mut total = match total {
        Some(t) => t,
        // 区間だけの和 (0,1)+(2,3)（集合の位置）
        None => SetE::Finite(vec![Expr::Num(0.0)]),
    };
    let k = dims(&total)?;
    for t in unsure {
        let Term::Set { minus, by, set } = t else { continue };
        if k == 1 {
            total = sum(&total, &scaled(operand(&set, names)?, minus, &by)?, text)?;
            continue;
        }
        let c = factor(minus, &by)?;
        let p: Vec<Num> = point(&set)?.iter().map(|v| v.mul(&c)).collect();
        total = moved_by(&total, &p, k, text)?;
    }
    for (minus, p) in shift {
        let p: Vec<Num> = point(&p)?.into_iter().map(|v| if minus { v.neg() } else { v }).collect();
        total = moved_by(&total, &p, k, text)?;
    }
    Ok(total)
}

fn moved_by(s: &SetE, p: &[Num], k: usize, text: &str) -> Result<SetE, String> {
    if p.len() != k && k > 0 {
        return Err(format!("{} は、成分の数が違うので計算できません（集合の点は {k} 個、足す点は {} 個）", mark::shown(text), p.len()));
    }
    Ok(shape::moved(s, &Num::whole(1), p))
}

fn factor(minus: bool, by: &[(String, bool)]) -> Result<Num, String> {
    let mut c = Num::whole(if minus { -1 } else { 1 });
    for (text, divide) in by {
        let p = point(text)?;
        let [v] = p.as_slice() else { return Err(format!("集合に掛ける {} は、数にしてください", mark::shown(text))) };
        if *divide && v.is_zero() {
            return Err(format!("{} が 0 なので、集合を割れません", mark::shown(text)));
        }
        c = if *divide { c.div(v) } else { c.mul(v) };
    }
    Ok(c)
}

fn scaled(s: SetE, minus: bool, by: &[(String, bool)]) -> Result<SetE, String> {
    if !minus && by.is_empty() {
        return Ok(s);
    }
    let c = factor(minus, by)?;
    let k = dims(&s)?;
    if k == 0 {
        return Ok(s);
    }
    let zero = vec![Num::whole(0); k];
    if c.is_zero() {
        // 0 倍は原点だけ（空集合なら空）
        return match shape::is_empty(&s) {
            Some(true) => Ok(SetE::Empty),
            Some(false) => Ok(SetE::Finite(vec![crate::logic::tuple_of(vec![Expr::Num(0.0); k])])),
            None => Err("0 倍にした集合が空かどうかは、数値では決められません".into()),
        };
    }
    Ok(shape::moved(&s, &c, &zero))
}

/// 演算の相手 1 つ（`A`・`[0,1)`・`(A∪B)`・`{dom} f`）
fn operand(text: &str, names: &Names) -> Result<SetE, String> {
    let chars: Vec<char> = text.chars().collect();
    if let Some((k, rest)) = mark::keyword(&chars, names) {
        let rest: String = rest.iter().collect();
        return match k {
            "dom" => domain(&rest),
            "ran" => range(&rest),
            "supp" => support(&rest),
            "conv" => convex_hull(&rest, names),
            "polar" => super::convexity::polar(&operand(&rest, names)?),
            k => argmin::set(k == "argmax", &rest, names),
        };
    }
    let marked = match mark::listed_points(&chars) {
        Some(list) => list,
        None => names.mark(&chars, Place::Set, &[])?,
    };
    let set = crate::parser::parse_set(&marked, &crate::expand::names()).map_err(|e| e.to_string())?;
    // (0,1) のような括弧だけの集合の計算は、そのまま
    let mut s = set;
    for _ in 0..64 {
        // 点の並びの凸包 hull(P) は、頂点から
        let hull = matches!(&s, SetE::Named(n) if super::data::plane::is_hull(n));
        if let Some(p) = hull.then(|| super::data::plane::corners_of(&s)).flatten() {
            let v = p.iter().map(|p| p.map(Num::of)).collect();
            return Ok(Body::hull(v).map_or(SetE::Empty, |b| shape::plane_set(vec![b])));
        }
        match &s {
            SetE::Named(n) => s = crate::expand::set_def(n).ok_or_else(|| reason(n).unwrap_or_else(|| format!("集合 {n} は定義されていません")))?,
            _ => break,
        }
    }
    dims(&s)?;
    // 1 次式の写像の像 f(C_n) は、形のまま写す（後でずらせるように。文書 26 の SN17）
    if matches!(s, SetE::Image(..)) {
        return Ok(super::recursion::closed(&s).unwrap_or(s));
    }
    // 数直線の閉包・内部・境界は、区間と点に直してから（文書 26 の SN22）
    super::topology::resolved(&s).unwrap_or(Ok(s))
}

/// 包んだ名前 `⟪A+B⟫` が、集合の和（倍率・点の無いもの）なら、足す集合（和が閉じた形にならなくても、支持関数は足せる）
pub(super) fn added(name: &str) -> Option<Vec<SetE>> {
    let chars: Vec<char> = content(name)?.chars().collect();
    with_names(true, |n| {
        let one = |t: &Term| match t {
            Term::Set { minus: false, by, set } if by.is_empty() => operand(set, n).ok(),
            _ => None,
        };
        n.arithmetic(&chars, Place::Set)?.iter().map(one).collect::<Option<Vec<_>>>().filter(|v| v.len() > 1)
    })
}

/// A + B
fn sum(a: &SetE, b: &SetE, text: &str) -> Result<SetE, String> {
    let (k, l) = (dims(a)?, dims(b)?);
    if k == 0 || l == 0 {
        return Ok(SetE::Empty);
    }
    if k != l {
        return Err(format!("{} は、点の成分の数が {k} 個と {l} 個で違うので計算できません", mark::shown(text)));
    }
    if k == 1 {
        if let (Some(a), Some(b)) = (shape::segments(a), shape::segments(b)) {
            return Ok(shape::line_set(a.iter().flat_map(|p| b.iter().map(|q| p.sum(q))).collect()));
        }
    }
    if k == 2 {
        if let (Some(a), Some(b)) = (shape::bodies(a), shape::bodies(b)) {
            return Ok(shape::plane_set(a.iter().flat_map(|p| b.iter().map(|q| p.sum(q))).collect()));
        }
    }
    // 直積どうしは、軸ごとの和
    if let (Some(p), Some(q)) = (shape::factors(a), shape::factors(b)) {
        if p.len() == k && q.len() == k {
            return p.iter().zip(&q).map(|(p, q)| sum(p, q, text)).collect::<Result<_, _>>().map(SetE::Product);
        }
    }
    // 有限集合: ずらした写しの合併
    for (few, other) in [(a, b), (b, a)] {
        if let Some(points) = shape::points(few) {
            let copies: Vec<SetE> = points.iter().map(|p| shape::moved(other, &Num::whole(1), p)).collect();
            return Ok(shape::union(copies));
        }
    }
    if k == 2 {
        for (half, other) in [(a, b), (b, a)] {
            if let (Some(h), Some(v)) = (shape::half_plane(half), shape::bodies(other)) {
                return Ok(shape::union(v.iter().map(|b| shape::half_plane_sum(&h, b)).collect()));
            }
        }
    }
    shape::swept(a, b, k, text)
}

// ---------------------------------------------------------------------------
// 定義域・値域・凸包
// ---------------------------------------------------------------------------

/// 関数の名前か式の、値の式と、変数の数
fn function(text: &str) -> Result<(Expr, usize), String> {
    let sliders = crate::expand::sliders();
    let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
    if let Expr::Var(f) = &e {
        if let Some((k, _)) = crate::expand::function_sides(f) {
            crate::expand::note_used(f);
            let at = crate::logic::components(&crate::logic::standard_point(k)?);
            return Ok((crate::expand::expand(&Expr::Apply { name: f.clone(), primes: 0, args: at }, &sliders)?, k));
        }
    }
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    let k = vars.iter().filter_map(|v| crate::equation::coord_index(v)).map(|k| k + 1).max();
    match k {
        Some(k @ 1..=3) => Ok((crate::expand::expand(&e, &sliders)?, k)),
        _ => Err(format!("{0} は関数として決めてください（{0}(x) = … の行）。式なら x の式で書きます", mark::shown(text.trim()))),
    }
}

/// 値のある条件（場合分けは、合う場合の条件と、その式の値のある条件）
fn defined(e: &Expr) -> Option<Formula> {
    if let Some(f) = crate::logic::domain(e) {
        return Some(f);
    }
    match e {
        Expr::Neg(a) => defined(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => Some(Formula::And(vec![defined(a)?, defined(b)?])),
        Expr::Call(Func::Piece, args) if !args.is_empty() => {
            let known = Cell::new(true);
            let all = branches(e, &|value| defined(value).unwrap_or_else(|| {
                known.set(false);
                Formula::False
            }))?;
            known.get().then_some(all)
        }
        _ => None,
    }
}

/// 場合分けの節 [条件の数, 狭い不等号の印, 条件…, 値] の並びの、「合う場合の条件と、その値についての文 `of`」の合併
fn branches(e: &Expr, of: &dyn Fn(&Expr) -> Formula) -> Option<Formula> {
    let Expr::Call(Func::Piece, args) = e else { return None };
    let (mut out, mut passed) = (Vec::new(), Vec::new());
    let mut rest = args.as_slice();
    while let [Expr::Num(n), Expr::Num(strict), more @ ..] = rest {
        let (conds, more) = more.split_at_checked(*n as usize)?;
        let (value, more) = more.split_first()?;
        let lit = |(k, m): (usize, &Expr)| {
            let op = if *strict as u64 >> k & 1 == 1 { Op::Lt } else { Op::Le };
            crate::logic::lit_formula(Lit { l: Expr::Num(0.0), op, r: m.clone() })
        };
        let here = Formula::And(conds.iter().enumerate().map(lit).collect());
        let mut all: Vec<Formula> = passed.clone();
        all.push(here.clone());
        all.push(of(value));
        out.push(Formula::And(all));
        passed.push(Formula::Not(Box::new(here)));
        rest = more;
    }
    Some(Formula::Or(out))
}

const NO_DOMAIN: &str = "値のある範囲の分からない関数が入っているので、定義域は数値では決められません";

/// 関係（集合で書いた写像）の、左の側・右の側の点
fn side_of(text: &str, left: bool) -> Option<Result<SetE, String>> {
    let Ok(Expr::Var(r)) = crate::parser::parse_with(text, &[]) else { return None };
    let s = crate::expand::set_def(&r)?;
    let make = || {
        let (l, k) = crate::logic::sides(&s, &crate::expand::set_def)?;
        let n = if left { l } else { k };
        let holes = crate::logic::placeholders(l + k - n);
        let at = crate::logic::standard_point(n)?;
        let shown = crate::logic::components(&at);
        let all: Vec<Expr> = if left { shown.into_iter().chain(holes.clone()).collect() } else { holes.iter().cloned().chain(shown).collect() };
        let cond = crate::logic::exists_over(&holes, None, Formula::In(crate::logic::tuple_of(all), s.clone()))?;
        Ok(SetE::Builder { point: at, cond: Box::new(cond) })
    };
    Some(make())
}

/// 定義域
pub(super) fn domain(text: &str) -> Result<SetE, String> {
    if let Some(s) = side_of(text, true) {
        return s;
    }
    let (e, k) = function(text)?;
    let parts = crate::logic::components(&e);
    let conds: Vec<Formula> = parts.iter().map(defined).collect::<Option<_>>().ok_or(NO_DOMAIN)?;
    if conds.iter().all(|c| *c == Formula::True) {
        return Ok(if k == 1 { SetE::Numbers('ℝ') } else { SetE::Product(vec![SetE::Numbers('ℝ'); k]) });
    }
    Ok(SetE::Builder { point: crate::logic::standard_point(k)?, cond: Box::new(Formula::And(conds)) })
}

/// 台 $\operatorname{supp}f=\overline{\{x\mid f(x)\ne0\}}$
fn support(text: &str) -> Result<SetE, String> {
    let (e, k) = function(text)?;
    if matches!(e, Expr::Tuple(_)) {
        return Err("台 supp f は、値が数 1 つの関数だけに使えます".into());
    }
    note_sliders(&e);
    let whole = defined(&e).ok_or(NO_DOMAIN)?;
    // どこでも値のある解析的な関数は、0 でなければ、0 になる点の全部に内側が無い（sin x の台は ℝ の全体）
    if crate::logic::domain(&e) == Some(Formula::True) && analytic(&e) && somewhere(&e, k) {
        return Ok(if k == 1 { SetE::Numbers('ℝ') } else { SetE::Product(vec![SetE::Numbers('ℝ'); k]) });
    }
    let cond = Formula::And(vec![nonzero(&e), whole]);
    let open = SetE::Builder { point: crate::logic::standard_point(k)?, cond: Box::new(cond) };
    if k > 1 {
        return Ok(SetE::Closure(Box::new(open)));
    }
    // 数直線は、周期のある関数・零点の終わらない関数もあるので、閉包まで決まるときだけ
    match topology::resolved(&SetE::Closure(Box::new(open))) {
        Some(s) => s,
        None => Err(format!("{} の台は、数値では決められません", mark::shown(text.trim()))),
    }
}

/// 書いた形だけで解析的と分かる式か（折れ・場合分け・整数でない累乗が無い）
fn analytic(e: &Expr) -> bool {
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
        Expr::Neg(a) => analytic(a),
        Expr::Bin(BinOp::Pow, a, b) => match (&**a, &**b) {
            (a, Expr::Num(k)) => *k >= 0.0 && k.fract() == 0.0 && analytic(a),
            // e^x
            (Expr::Const(_), b) => analytic(b),
            (Expr::Num(c), b) => *c > 0.0 && analytic(b),
            _ => false,
        },
        Expr::Bin(_, a, b) => analytic(a) && analytic(b),
        Expr::Call(Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan, a) => a.iter().all(analytic),
        _ => false,
    }
}

/// 値がはっきり 0 でない点があるか
fn somewhere(e: &Expr, k: usize) -> bool {
    let names = ["x", "y", "z"];
    [0.37, 1.13, -0.71].iter().any(|t| {
        let at = e.substitute(&|v: &str| names[..k].iter().position(|n| *n == v).map(|i| Expr::Num(t + 0.29 * i as f64)));
        number(&at).is_some_and(|v| v.v.abs() > 1e-6)
    })
}

/// 値が 0 でない条件。$\max(0,g)\ne0$ は $g>0$ のように、零点の並ぶ所を不等式で
fn nonzero(e: &Expr) -> Formula {
    let zero = |l: Expr, op: Op, r: Expr| crate::logic::lit_formula(Lit { l, op, r });
    let is_zero = |e: &Expr| matches!(e, Expr::Num(0.0));
    match e {
        Expr::Num(v) => if *v == 0.0 { Formula::False } else { Formula::True },
        Expr::Neg(a) => nonzero(a),
        Expr::Bin(BinOp::Mul, a, b) => Formula::And(vec![nonzero(a), nonzero(b)]),
        Expr::Bin(BinOp::Div, a, _) => nonzero(a),
        Expr::Bin(BinOp::Pow, a, b) if matches!(**b, Expr::Num(k) if k > 0.0) => nonzero(a),
        Expr::Call(Func::Abs | Func::Sqrt, a) if a.len() == 1 => nonzero(&a[0]),
        Expr::Call(Func::Exp, _) => Formula::True,
        Expr::Call(f @ (Func::Max | Func::Min), a) => match a.as_slice() {
            [z, g] | [g, z] if is_zero(z) => if *f == Func::Max { zero(Expr::Num(0.0), Op::Lt, g.clone()) } else { zero(g.clone(), Op::Lt, Expr::Num(0.0)) },
            _ => zero(e.clone(), Op::Ne, Expr::Num(0.0)),
        },
        Expr::Call(Func::Piece, _) => branches(e, &nonzero).unwrap_or_else(|| zero(e.clone(), Op::Ne, Expr::Num(0.0))),
        _ => zero(e.clone(), Op::Ne, Expr::Num(0.0)),
    }
}

/// 値域。1 変数で、定義域の全部での像の端が決まるときだけ
fn range(text: &str) -> Result<SetE, String> {
    if let Some(s) = side_of(text, false) {
        return s;
    }
    let (e, k) = function(text)?;
    let undecided = || format!("{} の値域は、数値では決められません", mark::shown(text.trim()));
    if k != 1 || matches!(e, Expr::Tuple(_)) {
        return Err(format!("{}（数を 1 つ入れて数が 1 つ出る関数だけ）", undecided()));
    }
    let sliders = crate::expand::sliders();
    note_sliders(&e);
    let cond = defined(&e).ok_or_else(undecided)?;
    let mut on = argmin::solved(&cond, "x")?.filter(|s| s.complete).ok_or_else(undecided)?;
    on = argmin::one_period(on, &e, "x");
    let image = on.map(&e, "x", &sliders);
    if !image.complete {
        return Err(undecided());
    }
    Ok(shape::line_set(image.spans.iter().map(Seg::of_span).collect()))
}

/// 式に出るスライダーを「使った」に数える
fn note_sliders(e: &Expr) {
    let sliders = crate::expand::sliders();
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    vars.retain(|v| sliders.contains_key(v));
    crate::expand::note_params(&vars);
}

/// 有限個の点（同じ半径の円板も）の凸包
fn convex_hull(text: &str, names: &Names) -> Result<SetE, String> {
    const ONLY: &str = "conv は、数直線か平面の、有限個の点・線分・多角形・同じ半径の円板の凸包だけを計算できます";
    let chars: Vec<char> = text.chars().collect();
    // 数の波括弧の並び {1,3} は丸括弧 (1,3) で届くので、開区間とは読まない
    let numbers = names.kind(&chars) == Kind::Maybe && text.trim_start().starts_with('(') && !text.contains(['[', ']']) && mark::listed_points(&chars).is_none();
    let set = if !numbers && names.kind(&chars) != Kind::No || names.arithmetic(&chars, Place::Set).is_some() {
        operand(text, names)?
    } else {
        // 点の並び P=[(0,0),(1,2)]・波括弧の並び（保存した行では丸括弧で届く）
        let sliders = crate::expand::sliders();
        let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
        match crate::expand::expand(&e, &sliders)? {
            Expr::Tuple(v) | Expr::List(v, ..) => SetE::Finite(v),
            _ => return Err(ONLY.into()),
        }
    };
    match dims(&set)? {
        0 => Ok(SetE::Empty),
        1 => {
            let segs = shape::segments(&set).ok_or(ONLY)?;
            Ok(Seg::hull(&segs).map_or(SetE::Empty, |s| shape::line_set(vec![s])))
        }
        2 => {
            let bodies = shape::bodies(&set).ok_or(ONLY)?;
            let Some(first) = bodies.first() else { return Ok(SetE::Empty) };
            let same = bodies.iter().all(|b| b.r.cmp(&first.r) == std::cmp::Ordering::Equal && b.uniform() == Some(true));
            if !same {
                return Err(ONLY.into());
            }
            let hull = Body::hull(bodies.iter().flat_map(|b| b.v.clone()).collect()).ok_or(ONLY)?;
            Ok(shape::plane_set(vec![Body { r: first.r.clone(), ..hull }]))
        }
        _ => Err(ONLY.into()),
    }
}

/// 点の p ノルム $\lVert(x,y)\rVert_p$（座標などの文字の入った組。数だけの組・関数のノルムは今までの道で、ここは None）
pub(super) fn point_norm(x: &mut Expander, args: &[Expr]) -> Result<Option<Val>, String> {
    let [p, power] = args else { return Ok(None) };
    let Ok(Val::S(Expr::Tuple(parts))) = crate::expand::isolated(|| Expander::new(x.defs, x.params).val(p)) else { return Ok(None) };
    let mut vars = Vec::new();
    parts.iter().for_each(|e| e.collect_vars(&mut vars));
    if vars.iter().all(|v| x.params.contains_key(v)) {
        return Ok(None);
    }
    let Val::S(Expr::Tuple(parts)) = x.val(p)? else { return Ok(None) };
    let k = x.scalar(power)?;
    let size = |e: &Expr| Expr::Call(Func::Abs, vec![e.clone()]);
    let sum = |v: Vec<Expr>| v.into_iter().reduce(crate::diff::add).unwrap_or(Expr::Num(0.0));
    let pow = |a: Expr, b: Expr| Expr::Bin(BinOp::Pow, Box::new(a), Box::new(b));
    if k.infinity_sign() == Some(1) {
        let largest = parts.iter().map(size).reduce(|a, b| Expr::Call(Func::Max, vec![a, b]));
        return Ok(Some(Val::S(largest.unwrap_or(Expr::Num(0.0)))));
    }
    if let Some(e) = crate::eval::param_error_in(&k, &[], x.params) {
        return Err(e);
    }
    let v = number(&k).map_or(f64::NAN, |v| v.v);
    if !(v > 0.0) {
        return Err("ノルムの p は、正の数か ∞ にしてください".into());
    }
    if v < 1.0 {
        crate::expand::add_note("p < 1 なので、三角不等式が成り立たず、ノルムではありません");
    }
    Ok(Some(Val::S(if v == 1.0 {
        sum(parts.iter().map(size).collect())
    } else if v == 2.0 {
        Expr::Call(Func::Sqrt, vec![sum(parts.iter().map(|e| pow(e.clone(), Expr::Num(2.0))).collect())])
    } else {
        pow(sum(parts.iter().map(|e| pow(size(e), k.clone())).collect()), Expr::Bin(BinOp::Div, Box::new(Expr::Num(1.0)), Box::new(k.clone())))
    })))
}

pub(crate) use dist::clamped as clamped_minimum;

/// 直径 `@setdiam(⟬A⟭)`
pub(super) fn diameter(_: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    extent::value(args)
}

/// 式の中の距離 `@setdist(p,⟪A⟫)`
pub(super) fn distance(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    dist::value(x, args)
}
