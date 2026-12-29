//! 複素関数による写像を見る（1 変数の $f\colon\mathbb C\to\mathbb C$。正則なものと、$\bar z$ を含むものの両方）。
//!
//! 自分の行は持たない。$f(z)=\dots$ の行・像の行 $f(D)$・$E=f(D)$・$\{f(z)\mid z\in D\}$・$\{w\mid\exists z\in D,\ f(z)=w\}$ の ⚙「写像の見せ方」（`cm`）か、
//! 式の下のボタンを入れると、`views/mod.rs` の `row` が [`attach`] を呼び、その行の本体の図を替える。
//!
//! | `cm` | 行 | 図 |
//! |---|---|---|
//! | `bend` | $f(z)=\dots$ | 点 $z_0$ のまわりの小さな円と、その像（楕円）。▶ で矢印の向きを回す（[`local`]） |
//! | `sheets` | $f(D)$（$f(z)=\dots$ なら、見えている範囲） | 像の点ごとの、戻る点の数の色・縁の像・折り目の像（[`sheets`]） |
//! | `checker` | 両方 | 入力の市松模様を写したもの（[`checker`]） |
//!
//! | ⚙ の鍵 | 中身 |
//! |---|---|
//! | `cmx`・`cmy` | 見る点 $z_0$（図でつかめる） |
//! | `cmh` | 円の半径 $h$ |
//! | `cmt` | 矢印の向き $\theta$（度） |
//! | `cmu`・`cmv` | 戻る点を数える、像の側の点 $w$（図でつかめる） |
//! | `cms` | 市松の升目の幅 |
//!
//! - 座標は、2D・3D では入力の平面も像の平面も同じ $(\operatorname{Re},\operatorname{Im})$。4 次元以上なら、宣言 $(z,w)\in\mathbb C^2$ と同じ並びで、
//!   入力は $(\operatorname{Re}z,\operatorname{Im}z,0,0)$、像は $(0,0,\operatorname{Re}w,\operatorname{Im}w)$ に置く。どちらも [`Row::place`] で画面へ写す
//! - 説明の行の数は、見せ方ごとにいつも同じ（スライダーを動かしても下の行が揺れない）
//!
//! テストは `core/tests/view_complex_map.rs`

mod checker;
mod local;
mod sheets;

use super::image_pane::PlaneMap;
use super::{Row, Shaped};
use crate::equation::Space;
use crate::scene::{Knob, Layer, Scene, Write, P3};

type P = [f64; 2];

const MODE: &str = "cm";

pub(super) fn wanted(row: &Row) -> bool {
    matches!(row.settings.text(MODE), Some("bend" | "sheets" | "checker"))
}

/// 点を置く平面
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Plane {
    /// 入力 z
    From,
    /// 像 w
    To,
}

fn put(row: &Row, plane: Plane, p: P) -> P3 {
    if !(p[0].is_finite() && p[1].is_finite()) {
        return crate::scene::BREAK;
    }
    if row.space.dims < 4 {
        return row.place(&p);
    }
    match plane {
        Plane::From => row.place(&[p[0], p[1], 0.0, 0.0]),
        Plane::To => row.place(&[0.0, 0.0, p[0], p[1]]),
    }
}

fn put_all(row: &Row, plane: Plane, list: &[P]) -> Vec<P3> {
    list.iter().map(|p| put(row, plane, *p)).collect()
}

/// 平面の座標のままの層を、画面の座標へ
fn placed(row: &Row, plane: Plane, mut layer: Layer) -> Layer {
    layer.points = layer.points.chunks_exact(3).flat_map(|p| put(row, plane, [p[0], p[1]])).collect();
    layer
}

/// つかめる点の書き込み先（画面の軸が、その平面の軸そのものの所だけ）
fn grips(row: &Row, plane: Plane, keys: [&str; 2]) -> [Write; 3] {
    let from = if plane == Plane::To && row.space.dims >= 4 { 2 } else { 0 };
    let zero = row.space.place(&vec![0.0; row.space.dims.max(3)]);
    let steps: Vec<P3> = (0..2)
        .map(|k| {
            let mut unit = vec![0.0; row.space.dims.max(3)];
            unit[from + k] = 1.0;
            let to = row.space.place(&unit);
            [0, 1, 2].map(|a| to[a] - zero[a])
        })
        .collect();
    [0usize, 1, 2].map(|a| match (0..2).find(|&k| steps[k][a] == 1.0 && steps[1 - k][a] == 0.0) {
        Some(k) if !(row.flat && a == 2) => Write::Setting(keys[k].into()),
        _ => Write::None,
    })
}

/// 何の行か
enum Source {
    /// 関数の行
    Map(PlaneMap),
    /// 像の行: 写像と領域の文
    Image(PlaneMap, String),
}

/// 今読んでいる行の ⚙ を忘れて、`text` の行を読む
fn with_row<T>(row: &Row, text: &str, f: impl FnOnce(&Row) -> T) -> T {
    let (space, settings) = (Space::standard(), super::Settings::default());
    let inner = Row { source: text, params: row.params, space: &space, view: row.view, flat: true, coarse: row.coarse, draw: true, settings: &settings };
    super::plainly(|| f(&inner))
}

