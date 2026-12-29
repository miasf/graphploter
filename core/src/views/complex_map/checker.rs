//! 市松模様を写す: 入力の平面の、幅 $s$ の市松の枡を像へ。
//!
//! - 表のまま写った枡と、裏返った枡を別の色に。濃い枡・薄い枡は、入力の市松と同じ
//! - 枡の角の印は、写した先の平面で測った角（$f_z$・$f_{\bar z}$ から）で作る。直角なら四角い印、直角でなければ注意の色
//! - 投影で傾いて見えるゆがみと取り違えないように、写す前の市松の線も同じ変換で薄く描き、角度は図の向きに依らない数で言う

use super::super::image_pane::PlaneMap;
use super::super::map_checks::{self, wirtinger, Sheet};
use super::{complex, figure, knobs, put_all, round, setting, Plane, Row, P};
use crate::scene::{Layer, Role, Scene};
use std::collections::BTreeSet;

/// 説明の行の数
pub const NOTES: usize = 5;
const NONE: P = [f64::NAN; 2];

/// 凸な多角形を、座標 `k` が `[a, b]` の帯で切る
fn band(poly: &[P], k: usize, a: f64, b: f64) -> Vec<P> {
    let cut = |poly: &[P], at: f64, side: f64| -> Vec<P> {
        let mut out: Vec<P> = Vec::with_capacity(poly.len() + 1);
        for (i, p) in poly.iter().enumerate() {
            let q = poly[(i + 1) % poly.len()];
            let (d, e) = (side * (p[k] - at), side * (q[k] - at));
            if d >= 0.0 {
                out.push(*p);
            }
            if d > 0.0 && e < 0.0 || d < 0.0 && e > 0.0 {
                // となりの枡・三角形と同じ点になるように、端の順に依らずに計算する
                let (u, v) = if (p[0], p[1]) <= (q[0], q[1]) { (*p, q) } else { (q, *p) };
                let t = (at - u[k]) / (v[k] - u[k]);
                let mut m = [u[0] + t * (v[0] - u[0]), u[1] + t * (v[1] - u[1])];
                m[k] = at;
                out.push(m);
            }
        }
        out
    };
    let first = cut(poly, a, 1.0);
    if first.len() < 3 { Vec::new() } else { cut(&first, b, -1.0) }
}

/// 三角形の並びを、市松の枡で分ける [濃い枡, 薄い枡]
fn boards(cells: &[[P; 3]], s: f64) -> [Vec<[P; 3]>; 2] {
    let mut out = [Vec::new(), Vec::new()];
    for t in cells {
        let span = |k: usize| {
            let (a, b) = (t[0][k].min(t[1][k]).min(t[2][k]), t[0][k].max(t[1][k]).max(t[2][k]));
            ((a / s).floor() as i64, (b / s).ceil() as i64)
        };
        let ((i0, i1), (j0, j1)) = (span(0), span(1));
        for i in i0..i1 {
            let column = band(t, 0, i as f64 * s, (i + 1) as f64 * s);
            if column.len() < 3 {
                continue;
            }
            for j in j0..j1 {
                let p = band(&column, 1, j as f64 * s, (j + 1) as f64 * s);
                for k in 2..p.len() {
                    out[(i + j).rem_euclid(2) as usize].push([p[0], p[k - 1], p[k]]);
                }
            }
        }
    }
    out
}

fn inside(cells: &[[P; 3]], q: P) -> bool {
    let turn = |a: P, b: P| (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]);
    cells.iter().any(|t| {
        let d = [turn(t[0], t[1]), turn(t[1], t[2]), turn(t[2], t[0])];
        d.iter().all(|v| *v >= 0.0) || d.iter().all(|v| *v <= 0.0)
    })
}

