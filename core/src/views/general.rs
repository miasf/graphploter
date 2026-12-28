//! 一般の定義の行 `T(f,x)=f(f(x))+1`・`D(f)(x)=…`（文書 29）: 引数が関数・点・集合・関係なので、それだけでは描く図形が無い。
//! 何を受け取るかと、使い方を言う。具体化は `crate::generic`

use super::{Row, Shaped};
use crate::expand::pretty_name;
use crate::scene::Scene;

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let Some(d) = crate::generic::definition(row.source) else { return Ok(Shaped::No) };
    // 足し算の成り立たない集合関数 ν(A) = |A|²（文書 41 の CG8）は、測度の機能が性質を言う
    if crate::views::measure::set_function_line(row.source, &crate::expand::current_defs().views.lines(), row.params) {
        return Ok(Shaped::No);
    }
    if super::edge_bits::is_edges(&d) {
        return Ok(Shaped::No);
    }
    let name = pretty_name(&d.name);
    // 引数を並べて書く（`shown` は引数ごとの字）
    let call = |shown: &dyn Fn(usize) -> String| {
        let list = |r: std::ops::Range<usize>| r.map(shown).collect::<Vec<_>>().join(", ");
        let second = if d.first < d.params.len() { format!("({})", list(d.first..d.params.len())) } else { String::new() };
        if crate::generic::by_index(&d.name) {
            return format!("{name}_{}{second}", list(0..d.first));
        }
        format!("{name}({}){second}", list(0..d.first))
    };
    if d.states {
        return Ok(Shaped::Scene(statement(row, &d, &call)?));
    }
    let takes: Vec<String> = d.params.iter().filter_map(|(p, k)| k.map(|k| format!("{} に{}", pretty_name(p), k.label))).collect();
    let kind = "一般の定義".to_string();
    crate::expand::mark_def_line(&d.name, None);
    let takes = if takes.is_empty() { String::new() } else { format!("（{}を渡して使います）", takes.join("、")) };
    crate::expand::set_kind(format!("{} の定義{takes}", call(&|j| pretty_name(&d.params[j].0))));
    let mut s = Scene::new(kind);
    let body = crate::generic::body::Scan::new(row.source);
    // 点の成分の数は、本体が使う番号のいちばん大きいものまで
    let example = |j: usize| -> String {
        let Some(k) = d.params[j].1 else { return pretty_name(&d.params[j].0) };
        match body.as_ref().and_then(|b| b.components(&d.params[j].0)).filter(|n| *n > 2 && k.example.starts_with("(1, 2")) {
            None => k.example.into(),
            Some(n) if n <= 6 => format!("({})", (1..=n).map(|i| i.to_string()).collect::<Vec<_>>().join(", ")),
            Some(n) => format!("(1, 2, …, {n})"),
        }
    };
    s.note(format!("使い方の例: {}", call(&example)));
    let most = (0..d.params.len()).filter_map(|j| d.params[j].1.and(body.as_ref()?.components(&d.params[j].0))).max().unwrap_or(0);
    if most > 6 {
        s.note(format!("成分は {most} 個（使っていない番号の成分は、どの値でも同じです）"));
    }
    Ok(Shaped::Scene(s))
}

/// 文の定義 `Cont(f,a):⇔…`（文書 31 の LF4）。引数の無い定義は、その文の真偽も言う
fn statement(row: &Row, d: &crate::generic::Info, call: &dyn Fn(&dyn Fn(usize) -> String) -> String) -> Result<Scene, String> {
    let name = pretty_name(&d.name);
    crate::expand::mark_def_line(&d.name, None);
    let mut s = Scene::new("文の定義".to_string());
    if d.params.is_empty() {
        let text = d.text.clone().unwrap_or_default();
        let truth = crate::equation::judged(&text, row.params).and_then(Result::ok).and_then(|_| crate::expand::kind_label());
        crate::expand::set_kind(match truth {
            Some(k) => format!("{name} は{k}"),
            None => format!("文 {name} の定義"),
        });
        return Ok(s);
    }
    let takes: Vec<String> = d.params.iter().filter_map(|(p, k)| k.map(|k| format!("{} に{}", pretty_name(p), k.label))).collect();
    let takes = if takes.is_empty() { String::new() } else { format!("（{}を渡して使います）", takes.join("、")) };
    crate::expand::set_kind(format!("文 {} の定義{takes}", call(&|j| pretty_name(&d.params[j].0))));
    let example = call(&|j| d.params[j].1.map_or("1".into(), |k| k.example.into()));
    s.note(format!("使い方の例: {example}（真か偽かを答えます）"));
    Ok(s)
}
