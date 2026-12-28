//! テンソルと行列の族の見せ方。
//!
//! | 行 | ⚙ | 図 |
//! |---|---|---|
//! | 行列 `M=uA+vB`・`uA+vB` | `linalg=mix` | 単位円（球）の像・基底の行き先・つぶれる向き（核）。面積の倍率と向き（[`mixing::image`]。入口は `subspaces::row`） |
//! | 数の等式・不等式 `det(uA+vB)=0` で、スライダーを 2 つ以上使うもの | `plane=true` | 2 つのスライダーの平面で、行が成り立つ所と、つかめる今の点（[`plane::row`]） |
//! | 行列（2 軸のテンソル） | `linalg=cells` | 成分の格子・断面・縮約の内訳（[`grid::picture`]。形と成分だけを受けるので、軸の数によらない） |
//! | 番号の付いた数の族 `T_(ijk)=…, 1≤i≤2, …`（何軸でも） | `tcells=true` | 同じ成分の格子（値は `index_rows::tensor`） |
//! | 軸 3 本からのテンソルの行 `T=u⊗v⊗w`・`2T-S`（土台は [`crate::tensors`]） | `tcells=true` | 同じ。決めていない成分は「未定」 |
//!
//! 初めの 2 つは同じスライダーを使うので、2 行目の「出す場所」を小窓にすると、小窓の点をつかんで本体の像を動かせる。
//! 小窓は今ある仕組み（`web/src/lib/paramPane.ts`）で、ここは行の絵を作るだけ。

pub(crate) mod grid;
pub(crate) mod mixing;
mod plane;
mod zeros;

use super::{Row, Shaped};

/// ⚙ の鍵: 番号の付いた族の行を、成分の格子にするか
const CELLS: &str = "tcells";

/// ⚙ を入れていない行は、何も見ずに帰る
pub fn row(row: &Row) -> Result<Shaped, String> {
    if row.settings.on(plane::SHOWN, false) {
        return plane::row(row);
    }
    if row.settings.on(CELLS, false) {
        if let Some(s) = tensor(row)? {
            return Ok(Shaped::Scene(s));
        }
        return match super::index_rows::tensor(row) {
            None => Ok(Shaped::No),
            Some(Ok(t)) => grid::picture(row, &t.name, Some(&t.letters), &t.shape, &t.cells.into_iter().map(Some).collect::<Vec<_>>()).map(Shaped::Scene),
            Some(Err(why)) => {
                crate::expand::add_note(&format!("成分の格子は描けません: {why}"));
                Ok(Shaped::No)
            }
        };
    }
    Ok(Shaped::No)
}

/// テンソルの行 `@tensor(番号)` の格子（テンソルの行でなければ `None`）
fn tensor(row: &Row) -> Result<Option<crate::scene::Scene>, String> {
    use crate::tensors::Halt;
    let Some(s) = crate::tensors::shown(row.source) else { return Ok(None) };
    let Some(t) = &s.tensor else { return Ok(None) };
    crate::exterior::mark(&s.uses);
    let job = crate::timing::job();
    let mut cells = Vec::new();
    for at in crate::tensors::places(t.shape()) {
        cells.push(match t.at(&at) {
            Ok(v) => Some(crate::parser::parse(&crate::exact::latex::to_engine(&v)).map_err(|e| format!("成分 {} を読めません: {}", crate::tensors::place(&at), e.message))?),
            // 決めていない成分は、0 にしない
            Err(Halt::Undecided(_)) => None,
            Err(e) => return Err(e.text()),
        });
        if job.out_of_time() {
            return Err(format!("成分が {} 個あり、時間の中で並べられたのは {} 個までです", t.count(), cells.len()));
        }
    }
    let name = s.name.as_deref().map_or_else(|| "テンソル".into(), crate::expand::pretty_name);
    let out = grid::picture(row, &name, None, t.shape(), &cells)?;
    if let Some(n) = &s.name {
        crate::expand::mark_def_line(n, Some(out.kind.clone()));
    }
    Ok(Some(out))
}
