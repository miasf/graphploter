//! 教科書で断らずに使う約束で、行を読み直す段。
//!
//! | 約束 | 例 |
//! |---|---|
//! | 底を書かない $\log$ は自然対数（このアプリでは底 10） | $(a^x)'=a^x\log a$・$\log2=1-\frac12+\frac13-\cdots$・$\sum_{k=1}^n\frac1k\sim\log n$ |
//! | 大文字の $F$ は $f$ の原始関数 | $\int f(ax+b)\,dx=\frac1aF(ax+b)+C$・$\int_a^bf(x)\,dx=F(b)-F(a)$ |
//! | 同じ書き方の、もう 1 つのふつうの読み（[`usual`]） | $\pi(100)=25$・$A-B=\{1\}$・$\operatorname{ord}_7(2)=3$ |
//!
//! ふつうに読んだ答えが偽か、決まらないときだけ、約束のとおりに読み直し、**真と決まれば**そう断って答える。
//! そのまま真の行（$\log100=2$）・図になる行・どちらで読んでも偽の行の答えは変えない。$\ln$ と $\log$ を書き分けた行は、底 10 のまま

mod usual;

use crate::equation::{Plot, Space};
use crate::eval::Params;
use std::cell::{Cell, RefCell};

/// 読んでいる行: 一覧・書いたままの文・書き直した後の文
#[derive(Clone)]
struct Given {
    src: String,
    row: String,
    read: String,
}

thread_local! {
    static GIVEN: RefCell<Option<Given>> = const { RefCell::new(None) };
    /// 読み直している間
    static INSIDE: Cell<bool> = const { Cell::new(false) };
}

/// 底を書かない `log` を `ln` にした文。1 つも無ければ None
fn natural(text: &str) -> Option<String> {
    let (mut out, mut from) = (String::new(), 0);
    for (at, _) in text.match_indices("log") {
        let before = text[..at].chars().next_back();
        let after = text[at + 3..].chars().next();
        if before.is_some_and(|c| c.is_alphanumeric() || "@_{".contains(c)) || after.is_some_and(|c| c.is_alphanumeric() || "_}".contains(c)) {
            continue;
        }
        out.push_str(&text[from..at]);
        out.push_str("ln");
        from = at + 3;
    }
    (from > 0).then(|| out + &text[from..])
}

/// 自然対数と底 10 を書き分けているか
fn both(text: &str) -> bool {
    text.match_indices("ln").any(|(at, _)| !text[..at].ends_with(|c: char| c.is_alphanumeric() || "@_{".contains(c)) && !text[at + 2..].starts_with(|c: char| c.is_alphanumeric() || "_}".contains(c)))
}

/// $f$ と $F$ が両方、関数として使われていて、どちらを決める行も、関係を書いた行も無いときの、$F'=f$ の行
fn primitives(src: &str, row: &str) -> Vec<String> {
    let squeezed: String = row.chars().filter(|c| !c.is_whitespace()).collect();
    if !squeezed.contains("@int(") {
        return Vec::new();
    }
    let called = |t: &str, n: char| t.match_indices(&format!("{n}(")).any(|(k, _)| !t[..k].ends_with(|c: char| c.is_alphanumeric() || "@_{\\".contains(c)));
    [('f', 'F'), ('g', 'G'), ('h', 'H')]
        .into_iter()
        .filter(|(f, big)| called(&squeezed, *f) && called(&squeezed, *big) && !src.lines().filter(|l| l.trim() != row.trim()).any(|l| crate::generic::uses(l, &f.to_string()) || crate::generic::uses(l, &big.to_string())))
        .map(|(f, big)| format!("{big}'(x)={f}(x)"))
        .collect()
}

/// 読み直し方: 一覧・行・断り
fn alternatives(src: &str, row: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    if (row.contains("log") || src.contains("log")) && !both(row) && !both(src) {
        let lines: Vec<String> = src.lines().map(|l| natural(l).unwrap_or_else(|| l.to_string())).collect();
        let lines = lines.join("\n");
        let own = natural(row);
        if own.is_some() || lines != src {
            out.push((lines, own.unwrap_or_else(|| row.to_string()), "log は自然対数と読みました（底 10 と読むと、成り立ちません）".to_string()));
        }
    }
    let more = primitives(src, row);
    if !more.is_empty() {
        let names = more.iter().map(|m| format!("{} は {} の原始関数", &m[..1], &m[6..7])).collect::<Vec<_>>().join("、");
        out.push((format!("{}\n{src}", more.join("\n")), row.to_string(), format!("{names}と読みました")));
    }
    out
}

/// 一覧を入れた後に、書いたままの文を覚える（[`crate::generic::install`]）
pub(crate) fn remember(src: &str, row: Option<String>, read: Option<&String>) {
    if INSIDE.with(Cell::get) {
        return;
    }
    let given = row.zip(read).filter(|(r, _)| !alternatives(src, r).is_empty() || !usual::ways(src, r).is_empty()).map(|(row, read)| Given { src: src.into(), row, read: read.clone() });
    GIVEN.with(|g| *g.borrow_mut() = given);
}

/// これから読む行の控え（読む間に、ほかの行の読み込みで消えるので、先に取っておく）
pub(crate) struct Kept(Option<Given>);

pub(crate) fn kept(source: &str) -> Kept {
    Kept(if INSIDE.with(Cell::get) { None } else { GIVEN.with(|g| g.borrow().clone().filter(|g| g.read == source)) })
}

fn kind(plot: &Plot) -> String {
    crate::expand::kind_label().unwrap_or_else(|| plot.kind_label())
}

