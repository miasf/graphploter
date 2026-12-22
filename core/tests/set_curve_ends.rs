//! 曲線の像の端の ○（文書 26 の SN11）。答えは手計算。
//!
//! 開いた端に近づく点が、像（和の行なら和の全体）のほかの所で取られていなければ ○。閉じた端・無限に延びる端には付かない。

#[path = "common/sets.rs"]
mod sets;

use sets::{same_points, Sets, P3};
use std::f64::consts::{PI, TAU};

const FINE: [u32; 3] = [60, 80, 200];

/// ○ の位置（2D と 3D の両方。平面の点は z = 0）
#[track_caller]
fn open(s: &Sets, row: &str, want: &[P3]) {
    for n in FINE {
        for (view, s) in [("2D", s.clone().fineness(n)), ("3D", s.clone().solid().fineness(n))] {
            let g = s.shape(row);
            let want: Vec<P3> = want.iter().map(|p| [p[0], p[1], if view == "2D" { 0.0 } else { p[2] }]).collect();
            assert!(same_points(&g.holes, &want), "{row}（{view}・細かさ {n}）: ○ {:?}（答えは {want:?}）", g.holes);
        }
    }
}

fn p(x: f64, y: f64) -> P3 {
    [x, y, 0.0]
}

// ---- 指示書の「テスト」の列 ----

#[test]
fn arcs_of_a_circle() {
    let s = Sets::new();
    open(&s, "⦃(cos(t),sin(t))∣0<t<π⦄", &[p(1.0, 0.0), p(-1.0, 0.0)]);
    open(&s, "⦃(cos(t),sin(t))∣0<=t<2π⦄", &[]);
    open(&s, "⦃(cos(t),sin(t))∣0<t<=2π⦄", &[]);
    open(&s, "⦃(cos(t),sin(t))∣0<t<2π⦄", &[p(1.0, 0.0)]);
    // ちょうど 1 周と、1 周を少しこえた所
    open(&s, "⦃(cos(t),sin(t))∣0<t<7⦄", &[]);
}

#[test]
fn polynomial_curves() {
    let s = Sets::new();
    open(&s, "⦃(t,t^2)∣0<t<=1⦄", &[p(0.0, 0.0)]);
    open(&s, "⦃(x,y)∣y=x^2,0<x<1⦄", &[p(0.0, 0.0), p(1.0, 1.0)]);
    open(&s, "⦃(t^2,t^3)∣-1<t<1⦄", &[p(1.0, 1.0), p(1.0, -1.0)]);
}

#[test]
fn figure_eight_passes_its_own_end() {
    let s = Sets::new();
    open(&s, "⦃(sin(t),sin(2t))∣0<t<π⦄", &[p(0.0, 0.0)]);
    open(&s, "⦃(sin(t),sin(2t))∣0<t<2π⦄", &[]);
}

#[test]
fn an_end_at_infinity_has_no_mark() {
    let s = Sets::new();
    open(&s, "⦃(1/t,t)∣0<t<1⦄", &[p(1.0, 1.0)]);
    open(&s, "⦃(t,1/t)∣t>0⦄", &[]);
    open(&s, "⦃(t,t^2)∣t∈ℝ⦄", &[]);
    open(&s, "⦃(t,2t)∣t>1⦄", &[p(1.0, 2.0)]);
}

#[test]
fn a_point_of_the_union_fills_an_end() {
    open(&Sets::new(), "⦃(t,0)∣0<t<1⦄∪⦃(0,0)⦄", &[p(1.0, 0.0)]);
}

