//! 2D の画素ごとの描き方（計画 12 章の G4）の画像の検査（`tools/gpu-g4/check.mjs`）用: 式ごとの GLSL を JSON にして標準出力に書く。
//!
//! ```text
//! cargo run --release --example gpu2d_fixture
//! ```
//!
//! 式は `x, y, z` の陰関数か、カンマで区切った不等式（連立）。等式は 左辺 − 右辺、`≤`・`<` は 左辺 − 右辺 ≤ 0、`≥`・`>` は 右辺 − 左辺 ≤ 0。
//! `AT` の式は、2D の切り口の平面の位置 c（uniform の `uPos`。文書 10 の SL1）を付けて描く（JSON の `pos`）。
//! `PLOTTED` の式は、画面と同じ計算エンジンの道（`graph_core::plot` の 2D 表示）で GLSL を作る（「または」の領域。#368）

use graph_core::eval::Program;
use graph_core::gpu2d::{scene, scene_affine};
use graph_core::parser::{parse_system, BinOp, Expr, Rel};

const CASES: &[&str] = &[
    "1/x = y",
    "floor(x) = y",
    "(x^2+y^2-1)^2 = 0",
    "sin(1/x) = y",
    "x^2+y^2 = 4",
    "x^2+y^2 <= 4",
    // 外部の塗り（uOutside。文書 11 の PT0）を確かめる単位円板
    "x^2+y^2 <= 1",
    "x^2+y^2 <= 9, y > x",
    "x^2+y^2 = 9, y >= 0",
    // 空集合（#139）と、対照の直線
    "x > 0, x <= 0",
    "x >= 0, x <= 0",
    "x^2+y^2 < 0",
    "y > x^2, y < x^2",
    "x > 0.3, x <= 0.3",
    // 定数倍しても同じ円（#169）
    "10^(-20)*(x^2+y^2-1) = 0",
    "10^20*(x^2+y^2-1) = 0",
    // 境目の画素をなめらかに塗る（#368: Windows の Chrome で、画素の判定がいつも「全部中」になり、境目の画素を全部塗っていた）
    "x^2+y^2 < 4",
    // 式の値が決まる所の端のすぐ内側（画素より近く）を通る曲線と、画素より細かい段のある曲線
    "sqrt(1-x^2-y^2) = 0.01",
    "sqrt(1-x^2-y^2) >= 0.01",
    "ln(x)+ln(y) = -3",
    "sqrt(y-x^2) = 0.05",
    "floor(100*x)/100+y = 0",
    // 端や跳びがあっても、解の無い式
    "sqrt(1-x^2-y^2) = -0.01",
    "floor(x) = 0.5",
    "floor(50*x)+floor(50*y) = 0.5",
    "1/x = 0",
    // 値が決まる所の端（y = 0）そのものが解（x ≥ 0 の側だけ）
    "abs(x)-sqrt(y) = x+y",
    "sqrt(x)+sqrt(y)+0.01 = 0",
    "x*ln(x) = 0",
];

/// 計算エンジンの道（`graph_core::plot` の 2D 表示）で作る領域（「または」を 1 本の不等式 min(min(+∞, g₁), …) ≤ 0 にまとめる。#368）。
/// GLSL は画面に送るものと同じ。1 次式は恒等（回転・断面なし）
const PLOTTED: &[&str] = &[
    "x^2+y^2<1∨(x-3)^2+y^2<1",
    "(1<x<2)∨(3<x<4)",
    "(x>0∧y>0)∨(x>0∧y<=0)",
    "x^2+y^2<1∨(x-3)^2+y^2<1∨(x+3)^2+y^2<1",
    "⦃(x,y)∣x^2+y^2<1⦄∪⦃(x,y)∣(x-3)^2+y^2<1⦄",
    "y<=sqrt(x)∨y>=2",
];

/// 2D の切り口の平面の位置 c を付けて描く式（GLSL は c によらず、c は uPos で渡す）
const AT: &[(&str, f64)] = &[("x^2+y^2+z^2 = 4", 1.0)];

/// 座標面で描く式（文書 10 の SL12）: (ラベル, 写像, 座標の名前, 画面の横・奥・縦の座標の番号, 式 F（F = 0）, 固定した座標の値)。
/// 画面の座標は座標系の座標、`pos` は固定した座標の値。1 次式は恒等（回転・断面なし）
const MAPPED: &[(&str, &str, &str, [u32; 3], &str, f64)] = &[
    ("球 r = 2（横 φ・奥 θ）の z = 1", "(r sin(theta) cos(phi), r sin(theta) sin(phi), r cos(theta))", "r,theta,phi", [2, 1, 0], "z-1", 2.0),
    ("円柱 r = 1（横 θ・奥 z）の z = x", "(r cos(theta), r sin(theta), z)", "r,theta,z", [1, 2, 0], "z-x", 1.0),
    ("トーラス a = 0.5（横 u・奥 v）の z = 0.25", "((2+a cos(v)) cos(u), (2+a cos(v)) sin(u), a sin(v))", "a,u,v", [1, 2, 0], "z-0.25", 0.5),
];

