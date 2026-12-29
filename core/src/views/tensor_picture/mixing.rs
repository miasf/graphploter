//! 行列の行 $M=uA+vB$ の「2 枚の混ぜ方」（⚙ `linalg=mix`）: 単位円（球）の像、基底の行き先、つぶれる向き（核）と、面積の倍率・向き。
//!
//! 正方でない行列には行列式が無いので、像と階数だけを残し、倍率を言わない理由を書く。説明の文は、スライダーを動かしても 3 つのまま。

use super::zeros;
use crate::equation::{format_number, nice_vector, vector_text};
use crate::eval::Params;
use crate::linalg::{Matrix, RankHow};
use crate::parser::{Expr, Tok};
use crate::scene::{Arrow, Label, Layer, Role, Scene, BREAK, P3};
use crate::views::Row;
use std::f64::consts::PI;

/// 円を分ける数
const TURN: usize = 180;
/// 色の番号: 1 本目・2 本目・3 本目の基底の行き先、核、裏返し
const COLUMN: [u8; 3] = [4, 2, 6];
const KERNEL: u8 = 5;
const FLIPPED: u8 = 3;

/// 式に出るスライダーを、行に書いた順に（行に無いもの — 定義の中のもの — は後ろに）。`chosen` は ⚙ で選んだ名前で、式にあれば先頭に
pub(super) fn sliders(source: &str, items: &[Expr], params: &Params, chosen: [Option<&str>; 2]) -> Vec<String> {
    let mut used = Vec::new();
    items.iter().for_each(|e| e.collect_vars(&mut used));
    used.retain(|v| params.get(v).is_some_and(|c| c.im == 0.0));
    let mut out: Vec<String> = Vec::new();
    let mut push = |v: &str| {
        if used.iter().any(|u| u == v) && !out.iter().any(|o| o == v) {
            out.push(v.into());
        }
    };
    chosen.into_iter().flatten().for_each(&mut push);
    for t in crate::parser::tokenize(source).unwrap_or_default() {
        if let Tok::Var(v) = &t.tok {
            push(v);
        }
    }
    used.iter().for_each(|v| push(v));
    out
}

/// 円の上の点（終わりは初めに戻る）
fn circle() -> impl Iterator<Item = (f64, f64)> {
    (0..=TURN).map(|k| (2.0 * PI * k as f64 / TURN as f64).sin_cos()).map(|(s, c)| (c, s))
}

/// 単位球の像の縁。行が 2 つなら楕円 1 つ、3 つなら軸どうしの切り口 3 つ（何次元から写しても、特異値の軸で決まる）
fn outline(m: &Matrix) -> Vec<Vec<f64>> {
    if m.cols == 2 {
        return circle().map(|(c, s)| m.apply(&[c, s])).collect();
    }
    let svd = m.svd();
    let axis = |k: usize| (0..m.rows).map(|i| svd.s.get(k).copied().unwrap_or(0.0) * svd.u.at(i, k)).collect::<Vec<f64>>();
    let pairs: &[(usize, usize)] = if m.rows == 2 { &[(0, 1)] } else { &[(0, 1), (1, 2), (0, 2)] };
    let mut out = Vec::new();
    for (i, j) in pairs {
        let (a, b) = (axis(*i), axis(*j));
        out.extend(circle().map(|(c, s)| a.iter().zip(&b).map(|(a, b)| a * c + b * s).collect::<Vec<f64>>()));
        out.push(Vec::new());
    }
    out
}

/// 像の形の文
fn shape(m: &Matrix, rank: usize) -> String {
    let s = m.svd().s;
    let radii = || s.iter().take(rank).map(|v| format_number(*v)).collect::<Vec<_>>().join(", ");
    match rank {
        0 => "1 点 0".into(),
        1 => format!("長さ {} の線分", format_number(2.0 * s[0])),
        2 => format!("半径 {} の楕円", radii()),
        3 => format!("半径 {} の楕円体", radii()),
        k => format!("{k} 次元の楕円体（半径 {}）", radii()),
    }
}

/// 核の文
fn kernel(basis: &[Vec<f64>], n: usize) -> String {
    match basis.len() {
        0 => "0 に写る向きはありません（核は 0 だけ）".into(),
        k if k == n => "どの向きも 0 に写ります".into(),
        k => format!("0 に写る向き（核）は {}{}", basis.iter().map(|v| vector_text(&nice_vector(v))).collect::<Vec<_>>().join(" と "), if k == 1 { " の向き".into() } else { format!(" の張る {k} 次元") }),
    }
}