#[test]
fn a_missing_value_on_the_way() {
    let s = Sets::new();
    open(&s, "⦃(t,(t^2-4)/(t-2))∣t∈ℝ⦄", &[p(2.0, 4.0)]);
    open(&s, "⦃(t,sin(t)/t)∣-3<=t<=3⦄", &[p(0.0, 1.0)]);
    // 左右の極限が違う: どちらの端も開いている
    open(&s, "⦃(t,atan(1/t))∣-1<=t<=1⦄", &[p(0.0, PI / 2.0), p(0.0, -PI / 2.0)]);
    open(&s, "⦃(t,1/(1+2^(1/t)))∣-1<=t<=1⦄", &[p(0.0, 0.0), p(0.0, 1.0)]);
    // 抜けた点をほかの部分がうめる
    open(&s, "⦃(t,(t^2-4)/(t-2))∣t∈ℝ⦄∪⦃(2,4)⦄", &[]);
    // ≠ で抜いた点
    open(&s, "⦃(t,t^2)∣-2<=t<=2,t≠1⦄", &[p(1.0, 1.0)]);
    open(&s, "⦃(x,y)∣y=x^2,x≠1⦄", &[p(1.0, 1.0)]);
}

#[test]
fn closures_keep_their_picture() {
    let s = Sets::new();
    for row in ["@cl(⦃(cos(t),sin(t))∣0<t<π⦄)", "@cl(⦃(t,t^2)∣0<t<=1⦄)"] {
        open(&s, row, &[]);
        assert!(!s.shape(row).marks.is_empty(), "{row}: 足す点が消えた");
    }
}

// ---- 性質と、自分で考えた例 ----

#[test]
fn closed_ends_have_no_mark() {
    let s = Sets::new();
    for (range, lo, hi) in sets::openings("0", "1") {
        let mut want = Vec::new();
        if lo {
            want.push(p(0.0, 1.0));
        }
        if hi {
            want.push(p(2.0, 2.0));
        }
        open(&s, &format!("⦃(2t,t^2+1)∣t∈{range}⦄"), &want);
        // 向きを逆にしたパラメータ: t = 1 − s
        let back = format!("{}0,1{}", if hi { '(' } else { '[' }, if lo { ')' } else { ']' });
        open(&s, &format!("⦃(2(1-s),(1-s)^2+1)∣s∈{back}⦄"), &want);
        // 線は端の開閉によらない
        let g = s.shape(&format!("⦃(2t,t^2+1)∣t∈{range}⦄"));
        let whole = s.shape("⦃(2t,t^2+1)∣t∈[0,1]⦄");
        assert!((g.solid - whole.solid).abs() < 1e-6 && same_points(&g.ends, &whole.ends), "{range}: {g:?}");
    }
}

#[test]
fn names_do_not_matter() {
    let s = Sets::new();
    s.names("⦃(cos($),sin($))∣0<$<π⦄", &["t", "s", "k", "a"]);
    s.names("⦃(sin($),sin(2*$))∣0<$<π⦄∪⦃($,1)∣0<$<1⦄", &["t", "s", "k"]);
    // 同じ名前のスライダー
    open(&s.clone().slider("t", 2.0), "⦃(t,t^2)∣0<t<=1⦄", &[p(0.0, 0.0)]);
}

#[test]
fn ways_of_writing() {
    let s = Sets::new();
    let want = [p(0.0, 0.0), p(1.0, 1.0)];
    for row in [
        "⦃(t,t^2)∣0<t<1⦄",
        "⦃(x,y)∣0<x<1,x^2=y⦄",
        "⦃(x,y)∣y-x^2=0,0<x,x<1⦄",
        "⦃(x,y)∣@exists(t∈(0,1)) x=t∧y=t^2⦄",
        "⦃(t,t^2)∣t^2<t⦄",
        "⦃(t,t^2)∣0<t<=1/2⦄∪⦃(t,t^2)∣1/2<=t<1⦄",
        "⦃(t,t^2)∣0<t<1/2⦄∪⦃(t,t^2)∣1/2<=t<1⦄",
    ] {
        open(&s, row, &want);
    }
    // 名前の定義
    open(&s.clone().def("C=⦃(t,t^2)∣0<t<1⦄"), "C", &want);
    open(&s.clone().def("C=⦃(t,t^2)∣0<t<1⦄"), "C∪⦃(1,1)⦄", &want[..1]);
}

