//! 面を不等式で切り取るとき、三角形の内側だけに入る小さい穴・島を落とさない（`hidden_cuts.rs`）。
//! 頂点の符号だけを見ると、格子の間（±3 を 150 マスで 0.04）に入る穴は埋まり、島は消えていた

use graph_core::{plot, MeshResult};
use std::f64::consts::PI;

const BOX: [f64; 6] = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];

fn solid(src: &str) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    plot(
        src, &BOX, 150, 80, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0,
        false, false, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

type P = [f64; 3];

fn triangles(m: &MeshResult) -> Vec<[P; 3]> {
    let p = m.positions();
    m.indices().chunks_exact(3).map(|t| [0, 1, 2].map(|k| [0, 1, 2].map(|c| p[3 * t[k] as usize + c] as f64))).collect()
}

/// xy 平面へ落とした面積（`near` の点を重心に持つ三角形だけ）
fn shadow(m: &MeshResult, near: impl Fn(P) -> bool) -> f64 {
    triangles(m)
        .iter()
        .filter(|t| near([0, 1, 2].map(|c| (t[0][c] + t[1][c] + t[2][c]) / 3.0)))
        .map(|[a, b, c]| 0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs())
        .sum()
}

fn close(got: f64, want: f64, rel: f64, what: &str) {
    assert!((got - want).abs() <= rel * want.abs(), "{what}: {got}（正しい値 {want}）");
}

/// 1 本だけの辺が、穴の縁と表示範囲の端にしか無い（割った所と隣の間にすき間が無い）
fn open_edges(m: &MeshResult) -> Vec<(P, P)> {
    let p = m.positions();
    // 同じ場所の頂点は 1 つに数える
    let key = |k: u32| [0, 1, 2].map(|c| (p[3 * k as usize + c] as f64 * 1e5).round() as i64);
    let mut count = std::collections::HashMap::new();
    for t in m.indices().chunks_exact(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (a, b) = (key(a), key(b));
            if a != b {
                *count.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
    }
    let back = |k: [i64; 3]| k.map(|v| v as f64 / 1e5);
    count.into_iter().filter(|(_, n)| *n == 1).map(|((a, b), _)| (back(a), back(b))).collect()
}

/// 平面・グラフ・球の小さい穴
#[test]
fn a_small_hole_is_cut_out() {
    let r = 0.014;
    for (x, y) in [(0.14, 0.14), (0.14, 0.1), (-1.013, 0.627)] {
        let hole = format!("(x-({x}))^2+(y-({y}))^2 >= {r}^2");
        for (surface, whole) in [("z = 0", 36.0), ("z = 0.2x+0.1y", 36.0)] {
            let m = solid(&format!("{surface}, {hole}"));
            close(whole - shadow(&m, |_| true), PI * r * r, 0.04, &format!("{surface} の穴 ({x}, {y})"));
            for (a, b) in open_edges(&m) {
                for q in [a, b] {
                    let edge = q[0].abs() > 2.9999 || q[1].abs() > 2.9999;
                    let rim = ((q[0] - x).hypot(q[1] - y) - r).abs() < 1e-3;
                    assert!(edge || rim, "{surface} ({x}, {y}): すき間 {a:?} {b:?}");
                }
            }
        }
    }
    let (all, cut) = (solid("x^2+y^2+z^2 = 1"), solid(&format!("x^2+y^2+z^2 = 1, (x-0.14)^2+(y-0.14)^2 >= {r}^2")));
    for up in [1.0, -1.0] {
        let side = |p: P| p[2] * up > 0.0;
        // 2 つのメッシュは格子が同じなので、差は穴だけ
        close(shadow(&all, side) - shadow(&cut, side), PI * r * r, 0.1, "球の穴");
    }
}

/// 大きい円板と小さい円板が離れてあるとき、小さいほうも残る（図形の周りだけで作り直す道では拾えない）
#[test]
fn a_small_island_next_to_a_large_one() {
    let r = 0.013;
    let m = solid(&format!("z = 0, ((x+1)^2+(y+1)^2-1)*((x-2.02)^2+(y-2.02)^2-{r}^2) <= 0"));
    let island = shadow(&m, |p| (p[0] - 2.02).hypot(p[1] - 2.02) < 0.2);
    close(island, PI * r * r, 0.04, "離れた小さい円板");
    close(shadow(&m, |p| p[0] < 0.5), PI, 0.01, "大きい円板");
}

/// たくさんの小さい穴
#[test]
fn many_small_holes() {
    let m = solid("z = 0, cos(5x)*cos(5y) <= 0.9997");
    // cos 5x cos 5y = 0.9997 の内側は、半径 √(2·0.0003)/5 のほぼ円。5x, 5y が π の倍数で、偶奇がそろう点（±15 に 9 × 9 のうち 41 個）
    let r2 = 2.0 * 0.0003 / 25.0;
    close(36.0 - shadow(&m, |_| true), 41.0 * PI * r2, 0.1, "穴の面積の合計");
}