/// 行列の行の図。`items` は成分の式（展開した後。行の順）
pub(crate) fn image(row: &Row, label: &str, m: &Matrix, items: &[Expr]) -> Scene {
    let (rows, n) = (m.rows, m.cols);
    let mut out = Scene::new(format!("{label} の混ぜ方（単位{}の像）", if n == 2 { "円" } else { "球" }));
    let (red, how) = m.reduce_judged();
    let basis = m.null_basis_of(&red);
    let rank = red.pivots.len();
    let ball = match n {
        2 => "単位円".into(),
        3 => "単位球".into(),
        n => format!("{n} 次元の単位球"),
    };
    let judged = if let RankHow::Approx(small, _) = how { format!("（小さい特異値 {small:.1e} を 0 とみなしました）") } else { String::new() };
    out.note(format!("{label} は、{ball}を{}に写します。{}{judged}", shape(m, rank), kernel(&basis, n)));

    // 行列式: 面積・体積の倍率と向き。0 かどうかは階数で決める（特異値の判定と食い違わせない）
    let square = rows == n;
    let det = if !square { None } else if rank < n { Some(0.0) } else { m.det() };
    let what = match n {
        2 => "面積",
        3 => "体積",
        _ => "大きさ",
    };
    out.note(match det {
        Some(0.0) => format!("det {label} = 0: {what}は 0 倍です（向きは決まりません）"),
        Some(d) => format!("det {label} = {}: {what}は {} 倍、向きは{}", format_number(d), format_number(d.abs()), if d > 0.0 { "そのまま（正）" } else { "裏返し（負）" }),
        None if square => format!("det {label} は、数値では決められません"),
        None => format!("{label} は {rows}×{n} で正方行列ではないので、行列式（{}の倍率と向き）はありません", if rows.min(n) == 2 { "面積" } else { "大きさ" }),
    });

    // つぶれる混ぜ方
    let names = sliders(row.source, items, row.params, [row.settings.text(super::plane::KEYS[0]), row.settings.text(super::plane::KEYS[1])]);
    let first: Vec<String> = names.iter().take(2).cloned().collect();
    out.note(match (square, first.as_slice()) {
        (false, _) => format!("階数は {rank}（縦横の少ない方の {} より小さいとき、像の次元が下がります）", rows.min(n)),
        (true, [_, _]) => match zeros::determinant(n, items, &first, row.params) {
            Some(p) => {
                let z = zeros::zeros(&p, &first);
                let formula = format!("det {label} {}", zeros::equated(&p, &first));
                z.map_or_else(|| formula.clone(), |z| format!("{formula}。{}", zeros::told(&z, &format!("det {label}"), &first)))
            }
            None => format!("det {label} は {} の多項式として展開できないので、退化する条件を式では表せません", first.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join(", ")),
        },
        _ => "混ぜる割合をスライダー 2 つ（uA + vB の u, v）にすると、退化する (u, v) をすべて求められます".into(),
    });
    if !row.draw {
        return out;
    }
    if rows > 3 || (rows == 3 && row.flat) {
        out.note(format!("像は {rows} 次元の中にあるので{}", if rows == 3 { "、3D 表示にすると描けます" } else { "描けません" }));
        return out;
    }

    let at = |v: &[f64]| -> P3 { if v.is_empty() || v.iter().any(|x| !x.is_finite()) { BREAK } else { row.place(v) } };
    let origin = row.place(&[0.0; 3]);
    let line: Vec<P3> = outline(m).iter().map(|v| at(v)).collect();
    let flipped = det.is_some_and(|d| d < 0.0);
    let tone = if flipped { FLIPPED } else { 0 };
    if rows <= 2 {
        let fan: Vec<P3> = line.windows(2).filter(|w| w.iter().all(|q| q[0].is_finite())).flat_map(|w| [origin, w[0], w[1]]).collect();
        out.fill(Layer::new(Role::Aux, &fan).tone(tone));
    }
    if square && n == 2 {
        out.line(Layer::new(Role::Aux, &circle().map(|(c, s)| at(&[c, s])).collect::<Vec<_>>()).tone(7).named("単位円"));
    }
    out.line(Layer::new(Role::Main, &line).tone(tone).named("像"));
    // 基底の行き先（列）。3 本まで
    if n <= 3 {
        for (k, tone) in COLUMN.iter().enumerate().take(n) {
            let to: Vec<f64> = (0..rows).map(|i| m.at(i, k)).collect();
            if to.iter().any(|x| x.abs() > 1e-12) {
                out.arrows.push(Arrow { role: Role::Main, tone: *tone, from: origin, to: at(&to), tag: format!("{label}e{}", ["₁", "₂", "₃"][k]) });
            }
        }
    }
    // 入力と出力を同じ平面（空間）に重ねられるときだけ、核の向きを描く
    // （つぶれていない間も、空の層を置く。凡例の数が変わって、下の行が揺れないように）
    if square {
        let mut ends = Vec::new();
        if let [v] = basis.as_slice() {
            let size = v.iter().map(|x| x * x).sum::<f64>().sqrt();
            let end = |s: f64| v.iter().map(|x| s * x / size).collect::<Vec<f64>>();
            ends.extend([at(&end(-1.0)), at(&end(1.0))]);
            out.labels.push(Label { at: at(&end(1.0)), text: "0 へ".into(), role: Role::Result });
        }
        out.line(Layer::new(Role::Result, &ends).tone(KERNEL).named("0 になる直径（核）"));
    }
    out
}