const NOT_HERE: &str = "f(z) = … の行か、f(D)（D は集合）の行で使えます";

fn source(row: &Row) -> Result<Source, String> {
    if let Some((map, set)) = crate::complex_rows::plane_maps::image_row(row.source, row.params) {
        // 使った行・スライダー（値が変わったら計算し直す）
        for line in crate::expand::current_defs().views.lines() {
            if let Some(n) = line.split_once('=').and_then(|(l, _)| super::set_of_sets::name_of(l)).filter(|n| *n == set.trim()) {
                crate::expand::note_used(&n);
                super::note_sliders(line, row.params);
            }
        }
        super::note_sliders(&set, row.params);
        let read = with_row(row, &map, |r| PlaneMap::read(r))?;
        return Ok(Source::Image(read, set));
    }
    match with_row(row, row.source, |r| PlaneMap::read(r)) {
        Ok(map) => Ok(Source::Map(map)),
        // f(D) が、もう D の閉じた形に直されている行（z̄ の円板など）は、直す前の書き方で
        Err(e) => match crate::complex_rows::written_maps::image_seen() {
            Some((map, set, used)) => {
                used.iter().for_each(|n| crate::expand::note_used(n));
                Ok(Source::Image(with_row(row, &map, |r| PlaneMap::read(r))?, set))
            }
            None => Err(if e.contains("平面から平面への写像") { NOT_HERE.into() } else { e }),
        },
    }
}

fn scene(row: &Row) -> Result<Scene, String> {
    let source = source(row)?;
    let mut s = match (row.settings.text(MODE), &source) {
        (Some("bend"), Source::Map(m)) => local::scene(row, m)?,
        (Some("bend"), Source::Image(..)) => return Err("円の像は、f(z) = … の行で見られます".into()),
        (Some("sheets"), Source::Map(m)) => sheets::scene(row, m, "")?,
        (Some("sheets"), Source::Image(m, set)) => sheets::scene(row, m, set)?,
        (_, Source::Map(m)) => checker::scene(row, m, "")?,
        (_, Source::Image(m, set)) => checker::scene(row, m, set)?,
    };
    // 同じ文でも 1 行ずつ残す（説明の行の数を変えない）
    s.notes = s.notes.into_iter().map(|n| n.replace("-", "−")).collect();
    Ok(s)
}

/// ⚙ を入れた行の絵を替える。読めない行は、今までの絵のまま、わけを注に書く
pub(super) fn attach(row: &Row, feature: &'static str, shaped: Shaped) -> (&'static str, Shaped) {
    if !row.draw {
        return (feature, shaped);
    }
    match scene(row) {
        Ok(s) => {
            if let Some(name) = defined(row.source) {
                crate::expand::mark_def_line(&name, Some(s.kind.clone()));
            }
            ("complex_map", Shaped::Scene(s))
        }
        Err(why) => {
            let why = format!("写像の図を描けません: {why}");
            match shaped {
                Shaped::Scene(mut s) => {
                    s.note(why);
                    (feature, Shaped::Scene(s))
                }
                Shaped::Over(mut s) => {
                    s.note(why);
                    (feature, Shaped::Over(s))
                }
                Shaped::Recast(t, mut s) => {
                    s.note(why);
                    (feature, Shaped::Recast(t, s))
                }
                Shaped::Rewrite(t) => {
                    let mut s = Scene::default();
                    s.note(why);
                    (feature, Shaped::Recast(t, s))
                }
                Shaped::No => {
                    let mut s = Scene::default();
                    s.note(why);
                    ("complex_map", Shaped::Over(s))
                }
                other => (feature, other),
            }
        }
    }
}

/// 行が決める名前（$f(z)=\dots$ の f、$E=f(D)$ の E）
fn defined(source: &str) -> Option<String> {
    let (left, _) = source.split_once('=')?;
    super::set_of_sets::name_of(left).or_else(|| crate::parser::definition_head(&format!("{left}=0")).map(|h| h.0))
}

/// 数を短く（有効数字 4 桁ほど）
fn figure(v: f64, tiny: f64) -> String {
    super::map_checks::figure(v, tiny)
}

fn complex(v: P) -> String {
    super::map_checks::complex(v)
}

/// $1,2,5\times10^k$ の、`v` にいちばん近い数
fn round(v: f64) -> f64 {
    let ten = 10f64.powf(v.log10().floor());
    [1.0, 2.0, 5.0, 10.0].map(|k| k * ten).into_iter().min_by(|a, b| (a / v).ln().abs().total_cmp(&(b / v).ln().abs())).unwrap_or(v)
}

/// 見えている範囲の、短いほうの幅
fn width(row: &Row) -> f64 {
    (row.view[1] - row.view[0]).min(row.view[3] - row.view[2])
}

/// 使った値を、⚙ の欄に出すために知らせる（値がまだ ⚙ に無くても、欄と図が合うように）
fn knobs(list: &[(&'static str, f64)]) -> Vec<Knob> {
    list.iter().map(|(key, value)| Knob { key, name: key.to_string(), value: *value, slider: None }).collect()
}

fn setting(row: &Row, key: &str, default: f64) -> f64 {
    row.settings.number(key, default)
}
