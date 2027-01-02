//! 条件・定義・主張を数行のまま打った一覧で、**図・スライダーになる行**が、上の行の条件に合うかを答える（kc47。`docs/unseen-sets.md`）。
//!
//! 真偽を答える行（$a^2+b^2=19$）には、画面が条件の行を一緒に渡している。図・スライダーになる行には渡していない
//! （並べて描いた曲線や、値を動かす文字かもしれない）ので、教科書の「…のとき $a=2$」「解は $y=3e^{x^2}$」に何も言えなかった。
//!
//! 画面（`web/src/lib/views/groupRows.ts`）は、そういう行にだけ、上の条件の行を `@given(…)` で包んで渡す。ここで一覧から外して覚えるので、
//! ほかの段には今までと同じ一覧しか見えず、図も変わらない。答えは、種類の文の後ろの注に足す（誤りになる行だけは、種類の文にする）。
//!
//! | 段 | 行 | 答え方 |
//! |---|---|---|
//! | [`values`] | $p(1)=0,\ p(2)=0$ の下の $a=2$ | 条件の連立方程式を、その文字だけの式に消去して解く。ほかの形は、同じ意味の等式を今までの段に聞く |
//! | [`triangle`] | $\triangle ABC,\ b=3,\ c=8,\ A=60^\circ$ の下の $a=7$・$\cos A=\frac23$ | 決まった辺と角から、残りを余弦・正弦定理の式に |
//! | [`solutions`] | $y'=2xy,\ y(0)=3$ の下の $y=3e^{x^2}$ | 式を入れて、方程式と初期条件を 1 つずつ今までの段に聞く |
//! | [`points`] | $x=\sqrt5+\sqrt3,\ y=\sqrt5-\sqrt3$ の下の $x^2+y^2=16$ | 値を入れる。方程式の条件なら、今までの段に聞く |
//! | [`chain`] | $z=f(x,y),\ x=u+v,\ y=u-v$ の下の $\frac{\partial z}{\partial u}=\frac{\partial f}{\partial x}+\frac{\partial f}{\partial y}$ | $f$ を、階数までの一般の多項式に置く |

mod chain;
mod points;
mod solutions;
mod triangle;
mod values;

use crate::equation::{Plot, Space};
use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::Tok;
use std::cell::{Cell, RefCell};

const MARK: &str = "@given(";

/// 読んでいる行
#[derive(Clone)]
struct Given {
    /// 一覧（`@given` の行を除く）
    src: String,
    /// 書いたままの行と、書き直した後の行
    row: String,
    read: String,
    /// `@given(…)` の中身（上の行）
    above: Vec<String>,
}

thread_local! {
    static GIVEN: RefCell<Option<Given>> = const { RefCell::new(None) };
    static INSIDE: Cell<bool> = const { Cell::new(false) };
}

/// 一覧から `@given(…)` の行を外す。1 つも無ければ None
pub(crate) fn taken(src: &str) -> Option<(String, Vec<String>)> {
    if !src.contains(MARK) {
        return None;
    }
    let (mut rest, mut above) = (Vec::new(), Vec::new());
    for l in src.lines() {
        match l.trim().strip_prefix(MARK).and_then(|r| r.strip_suffix(')')) {
            Some(r) => above.push(r.trim().to_string()),
            None => rest.push(l),
        }
    }
    Some((rest.join("\n"), above))
}

/// 一覧を入れた後に、上の行を覚える（[`crate::generic::install`]）
pub(crate) fn remember(src: &str, row: Option<String>, read: Option<&String>, above: Vec<String>) {
    if INSIDE.with(Cell::get) {
        return;
    }
    let given = if above.is_empty() { None } else { row.zip(read).map(|(row, read)| Given { src: src.into(), row, read: read.clone(), above }) };
    GIVEN.with(|g| *g.borrow_mut() = given);
}

