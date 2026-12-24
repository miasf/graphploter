//! 式だけを貼った行（文書 33 の TI12）で、範囲の欄・新しい行の印によって読みが変わっていた所のテスト。答えは手計算。
//! 画面の側の読み（範囲つきの曲線・初期値の並び・y(x)）は `web/src/lib/latexPasted.test.ts`
#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::eval_constant;
use graph_core::expand::{install, Defs};
use sets::Sets;
use std::f64::consts::PI;

fn value(src: &str, defs: &str) -> Result<f64, String> {
    let _d = install(Defs::parse(defs, &Default::default()));
    eval_constant(src)
}

#[track_caller]
fn close(src: &str, defs: &str, want: f64) {
    let got = value(src, defs).unwrap_or_else(|e| panic!("{src}: {e}"));
    assert!((got - want).abs() < 1e-6, "{src}: {got}（期待 {want}）");
}

fn new_row() -> Sets {
    Sets::new().set("line=true")
}

/// 端が点の `[A,B]` は、新しく打った行でも点の並び（保存した行と同じ読み）
#[test]
fn a_pair_of_points_is_a_list() {
    let defs = |s: Sets| s.def("A=(1,2)").def("Q=(3,1)").def("P(t)=(cos(t),sin(t))").slider("s", 0.5);
    for row in ["[A,Q]", "[P(s),P(2s)]", "[2A,A+Q]", "[A,P(s)]"] {
        let (new, saved) = (defs(new_row()).read(row).unwrap(), defs(Sets::new()).read(row).unwrap());
        assert_eq!(new, saved, "{row}");
        assert!(new.contains("点"), "{row}: {new}");
    }
    // 空間の点
    let k = new_row().solid().def("A=(1,2,0)").def("Q=(0,1,3)").read("[A,Q]").unwrap();
    assert!(k.contains("点"), "{k}");
}

/// 端が数なら、今までどおり区間
#[test]
fn numbers_are_still_an_interval() {
    let s = new_row().def("f(t)=t^(2)").slider("s", 2.0).slider("a", -1.0);
    for (row, lo, hi) in [("[a,3]", -1.0, 3.0), ("[f(1),f(s)]", 1.0, 4.0)] {
        let g = s.shape(row);
        assert!((g.solid - (hi - lo)).abs() < 1e-5, "{row}: {g:?}");
    }
}

/// 縁 ∂S の S を空間の曲面と別の行で決めても、画面からは平面の点 (x, y) で届く。値はグリーン・ストークスの定理から手計算
#[test]
fn edge_of_a_named_surface() {
    // 半径 2 の円板（z = 1）: ∮(−y, x, 0)·dr = 2 × 面積 = 8π
    let disk = "S=⦃(x,y,z)∣z=1,x^(2)+y^(2)<=4⦄";
    close("@intset((x,y),(x,y)∈∂(S); {vec},{d_r})((-y,x,0))", disk, 8.0 * PI);
    // 縁の長さ 4π
    close("@intset((x,y),(x,y)∈∂(S); {d_s})(1)", disk, 4.0 * PI);
    // 空間の点で書いた文と同じ
    let whole = value("@intset((x,y,z),(x,y,z)∈∂(S); {vec},{d_r})((-y,x,z))", disk).unwrap();
    close("@intset((x,y),(x,y)∈∂(S); {vec},{d_r})((-y,x,z))", disk, whole);
    // 名前を替えた下半球: 縁は z = 0 の単位円
    close("@intset((x,y),(x,y)∈∂(M); {d_s})(1)", "M=⦃(x,y,z)∣x^(2)+y^(2)+z^(2)=1,z<=0⦄", 2.0 * PI);
}

/// 平面の領域の境界は変わらない
#[test]
fn edge_of_a_plane_region_is_unchanged() {
    close("@intset((x,y),(x,y)∈∂(D); {vec},{d_r})((-y,x))", "D=⦃(x,y)∣x^(2)+y^(2)<=9⦄", 18.0 * PI);
    close("@intset((x,y),(x,y)∈∂(R); {d_s})(1)", "R=⦃(x,y)∣0<=x<=3,0<=y<=1⦄", 8.0);
}

/// 決めていない領域の境界は、決め方を言う（前は「偏微分は ∂/∂x の形で」だけ）
#[test]
fn undefined_region_says_how_to_define_it() {
    let e = value("@intset((x,y),(x,y)∈∂(D); {vec},{d_r})((-y,x))", "").unwrap_err();
    assert!(e.contains("集合 D が決まっていません") && e.contains("D: x^2 + y^2 ≤ 1"), "{e}");
    let e = value("@intset((x,y),(x,y)∈∂(x+1); {vec},{d_r})((-y,x))", "").unwrap_err();
    assert!(!e.contains("決まっていません"), "{e}");
}

/// 上半平面の点を、模型を選ばずに書いた行
#[test]
fn points_of_the_half_plane_name_the_model() {
    let e = Sets::new().read("@hline((2,3),(1,1))").unwrap_err();
    assert!(e.contains("|p| < 1") && e.contains("「上半平面」"), "{e}");
    let e = Sets::new().read("@hline((2,-3),(1,-1))").unwrap_err();
    assert!(e.contains("|p| < 1") && !e.contains("上半平面"), "{e}");
}
