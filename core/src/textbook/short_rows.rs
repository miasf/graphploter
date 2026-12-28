//! 教科書の細かい記法の残り。式の一覧の行どうしで決まるものを、今までの道が計算できる文か、答えの印に直す。
//! 入口は [`open`]（[`crate::generic::open`] の頭の、複素解析の段のすぐ後）。
//!
//! | 段 | 書き方 |
//! |---|---|
//! | [`double_index`] | 2 つの番号の漸化式 $c_{i+1,j+1}=c_{i,j}+c_{i,j+1}$・$S(n,k)=kS(n-1,k)+S(n-1,k-1)$ と、初めの値の行 |
//! | [`differential`] | 作用素の行 $D=\frac d{dx}$ と、$(D^2-3D+2)y=0$・$(xD)^2f$・$[D,x]=1$ |
//! | [`propositions`] | 命題の文字の $p\supset q$（集合の $A\supset B$ と分ける）・恒真か |
//! | [`number_lists`] | 数の並びの離散フーリエ変換・逆変換・巡回と巡回でないたたみ込み |
//! | [`contours`] | 決めた曲線 $C$・$\partial D$ の上の $\oint\frac{dz}{z-a}$ を、$a$ の場所ごとに |
//! | [`minimax`] | $\min_{x\in A}\max_{y\in B}f(x,y)$ の厳密な値・取る点・順を替えた値 |
//! | [`shifts`] | ずらす作用素 $E$・$\Delta$・$\nabla$ の式 $(E-1)^2a_n$・$E=1+\Delta$ |
//! | [`open_sums`] | 下の端を書かない和分 $\sum_{k<n}$ の、始まりの番号で真偽が変わる等式 |
//! | [`listed_terms`] | $a_1+a_2+\cdots+a_n$・$x_1<x_2<\cdots<x_n$ の $n$ と、つながりの比べ |
//!
//! - 答えは、書いた定義の式から計算する。近似しか出せないものは近似と書き、決められないものは何が足りないかを言う
//! - 使った行の名前は [`Told`] に入れる（[`crate::textbook::open`] が注と、計算し直す決まりに足す）
//! - 書き方の無い一覧では、字の並びを見ただけで帰る

use std::cell::RefCell;

use crate::complex_rows::{self, Page, Told};
use crate::eval::Params;
use crate::exact::term::Term;
use crate::scene::Scene;

mod contours;
mod differential;
mod double_index;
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
const STEPS: &[Step] = &[double_index::read, differential::read, number_lists::read, listed_terms::named, listed_terms::read, shifts::read, open_sums::read, minimax::read, contours::read, propositions::read];

/// 行 `src`（改行区切り）とこれから読む行 `rows` を直す。返すのは直した `src`（どこも変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    if complex_rows::busy() {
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
        let edit = step(&Page { lines, params }, rows)?;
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

fn listed_has(src: &str, line: &str) -> bool {
    src.lines().any(|l| l.trim() == line)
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
