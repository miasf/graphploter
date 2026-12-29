//! 教科書の細かい記法の残り。式の一覧の行どうしで決まるものを、今までの道が計算できる文か、答えの印に直す。
//! 入口は [`open`]（[`crate::generic::open`] の頭の、複素解析の段のすぐ後）。
//!
//! | 段 | 書き方 |
//! |---|---|
//! | [`called_names`] | 定義の行が無い $C(5,2)$・$P(5,2)$・$B(2,3)$・$(12,18)=6$・内積の $(a,b)$・成分の式を続けて書いた行列 |
//! | [`covectors`] | 微分形式に $\partial_x$ を入れた値 $dx(\partial_x)=1$・$\omega(X)$ と、$(dx)^{-1}$ |
//! | [`double_index`] | 2 つの番号の漸化式 $c_{i+1,j+1}=c_{i,j}+c_{i,j+1}$・$S(n,k)=kS(n-1,k)+S(n-1,k-1)$ と、初めの値の行 |
//! | [`differential`] | 作用素の行 $D=\frac d{dx}$ と、$(D^2-3D+2)y=0$・$(xD)^2f$・$[D,x]=1$ |
//! | [`fields`] | 2 つ以上の変数の作用素 $X=x\,\partial_x+y\,\partial_y$ の積と交換子 $[X,Y]$ |
//! | [`propositions`] | 命題の文字の $p\supset q$（集合の $A\supset B$ と分ける）・恒真か |
//! | [`data_lists`] | データの並び $x=[1,2,3,4]$ と平均 $\bar x$ |
//! | [`number_lists`] | 数の並びの離散フーリエ変換・逆変換・巡回と巡回でないたたみ込み |
//! | [`contours`] | 決めた曲線 $C$・$\partial D$ の上の $\oint\frac{dz}{z-a}$ を、$a$ の場所ごとに |
//! | [`minimax`] | $\min_{x\in A}\max_{y\in B}f(x,y)$ の厳密な値・取る点・順を替えた値 |
//! | [`shifts`] | ずらす作用素 $E$・$\Delta$・$\nabla$ の式 $(E-1)^2a_n$・$E=1+\Delta$ |
//! | [`open_sums`] | 下の端を書かない和分 $\sum_{k<n}$ の、始まりの番号で真偽が変わる等式 |
//! | [`listed_terms`] | $a_1+a_2+\cdots+a_n$・$x_1<x_2<\cdots<x_n$ の $n$ と、つながりの比べ |
//! | [`each_item`] | 並びの項の、番号を動く文 $\forall i\in\{1,2\}\ (a_i<a_{i+1})$ |
//!
//! - 答えは、書いた定義の式から計算する。近似しか出せないものは近似と書き、決められないものは何が足りないかを言う
//! - 使った行の名前は [`Told`] に入れる（[`crate::textbook::open`] が注と、計算し直す決まりに足す）
//! - 書き方の無い一覧では、字の並びを見ただけで帰る

use std::cell::RefCell;

use crate::complex_rows::{self, Page, Told};
use crate::eval::Params;
use crate::exact::term::Term;
use crate::generic::Scan;
use crate::parser::{Constant, Tok};
use crate::scene::Scene;

mod called_names;
mod contours;
mod covectors;
mod data_lists;
mod differential;
mod double_index;
mod each_item;
mod fields;
mod listed_terms;
mod minimax;
mod number_lists;
mod open_sums;
mod propositions;
mod shifts;

/// 直した一覧
#[derive(Default)]
pub(super) struct Edit {
    /// 一覧の行の替え（元の文・新しい行の並び）
    pub lines: Vec<(String, Vec<String>)>,
    /// これから読む行の替え（番号・新しい文・注）
    pub rows: Vec<(usize, String, Told)>,
    /// 足す行
    pub more: Vec<String>,
}

impl Edit {
    fn is_empty(&self) -> bool {
        self.lines.is_empty() && self.rows.is_empty()
    }
}

type Step = fn(&Page, &[String]) -> Result<Edit, String>;
const STEPS: &[Step] = &[called_names::read, covectors::read, double_index::read, differential::spelled, fields::read, differential::read, data_lists::read, number_lists::read, listed_terms::named, listed_terms::read, each_item::read, shifts::read, open_sums::read, minimax::read, contours::read, propositions::read];

/// 直した一覧を読み直す回数の限り（直し方が毎回変わっても、ここで止まる）
const AGAIN: usize = 24;

