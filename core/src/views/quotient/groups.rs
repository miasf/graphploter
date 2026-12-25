//! 有限集合の商の図（文書 42 の ST7）: 類ごとに色を変え、⚙ `lay` で 2 つの見せ方。
//!
//! - `line`: 元の場所のまま（数直線の点・平面の点。文書 36 の RG4 の図）。同じ類の隣どうしを弧でつなぐ
//! - `group`: 類ごとに円で囲んで並べる。元が数でない（文字の元の）集合は、数直線に意味が無いので、こちらが初め
//!
//! 点を押すと `pick` に元の番号が入り、**その元と関係のある元だけ**に線が出る。札には、その元の全部を書く。
//! 押す前後で、点・囲み・字の場所と、行の下の注は変わらない

use super::super::Row;
use super::finite::Parted;
use super::COLORS;
use crate::scene::{Label, Layer, Role, Scene, BREAK, P3};

/// 図に字を書く要素の数・弧と囲みを分ける数
const LETTERED: usize = 60;
const ARC: usize = 24;
const RIM: usize = 48;
/// 押した点の札に並べる元の数
const TIED: usize = 12;
/// 囲みの中の、点の間
const GAP: f64 = 1.1;

/// 図の中の場所
struct Laid {
    at: Vec<[f64; 2]>,
    /// 囲み（中心と半径）
    rims: Vec<([f64; 2], f64)>,
}

/// 文字の元の集合か
fn lettered(p: &Parted) -> bool {
    p.at.iter().flatten().any(|v| crate::generic::atoms::name_of(*v).is_some())
}

/// 類ごとに囲んで並べる。囲みの大きさをそろえ、横に長い格子に置く
fn grouped(p: &Parted, count: usize) -> Laid {
    let own: Vec<Vec<usize>> = (0..count).map(|k| (0..p.class.len()).filter(|&i| p.class[i] == k).collect()).collect();
    let most = own.iter().map(Vec::len).max().unwrap_or(1);
    // 1 つなら真ん中、2 つからは輪の上（輪の上の隣どうしの間が GAP）
    let ring = |m: usize| if m < 2 { 0.0 } else { 0.5 * GAP / (std::f64::consts::PI / m as f64).sin() };
    let radius = ring(most) + 0.65;
    let across = ((count as f64).sqrt() * 1.4).ceil().max(1.0) as usize;
    let across = if count <= 4 { count.max(1) } else { across };
    let down = count.div_ceil(across);
    let step = 2.0 * radius + 0.5;
    let mut at = vec![[0.0; 2]; p.class.len()];
    let mut rims = Vec::new();
    for (k, list) in own.iter().enumerate() {
        let (row, col) = (k / across, k % across);
        let wide = if row + 1 == down { count - row * across } else { across };
        let c = [step * (col as f64 - 0.5 * (wide as f64 - 1.0)), step * (0.5 * (down as f64 - 1.0) - row as f64)];
        rims.push((c, radius));
        let r = ring(list.len());
        for (j, &i) in list.iter().enumerate() {
            // 2 つなら横に、3 つからは上から
            let turn = if list.len() == 2 { std::f64::consts::PI } else { 0.5 * std::f64::consts::PI };
            let t = turn - std::f64::consts::TAU * j as f64 / list.len() as f64;
            at[i] = [c[0] + r * t.cos(), c[1] + r * t.sin()];
        }
    }
    Laid { at, rims }
}

/// 弧（数直線の上の 2 点の間）
fn arc(out: &mut Vec<P3>, row: &Row, a: f64, b: f64, side: f64, most: f64) {
    let high = side * (0.5 * (b - a).abs()).min(most);
    out.extend((0..=ARC).map(|j| {
        let t = std::f64::consts::PI * j as f64 / ARC as f64;
        row.place(&[0.5 * (a + b) - 0.5 * (b - a) * t.cos(), high * t.sin()])
    }));
    out.push(BREAK);
}