/// 読み直した答え: 種類の文・注・断り・図
type Found = (String, Vec<String>, String, Plot);

/// 偽と答えた行の、もう 1 つのふつうの読み（[`usual`]）で、真になるもの。どちらの読みでも偽なら、`aside` に注を足す
fn usually(given: &Given, params: &Params, space: &Space, aside: &mut Vec<String>) -> Option<Found> {
    for way in usual::ways(&given.src, &given.row) {
        let read = crate::expand::isolated(|| {
            let mut own = [way.row.clone()];
            let _defs = crate::generic::install(&way.src, &mut own, params).ok()?;
            let plot = crate::equation::compile_with(&own[0], params, space).ok()?;
            Some((kind(&plot), crate::expand::notes(), plot))
        });
        let Some((k, notes, plot)) = read else { continue };
        let holds = k.starts_with("成り立つ（真）") || k.starts_with("集合として等しい") || k.starts_with("等しい（真）");
        match way.aside {
            Some(n) if holds => aside.push(n),
            Some(_) => {}
            None if holds => return Some((k, notes, way.why, plot)),
            None if k.contains("（偽）") => aside.extend(way.both),
            None => {}
        }
    }
    None
}

/// 真にならなかった行を、約束のとおりに読み直す
pub(crate) fn settled(read: Result<Plot, String>, kept: Kept, params: &Params, space: &Space) -> Result<Plot, String> {
    let Some(given) = kept.0 else { return read };
    let open = match &read {
        Ok(plot) => {
            let k = kind(plot);
            let drawn = k.starts_with("陰関数") && ["@int(", "@diff(", "'", "@sum(", "…"].iter().any(|w| given.row.contains(w));
            crate::expand::noted(&|n| n.contains("としては偽")) || drawn ||
            k.starts_with("成り立たない（偽）") || k.starts_with("一般には成り立たない（偽）") || k.starts_with("いつでも成り立つ式ではありません（偽）") || k.contains("決められません")
        }
        Err(_) => true,
    };
    if !open {
        return read;
    }
    let said_false = match &read {
        Ok(plot) => kind(plot).contains("（偽）") || crate::expand::noted(&|n| n.contains("としては偽")),
        Err(_) => false,
    };
    INSIDE.with(|i| i.set(true));
    let mut aside: Vec<String> = Vec::new();
    let (found, ..) = crate::expand::recorded(|| {
        let found = alternatives(&given.src, &given.row).into_iter().find_map(|(src, row, why)| {
            crate::expand::isolated(|| {
                let mut own = [row];
                let _defs = crate::generic::install(&src, &mut own, params).ok()?;
                let plot = crate::equation::compile_with(&own[0], params, space).ok()?;
                let k = kind(&plot);
                let noted = crate::expand::noted(&|n| n.contains("でも成り立つ（真）"));
                let sure = k.starts_with("成り立つ（真）") || k.contains("のとき成り立つ（真）") || noted;
                // 底 10 では偽でも、自然対数なら決められない式を、偽とは言わない
                let drawn = k.starts_with("陰関数") && crate::expand::noted(&|n| n.contains("収束する範囲")) && !crate::expand::noted(&|n| n.contains("としては偽"));
                let open = why.starts_with("log") && (k.contains("値では成り立つ") || said_false && (k.contains("決められません") || drawn));
                (sure || open).then(|| (k, crate::expand::notes(), why, plot))
            })
        });
        let found = found.or_else(|| if said_false { usually(&given, params, space, &mut aside) } else { None });
        // 段ごとの「今の行」の記録を、この行のものに戻す
        let mut own = [given.row.clone()];
        crate::expand::isolated(|| drop(crate::generic::install(&given.src, &mut own, params)));
        found
    });
    INSIDE.with(|i| i.set(false));
    if found.as_ref().is_some_and(|f| f.2.contains("差集合")) {
        // {1} は集合と読んだので、小数部分と読んだ断りは残さない
        crate::ellipsis::forget_readings("小数部分");
    }
    let Some((k, notes, why, plot)) = found else {
        aside.iter().for_each(|n| crate::expand::add_note(n));
        return read;
    };
    // 図のまま、注で真と言った行・決められない行
    if k.starts_with("陰関数") || !k.starts_with("成り立つ（真）") && notes.iter().any(|n| n.contains("でも成り立つ（真）")) {
        crate::expand::clear_notes();
        notes.iter().for_each(|n| crate::expand::add_note(n));
        crate::expand::add_note(&why);
        return Ok(plot);
    }
    crate::expand::clear_notes();
    crate::expand::set_kind(k);
    notes.iter().for_each(|n| crate::expand::add_note(n));
    crate::expand::add_note(&why);
    Ok(Plot::Multi(Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_bare_logarithm_changes() {
        assert_eq!(natural("a^(x) log a").as_deref(), Some("a^(x) ln a"));
        assert_eq!(natural("log (1+x)=x+log 2").as_deref(), Some("ln (1+x)=x+ln 2"));
        for t in ["@logbase(a) b", "{log_x}", "catalog", "x=1"] {
            assert_eq!(natural(t), None, "{t}");
        }
        assert!(both("ln x=log x") && !both("log x"));
    }

    #[test]
    fn a_capital_is_a_primitive() {
        assert_eq!(primitives("", "@int(x)(f(ax+b)) =((1)/(a))F(ax+b)+C"), ["F'(x)=f(x)"]);
        assert!(primitives("F(x)=x^(2)", "@int(x)(f(x)) =F(x)+C").is_empty());
        assert!(primitives("", "@int(x)(f(x)) =g(x)+C").is_empty());
    }
}