thread_local! {
    static DEPTH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// 直した一覧の読み直し `f`。その中の [`open`] は、重なった回数を数える
pub(crate) fn again<T>(f: impl FnOnce() -> T) -> T {
    struct Out;
    impl Drop for Out {
        fn drop(&mut self) {
            DEPTH.with(|d| d.set(d.get() - 1));
        }
    }
    DEPTH.with(|d| d.set(d.get() + 1));
    let _out = Out;
    f()
}

/// 行 `src`（改行区切り）とこれから読む行 `rows` を直す。返すのは直した `src`（どこも変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    if complex_rows::busy() || DEPTH.with(std::cell::Cell::get) > AGAIN {
        return Ok(None);
    }
    let mut now: Option<String> = None;
    for step in STEPS {
        let from = now.as_deref().unwrap_or(src);
        let listed: Vec<String> = from.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
        let mut lines = listed.clone();
        for r in rows.iter() {
            if !r.trim().is_empty() && !lines.iter().any(|l| l == r.trim()) {
                lines.push(r.trim().into());
            }
        }
        let page = Page { lines, params };
        let edit = step(&page, rows)?;
        if edit.is_empty() {
            continue;
        }
        let mut out: Vec<String> = Vec::new();
        for l in listed {
            match edit.lines.iter().find(|e| e.0 == l) {
                Some((_, new)) => out.extend(new.iter().cloned()),
                None => out.push(l),
            }
        }
        out.extend(edit.more.iter().filter(|m| !listed_has(from, m)).cloned());
        for (k, t, mut told) in edit.rows {
            if let Some(before) = complex_rows::told(&rows[k]) {
                told.notes.splice(0..0, before.notes);
                told.uses(before.names);
            }
            // 使った名前の行 a=(1,s,0) の中のスライダーも（動かしたとき、答えを計算し直すため）
            told.uses(sliders_of(&told.names, &page));
            // 直した行の定義の行（表の行など）は、一覧にも要る
            if let Some((_, new)) = edit.lines.iter().find(|e| e.0 == rows[k].trim()) {
                out.extend(new.iter().filter(|n| !out.contains(n)).cloned().collect::<Vec<_>>());
            }
            rows[k] = t;
            complex_rows::tell(&rows[k], told);
        }
        now = Some(out.join("\n"));
    }
    Ok(now)
}

/// 名前 `names` を決める行をたどって、使っているスライダー
fn sliders_of(names: &[String], page: &Page) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let mut open = names.to_vec();
    while let Some(n) = open.pop() {
        if seen.contains(&n) {
            continue;
        }
        if page.params.contains_key(&n) {
            out.push(n.clone());
        }
        for l in &page.lines {
            let Some((left, right)) = l.split_once('=') else { continue };
            if Scan::new(left).is_some_and(|s| matches!(s.tok(0), Some(Tok::Var(v)) if *v == n)) {
                open.extend(Scan::new(right).map(|s| s.names()).unwrap_or_default());
            }
        }
        seen.push(n);
    }
    out
}

fn listed_has(src: &str, line: &str) -> bool {
    src.lines().any(|l| l.trim() == line)
}

/// 行の頭の ∀・∃ 1 つ
#[derive(Debug, Clone)]
struct Quantifier {
    exists: bool,
    letter: String,
    /// 範囲の文（書いていなければ None）
    range: Option<String>,
}

impl Quantifier {
    /// 整数の範囲なら、始まりの番号（ℤ なら None）。整数の範囲でなければ外側が None
    fn from(&self) -> Option<Option<i64>> {
        let Some(r) = &self.range else { return Some(None) };
        let t: String = crate::views::set_of_sets::bare(r.trim()).chars().filter(|c| !c.is_whitespace()).collect();
        match t.as_str() {
            "ℤ" => Some(None),
            "ℕ" => Some(Some(1)),
            _ => t.strip_prefix("ℤ∩[")?.strip_suffix(",∞)")?.parse().ok().map(Some),
        }
    }
}