pub fn scene(row: &Row, map: &PlaneMap, set: &str) -> Result<Scene, String> {
    let view = [row.view[0], row.view[1], row.view[2], row.view[3]];
    // 関数の行では、見えている範囲の真ん中から右上の正方形（真ん中を囲むと、z² でも像が 2 重になって模様が読めない）
    let side = round(0.15 * super::width(row));
    let corner = [0.5 * (view[0] + view[1]), 0.5 * (view[2] + view[3])];
    let square = [corner[0], corner[0] + side, corner[1], corner[1] + side];
    let region = super::with_row(row, row.source, |r| {
        let text = if set.is_empty() { String::new() } else { map_checks::measures::set_text(set) };
        let area = if set.is_empty() { square } else { map_checks::measures::bounds(r, &text).map_or(view, |b| map_checks::roomy(&b)) };
        map_checks::region(r, "", &text, &area)
    })?;
    let size = map_checks::diagonal(&region.cells.iter().flatten().copied().collect::<Vec<_>>());
    if !(size > 0.0) {
        return Err("領域に面積がありません".into());
    }
    let s = setting(row, "cms", round(size / 12.0));
    if !(s > 0.0) {
        return Err("枡の幅は、正の数にしてください".into());
    }
    if (size / s).powi(2) > 4e5 {
        return Err("枡が細かすぎて、1 つが画素より小さくなります。幅を大きくしてください".into());
    }
    let mut out = Scene::new(if set.is_empty() { format!("市松模様を写した先（元は {} ≤ Re z ≤ {}・{} ≤ Im z ≤ {}）", figure(square[0], 0.0), figure(square[1], 0.0), figure(square[2], 0.0), figure(square[3], 0.0)) } else { "市松模様を写した先".into() });
    out.knobs = knobs(&[("cms", s)]);
    // 濃い枡と薄い枡を、表と裏に分ける
    let (mut front, mut back, mut lost) = (0.0, 0.0, false);
    let names = ["表のまま・濃い枡", "表のまま・薄い枡", "裏返し・濃い枡", "裏返し・薄い枡"];
    let mut fills: [Vec<P>; 4] = Default::default();
    for (dark, list) in boards(&region.cells, s).into_iter().enumerate() {
        let Some(sheet) = Sheet::whole_or_within(map, &list, &view) else { continue };
        lost |= !sheet.sure;
        let pairs = sheet.pairs();
        // 表か裏かは、三角形の真ん中の行列式の符号で（つぶれかけた三角形の向きは、丸めで決まってしまう）
        let mid: Vec<P> = pairs.iter().map(|(t, _)| [0, 1].map(|j| (t[0][j] + t[1][j] + t[2][j]) / 3.0)).collect();
        let det: Vec<f64> = map.bend(&mid).iter().map(|b| b.det()).collect();
        let tiny = sheet.tiny();
        for ((from, to), det) in pairs.into_iter().zip(det) {
            let a = area(&from);
            let flip = det < -tiny;
            if area(&to) == 0.0 {
                continue;
            }
            *(if flip { &mut back } else { &mut front }) += a.abs();
            fills[2 * usize::from(flip) + dark].extend(to);
        }
    }
    // 濃い枡は 2 回重ねて濃くする代わりに、役目で濃さを分ける
    for (k, list) in fills.iter().enumerate().filter(|f| !f.1.is_empty()) {
        let (role, tone) = ([Role::Result, Role::Aux][k % 2], [2, 4][k / 2]);
        out.fill(Layer::new(role, &put_all(row, Plane::To, list)).tone(tone).named(names[k]));
    }
    // 写す前の市松の線（同じ投影で）
    let mut lines: Vec<P> = Vec::new();
    let grid = |k: usize| -> BTreeSet<i64> {
        let list = region.cells.iter().flatten().map(|p| p[k]);
        let (a, b) = list.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
        ((a / s).ceil() as i64..=(b / s).floor() as i64).collect()
    };
    let (xs, ys) = (grid(0), grid(1));
    for k in 0..2 {
        for i in if k == 0 { &xs } else { &ys } {
            let at = *i as f64 * s;
            // 線が三角形を通る区間をつなぐ
            let mut runs: Vec<(f64, f64)> = region.cells.iter().filter_map(|t| across(t, k, at)).collect();
            runs.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut joined: Vec<(f64, f64)> = Vec::new();
            for r in runs {
                match joined.last_mut() {
                    Some(l) if r.0 <= l.1 + 1e-9 * size => l.1 = l.1.max(r.1),
                    _ => joined.push(r),
                }
            }
            for (a, b) in joined {
                lines.extend([a, b].map(|v| if k == 0 { [at, v] } else { [v, at] }));
                lines.push(NONE);
            }
        }
    }
    out.line(Layer::new(Role::Faint, &put_all(row, Plane::From, &lines)).tone(1).named("写す前の市松の線"));

    // 枡の角
    let corners: Vec<P> = xs.iter().flat_map(|i| ys.iter().map(move |j| [*i as f64 * s, *j as f64 * s])).filter(|q| inside(&region.cells, *q)).collect();
    let (to, bend) = (map.at(&corners), map.bend(&corners));
    let top = bend.iter().map(|b| b.axes()[0]).filter(|v| v.is_finite()).fold(0.0, f64::max);
    let (mut right, mut bent) = (Vec::new(), Vec::new());
    let (mut low, mut high, mut known) = (f64::INFINITY, 0.0f64, 0);
    let mut dull: Vec<P> = Vec::new();
    for ((z, w), b) in corners.iter().zip(&to).zip(&bend) {
        let (p, q) = (b.apply([1.0, 0.0]), b.apply([0.0, 1.0]));
        let (m, n) = (p[0].hypot(p[1]), q[0].hypot(q[1]));
        if !(b.finite() && w[0].is_finite() && w[1].is_finite()) || m.min(n) <= 1e-12 * top {
            dull.push(*z);
            continue;
        }
        let angle = (p[0] * q[1] - p[1] * q[0]).abs().atan2(p[0] * q[0] + p[1] * q[1]).to_degrees();
        (low, high, known) = (low.min(angle), high.max(angle), known + 1);
        let r = 0.22 * s;
        let mark = [
            [w[0] + r * p[0], w[1] + r * p[1]],
            [w[0] + r * (p[0] + q[0]), w[1] + r * (p[1] + q[1])],
            [w[0] + r * q[0], w[1] + r * q[1]],
            NONE,
        ];
        if (angle - 90.0).abs() <= 1e-6 { &mut right } else { &mut bent }.extend(mark);
    }
    for (list, role, name) in [(right, Role::Main, "直角のままの角"), (bent, Role::Warn, "直角でなくなった角")] {
        if !list.is_empty() {
            out.line(Layer::new(role, &put_all(row, Plane::To, &list)).named(name));
        }
    }
    let part = if region.cut && !set.is_empty() { "（領域の、見えている範囲の中）" } else { "" };
    let corner = if known == 0 {
        format!("枡の角: 角の測れる所がありません{part}")
    } else if (low - 90.0).abs().max((high - 90.0).abs()) <= 1e-6 {
        format!("枡の角 {known} 個は、写した先でもどれも 90°{part}")
    } else {
        format!("枡の角 {known} 個は、写した先で {}°〜{}°{part}。直角は保ちません", figure(low, 0.0), figure(high, 0.0))
    };
    let whole = front + back;
    let percent = |v: f64| format!("{}%", figure(100.0 * v / whole, 0.0));
    let sides = if whole == 0.0 {
        "表と裏: 像に面積がありません（線か点につぶれます）".to_string()
    } else if back == 0.0 {
        "表と裏: どの枡も表のまま（向きを保つ）".into()
    } else if front == 0.0 {
        "表と裏: どの枡も裏返し（向きが逆になる）".into()
    } else {
        format!("表と裏: 元の面積の {} が表のまま、{} が裏返し", percent(front), percent(back))
    };
    let broken = match &dull[..] {
        [] => "角が決まらない所（つぶれて長さ 0 になる辺があるか、値が無い）: 枡の角にはありません".to_string(),
        [z] => format!("角が決まらない所: z = {}（辺がつぶれて長さ 0 になるか、値が無い）", complex(*z)),
        [z, ..] => format!("角が決まらない所: z = {} など、枡の角の {} 個（辺がつぶれて長さ 0 になるか、値が無い）", complex(*z), dull.len()),
    };
    let largest = bend
        .iter()
        .filter(|b| b.finite())
        .map(|b| wirtinger(b))
        .map(|(z, bar)| (z[0].hypot(z[1]), bar[0].hypot(bar[1])))
        .filter(|(z, bar)| z.max(*bar) > 1e-12 * top)
        .map(|(z, bar)| z.min(bar) / z.max(bar))
        .fold(0.0, f64::max);
    let round_ = if known == 0 {
        "小さな枡の形: 決められません".to_string()
    } else if largest <= 1e-12 {
        "小さな枡の形: 調べた角ではどこでも、正方形のまま大きさと向きだけが変わります（等角）".into()
    } else {
        format!("小さな枡の形: 正方形のままではありません（いちばんゆがむ角で、縦横の伸びの比 {}）", {
            let v = (1.0 + largest) / (1.0 - largest);
            if v.is_finite() && v < 1e12 { figure(v, 0.0) } else { "∞（つぶれる）".into() }
        })
    };
    let caution = if lost { "値の無い所のまわりは、描ききれていません。" } else { "" };
    out.notes = vec![
        corner,
        sides,
        round_,
        broken,
        format!("{caution}角度は写した先の平面で測った数です。図を傾けたときのゆがみは、薄い線（写す前の市松）も同じだけゆがむので見分けられます"),
    ];
    debug_assert_eq!(out.notes.len(), NOTES);
    Ok(out)
}

fn area(t: &[P; 3]) -> f64 {
    0.5 * ((t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[1][1] - t[0][1]) * (t[2][0] - t[0][0]))
}

/// 直線「座標 k = at」が三角形を通る区間（もう 1 つの座標）
fn across(t: &[P; 3], k: usize, at: f64) -> Option<(f64, f64)> {
    let mut hit: Vec<f64> = Vec::new();
    for i in 0..3 {
        let (p, q) = (t[i], t[(i + 1) % 3]);
        if p[k] == at {
            hit.push(p[1 - k]);
        }
        if (p[k] < at) != (q[k] < at) && p[k] != at && q[k] != at {
            hit.push(p[1 - k] + (q[1 - k] - p[1 - k]) * (at - p[k]) / (q[k] - p[k]));
        }
    }
    let (a, b) = hit.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
    (a < b).then_some((a, b))
}
