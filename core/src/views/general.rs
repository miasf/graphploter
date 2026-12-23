//! 一般の定義の行 `T(f,x)=f(f(x))+1`・`D(f)(x)=…`（文書 29）: 引数が関数・点・集合・関係なので、それだけでは描く図形が無い。
//! 何を受け取るかと、使い方を言う。具体化は `crate::generic`

use super::{Row, Shaped};
use crate::expand::pretty_name;
use crate::scene::Scene;

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let Some(d) = crate::generic::definition(row.source) else { return Ok(Shaped::No) };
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
    let takes: Vec<String> = d.params.iter().filter_map(|(p, k)| k.map(|k| format!("{} に{}", pretty_name(p), k.label))).collect();
    let kind = "一般の定義".to_string();
    crate::expand::mark_def_line(&d.name, None);
    crate::expand::set_kind(format!("{} の定義（{}を渡して使います）", call(&|j| pretty_name(&d.params[j].0)), takes.join("、")));
    let mut s = Scene::new(kind);
    s.note(format!("使い方の例: {}", call(&|j| d.params[j].1.map_or(pretty_name(&d.params[j].0), |k| k.example.into()))));
    Ok(Shaped::Scene(s))
}