/// 行の頭の ∀・∃ の並びと、その後ろの文。後ろに書いた `… (∀i,j≥0)`・`…, ∀i≥0` も同じ
fn quantified(line: &str) -> (Vec<Quantifier>, String) {
    let line = line.trim();
    if let Some(at) = line.find("@forall(").filter(|at| *at > 0 && !line.starts_with('@')) {
        let before = line[..at].trim_end();
        let wrapped = before.ends_with('(');
        if wrapped || before.ends_with(',') {
            let (q, rest) = quantified(&line[at..]);
            if rest.trim() == if wrapped { ")" } else { "" } {
                return (q, before[..before.len() - 1].trim_end().to_string());
            }
        }
        return (Vec::new(), line.into());
    }
    let (mut out, mut rest) = (Vec::new(), line);
    loop {
        let exists = rest.starts_with("@exists(");
        if !exists && !rest.starts_with("@forall(") {
            break;
        }
        // 半開区間 [0,∞) もあるので、括弧の種類は見ない
        let mut depth = 0;
        let Some(end) = rest.char_indices().find_map(|(k, c)| {
            depth += i32::from(matches!(c, '(' | '[' | '⦃')) - i32::from(matches!(c, ')' | ']' | '⦄'));
            (depth == 0 && c == ')').then_some(k)
        }) else { break };
        let inner = &rest["@forall(".len()..end];
        let (letter, range) = match inner.split_once('∈') {
            Some((v, r)) => (v.trim(), Some(r.trim().to_string())),
            None => (inner.trim(), None),
        };
        if letter.is_empty() || letter.contains([',', '(', ' ']) {
            break;
        }
        out.push(Quantifier { exists, letter: letter.into(), range });
        rest = rest[end + 1..].trim_start();
    }
    if out.is_empty() {
        return (out, line.into());
    }
    let body = rest.strip_prefix(':').unwrap_or(rest).trim();
    (out, crate::views::set_of_sets::bare(body).to_string())
}

/// 番号の文字 `v` を使う字句（`i` は、字句では虚数単位になっている）
fn spots(s: &Scan, v: &str) -> Vec<usize> {
    if v == "i" {
        return (0..s.len_tokens()).filter(|k| matches!(s.tok(*k), Some(Tok::Const(Constant::I)))).collect();
    }
    s.uses(v).collect()
}

/// 括弧の外の ⇒ が 1 つだけなら、その左と右
fn implication(text: &str) -> Option<(String, String)> {
    let v = crate::views::set_of_sets::split(text, |c| c == '⇒');
    let [a, b] = v[..] else { return None };
    Some((crate::views::set_of_sets::bare(a.trim()).trim().into(), crate::views::set_of_sets::bare(b.trim()).trim().into()))
}

/// 括弧の外のカンマで分けた、行の部分
fn pieces(line: &str) -> Vec<String> {
    crate::views::set_of_sets::split(line, |c| c == ',').into_iter().map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect()
}

thread_local! {
    /// 答えの印の行と、その行が決める名前・行の図
    static MARKED: RefCell<Vec<(String, Option<String>, Option<Scene>)>> = const { RefCell::new(Vec::new()) };
}

/// 答えの印の行。`name` があれば、その名前の定義の行にする
fn answered(kind: impl Into<String>, latex: impl Into<String>, name: Option<&str>) -> String {
    pictured(kind, latex, name, None)
}

/// [`answered`] に、図を付ける
fn pictured(kind: impl Into<String>, latex: impl Into<String>, name: Option<&str>, scene: Option<Scene>) -> String {
    let mark = complex_rows::said(kind, latex);
    MARKED.with(|m| {
        let mut m = m.borrow_mut();
        m.retain(|x| x.0 != mark);
        if name.is_some() || scene.is_some() {
            if m.len() >= 256 {
                m.remove(0);
            }
            m.push((mark.clone(), name.map(String::from), scene));
        }
    });
    mark
}

/// 答えの印の行が決める名前と、図（[`crate::derivatives::row`] が使う）
pub(crate) fn marked(source: &str) -> Option<(Option<String>, Option<Scene>)> {
    MARKED.with(|m| m.borrow().iter().find(|x| x.0 == source.trim()).map(|x| (x.1.clone(), x.2.clone())))
}

/// 地の文に書く式。文字のある指数は括弧に入れる（$e^{3x}$ は e^(3x)）
fn words(t: &Term) -> String {
    let tex = complex_rows::latex(t);
    let mut out = String::new();
    let mut rest = tex.as_str();
    while let Some(k) = rest.find("^{") {
        let end = rest[k + 1..].char_indices().scan(0i32, |d, (i, c)| {
            *d += i32::from(c == '{') - i32::from(c == '}');
            Some((i, *d))
        }).find(|x| x.1 == 0).map(|x| k + 1 + x.0);
        let Some(end) = end else { break };
        let inner = &rest[k + 2..end];
        let long = inner.chars().count() > 1 && inner.chars().any(|c| c.is_ascii_alphabetic());
        out.push_str(&rest[..k]);
        out.push_str(&if long { format!("^{{({inner})}}") } else { format!("^{{{inner}}}") });
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    crate::derivatives::show::words(&out).map_or_else(|| complex_rows::words(t), |w| w.replace("^((", "^(").replace("))", ")"))
}

/// 画面の名前（ギリシャ文字など）
fn shown(name: &str) -> String {
    match name.strip_prefix("hat_") {
        Some(base) => format!("{base}\u{302}"),
        None => crate::expand::screen_name(name),
    }
}