fn sub(a: &Expr, b: &Expr) -> Expr {
    Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()))
}

fn main() {
    let mut out = String::from("[\n");
    let all: Vec<(&str, f64)> = CASES.iter().map(|s| (*s, 0.0)).chain(AT.iter().copied()).collect();
    for (i, &(src, pos)) in all.iter().enumerate() {
        let mut eq = None;
        let mut cuts = Vec::new();
        let mut strict = Vec::new();
        for c in parse_system(src).unwrap_or_else(|e| panic!("{src}: {e:?}")) {
            let (a, b) = (&c.exprs[0], &c.exprs[1]);
            let compile = |e: &Expr| Program::compile(e, &["x", "y", "z"]).unwrap();
            match c.rels[0] {
                Rel::Eq => eq = Some(compile(&sub(a, b))),
                Rel::Le | Rel::Lt => {
                    cuts.push(compile(&sub(a, b)));
                    strict.push(c.rels[0] == Rel::Lt);
                }
                Rel::Ge | Rel::Gt => {
                    cuts.push(compile(&sub(b, a)));
                    strict.push(c.rels[0] == Rel::Gt);
                }
            }
        }
        // 式に畳み込んだ形（scene）と、画素の座標から式の座標への 1 次式を uniform で受け取る形（scene_affine。ここでは恒等）の両方
        let s = scene(eq.as_ref(), &cuts, &strict).unwrap_or_else(|e| panic!("{src}: {e}"));
        let t = scene_affine(eq.as_ref(), &cuts, &strict, 3, 0).unwrap_or_else(|e| panic!("{src}: {e}"));
        let src = if pos == 0.0 { src.to_string() } else { format!("{src}（z = {pos}）") };
        for (k, (label, g, affine)) in [(src.clone(), &s, false), (format!("{src}（1 次式）"), &t, true)].into_iter().enumerate() {
            out.push_str(&format!(
                "{{\"src\":{:?},\"glsl\":{:?},\"eq\":{},\"cuts\":{},\"lines\":{},\"affine\":{},\"pos\":{}}}{}\n",
                label,
                g.glsl,
                g.eq,
                g.cuts,
                g.lines,
                affine,
                pos,
                if i + 1 < all.len() || k == 0 { "," } else { "" }
            ));
        }
    }
    for (label, map, names, order, f, pos) in MAPPED {
        let m = graph_core::equation::compile_surface_map(map, names, order, &Default::default()).unwrap_or_else(|e| panic!("{label}: {e}"));
        let compile = |e: &Expr| Program::compile(e, &["x", "y", "z"]).unwrap();
        let g = graph_core::gpu2d::scene_mapped(&graph_core::equation::SurfaceGpu {
            map: m.exprs.clone().map(|e| compile(&e)),
            eqs: vec![compile(&graph_core::parser::parse(f).unwrap())],
            cuts: vec![],
            strict: vec![],
            params: vec![],
            dims: 3,
            value: false,
        })
        .unwrap_or_else(|e| panic!("{label}: {e}"));
        // 前の行の終わりに , を足す
        if out.ends_with("}\n") {
            out.truncate(out.len() - 1);
            out.push_str(",\n");
        }
        out.push_str(&format!(
            "{{\"src\":{:?},\"glsl\":{:?},\"eq\":{},\"cuts\":{},\"lines\":{},\"affine\":true,\"pos\":{}}}\n",
            label, g.glsl, g.eq, g.cuts, g.lines, pos
        ));
    }
    graph_core::mesh::set_fixed_timing(true);
    graph_core::definitions("");
    for src in PLOTTED {
        let m = graph_core::plot(
            src, &[-5.0, 5.0, -5.0, 5.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
            &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 1,
        )
        .unwrap_or_else(|_| panic!("{src} が描けない"));
        let glsl = m.gpu2d_glsl();
        assert!(!glsl.is_empty(), "{src}: GPU の描き方にならない（{}）", m.gpu_reason());
        let info = m.gpu2d_info();
        // 1 次式は恒等（横 x・奥 y・縦 uPos）か、式に畳み込んだ形（空）
        let affine = m.gpu2d_affine();
        assert!(affine.is_empty() || affine == [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0], "{src}: {affine:?}");
        if out.ends_with("}\n") {
            out.truncate(out.len() - 1);
            out.push_str(",\n");
        }
        out.push_str(&format!(
            "{{\"src\":{:?},\"glsl\":{:?},\"eq\":{},\"cuts\":{},\"lines\":{},\"affine\":{},\"pos\":0}}\n",
            src,
            glsl,
            info[0],
            info[1],
            info[2],
            !affine.is_empty()
        ));
    }
    out.push_str("]\n");
    print!("{out}");
}