#[test]
fn space_curves() {
    let s = Sets::new().half(7.0);
    let g = s.clone().solid().shape("⦃(cos(t),sin(t),t)∣0<t<2π⦄");
    assert!(same_points(&g.holes, &[[1.0, 0.0, 0.0], [1.0, 0.0, TAU]]), "{:?}", g.holes);
    let g = s.clone().solid().shape("⦃(cos(t),sin(t),t)∣0<=t<2π⦄∪⦃(1,0,2π)⦄");
    assert!(g.holes.is_empty(), "{:?}", g.holes);
    let g = s.clone().solid().shape("⦃(sin(t),sin(2t),0)∣0<t<π⦄∪⦃(0,0,t)∣0<t<1⦄");
    // 原点はどちらにも無い（重なる ○ は 1 つ）
    assert!(same_points(&g.holes, &[[0.0; 3], [0.0, 0.0, 1.0]]), "{:?}", g.holes);
}

#[test]
fn another_part_takes_the_end() {
    let s = Sets::new();
    open(&s, "⦃(t,t^2)∣0<t<1⦄∪⦃(t,2-t)∣1<=t<=2⦄", &[p(0.0, 0.0)]);
    open(&s, "⦃(t,t^2)∣0<t<1⦄∪⦃(t,2-t)∣1<t<=2⦄", &[p(0.0, 0.0), p(1.0, 1.0)]);
    // 別の曲線の途中を通る
    open(&s, "⦃(t,0)∣0<t<2⦄∪⦃(0,t)∣-1<=t<=1⦄", &[p(2.0, 0.0)]);
    // 整数の点
    open(&s, "⦃(t,0)∣0<t<5/2⦄∪⦃(n,0)∣n∈ℤ⦄", &[p(2.5, 0.0)]);
    // 媒介変数 2 つの円板・条件の円板
    open(&s, "⦃(t,0)∣1<t<2⦄∪⦃(r*cos(s),r*sin(s))∣0<=r<=1,0<=s<=2π⦄", &[p(2.0, 0.0)]);
}

#[test]
fn regions_and_curves() {
    let s = Sets::new();
    // 閉じた円板は (1, 0) をうめ、開いた円板はうめない
    let closed = s.shape("⦃(t,0)∣1<t<2⦄∪⦃(x,y)∣x^2+y^2<=1⦄");
    assert!(same_points(&closed.holes, &[p(2.0, 0.0)]), "{:?}", closed.holes);
    let open = s.shape("⦃(t,0)∣1<t<2⦄∪⦃(x,y)∣x^2+y^2<1⦄");
    assert!(same_points(&open.holes, &[p(1.0, 0.0), p(2.0, 0.0)]), "{:?}", open.holes);
}

#[test]
fn sliders_open_and_fill_ends() {
    let s = Sets::new();
    let row = "⦃(t,t^2)∣0<t<1⦄∪⦃(a,a^2)⦄";
    open(&s.clone().slider("a", 0.0), row, &[p(1.0, 1.0)]);
    open(&s.clone().slider("a", 0.5), row, &[p(0.0, 0.0), p(1.0, 1.0)]);
    open(&s.clone().slider("a", 1.0), row, &[p(0.0, 0.0)]);
    let arc = "⦃(cos(t),sin(t))∣0<t<a⦄";
    open(&s.clone().slider("a", 3.0), arc, &[p(1.0, 0.0), p(3f64.cos(), 3f64.sin())]);
    open(&s.clone().slider("a", TAU), arc, &[p(1.0, 0.0)]);
    open(&s.clone().slider("a", 6.5), arc, &[]);
    // 範囲が空
    open(&s.clone().slider("a", -1.0), arc, &[]);
}

