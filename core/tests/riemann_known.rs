//! リーマン面の、まだ直していない不具合（GitHub の issue の番号つき）。直したら `#[ignore]` を外す。

use graph_core::branch::{enumerate, riemann_mesh, DEFAULT_LOG_SHEETS};
use graph_core::eval::Params;
use graph_core::parser::parse;
use graph_core::topology::measure;

const DOM: [(f64, f64); 2] = [(-3.0, 3.0), (-3.0, 3.0)];

/// (χ の合計, 縁の合計)。頂点は 4 次元 (Re z, Im z, Re w, Im w)（`riemann.rs` と同じ測り方）
fn chi_and_boundaries(src: &str, n: usize) -> (i64, usize) {
    let z = parse("(x + i*y)").unwrap();
    let e = parse(src).unwrap().substitute(&|name| (name == "z").then(|| z.clone()));
    let br = enumerate(&e, &["x", "y"], &Params::new(), DEFAULT_LOG_SHEETS, &DOM).unwrap();
    let m = riemann_mesh(&br, DOM, n, true).unwrap();
    let mut pts = Vec::with_capacity(m.w.len() * 4);
    for (v, w) in m.w.iter().enumerate() {
        let z = m.node_z[m.vnode[v] as usize];
        pts.extend([z.re, z.im, w.re, w.im]);
    }
    let comps = measure(&pts, 4, &m.tris, &[], 0.0, &|_| false).components;
    (comps.iter().map(|c| c.chi).sum(), comps.iter().map(|c| c.boundaries).sum())
}

/// 値に掛かる極がマスの内側にあると、枝の対応を黙って取り違える（R2 で見つけた）。
/// $\sqrt{z^2-1}/(z-2)$: 2 枚・分岐点 ±1 で円板 2 枚をつないだ面は $\chi = 2 - 2 = 0$、極 $z = 2$ が各枚の穴になって $-2$。
/// 極が格子の頂点に乗る 1 辺 150 では正しく、1 辺 64 では $\chi = -4$（つまんだ頂点 2 つ）
#[test]
#[ignore = "#256: 極がマスの内側にあると枝の対応を取り違える"]
fn pole_inside_a_cell() {
    let src = "sqrt(z^2 - 1)/(z - 2)";
    for n in [64, 75, 96, 150] {
        assert_eq!(chi_and_boundaries(src, n).0, -2, "{src} 1 辺 {n}");
    }
}