/// 上の行から分かったこと
pub(crate) struct Told {
    truth: Option<bool>,
    text: String,
    /// 今までの段が真偽を言っていても、こちらを使う（今までの読みが、条件の行を見ていない形）
    firm: bool,
}

impl Told {
    fn new(truth: bool, text: String) -> Told {
        Told { truth: Some(truth), text, firm: false }
    }
}

/// 調べる行と、その一覧
struct Group<'a> {
    /// 定義の行（調べる行は入れない）
    lines: Vec<String>,
    row: &'a str,
    /// 上の条件の行
    above: &'a [String],
    params: &'a Params,
    space: &'a Space,
}

type Step = fn(&Group) -> Option<Told>;
const STEPS: &[Step] = &[solutions::read, triangle::read, values::read, points::read, chain::read];

/// 行を読む**前**に調べておく（後で聞くと、図の記録が聞いた文のものに替わる。[`crate::second_reading::kept`] と同じ）
pub(crate) fn kept(source: &str, params: &Params, space: &Space) -> Option<Told> {
    if INSIDE.with(Cell::get) {
        return None;
    }
    let given = GIVEN.with(|g| g.borrow().clone().filter(|g| g.read == source))?;
    INSIDE.with(|i| i.set(true));
    let (told, ..) = crate::expand::recorded(|| {
        let lines = given.src.lines().map(str::trim).filter(|l| !l.is_empty() && *l != given.row.trim()).map(String::from).collect();
        let group = Group { lines, row: given.row.trim(), above: &given.above, params, space };
        let told = crate::expand::isolated(|| STEPS.iter().find_map(|s| s(&group)));
        // 段ごとの「今の行」の記録を、この行のものに戻す
        let mut own = [given.row.clone()];
        crate::expand::isolated(|| drop(crate::generic::install(&given.src, &mut own, params)));
        told
    });
    INSIDE.with(|i| i.set(false));
    told
}

/// 読んだ答えに、上の行から分かったことを足す。もう真偽を言った行には足さない
pub(crate) fn settled(read: Result<Plot, String>, told: Option<Told>) -> Result<Plot, String> {
    let Some(told) = told else { return read };
    if let (Ok(_), Some(truth), true) = (&read, told.truth, told.firm) {
        return verdict(truth, &told.text);
    }
    match (&read, told.truth) {
        (Ok(plot), _) => {
            let kind = crate::expand::kind_label().or_else(crate::expand::def_line_label).unwrap_or_else(|| plot.kind_label());
            let said = |t: &str| t.contains("（真") || t.contains("（偽");
            if !said(&kind) && !crate::expand::noted(&|n| said(n)) {
                crate::expand::add_note(&told.text);
            }
            read
        }
        (Err(_), Some(truth)) => verdict(truth, &told.text),
        _ => read,
    }
}

/// 図の無い、真偽だけの答え
fn verdict(truth: bool, text: &str) -> Result<Plot, String> {
    crate::expand::clear_notes();
    crate::expand::set_kind(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }.into());
    crate::expand::add_note(text.trim_end_matches("（真）").trim_end_matches("（偽）"));
    Ok(Plot::Multi(Vec::new()))
}

// ---------------------------------------------------------------------------
// 共通の道具
// ---------------------------------------------------------------------------

/// 今までの段に 1 行を聞いた答え: 真偽と、種類の文（注も）
struct Said {
    truth: Option<bool>,
    text: String,
}

fn ask(lines: &[String], row: &str, params: &Params, space: &Space) -> Option<Said> {
    crate::expand::isolated(|| {
        let mut own = [row.to_string()];
        let _defs = crate::generic::install(&lines.join("\n"), &mut own, params).ok()?;
        let plot = crate::equation::compile_with(&own[0], params, space).ok()?;
        let mut text = crate::expand::kind_label().or_else(crate::expand::def_line_label).unwrap_or_else(|| plot.kind_label());
        for n in crate::expand::notes() {
            text += &format!("（{n}）");
        }
        let first = |words: &[&str]| words.iter().filter_map(|w| text.find(w)).min().unwrap_or(usize::MAX);
        let (yes, no) = (first(&["（真）", "この方程式の解です"]), first(&["（偽）", "この方程式の解ではありません"]));
        let truth = (yes != no).then_some(yes < no);
        Some(Said { truth, text })
    })
}