#[test]
fn implicit_curves() {
    let s = Sets::new();
    open(&s, "⦃(x,y)∣x^2+y^2=1,x>0⦄", &[p(0.0, 1.0), p(0.0, -1.0)]);
    open(&s, "⦃(x,y)∣x^2+y^2=1,x>=0⦄", &[]);
    open(&s, "⦃(x,y)∣x^2+y^2=1⦄", &[]);
    open(&s, "⦃(x,y)∣x^2+y^2=1,x>0⦄∪⦃(0,1)⦄", &[p(0.0, -1.0)]);
    // 交わる 2 本の線の端（どちらも同じ点で開く）・2 つの枝の片方だけに端のある式・接する所で抜いた点・整数の番号の線
    open(&s, "⦃(x,y)∣x^2=y^2,x>0⦄", &[p(0.0, 0.0)]);
    open(&s, "⦃(x,y)∣x^2=y^2,x≠0⦄", &[p(0.0, 0.0)]);
    open(&s, "⦃(x,y)∣x y=0,0<x<=2,0<=y<=2⦄", &[p(0.0, 0.0)]);
    open(&s, "⦃(x,y)∣x y=0,0<x<=2,0<y<=2⦄", &[]);
    open(&s, "⦃(x,y)∣x^3-x=y^2,x<1⦄", &[]);
    open(&s, "⦃(x,y)∣x^2+y^2=1,y≠1⦄", &[p(0.0, 1.0)]);
    open(&s, "⦃(x,y)∣x^2+y^2=4,x+y>0⦄", &[p(2f64.sqrt(), -(2f64.sqrt())), p(-(2f64.sqrt()), 2f64.sqrt())]);
    open(&s, "⦃(x,y)∣x∈ℤ,y>0,x^2<2⦄", &[p(-1.0, 0.0), p(0.0, 0.0), p(1.0, 0.0)]);
    open(&s, "⦃(x,y)∣x^2+y^2=1,x>0⦄∪⦃(t,1)∣-1<t<=0⦄", &[p(0.0, -1.0), p(-1.0, 1.0)]);
}

#[test]
fn implicit_inputs_under_a_map() {
    let s = Sets::new();
    // (2x + y, x − y) で (0, ±1) は (±1, ∓1)、(s², t) で (0, ±1) は (0, ±1)（s² の重なった根）
    open(&s, "⦃(2x+y,x-y)∣x^2+y^2=1,x>0⦄", &[p(1.0, -1.0), p(-1.0, 1.0)]);
    open(&s, "⦃(s^2,t)∣s^2+t^2=1,s>0⦄", &[p(0.0, 1.0), p(0.0, -1.0)]);
}

#[test]
fn hard_ends() {
    let s = Sets::new();
    // とてもゆっくり離れる端（t = 0.1 でも 10⁻⁹ しか離れない）と、とても速い端
    open(&s, "⦃(t^9,t^10)∣0<t<1⦄", &[p(0.0, 0.0), p(1.0, 1.0)]);
    open(&s, "⦃(t/1000000,t)∣0<t<1⦄", &[p(0.0, 0.0), p(1e-6, 1.0)]);
    open(&s, "⦃(1000000t,1)∣0<t<1/1000000⦄", &[p(0.0, 1.0), p(1.0, 1.0)]);
    // 振動して 1 点に近づく・近づく点が無い
    open(&s, "⦃(t,t*sin(1/t))∣0<t<=1⦄", &[p(0.0, 0.0)]);
    open(&s, "⦃(t,sin(1/t))∣0<t<=1⦄", &[]);
    // 端に近づく間に何度も同じ点を通る（t = 1/(nπ) で原点）
    open(&s, "⦃(t*sin(1/t),t^2*sin(1/t))∣0<t<=1⦄", &[]);
    // 1 点につぶれる曲線
    open(&s, "⦃(0t+1,2)∣0<t<1⦄", &[]);
    // 端の点へ、同じ道を戻ってくる
    open(&s, "⦃(t^2,t^4)∣-1<t<1⦄", &[p(1.0, 1.0)]);
    open(&s, "⦃(t^2,t^4)∣-1<=t<1⦄", &[]);
}

#[test]
fn jumps() {
    open(&Sets::new(), "⦃(t,floor(t))∣0<=t<=2⦄", &[p(1.0, 0.0), p(2.0, 1.0)]);
    open(&Sets::new(), "⦃(t,abs(t))∣-1<=t<1⦄", &[p(1.0, 1.0)]);
}

#[test]
fn complex_elements() {
    open(&Sets::new(), "⦃e^(i*t)∣0<t<π⦄", &[p(1.0, 0.0), p(-1.0, 0.0)]);
}

