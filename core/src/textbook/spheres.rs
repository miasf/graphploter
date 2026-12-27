//! 拡張した複素平面 $\widehat{\mathbb C}=\mathbb C\cup\{\infty\}$ の上の写像の宣言。$T(0)=\infty$・$T(\infty)=0$ が値の文になるのは、宣言があるときだけ
//! （無ければ、0 で割る所の値は定義されない。答えは [`crate::limits_state`] の `undefined.rs`）。
//!
//! - 式と一緒に書いた $T\colon\widehat{\mathbb C}\to\widehat{\mathbb C},\ T(z)=\frac1z$ は、画面が `T(z)=((1)/(z)) @sphere` にする
//!   （値の側だけが $\widehat{\mathbb C}$ の $T\colon\mathbb C\to\widehat{\mathbb C}$ は `@tosphere`）。印を外して、名前だけ覚える
//! - 宣言だけの行 `T:ℂ∪⦃∞⦄→ℂ∪⦃∞⦄`（式は別の行）

use std::cell::RefCell;

/// 写像の、∞ を受けるか・∞ を値に取れるか
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Ends {
    pub from: bool,
    pub to: bool,
}

thread_local! {
    static DECLARED: RefCell<Vec<(String, Ends)>> = const { RefCell::new(Vec::new()) };
}

const MARKS: [(&str, Ends); 2] = [("@sphere", Ends { from: true, to: true }), ("@tosphere", Ends { from: false, to: true })];

/// 行の終わりの印と、印を外した行
fn marked(line: &str) -> Option<(&str, Ends)> {
    let t = line.trim_end();
    MARKS.iter().find_map(|(m, e)| Some((t.strip_suffix(m)?.trim_end(), *e)))
}

/// ℂ ∪ {∞} の文か
pub(crate) fn extended(set: &str) -> bool {
    let t: String = set.chars().filter(|c| !c.is_whitespace() && !matches!(c, '(' | ')')).collect();
    t == "ℂ∪⦃∞⦄" || t == "⦃∞⦄∪ℂ"
}

fn declared(line: &str) -> Option<(String, Ends)> {
    if let Some((l, e)) = marked(line) {
        return Some((crate::views::set_of_sets::name_of(l.split_once('(')?.0)?, e));
    }
    if !line.contains('→') || !line.contains('∞') {
        return None;
    }
    let d = crate::views::mappings::declaration(line)?;
    let e = Ends { from: extended(&d.from), to: extended(&d.to) };
    (e.from || e.to).then_some((d.name, e))
}

/// 式の一覧 `src` とこれから読む行 `rows` の宣言を覚え、印を外す。返すのは書き直した `src`（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String]) -> Option<String> {
    let found = src.lines().chain(rows.iter().map(String::as_str)).filter_map(declared).collect();
    DECLARED.with(|d| *d.borrow_mut() = found);
    for r in rows.iter_mut() {
        if let Some((l, _)) = marked(r) {
            *r = l.to_string();
        }
    }
    src.lines().any(|l| marked(l).is_some()).then(|| src.lines().map(|l| marked(l).map_or(l, |m| m.0)).collect::<Vec<_>>().join("\n"))
}

/// 名前 `name` の写像の宣言
pub(crate) fn ends(name: &str) -> Option<Ends> {
    DECLARED.with(|d| d.borrow().iter().find(|x| x.0 == name).map(|x| x.1))
}
