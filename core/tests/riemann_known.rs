//! リーマン面の不具合（GitHub の issue の番号つき。まだ直していないものは `#[ignore]`、直したら外して回帰テストにする）と、
//! 同じ種類か確かめて再現しなかったものの回帰テスト。

use graph_core::branch::{enumerate, riemann_mesh, RiemannMesh, DEFAULT_LOG_SHEETS};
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
    chi_and_boundaries_of(&m)
}

fn chi_and_boundaries_of(m: &RiemannMesh) -> (i64, usize) {
    let mut pts = Vec::with_capacity(m.w.len() * 4);
    for (v, w) in m.w.iter().enumerate() {
        let z = m.node_z[m.vnode[v] as usize];
        pts.extend([z.re, z.im, w.re, w.im]);
    }
    let comps = measure(&pts, 4, &m.tris, &[], 0.0, &|_| false).components;
    (comps.iter().map(|c| c.chi).sum(), comps.iter().map(|c| c.boundaries).sum())
}

/// #256（直した。R5）: 値に掛かる極がマスの内側にあると、枝の対応を黙って取り違えていた（R2 で見つけた）。
/// $\sqrt{z^2-1}/(z-2)$: 2 枚・分岐点 ±1 で円板 2 枚をつないだ面は $\chi = 2 - 2 = 0$、極 $z = 2$ が各枚の穴になって $-2$。
/// 極が格子の頂点に乗る 1 辺 150 では正しく、1 辺 64 では $\chi = -4$（つまんだ頂点 2 つ）だった。
/// 直し方: 2 つ以上の値が一緒に発散する極をニュートン法で探し、周り（マスの対角線の 0.9 倍）の格子の点を穴にする
#[test]
fn pole_inside_a_cell() {
    let src = "sqrt(z^2 - 1)/(z - 2)";
    for n in [64, 75, 96, 150] {
        assert_eq!(chi_and_boundaries(src, n).0, -2, "{src} 1 辺 {n}");
    }
    // 極の位置（マスの内側・辺のすぐ近く・頂点のすぐ近く）と重さ（2 位の極）を変えても同じ。
    // $\tan z \sqrt z$: 分岐点 0 で円板 1 枚（$\chi = 1$）、極 $\pm\pi/2$ ごとに 2 枚の穴で $1 - 4 = -3$
    for (src, want) in [
        ("sqrt(z^2 - 1)/(z - (0.123 + 0.456 i))", (-2, 4)),
        ("sqrt(z^2 - 1)/(z - (2 + 0.0001 i))", (-2, 4)),
        ("sqrt(z^2 - 1)/(z - (2.0471 + 0.0002 i))", (-2, 4)),
        ("sqrt(z^2 - 1)/(z - 2)^2", (-2, 4)),
        ("tan(z)*sqrt(z)", (-3, 5)),
    ] {
        for n in [60, 64, 75, 96, 128] {
            assert_eq!(chi_and_boundaries(src, n), want, "{src} 1 辺 {n}");
        }
    }
}

/// #256 と同じ種類か確かめた（再現しなかったので回帰テスト。2026-12-10）: 方程式で書いたリーマン面（R4）で、係数の極がマスの内側。
/// R4 の作業者が「$w^2 = 1/(z - c)$ の係数の極は取り違えるかもしれない」と見込んだが、どの位置・格子でも正しかった。
/// 期待: $w^2 = 1/(z - c)$ と $w^3 = 1/(z - c)$ は $c$ が分岐点で極（枝がつながった円環 $\chi = 0$・縁 2）。
/// $w^2 = (z + 1)/(z - c)$ は分岐点 $-1$ と $c$（$c$ は穴）で $\chi = 2 - 2 - 1 = -1$・縁 3（外の円で 2 枚は入れ替わらない）
#[test]
fn equation_coefficient_pole_inside_a_cell() {
    for (src, want) in [
        ("w^2 - 1/(z - (0.123 + 0.456 i))", (0, 2)),
        ("w^2 - 1/(z - 2)", (0, 2)),
        ("w^2 - 1/(z - (1.01 - 0.77 i))", (0, 2)),
        ("w^2 - (z + 1)/(z - (0.5 + 0.3 i))", (-1, 3)),
        ("w^3 - 1/(z - (0.2 + 0.1 i))", (0, 2)),
    ] {
        for n in [60, 64, 75, 96, 128, 150] {
            let a = graph_core::branch::Algebraic::new(&parse(src).unwrap(), "z", "w", &Params::new(), &DOM).unwrap();
            let m = riemann_mesh(&a, DOM, n, true).unwrap();
            assert_eq!(chi_and_boundaries_of(&m), want, "{src} 1 辺 {n}");
        }
    }
}