#[test]
fn finite_inputs() {
    let s = Sets::new();
    // 傾き 1・2・3 の線分: 端 (1, 1)・(1, 2)・(1, 3)。原点は入る（範囲だけの条件の行は、曲線の族 views/family.rs が先に受ける）
    open(&s, "⦃(t,m*t)∣m∈⦃1,2,3⦄,0<=t,t^2<1⦄", &[p(1.0, 1.0), p(1.0, 2.0), p(1.0, 3.0)]);
    // 数直線: [0, 1) ∪ [1, 2) = [0, 2)、[0, 1) ∪ [2, 3)、(0, 1) ∪ (1, 2)
    open(&s, "⦃m+t∣m∈⦃0,1⦄,0<=t<1⦄", &[p(2.0, 0.0)]);
    open(&s, "⦃m+t∣m∈⦃0,2⦄,0<=t<1⦄", &[p(1.0, 0.0), p(3.0, 0.0)]);
    open(&s, "⦃m+t∣m∈⦃0,1⦄,0<t<1⦄", &[p(0.0, 0.0), p(1.0, 0.0), p(2.0, 0.0)]);
}

#[test]
fn views_do_not_matter() {
    // 端が見える箱なら、拡大・縮小しても同じ ○
    for half in [0.02, 1.0, 5.0, 300.0] {
        let s = Sets::new().half(half);
        for row in ["⦃(t,t^2)∣0<t<=1⦄", "⦃(x,y)∣y=x^2,0<x<=1⦄"] {
            let g = s.shape(row);
            assert!(same_points(&g.holes, &[p(0.0, 0.0)]), "{row}（箱 ±{half}）: {:?}", g.holes);
        }
    }
}

#[test]
fn an_edge_beside_a_point_in_space() {
    let s = Sets::new().solid();
    let g = s.shape("⦃(x,y)∣abs(x)<=1,abs(y)<=1⦄∪⦃(3,3)⦄");
    assert!((g.solid - 8.0).abs() < 1e-2 && g.dashed == 0.0 && same_points(&g.points, &[p(3.0, 3.0)]), "{g:?}");
    let g = s.shape("⦃(x,y)∣x^2+y^2<1⦄∪⦃(3,3)⦄");
    assert!((g.dashed - TAU).abs() < 1e-2 && g.solid == 0.0, "{g:?}");
}

/// D6 (a): 面積の無い集合の内部は、平面の中で空
#[test]
fn thin_sets_have_no_interior() {
    let s = Sets::new();
    for row in ["@interior(⦃(x,y)∣x^2+y^2=1⦄)", "@interior(⦃(x,y)∣y=0,0<=x<=1⦄)", "@interior(⦃(x,y)∣x=0∧y=0⦄)", "@interior(@cl(⦃(x,y)∣y=x^2,0<x<1⦄))"] {
        let g = s.shape(row);
        assert!(g.is_empty() && g.holes.is_empty(), "{row}: {g:?}");
        assert!(g.kind.contains("平面の中で、内部は空"), "{row}: {}", g.kind);
    }
    let s = s.def("C=⦃(x,y)∣x^2+y^2=1⦄");
    assert!(s.shape("C^(°)").is_empty());
    // C ∖ int C = C、int C の閉包も空
    let g = s.shape("C∖C^(°)");
    assert!((g.solid - TAU).abs() < 1e-2, "{g:?}");
    assert!(s.shape("@cl(C^(°))").is_empty());
    // 面積のある集合の内部は今までどおり
    let g = s.shape("@interior(⦃(x,y)∣x^2+y^2<=1⦄)");
    assert!((g.area - PI).abs() < 1e-2 && (g.dashed - TAU).abs() < 1e-2 && !g.kind.contains("内部は空"), "{g:?}");
}

#[test]
fn fineness_does_not_matter() {
    let s = Sets::new();
    for row in ["⦃(cos(t),sin(t))∣0<t<π⦄", "⦃(x,y)∣x^2+y^2=1,x>0⦄", "⦃(t,m*t)∣m∈⦃1,2,3⦄,0<=t,t^2<1⦄"] {
        s.steady(row);
    }
}