pub(super) fn draw(row: &Row, p: &Parted, sign: &str, scene: &mut Scene) {
    let n = p.class.len();
    let count = p.class.iter().max().map_or(0, |k| k + 1);
    if n == 0 {
        return;
    }
    let line = p.at.iter().all(|a| a.len() == 1);
    let own_place = match row.settings.text("lay") {
        Some("line") => true,
        Some("group") => false,
        _ => !lettered(p),
    };
    let laid = if own_place { Laid { at: p.at.iter().map(|a| [a[0], a.get(1).copied().unwrap_or(0.0)]).collect(), rims: Vec::new() } } else { grouped(p, count) };
    let width = (row.view[1] - row.view[0]).abs();
    let place = |q: [f64; 2]| -> P3 { row.place(&q) };
    let spot = |i: usize| -> P3 { if own_place { row.place(&p.at[i]) } else { place(laid.at[i]) } };
    let tone = |k: usize| (k as i128 % COLORS) as u8;
    let picked = Some(row.settings.number("pick", -1.0)).filter(|v| *v >= 0.0 && v.fract() == 0.0 && *v < n as f64).map(|v| v as usize);
    for (k, (c, r)) in laid.rims.iter().enumerate() {
        let rim: Vec<P3> = (0..=RIM).map(|j| (std::f64::consts::TAU * j as f64 / RIM as f64).sin_cos()).map(|(s, x)| place([c[0] + r * x, c[1] + r * s])).collect();
        scene.line(Layer::new(Role::Main, &rim).tone(tone(k)));
    }
    let tags: Vec<String> = (0..n)
        .map(|i| {
            let own: Vec<&str> = (0..n).filter(|&j| p.class[j] == p.class[i]).map(|j| p.shown[j].as_str()).collect();
            format!("{} {sign} {}{}", p.shown[i], own[..own.len().min(TIED)].join(", "), if own.len() > TIED { ", …" } else { "" })
        })
        .collect();
    for k in 0..count {
        let own: Vec<usize> = (0..n).filter(|&i| p.class[i] == k).collect();
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let mut join: Vec<P3> = Vec::new();
        // 押した元があれば、その元から関係のある元へ。無ければ、元の場所の図だけ、隣どうしをつなぐ
        let ties: Vec<(usize, usize)> = match picked {
            Some(i) if p.class[i] == k => own.iter().filter(|&&j| j != i).map(|&j| (i, j)).collect(),
            Some(_) => Vec::new(),
            None if own_place => own.windows(2).map(|w| (w[0], w[1])).collect(),
            None => Vec::new(),
        };
        for (i, j) in ties {
            if own_place && line {
                arc(&mut join, row, laid.at[i][0], laid.at[j][0], side, 0.2 * width);
            } else {
                join.extend([spot(i), spot(j), BREAK]);
            }
        }
        if !join.is_empty() {
            scene.line(Layer::new(Role::Aux, &join).tone(tone(k)));
        }
        // どの層も全部の元を持つ（ほかの類の元は値なし）ので、押した点の番号が元の番号になる
        let dots: Vec<P3> = (0..n).map(|i| if p.class[i] == k { spot(i) } else { BREAK }).collect();
        scene.point(Layer { pieces: (0..n as u32).collect(), tags: tags.clone(), pick: "pick".into(), ..Layer::new(Role::Main, &dots).tone(tone(k)).named(&format!("類 {}", k + 1)) });
    }
    if n <= LETTERED {
        for (i, k) in p.class.iter().enumerate() {
            let at = if !own_place {
                // 囲みの外の線に当たらないよう、点のすぐ上
                place([laid.at[i][0], laid.at[i][1] + 0.32])
            } else if line {
                // 弧の無い側に字を置く
                row.place(&[laid.at[i][0], if k % 2 == 0 { -0.03 * width } else { 0.03 * width }])
            } else {
                let mut q = p.at[i].clone();
                q[1] += 0.03 * width;
                row.place(&q)
            };
            scene.labels.push(Label { at, text: p.shown[i].clone(), role: Role::Main });
        }
    }
    // 押す前後で行の高さが変わらないよう、注はいつも同じ文（関係のある元は、押した点の札に出る）
    scene.note(format!("点を押すと、その元と関係 {sign} のある元だけに線が出ます"));
}
