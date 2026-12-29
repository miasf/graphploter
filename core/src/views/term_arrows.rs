//! 項の折れ線: 1 つの複素数の多項式 $f(z)=\sum_ka_kz^k$ の行で、点 $z$ での各項 $a_kz^k$ を矢印にして、頭と尾をつなぐ。
//!
//! 始めから終わりまでの隙間が $f(z)$ で、根では閉じる。自分の行は持たず、式の下のボタン「項を矢印でつなぐ」（⚙ の `terms`）を入れると、
//! `views/mod.rs` の `row` が [`attach`] を呼ぶ。命令 $\operatorname{termpolygon}(f,z_0)$・足し算をそのまま書いた $\operatorname{termpolygon}(1+z_0+z_0^2)$ と同じ矢印
//! （描くのは [`super::amoebas::chain`]）。
//!
//! ⚙ の鍵: `terms`（入り切り）・`termx`・`termy`（点 $z$ の実部と虚部。図の丸い点をつかむと変わる）。テストは `core/tests/view_term_arrows.rs`

use super::amoebas::{chain, read, UNUSED};
use super::{Row, Shaped, DEPTH};
use crate::parser::Tok;
use crate::scene::{InputPoint, Scene, Write};
use num_complex::Complex64 as C;

const AT: [&str; 2] = ["termx", "termy"];

pub(super) fn wanted(row: &Row) -> bool {
    row.draw && DEPTH.with(|d| d.get()) == 0 && row.settings.on("terms", false)
}

pub(super) fn attach(row: &Row, shaped: Shaped) -> Shaped {
    let given = super::singular::given(row.source).unwrap_or_else(|| row.source.to_string());
    super::note_sliders(&given, row.params);
    let own = crate::expand::isolated(|| polygon(row, &given)).unwrap_or_else(|why| {
        let mut s = Scene::default();
        s.note(format!("項の矢印を描けません: {why}"));
        s
    });
    let failed = own.arrows.is_empty();
    match shaped {
        // 実数の関数のグラフ y = f(x) の横と縦は、矢印の実部・虚部と意味が違うので、重ねずに替える
        Shaped::No if !failed && colored(&given).is_none() => {
            if let Some(name) = crate::generic::left_name(&given) {
                crate::expand::mark_def_line(&name, Some(own.kind.clone()));
            }
            Shaped::Scene(own)
        }
        Shaped::No => Shaped::Over(Scene { kind: String::new(), ..own }),
        Shaped::Over(s) => Shaped::Over(joined(s, own)),
        Shaped::Scene(s) => Shaped::Scene(joined(s, own)),
        other => other,
    }
}

/// 画面が、複素関数の色の図として渡した行 `z=f(x+iy)` の、関数の名前（`web/src/lib/complexRow.ts`）
fn colored(given: &str) -> Option<String> {
    let text: String = given.chars().filter(|c| !c.is_whitespace()).collect();
    let name = text.strip_prefix("z=")?.strip_suffix("(x+iy)").or_else(|| text.strip_prefix("z=")?.strip_suffix("(x+i*y)"))?;
    (!name.is_empty() && !name.contains(['(', ')', '+', '-', '*', '/', '='])).then(|| name.to_string())
}

/// 絵 `s` に、矢印の絵を足す
fn joined(mut s: Scene, own: Scene) -> Scene {
    s.arrows.extend(own.arrows);
    s.points.extend(own.points);
    s.labels.extend(own.labels);
    s.handles.extend(own.handles);
    s.notes.extend(own.notes);
    s
}

fn polygon(row: &Row, given: &str) -> Result<Scene, String> {
    let bad = || "f(z) = （z の多項式）の形の行にしてください".to_string();
    let (head, body) = given.split_once('=').ok_or_else(bad)?;
    let called = colored(given).map(|f| (format!("{f}(z)"), format!("{f}(z)")));
    let (head, body) = called.as_ref().map_or((head, body), |c| (c.0.as_str(), c.1.as_str()));
    let scan = crate::generic::Scan::new(head).ok_or_else(bad)?;
    let (Some(Tok::Var(_)), Some(Tok::LParen), Some(Tok::Var(z)), Some(Tok::RParen), 4) = (scan.tok(0), scan.tok(1), scan.tok(2), scan.tok(3), scan.len_tokens()) else { return Err(bad()) };
    let letters = [z.clone(), UNUSED.to_string()];
    let e = match row.exprs(body)?.as_slice() {
        [e] => read::unrolled(e, row.params),
        _ => return Err("値が複素数 1 つの式にしてください".into()),
    };
    let f = read::fraction(&e, &letters, row.params)?;
    if f.under.len() > 1 {
        return Err("分数の式は、項の足し算ではありません".into());
    }
    let p = AT.map(|k| row.settings.number(k, 1.0));
    let names = [crate::expand::screen_name(z), String::new()];
    let mut s = chain(row, &f.top, &names, [C::new(p[0], p[1]), C::new(1.0, 0.0)], true)?;
    s.handles.push(InputPoint { at: row.place(&[p[0], p[1], 0.0]), write: [Write::Setting(AT[0].into()), Write::Setting(AT[1].into()), Write::None], within: None });
    Ok(s)
}