/// 数だけの式の等式・不等式の真偽
fn constant(row: &str, space: &Space) -> Option<bool> {
    ask(&[], row, &Params::new(), space)?.truth
}

fn squeezed(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

fn names(text: &str) -> Vec<String> {
    Scan::new(text).map(|s| s.names()).unwrap_or_default()
}

/// 文の中の名前を、`to` の返す文に
fn renamed(text: &str, to: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(n)) = s.tok(k) else { continue };
        if let Some(new) = to(n) {
            out += &s.chars(from, s.start(k));
            out += &format!(" {new} ");
            from = s.end(k);
        }
    }
    Some(out + &s.chars(from, s.len()))
}

/// 名前 1 つだけの文か
fn single(t: &str) -> Option<String> {
    let s = Scan::new(t.trim())?;
    match (s.len_tokens(), s.tok(0)?) {
        (1, Tok::Var(n)) => Some(n.clone()),
        _ => None,
    }
}

/// 等式 1 つの行の両辺
fn equation(row: &str) -> Option<(&str, &str)> {
    row.split_once('=').filter(|(l, r)| !l.trim().is_empty() && !r.trim().is_empty() && !l.contains(['<', '>', '≤', '≥', '≠']) && !r.contains(['=', '<', '>', '≤', '≥', '≠']))
}

/// 数だけの式の値
fn number(t: &str) -> Option<f64> {
    names(t).iter().all(|n| n == "e").then(|| crate::equation::eval_constant_with(t.trim(), &Params::new()).ok().map(|v| v.0)).flatten().filter(|v| v.is_finite())
}

/// 値を決めた行 $a=7$ の、名前と式
fn valued(row: &str) -> Option<(String, String)> {
    let (l, r) = equation(row)?;
    let n = single(l)?;
    number(r)?;
    Some((n, r.trim().to_string()))
}

/// 値を決めた行の文字を、値の式に替えた文
fn filled(text: &str, values: &[(String, String)]) -> Option<String> {
    // 字句に分けられない行（⟂・△ のある行）は、値のある名前が無ければそのまま
    if Scan::new(text).is_none() {
        let t = squeezed(text);
        let used = values.iter().any(|(n, _)| t.match_indices(n.as_str()).any(|(k, _)| !t[..k].ends_with(|c: char| c.is_alphanumeric() || c == '_') && !t[k + n.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_')));
        return (!used).then(|| text.to_string());
    }
    renamed(text, &|n| values.iter().find(|(m, _)| m == n).map(|(_, t)| format!("({t})")))
}

/// 一覧の、使ったスライダー（値が変わったら、この行を計算し直す）
fn note_values(group: &Group, values: &[(String, String)]) {
    let used: Vec<String> = values.iter().map(|(n, _)| n.clone()).filter(|n| group.params.contains_key(n)).collect();
    crate::expand::note_params(&used);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marked_rows_are_taken_out() {
        assert!(taken("a=1\nb=2").is_none());
        let (rest, above) = taken("p(x)=x^(2)+a\n@given(p(1)=0)\n@given({vec_a}⟂{vec_b})").unwrap();
        assert_eq!(rest, "p(x)=x^(2)+a");
        assert_eq!(above, ["p(1)=0", "{vec_a}⟂{vec_b}"]);
    }

    #[test]
    fn rows_with_a_value() {
        assert_eq!(valued("a=7"), Some(("a".into(), "7".into())));
        assert_eq!(valued("{theta}= pi/3").map(|v| v.0), Some("theta".into()));
        assert!(valued("a=b+1").is_none() && valued("a+1=2").is_none() && valued("a=b=1").is_none());
    }
}
